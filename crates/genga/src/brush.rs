//! Drawing habits that all characters share.

use crate::hair::{Lock, Wind};
use crate::math::{V3, hash, lerp, smoothstep, v2};
use crate::pen::Pen;
use crate::raster::{Mask, Nib, Path, curve, stroke};

/// Cuts a shadow out of a painted area. Its border glows in a saturated tone, as thin skin does.
pub fn shade(pen: &mut Pen, specification: &str, color: V3, edge: V3, area: &Mask) -> Mask {
    let unit = pen.unit();
    let mask = pen.mask(specification).inside(area);
    let border = mask.softened(2.6 * unit).inside(area);
    pen.canvas.fill(&border, edge, 0.75);
    pen.canvas.fill(&mask, color, 1.0);
    mask
}

/// Paints a soft-edged area, for blushes and gentle changes of form.
pub fn soft(pen: &mut Pen, specification: &str, blur: f32, color: V3, opacity: f32, area: &Mask) {
    let mask = pen.mask(specification).softened(blur * pen.unit()).inside(area);
    pen.canvas.fill(&mask, color, opacity);
}

#[derive(Clone, Copy, Debug)]
pub struct Hatching {
    pub color: V3,
    pub width: f32,
    pub spacing: f32,
    /// Direction of the lines in radians.
    pub angle: f32,
    pub length: f32,
    pub opacity: f32,
    pub seed: i32,
}

/// Covers an area with short parallel pen strokes.
pub fn hatch(pen: &mut Pen, specification: &str, hatching: Hatching, clip: &Mask) {
    let area = pen.mask(specification).inside(clip);
    let outline = pen.path(specification);
    let points = || outline.contours.iter().flatten();
    let low = points().fold(v2(f32::MAX, f32::MAX), |a, p| v2(a.x.min(p.x), a.y.min(p.y)));
    let high = points().fold(v2(f32::MIN, f32::MIN), |a, p| v2(a.x.max(p.x), a.y.max(p.y)));
    let unit = pen.unit();
    let along = v2(hatching.angle.cos(), hatching.angle.sin());
    let across = along.perpendicular();
    let middle = low.lerp(high, 0.5);
    let reach = (high - low).length() * 0.5;
    let rows = (reach / (hatching.spacing * unit)) as i32;
    let length = hatching.length * unit;
    for row in -rows..=rows {
        let mut place = -reach + hash(row, 1, hatching.seed) * length;
        let mut index = 0;
        while place < reach {
            let random = |k: i32| hash(row * 57 + index, k, hatching.seed);
            let size = length * lerp(0.6, 1.2, random(2));
            let side = (row as f32 + (random(3) - 0.5) * 0.35) * hatching.spacing * unit;
            let start = middle + across * side + along * place;
            let bow = across * (size * 0.05);
            let line = [start, start + along * (size * 0.5) + bow, start + along * size];
            let nib = Nib::new(hatching.width * unit * lerp(0.6, 1.2, random(4)), 0.3, 0.7);
            let mask = pen.canvas.mask(&stroke(&crate::raster::smooth_curve(&line), nib)).inside(&area);
            pen.canvas.fill(&mask, hatching.color, hatching.opacity);
            place += size * lerp(0.75, 1.15, random(5));
            index += 1;
        }
    }
}

/// A guide lock (width and course), the number of thinner locks on top of it, and how far those spread.
pub type Guide = (f32, &'static str, usize, f32);

pub fn grown(guides: &[Guide], root: f32, belly: f32, wind: &Wind, seed: i32) -> Vec<Lock> {
    let mut locks = Vec::new();
    for (i, (width, spine, count, spread)) in guides.iter().enumerate() {
        let seed = seed + i as i32 * 17;
        let lock = Lock::new(*width, root, belly, spine).lifted((width / 20.0).min(1.0));
        locks.push(lock.clone().blown(wind, seed));
        locks.extend(lock.split(*count, *spread, seed).into_iter().enumerate().map(|(k, l)| l.blown(wind, seed + k as i32 % 3)));
    }
    locks
}

/// An eyebrow: a body that starts softly near the nose and ends in a point, with single hairs on top.
pub fn brow(pen: &mut Pen, course: &str, width: f32, color: V3, seed: i32) {
    let spine = curve(course);
    let last = (spine.len() - 1) as f32;
    let at = |t: f32| {
        let i = ((t * last) as usize).min(spine.len() - 2);
        spine[i].lerp(spine[i + 1], t * last - i as f32)
    };
    let half = |t: f32| width * 0.5 * smoothstep(-0.10, 0.22, t) * (1.0 - t.powf(2.2));
    let side = |t: f32| (at((t + 0.02).min(1.0)) - at((t - 0.02).max(0.0))).normalized().perpendicular();
    let edge = |sign: f32| (0..=30).map(move |i| i as f32 / 30.0).map(move |t| (t, sign));
    let outline = edge(1.0).chain(edge(-1.0).collect::<Vec<_>>().into_iter().rev());
    let body = pen.mask_of(Path::polygon(outline.map(|(t, sign)| at(t) + side(t) * (sign * half(t))).collect()));
    let (start, inner) = (pen.put(at(0.0)), pen.put(at(0.30)));
    let along = inner - start;
    let reach = along.dot(along).max(1e-3);
    pen.canvas.fill_with(&body, |x, y| (color, lerp(0.55, 1.0, ((v2(x, y) - start).dot(along) / reach).clamp(0.0, 1.0))));

    let up = if at(1.0).x > at(0.0).x { 1.0 } else { -1.0 };
    for i in 0..34 {
        let random = |k: i32| hash(i, k, seed);
        let t = (i as f32 + random(1)) / 34.0 * 0.86;
        let forward = (at((t + 0.05).min(1.0)) - at(t)).normalized();
        let lift = lerp(0.62, 0.10, smoothstep(0.0, 0.45, t));
        let base = at(t) + side(t) * (half(t) * lerp(-0.9, 0.9, random(2)));
        let size = width * lerp(0.6, 1.1, random(3)) * (1.0 - 0.4 * t);
        let tip = base + (forward + v2(forward.y, -forward.x) * (lift * up)).normalized() * size;
        pen.ink_points(&[base, base.lerp(tip, 0.55) + forward * (size * 0.08), tip], Nib::new(width * 0.16, 0.6, 0.8), color);
    }
}

/// Single hairs that leave the hairstyle.
pub fn strays(pen: &mut Pen, courses: &[&str], width: f32, color: V3, wind: &Wind, seed: i32) {
    for (i, course) in courses.iter().enumerate() {
        let mask = Lock::new(width, 0.3, 0.4, course).blown(wind, seed + i as i32).mask(pen);
        pen.canvas.fill(&mask, color, 0.9);
    }
}

/// A seam: short stitches along a course.
pub fn stitches(pen: &mut Pen, course: &str, color: V3) {
    const LENGTH: f32 = 6.0;
    let spine = curve(course);
    let mut walked = 0.0;
    let mut stitch = Vec::new();
    for pair in spine.windows(2) {
        let steps = ((pair[1] - pair[0]).length().ceil() as i32).max(1);
        for k in 0..steps {
            if walked % (LENGTH * 1.6) < LENGTH {
                stitch.push(pair[0].lerp(pair[1], k as f32 / steps as f32));
            } else if stitch.len() > 1 {
                pen.ink_points(&stitch, Nib::even(0.9), color);
                stitch.clear();
            }
            walked += (pair[1] - pair[0]).length() / steps as f32;
        }
    }
}

pub fn ink_all(pen: &mut Pen, courses: &[&str], nib: Nib, color: V3) {
    for course in courses {
        pen.ink(course, nib, color);
    }
}
