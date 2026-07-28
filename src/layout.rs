//! Fixed geometry of the device art.
//!
//! Coordinates are relative to the widget origin (the case frame's top-left
//! corner). The table doubles as the navigation model: anything not listed
//! here (the touch sensor) is not selectable, by construction.

use crate::device::ControlId;

pub const DEVICE_WIDTH: u16 = 27;
pub const DEVICE_HEIGHT: u16 = 11;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    /// Dial / joystick: bare glyph with a label underneath, no keycap border.
    Naked,
    /// Open-bottom keycap: top border + icon row. The next row's top edge
    /// doubles as this key's bottom, like stacked keyboard rows.
    Cap,
    /// Bottom-row keycap with its own bottom border.
    CapClosed,
}

#[derive(Debug, Clone, Copy)]
pub struct KeyGeom {
    pub id: ControlId,
    pub kind: KeyKind,
    /// Keycap box top-left and width (for `Naked`: the 5-col cell the control sits in).
    pub x: u16,
    pub y: u16,
    pub w: u16,
    /// x of the icon (leftmost cell for multi-cell icons like "PTT").
    pub icon_x: u16,
    /// Logical navigation position: row + inclusive column span.
    pub row: u8,
    pub col_lo: u8,
    pub col_hi: u8,
}

impl KeyGeom {
    /// y of the icon row.
    pub const fn icon_y(&self) -> u16 {
        match self.kind {
            KeyKind::Naked => self.y,
            _ => self.y + 1,
        }
    }
}

#[allow(clippy::too_many_arguments)]
const fn k(
    id: ControlId,
    kind: KeyKind,
    x: u16,
    y: u16,
    w: u16,
    icon_x: u16,
    row: u8,
    col_lo: u8,
    col_hi: u8,
) -> KeyGeom {
    KeyGeom { id, kind, x, y, w, icon_x, row, col_lo, col_hi }
}

use ControlId::*;
use KeyKind::*;

/// Every selectable control, in navigation order (row-major, left to right).
pub static KEYS: [KeyGeom; 14] = [
    //  id        kind        x   y   w  icon row lo hi
    k(Dial,       Naked,      2,  1,  5,  3,  0,  0, 0),
    k(Agent(0),   Cap,        8,  1,  5, 10,  0,  1, 1),
    k(Agent(1),   Cap,       14,  1,  5, 16,  0,  2, 2),
    k(Joystick,   Naked,     20,  1,  5, 21,  0,  3, 3),
    k(Agent(2),   Cap,        2,  3,  5,  4,  1,  0, 0),
    k(Agent(3),   Cap,        8,  3,  5, 10,  1,  1, 1),
    k(Agent(4),   Cap,       14,  3,  5, 16,  1,  2, 2),
    k(Agent(5),   Cap,       20,  3,  5, 22,  1,  3, 3),
    k(Fast,       Cap,        2,  5,  5,  4,  2,  0, 0),
    k(Approve,    Cap,        8,  5,  5, 10,  2,  1, 1),
    k(Decline,    Cap,       14,  5,  5, 16,  2,  2, 2),
    k(Continue,   Cap,       20,  5,  5, 22,  2,  3, 3),
    k(Ptt,        CapClosed,  8,  7, 11, 12,  3,  1, 2),
    k(Send,       CapClosed, 20,  7,  5, 22,  3,  3, 3),
];

pub const MAX_NAV_ROW: u8 = 3;

/// Decorative touch sensor position (not selectable).
pub const SENSOR_POS: (u16, u16) = (4, 8);
/// (text, x, y) of the dial / joystick labels.
pub const DIAL_LABEL: (&str, u16, u16) = ("dial", 2, 2);
pub const JOY_LABEL: (&str, u16, u16) = ("joy", 21, 2);

/// Geometry of one control. Panics if `id` is not in the table (all
/// `ControlId` variants are).
pub fn geom(id: ControlId) -> &'static KeyGeom {
    KEYS.iter()
        .find(|g| g.id == id)
        .expect("every ControlId has an entry in the layout table")
}

/// Controls of one logical navigation row, left to right.
pub fn nav_row(row: u8) -> impl Iterator<Item = &'static KeyGeom> {
    KEYS.iter().filter(move |g| g.row == row)
}

/// Icon glyphs for one rendering mode. Box-drawing borders are always
/// Unicode (near-universally supported); only the icons swap.
pub struct GlyphSet {
    pub dial: &'static str,
    /// Indexed by `JoyDir as usize`: neutral, up, right, down, left.
    pub joy: [&'static str; 5],
    pub led_on: &'static str,
    pub led_off: &'static str,
    pub fast: &'static str,
    pub approve: &'static str,
    pub decline: &'static str,
    pub cont: &'static str,
    pub ptt: &'static str,
    pub send: &'static str,
    pub sensor: &'static str,
}

pub static UNICODE_GLYPHS: GlyphSet = GlyphSet {
    dial: "(◉)",
    joy: ["{✛}", "{▲}", "{▶}", "{▼}", "{◀}"],
    led_on: "◍",
    led_off: "○",
    fast: "↯",
    approve: "✓",
    decline: "✗",
    cont: "⇗",
    ptt: "PTT",
    send: "»",
    sensor: "⏺",
};

/// Fallback for terminals that render ambiguous-width glyphs as wide.
pub static ASCII_GLYPHS: GlyphSet = GlyphSet {
    dial: "(*)",
    joy: ["{+}", "{^}", "{>}", "{v}", "{<}"],
    led_on: "@",
    led_off: "o",
    fast: "!",
    approve: "+",
    decline: "x",
    cont: "^",
    ptt: "PTT",
    send: ">",
    sensor: "*",
};
