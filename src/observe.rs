//! Plain-text descriptions the painter reads: the palette, the canvas.
//!
//! These are facts and no advice (rule 4). Every list is in a fixed order, because the text is
//! hashed into the log and the same palette must always read the same way.

use crate::canvas::Canvas;
use crate::palette::Palette;

/// The palette as the painter sees it: each ramp, darkest to lightest by luminance, with the
/// number next to every name. Ordering by luminance rather than by file order is the point of
/// the tool, since a ramp's rungs are only useful if you can tell which is lighter.
pub fn describe_palette(palette: &Palette) -> String {
    let mut out = format!(
        "palette {} v{} ({}): {} colours. Each line is a ramp, darkest to lightest, with luminance 0-255.\n",
        palette.name,
        palette.version,
        if palette.status.is_empty() {
            "no status"
        } else {
            &palette.status
        },
        palette.len()
    );
    let by_luminance = |indices: &[u8]| -> String {
        let mut sorted: Vec<u8> = indices.to_vec();
        // Stable, so equal luminances keep the order the file gave them.
        sorted.sort_by_key(|&i| palette.colour(i).map_or(0, |c| c.luminance()));
        sorted
            .iter()
            .filter_map(|&i| palette.colour(i))
            .map(|c| format!("{} {}", c.name, c.luminance()))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut any_ramp = false;
    for (name, steps) in palette.ramps() {
        any_ramp = true;
        out.push_str(&format!("{name}: {}\n", by_luminance(steps)));
    }
    if !any_ramp {
        let all: Vec<u8> = (0..palette.len() as u8).collect();
        out.push_str(&format!("colours: {}\n", by_luminance(&all)));
    }
    out.push_str("empty: no pixel. Painting `empty` takes a pixel back to nothing.\n");
    out
}

pub fn describe_canvas(canvas: &Canvas, palette: &Palette) -> String {
    format!(
        "canvas {}x{}, palette {} v{} ({} colours in {} ramps)",
        canvas.width(),
        canvas.height(),
        palette.name,
        palette.version,
        palette.len(),
        palette.ramps().count()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette(json: &str) -> Palette {
        Palette::from_json(json).unwrap()
    }

    #[test]
    fn a_ramp_is_listed_by_luminance_whatever_order_the_file_gave() {
        let p = palette(
            r##"{"name":"t","version":3,"status":"final","colours":[
                {"name":"light","hex":"#FFFFFF"},{"name":"dark","hex":"#000000"},{"name":"mid","hex":"#808080"}],
                "ramps":{"greys":["light","dark","mid"]}}"##,
        );
        let text = describe_palette(&p);
        assert!(
            text.contains("greys: dark 0, mid 128, light 255\n"),
            "{text}"
        );
        assert!(
            text.starts_with("palette t v3 (final): 3 colours"),
            "{text}"
        );
        assert!(text.contains("empty: no pixel"));
    }

    #[test]
    fn a_palette_with_no_ramps_lists_every_colour() {
        let p = palette(
            r##"{"name":"t","version":1,"colours":[{"name":"b","hex":"#FFFFFF"},{"name":"a","hex":"#000000"}]}"##,
        );
        assert!(describe_palette(&p).contains("colours: a 0, b 255\n"));
    }

    #[test]
    fn the_description_is_the_same_every_time() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("palettes/dusk-salvage.json");
        let p = Palette::load(&path).unwrap();
        assert_eq!(describe_palette(&p), describe_palette(&p));
        assert!(describe_palette(&p).contains("stone: "));
    }

    #[test]
    fn the_canvas_line_names_size_and_palette() {
        let p = palette(r##"{"name":"t","version":1,"colours":[{"name":"a","hex":"#000000"}]}"##);
        let c = Canvas::blank(16, 8).unwrap();
        assert_eq!(
            describe_canvas(&c, &p),
            "canvas 16x8, palette t v1 (1 colours in 0 ramps)"
        );
    }
}
