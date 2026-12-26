//! Hairstyles in space. Guide locks run over the skull; the engine fills the space between them and draws every lock
//! with ink and flat colour from wherever the viewer stands.

use crate::form::{Stance, flat};
use crate::hair::{HairLook, HairTone, Lock, Wind, draw_locks};
use crate::math::{V2, V3, hash, lerp, saturate, smoothstep, v2, v3};
use crate::pen::Pen;
use crate::raster::smooth_curve;
use crate::sculpt::Sculpt;

/// Locks between two guides. A guide lists places as "angle,height,gap": the angle around the head in degrees (0 in
/// front, 90 at the viewer's right, 180 at the back), the height, and the distance from the skull.
#[derive(Clone, Copy, Debug)]
pub struct Tuft {
    pub from: &'static str,
    pub to: &'static str,
    pub count: usize,
    pub half_width: f32,
    /// Number of thinner locks on top of each lock and how far their tips spread.
    pub split: usize,
    pub spread: f32,
    /// Width at the root compared with the widest place.
    pub root: f32,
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
    /// How long the locks keep their width, see [`Lock::full`].
    pub full: f32,
}

impl Tuft {
    pub const fn new(from: &'static str, to: &'static str, count: usize, half_width: f32) -> Tuft {
        Tuft { from, to, count, half_width, split: 3, spread: 1.35, root: 0.45, layer: 0.0, hanging: false, mirrored: false, loose: 0.5, wave: 0.0, airy: 1.0, full: 1.45 }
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
    pub const fn cut(self, split: usize, spread: f32) -> Tuft {
        Tuft { split, spread, ..self }
    }
    pub const fn rooted(self, root: f32) -> Tuft {
        Tuft { root, ..self }
    }
    pub const fn wavy(self, wave: f32) -> Tuft {
        Tuft { wave, ..self }
    }
    pub const fn airy(self, airy: f32) -> Tuft {
        Tuft { airy, ..self }
    }
    pub const fn full(self, full: f32) -> Tuft {
        Tuft { full, ..self }
    }
    pub const fn loose(self, loose: f32) -> Tuft {
        Tuft { loose, ..self }
    }
}

/// One lock as the viewer sees it.
struct Strand {
    lock: Lock,
    split: usize,
    spread: f32,
    /// Order of painting: far first.
    order: f32,
    /// The share of its length, from the root, that faces the viewer.
    seen: f32,
    light: f32,
    seed: i32,
}

pub struct Groomed {
    strands: Vec<Strand>,
}

const STEPS: usize = 28;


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
    (0..=STEPS)
        .map(|i| {
            let place = i as f32 / STEPS as f32 * last;
            let k = (place as usize).min(places.len() - 2);
            let share = place - k as f32;
            let (p, gap) = (places[k].lerp(places[k + 1], share), gaps[k].lerp(gaps[k + 1], share));
            v3(p.x, p.y, gap.x)
        })
        .collect()
}

/// Lets the hair grow on a head that is held in `stance`. `toward` points to the light.
pub fn groom(style: &[Tuft], head: &Sculpt, stance: &Stance, wind: &Wind, toward: V3) -> Groomed {
    let half = (toward.normalized() + v3(0.0, 0.0, 1.0)).normalized();
    let mut strands = Vec::new();
    for (number, tuft) in style.iter().enumerate() {
        let (from, to) = (guide(tuft.from), guide(tuft.to));
        let wind = Wind { swing: wind.swing * tuft.airy, push: wind.push * tuft.airy, ..*wind };
        let follow = if tuft.hanging { 0.45 } else { 0.62 };
        let sides: &[f32] = if tuft.mirrored { &[1.0, -1.0] } else { &[1.0] };
        for side in sides {
            for i in 0..tuft.count {
                let seed = number as i32 * 131 + i as i32 * 7 + if *side < 0.0 { 5003 } else { 0 };
                let random = |k: i32| (hash(seed, k, 17) - 0.5) * tuft.loose;
                let share = if tuft.count > 1 { saturate((i as f32 + random(1) * 0.7) / (tuft.count - 1) as f32) } else { 0.5 };
                let end = 1.0 - (random(2) + 0.5 * tuft.loose) * 0.22;
                // Locks do not begin in a straight row.
                let begin = hash(seed, 11, 17) * tuft.loose * 0.09;
                let bow = random(3) * 16.0;
                let mut spine = Vec::with_capacity(STEPS + 1);
                let mut outward = Vec::with_capacity(STEPS + 1);
                let mut ring = Vec::with_capacity(STEPS + 1);
                for k in 0..=STEPS {
                    let t = lerp(begin, end, k as f32 / STEPS as f32);
                    let place = t * STEPS as f32;
                    let row = (place as usize).min(STEPS - 1);
                    let on = |line: &[V3]| line[row].lerp(line[row + 1], place - row as f32);
                    let p = on(&from).lerp(on(&to), share);
                    let angle = (p.x + bow * t * t) * side;
                    let (point, out) = head.around(angle.to_radians(), p.y, p.z + random(4) * 14.0 * smoothstep(0.0, 0.5, t), follow);
                    // Neighbouring locks swing almost together, so a wave runs through the whole tuft.
                    let phase = t * 8.5 + share * 1.6 * side + random(9) * 1.2;
                    let across = v3(out.z, 0.0, -out.x) * (phase.sin() * tuft.wave * smoothstep(0.25, 0.8, t));
                    let point = point + across + out * ((phase * 0.8 + 1.0).cos() * tuft.wave * 0.35 * smoothstep(0.3, 0.9, t));
                    spine.push(stance.apply(point));
                    outward.push(stance.rotate(out));
                    // The ring of light belongs to the round of the skull. Hair that hangs down shines much less.
                    ring.push(lerp(0.30, 1.0, smoothstep(30.0, -70.0, p.y)));
                }
                let mut gloss = Vec::with_capacity(STEPS + 1);
                for k in 0..=STEPS {
                    let along = (spine[(k + 1).min(STEPS)] - spine[k.saturating_sub(1)]).normalized();
                    // Hair shines where the light meets it squarely. A little scatter breaks the ring into teeth.
                    let off = along.dot(half) + 0.10 * outward[k].dot(half) + random(5) * 0.12;
                    gloss.push((1.0 - (off / 0.19).powi(2)).max(0.0) * smoothstep(0.15, 0.6, outward[k].dot(half)) * ring[k]);
                }
                let middle = STEPS * 3 / 5;
                let mean = |values: &[V3], pick: &dyn Fn(&V3) -> f32| values.iter().map(pick).sum::<f32>() / values.len() as f32;
                let facing = outward[middle].z;
                // Locks go on a little past the edge of the head. Those that lie mostly behind it end before the edge.
                let past = lerp(0.08, -0.30, smoothstep(-0.45, -0.20, facing));
                let wide = lerp(0.42, 1.0, smoothstep(0.0, 0.75, facing.abs()));
                let flat_spine: Vec<V2> = spine.iter().map(|p| flat(*p)).collect();
                let mut lock = Lock::along(tuft.half_width * wide * (1.0 + random(6) * 0.5), tuft.root, 0.42, flat_spine);
                lock.gloss = gloss;
                lock.full = tuft.full;
                let lock = lock.lifted(saturate(tuft.half_width / 20.0)).blown(&wind, seed);
                strands.push(Strand {
                    lock,
                    split: tuft.split,
                    spread: tuft.spread,
                    order: mean(&spine, &|p| p.z) + tuft.layer * 40.0 + random(7) * 10.0,
                    seen: outward.iter().take_while(|n| n.z > past).count() as f32 / (STEPS + 1) as f32,
                    light: mean(&outward, &|n| n.dot(toward.normalized())),
                    seed,
                });
            }
        }
    }
    strands.sort_by(|a, b| a.order.total_cmp(&b.order));
    Groomed { strands }
}

pub fn dimmed(tone: &HairTone, light: f32) -> HairTone {
    let mix = |color: V3, dark: V3| dark.lerp(color, light);
    HairTone {
        root: mix(tone.root, tone.shade * 0.8),
        tip: mix(tone.tip, tone.shade),
        shade: mix(tone.shade, tone.shade * 0.65),
        strand: mix(tone.strand, tone.shade * 0.6),
        shine: mix(tone.shine, tone.tip),
        line: tone.line,
    }
}

impl Groomed {
    /// Draws the hair behind the head, or the hair in front of it.
    pub fn draw(&self, pen: &mut Pen, look: &HairLook, behind: bool) {
        for strand in &self.strands {
            let light = if behind { 0.15 } else { smoothstep(-0.35, 0.35, strand.light) };
            // Shadow belongs to the whole mass of hair. Equal shadows on every lock would look like stripes.
            let shade = lerp(1.1, 0.35, light) * look.shade;
            let look = HairLook { tone: dimmed(&look.tone, light), shade, seed: look.seed + strand.seed, ..*look };
            let mut locks = vec![strand.lock.clone()];
            locks.extend(strand.lock.split(strand.split, strand.spread, strand.seed));
            // A lock that is combed around the head shows its first part in front.
            if !behind && strand.seen < 1.0 {
                locks = locks.into_iter().filter_map(|lock| lock.until(strand.seen)).collect();
            }
            draw_locks(pen, &locks, &look);
        }
    }
}
