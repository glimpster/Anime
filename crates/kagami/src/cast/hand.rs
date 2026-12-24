//! Hands, modelled in metres. The wrist is the origin, fingers point along `y`, the back of the hand faces `z`,
//! and the thumb lies on the `x` side.

use super::palette::Palette;
use genga::math::{Frame, V3, noise3, smoothstep, v3};
use genga::solid::{Body, Cel, blend, limb, rounded_box, sphere};

#[derive(Clone, Copy, Debug)]
pub enum Sleeve {
    Bare,
    Shirt { link: bool },
    Suit,
}

#[derive(Clone, Copy, Debug)]
pub struct HandPose {
    pub wrist: Frame,
    pub left: bool,
    /// Bend of each finger at the knuckle and at the middle joint, index finger first.
    pub curls: [(f32, f32); 4],
    pub spread: f32,
    /// Position of the thumb tip in hand space.
    pub thumb: V3,
    pub sleeve: Sleeve,
}

struct Finger {
    joints: [V3; 4],
    /// Local axes of the last joint, for the nail.
    tip: Frame,
}

pub struct Hand {
    pose: HandPose,
    fingers: [Finger; 5],
    palette: Palette,
}

const SKIN: u32 = 1;
const CUFF: u32 = 2;
const CUFF_FOLD: u32 = 3;
const LINK: u32 = 4;
const SLEEVE: u32 = 5;

const KNUCKLES: [V3; 4] = [v3(0.029, 0.093, 0.000), v3(0.008, 0.097, 0.003), v3(-0.013, 0.091, 0.001), v3(-0.031, 0.081, -0.004)];
const LENGTHS: [[f32; 3]; 4] = [[0.043, 0.026, 0.021], [0.048, 0.030, 0.022], [0.044, 0.028, 0.022], [0.034, 0.020, 0.019]];
const RADII: [f32; 4] = [0.0086, 0.0088, 0.0083, 0.0072];

impl HandPose {
    pub fn relaxed(wrist: Frame, left: bool) -> HandPose {
        HandPose {
            wrist,
            left,
            curls: [(0.35, 0.45), (0.45, 0.55), (0.52, 0.6), (0.55, 0.62)],
            spread: 0.05,
            thumb: v3(0.052, 0.085, -0.030),
            sleeve: Sleeve::Shirt { link: false },
        }
    }

    /// Thumb and index finger hold something thin.
    pub fn pinching(wrist: Frame, left: bool) -> HandPose {
        HandPose {
            curls: [(0.95, 0.75), (1.05, 0.95), (1.2, 1.1), (1.3, 1.2)],
            thumb: v3(0.034, 0.108, -0.058),
            ..HandPose::relaxed(wrist, left)
        }
    }

    pub fn between(&self, other: &HandPose, t: f32) -> HandPose {
        let mut out = *self;
        for (own, target) in out.curls.iter_mut().zip(&other.curls) {
            own.0 += (target.0 - own.0) * t;
            own.1 += (target.1 - own.1) * t;
        }
        out.thumb = self.thumb.lerp(other.thumb, t);
        out.spread += (other.spread - self.spread) * t;
        out
    }

    /// Where the tips of thumb and index finger meet, in world space.
    pub fn pinch_point(&self) -> V3 {
        let index = finger_joints(self, 0)[3];
        self.wrist.to_world(mirrored((index + self.thumb) * 0.5, self.left))
    }
}

fn mirrored(p: V3, left: bool) -> V3 {
    if left { v3(-p.x, p.y, p.z) } else { p }
}

fn finger_joints(pose: &HandPose, index: usize) -> [V3; 4] {
    let (knuckle, middle) = pose.curls[index];
    let spread = pose.spread * [1.4, 0.3, -0.9, -2.2][index];
    let mut joints = [KNUCKLES[index]; 4];
    let mut bend = 0.0;
    for (segment, turn) in [knuckle, middle, middle * 0.62].into_iter().enumerate() {
        bend += turn;
        let direction = v3(0.0, bend.cos(), -bend.sin());
        let direction = v3(direction.y * spread.sin(), direction.y * spread.cos(), direction.z);
        joints[segment + 1] = joints[segment] + direction * LENGTHS[index][segment];
    }
    joints
}

fn thumb_joints(target: V3) -> [V3; 4] {
    let lengths = [0.040, 0.032, 0.026];
    let base = v3(0.022, 0.022, -0.010);
    let mut joints = [base, base + v3(0.026, 0.030, -0.012), base + v3(0.040, 0.056, -0.026), target];
    for _ in 0..16 {
        joints[3] = target;
        for i in (0..3).rev() {
            joints[i] = joints[i + 1] + (joints[i] - joints[i + 1]).normalized() * lengths[i];
        }
        joints[0] = base;
        for i in 0..3 {
            joints[i + 1] = joints[i] + (joints[i + 1] - joints[i]).normalized() * lengths[i];
        }
    }
    joints
}

impl Hand {
    pub fn new(pose: HandPose, palette: &Palette) -> Hand {
        let build = |joints: [V3; 4], back: V3| {
            let along = (joints[3] - joints[2]).normalized();
            Finger { joints, tip: Frame::along(joints[2], along, back) }
        };
        let finger = |i: usize| {
            let joints = finger_joints(&pose, i);
            let along = (joints[3] - joints[2]).normalized();
            build(joints, v3(0.0, -along.z, along.y))
        };
        let thumb = thumb_joints(pose.thumb);
        let fingers = [finger(0), finger(1), finger(2), finger(3), build(thumb, v3(0.75, 0.1, 0.55))];
        Hand { pose, fingers, palette: *palette }
    }

    fn local(&self, p: V3) -> V3 {
        mirrored(self.pose.wrist.to_local(p), self.pose.left)
    }

    fn skin(&self, p: V3) -> f32 {
        let flat = v3(p.x, p.y, p.z * 1.25);
        let mut palm = f32::MAX;
        for (i, knuckle) in KNUCKLES.iter().enumerate() {
            let root = v3(0.012 - i as f32 * 0.008, 0.012, 0.0);
            let d = limb(flat, root, *knuckle, 0.0155, 0.0108);
            palm = if i == 0 { d } else { blend(palm, d, 0.016) };
        }
        palm = blend(palm, limb(p, v3(-0.018, 0.018, -0.008), v3(-0.029, 0.062, -0.008), 0.013, 0.010), 0.014);
        let arm = limb(v3(p.x * 0.82, p.y, p.z), v3(0.0, 0.012, 0.0), v3(0.0, -0.12, 0.0), 0.0185, 0.0235);
        palm = blend(palm, arm, 0.022);

        let thumb = &self.fingers[4].joints;
        let root = blend(limb(p, thumb[0], thumb[1], 0.0165, 0.0115), limb(p, thumb[1], thumb[2], 0.0112, 0.0092), 0.006);
        palm = blend(palm, root, 0.014);
        palm = palm.min(blend(limb(p, thumb[1], thumb[2], 0.0108, 0.0092), limb(p, thumb[2], thumb[3], 0.0098, 0.0072), 0.004));

        for (i, finger) in self.fingers[..4].iter().enumerate() {
            let [a, b, c, d] = finger.joints;
            let r = RADII[i];
            let first = limb(p, a, b, r * 1.12, r * 0.98);
            let rest = blend(limb(p, b, c, r * 1.0, r * 0.88), limb(p, c, d, r * 0.9, r * 0.70), 0.003);
            let whole = blend(first, rest, 0.004);
            // Only the root of the finger melts into the palm. Farther out the fingers stay separate.
            let near_root = 1.0 - smoothstep(0.004, 0.022, (p - a).dot((b - a).normalized()));
            palm = if near_root > 0.0 { blend(palm, whole, 0.001 + 0.013 * near_root) } else { palm.min(whole) };
        }
        palm
    }

    fn sleeve(&self, p: V3) -> (f32, u32) {
        let wrinkle = |scale: f32, amount: f32| (noise3(p * scale) - 0.5) * amount;
        match self.pose.sleeve {
            Sleeve::Bare => (f32::MAX, SKIN),
            Sleeve::Shirt { link } => {
                let squeezed = v3(p.x * 0.84, p.y, p.z * 1.04);
                let radial = (squeezed.x * squeezed.x + squeezed.z * squeezed.z).sqrt();
                let tube = |radius: f32, from: f32, to: f32, round: f32| {
                    let (dx, dy) = (radial - radius + round, (p.y - (from + to) * 0.5).abs() - (from - to) * 0.5 + round);
                    dx.max(dy).min(0.0) + (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() - round
                };
                let cuff = tube(0.0305, -0.004, -0.066, 0.0014);
                // The edge where the two layers of the cuff meet on the little-finger side.
                let fold = rounded_box(p - v3(-0.037, -0.035, 0.002), v3(0.0055, 0.031, 0.0022), 0.0012);
                let upper = tube(0.036 + wrinkle(60.0, 0.010) + (-p.y - 0.06).max(0.0) * 0.10, -0.062, -0.40, 0.006);
                let mut best = (cuff, CUFF);
                for candidate in [(fold, CUFF_FOLD), (upper, SLEEVE)] {
                    if candidate.0 < best.0 {
                        best = candidate;
                    }
                }
                if link {
                    let center = v3(-0.0385, -0.035, 0.0075);
                    let q = p - center;
                    let disc = ((q.x * q.x + q.y * q.y).sqrt() - 0.0068).max(q.z.abs() - 0.0020) - 0.0008;
                    let post = limb(p, center, center - v3(0.0, 0.0, 0.014), 0.0022, 0.0022);
                    let d = disc.min(post).min(sphere(p, center - v3(0.0, 0.0, 0.014), 0.0036));
                    if d < best.0 {
                        best = (d, LINK);
                    }
                }
                best
            }
            Sleeve::Suit => {
                let squeezed = v3(p.x * 0.86, p.y, p.z);
                let radial = (squeezed.x * squeezed.x + squeezed.z * squeezed.z).sqrt();
                let tube = |radius: f32, from: f32| (radial - radius).max(p.y - from) * 0.9;
                let cuff = tube(0.0305, -0.002);
                let sleeve = tube(0.0375 + wrinkle(45.0, 0.008) + (-p.y - 0.02).max(0.0) * 0.12, -0.020);
                if sleeve < cuff { (sleeve, SLEEVE) } else { (cuff, CUFF) }
            }
        }
    }
}

impl Body for Hand {
    fn bounds(&self) -> (V3, f32) {
        match self.pose.sleeve {
            Sleeve::Bare => (self.pose.wrist.to_world(v3(0.0, 0.03, 0.0)), 0.18),
            _ => (self.pose.wrist.to_world(v3(0.0, -0.12, 0.0)), 0.32),
        }
    }

    fn nearest(&self, p: V3) -> (f32, u32) {
        let p = self.local(p);
        let skin = self.skin(p);
        let sleeve = self.sleeve(p);
        if sleeve.0 < skin { sleeve } else { (skin, SKIN) }
    }

    fn cel(&self, p: V3, _normal: V3, part: u32) -> Cel {
        let local = self.local(p);
        match part {
            SKIN => {
                let mut color = self.palette.skin.lit;
                let mut fold = 0.0;
                for (i, finger) in self.fingers.iter().enumerate() {
                    let q = finger.tip.to_local(local);
                    let length = if i == 4 { 0.026 } else { LENGTHS[i][2] };
                    let size = if i == 4 { 1.25 } else { RADII[i] / 0.0086 };
                    if q.z > 0.0 {
                        let (x, y) = (q.x / (0.0056 * size), (q.y - length * 0.80) / (0.0072 * size));
                        let edge = (x.abs().powi(3) + y.abs().powi(3)).powf(1.0 / 3.0);
                        if edge < 1.0 {
                            color = color.lerp(self.palette.eye_white.lit, 0.38);
                            fold = 0.25;
                        }
                        if (edge - 1.0).abs() < 0.10 && y < 0.5 {
                            color = self.palette.skin_deep;
                        }
                        // Skin folds over the last and the middle joint.
                        let middle = finger.joints[1];
                        for (joint, reach) in [(q, 0.0042), (finger.tip.direction_to_local(local - middle), 0.0050)] {
                            if joint.y.abs() < 0.00045 + 0.0002 * (joint.x * 900.0).sin() && joint.x.abs() < reach && i < 4 {
                                color = self.palette.skin_deep;
                            }
                        }
                    }
                }
                Cel { color, fold, shine: 0.0 }
            }
            LINK => Cel { color: v3(0.55, 0.58, 0.64), fold: 0.1, shine: 1.6 },
            SLEEVE if matches!(self.pose.sleeve, Sleeve::Suit) => {
                Cel { color: self.palette.suit.lit, fold: (noise3(local * 38.0) - 0.5) * 0.9, shine: 0.0 }
            }
            _ => {
                let wave = if part == SLEEVE { (noise3(v3(local.x * 30.0, local.y * 70.0, local.z * 30.0)) - 0.5) * 1.5 } else { 0.0 };
                Cel { color: self.palette.shirt.lit, fold: 0.12 + wave, shine: 0.0 }
            }
        }
    }
}
