//! The palette: the only colours that may exist on a canvas.
//!
//! The file is vendored from Rig (K31) and loaded as-is. The loader is strict on purpose: a
//! palette with a duplicate name or a ramp that points at a colour that is not there would make
//! every later check measure the wrong thing, so it is refused here, loudly, once.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use serde::Deserialize;

use crate::canvas::EMPTY;
use crate::error::{Error, Result};
use crate::hash::sha256_hex;

#[derive(Deserialize)]
struct PaletteFile {
    name: String,
    version: u32,
    #[serde(default)]
    status: String,
    colours: Vec<ColourEntry>,
    #[serde(default)]
    ramps: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize)]
struct ColourEntry {
    name: String,
    hex: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Colour {
    pub name: String,
    pub rgb: [u8; 3],
}

impl Colour {
    /// How light the colour is, 0 to 255, by Rec. 709 weights. Integer arithmetic with rounding,
    /// so the number is identical on every machine.
    pub fn luminance(&self) -> u8 {
        let [r, g, b] = self.rgb.map(u32::from);
        ((2126 * r + 7152 * g + 722 * b + 5000) / 10_000) as u8
    }

    /// HSV value: the brightest channel, 0 to 255.
    pub fn value(&self) -> u8 {
        self.rgb.into_iter().max().unwrap_or(0)
    }

    /// HSV hue in whole degrees, 0 to 359, rounded down. A grey has no hue and reads as 0.
    pub fn hue(&self) -> u16 {
        let [r, g, b] = self.rgb.map(i32::from);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let span = max - min;
        if span == 0 {
            return 0;
        }
        // `div_euclid` rounds down, where `/` truncates toward zero. For the small negative
        // numbers just below red that is the difference between 359 and 0.
        let degrees = if max == r {
            (60 * (g - b)).div_euclid(span)
        } else if max == g {
            120 + (60 * (b - r)).div_euclid(span)
        } else {
            240 + (60 * (r - g)).div_euclid(span)
        };
        degrees.rem_euclid(360) as u16
    }
}

#[derive(Debug)]
pub struct Palette {
    pub name: String,
    pub version: u32,
    /// `PROPOSAL` or `final`. Recorded so an asset painted against a stand-in can be told apart.
    pub status: String,
    /// SHA-256 of the file's bytes, for the log and, later, the manifest (K31).
    pub hash: String,
    colours: Vec<Colour>,
    by_name: HashMap<String, u8>,
    ramps: BTreeMap<String, Vec<u8>>,
}

impl Palette {
    pub fn load(path: &Path) -> Result<Palette> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| Error::io(format!("cannot read palette {}", path.display()), e))?;
        Palette::from_json(&text)
    }

    pub fn from_json(text: &str) -> Result<Palette> {
        let file: PaletteFile =
            serde_json::from_str(text).map_err(|e| Error::json("palette is not valid JSON", e))?;

        // A canvas pixel is one byte and `EMPTY` is spoken for, so there are 255 usable indices.
        if file.colours.is_empty() || file.colours.len() >= usize::from(EMPTY) {
            return Err(Error::Palette(format!(
                "needs between 1 and {} colours, found {}",
                EMPTY - 1,
                file.colours.len()
            )));
        }

        let mut colours = Vec::with_capacity(file.colours.len());
        let mut by_name = HashMap::new();
        for (index, entry) in file.colours.iter().enumerate() {
            let rgb = parse_hex(&entry.hex).ok_or_else(|| {
                Error::Palette(format!(
                    "colour `{}` has hex `{}`, expected #RRGGBB",
                    entry.name, entry.hex
                ))
            })?;
            if entry.name == "empty" {
                // The tools read `empty` as "no pixel", so a real colour of that name would
                // be unreachable and, worse, silently mean something else.
                return Err(Error::Palette(
                    "`empty` is reserved and cannot be a colour name".into(),
                ));
            }
            // The length check above guarantees `index` fits in a u8.
            if by_name.insert(entry.name.clone(), index as u8).is_some() {
                return Err(Error::Palette(format!(
                    "colour name `{}` appears twice",
                    entry.name
                )));
            }
            colours.push(Colour {
                name: entry.name.clone(),
                rgb,
            });
        }

        let mut ramps = BTreeMap::new();
        for (ramp, names) in &file.ramps {
            let mut steps = Vec::with_capacity(names.len());
            for name in names {
                let index = by_name.get(name).ok_or_else(|| {
                    Error::Palette(format!(
                        "ramp `{ramp}` names `{name}`, which is not a colour"
                    ))
                })?;
                steps.push(*index);
            }
            ramps.insert(ramp.clone(), steps);
        }

        Ok(Palette {
            name: file.name,
            version: file.version,
            status: file.status,
            hash: sha256_hex(&[text.as_bytes()]),
            colours,
            by_name,
            ramps,
        })
    }

    pub fn len(&self) -> usize {
        self.colours.len()
    }

    pub fn is_empty(&self) -> bool {
        self.colours.is_empty()
    }

    pub fn index_of(&self, name: &str) -> Option<u8> {
        self.by_name.get(name).copied()
    }

    pub fn colour(&self, index: u8) -> Option<&Colour> {
        self.colours.get(usize::from(index))
    }

    pub fn ramp(&self, name: &str) -> Option<&[u8]> {
        self.ramps.get(name).map(Vec::as_slice)
    }

    /// Every ramp, by name, in alphabetical order.
    pub fn ramps(&self) -> impl Iterator<Item = (&str, &[u8])> {
        self.ramps
            .iter()
            .map(|(name, steps)| (name.as_str(), steps.as_slice()))
    }
}

fn parse_hex(hex: &str) -> Option<[u8; 3]> {
    let digits = hex.strip_prefix('#')?;
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    let channel = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    const TINY: &str = r##"{
        "name": "tiny", "version": 1, "status": "PROPOSAL",
        "colours": [{"name":"a","hex":"#000000"},{"name":"b","hex":"#FFFFFF"}],
        "ramps": {"greys": ["a","b"]}
    }"##;

    #[test]
    fn loads_the_real_vendored_palette() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("palettes/dusk-salvage.json");
        let palette = Palette::load(&path).expect("the vendored palette must load");
        assert_eq!(palette.name, "dusk-salvage");
        assert_eq!(palette.len(), 58, "K32: eleven ramps, 58 colours");
        assert_eq!(palette.ramp("stone").map(<[u8]>::len), Some(6));
        assert!(palette.index_of("rust").is_some());
    }

    #[test]
    fn indices_follow_file_order_and_resolve_both_ways() {
        let palette = Palette::from_json(TINY).unwrap();
        assert_eq!(palette.index_of("a"), Some(0));
        assert_eq!(palette.index_of("b"), Some(1));
        assert_eq!(palette.colour(1).unwrap().rgb, [255, 255, 255]);
        assert_eq!(palette.index_of("c"), None);
        assert_eq!(palette.ramp("greys"), Some(&[0u8, 1][..]));
    }

    #[test]
    fn refuses_a_duplicate_name() {
        let text = TINY.replace(r#""name":"b""#, r#""name":"a""#);
        assert!(matches!(Palette::from_json(&text), Err(Error::Palette(_))));
    }

    #[test]
    fn refuses_a_ramp_that_names_a_missing_colour() {
        let text = TINY.replace(r#"["a","b"]"#, r#"["a","zzz"]"#);
        assert!(matches!(Palette::from_json(&text), Err(Error::Palette(_))));
    }

    fn colour(hex: &str) -> Colour {
        Colour {
            name: "x".into(),
            rgb: parse_hex(hex).unwrap(),
        }
    }

    #[test]
    fn luminance_is_zero_for_black_255_for_white_and_green_outweighs_blue() {
        assert_eq!(colour("#000000").luminance(), 0);
        assert_eq!(colour("#FFFFFF").luminance(), 255);
        assert!(colour("#00FF00").luminance() > colour("#0000FF").luminance());
    }

    #[test]
    fn hue_follows_the_colour_wheel_and_greys_have_none() {
        assert_eq!(colour("#FF0000").hue(), 0);
        assert_eq!(colour("#00FF00").hue(), 120);
        assert_eq!(colour("#0000FF").hue(), 240);
        assert_eq!(colour("#FFFF00").hue(), 60);
        assert_eq!(colour("#FF00FF").hue(), 300);
        assert_eq!(colour("#808080").hue(), 0);
        assert_eq!(
            colour("#FF0001").hue(),
            359,
            "just under red wraps round to the top"
        );
    }

    #[test]
    fn value_is_the_brightest_channel() {
        assert_eq!(colour("#102030").value(), 0x30);
    }

    #[test]
    fn refuses_a_colour_named_empty() {
        let text = TINY.replace(r#""name":"b""#, r#""name":"empty""#);
        assert!(matches!(Palette::from_json(&text), Err(Error::Palette(_))));
    }

    #[test]
    fn refuses_a_bad_hex() {
        let text = TINY.replace("#FFFFFF", "#FFF");
        assert!(matches!(Palette::from_json(&text), Err(Error::Palette(_))));
    }

    #[test]
    fn the_hash_is_of_the_bytes_so_any_edit_changes_it() {
        let a = Palette::from_json(TINY).unwrap();
        let b = Palette::from_json(&TINY.replace("tiny", "tinz")).unwrap();
        assert_ne!(a.hash, b.hash);
    }
}
