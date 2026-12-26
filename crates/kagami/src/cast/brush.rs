//! Drawing habits that all characters share.

use genga::canvas::Canvas;
use genga::hair::{Lock, Wind};
use genga::math::{V3, hash, lerp, noise2, smoothstep, v2};
use genga::pen::Pen;
use genga::raster::{Mask, Nib, stroke};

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
            let mask = pen.canvas.mask(&stroke(&genga::raster::smooth_curve(&line), nib)).inside(&area);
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

/// Single hairs that leave the hairstyle.
pub fn strays(pen: &mut Pen, courses: &[&str], width: f32, color: V3, wind: &Wind, seed: i32) {
    for (i, course) in courses.iter().enumerate() {
        let mask = Lock::new(width, 0.3, 0.4, course).blown(wind, seed + i as i32).mask(pen);
        pen.canvas.fill(&mask, color, 0.9);
    }
}

/// Lets a painted cel grow brighter or darker in broad, uneven clouds, like gouache.
pub fn brushed(cel: &mut Canvas, strength: f32, size: f32, seed: i32) {
    cel.adjust(|x, y, p| {
        let cloud = noise2(x / size, y / size, seed) * 0.65 + noise2(x / size * 2.7, y / size * 2.7, seed + 1) * 0.35;
        let factor = 1.0 + (smoothstep(0.2, 0.8, cloud) - 0.5) * 2.0 * strength;
        [p[0] * factor, p[1] * factor, p[2] * factor, p[3]]
    });
}

pub fn ink_all(pen: &mut Pen, courses: &[&str], nib: Nib, color: V3) {
    for course in courses {
        pen.ink(course, nib, color);
    }
}
