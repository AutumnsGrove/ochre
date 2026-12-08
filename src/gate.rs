//! The gate: arithmetic, not opinion (rule 6).
//!
//! Each check has an id, returns a number and passes or fails against a limit written down in
//! the spec. Milestone 0 carries C1 only. The others arrive with the milestone that needs a
//! real asset to measure, because a check that has never failed on real output is not evidence.

use serde::{Deserialize, Serialize};

use crate::canvas::{Canvas, EMPTY};
use crate::palette::Palette;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckResult {
    pub id: String,
    pub name: String,
    pub passed: bool,
    /// The number the check measured. For C1, a count of pixels.
    pub measured: f64,
}

pub fn run(canvas: &Canvas, palette: &Palette) -> Vec<CheckResult> {
    vec![c1_palette_conformance(canvas, palette)]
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
        let results = run(&canvas, &palette());
        assert!(passed(&results));
        assert_eq!(results[0].measured, 0.0);
    }

    #[test]
    fn one_off_palette_pixel_fails_c1_and_is_counted() {
        // 2 is not a colour in a two-colour palette, and is not EMPTY either.
        let canvas = Canvas::from_pixels(2, 2, vec![0, 1, 2, 0]).unwrap();
        let results = run(&canvas, &palette());
        assert!(!passed(&results));
        assert_eq!(failures(&results), vec!["C1"]);
        assert_eq!(results[0].measured, 1.0);
    }
}
