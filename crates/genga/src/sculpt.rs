//! Parts of the human body as forms: a head with nose and lips, a neck, a chest. People differ only in their measures.
//! Units: the origin lies between the eyes, which are about 150 apart.

use crate::form::{Form, Stance};
use crate::math::{V2, V3, lerp, saturate, smoothstep, v2, v3};
use crate::raster::{Path, curve};
use std::f32::consts::{FRAC_PI_2, PI};

/// The measures of a part. Every course runs from top to bottom as "value,height" pairs.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    /// Half the width, seen from the front.
    pub width: &'static str,
    /// Depth of the profile without nose and lips.
    pub front: &'static str,
    pub back: &'static str,
    /// Depth at which each level is widest.
    pub middle: &'static str,
    pub round: Round,
    /// Lowers the front and raises the back, like the collar of a shirt. 0 is level.
    pub slant: f32,
    pub nose: Option<Nose>,
    /// Soft hills and hollows. Those beside the middle line exist on both sides.
    pub hills: &'static [Hill],
}

/// The course of the front half between the middle line and the side.
#[derive(Clone, Copy, Debug)]
pub enum Round {
    /// 2 is an ellipse, higher values are boxier, lower ones more pointed.
    Square(&'static str),
    /// The third drawing of a model sheet: the far edge of the face when the head is turned by [`QUARTER`], measured
    /// from the root of the nose. The form follows from the three drawings.
    Quarter(&'static str),
}

/// How far the head is turned in a three-quarter view.
pub const QUARTER: f32 = 0.60;

#[derive(Clone, Copy, Debug)]
pub struct Nose {
    /// Height on the face where the nose begins, where its tip lies and where it ends.
    pub root: f32,
    pub tip: f32,
    pub base: f32,
    pub length: f32,
    /// Course of the ridge: 1 is straight, higher values sweep up toward the tip.
    pub sweep: f32,
    /// Half the width at the root and at the tip.
    pub width: [f32; 2],
    /// How far the wings stand out.
    pub wings: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Hill {
    pub at: V2,
    pub size: V2,
    pub rise: f32,
    /// Whether the hill also changes the shadows, not only the outline.
    pub shaded: bool,
}

/// A hill that shows in the outline only.
pub const fn hint(x: f32, y: f32, width: f32, height: f32, rise: f32) -> Hill {
    Hill { shaded: false, ..hill(x, y, width, height, rise) }
}

pub const fn hill(x: f32, y: f32, width: f32, height: f32, rise: f32) -> Hill {
    Hill { at: v2(x, y), size: v2(width, height), rise, shaded: true }
}

/// A course that is quick to read at any height.
struct Course(Vec<f32>);

const LEVELS: usize = 400;

impl Course {
    fn new(specification: &str, top: f32, bottom: f32) -> Course {
        let line = curve(specification);
        let mut i = 0;
        let values = (0..=LEVELS)
            .map(|level| {
                let y = height_at(level as f32 / LEVELS as f32, top, bottom);
                while i + 2 < line.len() && line[i + 1].y < y {
                    i += 1;
                }
                let (a, b) = (line[i], line[i + 1]);
                lerp(a.x, b.x, saturate((y - a.y) / (b.y - a.y).max(1e-4)))
            })
            .collect();
        Course(values)
    }

    /// The same course without its small bumps.
    fn calmed(&self) -> Course {
        const REACH: usize = 16;
        let mean = |i: usize| {
            // Near the ends the reach shrinks, so that the course keeps its first and last value.
            let reach = REACH.min(i).min(LEVELS - i);
            self.0[i - reach..=i + reach].iter().sum::<f32>() / (2 * reach + 1) as f32
        };
        Course((0..=LEVELS).map(mean).collect())
    }

    fn at(&self, share: f32) -> f32 {
        let place = saturate(share) * LEVELS as f32;
        let i = (place as usize).min(LEVELS - 1);
        lerp(self.0[i], self.0[i + 1], place - i as f32)
    }
}

/// Levels lie closer together at the crown and the chin, where the head curves most.
fn height_at(share: f32, top: f32, bottom: f32) -> f32 {
    lerp(top, bottom, 0.5 - 0.5 * (share * PI).cos())
}

/// The exponent with which a section of the given half width and depth reaches `edge` in the three-quarter view.
fn squareness(width: f32, depth: f32, edge: f32) -> f32 {
    let (across, forward) = ((width * QUARTER.cos()).max(1e-3), (depth * QUARTER.sin()).max(1e-3));
    // A section with the exponent p reaches as far as the norm with the exponent p / (p - 1).
    let reach = |power: f32| {
        let other = power / (power - 1.0);
        (across.powf(other) + forward.powf(other)).powf(1.0 / other)
    };
    let (mut low, mut high) = (1.35, 7.0);
    for _ in 0..24 {
        let between = 0.5 * (low + high);
        if reach(between) < edge { low = between } else { high = between }
    }
    0.5 * (low + high)
}

pub struct Sculpt {
    top: f32,
    bottom: f32,
    width: Course,
    front: Course,
    /// The front without lips and other small forms, as the light meets it.
    lit_front: Course,
    back: Course,
    middle: Course,
    square: Course,
    slant: f32,
    nose: Option<Nose>,
    hills: &'static [Hill],
    /// Height where the open jaw begins, and how far the chin sinks.
    jaw: [f32; 2],
    /// How far the tip of the nose and the chin lie to the right of the middle.
    lean: [f32; 2],
}

impl Sculpt {
    pub fn new(plan: &Plan) -> Sculpt {
        let line = curve(plan.width);
        let (top, bottom) = (line[0].y, line[line.len() - 1].y);
        let course = |specification: &str| Course::new(specification, top, bottom);
        let (width, front, middle) = (course(plan.width), course(plan.front), course(plan.middle));
        let lit_front = front.calmed();
        let square = match plan.round {
            Round::Square(specification) => course(specification),
            Round::Quarter(specification) => {
                let edge = course(specification);
                let root = plan.nose.map_or(0.0, |nose| nose.root);
                let bridge = front.at((1.0 - 2.0 * saturate((root - top) / (bottom - top))).acos() / PI) * QUARTER.sin();
                let level = |i: usize| {
                    let share = i as f32 / LEVELS as f32;
                    let deep = middle.at(share);
                    squareness(width.at(share), lit_front.at(share) - deep, edge.at(share) + bridge - deep * QUARTER.sin())
                };
                Course((0..=LEVELS).map(level).collect())
            }
        };
        Sculpt {
            top,
            bottom,
            width,
            lit_front,
            front,
            back: course(plan.back),
            middle,
            square,
            slant: plan.slant,
            nose: plan.nose,
            hills: plan.hills,
            jaw: [bottom, 0.0],
            lean: [0.0, 0.0],
        }
    }

    /// Lets the chin sink by `drop`. Everything below the height `mouth` moves with it, the more the further it lies
    /// from the joint below the ear. Drawings on the front chart still use the places of the closed jaw.
    pub fn with_open_jaw(self, mouth: f32, drop: f32) -> Sculpt {
        Sculpt { jaw: [mouth, drop], ..self }
    }

    /// Bends the lower face a little to one side: no nose is quite straight, and no chin lies exactly in the middle.
    pub fn leaning(self, nose: f32, chin: f32) -> Sculpt {
        Sculpt { lean: [nose, chin], ..self }
    }

    /// The point after the jaw has opened and the face has been bent.
    fn settled(&self, p: V3) -> V3 {
        let ([mouth, drop], [nose, chin]) = (self.jaw, self.lean);
        let tip = self.nose.map_or(0.0, |nose| nose.tip);
        let bend = lerp(nose * smoothstep(-20.0, tip, p.y), chin, smoothstep(tip, self.bottom, p.y));
        // A closed jaw has its joint at the lowest level. No share of the way from there to the bottom exists.
        let sunk = if drop == 0.0 { V3::ZERO } else { v3(0.0, drop, -0.35 * drop) * smoothstep(mouth, lerp(mouth, self.bottom, 0.5), p.y) };
        p + (v3(bend, 0.0, 0.0) + sunk) * smoothstep(-30.0, 75.0, p.z)
    }

    /// The point at an angle around the upright axis and at a height, without nose and hills, pushed outward by `gap`.
    /// Also gives the direction outward. Below the share `follow` of the height, the
    /// surface goes straight down: 0.62 follows the neck a little, 0.45 lets long hair hang from the widest place.
    pub fn around(&self, angle: f32, y: f32, gap: f32, follow: f32) -> (V3, V3) {
        let cheek = lerp(self.top, self.bottom, follow);
        let p = v3(0.0, y.max(cheek) - cheek, 0.0) + self.smooth_surface(angle, self.share(y.min(cheek)));
        let widest = lerp(self.top, self.bottom, 0.40);
        let middle = self.middle.at(self.share(y.clamp(widest, cheek)));
        let up = ((y - widest) / (widest - self.top)).min(0.0);
        let outward = v3(p.x, 0.0, p.z - middle).normalized() * (1.0 - up * up).max(0.0).sqrt() + v3(0.0, up, 0.0);
        let outward = outward.normalized();
        // Hair stands up where it grows out of the crown. The skull alone is too flat there.
        let crown = v3(0.0, -0.85 * gap * up.powi(4), 0.0);
        (p + outward * gap + crown, outward)
    }

    pub fn level(&self, share: f32) -> f32 {
        height_at(share, self.top, self.bottom)
    }

    /// The place on the right side of the head at a height and a depth, where an ear can grow.
    pub fn beside(&self, y: f32, depth: f32) -> V3 {
        let share = self.share(y);
        let middle = self.middle.at(share);
        let (reach, power) = if depth > middle { (self.front.at(share) - middle, self.square.at(share)) } else { (middle - self.back.at(share), BACK) };
        let along = saturate((depth - middle).abs() / reach.max(1e-3));
        v3(self.width.at(share) * (1.0 - along.powf(power)).powf(1.0 / power), y, depth)
    }

    fn share(&self, y: f32) -> f32 {
        (1.0 - 2.0 * saturate((y - self.top) / (self.bottom - self.top))).acos() / PI
    }

    /// The point of the surface that a drawing of the face from the front shows at `p`.
    pub fn face(&self, p: V2) -> V3 {
        self.surface(self.angle(p), self.share(p.y))
    }

    fn angle(&self, p: V2) -> f32 {
        let share = self.share(p.y);
        let (width, depth) = (self.width.at(share).max(1e-3), (self.front.at(share) - self.middle.at(share)).max(1e-3));
        let across = (p.x / width).clamp(-1.0, 1.0);
        let power = self.square.at(share);
        let forward = (1.0 - across.abs().powf(power)).max(0.0).powf(1.0 / power);
        (across * width).atan2(forward * depth)
    }

    /// The front chart as the viewer sees it when the head is held in `stance`. Places that lie behind the edge of the
    /// face stay on that edge.
    pub fn chart<'a>(&'a self, stance: &Stance) -> impl Fn(V2) -> V2 + 'a {
        let stance = *stance;
        const RINGS: usize = 64;
        let edge = |side: f32| -> Vec<f32> {
            (0..=RINGS)
                .map(|ring| {
                    let share = ring as f32 / RINGS as f32;
                    let sideways = |angle: f32| stance.apply(self.smooth_surface(angle, share)).x * side;
                    // The edge is the place that lies farthest out. A small bulge on the way there is no edge.
                    let steps = 48;
                    (1..=steps)
                        .map(|k| side * FRAC_PI_2 * 1.15 * k as f32 / steps as f32)
                        .max_by(|a, b| sideways(*a).total_cmp(&sideways(*b)))
                        .unwrap_or(side * FRAC_PI_2)
                })
                .collect()
        };
        let edges = [edge(-1.0), edge(1.0)];
        move |p| {
            let share = self.share(p.y);
            let angle = self.angle(p);
            let edge = &edges[(p.x > 0.0) as usize];
            let ring = (share * RINGS as f32) as usize;
            let limit = lerp(edge[ring.min(RINGS)], edge[(ring + 1).min(RINGS)], share * RINGS as f32 - ring as f32);
            let angle = if p.x > 0.0 { angle.min(limit) } else { angle.max(limit) };
            stance.see(self.surface(angle, share))
        }
    }

    /// The head without nose, lips and hollows.
    fn smooth_surface(&self, around: f32, share: f32) -> V3 {
        // Lips and chin stand out only near the middle line. The cheeks beside them stay smooth.
        let bumps = smoothstep(0.62, 0.22, around.abs());
        if bumps == 0.0 { self.section(around, share, &self.lit_front) } else { self.section(around, share, &self.lit_front).lerp(self.section(around, share, &self.front), bumps) }
    }

    fn section(&self, around: f32, share: f32, front: &Course) -> V3 {
        let (s, c) = around.sin_cos();
        let middle = self.middle.at(share);
        let (depth, power) = if c > 0.0 { (front.at(share) - middle, self.square.at(share)) } else { (middle - self.back.at(share), BACK) };
        let width = self.width.at(share).max(1e-3);
        let reach = ((s.abs() / width).powf(power) + (c.abs() / depth.max(1e-3)).powf(power)).powf(-1.0 / power);
        v3(s * reach, self.level(share), middle + c * reach)
    }

    /// Adds the chosen hills to a point of the head.
    fn with_hills(&self, p: V3, around: f32, height: f32, chosen: impl Fn(&Hill) -> bool) -> V3 {
        let p = p + v3(0.0, (p.z + 60.0) * self.slant, 0.0);
        let forward = around.cos();
        if forward < -0.35 {
            return p;
        }
        let hills: f32 = self
            .hills
            .iter()
            .filter(|hill| chosen(hill))
            .map(|hill| {
                let off = v2((p.x.abs() - hill.at.x) / hill.size.x, (p.y - hill.at.y) / hill.size.y);
                hill.rise * (-off.dot(off)).exp()
            })
            .sum();
        let outward = v3(p.x, 0.0, (p.z - self.middle.at(height)).max(0.0)).normalized();
        p + outward * (hills * smoothstep(-0.35, 0.1, forward))
    }

    fn nose_at(&self, p: V2) -> f32 {
        let Some(nose) = &self.nose else { return 0.0 };
        let down = saturate((p.y - nose.root) / (nose.tip - nose.root));
        // The tip is round: the ridge begins to sink a little above it.
        let above = nose.tip - 0.55 * (nose.base - nose.tip);
        let ridge = down.powf(nose.sweep) * (1.0 - smoothstep(above, nose.base, p.y));
        let width = lerp(nose.width[0], nose.width[1], down);
        let body = nose.length * ridge * (-(p.x.abs() / width).powf(2.0)).exp();
        let wing = nose.width[1] * 1.05;
        let off = v2((p.x.abs() - wing) / (wing * 0.62), (p.y - lerp(nose.tip, nose.base, 0.45)) / ((nose.base - nose.tip) * 0.75));
        body + nose.wings * (-off.dot(off)).exp()
    }
}

/// The volume of a hairstyle over the skull, without its single locks.
pub struct Shell<'a> {
    pub head: &'a Sculpt,
    /// Distance from the skull at the crown and below the temples.
    pub gaps: [f32; 2],
}

impl Form for Shell<'_> {
    fn surface(&self, around: f32, height: f32) -> V3 {
        let [crown, side] = self.gaps;
        let y = self.head.level(height);
        self.head.around(around, y, lerp(crown, side, smoothstep(-160.0, -80.0, y)), 0.62).0
    }
}

/// A garment with an opening, drawn on its front chart.
pub struct Open<'a> {
    pub form: &'a Sculpt,
    pub gap: Path,
}

impl Form for Open<'_> {
    fn surface(&self, around: f32, height: f32) -> V3 {
        self.form.surface(around, height)
    }

    fn has(&self, around: f32, height: f32) -> bool {
        let p = self.form.smooth_surface(around, height);
        // The chart goes on around the back.
        let beyond = if around.cos() < 0.0 { 2.0 * (self.form.width.at(height) - p.x.abs()) } else { 0.0 };
        !self.gap.contains(v2(p.x + beyond * p.x.signum(), p.y))
    }
}

/// Roundness of the back half of the horizontal sections.
const BACK: f32 = 2.05;

impl Form for Sculpt {
    fn surface(&self, around: f32, height: f32) -> V3 {
        let p = self.with_hills(self.smooth_surface(around, height), around, height, |_| true);
        self.settled(p + v3(0.0, 0.0, self.nose_at(v2(p.x, p.y)) * smoothstep(-0.35, 0.1, around.cos())))
    }

    fn lit_surface(&self, around: f32, height: f32) -> V3 {
        self.settled(self.with_hills(self.section(around, height, &self.lit_front), around, height, |hill| hill.shaded))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_on_the_lowest_level_of_a_part_stays_a_number() {
        let plan = Plan { width: "0,0 40,20 50,60 0,80", front: "0,0 40,20 40,60 0,80", back: "0,0 -40,20 -40,60 0,80", middle: "0,0 0,80", round: Round::Square("2.25,0 2.25,80"), slant: 0.0, nose: None, hills: &[] };
        let settled = Sculpt::new(&plan).settled(v3(10.0, 80.0, 5.0));
        assert!(settled.length().is_finite());
    }
}
