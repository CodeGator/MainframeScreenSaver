//! The front of the computer. The lamps and controls are placed in the pixels of a photograph of
//! the real console, 2000 wide, so that the layout can be checked against it.

use bytemuck::{Pod, Zeroable};

/// The part of the photograph's frame that the screen shows: left, top, width, height.
pub const VIEW: [f32; 4] = [-2.0, 6.0, 844.0, 330.0];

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
    pub const JEWEL: u32 = 11;
    pub const FUSE: u32 = 12;
    pub const STROKE: u32 = 13;
    pub const BLADE: u32 = 14;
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

/// Where the photograph sits on the cabinet: its scale, and its top left corner.
const SCALE: f32 = 0.41;
const CORNER: [f32; 2] = [10.0, 52.0];
/// The face of the panel, which the shader brushes.
const FACE: u32 = 0x8b8c89;
/// How large a lamp is.
const LAMP: f32 = 13.5;

const LEFT_COLUMNS: [f32; 17] = [
    40.0, 69.5, 99.0, 131.0, 172.5, 202.5, 232.5, 262.5, 303.5, 334.0, 365.0, 396.5, 436.5, 466.5,
    496.5, 527.5, 569.0,
];
const LEFT_ROWS: [f32; 10] = [
    35.0, 76.5, 118.0, 159.5, 200.5, 242.5, 283.5, 324.5, 365.5, 406.5,
];
/// The row under the channel lamps: five groups of three, and one more.
const SWITCH_ROW: [f32; 16] = [
    71.5, 101.5, 134.0, 171.5, 204.0, 234.0, 274.0, 302.5, 334.0, 371.5, 404.0, 434.0, 471.5,
    502.5, 534.0, 570.0,
];
const MARK_ROW: [f32; 7] = [125.0, 312.0, 435.0, 470.0, 501.0, 531.5, 571.5];
const TOGGLES: [f32; 9] = [67.5, 129.0, 190.0, 251.5, 314.0, 373.5, 434.0, 496.0, 557.5];

/// The columns of the middle of the panel, in groups of three from the highest bit down.
const GROUPS: [[f32; 3]; 10] = [
    [624.0, 654.0, 684.0],
    [722.5, 752.5, 782.5],
    [822.5, 852.5, 882.5],
    [921.0, 952.5, 982.5],
    [1021.0, 1052.5, 1082.5],
    [1120.0, 1151.5, 1182.5],
    [1220.0, 1251.5, 1282.5],
    [1322.0, 1353.0, 1385.0],
    [1420.0, 1453.0, 1484.0],
    [1521.5, 1554.0, 1585.0],
];
/// The column of lamps at the right of the registers, one for each row.
const END_COLUMN: f32 = 1624.0;
const MIDDLE_ROWS: [f32; 14] = [
    35.0, 76.5, 118.0, 159.0, 200.0, 240.5, 281.5, 322.5, 364.0, 405.0, 446.5, 487.5, 528.0, 569.0,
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
    /// The lamp at the end of each register row, from the third row down.
    pub ends: Vec<usize>,
    /// Load, phase step, op step and run modes, then the run lamp.
    pub modes: [usize; 5],
    /// Computer and blower power, and the program selected.
    pub power: [usize; 3],
    pub count: usize,
}

pub struct Panel {
    /// Whether positions are being given in the photograph's pixels.
    photo: bool,
    /// Everything drawn, back to front.
    pub shapes: Vec<Shape>,
    pub lamps: Lamps,
    /// For each lamp, the shapes that show it.
    pub lit: Vec<Vec<usize>>,
    /// The toggle switches' shapes, and the two pointers' shapes.
    pub toggles: Vec<usize>,
    pub pointers: [usize; 2],
    /// The spring loaded switches: stop, phase repeat, automatic recovery and start.
    pub keys: [usize; 4],
    /// The digits of the hour meter.
    pub meter: [usize; 5],
}

impl Panel {
    fn shape(&mut self, kind: u32, x: f32, y: f32, hw: f32, hh: f32) -> usize {
        let (x, y, hw, hh) = if self.photo {
            (
                CORNER[0] + x * SCALE,
                CORNER[1] + y * SCALE,
                hw * SCALE,
                hh * SCALE,
            )
        } else {
            (x, y, hw, hh)
        };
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

    /// Lettering centered on a point, `height` tall.
    fn text(&mut self, text: &str, x: f32, y: f32, height: f32, color: u32) {
        let pitch = height * 6.0 / 7.0;
        let start = x - pitch * (text.chars().count() as f32 - 1.0) / 2.0;
        for (i, c) in text.chars().enumerate() {
            if c != ' ' {
                self.glyph(c, start + pitch * i as f32, y, height, color);
            }
        }
    }

    /// Several labels of the same size.
    fn labels(&mut self, height: f32, labels: &[(&str, f32, f32)]) {
        for &(text, x, y) in labels {
            self.text(text, x, y, height, INK);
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
        let dim = u32::from(color == PAPER);
        let shape = &mut self.shapes[at];
        shape.data = upper | dim << 24;
        shape.extra = lower;
    }

    pub fn new() -> Self {
        let mut panel = Self {
            photo: false,
            shapes: Vec::new(),
            lamps: Lamps::default(),
            lit: Vec::new(),
            toggles: Vec::new(),
            pointers: [0; 2],
            meter: [0; 5],
            keys: [0; 4],
        };
        panel.cabinet();
        panel.photo = true;
        panel.channel_side();
        panel.register_side();
        panel.control_side();
        panel.plaque();
        panel.photo = false;
        panel.glows();
        panel
    }

    fn cabinet(&mut self) {
        // The cabinet, the panel's raised frame, its face and the hinge along the top.
        self.color_box(420.0, 171.0, 440.0, 420.0, 0x3c4043);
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
        self.color_box(420.0, 184.0, 422.0, 148.0, 0xb4b6b3);
        self.color_box(420.0, 180.0, 414.0, 134.0, FACE);
        self.color_box(420.0, 29.0, 422.0, 8.0, 0xa9aba9);
        for i in 0..64 {
            self.color_box(10.5 + 13.0 * i as f32, 29.0, 0.6, 8.0, 0x6b6e6d);
        }
    }

    fn channel_side(&mut self) {
        self.labels(
            12.0,
            &[
                ("CHASSIS 1", 85.0, 13.0),
                ("CHASSIS 2", 217.0, 13.0),
                ("CHASSIS 3", 350.0, 13.0),
                ("CHASSIS 4", 482.0, 13.0),
            ],
        );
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
                ids.push(self.lamp(style, x, y, LAMP, NEON));
            }
            let end = self.lamp(kind::PALE_LAMP, LEFT_COLUMNS[16], y, LAMP, NEON);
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
            let id = self.lamp(style, x, 446.5, LAMP, NEON);
            self.lamps.control.push(id);
        }
        // The names of the rows, two lines each, beside their end lamps.
        let rows = [
            ["EF", "ACK"],
            ["ID", "ACK"],
            ["OD", "ACT"],
            ["OD", "MON"],
            ["ID", "ACT"],
            ["ID", "MON"],
            ["EF", "ACT"],
            ["EF", "MON"],
            ["MN", "PRI"],
            ["SUB", "PRI"],
        ];
        for (&y, [first, second]) in LEFT_ROWS.iter().zip(rows) {
            self.text(first, 598.0, y - 6.0, 10.0, INK);
            self.text(second, 598.0, y + 8.0, 10.0, INK);
        }
        self.text("P", 594.0, 446.5, 10.0, INK);
        // Channel numbers, in octal.
        for (column, &x) in LEFT_COLUMNS[..16].iter().enumerate() {
            let number = if column < 8 { 17 - column } else { 15 - column };
            self.text(&number.to_string(), x, 55.0, 9.0, INK);
            self.text(&number.to_string(), x, 345.0, 9.0, INK);
        }
        for (column, name) in [
            (0, "RTC"),
            (1, "FI"),
            (2, "EF"),
            (3, "OD"),
            (4, "ID"),
            (8, "FI"),
            (9, "EF"),
            (10, "OD"),
            (11, "ID"),
            (12, "FM"),
            (13, "EIM"),
            (14, "EFM"),
            (15, "ODM"),
        ] {
            self.text(name, LEFT_COLUMNS[column], 386.0, 10.0, INK);
        }
        self.text("TRANS", 248.0, 406.5, 11.0, INK);
        for &x in MARK_ROW.iter() {
            let id = self.lamp(kind::JEWEL, x, 488.0, 15.0, RED);
            self.lamps.marks.push(id);
        }
        self.labels(
            11.0,
            &[
                ("DISCONNECT", 128.0, 468.0),
                ("JUMP", 314.0, 468.0),
                ("STOP", 574.0, 468.0),
                ("4", 436.0, 507.0),
                ("5", 470.0, 507.0),
                ("6", 501.0, 507.0),
                ("7", 532.0, 507.0),
            ],
        );
        for (&x, name) in TOGGLES
            .iter()
            .zip(["RTC", "ADV P", "B7", "1", "2", "3", "5", "6", "7"])
        {
            let at = self.shape(kind::TOGGLE, x, 557.0, 17.0, 26.0);
            self.toggles.push(at);
            self.text(name, x + 5.0, 590.0, 11.0, INK);
        }
    }

    /// A test point, where test equipment is clipped on.
    fn test_point(&mut self, x: f32, y: f32) {
        self.shape(kind::CAP, x, y, 6.5, 6.5);
    }

    fn register_side(&mut self) {
        // The top four rows hold timing and sequence lamps, with gaps.
        for (row, columns) in TOP_ROWS.iter().enumerate() {
            let ids = columns
                .iter()
                .map(|&at| {
                    let style = group_style(at / 3);
                    self.lamp(style, GROUPS[at / 3][at % 3], MIDDLE_ROWS[row], LAMP, NEON)
                })
                .collect();
            self.lamps.timing.push(ids);
            self.lamps.places.push(columns);
        }
        self.labels(
            11.0,
            &[
                ("READ Y", 669.0, 141.0),
                ("STORE Y", 775.0, 141.0),
                ("INTERCHANGE", 921.0, 141.0),
                ("MUL/DIV", 990.0, 66.0),
                ("SEQ", 990.0, 84.0),
                ("SUB", 978.0, 112.0),
                ("SEQ", 978.0, 126.0),
                ("CLOCK", 1114.0, 152.0),
                ("PHASE", 1114.0, 166.0),
                ("MAIN", 1627.0, 24.0),
                ("TIMING", 1627.0, 38.0),
                ("ACTIVE", 1627.0, 66.0),
                ("SEQ", 1627.0, 80.0),
            ],
        );
        self.text("EF", 663.0, 58.0, 8.0, INK);
        self.text("DESIGNATORS", 663.0, 70.0, 8.0, INK);
        // Below them on the right, four fifteen bit registers beside the two selector knobs.
        for (row, name) in (4..8).zip(["C", "R", "B", "S"]) {
            let y = MIDDLE_ROWS[row];
            // The first of these rows runs the whole width.
            let first = if row == 4 { 0 } else { 5 };
            let ids: Vec<usize> = (first..10)
                .flat_map(|group| (0..3).map(move |bit| (group, bit)))
                .map(|(group, bit)| {
                    self.lamp(group_style(group), GROUPS[group][bit], y, LAMP, NEON)
                })
                .collect();
            if row == 4 {
                self.lamps.long.push(ids);
            } else {
                self.lamps.short.push(ids);
            }
            self.text(name, 1647.0, y, 12.0, INK);
        }
        for &y in &MIDDLE_ROWS[2..] {
            let id = self.lamp(kind::PALE_LAMP, END_COLUMN, y, LAMP, NEON);
            self.lamps.ends.push(id);
        }
        self.text("K3", 1648.0, MIDDLE_ROWS[2], 12.0, INK);
        self.text("K2", 1648.0, MIDDLE_ROWS[3], 12.0, INK);
        for (i, x) in [792.5, 912.0].into_iter().enumerate() {
            self.pointers[i] = self.shape(kind::POINTER, x, 285.0, 27.0, 32.0);
            for (j, name) in ["C1", "C2", "C3", "C4"].into_iter().enumerate() {
                let aside = j as f32 - 1.5;
                let y = 231.0 + 5.0 * aside * aside;
                self.text(name, x + 22.0 * aside, y, 10.0, INK);
            }
            self.test_point(x - 38.0, 289.0);
            self.test_point(x + 38.0, 289.0);
        }
        for (row, name) in (8..14).zip(["Q", "A", "D", "X", "Z", "U"]) {
            let y = MIDDLE_ROWS[row];
            let ids = (0..30)
                .map(|at| self.lamp(group_style(at / 3), GROUPS[at / 3][at % 3], y, LAMP, NEON))
                .collect();
            self.lamps.long.push(ids);
            self.text(name, 1647.0, y, 12.0, INK);
        }
        for at in 0..30 {
            let number = (29 - at).to_string();
            let x = GROUPS[at / 3][at % 3];
            for y in [219.0, 383.0, 548.0] {
                self.text(&number, x, y, 9.0, INK);
            }
        }
        for (x, y) in [
            (628.0, 247.0),
            (1080.0, 247.0),
            (628.0, 329.0),
            (1080.0, 329.0),
            (1002.0, 97.0),
            (1185.0, 56.0),
            (1185.0, 137.0),
            (1400.0, 56.0),
            (1400.0, 137.0),
            (1650.0, 178.0),
            (1650.0, 302.0),
            (1650.0, 383.0),
            (1650.0, 467.0),
            (1650.0, 549.0),
        ] {
            self.test_point(x, y);
        }
    }

    fn fuse(&mut self, x: f32, y: f32) {
        self.shape(kind::FUSE, x, y, 23.0, 23.0);
    }

    fn jewel(&mut self, x: f32, y: f32, radius: f32, color: u32) -> usize {
        self.lamp(kind::JEWEL, x, y, radius, color)
    }

    fn control_side(&mut self) {
        for x in [1782.5, 1837.5, 1892.5] {
            self.fuse(x, 54.0);
        }
        for x in [1697.5, 1752.5, 1807.5, 1862.5, 1917.5, 1972.5] {
            self.fuse(x, 128.0);
        }
        self.labels(
            10.0,
            &[
                ("PRIMARY", 1830.0, 10.0),
                ("26 VDC", 1776.0, 31.0),
                ("90 VDC", 1865.0, 20.0),
                ("54 VDC", 1865.0, 31.0),
                ("1 AMP", 1830.0, 83.0),
                ("115V", 1748.0, 91.0),
                ("REGULATED", 1748.0, 104.0),
                ("115V", 1915.0, 91.0),
                ("UNREGULATED", 1915.0, 104.0),
                ("15 AMP", 1828.0, 156.0),
                ("ON", 1813.0, 185.0),
                ("OFF", 1813.0, 228.0),
                ("COMPUTER", 1760.0, 243.0),
                ("POWER", 1760.0, 255.0),
                ("BLOWER", 1880.0, 243.0),
                ("POWER", 1880.0, 255.0),
            ],
        );
        for (i, x) in [1717.5, 1936.0].into_iter().enumerate() {
            self.lamps.power[i] = self.jewel(x, 205.0, 33.0, GREEN);
        }
        for x in [1777.0, 1850.0] {
            let at = self.shape(kind::TOGGLE, x, 205.0, 17.0, 17.0);
            // These two lie on their sides.
            self.shapes[at].level = 2.0;
        }
        // Fault, marginal check, local control and overtemperature stay dark: all is well.
        for (x, y) in [
            (1715.0, 275.0),
            (1772.0, 275.0),
            (1828.0, 275.0),
            (1742.0, 341.0),
        ] {
            self.jewel(x, y, 17.0, RED);
        }
        self.labels(
            8.5,
            &[
                ("FAULT", 1713.0, 298.0),
                ("MARGINAL", 1772.0, 298.0),
                ("CHECK", 1772.0, 309.0),
                ("LOCAL", 1829.0, 298.0),
                ("CONTROL", 1829.0, 309.0),
                ("OVERTEMP", 1738.0, 320.0),
                ("WARNING", 1742.0, 363.0),
                ("RUN", 1828.0, 363.0),
                ("COMPUTER", 1922.0, 377.0),
                ("ON TIME", 1922.0, 388.0),
            ],
        );
        // The elapsed time meter.
        self.color_box(1922.5, 322.0, 49.0, 48.0, 0x17191a);
        for (x, y) in [
            (1886.0, 286.0),
            (1959.0, 286.0),
            (1886.0, 358.0),
            (1959.0, 358.0),
        ] {
            self.shape(kind::SCREW, x, y, 6.0, 6.0);
        }
        self.text("GENERAL TIME", 1922.0, 297.0, 7.0, PAPER);
        self.text("HOURS", 1922.0, 338.0, 9.0, PAPER);
        self.text("AND TENTHS", 1922.0, 350.0, 7.0, PAPER);
        self.color_box(1922.5, 320.0, 32.0, 10.0, 0x34373a);
        for i in 0..self.meter.len() {
            self.meter[i] = self.glyph('0', 1898.0 + 12.0 * i as f32, 320.0, 15.0, PAPER);
        }
        self.text("MODE", 1778.0, 387.0, 10.0, INK);
        self.color_box(1718.0, 387.0, 38.0, 1.2, 0xd8d9d4);
        self.color_box(1838.0, 387.0, 38.0, 1.2, 0xd8d9d4);
        for (i, x) in [1684.0, 1747.0, 1810.0, 1876.0].into_iter().enumerate() {
            self.lamps.modes[i] = self.jewel(x, 406.0, 17.0, AMBER);
        }
        self.lamps.modes[4] = self.jewel(1828.0, 341.0, 17.0, GREEN);
        self.shape(kind::BUTTON, 1936.0, 406.0, 17.0, 17.0);
        self.labels(
            9.5,
            &[
                ("LOAD", 1684.0, 427.0),
                ("PHASE", 1747.0, 427.0),
                ("STEP", 1747.0, 439.0),
                ("OP", 1810.0, 427.0),
                ("STEP", 1810.0, 439.0),
                ("RUN", 1876.0, 427.0),
                ("MASTER", 1936.0, 427.0),
                ("CLEAR", 1936.0, 439.0),
                ("RESTART SPEED", 1716.0, 490.0),
                ("CONTROL", 1716.0, 503.0),
                ("PROGRAM", 1852.0, 467.0),
                ("I", 1821.0, 511.0),
                ("II", 1885.0, 511.0),
            ],
        );
        self.shape(kind::DIAL, 1718.0, 465.0, 19.0, 19.0);
        self.jewel(1821.0, 489.0, 17.0, GREEN);
        self.lamps.power[2] = self.jewel(1885.0, 489.0, 17.0, GREEN);
        for (i, x) in [1682.0, 1767.0, 1851.0, 1935.0].into_iter().enumerate() {
            self.keys[i] = self.shape(kind::BLADE, x, 556.0, 17.0, 26.0);
        }
        self.labels(
            9.5,
            &[
                ("STOP", 1682.0, 589.0),
                ("PHASE", 1767.0, 589.0),
                ("REPEAT", 1785.0, 601.0),
                ("AUTOMATIC", 1852.0, 589.0),
                ("RECOVERY", 1852.0, 601.0),
                ("RESTART", 1933.0, 522.0),
                ("START", 1933.0, 589.0),
                ("STEP", 1933.0, 601.0),
            ],
        );
        for x in [80.0, 265.0, 450.0, 632.0, 1368.0, 1558.0, 1745.0, 1932.0] {
            self.shape(kind::SCREW, x, 617.0, 7.0, 7.0);
        }
        for y in [130.0, 310.0, 470.0] {
            self.shape(kind::SCREW, 10.0, y, 8.0, 8.0);
            self.shape(kind::SCREW, 2004.0, y, 8.0, 8.0);
        }
    }

    /// A straight bar of metal from one point to another.
    fn stroke(&mut self, from: [f32; 2], to: [f32; 2], width: f32, color: u32) {
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let at = self.shape(
            kind::STROKE,
            (from[0] + to[0]) / 2.0,
            (from[1] + to[1]) / 2.0,
            dx.hypot(dy) / 2.0,
            width / 2.0,
        );
        self.shapes[at].level = dy.atan2(dx);
        self.shapes[at].data = color;
    }

    /// The maker's plaque, below the lamps.
    fn plaque(&mut self) {
        const RIM: u32 = 0xc9cbc6;
        const SILVER: u32 = 0xd9dbd6;
        self.color_box(997.0, 638.0, 265.0, 37.0, RIM);
        self.color_box(997.0, 638.0, 257.0, 30.0, 0x55585a);
        // Three bars to each side of the name.
        for y in [624.0, 640.0, 656.0] {
            for x in [779.0, 1215.0] {
                self.color_box(x, y, 36.0, 3.5, SILVER);
            }
        }
        // Wide capitals, each as the strokes of a letter on a square from 0 to 1.
        let letters: [&[[f32; 4]]; 6] = [
            // U
            &[
                [0.0, 0.0, 0.0, 0.8],
                [0.0, 0.8, 0.2, 1.0],
                [0.2, 1.0, 0.8, 1.0],
                [0.8, 1.0, 1.0, 0.8],
                [1.0, 0.8, 1.0, 0.0],
            ],
            // N
            &[
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 1.0],
                [1.0, 1.0, 1.0, 0.0],
            ],
            // I
            &[[0.5, 0.0, 0.5, 1.0]],
            // V
            &[[0.0, 0.0, 0.5, 1.0], [0.5, 1.0, 1.0, 0.0]],
            // A
            &[
                [0.0, 1.0, 0.5, 0.0],
                [0.5, 0.0, 1.0, 1.0],
                [0.22, 0.66, 0.78, 0.66],
            ],
            // C
            &[
                [1.0, 0.18, 0.8, 0.0],
                [0.8, 0.0, 0.22, 0.0],
                [0.22, 0.0, 0.0, 0.25],
                [0.0, 0.25, 0.0, 0.75],
                [0.0, 0.75, 0.22, 1.0],
                [0.22, 1.0, 0.8, 1.0],
                [0.8, 1.0, 1.0, 0.82],
            ],
        ];
        let mut left = 855.0;
        for (i, strokes) in letters.into_iter().enumerate() {
            // The I takes less room than the others.
            let width = if i == 2 { 9.0 } else { 36.0 };
            let place = |x: f32, y: f32| [left + x * width, 622.0 + y * 32.0];
            for &[x1, y1, x2, y2] in strokes {
                self.stroke(place(x1, y1), place(x2, y2), 8.5, SILVER);
            }
            left += width + 17.0;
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

/// The white lettering of the panel, and the fainter lettering on dark things.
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
        '/' => [1, 1, 2, 4, 8, 16, 16],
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
        assert_eq!(panel.lamps.ends.len(), 12);
        assert_eq!(panel.lit.len(), panel.lamps.count);
    }
}
