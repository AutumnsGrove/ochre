//! The tool surface for milestone 0: `px`, `rect` and `probe`.
//!
//! A painter hands us a tool name and untyped JSON. `parse` turns that into a typed `Call` or a
//! `Refusal`; `apply` runs a `Call` against the canvas. Nothing here decides anything for the
//! painter (rule 4): `rect` fills exactly the rectangle it was given and `px` sets exactly one
//! pixel. `undo` and `done` are not here because they are about the sitting, not the canvas.

use serde::Deserialize;
use serde_json::Value;

use crate::canvas::{Canvas, EMPTY};
use crate::palette::Palette;

/// A tool call that has been understood.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Call {
    Px {
        x: u32,
        y: u32,
        c: String,
    },
    Rect {
        x: u32,
        y: u32,
        w: u32,
        h: u32,
        c: String,
    },
    Probe {
        x: u32,
        y: u32,
    },
}

impl Call {
    /// Whether this call changes the canvas, which decides whether the log calls it an `op`
    /// or a `read`.
    pub fn mutates(&self) -> bool {
        !matches!(self, Call::Probe { .. })
    }
}

// One args struct per tool. `deny_unknown_fields` is the point: a painter that writes
// `"colour"` for `"c"` is told so, rather than having the field silently dropped.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PxArgs {
    x: u32,
    y: u32,
    c: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RectArgs {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    c: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProbeArgs {
    x: u32,
    y: u32,
}

/// A tool call the studio will not perform. Every refusal is logged (K17), with a stable
/// `reason` code the painter and the replay can both rely on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    UnknownTool(String),
    BadArgs(String),
    UnknownColour(String),
    OutOfBounds(String),
}

impl Refusal {
    pub fn reason(&self) -> &'static str {
        match self {
            Refusal::UnknownTool(_) => "unknown_tool",
            Refusal::BadArgs(_) => "bad_args",
            Refusal::UnknownColour(_) => "unknown_colour",
            Refusal::OutOfBounds(_) => "out_of_bounds",
        }
    }

    pub fn detail(&self) -> &str {
        match self {
            Refusal::UnknownTool(d)
            | Refusal::BadArgs(d)
            | Refusal::UnknownColour(d)
            | Refusal::OutOfBounds(d) => d,
        }
    }
}

/// What a successful call did.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The canvas changed. `previous` holds `(position, old value)` for every pixel written,
    /// which is all a one-step undo needs.
    Mutated { previous: Vec<(usize, u8)> },
    /// The canvas did not change. The string is what the painter was shown.
    Observed(String),
}

pub fn parse(tool: &str, args: &Value) -> Result<Call, Refusal> {
    // `from_value` takes ownership, so each arm clones the (tiny) args. Cheap, and it keeps the
    // caller's copy intact for the log.
    fn args_of<T: for<'de> Deserialize<'de>>(tool: &str, args: &Value) -> Result<T, Refusal> {
        serde_json::from_value(args.clone())
            .map_err(|e| Refusal::BadArgs(format!("`{tool}` arguments: {e}")))
    }

    match tool {
        "px" => {
            let a: PxArgs = args_of(tool, args)?;
            Ok(Call::Px {
                x: a.x,
                y: a.y,
                c: a.c,
            })
        }
        "rect" => {
            let a: RectArgs = args_of(tool, args)?;
            if a.w == 0 || a.h == 0 {
                return Err(Refusal::BadArgs(
                    "`rect` needs w and h of at least 1".into(),
                ));
            }
            Ok(Call::Rect {
                x: a.x,
                y: a.y,
                w: a.w,
                h: a.h,
                c: a.c,
            })
        }
        "probe" => {
            let a: ProbeArgs = args_of(tool, args)?;
            Ok(Call::Probe { x: a.x, y: a.y })
        }
        other => Err(Refusal::UnknownTool(format!(
            "there is no tool called `{other}`"
        ))),
    }
}

/// Run a call. Every refusal is decided before the first pixel is touched, so a refused call
/// never leaves a half-painted canvas behind.
pub fn apply(canvas: &mut Canvas, palette: &Palette, call: &Call) -> Result<Outcome, Refusal> {
    match call {
        Call::Px { x, y, c } => {
            let colour = colour_index(palette, c)?;
            let index = canvas
                .index(*x, *y)
                .ok_or_else(|| out_of_bounds(canvas, *x, *y))?;
            let old = canvas.set_index(index, colour);
            Ok(Outcome::Mutated {
                previous: vec![(index, old)],
            })
        }
        Call::Rect { x, y, w, h, c } => {
            let colour = colour_index(palette, c)?;
            // u64, so a huge `x + w` is a refusal and not an overflow.
            let right = u64::from(*x) + u64::from(*w);
            let bottom = u64::from(*y) + u64::from(*h);
            if right > u64::from(canvas.width()) || bottom > u64::from(canvas.height()) {
                return Err(Refusal::OutOfBounds(format!(
                    "rect {w}x{h} at ({x}, {y}) does not fit a {}x{} canvas",
                    canvas.width(),
                    canvas.height()
                )));
            }
            let mut previous = Vec::with_capacity((*w as usize) * (*h as usize));
            for row in *y..*y + *h {
                for col in *x..*x + *w {
                    // In bounds by the check above.
                    if let Some(index) = canvas.index(col, row) {
                        previous.push((index, canvas.set_index(index, colour)));
                    }
                }
            }
            Ok(Outcome::Mutated { previous })
        }
        Call::Probe { x, y } => {
            let value = canvas
                .get(*x, *y)
                .ok_or_else(|| out_of_bounds(canvas, *x, *y))?;
            Ok(Outcome::Observed(describe(palette, value)))
        }
    }
}

fn colour_index(palette: &Palette, name: &str) -> Result<u8, Refusal> {
    palette.index_of(name).ok_or_else(|| {
        Refusal::UnknownColour(format!("`{name}` is not in the {} palette", palette.name))
    })
}

fn out_of_bounds(canvas: &Canvas, x: u32, y: u32) -> Refusal {
    Refusal::OutOfBounds(format!(
        "({x}, {y}) is off a {}x{} canvas",
        canvas.width(),
        canvas.height()
    ))
}

/// What `probe` tells the painter about a pixel: a colour name, `empty`, or, for a canvas that
/// was loaded rather than painted, an index the palette does not have.
fn describe(palette: &Palette, value: u8) -> String {
    if value == EMPTY {
        return "empty".to_string();
    }
    match palette.colour(value) {
        Some(colour) => colour.name.clone(),
        None => format!("off-palette({value})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn palette() -> Palette {
        Palette::from_json(
            r##"{"name":"t","version":1,"colours":[
                {"name":"a","hex":"#000000"},{"name":"b","hex":"#111111"}]}"##,
        )
        .unwrap()
    }

    fn call(tool: &str, args: Value) -> Call {
        parse(tool, &args).expect("should parse")
    }

    #[test]
    fn px_sets_one_pixel_and_reports_what_was_there() {
        let (mut canvas, palette) = (Canvas::blank(4, 4).unwrap(), palette());
        let outcome = apply(
            &mut canvas,
            &palette,
            &call("px", json!({"x":1,"y":2,"c":"b"})),
        )
        .unwrap();
        assert_eq!(canvas.get(1, 2), Some(1));
        assert_eq!(
            outcome,
            Outcome::Mutated {
                previous: vec![(9, EMPTY)]
            }
        );
    }

    #[test]
    fn rect_fills_exactly_the_rectangle() {
        let (mut canvas, palette) = (Canvas::blank(4, 4).unwrap(), palette());
        apply(
            &mut canvas,
            &palette,
            &call("rect", json!({"x":1,"y":1,"w":2,"h":2,"c":"a"})),
        )
        .unwrap();
        let painted = canvas.pixels().iter().filter(|&&p| p == 0).count();
        assert_eq!(painted, 4);
        assert_eq!(canvas.get(1, 1), Some(0));
        assert_eq!(canvas.get(2, 2), Some(0));
        assert_eq!(canvas.get(3, 3), Some(EMPTY));
    }

    #[test]
    fn a_refusal_leaves_the_canvas_untouched() {
        let (mut canvas, palette) = (Canvas::blank(4, 4).unwrap(), palette());
        let before = canvas.hash();
        let too_wide = call("rect", json!({"x":2,"y":0,"w":3,"h":1,"c":"a"}));
        assert_eq!(
            apply(&mut canvas, &palette, &too_wide)
                .unwrap_err()
                .reason(),
            "out_of_bounds"
        );
        let bad_colour = call("px", json!({"x":0,"y":0,"c":"nope"}));
        assert_eq!(
            apply(&mut canvas, &palette, &bad_colour)
                .unwrap_err()
                .reason(),
            "unknown_colour"
        );
        assert_eq!(canvas.hash(), before);
    }

    #[test]
    fn a_huge_rect_is_a_refusal_not_an_overflow() {
        let (mut canvas, palette) = (Canvas::blank(4, 4).unwrap(), palette());
        let huge = call(
            "rect",
            json!({"x":u32::MAX,"y":0,"w":u32::MAX,"h":1,"c":"a"}),
        );
        assert_eq!(
            apply(&mut canvas, &palette, &huge).unwrap_err().reason(),
            "out_of_bounds"
        );
    }

    #[test]
    fn parse_refuses_unknown_tools_unknown_fields_and_empty_rects() {
        assert_eq!(
            parse("fill", &json!({})).unwrap_err().reason(),
            "unknown_tool"
        );
        assert_eq!(
            parse("px", &json!({"x":0,"y":0,"colour":"a"}))
                .unwrap_err()
                .reason(),
            "bad_args"
        );
        assert_eq!(
            parse("px", &json!({"x":-1,"y":0,"c":"a"}))
                .unwrap_err()
                .reason(),
            "bad_args"
        );
        assert_eq!(
            parse("rect", &json!({"x":0,"y":0,"w":0,"h":1,"c":"a"}))
                .unwrap_err()
                .reason(),
            "bad_args"
        );
    }

    #[test]
    fn probe_reads_without_changing_anything() {
        let (mut canvas, palette) = (Canvas::blank(2, 2).unwrap(), palette());
        apply(
            &mut canvas,
            &palette,
            &call("px", json!({"x":0,"y":0,"c":"b"})),
        )
        .unwrap();
        let before = canvas.hash();
        let seen = apply(&mut canvas, &palette, &call("probe", json!({"x":0,"y":0}))).unwrap();
        assert_eq!(seen, Outcome::Observed("b".into()));
        let blank = apply(&mut canvas, &palette, &call("probe", json!({"x":1,"y":1}))).unwrap();
        assert_eq!(blank, Outcome::Observed("empty".into()));
        assert_eq!(canvas.hash(), before);
        assert!(!call("probe", json!({"x":0,"y":0})).mutates());
    }
}
