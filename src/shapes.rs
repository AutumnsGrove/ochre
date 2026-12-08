//! Shapes as lists of cells. Pure integer geometry: no floats anywhere.
//!
//! Replay (rule 2) has to give the same pixels on the laptop and on the homelab, and floating
//! point is the usual way two machines disagree by one pixel. Everything here is integer
//! arithmetic, so a shape is exactly the same shape everywhere. Callers have already checked
//! that the shape fits the canvas; these functions only say which cells it covers.

/// A line from `(x0, y0)` to `(x1, y1)`, both ends included (Bresenham).
pub fn line_cells(x0: u32, y0: u32, x1: u32, y1: u32) -> Vec<(u32, u32)> {
    // i64 so the subtraction below can go negative without wrapping.
    let (mut x, mut y) = (i64::from(x0), i64::from(y0));
    let (x1, y1) = (i64::from(x1), i64::from(y1));
    let (dx, dy) = ((x1 - x).abs(), -(y1 - y).abs());
    let (sx, sy) = (if x < x1 { 1 } else { -1 }, if y < y1 { 1 } else { -1 });
    let mut error = dx + dy;
    let mut cells = Vec::new();
    loop {
        cells.push((x as u32, y as u32));
        if x == x1 && y == y1 {
            return cells;
        }
        let doubled = 2 * error;
        if doubled >= dy {
            error += dy;
            x += sx;
        }
        if doubled <= dx {
            error += dx;
            y += sy;
        }
    }
}

/// A `w` by `h` rectangle with its top-left at `(x, y)`, filled or just its border.
pub fn rect_cells(x: u32, y: u32, w: u32, h: u32, fill: bool) -> Vec<(u32, u32)> {
    let mut cells = Vec::new();
    for row in y..y + h {
        for col in x..x + w {
            let on_border = row == y || row == y + h - 1 || col == x || col == x + w - 1;
            if fill || on_border {
                cells.push((col, row));
            }
        }
    }
    cells
}

/// An ellipse that exactly fills the `w` by `h` box at `(x, y)`.
///
/// A cell is inside if its centre is inside the ellipse. Working in doubled units keeps cell
/// centres on whole numbers: `u` and `v` are the cell's offsets from the box centre, doubled,
/// and the ellipse's radii are `w` and `h` in those units, so inside means
/// `u^2 * h^2 + v^2 * w^2 <= w^2 * h^2`. The outline is every inside cell with a 4-neighbour
/// that is not inside, which cannot leave a gap and is symmetric left to right.
pub fn ellipse_cells(x: u32, y: u32, w: u32, h: u32, fill: bool) -> Vec<(u32, u32)> {
    let (wi, hi) = (i64::from(w), i64::from(h));
    let inside = |col: i64, row: i64| -> bool {
        if col < 0 || row < 0 || col >= wi || row >= hi {
            return false;
        }
        let u = 2 * col - (wi - 1);
        let v = 2 * row - (hi - 1);
        u * u * hi * hi + v * v * wi * wi <= wi * wi * hi * hi
    };
    let mut cells = Vec::new();
    for row in 0..hi {
        for col in 0..wi {
            if !inside(col, row) {
                continue;
            }
            let edge = !inside(col - 1, row)
                || !inside(col + 1, row)
                || !inside(col, row - 1)
                || !inside(col, row + 1);
            if fill || edge {
                cells.push((x + col as u32, y + row as u32));
            }
        }
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(w: u32, h: u32, cells: &[(u32, u32)]) -> Vec<String> {
        (0..h)
            .map(|y| {
                (0..w)
                    .map(|x| if cells.contains(&(x, y)) { '#' } else { '.' })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn a_line_includes_both_ends_in_every_direction() {
        for (a, b) in [
            ((0, 0), (4, 0)),
            ((4, 0), (0, 0)),
            ((0, 0), (0, 3)),
            ((3, 3), (0, 0)),
        ] {
            let cells = line_cells(a.0, a.1, b.0, b.1);
            assert!(
                cells.contains(&a) && cells.contains(&b),
                "{a:?} to {b:?}: {cells:?}"
            );
        }
        assert_eq!(line_cells(2, 2, 2, 2), vec![(2, 2)]);
    }

    #[test]
    fn a_diagonal_is_one_cell_per_step_and_a_shallow_line_has_no_gaps() {
        assert_eq!(line_cells(0, 0, 3, 3), vec![(0, 0), (1, 1), (2, 2), (3, 3)]);
        let shallow = line_cells(0, 0, 7, 2);
        assert_eq!(shallow.len(), 8, "one cell per column: {shallow:?}");
    }

    #[test]
    fn a_line_is_the_same_line_drawn_backwards() {
        let mut forward = line_cells(1, 0, 6, 4);
        let mut back = line_cells(6, 4, 1, 0);
        forward.sort();
        back.sort();
        assert_eq!(forward, back);
    }

    #[test]
    fn a_rect_outline_leaves_the_middle_empty() {
        let cells = rect_cells(1, 1, 4, 3, false);
        assert_eq!(
            draw(6, 5, &cells),
            ["......", ".####.", ".#..#.", ".####.", "......"]
        );
        assert_eq!(
            rect_cells(0, 0, 2, 2, false).len(),
            4,
            "too small to have a middle"
        );
        assert_eq!(rect_cells(1, 1, 4, 3, true).len(), 12);
    }

    #[test]
    fn a_filled_ellipse_fills_its_box_symmetrically() {
        let cells = ellipse_cells(0, 0, 8, 6, true);
        let rows = draw(8, 6, &cells);
        for row in &rows {
            let reversed: String = row.chars().rev().collect();
            assert_eq!(*row, reversed, "left-right symmetric: {rows:?}");
        }
        assert!(rows[0].matches('#').count() < rows[2].matches('#').count());
        assert_eq!(rows[0], rows[5]);
    }

    #[test]
    fn an_ellipse_outline_is_a_closed_ring() {
        let ring = ellipse_cells(0, 0, 9, 9, false);
        let filled = ellipse_cells(0, 0, 9, 9, true);
        assert!(ring.len() < filled.len());
        // The centre is inside the ellipse but not on its edge.
        assert!(filled.contains(&(4, 4)) && !ring.contains(&(4, 4)));
        // Every ring cell is a filled cell, and every extreme of the box is touched.
        assert!(ring.iter().all(|c| filled.contains(c)));
        for edge in [(4, 0), (4, 8), (0, 4), (8, 4)] {
            assert!(ring.contains(&edge), "{edge:?} missing");
        }
    }

    #[test]
    fn tiny_ellipses_are_still_sensible() {
        assert_eq!(ellipse_cells(5, 5, 1, 1, true), vec![(5, 5)]);
        assert_eq!(ellipse_cells(0, 0, 2, 2, true).len(), 4);
    }
}
