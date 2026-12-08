//! Replay: rebuild a canvas from a log alone, and check the log was honest.
//!
//! This is rule 2, the one invariant. The algorithm is the one in `docs/SPEC.md`: collect the
//! seqs that an `undo` targets, then apply every other op in order. It shares `tools::apply`
//! with the live loop, but nothing else: the live loop *restores* pixels on undo while replay
//! *skips* the op, so agreement between them is a real test and not the same code run twice.

use std::collections::HashSet;

use std::path::Path;

use crate::assets;
use crate::canvas::Canvas;
use crate::error::{Error, Result};
use crate::log::{Body, Event};
use crate::palette::Palette;
use crate::tools::{self, Outcome};

#[derive(Debug)]
pub struct Replayed {
    pub canvas: Canvas,
    pub hash: String,
    pub ops_applied: usize,
    pub ops_undone: usize,
    /// Whether the log ends with `sitting.end`. A log from a crashed run replays but is not
    /// complete, and the caller should say so.
    pub complete: bool,
}

/// Rebuild the canvas from `events`. A log that stamps a published asset also needs `library`,
/// the folder those assets are in, because a stamp copies from a file; the log carries a hash of
/// each source and replay refuses to go on if the library's copy is not the one that was used.
pub fn replay(events: &[Event], palette: &Palette, library: Option<&Path>) -> Result<Replayed> {
    let Some(Event {
        body:
            Body::SittingStart {
                palette: logged,
                canvas: spec,
                ..
            },
        ..
    }) = events.first()
    else {
        return Err(Error::Replay("a log must begin with sitting.start".into()));
    };

    if logged.hash != palette.hash {
        return Err(Error::Replay(format!(
            "the log was painted against palette {} v{} ({}), not this one: {} v{} ({})",
            logged.name, logged.version, logged.hash, palette.name, palette.version, palette.hash
        )));
    }

    let undone = undone_ops(events)?;

    let mut canvas = Canvas::blank(spec.width, spec.height)?;
    let mut applied = 0;
    for event in events {
        let Body::Op {
            tool,
            args,
            digest,
            source,
        } = &event.body
        else {
            continue;
        };
        if undone.contains(&event.seq) {
            continue;
        }
        let call = tools::parse(tool, args).map_err(|r| {
            Error::Replay(format!(
                "op seq {} is not a tool call: {}",
                event.seq,
                r.detail()
            ))
        })?;
        let stamped = call
            .stamp_source()
            .map(|id| load_source(library, id, source.as_deref(), event.seq))
            .transpose()?;
        match tools::apply_with(&mut canvas, palette, &call, stamped.as_ref()) {
            Ok(Outcome::Mutated { .. }) => {}
            Ok(Outcome::Observed(_)) => {
                return Err(Error::Replay(format!(
                    "op seq {} did not change the canvas",
                    event.seq
                )));
            }
            Err(r) => {
                return Err(Error::Replay(format!(
                    "op seq {} does not apply on replay: {}",
                    event.seq,
                    r.detail()
                )));
            }
        }
        // Each op carries the hash the live canvas had right after it. Matching it here, op by
        // op, finds the first place a replay drifts instead of only noticing at the end.
        if canvas.hash() != *digest {
            return Err(Error::Replay(format!(
                "op seq {} replays to canvas {} but the log recorded {digest}",
                event.seq,
                canvas.hash()
            )));
        }
        applied += 1;
    }

    let hash = canvas.hash();
    let complete = match events.last().map(|e| &e.body) {
        Some(Body::SittingEnd { canvas_hash, .. }) => {
            if *canvas_hash != hash {
                return Err(Error::Replay(format!(
                    "the log ends at canvas {canvas_hash} but replay produced {hash}"
                )));
            }
            true
        }
        _ => false,
    };

    Ok(Replayed {
        canvas,
        hash,
        ops_applied: applied,
        ops_undone: undone.len(),
        complete,
    })
}

/// Fetch the asset a stamp copied from, and check it is the one the log says was used.
fn load_source(
    library: Option<&Path>,
    id: &str,
    logged_hash: Option<&str>,
    seq: u64,
) -> Result<Canvas> {
    let Some(library) = library else {
        return Err(Error::Replay(format!(
            "op seq {seq} stamps `{id}`, so replay needs the asset library to read it from"
        )));
    };
    let canvas = assets::load(library, id).map_err(|e| {
        Error::Replay(format!(
            "op seq {seq} stamps `{id}`, which cannot be read: {e}"
        ))
    })?;
    match logged_hash {
        Some(hash) if hash == canvas.hash() => Ok(canvas),
        Some(hash) => Err(Error::Replay(format!(
            "op seq {seq} stamped `{id}` as {hash}, but the library's `{id}` is {}: it is not the same asset",
            canvas.hash()
        ))),
        None => Err(Error::Replay(format!(
            "op seq {seq} stamps `{id}` but the log recorded no hash for its source"
        ))),
    }
}

/// The seqs that an `undo` reverts, checking each undo is one the rules allow: it must target
/// the most recent op, and no op may be undone twice. A log that breaks this was not written by
/// this loop, and replaying it as if it were would hide that.
fn undone_ops(events: &[Event]) -> Result<HashSet<u64>> {
    let mut undone = HashSet::new();
    let mut last_op = None;
    for event in events {
        match &event.body {
            Body::Op { .. } => last_op = Some(event.seq),
            // The guard has a side effect: `insert` runs only when the target is the latest op,
            // because `||` short-circuits. A guard that fails falls through to `_ => {}`, which is
            // the legal-undo case.
            Body::Undo { target } if last_op != Some(*target) || !undone.insert(*target) => {
                return Err(Error::Replay(format!(
                    "undo at seq {} targets {target}, which is not the most recent un-undone op",
                    event.seq
                )));
            }
            _ => {}
        }
    }
    Ok(undone)
}
