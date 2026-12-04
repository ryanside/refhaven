//! Colors and type: a dark, quiet frame so the references carry the color.
//!
//! Rune's `Color` is linear light. The palette is written as sRGB hex and decoded on use.

use refhaven_scene::NoteColor;
use rune::color::srgb_decode;
use rune::{Color, TextStyle};

/// A `0xrrggbb` sRGB color.
fn srgb(hex: u32) -> Color {
    let channel = |shift: u32| srgb_decode(((hex >> shift) & 0xff) as f32 / 255.0);
    Color {
        r: channel(16),
        g: channel(8),
        b: channel(0),
        a: 1.0,
    }
}

pub fn backdrop() -> Color {
    srgb(0x1a1a1c)
}

pub fn accent() -> Color {
    srgb(0x4c8dff)
}

pub fn danger() -> Color {
    srgb(0xff6b6b)
}

pub fn card() -> Color {
    srgb(0x26272b)
}

pub fn card_border() -> Color {
    srgb(0x34363b)
}

pub fn chrome() -> Color {
    srgb(0x202124)
}

pub fn text() -> Color {
    srgb(0xe8e8ea)
}

pub fn text_muted() -> Color {
    srgb(0x9a9ba1)
}

pub const CHROME_BORDER: Color = Color {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 0.08,
};
pub const CHROME_HOVER: Color = Color {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 0.08,
};
pub const CHROME_PRESS: Color = Color {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 0.14,
};

pub const LABEL: TextStyle = TextStyle::new(12.0, 500.0);
pub const HINT: TextStyle = TextStyle::new(13.0, 400.0);
/// A view's title: the gallery's scope, the viewer's image.
pub const TITLE: TextStyle = TextStyle::new(15.0, 600.0);
/// The heading over a part of the inspector.
pub const SECTION: TextStyle = TextStyle::new(11.0, 600.0);

/// A note's paper and ink.
pub fn note_colors(color: NoteColor) -> (Color, Color) {
    match color {
        NoteColor::Sand => (srgb(0xf3e3b5), srgb(0x3b2f12)),
        NoteColor::Ink => (srgb(0x2b2e35), srgb(0xe9ecf2)),
        NoteColor::Coral => (srgb(0xf6b8a8), srgb(0x4a1c12)),
        NoteColor::Sage => (srgb(0xc8dcc0), srgb(0x1f3319)),
        NoteColor::Sky => (srgb(0xbfd8f2), srgb(0x132b45)),
        NoteColor::Lavender => (srgb(0xd8ccf0), srgb(0x2a1f45)),
    }
}
