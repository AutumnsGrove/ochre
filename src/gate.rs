//! The gate: arithmetic, not opinion (rule 6).
//!
//! Each check has an id, returns a number and passes or fails against a limit written down in
//! the spec. Milestone 0 carries C1, and the door half of C6 when a layout is supplied. The
//! others arrive with the milestone that needs a real asset to measure, because a check that has
//! never failed on real output is not evidence.

use serde::{Deserialize, Serialize};

use crate::canvas::{Canvas, EMPTY};
use crate::layout::Layout;
use crate::palette::Palette;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckResult {
    pub id: String,
    pub name: String,
    pub passed: bool,
    /// The number the check measured. For C1, a count of pixels.
    pub measured: f64,
}

/// Run every check that applies. C6 needs a layout, and with none there is no door to measure,
/// so it is left out of the results rather than reported as a pass that checked nothing.
pub fn run(canvas: &Canvas, palette: &Palette, layout: Option<&Layout>) -> Vec<CheckResult> {
    let mut results = vec![c1_palette_conformance(canvas, palette)];
    if let Some(layout) = layout {
        results.push(c6_door_agreement(layout));
    }
    results
}

pub fn failures(results: &[CheckResult]) -> Vec<String> {
    results
        .iter()
        .filter(|r| !r.passed)
        .map(|r| r.id.clone())
        .collect()
}

pub fn passed(results: &[CheckResult]) -> bool {
    results.iter().all(|r| r.passed)
}

/// C1: pixels that are neither empty nor a colour the palette has. The limit is zero.
fn c1_palette_conformance(canvas: &Canvas, palette: &Palette) -> CheckResult {
    let off_palette = canvas
        .pixels()
        .iter()
        .filter(|&&p| p != EMPTY && palette.colour(p).is_none())
        .count();
    CheckResult {
        id: "C1".into(),
        name: "palette conformance".into(),
        passed: off_palette == 0,
        measured: off_palette as f64,
    }
}

/// C6, the door half: a door whose rectangle has no walkable cell under it leads nowhere. The
/// measure is the count of such doors and the limit is zero. (The other half, every wall in the
/// mask painted as an obstacle, needs a definition of "painted as an obstacle" and waits for the
/// map room.)
fn c6_door_agreement(layout: &Layout) -> CheckResult {
    let disagreements = layout
        .doors
        .iter()
        .filter(|door| {
            !(door.y..door.y + door.h)
                .any(|y| (door.x..door.x + door.w).any(|x| layout.is_walkable(x, y)))
        })
        .count();
    CheckResult {
        id: "C6".into(),
        name: "door and mask agreement".into(),
        passed: disagreements == 0,
        measured: disagreements as f64,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette() -> Palette {
        Palette::from_json(
            r##"{"name":"t","version":1,"colours":[{"name":"a","hex":"#000000"},{"name":"b","hex":"#111111"}]}"##,
        )
        .unwrap()
    }

    #[test]
    fn a_painted_and_a_blank_canvas_both_pass() {
        let canvas = Canvas::from_pixels(2, 2, vec![0, 1, EMPTY, 0]).unwrap();
        let results = run(&canvas, &palette(), None);
        assert!(passed(&results));
        assert_eq!(results[0].measured, 0.0);
    }

    #[test]
    fn one_off_palette_pixel_fails_c1_and_is_counted() {
        // 2 is not a colour in a two-colour palette, and is not EMPTY either.
        let canvas = Canvas::from_pixels(2, 2, vec![0, 1, 2, 0]).unwrap();
        let results = run(&canvas, &palette(), None);
        assert!(!passed(&results));
        assert_eq!(failures(&results), vec!["C1"]);
        assert_eq!(results[0].measured, 1.0);
    }

    fn layout(mask: [&str; 2]) -> Layout {
        Layout {
            doors: vec![crate::layout::Door {
                x: 1,
                y: 0,
                w: 2,
                h: 1,
            }],
            walkable: mask.iter().map(|r| r.to_string()).collect(),
        }
    }

    #[test]
    fn c6_is_absent_without_a_layout_and_present_with_one() {
        let canvas = Canvas::blank(4, 2).unwrap();
        assert_eq!(run(&canvas, &palette(), None).len(), 1);
        assert_eq!(
            run(&canvas, &palette(), Some(&layout(["#..#", "####"]))).len(),
            2
        );
    }

    #[test]
    fn a_door_with_one_walkable_cell_under_it_passes_c6() {
        let canvas = Canvas::blank(4, 2).unwrap();
        // The door covers x 1..3 on row 0, and only x=2 is walkable.
        let results = run(&canvas, &palette(), Some(&layout(["##.#", "####"])));
        assert!(passed(&results));
    }

    #[test]
    fn a_door_with_no_walkable_cell_under_it_fails_c6_and_is_counted() {
        let canvas = Canvas::blank(4, 2).unwrap();
        // Walkable cells exist, but none under the door: x 1..3 on row 0 is all blocked.
        let results = run(&canvas, &palette(), Some(&layout(["####", "..#."])));
        assert_eq!(failures(&results), vec!["C6"]);
        assert_eq!(results[1].measured, 1.0);
    }
}
