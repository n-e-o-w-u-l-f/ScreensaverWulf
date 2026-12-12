use std::{
    f32::consts::TAU,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{engine::FRAME_RATE, vt::Cell};

const SECONDS: [f32; 8] = [10.4, 14.1, 18.6, 12.7, 16.3, 9.1, 22.8, 20.5];
const NAMES: [&str; 8] = [
    "frostfall",
    "forge",
    "orbit",
    "faultline",
    "tide",
    "cardinal",
    "lightning",
    "shutters",
];
const VARIANTS_PER_SCENE: u32 = 4096;
type Color = [u8; 3];

#[derive(Clone, Copy)]
struct Variant {
    id: u32,
    entry: u32,
    exit: u32,
    path: u32,
    formation: u32,
    tempo: u32,
}

impl Variant {
    fn new(round: u32, scene: usize, seed: u32) -> Self {
        // Odd multiplication is one-to-one modulo the power-of-two variant count.
        let id = (round
            .wrapping_mul(2341)
            .wrapping_add(seed)
            .wrapping_add(scene as u32 * 613))
            & (VARIANTS_PER_SCENE - 1);
        Self {
            id,
            entry: id & 3,
            exit: (id >> 2) & 3,
            path: (id >> 4) & 3,
            formation: (id >> 6) & 3,
            tempo: (id >> 8) & 15,
        }
    }

    fn duration(self, scene: usize) -> u64 {
        // The families have separate nominal timings. Variation is about 1.5 s.
        let seconds = SECONDS[scene] * (0.97 + self.tempo as f32 * 0.004);
        (seconds * FRAME_RATE as f32).round() as u64
    }

    fn offset(self, distance: f32, entering: bool) -> (f32, f32) {
        let side = if entering { self.entry } else { self.exit };
        match side {
            0 => (0.0, -distance),
            1 => (distance, 0.0),
            2 => (0.0, distance),
            _ => (-distance, 0.0),
        }
    }
}

fn scene_order(seed: u32, round: u32, previous: Option<usize>) -> [usize; 8] {
    let mut order = std::array::from_fn(|i| i);
    let mix = round.wrapping_mul(0x9e3779b9) ^ seed;
    for i in (1..order.len()).rev() {
        let j = hash(mix.wrapping_add(i as u32)) as usize % (i + 1);
        order.swap(i, j);
    }
    if previous == Some(order[0]) {
        order.swap(0, 1);
    }
    order
}

#[derive(Clone, Copy)]
struct Pixel {
    x: f32,
    y: f32,
    ch: char,
    noise: f32,
    lane: f32,
}

pub(crate) struct Sequence {
    order: [usize; 8],
    seed: u32,
    round: u32,
    position: usize,
    ticks: u64,
    elapsed: u64,
    variant: Variant,
    duration: u64,
    pending: bool,
    pixels: Vec<Pixel>,
    next: Vec<Cell>,
    cols: i32,
    rows: i32,
    width: f32,
    height: f32,
    left: f32,
    top: f32,
}

impl Sequence {
    pub(crate) fn new(input: &str, cols: i32, rows: i32, seed: Option<u64>) -> Self {
        let seed = seed.unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64
        }) as u32;
        let line: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
        let source_w = line.iter().map(Vec::len).max().unwrap_or(1).max(1);
        let source_h = line.len().max(1);
        let available_w = ((cols as f32 * 0.94).floor() as i32).max(1);
        let available_h = (rows / 2).max(1);
        let scale =
            (available_w as f32 / source_w as f32).min(available_h as f32 / source_h as f32);
        let width = ((source_w as f32 * scale).floor() as i32).max(1);
        let height = ((source_h as f32 * scale).round() as i32).max(1);
        let left = ((cols - width) / 2) as f32;
        let top = ((rows - height) / 2) as f32;
        let mut pixels = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let sy = ((y as f32 + 0.5) * source_h as f32 / height as f32) as usize;
                let sx = ((x as f32 + 0.5) * source_w as f32 / width as f32) as usize;
                let ch = line
                    .get(sy)
                    .and_then(|row| row.get(sx))
                    .copied()
                    .unwrap_or(' ');
                if ch != ' ' && !ch.is_control() {
                    let seed = (x + y * width) as u32;
                    pixels.push(Pixel {
                        x: x as f32 + left,
                        y: y as f32 + top,
                        ch,
                        noise: noise(seed),
                        lane: noise(seed.wrapping_add(2243)),
                    });
                }
            }
        }
        let order = scene_order(seed, 0, None);
        let variant = Variant::new(0, order[0], seed);
        Self {
            order,
            seed,
            round: 0,
            position: 0,
            ticks: 0,
            elapsed: 0,
            variant,
            duration: variant.duration(order[0]),
            pending: false,
            pixels,
            next: vec![Cell::default(); (cols * rows) as usize],
            cols,
            rows,
            width: width as f32,
            height: height as f32,
            left,
            top,
        }
    }

    pub(crate) fn advance(&mut self) {
        self.ticks += 1;
        if self.ticks > self.elapsed + self.duration {
            self.elapsed += self.duration;
            let previous = self.scene();
            self.position += 1;
            if self.position == self.order.len() {
                self.round = self.round.wrapping_add(1);
                self.order = scene_order(self.seed, self.round, Some(previous));
                self.position = 0;
            }
            self.variant = Variant::new(self.round, self.scene(), self.seed);
            self.duration = self.variant.duration(self.scene());
        }
        self.pending = true;
    }

    fn scene(&self) -> usize {
        self.order[self.position]
    }

    pub(crate) fn name(&self) -> &'static str {
        NAMES[self.scene()]
    }

    pub(crate) fn render(&mut self, out: &mut [Cell]) -> bool {
        if !self.pending {
            return false;
        }
        self.pending = false;
        self.next.fill(Cell::default());
        let scene = self.scene();
        let phase = (self.ticks - self.elapsed - 1) as f32 / self.duration as f32;
        let t = phase * SECONDS[scene];
        match scene {
            0 => self.frostfall(t),
            1 => self.forge(t),
            2 => self.orbit(t),
            3 => self.faultline(t),
            4 => self.tide(t),
            5 => self.cardinal(t),
            6 => self.lightning(t),
            _ => self.shutters(t),
        }
        if self.next != out {
            out.copy_from_slice(&self.next);
            true
        } else {
            false
        }
    }

    fn pixel(&self, index: usize) -> Pixel {
        let p = self.pixels[index];
        let x = (p.x - self.left) / self.width;
        let y = (p.y - self.top) / self.height;
        let procession = match self.variant.formation {
            0 => x,
            1 => 1.0 - x,
            2 => y,
            _ => ((x - 0.5).abs() * 1.25 + y * 0.35).min(1.0),
        };
        let lane = mix(p.lane, procession, 0.48);
        let pattern = 0x110b_u32 * self.variant.path + self.variant.id.wrapping_mul(347);
        Pixel {
            noise: mix(p.noise, noise((index as u32).wrapping_add(pattern)), 0.7),
            lane,
            ..p
        }
    }

    fn put(&mut self, x: f32, y: f32, ch: char, fg: Color, strength: f32) {
        if strength <= 0.03 {
            return;
        }
        let (x, y) = (x.round() as i32, y.round() as i32);
        if (0..self.cols).contains(&x) && (0..self.rows).contains(&y) {
            self.next[(x + y * self.cols) as usize] = Cell {
                ch,
                fg: fg.map(|v| (v as f32 * strength.clamp(0.0, 1.0)).round() as u8),
                bg: [0; 3],
            };
        }
    }

    fn frostfall(&mut self, t: f32) {
        let envelope = rise(t, 0.0, 0.7) * (1.0 - rise(t, 8.7, SECONDS[0]));
        for i in 0..130 {
            let a = noise(i + 349);
            let b = noise(i + 1092);
            let y = (b * self.rows as f32 + t * (3.0 + a * 6.0)).rem_euclid(self.rows as f32 + 3.0)
                - 1.0;
            let x = a * self.cols as f32 + (t * 1.1 + b * TAU).sin() * 2.0;
            self.put(x, y, '·', [142, 194, 224], (0.18 + a * 0.38) * envelope);
        }
        for i in 0..self.pixels.len() {
            let p = self.pixel(i);
            let intro = p.lane * 2.25 + 0.3;
            let arrival = rise(t, intro, intro + 2.15);
            let dissolve_at = 8.05 + (1.0 - (p.y - self.top) / self.height) * 0.9 + p.noise * 0.35;
            let leave = rise(t, dissolve_at, dissolve_at + 1.05);
            let (dx, dy) = self.variant.offset(10.0, true);
            let (ex, ey) = self.variant.offset(9.0, false);
            let x = p.x + (1.0 - arrival) * ((p.noise - 0.5) * 13.0 + dx) + leave * ex;
            let y =
                mix(-3.0 + dy * 0.18, p.y, arrival * arrival) + leave * leave * (8.0 + ey * 0.65);
            let sheen = ((p.x * 0.12 + p.y * 0.21 - t * 1.7).cos().max(0.0)).powi(10);
            let ink = color(
                [143, 210, 242],
                [242, 251, 255],
                sheen * 0.6 + p.noise * 0.25,
            );
            self.put(x, y, p.ch, ink, rise(t, intro, intro + 0.5) * (1.0 - leave));
        }
    }

    fn forge(&mut self, t: f32) {
        let edge = (t - 1.35) / 4.0;
        let ground = self.top + self.height + 1.5;
        let envelope = rise(t, 0.0, 1.2) * (1.0 - rise(t, 11.6, SECONDS[1]));
        let strike = ((t - 1.3).rem_euclid(1.37) / 1.37).min(1.0);
        let heat = (1.0 - strike).powi(4);
        for i in 0..145 {
            let a = noise(i + 564);
            let b = noise(i + 1934);
            let life = (t * (0.6 + b * 0.45) + a).fract();
            let x = self.left + self.width * a + life * (b - 0.5) * 14.0;
            let y = ground - life * life * (2.0 + 13.0 * b);
            self.put(
                x,
                y,
                if b > 0.8 { '▀' } else { '·' },
                [250, 96, 25],
                envelope * (1.0 - life) * (0.32 + heat * 0.65),
            );
        }
        let from_right = self.variant.entry % 2 == 1;
        let distance = edge.clamp(0.0, 1.0);
        let frontier =
            (if from_right { 1.0 - distance } else { distance }) * self.width + self.left;
        for i in 0..self.pixels.len() {
            let p = self.pixel(i);
            let position = (p.x - self.left) / self.width;
            let position = if from_right { 1.0 - position } else { position };
            let reveal = rise(edge, position - p.noise * 0.055, position + 0.04);
            let eject = rise(t, 11.15 + p.lane * 1.25, 12.6 + p.lane * 1.38);
            let glow = (1.0 - ((p.x - frontier).abs() / 15.0).clamp(0.0, 1.0))
                * (1.0 - rise(t, 5.35, 7.0));
            let ink = color(
                [208, 110, 53],
                [255, 233, 142],
                (glow + heat * 0.25 + p.noise * 0.19).min(1.0),
            );
            let (dx, dy) = self.variant.offset(10.0, false);
            self.put(
                p.x + eject * ((p.noise - 0.5) * 17.0 + dx),
                p.y - eject * eject * (7.0 + p.lane * 8.0 - dy * 0.4),
                p.ch,
                ink,
                reveal * (1.0 - eject),
            );
        }
    }

    fn orbit(&mut self, t: f32) {
        let cx = (self.cols - 1) as f32 * 0.5;
        let cy = (self.rows - 1) as f32 * 0.5;
        let ring_alpha = rise(t, 0.0, 0.8) * (1.0 - rise(t, 5.8, 8.3));
        for i in 0..200 {
            let ring = (i % 3) as f32;
            let a = i as f32 * 0.107 + t * (0.8 + ring * 0.22);
            let x = a.cos() * self.width * (0.18 + ring * 0.07);
            let y = a.sin() * self.rows as f32 * (0.15 + ring * 0.036);
            self.put(
                cx + x,
                cy + y + ring * x * 0.075,
                '·',
                [145, 169, 255],
                ring_alpha * (0.25 + a.sin().abs() * 0.55),
            );
        }
        for i in 0..self.pixels.len() {
            let p = self.pixel(i);
            let direction = if self.variant.entry % 2 == 0 {
                1.0
            } else {
                -1.0
            };
            let a = p.noise * TAU + t * 1.4 * direction + self.variant.entry as f32 * TAU / 4.0;
            let rx = cx + a.cos() * self.width * (0.08 + p.lane * 0.39);
            let ry = cy + a.sin() * self.rows as f32 * (0.09 + p.lane * 0.32);
            let reveal = rise(t, 2.1 + p.noise * 2.05, 5.85 + p.noise * 2.05);
            let collapse = rise(t, 14.4 + p.lane * 0.9, 17.95 + p.lane * 0.53);
            let twist = collapse * TAU * (0.5 + self.variant.exit as f32 * 0.13) * direction;
            let dx = p.x - cx;
            let dy = (p.y - cy) * 2.0;
            let x = cx + (dx * twist.cos() - dy * twist.sin()) * (1.0 - collapse);
            let y = cy + (dx * twist.sin() + dy * twist.cos()) * (1.0 - collapse) * 0.5;
            let glint = ((p.x * 0.27 - t * 2.2).sin().max(0.0)).powi(13);
            let ink = color(
                [134, 116, 229],
                [232, 224, 255],
                p.lane * 0.37 + glint * 0.43,
            );
            self.put(
                mix(rx, x, reveal),
                mix(ry, y, reveal),
                p.ch,
                ink,
                rise(t, 1.75 + p.noise, 3.1 + p.noise) * (1.0 - collapse),
            );
        }
    }

    fn faultline(&mut self, t: f32) {
        let ground = self.top + self.height + 1.0;
        let crack = rise(t, 0.0, 1.35);
        let envelope = (1.0 - rise(t, 11.4, SECONDS[3])) * (0.7 - rise(t, 1.8, 8.6) * 0.42);
        for x in 0..self.cols {
            let pos = x as f32 / self.cols as f32;
            if pos <= crack {
                let y = ground + ((x as f32 * 0.34).sin() * 1.1 + (x as f32 * 0.12).sin()).round();
                self.put(
                    x as f32,
                    y,
                    if x % 4 == 0 { '▄' } else { '▀' },
                    [216, 179, 100],
                    envelope,
                );
            }
        }
        for i in 0..self.pixels.len() {
            let p = self.pixel(i);
            let plate = (((p.x - self.left) / self.width) * 8.0).floor() as u32;
            let lane = noise(plate + 482);
            let lift = rise(t, 1.1 + lane * 2.3, 3.3 + lane * 2.7);
            let drop = rise(t, 9.15 + lane * 1.4, 11.15 + lane * 1.38);
            let stepped = if lift >= 0.99 {
                1.0
            } else {
                (lift * 8.0).floor() / 8.0
            };
            let (dx, dy) = self.variant.offset(11.0, true);
            let (ex, ey) = self.variant.offset(11.0, false);
            let x = p.x + (1.0 - stepped) * ((lane - 0.5) * 13.0 + dx) + drop * ex;
            let y = mix(ground + (p.y - ground) * 0.09 + dy * 0.25, p.y, stepped)
                + drop * drop * (13.0 + ey * 0.6);
            let ink = color(
                [119, 124, 101],
                [231, 220, 172],
                0.32 + lane * 0.22 + p.noise * 0.25,
            );
            self.put(x, y, p.ch, ink, rise(lift, 0.0, 0.32) * (1.0 - drop));
        }
    }

    fn tide(&mut self, t: f32) {
        let wash = rise(t, 1.35, 5.35);
        let ebb = rise(t, 12.2, 15.83);
        let crest = mix(self.top + self.height + 5.0, self.top - 4.0, wash);
        let shore = mix(self.top - 5.0, self.top + self.height + 5.0, ebb);
        let direction = if self.variant.entry % 2 == 0 {
            1.0
        } else {
            -1.0
        };
        let envelope = rise(t, 0.0, 0.95) * (1.0 - rise(t, 14.5, SECONDS[4]));
        for i in 0..175 {
            let a = noise(i + 1263);
            let b = noise(i + 321);
            let x = (a * self.cols as f32 + t * (3.5 + b * 5.0) * direction)
                .rem_euclid(self.cols as f32);
            let y = (self.top + self.height + 4.0 - wash * 2.5)
                + (x * 0.16 - t * 2.5 + b).sin() * 1.8
                + b * 3.0;
            self.put(x, y, '·', [93, 186, 198], envelope * (0.2 + b * 0.36));
        }
        for i in 0..self.pixels.len() {
            let p = self.pixel(i);
            let wave = (p.x * 0.13 - t * 2.5).sin() * 2.6 + (p.x * 0.057 + t).sin() * 1.4;
            let depth = p.y - crest - wave;
            let incoming = rise(depth, -1.6, 2.0);
            let (dx, dy) = self.variant.offset(7.0, false);
            let outgoing = rise(p.y - shore + wave * 0.8 + ebb * (dx + dy) * 0.18, -1.3, 2.4);
            let wobble = (1.0 - wash) * wave * 0.65;
            let foam = (1.0 - depth.abs() / 4.5).max(0.0) * (1.0 - wash);
            let sheen = (p.x * 0.28 + p.y * 0.31 - t * 3.3).sin().max(0.0).powi(16);
            let ink = color(
                [83, 163, 174],
                [217, 252, 240],
                foam.max(sheen * 0.37 + p.noise * 0.34),
            );
            self.put(
                p.x + wobble * 0.43 + dx * ebb * 0.4,
                p.y + wobble + dy * ebb * 0.4,
                p.ch,
                ink,
                incoming * outgoing * envelope,
            );
        }
    }

    fn cardinal(&mut self, t: f32) {
        let v = self.variant;
        let in_dist = if v.entry % 2 == 0 {
            self.rows as f32
        } else {
            self.cols as f32
        };
        let out_dist = if v.exit % 2 == 0 {
            self.rows as f32
        } else {
            self.cols as f32
        };
        let (ix, iy) = v.offset(in_dist, true);
        let (ox, oy) = v.offset(out_dist, false);
        let in_cross = (iy / in_dist, -ix / in_dist);
        let hue = [194, 215, 187];
        for i in 0..self.pixels.len() {
            let p = self.pixel(i);
            let delay = match v.path {
                0 => 0.0,
                1 => (p.x - self.left) / self.width * 0.53,
                2 => (p.y - self.top) / self.height * 0.62,
                _ => p.lane * 0.7,
            };
            let arrival = rise(t, 0.18 + delay, 3.2 + delay);
            let leave = rise(t, 6.35 + p.lane * 0.38, 8.82 + p.lane * 0.23);
            let sway = (arrival * TAU).sin() * if v.path == 0 { 0.0 } else { 2.25 };
            let x = p.x + (1.0 - arrival) * ix + leave * ox + sway * in_cross.0;
            let y = p.y + (1.0 - arrival) * iy + leave * oy + sway * in_cross.1;
            let trail = (1.0 - arrival) * rise(t, 0.8, 1.65);
            self.put(
                x + (ix / in_dist) * 3.0,
                y + (iy / in_dist) * 2.0,
                '·',
                [104, 151, 129],
                trail * 0.72,
            );
            let ink = color([127, 166, 143], hue, p.noise * 0.45 + arrival * 0.5);
            self.put(x, y, p.ch, ink, 1.0 - leave);
        }
    }

    fn strike_index(&self, ordinal: usize) -> usize {
        match self.variant.formation {
            0 => ordinal,
            1 => 7 - ordinal,
            2 => (ordinal * 3 + self.variant.path as usize) % 8,
            _ => (ordinal * 5 + 2 + self.variant.entry as usize) % 8,
        }
    }

    fn lightning(&mut self, t: f32) {
        let v = self.variant;
        let cx = (self.cols - 1) as f32 * 0.5;
        let cy = (self.rows - 1) as f32 * 0.5;
        let far = v.offset(
            if v.entry % 2 == 0 {
                self.rows as f32 * 0.35
            } else {
                self.cols as f32 * 0.41
            },
            true,
        );
        let tip = (cx + far.0, cy + far.1);
        let stone = rise(t, 0.0, 1.9) * (1.0 - rise(t, 19.9, SECONDS[6]));
        for y in 0..self.height.round() as i32 + 4 {
            for x in 0..self.width.round() as i32 + 2 {
                let speck = noise((x + y * self.cols) as u32 + v.id * 83);
                let joint = y % 4 == 0 && (x + (y / 4) * 7) % 17 != 0;
                let visible = joint || speck > 0.92;
                if visible {
                    self.put(
                        x as f32 + self.left - 1.0,
                        y as f32 + self.top - 2.0,
                        if joint { '─' } else { '·' },
                        [88, 78, 70],
                        stone * (if joint { 0.49 } else { 0.72 }),
                    );
                }
            }
        }
        let cadence = 1.46 + v.path as f32 * 0.085;
        let first = 2.15;
        let wand_alpha = rise(t, 0.8, 2.05) * (1.0 - rise(t, 14.0, 15.7));
        let base = (
            tip.0 + far.0.signum() * 4.0 + 1.0,
            tip.1 + far.1.signum() * 3.0 + 1.0,
        );
        for i in 1..=8 {
            let ratio = i as f32 / 8.0;
            self.put(
                mix(tip.0, base.0, ratio),
                mix(tip.1, base.1, ratio),
                '▄',
                [195, 123, 76],
                wand_alpha * (0.95 - ratio * 0.31),
            );
        }

        for i in 0..self.pixels.len() {
            let p = self.pixel(i);
            let zone = (((p.x - self.left) / self.width * 8.0).floor() as usize).min(7);
            let strike = (0..8).find(|&j| self.strike_index(j) == zone).unwrap_or(0);
            let hit = first + strike as f32 * cadence + 0.27;
            let burn = rise(t, hit + p.noise * 0.28, hit + 0.63 + p.lane * 0.36);
            let heat = 1.0 - rise(t, hit + 0.6, hit + 3.2);
            let fall = rise(t, 19.15 + p.lane * 1.24, 21.5 + p.lane * 1.15);
            let (dx, dy) = v.offset(6.0, false);
            let ink = color(
                [153, 141, 128],
                [217, 240, 255],
                heat * 0.79 + p.noise * 0.16,
            );
            self.put(
                p.x + dx * fall,
                p.y + fall * (5.0 + dy),
                p.ch,
                ink,
                burn * (1.0 - fall),
            );
        }

        let ordinal = ((t - first) / cadence).floor();
        if (0.0..8.0).contains(&ordinal) {
            let ordinal = ordinal as usize;
            let age = t - first - ordinal as f32 * cadence;
            let alpha = rise(age, 0.0, 0.09) * (1.0 - rise(age, 0.35, 0.91));
            let steps = 80;
            let target_x = self.left + (self.strike_index(ordinal) as f32 + 0.5) * self.width / 8.0;
            let target_y =
                self.top + self.height * (0.2 + noise(v.id + ordinal as u32 * 37) * 0.64);
            for j in 0..steps {
                let u = (j as f32 / (steps - 1) as f32) * rise(age, 0.0, 0.29);
                let segment = (u * 10.0).floor();
                let kink = noise(v.id + ordinal as u32 * 103 + segment as u32 * 67) - 0.5;
                let bend = (u * TAU * (1.0 + v.path as f32 * 0.2)).sin() * 2.0;
                let jitter = (kink * 6.0 + bend) * (u * std::f32::consts::PI).sin();
                let horizontal = v.entry % 2 == 0;
                let x = mix(tip.0, target_x, u) + if horizontal { jitter } else { 0.0 };
                let y = mix(tip.1, target_y, u) + if horizontal { 0.0 } else { jitter };
                self.put(
                    x,
                    y,
                    if j % 3 == 0 { '▀' } else { '·' },
                    [166, 214, 254],
                    alpha * 0.83,
                );
                if (24..55).contains(&j) && j % 5 == 0 {
                    self.put(
                        x + kink * 4.0,
                        y + jitter * 0.34 + 1.0,
                        '·',
                        [118, 167, 210],
                        alpha * 0.52,
                    );
                }
            }
            for i in 0..31 {
                let a = noise(v.id + ordinal as u32 * 157 + i) * TAU;
                let flight = rise(age, 0.28, 1.26) * (3.0 + noise(i + 731) * 9.0);
                self.put(
                    target_x + a.cos() * flight,
                    target_y + a.sin() * flight * 0.6 + flight * flight * 0.025,
                    '·',
                    [219, 167, 111],
                    rise(age, 0.23, 0.4) * (1.0 - rise(age, 0.63, 1.31)),
                );
            }
        }
        self.put(tip.0, tip.1, '◆', [185, 218, 253], wand_alpha);
    }

    fn shutters(&mut self, t: f32) {
        let v = self.variant;
        let split = 7 + v.path as i32 * 2;
        let gate = rise(t, 0.0, 1.8) * (1.0 - rise(t, 8.0, 9.5));
        for lane in 1..split {
            let x = self.left + self.width * lane as f32 / split as f32;
            for y in 0..self.rows {
                if (y + lane) % 3 == 0 {
                    self.put(x, y as f32, '┊', [125, 97, 152], gate * 0.7);
                }
            }
        }
        let vertical = v.entry % 2 == 0;
        for i in 0..self.pixels.len() {
            let p = self.pixel(i);
            let lane = (((p.x - self.left) / self.width) * split as f32).floor() as u32;
            let rack = noise(v.id + lane * 312);
            let order = match v.formation {
                0 => lane as f32 / split as f32,
                1 => 1.0 - lane as f32 / split as f32,
                2 => ((lane as f32 / split as f32) - 0.5).abs() * 1.9,
                _ => rack,
            };
            let fitting = rise(t, 1.65 + order * 5.2, 4.2 + order * 5.2);
            let closing = rise(t, 15.6 + rack * 2.4, 17.85 + rack * 2.57);
            let sign = if (lane + v.entry) % 2 == 0 { 1.0 } else { -1.0 };
            let throw = (1.0 - fitting) * sign;
            let release = if (lane + v.exit) % 2 == 0 {
                closing
            } else {
                -closing
            };
            let (dx, dy) = if vertical {
                (
                    release * self.width / split as f32,
                    throw * self.rows as f32 * 0.78,
                )
            } else {
                (throw * self.width * 0.44, release * self.rows as f32 * 0.53)
            };
            let snap = ((t - 4.5 - order * 4.8).abs() * 0.7).min(1.0);
            let ink = color([156, 100, 177], [243, 206, 232], 0.24 + (1.0 - snap) * 0.6);
            self.put(
                p.x + dx,
                p.y + dy,
                p.ch,
                ink,
                rise(t, 1.0 + order * 5.1, 2.15 + order * 5.1) * (1.0 - closing),
            );
        }
    }
}

fn rise(t: f32, start: f32, end: f32) -> f32 {
    let v = ((t - start) / (end - start)).clamp(0.0, 1.0);
    v * v * (3.0 - 2.0 * v)
}

fn mix(from: f32, to: f32, amount: f32) -> f32 {
    from + (to - from) * amount
}

fn color(from: Color, to: Color, amount: f32) -> Color {
    std::array::from_fn(|i| mix(from[i] as f32, to[i] as f32, amount.clamp(0.0, 1.0)).round() as u8)
}

fn hash(seed: u32) -> u32 {
    let mut x = seed.wrapping_add(0x9e3779b9);
    x = (x ^ (x >> 16)).wrapping_mul(0x85ebca6b);
    x = (x ^ (x >> 13)).wrapping_mul(0xc2b2ae35);
    x ^ (x >> 16)
}

fn noise(seed: u32) -> f32 {
    hash(seed) as f32 / u32::MAX as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn playlist_has_32768_unique_variants_and_no_adjacent_family_repeats() {
        let mut sequence = Sequence::new("██\n██", 137, 33, Some(69));
        let mut distinct = HashSet::new();
        let mut elapsed = 0;
        let mut previous = None;
        for _ in 0..(NAMES.len() as u32 * VARIANTS_PER_SCENE) {
            assert_ne!(previous, Some(sequence.scene()));
            assert!(distinct.insert((sequence.scene(), sequence.variant.id)));
            previous = Some(sequence.scene());
            elapsed += sequence.duration;
            let old_duration = sequence.duration;
            sequence.ticks = sequence.elapsed + sequence.duration;
            sequence.advance();
            assert_ne!(old_duration, sequence.duration);
        }
        assert!(elapsed > 24 * 3600 * FRAME_RATE as u64);
    }

    #[test]
    fn scenes_change_geometry_and_resolve_to_legible_width() {
        let art = "████ ▄██▄\n██   █  █\n██▀▀ ▀██▀";
        let mut sequence = Sequence::new(art, 80, 24, Some(1));
        let mut out = vec![Cell::default(); 80 * 24];
        let mut intro_geometry = HashSet::new();
        for scene in 0..NAMES.len() {
            sequence.order[0] = scene;
            sequence.variant = Variant::new(2, scene, 1);
            sequence.duration = sequence.variant.duration(scene);
            sequence.ticks = (sequence.duration as f32 * 0.14) as u64;
            sequence.pending = true;
            sequence.render(&mut out);
            let intro: Vec<_> = out.iter().map(|cell| cell.ch != ' ').collect();
            assert!(
                intro_geometry.insert(intro),
                "duplicate intro geometry for {}",
                NAMES[scene]
            );
            sequence.ticks = (sequence.duration as f32 * 0.61) as u64;
            sequence.pending = true;
            sequence.render(&mut out);
            let occupied = out
                .iter()
                .filter(|cell| matches!(cell.ch, '█' | '▀' | '▄'))
                .count();
            assert!(
                occupied * 100 >= sequence.pixels.len() * 84,
                "{}: {occupied}",
                NAMES[scene]
            );
        }
    }

    #[test]
    fn narrow_outputs_fit_the_wordmark() {
        let input = "█".repeat(128);
        for (cols, rows) in [(1, 1), (32, 12), (80, 24), (137, 33), (274, 66)] {
            let sequence = Sequence::new(&input, cols, rows, Some(1));
            assert!(sequence.width <= cols as f32);
            assert!(sequence.height <= rows as f32);
            assert!(
                sequence
                    .pixels
                    .iter()
                    .all(|p| p.x < cols as f32 && p.y < rows as f32)
            );
        }
    }
}
