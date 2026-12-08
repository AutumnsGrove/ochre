//! Silhouettes: where an asset has paint, as a yes/no mask, and how two of them differ.
//!
//! C3 and C4 both ask whether the *shape* of an asset survives being looked at from further
//! away, so both reduce to the same three moves: make a mask, shrink it, compare. Everything is
//! integer arithmetic over booleans, so the numbers are identical on every machine.

use crate::canvas::{Canvas, EMPTY};

/// A rectangle of yes/no cells, rows top to bottom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mask {
    pub width: u32,
    pub height: u32,
    cells: Vec<bool>,
}

impl Mask {
    pub fn blank(width: u32, height: u32) -> Mask {
        Mask {
            width,
            height,
            cells: vec![false; (width as usize) * (height as usize)],
        }
    }

    pub fn get(&self, x: u32, y: u32) -> bool {
        x < self.width && y < self.height && self.cells[(y * self.width + x) as usize]
    }

    fn set(&mut self, x: u32, y: u32, on: bool) {
        self.cells[(y * self.width + x) as usize] = on;
    }

    pub fn count(&self) -> usize {
        self.cells.iter().filter(|&&c| c).count()
    }

    /// Parse rows of `#` (paint) and `.` (none), for tests and for reading a mask in a doc.
    #[cfg(test)]
    pub fn from_rows(rows: &[&str]) -> Mask {
        let mut mask = Mask::blank(rows[0].len() as u32, rows.len() as u32);
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                mask.set(x as u32, y as u32, c == '#');
            }
        }
        mask
    }
}

/// Where a canvas has paint. An off-palette pixel counts as paint too: it is there, whatever
/// else is wrong with it, and C1 is the check that says so.
pub fn of(canvas: &Canvas) -> Mask {
    let mut mask = Mask::blank(canvas.width(), canvas.height());
    for y in 0..canvas.height() {
        for x in 0..canvas.width() {
            mask.set(x, y, canvas.get(x, y).is_some_and(|v| v != EMPTY));
        }
    }
    mask
}

/// Shrink by `factor`. Each `factor` by `factor` block becomes one cell, on if at least half of
/// it was. A block cut off by the edge counts only the cells it has, and a tie rounds to paint,
/// so a thin line that fills half a block survives and a single stray pixel in a big block does
/// not.
pub fn downscale(mask: &Mask, factor: u32) -> Mask {
    let width = mask.width.div_ceil(factor);
    let height = mask.height.div_ceil(factor);
    let mut out = Mask::blank(width, height);
    for by in 0..height {
        for bx in 0..width {
            let (mut painted, mut cells) = (0u32, 0u32);
            for y in by * factor..((by + 1) * factor).min(mask.height) {
                for x in bx * factor..((bx + 1) * factor).min(mask.width) {
                    cells += 1;
                    painted += u32::from(mask.get(x, y));
                }
            }
            out.set(bx, by, painted * 2 >= cells);
        }
    }
    out
}

/// Enlarge by `factor` with each cell becoming a block, then cut to `width` by `height`.
pub fn upscale(mask: &Mask, factor: u32, width: u32, height: u32) -> Mask {
    let mut out = Mask::blank(width, height);
    for y in 0..height {
        for x in 0..width {
            out.set(x, y, mask.get(x / factor, y / factor));
        }
    }
    out
}

/// The fraction of the shape's own pixels that disappear when it is shrunk by `factor`, trying
/// every way the grid of blocks could fall across it and keeping the best. 0 means all of it
/// survives, and 1 means none does. This is C3.
///
/// Two choices are worth knowing. First, it counts pixels *lost*, not pixels that appear: a
/// 4x thumbnail can only be 12 or 16 pixels wide, so a plain 14-pixel square has to round one
/// way or the other, and calling that rounding "loss" would fail every square. What the check is
/// for is a spoke or a gap that vanishes. Second, it takes the best of all `factor * factor`
/// grid positions, so a shape does not pass or fail because of where it was drawn on its canvas.
/// Any solid rectangle scores 0 at some position, and a line one pixel wide scores 1 at every
/// position, since it never fills half a block.
pub fn lost_when_shrunk(mask: &Mask, factor: u32) -> f64 {
    let painted = mask.count();
    if painted == 0 {
        return 0.0;
    }
    let mut best = painted;
    for dy in 0..factor {
        for dx in 0..factor {
            best = best.min(lost_with_grid_at(mask, factor, dx, dy));
        }
    }
    best as f64 / painted as f64
}

/// How many painted cells are in blocks that are less than half painted, when the grid of
/// `factor` by `factor` blocks starts `dx`, `dy` cells before the mask's top-left corner. A
/// block counts as its full area whatever the edge does, so cells off the mask are empty.
fn lost_with_grid_at(mask: &Mask, factor: u32, dx: u32, dy: u32) -> usize {
    let across = (mask.width + dx).div_ceil(factor);
    let down = (mask.height + dy).div_ceil(factor);
    let mut counts = vec![0u32; (across * down) as usize];
    let block_of = |x: u32, y: u32| (((y + dy) / factor) * across + (x + dx) / factor) as usize;
    for y in 0..mask.height {
        for x in 0..mask.width {
            if mask.get(x, y) {
                counts[block_of(x, y)] += 1;
            }
        }
    }
    let mut lost = 0usize;
    for y in 0..mask.height {
        for x in 0..mask.width {
            // The block survives if at least half of its full area is painted.
            if mask.get(x, y) && counts[block_of(x, y)] * 2 < factor * factor {
                lost += 1;
            }
        }
    }
    lost
}

/// How different two shapes are, 0 to 1: one minus the overlap divided by the union. Two
/// identical shapes are 0 apart and two that share nothing are 1.
pub fn jaccard_distance(a: &Mask, b: &Mask) -> f64 {
    debug_assert_eq!((a.width, a.height), (b.width, b.height));
    let both = a
        .cells
        .iter()
        .zip(&b.cells)
        .filter(|(x, y)| **x && **y)
        .count();
    let either = a
        .cells
        .iter()
        .zip(&b.cells)
        .filter(|(x, y)| **x || **y)
        .count();
    if either == 0 {
        // Two empty shapes are indistinguishable, which is the opposite of separable.
        return 0.0;
    }
    1.0 - both as f64 / either as f64
}

/// Put two masks on a common sheet, both standing on the same floor and centred, so they can be
/// compared as two bodies in the same place rather than two images in different frames.
pub fn stand_together(a: &Mask, b: &Mask) -> (Mask, Mask) {
    let (width, height) = (a.width.max(b.width), a.height.max(b.height));
    let place = |m: &Mask| {
        let mut sheet = Mask::blank(width, height);
        let (left, top) = ((width - m.width) / 2, height - m.height);
        for y in 0..m.height {
            for x in 0..m.width {
                sheet.set(left + x, top + y, m.get(x, y));
            }
        }
        sheet
    };
    (place(a), place(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_solid_square_survives_shrinking_unchanged() {
        let square = Mask::from_rows(&["########"; 8]);
        assert_eq!(lost_when_shrunk(&square, 4), 0.0);
    }

    /// A `w` by `h` rectangle of paint with its top-left at `(x, y)` on a canvas of `size`.
    fn block(size: (u32, u32), at: (u32, u32), dims: (u32, u32)) -> Mask {
        let mut m = Mask::blank(size.0, size.1);
        for y in at.1..at.1 + dims.1 {
            for x in at.0..at.0 + dims.0 {
                m.set(x, y, true);
            }
        }
        m
    }

    #[test]
    fn solid_rectangles_of_realistic_sizes_lose_nothing_wherever_they_sit() {
        // Every format size in the spec, flush and pushed in, and the sides between them that
        // are not 1 more than a multiple of 4. Values checked against a separate implementation.
        for side in [3, 4, 6, 7, 8, 10, 11, 12, 14, 15, 16, 20, 24, 32] {
            for at in [(0, 0), (1, 1), (2, 3), (3, 0)] {
                let m = block((40, 40), at, (side, side));
                assert_eq!(lost_when_shrunk(&m, 4), 0.0, "{side}x{side} at {at:?}");
            }
        }
        for (w, h) in [
            (16, 16),
            (24, 16),
            (32, 32),
            (16, 24),
            (32, 40),
            (14, 12),
            (22, 14),
        ] {
            assert_eq!(
                lost_when_shrunk(&block((48, 48), (1, 2), (w, h)), 4),
                0.0,
                "{w}x{h}"
            );
        }
    }

    #[test]
    fn a_side_one_more_than_a_multiple_of_four_has_an_unavoidable_corner_loss_that_shrinks() {
        // A corner block 3 wide and 2 tall holds 6 of 16 cells, under half, so it vanishes even
        // though neither side alone is under half. Blocks are two-dimensional. Expected values
        // (1/5, 1/9, 1/13) come from a separate Python implementation of the same rule.
        for (side, expected) in [(5, 1.0 / 5.0), (9, 1.0 / 9.0), (13, 1.0 / 13.0)] {
            let lost = lost_when_shrunk(&block((20, 20), (3, 3), (side, side)), 4);
            assert!(
                (lost - expected).abs() < 1e-9,
                "{side}x{side}: {lost} vs {expected}"
            );
        }
    }

    #[test]
    fn where_a_shape_sits_does_not_change_its_score() {
        // An L whose foot is one pixel thick: the foot cannot fill half of any block, so some of
        // it is always lost, and the score must be the same wherever the L is drawn.
        let draw = |x: u32, y: u32| {
            let mut m = block((24, 24), (x, y), (8, 12));
            for xx in x + 8..x + 16 {
                m.set(xx, y + 11, true);
            }
            m
        };
        let score = lost_when_shrunk(&draw(0, 0), 4);
        assert!(score > 0.0 && score < 1.0, "{score}");
        for (x, y) in [(2, 3), (1, 5), (3, 1), (4, 4)] {
            assert_eq!(lost_when_shrunk(&draw(x, y), 4), score, "at ({x}, {y})");
        }
    }

    #[test]
    fn a_painted_nothing_loses_nothing() {
        assert_eq!(lost_when_shrunk(&Mask::blank(8, 8), 4), 0.0);
    }

    #[test]
    fn a_one_pixel_line_vanishes_and_scores_as_totally_lost() {
        // A single-pixel-wide vertical line fills a quarter of each block it crosses: below the
        // half needed, so the shrunk mask is empty and nothing of the line comes back.
        let rows: Vec<String> = (0..8).map(|_| "...#....".to_string()).collect();
        let refs: Vec<&str> = rows.iter().map(String::as_str).collect();
        let line = Mask::from_rows(&refs);
        assert_eq!(downscale(&line, 4).count(), 0);
        assert_eq!(lost_when_shrunk(&line, 4), 1.0);
    }

    #[test]
    fn a_line_two_pixels_wide_fills_half_a_block_and_survives() {
        let rows: Vec<String> = (0..4).map(|_| "..##".to_string()).collect();
        let refs: Vec<&str> = rows.iter().map(String::as_str).collect();
        let band = Mask::from_rows(&refs);
        assert_eq!(
            downscale(&band, 4).count(),
            1,
            "exactly half counts as paint"
        );
    }

    #[test]
    fn a_partial_block_at_the_edge_counts_only_the_cells_it_has() {
        // Width 5 leaves a 1-wide block on the right. Its one column is fully painted, so it is
        // on, instead of being diluted by cells that are off the edge.
        let mask = Mask::from_rows(&["....#"; 4]);
        let small = downscale(&mask, 4);
        assert_eq!((small.width, small.height), (2, 1));
        assert!(!small.get(0, 0) && small.get(1, 0));
    }

    #[test]
    fn upscale_makes_blocks_and_cuts_to_size() {
        let mask = Mask::from_rows(&["#.", ".#"]);
        let big = upscale(&mask, 2, 3, 4);
        assert_eq!((big.width, big.height), (3, 4));
        assert!(big.get(0, 0) && big.get(1, 1) && !big.get(2, 0) && big.get(2, 2));
    }

    #[test]
    fn jaccard_is_zero_for_the_same_shape_and_one_for_disjoint_ones() {
        let a = Mask::from_rows(&["##..", "##.."]);
        let b = Mask::from_rows(&["..##", "..##"]);
        assert_eq!(jaccard_distance(&a, &a), 0.0);
        assert_eq!(jaccard_distance(&a, &b), 1.0);
        let half = Mask::from_rows(&["#...", "#..."]);
        assert_eq!(jaccard_distance(&a, &half), 0.5);
    }

    #[test]
    fn two_empty_shapes_are_not_separable() {
        let blank = Mask::blank(4, 4);
        assert_eq!(jaccard_distance(&blank, &blank), 0.0);
    }

    #[test]
    fn two_bodies_stand_on_the_same_floor_and_share_a_centre() {
        let small = Mask::from_rows(&["##", "##"]);
        let tall = Mask::from_rows(&["....", "####", "####", "####"]);
        let (a, b) = stand_together(&small, &tall);
        assert_eq!((a.width, a.height), (4, 4));
        // The small body is centred (columns 1 and 2) and on the bottom rows.
        assert!(a.get(1, 2) && a.get(2, 3) && !a.get(0, 3) && !a.get(1, 1));
        assert_eq!(b, tall);
    }

    #[test]
    fn a_canvas_silhouette_is_every_pixel_that_is_not_empty() {
        let canvas = Canvas::from_pixels(2, 2, vec![0, EMPTY, 200, EMPTY]).unwrap();
        let mask = of(&canvas);
        assert!(mask.get(0, 0) && !mask.get(1, 0) && mask.get(0, 1) && !mask.get(1, 1));
    }
}
