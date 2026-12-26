//! Hairstyles in space. A tuft is a sheet of hair between two guides that run over the skull. It falls apart into a few
//! large locks. Each lock is one bent surface, so the engine knows which lock lies in front, where the light meets it and
//! which lock throws a shadow. Ink is drawn only where one lock ends in front of another one.

use crate::brush::contour;
use crate::form::{Knot, Net, Relief, Spot, Stance, flat};
use crate::hair::{HairTone, Wind, on_new_cel};
use crate::math::{Affine, V2, V3, hash, lerp, saturate, smoothstep, v2, v3};
use crate::pen::Pen;
use crate::raster::{Mask, Nib, Path, smooth_curve};
use crate::sculpt::Sculpt;

/// Locks between two guides. A guide lists places as "angle,height,gap": the angle around the head in degrees (0 in
/// front, 90 at the viewer's right, 180 at the back), the height, and the distance from the skull.
#[derive(Clone, Copy, Debug)]
pub struct Tuft {
    pub from: &'static str,
    pub to: &'static str,
    /// Number of large locks.
    pub count: usize,
    /// The share of its length after which a lock becomes narrower and leaves its neighbours, 0..1.
    pub parted: f32,
    /// Width at the root compared with the widest place.
    pub root: f32,
    /// The roots lie open, as at a hairline that is combed back. Fine hairs grow out of the skin there.
    pub bare: bool,
    /// Number of smaller locks that show their tips beside each large one.
    pub tips: usize,
    /// Higher layers lie on top of lower ones.
    pub layer: f32,
    /// Long hair that hangs straight down instead of following the neck.
    pub hanging: bool,
    /// Also grows on the other side of the head.
    pub mirrored: bool,
    /// How unequal the locks are, 0..1.
    pub loose: f32,
    /// How far the locks swing to the sides on their way down, in drawing units.
    pub wave: f32,
    /// How much the wind takes the locks. Hair that lies on the head hardly moves.
    pub airy: f32,
}

impl Tuft {
    pub const fn new(from: &'static str, to: &'static str, count: usize) -> Tuft {
        Tuft { from, to, count, parted: 0.45, root: 0.75, bare: false, tips: 1, layer: 0.0, hanging: false, mirrored: false, loose: 0.5, wave: 0.0, airy: 1.0 }
    }
    pub const fn both(self) -> Tuft {
        Tuft { mirrored: true, ..self }
    }
    pub const fn hanging(self) -> Tuft {
        Tuft { hanging: true, ..self }
    }
    pub const fn on(self, layer: f32) -> Tuft {
        Tuft { layer, ..self }
    }
    pub const fn parted(self, parted: f32) -> Tuft {
        Tuft { parted, ..self }
    }
    pub const fn tips(self, tips: usize) -> Tuft {
        Tuft { tips, ..self }
    }
    pub const fn rooted(self, root: f32) -> Tuft {
        Tuft { root, ..self }
    }
    pub const fn bare(self) -> Tuft {
        Tuft { bare: true, root: 1.0, ..self }
    }
    pub const fn wavy(self, wave: f32) -> Tuft {
        Tuft { wave, ..self }
    }
    pub const fn airy(self, airy: f32) -> Tuft {
        Tuft { airy, ..self }
    }
    pub const fn loose(self, loose: f32) -> Tuft {
        Tuft { loose, ..self }
    }
}

/// How light shows on hair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gloss {
    /// A band of pointed lights around the head.
    Ring,
    /// Long pointed lights that follow the locks.
    Streaks,
    /// Flat hair with a few short lights.
    Dashes,
}

/// The paint of a hairstyle and the light on it.
#[derive(Clone, Copy, Debug)]
pub struct Finish {
    pub tone: HairTone,
    pub gloss: Gloss,
    /// Points to the light.
    pub toward: V3,
    /// How far the shadow reaches into the light.
    pub border: f32,
}

struct Clump {
    /// The direction in which the hair grows, row by row.
    course: Vec<V3>,
    /// The length, and half the width at the widest place, in drawing units.
    length: f32,
    half_width: f32,
    bare: bool,
    /// How much the lock itself turns away from the light.
    turned: f32,
    /// Smaller locks between the large ones have no light and no fold of their own.
    large: bool,
    seed: i32,
}

pub struct Groomed {
    clumps: Vec<Clump>,
    nets: Vec<Net>,
    front: Relief,
    behind: Relief,
}

const GUIDE: usize = 28;
const ROWS: usize = 40;
const COLUMNS: usize = 11;
/// The longest edge of a gap between locks that shows the hair below, in drawing units.
const WIDEST_GAP: f32 = 110.0;

fn guide(specification: &str) -> Vec<V3> {
    let knots: Vec<[f32; 3]> = specification
        .split_whitespace()
        .map(|word| {
            let values: Vec<f32> = word.split(',').filter_map(|number| number.parse().ok()).collect();
            values.try_into().unwrap_or_else(|_| panic!("'{word}' is not a place on the head"))
        })
        .collect();
    let line = |part: &dyn Fn(&[f32; 3]) -> V2| smooth_curve(&knots.iter().map(part).collect::<Vec<V2>>());
    let places = line(&|k| v2(k[0], k[1]));
    let gaps = line(&|k| v2(k[2], 0.0));
    let last = (places.len() - 1) as f32;
    (0..=GUIDE)
        .map(|i| {
            let place = i as f32 / GUIDE as f32 * last;
            let k = (place as usize).min(places.len() - 2);
            let share = place - k as f32;
            let (p, gap) = (places[k].lerp(places[k + 1], share), gaps[k].lerp(gaps[k + 1], share));
            v3(p.x, p.y, gap.x)
        })
        .collect()
}

/// Where one lock lies in its tuft.
struct Growth {
    /// Place of its middle line between the guides, and half its width there, both as shares.
    middle: f32,
    half: f32,
    /// How far the tip leaves the middle line.
    lean: f32,
    begin: f32,
    end: f32,
    parted: f32,
    root: f32,
    lift: f32,
    large: bool,
    seed: i32,
}

/// Half the width of a lock along its length. It keeps its width, then runs out into a point like a blade of grass.
fn blade(t: f32, parted: f32, root: f32) -> f32 {
    let s = saturate((t - parted) / (1.0 - parted));
    lerp(root, 1.0, smoothstep(0.0, 0.35, t)) * lerp(1.0 - s.powf(1.9), 1.0 - s, 0.35)
}

/// Lets the hair grow on a head that is held in `stance`. `bodies` are all forms that can hide the hair in the picture
/// of `pen`.
pub fn groom(style: &[Tuft], head: &Sculpt, stance: &Stance, wind: &Wind, pen: &Pen, bodies: &[&Relief]) -> Groomed {
    let (mut clumps, mut nets) = (Vec::new(), Vec::new());
    for (number, tuft) in style.iter().enumerate() {
        let guides = [guide(tuft.from), guide(tuft.to)];
        let sides: &[f32] = if tuft.mirrored { &[1.0, -1.0] } else { &[1.0] };
        for side in sides {
            for i in 0..tuft.count {
                let seed = number as i32 * 1009 + i as i32 * 37 + if *side < 0.0 { 5003 } else { 0 };
                let random = |k: i32| (hash(seed, k, 17) - 0.5) * tuft.loose;
                let share = 1.0 / tuft.count as f32;
                let large = Growth {
                    middle: (i as f32 + 0.5 + random(1) * 0.5) * share,
                    half: 0.5 * share * (1.18 + random(6) * 0.5),
                    lean: random(3) * share * 1.3,
                    begin: hash(seed, 11, 17) * tuft.loose * 0.05,
                    end: 1.0 - hash(seed, 2, 17) * tuft.loose * 0.24,
                    parted: tuft.parted + random(4) * 0.20,
                    root: tuft.root,
                    lift: random(5) * 7.0,
                    large: true,
                    seed,
                };
                let small = (0..tuft.tips).map(|k| {
                    let seed = seed + 61 * (k as i32 + 1);
                    let pick = |n: i32| hash(seed, n, 23);
                    let beside = if (k + i) % 2 == 0 { 1.0 } else { -1.0 };
                    Growth {
                        middle: large.middle + beside * large.half * lerp(0.45, 0.80, pick(1)),
                        half: large.half * lerp(0.30, 0.52, pick(2)),
                        lean: large.lean + beside * large.half * lerp(0.15, 0.75, pick(3)),
                        begin: large.parted * lerp(0.35, 0.75, pick(4)),
                        end: large.end * lerp(0.84, 1.0, pick(5)),
                        parted: 0.35,
                        root: 0.2,
                        // They come out from under the large lock.
                        lift: large.lift - 3.0,
                        large: false,
                        seed,
                    }
                });
                for growth in small.collect::<Vec<_>>().iter().chain([&large]) {
                    let (clump, net) = grow(tuft, &guides, growth, *side, head, stance, wind);
                    clumps.push(clump);
                    nets.push(net);
                }
            }
        }
    }
    let empty = || Relief::around(&nets, pen.canvas.width, pen.canvas.height, pen.place);
    let (mut front, mut behind) = (empty(), empty());
    for (part, net) in nets.iter().enumerate() {
        front.add_net(part as u16, net, false, bodies);
        behind.add_net(part as u16, net, true, &[]);
    }
    Groomed { clumps, nets, front, behind }
}

fn grow(tuft: &Tuft, guides: &[Vec<V3>; 2], growth: &Growth, side: f32, head: &Sculpt, stance: &Stance, wind: &Wind) -> (Clump, Net) {
    let follow = if tuft.hanging { 0.45 } else { 0.62 };
    let wind = Wind { swing: wind.swing * tuft.airy, push: wind.push * tuft.airy, ..*wind };
    let own = hash(growth.seed, 9, 17) * 1.2 * tuft.loose;
    let at = |t: f32, share: f32| {
        let place = saturate(t) * GUIDE as f32;
        let row = (place as usize).min(GUIDE - 1);
        let on = |line: &[V3]| line[row].lerp(line[row + 1], place - row as f32);
        let p = on(&guides[0]).lerp(on(&guides[1]), share);
        let gap = p.z + (tuft.layer * 2.5 + growth.lift) * smoothstep(0.0, 0.3, t);
        let (point, out) = head.around((p.x * side).to_radians(), p.y, gap, follow);
        // Neighbouring locks swing almost together, so a wave runs through the whole tuft.
        let phase = t * 8.5 + growth.middle * 1.6 * side + own;
        let across = v3(out.z, 0.0, -out.x) * (phase.sin() * tuft.wave * smoothstep(0.25, 0.8, t));
        let swell = out * ((phase * 0.8 + 1.0).cos() * tuft.wave * 0.35 * smoothstep(0.3, 0.9, t));
        (stance.apply(point + across + swell), stance.rotate(out))
    };
    let along = |row: usize| row as f32 / ROWS as f32;
    let place = |row: usize| lerp(growth.begin, growth.end, along(row));
    let middle = |s: f32| growth.middle + growth.lean * s * s;
    let spine: Vec<(V3, V3)> = (0..=ROWS).map(|row| at(place(row), middle(along(row)))).collect();
    let length: f32 = spine.windows(2).map(|w| (w[1].0 - w[0].0).length()).sum();
    let gust = hash(growth.seed, 3, 71) * 2.6;

    let mut knots = Vec::with_capacity((ROWS + 1) * COLUMNS);
    let mut half_width = 0.0f32;
    let course: Vec<V3> = (0..=ROWS).map(|row| (spine[(row + 1).min(ROWS)].0 - spine[row.saturating_sub(1)].0).normalized()).collect();
    for (row, (_, out)) in spine.iter().enumerate() {
        let (s, t) = (along(row), place(row));
        let half = growth.half * blade(s, growth.parted, growth.root);
        let (left, right) = (at(t, middle(s) - half).0, at(t, middle(s) + half).0);
        let wide = (right - left).length() * 0.5;
        half_width = half_width.max(wide);
        let sideways = if wide > 0.2 { (right - left).normalized() } else { V3::splat(0.0) };
        // Hair that lies on the head faces outward. A sheet that stands off the head, such as a tail, has two equal sides.
        let across = sideways.cross(course[row]).normalized();
        let side = across.dot(*out);
        let out = if across.length() < 0.5 { *out } else { across * if side.abs() > 0.35 { side.signum() } else if across.z < 0.0 { -1.0 } else { 1.0 } };
        for column in 0..COLUMNS {
            // A lock has the section of a flat ellipse. Its edge gives it a body when it is seen from the side.
            let (across, up) = ((column as f32 / (COLUMNS - 1) as f32 - 0.5) * std::f32::consts::PI).sin_cos();
            // Where the locks still touch, they form one calm sheet.
            let thick = (wide * 0.45).min(13.0) * lerp(0.35, 1.0, smoothstep(growth.parted - 0.25, growth.parted + 0.20, s));
            let p = at(t, middle(s) + half * across).0 + out * (thick * up);
            let moved = wind.moved(v2(p.x, p.y), s, length, gust);
            let facing = (out * (up * wide) + sideways * (across * thick)).normalized().z;
            knots.push(Knot { at: v3(moved.x, moved.y, p.z), normal: (out + sideways * (across * 0.62)).normalized(), facing, across, along: s });
        }
    }
    let turned = (hash(growth.seed, 8, 17) - 0.5) * 0.30 * tuft.loose + if growth.large { 0.0 } else { 0.12 };
    (Clump { course, length, half_width, bare: tuft.bare && growth.large, turned, large: growth.large, seed: growth.seed }, Net { columns: COLUMNS, knots })
}

/// The holes in an area whose edge is shorter than `limit`.
fn holes(area: &Mask, limit: f32) -> Path {
    let sides = |line: &[V2]| -> Vec<(V2, V2)> { line.iter().copied().zip(line.iter().copied().cycle().skip(1)).collect() };
    let turning = |line: &[V2]| -> f32 { sides(line).iter().map(|(a, b)| a.x * b.y - b.x * a.y).sum() };
    let around = |line: &[V2]| -> f32 { sides(line).iter().map(|(a, b)| (*b - *a).length()).sum() };
    let outlines = area.outlines();
    // The edge of a hole runs the other way round than the edge of the whole area.
    let whole = outlines.iter().map(|line| turning(line)).max_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(0.0);
    Path { contours: outlines.into_iter().filter(|line| turning(line) * whole < 0.0 && around(line) < limit).collect() }
}

/// Pointed teeth of unequal length, 0..1.
fn teeth(x: f32, seed: i32) -> f32 {
    let tooth = x.floor();
    (1.0 - ((x - tooth) * 2.0 - 1.0).abs()) * lerp(0.25, 1.0, hash(tooth as i32, seed, 41))
}

/// How a light is cut: the width of the band, the length of its teeth, and how many teeth a lock has.
struct Band {
    width: f32,
    jagged: f32,
    dense: f32,
    /// The share of the locks that shine.
    share: f32,
}

impl Clump {
    /// Above zero where the lock lies in shadow. The border runs out into points along the hair.
    fn darkness(&self, spot: &Spot, finish: &Finish) -> f32 {
        let points = teeth(spot.around * 1.4 + self.seed as f32 * 0.37, self.seed);
        let rooted = smoothstep(0.30, 0.0, spot.height) * (teeth(spot.around * 1.1 + 0.5, self.seed + 5) - 0.55);
        finish.border + self.turned + 0.34 * (points - 0.45) + 0.55 * rooted - spot.normal.dot(finish.toward)
    }

    /// Above zero where the hair shines: where the light meets it squarely, on its way over the round of the head.
    fn brightness(&self, spot: &Spot, half: V3, band: &Band) -> f32 {
        if !self.large || hash(self.seed, 21, 3) > band.share {
            return -1.0;
        }
        let place = saturate(spot.height) * ROWS as f32;
        let row = (place as usize).min(ROWS - 1);
        let along = self.course[row].lerp(self.course[row + 1], place - row as f32);
        let points = teeth(spot.around * band.dense + self.seed as f32 * 0.61, self.seed + 9);
        let off = along.dot(half) + (hash(self.seed, 22, 3) - 0.5) * 0.10 + band.jagged * (points - 0.5);
        let inside = smoothstep(0.98, 0.70, spot.around.abs()) * smoothstep(0.02, 0.12, spot.height);
        band.width * lerp(0.55, 1.25, hash(self.seed, 23, 3)) * inside - off.abs() - 0.6 * smoothstep(0.55, 0.25, spot.normal.dot(half))
    }
}

impl Groomed {
    /// Draws the hair in front of the body.
    pub fn draw(&self, pen: &mut Pen, finish: &Finish) {
        let (unit, tone, relief) = (pen.unit(), &finish.tone, &self.front);
        let clump = |spot: &Spot| &self.clumps[spot.part as usize];
        let hair = relief.mask(|_| 1.0);
        // Between the locks the hair below them shows, never the background.
        let closed = hair.joined(&pen.canvas.mask(&holes(&hair, WIDEST_GAP * unit)));
        pen.canvas.fill(&closed, tone.shade, 1.0);
        pen.canvas.fill(&hair, tone.tip, 1.0);
        pen.canvas.fill(&relief.mask(|spot| smoothstep(0.45, 0.0, spot.height)), tone.root, 0.6);

        let half = (finish.toward + v3(0.0, 0.0, 1.0)).normalized();
        let (soft, bright) = match finish.gloss {
            Gloss::Ring => (Band { width: 0.26, jagged: 0.30, dense: 1.6, share: 1.0 }, Band { width: 0.13, jagged: 0.36, dense: 2.2, share: 1.0 }),
            Gloss::Streaks => (Band { width: 0.30, jagged: 0.34, dense: 1.2, share: 1.0 }, Band { width: 0.13, jagged: 0.42, dense: 1.6, share: 0.7 }),
            Gloss::Dashes => (Band { width: 0.24, jagged: 0.35, dense: 1.2, share: 1.0 }, Band { width: 0.07, jagged: 0.26, dense: 1.6, share: 0.55 }),
        };
        let soft = relief.above(|spot| clump(spot).brightness(spot, half, &soft));
        pen.canvas.fill(&soft, tone.tip.lerp(tone.shine, 0.11), 1.0);

        let own = relief.above(|spot| clump(spot).darkness(spot, finish));
        let dark = own.joined(&relief.cast(finish.toward, 70.0, 2.0)).calmed(&hair, 1.3 * unit);
        pen.canvas.fill(&dark, tone.shade, 1.0);
        let deep = relief.above(|spot| clump(spot).darkness(spot, finish) - 0.55).inside(&dark);
        pen.canvas.fill(&deep, tone.shade.lerp(tone.line, 0.35), 1.0);

        let bright = relief.above(|spot| clump(spot).brightness(spot, half, &bright)).outside(&dark);
        pen.canvas.fill(&bright, tone.shine, 0.95);
        self.ink(pen, relief, tone, false);
        let mut outline = on_new_cel(pen, |pen| contour(pen, &closed, 2.0, finish.toward, tone.line));
        // Where hair grows out of the skin, a hard line would look like the edge of a cap.
        outline.cut(&self.roots().softened(1.5 * unit).scaled(1.6));
        pen.canvas.over(&outline, 1.0);
        self.draw_roots(pen, tone, &dark);
    }

    /// Fine hairs along the open roots. Each one begins in the skin and runs into the lock.
    fn draw_roots(&self, pen: &mut Pen, tone: &HairTone, dark: &Mask) {
        let (unit, paper) = (pen.unit(), pen.place);
        for (part, clump) in self.clumps.iter().enumerate().filter(|(_, clump)| clump.bare) {
            let count = (clump.half_width * 2.0 / 2.6) as i32;
            for i in 0..count {
                let random = |k: i32| hash(clump.seed * 13 + i, k, 47);
                let across = ((i as f32 + random(1)) / count as f32 * 2.0 - 1.0) * 0.98;
                let at = |s: f32| self.point(paper, part, s, across);
                let inside = at(18.0 / clump.length);
                if self.front.at(inside.x, inside.y).is_none_or(|spot| spot.part != part as u16) {
                    continue;
                }
                let begin = at(0.0);
                let back = (begin - at(10.0 / clump.length)).normalized() * (lerp(1.0, 9.0, random(2).powi(2)) * unit);
                let end = lerp(14.0, 46.0, random(3)) / clump.length;
                let line: Vec<V2> = std::iter::once(begin + back).chain((0..=8).map(|k| at(end * k as f32 / 8.0))).collect();
                let lit = if random(4) < 0.3 { tone.root } else { tone.tip };
                let color = if dark.at(inside.x as i32, inside.y as i32) > 0.5 { tone.shade } else { lit };
                pen.canvas.ink(&line, Nib::new(lerp(1.3, 2.8, random(5)) * unit * pen.weight, 0.5, 0.5), color, 1.0);
            }
        }
    }

    /// Where a place on a lock appears in the picture.
    fn point(&self, paper: Affine, part: usize, s: f32, across: f32) -> V2 {
        let (row, column) = (saturate(s) * ROWS as f32, saturate(across.asin() / std::f32::consts::PI + 0.5) * (COLUMNS - 1) as f32);
        let (i, j) = ((row as usize).min(ROWS - 1), (column as usize).min(COLUMNS - 2));
        let knot = |i: usize, j: usize| paper.apply(flat(self.nets[part].knots[i * COLUMNS + j].at));
        let on = |i: usize| knot(i, j).lerp(knot(i, j + 1), column - j as f32);
        on(i).lerp(on(i + 1), row - i as f32)
    }

    /// Where the hair grows out of the skin in plain sight.
    pub fn roots(&self) -> Mask {
        self.front.mask(|spot| {
            let clump = &self.clumps[spot.part as usize];
            if clump.bare { smoothstep(34.0, 24.0, spot.height * clump.length) } else { 0.0 }
        })
    }

    /// Draws the hair that shows its inner side behind the body.
    pub fn draw_behind(&self, pen: &mut Pen, finish: &Finish) {
        let tone = &finish.tone;
        let hair = self.behind.mask(|_| 1.0);
        // A gap can lie between a lock in front of the head, one behind it, and the scalp, which is already on this cel.
        let gaps = holes(&pen.canvas.alpha().joined(&hair).joined(&self.front.mask(|_| 1.0)), WIDEST_GAP * pen.unit());
        pen.canvas.fill_path(&gaps, tone.shade, 1.0);
        pen.canvas.fill(&hair, tone.shade.lerp(tone.line, 0.25), 1.0);
        self.ink(pen, &self.behind, tone, true);
        contour(pen, &hair, 2.0, finish.toward, tone.line);
    }

    /// Inks the borders of the locks where nothing lies in front of them, and one fold on wide locks.
    fn ink(&self, pen: &mut Pen, relief: &Relief, tone: &HairTone, inner: bool) {
        let (size, paper) = (pen.unit() * pen.weight, pen.place);
        let shortest = 34.0 * pen.unit();
        for (part, clump) in self.clumps.iter().enumerate() {
            let random = |k: i32| hash(clump.seed, k, 31);
            let at = |s: f32, across: f32| self.point(paper, part, s, across);
            let seen = |s: f32, across: f32| {
                let p = at(s, across * 0.93);
                relief.at(p.x, p.y).is_some_and(|spot| spot.part == part as u16 && spot.normal.z > 0.34)
            };
            // Thin locks and locks seen from the side get thin lines, or they would turn black.
            let shown = (0..=8).map(|k| k as f32 / 8.0).map(|s| (at(s, 1.0) - at(s, -1.0)).length()).fold(0.0, f32::max) / pen.unit();
            if shown < 3.0 {
                continue;
            }
            let size = size * smoothstep(-2.0, 24.0, shown);
            let mut line = |across: f32, from: f32, to: f32, width: f32, color: V3| {
                let steps = 64;
                let mut places: Vec<(f32, bool)> = (0..=steps).map(|k| lerp(from, to, k as f32 / steps as f32)).map(|s| (s, seen(s, across))).collect();
                // The pen does not stop for a tiny gap, and very short pieces look like dirt.
                let holes: Vec<usize> = (3..steps - 2).filter(|k| !places[*k].1 && (1..=3).any(|d| places[k - d].1) && (1..=3).any(|d| places[k + d].1)).collect();
                holes.into_iter().for_each(|k| places[k].1 = true);
                for run in places.chunk_by(|a, b| a.1 == b.1) {
                    let points: Vec<V2> = run.iter().map(|(s, _)| at(*s, across)).collect();
                    let drawn: f32 = points.windows(2).map(|pair| (pair[1] - pair[0]).length()).sum();
                    if !run[0].1 || drawn < shortest {
                        continue;
                    }
                    let enter = if run[0].0 <= from { 0.55 } else { 0.15 };
                    pen.canvas.ink(&points, Nib::new(width * size, enter, 0.12), color, 1.0);
                }
            };
            for side in [-1.0, 1.0] {
                line(side, lerp(0.02, 0.34, random(side as i32 + 3)), 1.0, 1.9, tone.line);
            }
            if clump.large && clump.half_width > 15.0 && !inner {
                let from = lerp(0.12, 0.45, random(5));
                line(lerp(-0.45, 0.45, random(6)), from, lerp(from + 0.25, 0.92, random(7)), 1.2, tone.line.lerp(tone.shade, 0.35));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::holes;
    use crate::math::v2;
    use crate::raster::{Path, rasterize};

    #[test]
    fn only_small_holes_count_as_gaps_between_locks() {
        let area = rasterize(&Path::rectangle(100.0, 100.0, 300.0, 200.0), 500, 400);
        let (small, large) = (rasterize(&Path::ellipse(v2(150.0, 150.0), 8.0, 4.0), 500, 400), rasterize(&Path::ellipse(v2(300.0, 200.0), 50.0, 40.0), 500, 400));
        let found = holes(&area.outside(&small).outside(&large), 80.0);
        assert_eq!(found.contours.len(), 1);
        assert!(found.contains(v2(150.0, 150.0)) && !found.contains(v2(300.0, 200.0)));
    }
}
