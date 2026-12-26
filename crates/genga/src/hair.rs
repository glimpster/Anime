//! Hair drawn as overlapping locks. Every lock is a ribbon that ends in a point, with its own shadow, strands and shine.

use crate::canvas::{Canvas, Paint};
use crate::math::{V2, V3, hash, lerp, saturate, smoothstep, v2, v3};
use crate::pen::Pen;
use crate::raster::{Mask, Nib, Path, curve, stroke};

/// One lock in drawing units, from the root to the tip.
#[derive(Clone, Debug)]
pub struct Lock {
    spine: Vec<V2>,
    half_width: f32,
    /// Width at the root compared with the widest place.
    root: f32,
    /// Where the lock is widest, 0..1.
    belly: f32,
    /// How long the lock keeps its width. 1.45 is a slender leaf, higher values end more bluntly.
    pub full: f32,
    /// The share of a longer lock that this one covers. It continues the colours of that lock.
    span: [f32; 2],
    /// The share of its length that is drawn. The rest goes around the head and out of sight.
    seen: f32,
    /// Shadow that this lock throws on what lies below, 0..1.
    pub lift: f32,
    /// How strongly the lock shines along its length, 0..1. If empty, the place in the drawing decides.
    pub gloss: Vec<f32>,
}

#[derive(Clone, Copy, Debug)]
pub struct HairTone {
    pub root: V3,
    pub tip: V3,
    pub shade: V3,
    pub strand: V3,
    pub shine: V3,
    pub line: V3,
}

impl HairTone {
    /// All tones of a hair colour. Shadows lean toward blue, as they do under an open sky.
    pub const fn of(color: V3, shine: V3) -> HairTone {
        const fn dark(color: V3, by: f32) -> V3 {
            v3(color.x * by, color.y * by * 0.94, color.z * by * 1.12)
        }
        HairTone { root: dark(color, 0.58), tip: color, shade: dark(color, 0.24), strand: dark(color, 0.32), shine, line: dark(color, 0.07) }
    }
}

/// How light shows on hair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gloss {
    /// A ring of many small lights around the head.
    Ring,
    /// Long pointed lights that follow the locks.
    Streaks,
    /// Flat hair with a few short dashes.
    Dashes,
}

pub struct HairLook<'a> {
    pub tone: HairTone,
    pub gloss: Gloss,
    /// Direction toward the light in drawing units.
    pub light: V2,
    /// How strongly the hair shines at a place of the drawing, 0..1. A band across the head forms the ring of light.
    pub shine: &'a dyn Fn(V2) -> f32,
    /// Fine lines per drawing unit of width.
    pub strands: f32,
    pub line_width: f32,
    /// Share of each lock that lies in shadow, 0..1.
    pub shade: f32,
    pub seed: i32,
}

/// Air that moves the hair. The tip follows more than the root.
#[derive(Clone, Copy, Debug)]
pub struct Wind {
    pub time: f32,
    /// How far the tips swing, in drawing units.
    pub swing: f32,
    /// Constant push at the tips.
    pub push: V2,
    /// Seconds for one wave to pass.
    pub period: f32,
}

impl Wind {
    pub const STILL: Wind = Wind { time: 0.0, swing: 0.0, push: v2(0.0, 0.0), period: 1.0 };

    pub fn moved(&self, p: V2, share: f32, length: f32, phase: f32) -> V2 {
        let reach = share.powf(1.6) * (length / 260.0).min(1.6);
        let angle = std::f32::consts::TAU * (self.time / self.period - share * 0.55) + phase + p.y * 0.004;
        let gust = angle.sin() + 0.45 * (angle * 1.73 + 1.1).sin();
        let across = v2(0.45, 1.0) * (gust * self.swing) + v2(1.0, 0.0) * ((angle * 0.61 + 0.7).sin() * self.swing * 0.5);
        p + (across + self.push) * reach
    }
}

impl Lock {
    pub fn new(half_width: f32, root: f32, belly: f32, spine: &str) -> Lock {
        Lock { spine: curve(spine), half_width, root, belly, full: 1.45, span: [0.0, 1.0], seen: 1.0, lift: 1.0, gloss: Vec::new() }
    }

    pub fn along(half_width: f32, root: f32, belly: f32, spine: Vec<V2>) -> Lock {
        Lock { spine, half_width, root, belly, full: 1.45, span: [0.0, 1.0], seen: 1.0, lift: 1.0, gloss: Vec::new() }
    }

    pub fn lifted(mut self, lift: f32) -> Lock {
        self.lift = lift;
        self
    }

    pub fn blown(mut self, wind: &Wind, seed: i32) -> Lock {
        let phase = hash(seed, 3, 71) * 2.6;
        let length = self.length();
        let last = (self.spine.len() - 1).max(1) as f32;
        for (i, p) in self.spine.iter_mut().enumerate() {
            *p = wind.moved(*p, i as f32 / last, length, phase);
        }
        self
    }

    pub fn bent(mut self, bend: impl Fn(V2) -> V2) -> Lock {
        for p in &mut self.spine {
            *p = bend(*p);
        }
        self
    }

    /// Keeps the lock from its root up to a share of the length of the longest lock it belongs to.
    pub fn until(mut self, share: f32) -> Option<Lock> {
        let [from, to] = self.span;
        let seen = saturate((share - from) / (to - from));
        if seen * (to - from) < 0.22 {
            return None;
        }
        let steps = self.spine.len() - 1;
        self.spine = (0..=steps).map(|k| self.frame(k as f32 / steps as f32 * seen).0).collect();
        if !self.gloss.is_empty() {
            self.gloss = (0..=steps).map(|k| self.gloss_at(k as f32 / steps as f32 * seen)).collect();
        }
        self.span = [from, lerp(from, to, seen)];
        self.seen = seen;
        Some(self)
    }

    fn length(&self) -> f32 {
        self.spine.windows(2).map(|w| (w[1] - w[0]).length()).sum()
    }

    /// Breaks the lower part of the lock into thinner ones that grow out of it and spread at the tips.
    pub fn split(&self, count: usize, spread: f32, seed: i32) -> Vec<Lock> {
        (0..count)
            .map(|i| {
                let random = |k: i32| hash(i as i32, k, seed) - 0.5;
                let side = if count > 1 { (i as f32 + 0.5 + random(1) * 0.7) / count as f32 * 2.0 - 1.0 } else { random(1) };
                let start = lerp(0.05, 0.38, hash(i as i32, 6, seed));
                let end = 1.0 - 0.24 * (random(2) + 0.5) * smoothstep(0.0, 1.0, side.abs() + 0.25);
                let curl = random(3) * self.half_width * 1.3;
                let steps = 26;
                let spine = (0..=steps)
                    .map(|k| {
                        let t = lerp(start, end, k as f32 / steps as f32);
                        let fan = lerp(1.0 - 0.5 / count as f32, spread, smoothstep(0.35, 1.0, t));
                        let (place, normal) = self.frame(t);
                        place + normal * (side * fan * self.half_width * lerp(self.root, 1.0, saturate(t / self.belly)) + curl * t * t)
                    })
                    .collect();
                let gloss = if self.gloss.is_empty() {
                    Vec::new()
                } else {
                    (0..=steps).map(|k| self.gloss_at(lerp(start, end, k as f32 / steps as f32))).collect()
                };
                let width = self.half_width / count as f32 * (1.30 + 0.9 * random(4));
                Lock { spine, half_width: width, root: 0.22, belly: 0.45, full: self.full.min(1.7), span: [start, end], seen: 1.0, lift: self.lift * 0.45, gloss }
            })
            .collect()
    }

    fn frame(&self, t: f32) -> (V2, V2) {
        let last = self.spine.len() - 1;
        let place = saturate(t) * last as f32;
        let i = (place as usize).min(last.saturating_sub(1));
        let (a, b) = (self.spine[i], self.spine[(i + 1).min(last)]);
        let before = self.spine[i.saturating_sub(1)];
        let after = self.spine[(i + 2).min(last)];
        let share = place - i as f32;
        let direction = (b - before).normalized().lerp((after - a).normalized(), share).normalized();
        (a.lerp(b, share), direction.perpendicular())
    }

    fn half_at(&self, t: f32) -> f32 {
        let t = t * self.seen;
        let shape = if t < self.belly {
            let s = t / self.belly;
            lerp(self.root, 1.0, s * (2.0 - s))
        } else {
            let s = (t - self.belly) / (1.0 - self.belly);
            (1.0 - s.powf(self.full)).max(0.0)
        };
        // A lock that passes out of sight ends in a point, never in a straight cut.
        let point = if self.seen < 1.0 { smoothstep(self.seen, self.seen * 0.70, t).sqrt() } else { 1.0 };
        self.half_width * shape * point
    }

    /// The point at share `t` of the length and at `side` of the width, -1..1.
    pub fn at(&self, t: f32, side: f32) -> V2 {
        let (place, normal) = self.frame(t);
        place + normal * (side * self.half_at(t))
    }

    fn shine(&self, look: &HairLook, t: f32, side: f32) -> f32 {
        if self.gloss.is_empty() { (look.shine)(self.at(t, side)) } else { self.gloss_at(t) }
    }

    fn gloss_at(&self, t: f32) -> f32 {
        let place = saturate(t) * (self.gloss.len() - 1) as f32;
        let i = place as usize;
        lerp(self.gloss[i], self.gloss[(i + 1).min(self.gloss.len() - 1)], place - i as f32)
    }

    fn line(&self, from: f32, to: f32, side: impl Fn(f32) -> f32) -> Vec<V2> {
        let steps = ((to - from) * 40.0).ceil().max(4.0) as usize;
        (0..=steps)
            .map(|i| {
                let t = lerp(from, to, i as f32 / steps as f32);
                self.at(t, side(t))
            })
            .collect()
    }

    fn ribbon(&self, from: f32, to: f32, sides: impl Fn(f32) -> (f32, f32)) -> Path {
        let mut outline = self.line(from, to, |t| sides(t).0);
        let mut back = self.line(from, to, |t| sides(t).1);
        back.reverse();
        outline.extend(back);
        Path::polygon(outline)
    }

    pub fn outline(&self) -> Path {
        self.ribbon(0.0, 1.0, |_| (-1.0, 1.0))
    }

    pub fn mask(&self, pen: &Pen) -> Mask {
        pen.mask_of(self.outline())
    }

    pub fn draw(&self, pen: &mut Pen, look: &HairLook, seed: i32) {
        let unit = pen.unit();
        let tone = &look.tone;
        let mask = self.mask(pen);
        if self.lift > 0.0 {
            let drop = (v2(0.0, 1.0) - look.light * 0.7) * (self.half_width * 0.22 + 3.0) * unit;
            let shadow = mask.shifted(drop).softened(1.6 * unit);
            pen.canvas.multiply(&shadow, V3::splat(0.25).lerp(tone.shade / tone.root.max(V3::splat(1e-3)), 0.6), 0.62 * self.lift);
        }
        let ends = Paint::Linear { from: pen.put(self.at(0.0, 0.0)), to: pen.put(self.at(1.0, 0.0)), start: tone.root.lerp(tone.tip, self.span[0]), end: tone.root.lerp(tone.tip, self.span[1]) };
        pen.canvas.fill(&mask, ends, 1.0);

        let random = |k: i32| hash(seed, k, look.seed);
        let away = if self.frame(0.5).1.dot(look.light) > 0.0 { -1.0 } else { 1.0 };
        if look.shade > 0.0 {
            // Some locks catch the light almost fully, others turn away. Equal shadows would look like stripes.
            let deep = if random(1) < 0.4 { 0.16 } else { lerp(0.45, 1.25, random(8)) } * look.shade;
            let (from, to) = (0.02 + 0.2 * random(2), 0.80 + 0.19 * random(3));
            let wave = random(4) * 6.0;
            let shape = self.ribbon(from, to, |t| {
                let s = (t - from) / (to - from);
                let inner = lerp(1.0, 1.0 - 2.0 * deep, (s * std::f32::consts::PI).sin().max(0.0).powf(0.55));
                (away * (inner + 0.16 * (s * 9.0 + wave).sin() * deep), away * 1.02)
            });
            let shape = pen.mask_of(shape).inside(&mask);
            pen.canvas.fill(&shape, tone.shade, 0.92);
        }

        let count = (self.half_width * 2.0 * look.strands).ceil() as i32;
        for i in 0..count {
            let pick = |k: i32| hash(seed * 37 + i, k, look.seed + 11);
            let side = ((i as f32 + pick(1)) / count as f32 * 2.0 - 1.0) * 0.92;
            let from = pick(2) * 0.6;
            let to = lerp(from + 0.2, 1.0, pick(3));
            let line: Vec<V2> = self.line(from, to, |t| side + 0.06 * (t * 7.0 + pick(4) * 6.0).sin()).iter().map(|p| pen.put(*p)).collect();
            let nib = Nib::new(look.line_width * unit * pen.weight * lerp(0.35, 0.95, pick(5)), 0.4, 0.5);
            let strand = pen.canvas.mask(&stroke(&line, nib)).inside(&mask);
            let light = pick(6) > 0.72;
            pen.canvas.fill(&strand, if light { tone.shine } else { tone.strand }, if light { 0.22 } else { 0.7 });
        }

        match look.gloss {
            Gloss::Ring => self.draw_ring(pen, look, seed, &mask),
            Gloss::Streaks => self.draw_streaks(pen, look, seed, &mask, away),
            Gloss::Dashes => self.draw_dash(pen, look, seed, &mask),
        }

        for side in [-1.0, 1.0] {
            let weight = if side == away { 1.25 } else { 0.8 };
            // Where a lock grows out of another one, no line shows its beginning.
            let from = if self.span[0] > 0.0 { lerp(0.35, 0.6, random(7 + side as i32)) } else { lerp(0.04, 0.3, random(7 + side as i32)) };
            let line: Vec<V2> = self.line(from, 1.0, |_| side).iter().map(|p| pen.put(*p)).collect();
            pen.canvas.ink(&line, Nib::new(look.line_width * unit * pen.weight * weight, 0.5, 0.12), tone.line, 1.0);
        }
    }

    fn draw_ring(&self, pen: &mut Pen, look: &HairLook, seed: i32, mask: &Mask) {
        let (unit, tone) = (pen.unit(), &look.tone);
        let count = (self.half_width * 2.0 / 3.4).ceil() as i32;
        for i in 0..count {
            let pick = |k: i32| hash(seed * 53 + i, k, look.seed + 29);
            let side = (i as f32 + 0.5 + (pick(1) - 0.5)) / count as f32 * 2.0 - 1.0;
            let limit = lerp(0.2, 1.1, pick(2));
            let bright: Vec<f32> =
                (0..=48).map(|k| k as f32 / 48.0).filter(|t| self.shine(look, *t, side) > limit).collect();
            let (Some(from), Some(to)) = (bright.first(), bright.last()) else { continue };
            if to - from < 0.04 {
                continue;
            }
            let line: Vec<V2> = self.line(*from, *to, |_| side * 0.94).iter().map(|p| pen.put(*p)).collect();
            let nib = Nib::new(unit * lerp(1.0, 4.6, pick(3) * pick(3)), 0.5, 0.5);
            let shine = pen.canvas.mask(&stroke(&line, nib)).inside(&mask);
            pen.canvas.fill(&shine, tone.shine, lerp(0.45, 0.95, pick(4)));
        }
    }

    /// One or two long lights, pointed at both ends, that lean toward the light side of the lock.
    fn draw_streaks(&self, pen: &mut Pen, look: &HairLook, seed: i32, mask: &Mask, away: f32) {
        let random = |k: i32| hash(seed, k, look.seed + 91);
        if self.half_width < 4.0 || random(1) < 0.25 {
            return;
        }
        let count = if self.half_width > 14.0 { 2 } else { 1 };
        for i in 0..count {
            let pick = |k: i32| hash(seed * 7 + i, k, look.seed + 92);
            let from = lerp(0.02, 0.22, pick(1));
            let to = lerp(0.55, 0.88, pick(2));
            let middle = -away * lerp(0.05, 0.75, (i as f32 + pick(3)) / count as f32);
            let half = lerp(0.10, 0.28, pick(4));
            let shape = self.ribbon(from, to, |t| {
                let s = (t - from) / (to - from);
                let swell = (s * std::f32::consts::PI).sin().max(0.0).powf(0.8) * half;
                (middle - swell, middle + swell)
            });
            let light = lerp(0.35, 1.0, self.gloss.iter().copied().fold(0.0, f32::max));
            pen.canvas.fill(&pen.mask_of(shape).inside(mask), look.tone.shine, light * lerp(0.5, 0.9, pick(5)));
        }
    }

    fn draw_dash(&self, pen: &mut Pen, look: &HairLook, seed: i32, mask: &Mask) {
        let random = |k: i32| hash(seed, k, look.seed + 93);
        let brightest = (0..self.gloss.len()).max_by(|a, b| self.gloss[*a].total_cmp(&self.gloss[*b]));
        let Some(place) = brightest.filter(|i| self.gloss[*i] > 0.5) else { return };
        if random(1) < 0.55 {
            return;
        }
        let at = place as f32 / (self.gloss.len() - 1).max(1) as f32 + (random(2) - 0.5) * 0.10;
        let long = lerp(0.03, 0.08, random(3));
        let side = (random(4) - 0.5) * 1.2;
        let line: Vec<V2> = self.line((at - long).max(0.0), (at + long).min(1.0), |_| side).iter().map(|p| pen.put(*p)).collect();
        let dash = pen.canvas.mask(&stroke(&line, Nib::tapered(lerp(2.2, 4.2, random(5)) * pen.unit()))).inside(mask);
        pen.canvas.fill(&dash, look.tone.shine, 0.85);
    }
}

/// Draws locks in order. Later locks lie on top.
pub fn draw_locks(pen: &mut Pen, locks: &[Lock], look: &HairLook) {
    for (i, lock) in locks.iter().enumerate() {
        lock.draw(pen, look, i as i32 + look.seed * 101);
    }
}

/// Many single hairs that follow the guides and fill the space between them, like hair after a comb.
pub fn comb(pen: &mut Pen, guides: &[Vec<V2>], count: i32, wind: &Wind, look: &HairLook) {
    let on = |line: &[V2], t: f32| {
        let place = saturate(t) * (line.len() - 1) as f32;
        let i = (place as usize).min(line.len() - 2);
        line[i].lerp(line[i + 1], place - i as f32)
    };
    let tone = &look.tone;
    // Thinner lines need more of them to cover the same area.
    let count = (count as f32 / pen.weight.powf(1.5)) as i32;
    for i in 0..count {
        let random = |k: i32| hash(i, k, look.seed + 500);
        let place = random(1) * (guides.len() - 1) as f32;
        let row = (place as usize).min(guides.len() - 2);
        let share = place - row as f32;
        let from = (random(2) * 1.4 - 0.5).max(0.0) * 0.8;
        let to = lerp(from + 0.25, 1.0, random(3));
        let sway = (random(4) - 0.5) * 9.0;
        let line: Vec<V2> = (0..=26)
            .map(|k| {
                let t = lerp(from, to, k as f32 / 26.0);
                let p = on(&guides[row], t).lerp(on(&guides[row + 1], t), share);
                wind.moved(p + v2(0.2, 1.0) * (sway * t * t), t, 240.0, random(9) * 2.6)
            })
            .collect();
        let color = match (random(5) * 10.0) as i32 {
            0..=2 => tone.shade,
            3..=4 => tone.strand,
            5..=6 => tone.root,
            _ => tone.tip,
        };
        pen.ink_points(&line, Nib::new(look.line_width * lerp(0.5, 1.7, random(6)), 0.15, 0.5), color);
        let limit = lerp(0.35, 1.1, random(7));
        let bright: Vec<V2> = line.iter().copied().filter(|p| (look.shine)(*p) > limit).collect();
        if bright.len() > 2 {
            pen.ink_points(&bright, Nib::new(look.line_width * lerp(0.9, 2.2, random(8)), 0.4, 0.4), tone.shine);
        }
    }
}

/// A new empty cel that `draw` paints with a pen placed like `pen`.
pub fn on_new_cel(pen: &Pen, draw: impl FnOnce(&mut Pen)) -> Canvas {
    let mut cel = Canvas::like(pen.canvas);
    draw(&mut Pen { canvas: &mut cel, place: pen.place, bend: pen.bend, flipped: pen.flipped, drawing: pen.drawing, wobble: pen.wobble, weight: pen.weight });
    cel
}
