//! The canvas formats, from the table in `docs/SPEC.md` § Formats and density.
//!
//! Many formats, one pixel density (K25): a format fixes how much canvas an asset gets, never
//! how big a pixel is. The sizes here are the spec's table, copied and nothing more.

use crate::render::{FRAME_HEIGHT, FRAME_WIDTH};

pub const KINDS: [&str; 6] = ["micro", "prop", "actor", "structure", "room", "map"];

/// The sizes a format allows.
pub enum Sizes {
    /// Exactly these, width by height.
    Exact(&'static [(u32, u32)]),
    /// Any size that is a multiple of this on both sides. The grid cell is still open (O1);
    /// 8 is the spec's provisional answer, since every fixed format is a multiple of 8.
    MultiplesOf(u32),
}

pub fn sizes(kind: &str) -> Option<Sizes> {
    Some(match kind {
        "micro" => Sizes::Exact(&[(8, 8)]),
        "prop" => Sizes::Exact(&[(16, 16), (24, 16), (32, 32)]),
        "actor" => Sizes::Exact(&[(16, 24), (32, 40)]),
        "structure" => Sizes::Exact(&[(64, 64), (128, 96), (192, 144)]),
        "room" | "map" => Sizes::MultiplesOf(8),
        _ => return None,
    })
}

pub fn is_kind(kind: &str) -> bool {
    KINDS.contains(&kind)
}

pub fn allows(kind: &str, width: u32, height: u32) -> bool {
    match sizes(kind) {
        Some(Sizes::Exact(list)) => list.contains(&(width, height)),
        Some(Sizes::MultiplesOf(n)) => {
            width.is_multiple_of(n) && height.is_multiple_of(n) && width > 0 && height > 0
        }
        None => false,
    }
}

/// The sizes a format allows, as a sentence fragment for a failure message.
pub fn describe(kind: &str) -> String {
    match sizes(kind) {
        Some(Sizes::Exact(list)) => list
            .iter()
            .map(|(w, h)| format!("{w}x{h}"))
            .collect::<Vec<_>>()
            .join(", "),
        Some(Sizes::MultiplesOf(n)) => format!("multiples of {n} on both sides"),
        None => format!("no such format (formats are {})", KINDS.join(", ")),
    }
}

/// Rooms and maps are bigger than one screen on purpose: the camera scrolls over them.
pub fn scrolls(kind: &str) -> bool {
    matches!(kind, "room" | "map")
}

/// The largest whole-number magnification at which an asset still fits the 320x180 screen
/// (K26), or 0 if it is bigger than the screen at 1:1.
pub fn scale_factor(width: u32, height: u32) -> u32 {
    if width == 0 || height == 0 {
        return 0;
    }
    (FRAME_WIDTH / width).min(FRAME_HEIGHT / height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spec_table_is_what_is_allowed() {
        assert!(allows("micro", 8, 8));
        assert!(allows("prop", 24, 16) && allows("prop", 16, 16) && allows("prop", 32, 32));
        assert!(!allows("prop", 16, 24), "that is an actor size");
        assert!(allows("actor", 16, 24) && allows("actor", 32, 40));
        assert!(allows("structure", 192, 144));
        assert!(!allows("structure", 100, 100));
    }

    #[test]
    fn rooms_and_maps_take_any_multiple_of_the_grid() {
        assert!(allows("room", 320, 184));
        assert!(allows("map", 2000, 2000));
        assert!(!allows("map", 0, 8));
        assert!(!allows("map", 2001, 2000));
    }

    #[test]
    fn a_one_screen_room_is_not_a_legal_size_under_the_literal_rule() {
        // The project screen is 320x180 and 180 is not a multiple of 8, so the spec's "rooms are
        // multiples of the grid" and its "a room that size is one screen" disagree. This pins the
        // literal behaviour so the disagreement is visible; DECISIONS.md carries it as open (O12).
        assert!(!allows("room", 320, 180));
    }

    #[test]
    fn an_unknown_format_allows_nothing_and_says_which_exist() {
        assert!(!allows("blob", 8, 8));
        assert!(!is_kind("blob") && is_kind("actor"));
        assert!(describe("blob").contains("prop"));
        assert_eq!(describe("prop"), "16x16, 24x16, 32x32");
    }

    #[test]
    fn scale_is_how_many_times_the_asset_fits_on_the_screen() {
        assert_eq!(scale_factor(16, 16), 11, "180 / 16 is the tighter side");
        assert_eq!(scale_factor(24, 16), 11);
        assert_eq!(scale_factor(192, 144), 1);
        assert_eq!(scale_factor(320, 180), 1);
        assert_eq!(scale_factor(321, 180), 0, "wider than the screen");
        assert_eq!(scale_factor(0, 8), 0);
    }

    #[test]
    fn only_rooms_and_maps_scroll() {
        assert!(scrolls("room") && scrolls("map"));
        assert!(!scrolls("prop") && !scrolls("structure"));
    }
}
