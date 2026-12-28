//! The front of the computer. Every position is in the pixels of a photograph of the real panel,
//! 839 wide, so that the layout can be checked against it.

use bytemuck::{Pod, Zeroable};

/// The part of the photograph's frame that the screen shows: left, top, width, height.
pub const VIEW: [f32; 4] = [8.0, 6.0, 824.0, 330.0];

/// What a shape is. The numbers are the ones `panel.wgsl` knows.
pub mod kind {
    pub const BOX: u32 = 0;
    pub const SCREW: u32 = 1;
    pub const PALE_LAMP: u32 = 2;
    pub const DARK_LAMP: u32 = 3;
    pub const TOGGLE: u32 = 4;
    pub const POINTER: u32 = 5;
    pub const DIAL: u32 = 6;
    pub const BUTTON: u32 = 7;
    pub const GLYPH: u32 = 8;
    pub const CAP: u32 = 9;
    pub const GLOW: u32 = 10;
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Shape {
    /// The center.
    pub pos: [f32; 2],
    /// Half the width and height.
    pub half: [f32; 2],
    pub kind: u32,
    /// How brightly it is lit, or for a toggle and pointer, how it is turned.
    pub level: f32,
    /// A color as 0xRRGGBB, or the upper part of a glyph.
    pub data: u32,
    /// The lower part of a glyph.
    pub extra: u32,
}

/// The lamps' own colors, for the ones that are not plain neon.
pub const NEON: u32 = 0;
const AMBER: u32 = 0xffb030;
const RED: u32 = 0xff3820;
const GREEN: u32 = 0x50ff70;

pub const LEFT_COLUMNS: [f32; 17] = [
    47.3, 59.8, 72.3, 85.0, 100.3, 112.5, 124.5, 137.0, 151.0, 163.5, 176.3, 188.8, 202.5, 215.0,
    227.3, 239.3, 253.8,
];
pub const LEFT_ROWS: [f32; 10] = [
    73.3, 89.8, 106.3, 122.5, 139.0, 155.3, 171.5, 188.0, 204.3, 220.5,
];
/// The row under the channel lamps: five groups of three, and one more.
const SWITCH_ROW: [f32; 16] = [
    58.8, 71.3, 83.8, 97.8, 109.8, 122.3, 136.8, 149.3, 161.8, 177.5, 189.5, 201.8, 215.3, 227.8,
    239.8, 254.3,
];
const MARK_ROW: [f32; 7] = [79.0, 152.0, 201.3, 214.8, 227.3, 239.8, 254.8];
const TOGGLES: [f32; 9] = [54.5, 79.0, 103.5, 128.0, 152.5, 177.0, 201.3, 225.8, 249.5];

/// The columns of the middle of the panel, in groups of three from the highest bit down.
pub const GROUPS: [[f32; 3]; 10] = [
    [276.3, 288.0, 299.8],
    [314.3, 326.8, 339.3],
    [353.8, 366.0, 378.3],
    [393.0, 405.3, 417.8],
    [432.5, 444.3, 457.5],
    [471.3, 483.0, 495.0],
    [510.5, 522.3, 534.8],
    [549.3, 561.5, 573.3],
    [587.5, 600.0, 613.0],
    [627.0, 639.0, 651.0],
];
/// The column of buttons at the right of the registers, each clearing its row.
const CLEAR_COLUMN: f32 = 665.0;
pub const MIDDLE_ROWS: [f32; 14] = [
    73.3, 89.5, 105.8, 122.3, 138.8, 155.3, 171.3, 187.3, 203.8, 220.0, 236.3, 252.3, 268.5, 284.5,
];
/// Which of the thirty positions, from the left, have a lamp in each of the top four rows.
const TOP_ROWS: [&[usize]; 4] = [
    &[
        0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 18, 19, 20, 21, 22, 23, 24, 25, 26,
        27, 28, 29,
    ],
    &[
        3, 4, 5, 6, 7, 8, 9, 10, 12, 13, 14, 15, 16, 18, 19, 20, 21, 22, 23, 25, 26, 27, 28, 29,
    ],
    &[
        0, 1, 2, 4, 5, 6, 8, 9, 10, 12, 13, 14, 15, 18, 19, 20, 21, 22, 24, 25, 26, 27, 28, 29,
    ],
    &[11, 12, 13, 14, 25, 26, 27, 28, 29],
];

/// Where each set of lamps is among all the lamps. The simulation lights them by these numbers.
#[derive(Default)]
pub struct Lamps {
    /// The input and output channels: rows of sixteen.
    pub channels: Vec<[usize; 16]>,
    /// The lamp at the end of each of those rows.
    pub channel_marks: Vec<usize>,
    /// The part row of channel lamps and the row of switch lamps under them.
    pub control: Vec<usize>,
    /// The disconnect, jump and stop lamps, in order, and the odd ones beside them.
    pub marks: Vec<usize>,
    /// Timing and sequences: the top four rows.
    pub timing: Vec<Vec<usize>>,
    /// Which of the thirty places each of those lamps is in.
    pub places: Vec<&'static [usize]>,
    /// Fifteen bit registers, highest bit first.
    pub short: Vec<Vec<usize>>,
    /// Thirty bit registers, highest bit first.
    pub long: Vec<Vec<usize>>,
    /// Load, phase step, op step and run modes, then the run lamp.
    pub modes: [usize; 5],
    /// Blower and computer power.
    pub power: [usize; 2],
    pub count: usize,
}

pub struct Panel {
    /// Everything drawn, back to front.
    pub shapes: Vec<Shape>,
    pub lamps: Lamps,
    /// For each lamp, the shapes that show it.
    pub lit: Vec<Vec<usize>>,
    /// The toggle switches' shapes, and the two pointers' shapes.
    pub toggles: Vec<usize>,
    pub pointers: [usize; 2],
    /// The digits of the hour meter.
    pub meter: [usize; 5],
}

impl Panel {
    fn shape(&mut self, kind: u32, x: f32, y: f32, hw: f32, hh: f32) -> usize {
        self.shapes.push(Shape {
            pos: [x, y],
            half: [hw, hh],
            kind,
            level: 0.0,
            data: 0,
            extra: 0,
        });
        self.shapes.len() - 1
    }

    fn color_box(&mut self, x: f32, y: f32, hw: f32, hh: f32, color: u32) {
        let at = self.shape(kind::BOX, x, y, hw, hh);
        self.shapes[at].data = color;
    }

    fn lamp(&mut self, style: u32, x: f32, y: f32, radius: f32, color: u32) -> usize {
        let at = self.shape(style, x, y, radius, radius);
        self.shapes[at].data = color;
        self.lit.push(vec![at]);
        self.lamps.count += 1;
        self.lamps.count - 1
    }

    /// Lettering centered on a point, `height` pixels of the photograph tall.
    fn text(&mut self, text: &str, x: f32, y: f32, height: f32, color: u32) {
        let pitch = height * 6.0 / 7.0;
        let start = x - pitch * (text.chars().count() as f32 - 1.0) / 2.0;
        for (i, c) in text.chars().enumerate() {
            if c != ' ' {
                self.glyph(c, start + pitch * i as f32, y, height, color);
            }
        }
    }

    fn glyph(&mut self, c: char, x: f32, y: f32, height: f32, color: u32) -> usize {
        let at = self.shape(kind::GLYPH, x, y, height * 5.0 / 14.0, height / 2.0);
        self.set_glyph(at, c, color);
        at
    }

    /// Puts another character in a glyph's place.
    pub fn set_glyph(&mut self, at: usize, c: char, color: u32) {
        let bits = font(c);
        // The top four rows and the bottom three, five bits each, with the color above them.
        let upper = bits[..4]
            .iter()
            .fold(0u32, |all, &r| all << 5 | u32::from(r));
        let lower = bits[4..]
            .iter()
            .fold(0u32, |all, &r| all << 5 | u32::from(r));
        let dim = u32::from(color != INK);
        let shape = &mut self.shapes[at];
        shape.data = upper | dim << 24;
        shape.extra = lower;
    }

    pub fn new() -> Self {
        let mut panel = Self {
            shapes: Vec::new(),
            lamps: Lamps::default(),
            lit: Vec::new(),
            toggles: Vec::new(),
            pointers: [0; 2],
            meter: [0; 5],
        };
        panel.cabinet();
        panel.channel_side();
        panel.register_side();
        panel.control_side();
        panel.glows();
        panel
    }

    fn cabinet(&mut self) {
        // The cabinet, the panel's raised frame, its face and the hinge along the top.
        self.color_box(420.0, 171.0, 426.0, 420.0, 0x3c4043);
        // A plate above the panel, and the fronts of the logic drawers below it.
        self.color_box(420.0, -24.0, 112.0, 13.0, 0x1b1d1f);
        self.text("DIGITAL DATA COMPUTER", 420.0, -28.0, 7.0, PAPER);
        self.text("CP 642B   USQ 20", 420.0, -18.0, 5.0, PAPER);
        for y in [367.0, 404.0, 441.0] {
            self.color_box(420.0, y, 408.0, 17.0, 0x7d807d);
            for x in [30.0, 810.0] {
                self.shape(kind::SCREW, x, y, 3.5, 3.5);
            }
            for x in [130.0, 710.0] {
                self.color_box(x, y, 34.0, 3.5, 0xc4c6c3);
            }
            for i in 0..34 {
                self.color_box(255.0 + 10.0 * i as f32, y, 1.6, 9.0, 0x2a2c2e);
            }
        }
        self.color_box(420.0, 179.0, 408.0, 143.0, 0xb4b6b3);
        self.color_box(420.0, 180.0, 398.0, 134.0, 0x9a9d99);
        self.color_box(420.0, 29.0, 408.0, 8.0, 0xa9aba9);
        for i in 0..62 {
            self.color_box(20.0 + 13.0 * i as f32, 29.0, 0.6, 8.0, 0x6b6e6d);
        }
        for x in [31.0, 135.0, 279.0, 423.0, 567.0, 700.0, 808.0] {
            self.shape(kind::SCREW, x, 49.0, 3.0, 3.0);
            self.shape(kind::SCREW, x, 303.0, 3.0, 3.0);
        }
        for y in [112.0, 185.0, 258.0] {
            self.shape(kind::SCREW, 28.0, y, 3.0, 3.0);
            self.shape(kind::SCREW, 813.0, y, 3.0, 3.0);
        }
    }

    fn channel_side(&mut self) {
        for (i, name) in ["CHASSIS 1", "CHASSIS 2", "CHASSIS 3", "CHASSIS 4"]
            .iter()
            .enumerate()
        {
            let x = (LEFT_COLUMNS[i * 4] + LEFT_COLUMNS[i * 4 + 3]) / 2.0;
            self.text(name, x, 62.0, 5.0, INK);
        }
        for (row, &y) in LEFT_ROWS.iter().enumerate() {
            let mut ids = Vec::with_capacity(16);
            for (column, &x) in LEFT_COLUMNS[..16].iter().enumerate() {
                // The last of these rows has a gap in it.
                if row == 9 && (column == 6 || column == 7) {
                    continue;
                }
                let style = if column / 4 % 2 == 0 {
                    kind::PALE_LAMP
                } else {
                    kind::DARK_LAMP
                };
                ids.push(self.lamp(style, x, y, 5.4, NEON));
            }
            let end = self.lamp(kind::PALE_LAMP, LEFT_COLUMNS[16], y, 4.6, NEON);
            if let Ok(word) = <[usize; 16]>::try_from(ids.as_slice()) {
                self.lamps.channels.push(word);
                self.lamps.channel_marks.push(end);
            } else {
                self.lamps.control.extend(ids);
                self.lamps.control.push(end);
            }
        }
        for (i, &x) in SWITCH_ROW.iter().enumerate() {
            let style = if i == 15 || i / 3 % 2 == 1 {
                kind::PALE_LAMP
            } else {
                kind::DARK_LAMP
            };
            let id = self.lamp(style, x, 237.0, 5.4, NEON);
            self.lamps.control.push(id);
        }
        for &x in MARK_ROW.iter() {
            let id = self.lamp(kind::DARK_LAMP, x, 253.3, 5.4, RED);
            self.lamps.marks.push(id);
        }
        self.text("DISCONNECT", 71.0, 246.0, 4.0, INK);
        self.text("JUMP", 149.0, 246.0, 4.0, INK);
        self.text("STOP", 254.0, 246.0, 4.0, INK);
        for (&x, name) in TOGGLES
            .iter()
            .zip(["RTC", "ADV P", "B7", "1", "2", "3", "5", "6", "7"])
        {
            let at = self.shape(kind::TOGGLE, x, 282.0, 6.0, 9.0);
            self.toggles.push(at);
            self.text(name, x, 296.0, 4.6, INK);
        }
    }

    fn register_side(&mut self) {
        // The top four rows hold timing and sequence lamps, with gaps.
        for (row, columns) in TOP_ROWS.iter().enumerate() {
            let ids = columns
                .iter()
                .map(|&at| {
                    let style = group_style(at / 3);
                    self.lamp(style, GROUPS[at / 3][at % 3], MIDDLE_ROWS[row], 5.4, NEON)
                })
                .collect();
            self.lamps.timing.push(ids);
            self.lamps.places.push(columns);
        }
        self.text("MAIN TIMING", 418.0, 64.0, 4.0, INK);
        self.text("CLOCK PHASE", 537.0, 122.5, 4.0, INK);
        // Below them on the right, four fifteen bit registers beside the two selector knobs.
        for (row, name) in (4..8).zip(["K", "S", "R", "P"]) {
            let y = MIDDLE_ROWS[row];
            // The first of these rows runs the whole width.
            let first = if row == 4 { 0 } else { 5 };
            let ids: Vec<usize> = (first..10)
                .flat_map(|group| (0..3).map(move |bit| (group, bit)))
                .map(|(group, bit)| self.lamp(group_style(group), GROUPS[group][bit], y, 5.4, NEON))
                .collect();
            if row == 4 {
                self.lamps.long.push(ids);
            } else {
                self.lamps.short.push(ids);
            }
            self.shape(kind::BUTTON, CLEAR_COLUMN, y, 4.6, 4.6);
            self.text(name, CLEAR_COLUMN + 9.0, y, 4.6, INK);
        }
        for (i, x) in [343.8, 390.0].into_iter().enumerate() {
            self.pointers[i] = self.shape(kind::POINTER, x, 171.0, 11.0, 13.0);
            self.text("C1 C2 C3 C4", x, 155.0, 3.6, INK);
        }
        for (row, name) in (8..14).zip(["C", "Q", "A", "X", "Z", "U"]) {
            let y = MIDDLE_ROWS[row];
            let ids = (0..30)
                .map(|at| self.lamp(group_style(at / 3), GROUPS[at / 3][at % 3], y, 5.4, NEON))
                .collect();
            self.lamps.long.push(ids);
            self.shape(kind::BUTTON, CLEAR_COLUMN, y, 4.6, 4.6);
            self.text(name, CLEAR_COLUMN + 9.0, y, 4.6, INK);
        }
        // Bit numbers under the top and bottom of the registers.
        for at in 0..30 {
            let number = (29 - at).to_string();
            let x = GROUPS[at / 3][at % 3];
            self.text(&number, x, 146.8, 3.0, INK);
            self.text(&number, x, 292.5, 3.0, INK);
        }
    }

    fn control_side(&mut self) {
        // The line between the lamps and the controls.
        self.color_box(678.0, 180.0, 0.5, 130.0, 0x6b6e6d);
        for x in [723.8, 743.8, 764.5] {
            self.shape(kind::CAP, x, 83.0, 8.0, 8.0);
            self.text("FUSE", x, 83.0, 3.6, PAPER);
        }
        self.text("PRIMARY POWER", 744.0, 69.0, 4.4, INK);
        for x in [693.8, 713.0, 733.8, 754.5, 774.0, 795.0] {
            self.shape(kind::CAP, x, 111.8, 8.0, 8.0);
            self.text("FUSE", x, 111.8, 3.6, PAPER);
        }
        self.text("REGULATED", 723.0, 98.0, 4.0, INK);
        self.text("UNREGULATED", 778.0, 98.0, 4.0, INK);
        for (x, name) in [(698.8, "INPUT"), (780.0, "BLOWER")] {
            self.shape(kind::DIAL, x, 141.0, 13.0, 13.0);
            self.text(name, x, 158.0, 4.0, INK);
        }
        for (i, x) in [723.8, 751.8].into_iter().enumerate() {
            self.shape(kind::TOGGLE, x, 141.0, 4.5, 7.0);
            self.lamps.power[i] = self.lamp(kind::DARK_LAMP, x, 126.0, 3.8, GREEN);
        }
        for (x, name) in [(692.0, "FAULT"), (712.0, "CHECK"), (732.0, "LOCAL")] {
            self.lamp(kind::DARK_LAMP, x, 169.0, 5.4, RED);
            self.text(name, x, 179.0, 3.4, INK);
        }
        for (x, name) in [(702.0, "OVERTEMP"), (732.0, "WARNING")] {
            self.shape(kind::BUTTON, x, 194.0, 5.4, 5.4);
            self.text(name, x, 204.0, 3.4, INK);
        }
        // The elapsed time meter.
        self.color_box(769.0, 186.0, 20.0, 20.0, 0x17191a);
        for (x, y) in [
            (753.0, 170.0),
            (785.0, 170.0),
            (753.0, 202.0),
            (785.0, 202.0),
        ] {
            self.shape(kind::SCREW, x, y, 2.4, 2.4);
        }
        self.text("ON TIME", 769.0, 175.0, 3.6, PAPER);
        self.text("HOURS", 769.0, 197.0, 3.6, PAPER);
        self.color_box(769.0, 186.0, 14.0, 5.0, 0xd8d8cc);
        for i in 0..self.meter.len() {
            self.meter[i] = self.glyph('0', 758.6 + 5.2 * i as f32, 186.0, 6.4, INK);
        }
        let modes = [
            (690.0, "LOAD", AMBER),
            (708.5, "PHASE", AMBER),
            (727.0, "STEP", AMBER),
            (746.0, "MODE", AMBER),
            (766.0, "RUN", GREEN),
        ];
        for (i, (x, name, color)) in modes.into_iter().enumerate() {
            self.lamps.modes[i] = self.lamp(kind::DARK_LAMP, x, 219.5, 5.4, color);
            self.text(name, x, 228.5, 3.2, INK);
        }
        self.shape(kind::DIAL, 703.0, 240.0, 9.0, 9.0);
        self.text("SPEED", 703.0, 256.0, 4.0, INK);
        for (x, name) in [(740.5, "MASTER"), (763.8, "CLEAR")] {
            self.shape(kind::BUTTON, x, 252.0, 5.4, 5.4);
            self.text(name, x, 262.0, 3.6, INK);
        }
        for (x, name) in [
            (689.0, "STOP"),
            (720.5, "REPEAT"),
            (752.5, "RECOVERY"),
            (785.8, "START"),
        ] {
            self.shape(kind::TOGGLE, x, 279.5, 6.0, 9.0);
            self.text(name, x, 294.0, 3.8, INK);
        }
    }

    /// The light each lamp throws around it, drawn over everything.
    fn glows(&mut self) {
        for id in 0..self.lamps.count {
            let lamp = self.shapes[self.lit[id][0]];
            let radius = lamp.half[0] * 2.3;
            let at = self.shape(kind::GLOW, lamp.pos[0], lamp.pos[1], radius, radius);
            self.shapes[at].data = lamp.data;
            self.lit[id].push(at);
        }
    }

    pub fn light(&mut self, lamp: usize, level: f32) {
        for &at in &self.lit[lamp] {
            self.shapes[at].level = level;
        }
    }
}

/// The caps alternate pale and dark by groups of three, to read the bits in octal.
fn group_style(group: usize) -> u32 {
    if group.is_multiple_of(2) {
        kind::PALE_LAMP
    } else {
        kind::DARK_LAMP
    }
}

/// Dark lettering on the panel, and pale lettering on dark things.
const INK: u32 = 0;
const PAPER: u32 = 1;

/// A five by seven dot letter, a row to a byte.
fn font(c: char) -> [u8; 7] {
    match c {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 14],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'J' => [7, 2, 2, 2, 2, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 21, 19, 17, 17, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [31, 2, 4, 2, 1, 17, 14],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 30, 1, 1, 17, 14],
        '6' => [6, 8, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 2, 12],
        _ => [0; 7],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_every_register() {
        let panel = Panel::new();
        assert_eq!(panel.lamps.long.len(), 7);
        assert_eq!(panel.lamps.short.len(), 3);
        assert!(panel.lamps.long.iter().all(|r| r.len() == 30));
        assert!(panel.lamps.short.iter().all(|r| r.len() == 15));
        assert_eq!(
            (panel.lamps.channels.len(), panel.lamps.channel_marks.len()),
            (9, 9)
        );
        assert_eq!(panel.lamps.control.len(), 31);
        assert_eq!(panel.lit.len(), panel.lamps.count);
    }
}
