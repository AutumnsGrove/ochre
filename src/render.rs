//! Turning a canvas into pictures: the two views `look` returns.
//!
//! - **zoom**: the canvas magnified with nearest-neighbour, for checking single pixels. Empty
//!   pixels show as a faint checkerboard so "nothing here" can be told apart from "painted a
//!   colour close to the ground".
//! - **frame**: the asset at its true size, on its ground colour, inside the project's
//!   320x180 screen (K26). This is the one that matters: it shows how small the thing really is.
//!
//! Everything is integer arithmetic over palette indices, so a picture is a pure function of
//! the canvas and the palette. The log records a hash of the pixels, not of the PNG file,
//! because a PNG encoder is free to compress the same pixels differently between versions.

use crate::canvas::{Canvas, EMPTY};
use crate::error::{Error, Result};
use crate::palette::Palette;

/// The project canvas, K26. The frame is never smaller than this.
pub const FRAME_WIDTH: u32 = 320;
pub const FRAME_HEIGHT: u32 = 180;

/// The largest zoom the painter may ask for, and the longest side an image may have. Together
/// they keep one `look` from producing a picture too big to be useful or to hold.
pub const MAX_ZOOM: u32 = 32;
pub const MAX_SIDE: u32 = 4096;

/// A pixel that is neither empty nor in the palette. It cannot come from painting, only from a
/// canvas loaded from a file, and it is drawn loudly so nobody can miss it.
const OFF_PALETTE: [u8; 3] = [255, 0, 255];

/// The two greys of the empty-pixel checkerboard.
const CHECKER: [[u8; 3]; 2] = [[0x58, 0x58, 0x58], [0x68, 0x68, 0x68]];

/// What to fill the frame with when a brief names no ground and the palette has no `ground`
/// ramp: a neutral mid-grey, so nothing about the asset's colours is flattered.
const NEUTRAL_GROUND: [u8; 3] = [0x80, 0x80, 0x80];

/// An RGB8 picture: three bytes a pixel, rows top to bottom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
}

impl Image {
    fn filled(width: u32, height: u32, colour: [u8; 3]) -> Image {
        let rgb = colour
            .iter()
            .copied()
            .cycle()
            .take((width * height * 3) as usize)
            .collect();
        Image { width, height, rgb }
    }

    fn put(&mut self, x: u32, y: u32, colour: [u8; 3]) {
        let at = ((y * self.width + x) * 3) as usize;
        self.rgb[at..at + 3].copy_from_slice(&colour);
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 3] {
        let at = ((y * self.width + x) * 3) as usize;
        [self.rgb[at], self.rgb[at + 1], self.rgb[at + 2]]
    }
}

/// The colour a canvas value is drawn as, or `None` for an empty pixel.
fn colour_of(palette: &Palette, value: u8) -> Option<[u8; 3]> {
    if value == EMPTY {
        return None;
    }
    Some(palette.colour(value).map_or(OFF_PALETTE, |c| c.rgb))
}

/// The side length the zoom would have for this canvas, or `None` if it is too big to show.
pub fn zoomed_side(canvas: &Canvas, factor: u32) -> Option<(u32, u32)> {
    let w = canvas.width().checked_mul(factor)?;
    let h = canvas.height().checked_mul(factor)?;
    (w <= MAX_SIDE && h <= MAX_SIDE).then_some((w, h))
}

/// The zoom to use when the painter does not say: the biggest of 8, 4, 2 and 1 that fits.
pub fn default_zoom(canvas: &Canvas) -> u32 {
    [8, 4, 2, 1]
        .into_iter()
        .find(|&z| zoomed_side(canvas, z).is_some())
        .unwrap_or(1)
}

/// The canvas magnified by a whole number. The caller has checked `zoomed_side`.
pub fn zoom(canvas: &Canvas, palette: &Palette, factor: u32) -> Image {
    let mut image = Image::filled(
        canvas.width() * factor,
        canvas.height() * factor,
        CHECKER[0],
    );
    for y in 0..canvas.height() {
        for x in 0..canvas.width() {
            let value = canvas.get(x, y).unwrap_or(EMPTY);
            // Empty cells alternate by source pixel, so the checker is the size of a pixel.
            let colour = colour_of(palette, value).unwrap_or(CHECKER[((x + y) % 2) as usize]);
            for dy in 0..factor {
                for dx in 0..factor {
                    image.put(x * factor + dx, y * factor + dy, colour);
                }
            }
        }
    }
    image
}

/// The asset at true size, centred on the ground inside the project screen. A canvas bigger
/// than the screen makes the frame bigger to fit it: an asset is never shrunk to suit a view.
pub fn frame(canvas: &Canvas, palette: &Palette, ground: [u8; 3]) -> Image {
    let width = FRAME_WIDTH.max(canvas.width());
    let height = FRAME_HEIGHT.max(canvas.height());
    let mut image = Image::filled(width, height, ground);
    let (left, top) = ((width - canvas.width()) / 2, (height - canvas.height()) / 2);
    for y in 0..canvas.height() {
        for x in 0..canvas.width() {
            let value = canvas.get(x, y).unwrap_or(EMPTY);
            // An empty pixel is left as ground: that is what it will be in the game.
            if let Some(colour) = colour_of(palette, value) {
                image.put(left + x, top + y, colour);
            }
        }
    }
    image
}

/// The colour the frame is filled with, from the ground the brief declared.
///
/// A name may be a ramp, which gives its middle colour by luminance, or a single colour. Only
/// the first name is used: the frame has one fill. With no names it is the palette's `ground`
/// ramp if there is one, and neutral grey if there is not.
pub fn ground_colour(palette: &Palette, names: &[String]) -> Result<[u8; 3]> {
    let by_luminance = |indices: &[u8]| -> Option<[u8; 3]> {
        let mut sorted = indices.to_vec();
        sorted.sort_by_key(|&i| palette.colour(i).map_or(0, |c| c.luminance()));
        sorted
            .get(sorted.len() / 2)
            .and_then(|&i| palette.colour(i))
            .map(|c| c.rgb)
    };
    match names.first() {
        None => Ok(palette
            .ramp("ground")
            .and_then(by_luminance)
            .unwrap_or(NEUTRAL_GROUND)),
        Some(name) => {
            if let Some(rgb) = palette.ramp(name).and_then(by_luminance) {
                return Ok(rgb);
            }
            palette
                .index_of(name)
                .and_then(|i| palette.colour(i))
                .map(|c| c.rgb)
                .ok_or_else(|| {
                    Error::Script(format!(
                        "ground `{name}` is neither a ramp nor a colour in the {} palette",
                        palette.name
                    ))
                })
        }
    }
}

/// Encode as an 8-bit RGB PNG.
pub fn encode_png(image: &Image) -> Result<Vec<u8>> {
    let png_error = |e: png::EncodingError| Error::Canvas(format!("cannot encode a PNG: {e}"));
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, image.width, image.height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(png_error)?;
    writer.write_image_data(&image.rgb).map_err(png_error)?;
    // `finish`, not a drop: dropping a `Writer` swallows a failure to write the last chunk.
    writer.finish().map_err(png_error)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette() -> Palette {
        Palette::from_json(
            r##"{"name":"t","version":1,"colours":[
                {"name":"a","hex":"#102030"},{"name":"b","hex":"#FF0000"},{"name":"mid","hex":"#404040"},
                {"name":"lo","hex":"#000000"},{"name":"hi","hex":"#FFFFFF"}],
                "ramps":{"ground":["hi","lo","mid"]}}"##,
        )
        .unwrap()
    }

    fn canvas_2x2() -> Canvas {
        // a, empty / empty, b
        Canvas::from_pixels(2, 2, vec![0, EMPTY, EMPTY, 1]).unwrap()
    }

    #[test]
    fn zoom_magnifies_each_pixel_into_a_square_of_its_colour() {
        let image = zoom(&canvas_2x2(), &palette(), 3);
        assert_eq!((image.width, image.height), (6, 6));
        for (x, y) in [(0, 0), (2, 2), (1, 1)] {
            assert_eq!(image.pixel(x, y), [0x10, 0x20, 0x30], "({x}, {y})");
        }
        for (x, y) in [(3, 3), (5, 5), (3, 5)] {
            assert_eq!(image.pixel(x, y), [0xFF, 0, 0], "({x}, {y})");
        }
    }

    #[test]
    fn empty_pixels_show_as_a_checkerboard_one_source_pixel_big() {
        let image = zoom(&canvas_2x2(), &palette(), 2);
        // Source (1, 0) and (0, 1) are empty and both have x + y = 1, so both get the second grey.
        assert_eq!(image.pixel(2, 0), CHECKER[1]);
        assert_eq!(image.pixel(0, 2), CHECKER[1]);
        let blank = zoom(&Canvas::blank(2, 1).unwrap(), &palette(), 1);
        assert_eq!(blank.pixel(0, 0), CHECKER[0]);
        assert_eq!(blank.pixel(1, 0), CHECKER[1]);
    }

    #[test]
    fn the_frame_puts_the_asset_at_true_size_in_the_middle_of_the_ground() {
        let ground = [1, 2, 3];
        let image = frame(&canvas_2x2(), &palette(), ground);
        assert_eq!((image.width, image.height), (FRAME_WIDTH, FRAME_HEIGHT));
        let (left, top) = ((FRAME_WIDTH - 2) / 2, (FRAME_HEIGHT - 2) / 2);
        assert_eq!(image.pixel(left, top), [0x10, 0x20, 0x30]);
        assert_eq!(image.pixel(left + 1, top + 1), [0xFF, 0, 0]);
        assert_eq!(
            image.pixel(left + 1, top),
            ground,
            "an empty pixel is ground"
        );
        assert_eq!(image.pixel(0, 0), ground);
        let painted = image
            .rgb
            .chunks(3)
            .filter(|p| *p != ground.as_slice())
            .count();
        assert_eq!(
            painted, 2,
            "only the two painted pixels differ from the ground"
        );
    }

    #[test]
    fn a_canvas_bigger_than_the_screen_grows_the_frame_instead_of_shrinking() {
        let big = Canvas::blank(400, 200).unwrap();
        let image = frame(&big, &palette(), [0, 0, 0]);
        assert_eq!((image.width, image.height), (400, 200));
    }

    #[test]
    fn off_palette_pixels_are_drawn_magenta() {
        let c = Canvas::from_pixels(1, 1, vec![200]).unwrap();
        assert_eq!(zoom(&c, &palette(), 1).pixel(0, 0), OFF_PALETTE);
    }

    #[test]
    fn ground_is_the_middle_of_a_named_ramp_by_luminance() {
        // The `ground` ramp is stored as hi, lo, mid; by luminance it is lo, mid, hi.
        assert_eq!(ground_colour(&palette(), &[]).unwrap(), [0x40, 0x40, 0x40]);
        assert_eq!(
            ground_colour(&palette(), &["ground".into()]).unwrap(),
            [0x40, 0x40, 0x40]
        );
        assert_eq!(
            ground_colour(&palette(), &["b".into()]).unwrap(),
            [0xFF, 0, 0]
        );
    }

    #[test]
    fn an_unknown_ground_is_an_error_and_no_ground_ramp_means_neutral_grey() {
        assert!(ground_colour(&palette(), &["lava".into()]).is_err());
        let bare = Palette::from_json(
            r##"{"name":"t","version":1,"colours":[{"name":"a","hex":"#000000"}]}"##,
        )
        .unwrap();
        assert_eq!(ground_colour(&bare, &[]).unwrap(), NEUTRAL_GROUND);
    }

    #[test]
    fn zoom_limits_and_the_default_zoom() {
        let small = Canvas::blank(16, 16).unwrap();
        assert_eq!(default_zoom(&small), 8);
        assert_eq!(zoomed_side(&small, 32), Some((512, 512)));
        let wide = Canvas::blank(1000, 100).unwrap();
        assert_eq!(default_zoom(&wide), 4, "8 would be 8000 wide");
        assert!(zoomed_side(&wide, 8).is_none());
        let huge = Canvas::blank(5000, 10).unwrap();
        assert_eq!(default_zoom(&huge), 1);
    }

    #[test]
    fn png_encoding_round_trips_through_the_decoder() {
        let image = zoom(&canvas_2x2(), &palette(), 4);
        let bytes = encode_png(&image).unwrap();
        let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        let mut reader = decoder.read_info().unwrap();
        let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut buffer).unwrap();
        assert_eq!((info.width, info.height), (image.width, image.height));
        assert_eq!(&buffer[..info.buffer_size()], image.rgb.as_slice());
    }
}
