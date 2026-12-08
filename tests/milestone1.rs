//! Milestone 1's acceptance, from `docs/PLAN.md`, driven through the built binary.
//!
//! This file grows with the milestone: the painting tools first, then `look`, the gate's other
//! checks, `publish`, and finally the crate and the cart.

mod common;

use std::fs;

use common::*;
use ochre::log::Body;

/// A call for every painting tool, each chosen so it changes the canvas that `BASE` leaves.
const EVERY_TOOL: &[(&str, &str)] = &[
    ("px", r#"{"tool":"px","args":{"x":9,"y":9,"c":"deep"}}"#),
    (
        "line",
        r#"{"tool":"line","args":{"x0":0,"y0":0,"x1":15,"y1":7,"c":"steel"}}"#,
    ),
    (
        "rect fill",
        r#"{"tool":"rect","args":{"x":8,"y":8,"w":6,"h":5,"c":"moss"}}"#,
    ),
    (
        "rect outline",
        r#"{"tool":"rect","args":{"x":1,"y":1,"w":10,"h":10,"c":"amber","fill":false}}"#,
    ),
    (
        "ellipse",
        r#"{"tool":"ellipse","args":{"x":6,"y":6,"w":9,"h":7,"c":"oxide"}}"#,
    ),
    (
        "ellipse outline",
        r#"{"tool":"ellipse","args":{"x":2,"y":2,"w":12,"h":12,"c":"pale","fill":false}}"#,
    ),
    (
        "fill",
        r#"{"tool":"fill","args":{"x":0,"y":15,"c":"cool"}}"#,
    ),
    (
        "flip horizontal",
        r#"{"tool":"flip","args":{"axis":"horizontal"}}"#,
    ),
    (
        "flip vertical",
        r#"{"tool":"flip","args":{"axis":"vertical"}}"#,
    ),
    ("rotate 90", r#"{"tool":"rotate","args":{"deg":90}}"#),
    ("rotate 180", r#"{"tool":"rotate","args":{"deg":180}}"#),
    ("clear", r#"{"tool":"clear","args":{"c":"night"}}"#),
];

/// Something asymmetric to act on, so flips and rotations visibly change it.
fn base() -> String {
    [
        r#"{"tool":"rect","args":{"x":2,"y":2,"w":4,"h":3,"c":"rust"}}"#,
        r#"{"tool":"px","args":{"x":3,"y":8,"c":"rust-lit"}}"#,
        r#"{"tool":"px","args":{"x":12,"y":1,"c":"copper"}}"#,
    ]
    .join(",")
}

#[test]
fn every_tool_replays_to_the_canvas_it_made() {
    let dir = scratch("m1-replay-all");
    let calls: Vec<&str> = EVERY_TOOL.iter().map(|(_, call)| *call).collect();
    let text = script("{}", &[&step(&[&base()]), &step(&calls), &step(&[DONE])]);

    let (live, log, live_canvas) = run_script(&dir, "all", &text, true);
    assert_eq!(live.code, 0, "{}{}", live.stdout, live.stderr);
    let replayed_canvas = dir.join("replayed.json");
    let replayed = replay(&log, &replayed_canvas);

    assert_eq!(replayed.code, 0, "{}", replayed.stderr);
    assert_eq!(replayed.field("canvas_hash"), live.field("canvas_hash"));
    assert_eq!(
        fs::read(&live_canvas).unwrap(),
        fs::read(&replayed_canvas).unwrap()
    );
}

#[test]
fn a_sitting_using_every_tool_is_deterministic() {
    let dir = scratch("m1-determinism");
    let calls: Vec<&str> = EVERY_TOOL.iter().map(|(_, call)| *call).collect();
    let text = script("{}", &[&step(&[&base()]), &step(&calls), &step(&[DONE])]);
    let (_, log_a, _) = run_script(&dir, "a", &text, true);
    let (_, log_b, _) = run_script(&dir, "b", &text, true);
    assert_eq!(fs::read(log_a).unwrap(), fs::read(log_b).unwrap());
}

#[test]
fn undoing_any_tool_leaves_the_canvas_as_if_it_never_ran() {
    let dir = scratch("m1-undo-each");
    for (name, call) in EVERY_TOOL {
        let base = base();
        let with = script("{}", &[&step(&[&base, call, UNDO, DONE])]);
        let without = script("{}", &[&step(&[&base, DONE])]);
        let (undone, log, _) = run_script(
            &dir,
            &format!("with-{}", name.replace(' ', "-")),
            &with,
            true,
        );
        let (never, _, _) = run_script(
            &dir,
            &format!("without-{}", name.replace(' ', "-")),
            &without,
            true,
        );

        assert_eq!(
            undone.field("canvas_hash"),
            never.field("canvas_hash"),
            "undo of `{name}` did not restore the canvas"
        );
        let replayed = replay(&log, &dir.join("r.json"));
        assert_eq!(
            replayed.field("canvas_hash"),
            never.field("canvas_hash"),
            "replay of `{name}` then undo disagrees"
        );
    }
}

#[test]
fn each_tool_actually_changes_the_canvas() {
    // Guards the test above: if a tool were a silent no-op, "undo restores it" would pass
    // trivially. Each one must move the hash away from the base.
    let dir = scratch("m1-each-changes");
    let (base_only, _, _) = run_script(
        &dir,
        "base",
        &script("{}", &[&step(&[&base(), DONE])]),
        true,
    );
    for (name, call) in EVERY_TOOL {
        let text = script("{}", &[&step(&[&base(), call, DONE])]);
        let (ran, _, _) = run_script(&dir, &format!("t-{}", name.replace(' ', "-")), &text, true);
        assert_ne!(
            ran.field("canvas_hash"),
            base_only.field("canvas_hash"),
            "`{name}` changed nothing"
        );
    }
}

#[test]
fn refusals_from_the_new_tools_are_logged_and_change_nothing() {
    let dir = scratch("m1-refusals");
    let wide = r#"{"sitting":"s-wide","persona":"scripted","brief":"x","canvas":{"width":8,"height":4},
        "steps":[{"calls":[
            {"tool":"px","args":{"x":1,"y":1,"c":"rust"}},
            {"tool":"rotate","args":{"deg":90}},
            {"tool":"rotate","args":{"deg":45}},
            {"tool":"flip","args":{"axis":"sideways"}},
            {"tool":"line","args":{"x0":0,"y0":0,"x1":8,"y1":0,"c":"rust"}},
            {"tool":"ellipse","args":{"x":6,"y":0,"w":4,"h":4,"c":"rust"}},
            {"tool":"fill","args":{"x":8,"y":0,"c":"rust"}},
            {"tool":"done"}]}]}"#;
    let (ran, log, _) = run_script(&dir, "w", wide, true);
    assert_eq!(ran.code, 0, "{}{}", ran.stdout, ran.stderr);

    let reasons: Vec<String> = events_of(&log)
        .into_iter()
        .filter_map(|b| match b {
            Body::Refused { reason, .. } => Some(reason),
            _ => None,
        })
        .collect();
    assert_eq!(
        reasons,
        [
            "unsupported",
            "bad_args",
            "bad_args",
            "out_of_bounds",
            "out_of_bounds",
            "out_of_bounds"
        ]
    );

    // Only the one px landed, and the log still replays to it.
    let only_px = r#"{"sitting":"s-wide","persona":"scripted","brief":"x","canvas":{"width":8,"height":4},
        "steps":[{"calls":[{"tool":"px","args":{"x":1,"y":1,"c":"rust"}},{"tool":"done"}]}]}"#;
    let (expected, _, _) = run_script(&dir, "px", only_px, true);
    assert_eq!(ran.field("canvas_hash"), expected.field("canvas_hash"));
    assert_eq!(
        replay(&log, &dir.join("r.json")).field("canvas_hash"),
        expected.field("canvas_hash")
    );
}

#[test]
fn the_empty_colour_erases_and_a_palette_never_defines_it() {
    let dir = scratch("m1-empty");
    let erased = script(
        "{}",
        &[&step(&[
            &px(3, 3, "rust"),
            r#"{"tool":"px","args":{"x":3,"y":3,"c":"empty"}}"#,
            DONE,
        ])],
    );
    let blank = script("{}", &[&step(&[DONE])]);
    let (a, _, _) = run_script(&dir, "erased", &erased, true);
    let (b, _, _) = run_script(&dir, "blank", &blank, true);
    assert_eq!(a.field("canvas_hash"), b.field("canvas_hash"));
}
