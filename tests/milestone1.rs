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

// --- The reading tools: palette, canvas, probe, check, note, read ------------------------

/// The digest of each `read` the log recorded for `tool`, in order.
fn read_digests(log: &std::path::Path, tool: &str) -> Vec<String> {
    events_of(log)
        .into_iter()
        .filter_map(|b| match b {
            Body::Read {
                tool: t, digest, ..
            } if t == tool => Some(digest),
            _ => None,
        })
        .collect()
}

fn refusals(log: &std::path::Path) -> Vec<(String, String)> {
    events_of(log)
        .into_iter()
        .filter_map(|b| match b {
            Body::Refused { tool, reason, .. } => Some((tool, reason)),
            _ => None,
        })
        .collect()
}

#[test]
fn palette_and_canvas_are_reads_that_change_nothing() {
    let dir = scratch("m1-palette");
    let text = script(
        "{}",
        &[&step(&[
            r#"{"tool":"palette"}"#,
            r#"{"tool":"canvas","args":{}}"#,
            r#"{"tool":"palette"}"#,
            DONE,
        ])],
    );
    let (ran, log, _) = run_script(&dir, "p", &text, true);
    assert_eq!(ran.code, 0, "{}{}", ran.stdout, ran.stderr);

    let palettes = read_digests(&log, "palette");
    assert_eq!(palettes.len(), 2);
    assert_eq!(
        palettes[0], palettes[1],
        "the same palette reads the same twice"
    );
    assert_eq!(read_digests(&log, "canvas").len(), 1);

    let blank = script("{}", &[&step(&[DONE])]);
    let (b, _, _) = run_script(&dir, "blank", &blank, true);
    assert_eq!(ran.field("canvas_hash"), b.field("canvas_hash"));
    assert_eq!(replay(&log, &dir.join("r.json")).code, 0);
}

#[test]
fn the_journal_is_read_back_and_a_note_is_an_event() {
    let dir = scratch("m1-journal");
    let note = |t: &str| format!(r#"{{"tool":"note","args":{{"text":"{t}"}}}}"#);
    let read = r#"{"tool":"read","args":{"what":"journal"}}"#;
    let text = script(
        "{}",
        &[&step(&[
            read,
            &note("the lid is too dark"),
            read,
            &note("try rust-lit"),
            read,
            DONE,
        ])],
    );
    let (ran, log, _) = run_script(&dir, "j", &text, true);
    assert_eq!(ran.code, 0, "{}{}", ran.stdout, ran.stderr);

    let notes: Vec<String> = events_of(&log)
        .into_iter()
        .filter_map(|b| match b {
            Body::Note { text } => Some(text),
            _ => None,
        })
        .collect();
    assert_eq!(notes, ["the lid is too dark", "try rust-lit"]);

    // Three reads of a journal that grew twice: three different things were shown.
    let digests = read_digests(&log, "read");
    assert_eq!(digests.len(), 3);
    assert!(digests[0] != digests[1] && digests[1] != digests[2] && digests[0] != digests[2]);
}

#[test]
fn read_answers_for_brief_this_and_log_and_says_no_to_assets_and_nonsense() {
    let dir = scratch("m1-read");
    let read = |what: &str| format!(r#"{{"tool":"read","args":{{"what":"{what}"}}}}"#);
    let text = script(
        "{}",
        &[&step(&[
            &read("brief"),
            &read("this"),
            &read("log"),
            &read("assets"),
            &read("secrets"),
            r#"{"tool":"read","args":{}}"#,
            DONE,
        ])],
    );
    let (ran, log, _) = run_script(&dir, "r", &text, true);
    assert_eq!(ran.code, 0, "{}{}", ran.stdout, ran.stderr);

    assert_eq!(read_digests(&log, "read").len(), 3, "brief, this and log");
    assert_eq!(
        refusals(&log),
        [
            ("read".to_string(), "unsupported".to_string()),
            ("read".to_string(), "bad_args".to_string()),
            ("read".to_string(), "bad_args".to_string()),
        ]
    );
}

#[test]
fn what_the_brief_says_is_what_read_brief_shows() {
    let dir = scratch("m1-brief");
    let with = |brief: &str| {
        format!(
            r#"{{"sitting":"s","persona":"p","brief":"{brief}","canvas":{{"width":4,"height":4}},
                "steps":[{{"calls":[{{"tool":"read","args":{{"what":"brief"}}}},{{"tool":"done"}}]}}]}}"#
        )
    };
    let (_, log_a, _) = run_script(&dir, "a", &with("a crate"), true);
    let (_, log_b, _) = run_script(&dir, "b", &with("a cart"), true);
    assert_ne!(read_digests(&log_a, "read"), read_digests(&log_b, "read"));
}

#[test]
fn tools_that_take_no_arguments_refuse_any_and_an_empty_note_is_refused() {
    let dir = scratch("m1-noargs");
    let text = script(
        "{}",
        &[&step(&[
            r#"{"tool":"palette","args":{"ramp":"stone"}}"#,
            r#"{"tool":"check","args":{"now":true}}"#,
            r#"{"tool":"canvas","args":{"w":4}}"#,
            r#"{"tool":"note","args":{"text":"   "}}"#,
            r#"{"tool":"note","args":{}}"#,
            DONE,
        ])],
    );
    let (_, log, _) = run_script(&dir, "n", &text, true);
    let reasons: Vec<(String, String)> = refusals(&log);
    assert_eq!(
        reasons,
        [
            ("palette", "bad_args"),
            ("check", "bad_args"),
            ("canvas", "bad_args"),
            ("note", "bad_args"),
            ("note", "bad_args"),
        ]
        .map(|(t, r)| (t.to_string(), r.to_string()))
    );
}

#[test]
fn check_on_demand_logs_the_same_event_the_periodic_gate_does() {
    let dir = scratch("m1-check");
    // A 2x2 canvas with one door over a blocked mask: C6 fails whenever the gate runs.
    let text = r###"{"sitting":"s","persona":"p","brief":"","canvas":{"width":2,"height":2},
        "config":{"check_every":0},
        "layout":{"doors":[{"x":0,"y":0,"w":2,"h":1}],"walkable":["##","##"]},
        "steps":[{"calls":[{"tool":"check"},{"tool":"done"}]}]}"###;
    let (ran, log, _) = run_script(&dir, "c", text, true);
    assert_eq!(ran.code, 1, "the sitting fails its gate: {}", ran.stdout);

    let checks: Vec<(u32, Vec<String>)> = events_of(&log)
        .into_iter()
        .filter_map(|b| match b {
            Body::Check { step, failures, .. } => Some((step, failures)),
            _ => None,
        })
        .collect();
    // check_every is 0, so the only Check in the log is the one the painter asked for.
    assert_eq!(checks, [(1, vec!["C6".to_string()])]);
}

#[test]
fn probe_numbers_follow_the_palette_and_reading_a_region_is_a_read() {
    let dir = scratch("m1-probe");
    let text = script(
        "{}",
        &[&step(&[
            &px(2, 2, "rust"),
            r#"{"tool":"probe","args":{"x":2,"y":2}}"#,
            r#"{"tool":"probe","args":{"x":0,"y":0,"w":4,"h":4}}"#,
            r#"{"tool":"probe","args":{"x":0,"y":0,"w":4}}"#,
            r#"{"tool":"probe","args":{"x":14,"y":14,"w":4,"h":4}}"#,
            DONE,
        ])],
    );
    let (ran, log, _) = run_script(&dir, "p", &text, true);
    assert_eq!(ran.code, 0, "{}{}", ran.stdout, ran.stderr);
    assert_eq!(read_digests(&log, "probe").len(), 2);
    assert_eq!(
        refusals(&log),
        [
            ("probe".to_string(), "bad_args".to_string()),
            ("probe".to_string(), "out_of_bounds".to_string()),
        ]
    );
}
