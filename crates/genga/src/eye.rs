//! An eye built in layers, the way key animators paint them: ball, iris, lens, lid shadow, lights, lashes.

use crate::canvas::Canvas;
use crate::math::{V2, V3, hash, lerp, smoothstep, v2, v3};
use crate::pen::Pen;
use crate::raster::{Nib, Path, curve, smooth_curve};

#[derive(Clone, Copy, Debug)]
pub struct EyeTone {
    pub ball: V3,
    pub ball_shade: V3,
    /// Iris under the lid, in the middle and at the bottom.
    pub iris_top: V3,
    pub iris: V3,
    pub iris_low: V3,
    pub ring: V3,
    pub pupil: V3,
    pub glint: V3,
    pub glow: V3,
    pub lash: V3,
    pub lash_soft: V3,
    pub crease: V3,
}

impl EyeTone {
    /// An eye with an iris that runs from dark at the top to bright at the bottom.
    pub const fn of(iris: [V3; 3], lash: V3, lash_soft: V3) -> EyeTone {
        let [iris_top, iris, iris_low] = iris;
        let dark = v3(iris_top.x * 0.55, iris_top.y * 0.55, iris_top.z * 0.55);
        EyeTone {
            ball: v3(0.95, 0.90, 0.90),
            ball_shade: v3(0.38, 0.33, 0.48),
            iris_top,
            iris,
            iris_low,
            ring: dark,
            pupil: v3(dark.x * 0.35, dark.y * 0.35, dark.z * 0.45),
            glint: V3::splat(1.0),
            glow: v3(iris_low.x * 1.35 + 0.06, iris_low.y * 1.35 + 0.06, iris_low.z * 1.35 + 0.06),
            lash,
            lash_soft,
            crease: lash_soft,
        }
    }
}

/// The curves of one eye. Each lid has an open and a closed form with the same number of points.
#[derive(Clone, Copy, Debug)]
pub struct EyeShape {
    /// From the inner to the outer corner.
    pub upper: &'static str,
    pub upper_closed: &'static str,
    /// From the inner to the outer corner.
    pub lower: &'static str,
    pub lower_closed: &'static str,
    pub crease: &'static str,
    pub crease_closed: &'static str,
    pub iris: V2,
    pub iris_size: V2,
    /// Thickness of the lashes at the inner corner, in the middle and at the outer corner.
    pub lash: [f32; 3],
    /// Where the lash line ends, measured from the outer corner.
    pub wing: V2,
    /// Part of the lower lid that gets a line, from the inner corner 0 to the outer corner 1.
    pub lower_line: [f32; 2],
    /// Size of the pupil compared with the iris.
    pub pupil: f32,
    /// Bundles of lashes: place on the lid 0..1 and the offset of the tip.
    pub spikes: &'static [(f32, V2)],
    pub glint: V2,
    pub glint_size: V2,
}

/// The line of a lid that is open by `amount`. In joy the cheeks push the closed lids up into an arc.
fn between(open: &str, closed: &str, amount: f32, joy: f32) -> Vec<V2> {
    let (a, b) = (curve(open), curve(closed));
    assert_eq!(a.len(), b.len(), "the open and the closed lid need the same number of points");
    let (inner, outer) = (b[0], b[b.len() - 1]);
    let lifted = |p: V2| {
        let level = lerp(inner.y, outer.y, (p.x - inner.x) / (outer.x - inner.x));
        v2(p.x, lerp(p.y, level - 1.1 * (p.y - level), joy))
    };
    a.iter().zip(&b).map(|(a, b)| lifted(*b).lerp(*a, amount)).collect()
}

fn pick(line: &[V2], t: f32) -> V2 {
    let place = t.clamp(0.0, 1.0) * (line.len() - 1) as f32;
    let i = (place as usize).min(line.len() - 2);
    line[i].lerp(line[i + 1], place - i as f32)
}

/// What an eye does at one moment.
#[derive(Clone, Copy)]
pub struct Glance<'a> {
    /// 0 is closed, 1 is the normal gaze.
    pub open: f32,
    /// How far a smile pushes the lids up, 0..1.
    pub joy: f32,
    /// Moves the iris, in drawing units.
    pub gaze: V2,
    /// What the eye looks at. It mirrors in the lens.
    pub scene: Option<&'a Canvas>,
    /// -1 if the drawing of this eye is mirrored, else 1. The glints of both eyes lie on the same side.
    pub side: f32,
}

pub fn draw(pen: &mut Pen, shape: &EyeShape, tone: &EyeTone, glance: Glance) {
    let Glance { open, joy, gaze, scene, side } = glance;
    let shine = v2(shape.glint.x * side, shape.glint.y);
    let upper = between(shape.upper, shape.upper_closed, open, joy);
    let lower = between(shape.lower, shape.lower_closed, open * (1.0 - 0.34 * joy), joy * (1.0 - open));
    let unit = pen.unit();
    let opening: Vec<V2> = upper.iter().copied().chain(lower.iter().rev().copied()).collect();

    if open > 0.05 {
        let ball = pen.mask_of(Path::polygon(opening.clone()));
        let (top, bottom) = (pick(&upper, 0.5), pick(&lower, 0.5));
        let paint = pen.gradient(top, bottom, tone.ball_shade, tone.ball);
        pen.canvas.fill(&ball, paint, 1.0);

        let center = shape.iris + gaze;
        // In fright the iris looks smaller, because more white shows around it.
        let size = shape.iris_size * (1.0 - 0.7 * (open - 1.0).max(0.0));
        let disc = |pen: &Pen, offset: V2, share: V2| {
            pen.mask_of(Path::ellipse(center + offset, size.x * share.x, size.y * share.y)).inside(&ball)
        };
        let whole = disc(pen, v2(0.0, 0.0), v2(1.0, 1.0));
        pen.canvas.fill(&whole.softened(1.1 * unit).inside(&ball), tone.ring, 0.55);
        pen.canvas.fill(&whole, tone.ring, 1.0);
        let inner = disc(pen, v2(0.0, 0.0), v2(0.89, 0.92));
        let split = center.y + size.y * 0.16;
        let above = pen.gradient(v2(center.x, center.y - size.y * 0.75), v2(center.x, split), tone.iris_top, tone.iris);
        pen.canvas.fill(&inner, above, 1.0);
        let below = pen.mask_of(Path::rectangle(center.x - size.x * 2.0, split, size.x * 4.0, size.y * 2.0)).inside(&inner);
        let light = pen.gradient(v2(center.x, split), v2(center.x, center.y + size.y * 0.8), tone.iris, tone.iris_low);
        pen.canvas.fill(&below, light, 1.0);

        for i in 0..44 {
            let angle = (i as f32 + hash(i, 1, 9)) / 44.0 * std::f32::consts::TAU;
            let (s, c) = angle.sin_cos();
            let ray = |r: f32| v2(center.x + c * size.x * r, center.y + s * size.y * r);
            let line = [ray(lerp(0.40, 0.55, hash(i, 2, 9))), ray(lerp(0.74, 0.92, hash(i, 3, 9)))];
            let mask = pen.canvas.mask(&crate::raster::stroke(
                &line.map(|p| pen.put(p)),
                Nib::new(lerp(0.7, 1.7, hash(i, 4, 9)) * unit, 0.2, 0.6),
            ));
            let bright = hash(i, 5, 9) > 0.5;
            pen.canvas.fill(&mask.inside(&inner), if bright { tone.iris_low } else { tone.iris_top }, 0.5);
        }

        let crescent = disc(pen, v2(0.0, size.y * 0.10), v2(0.80, 0.80)).outside(&disc(pen, v2(0.0, -size.y * 0.16), v2(0.86, 0.84)));
        pen.canvas.fill(&crescent.softened(1.2 * unit).inside(&inner), tone.glow, 0.85);
        // The surroundings mirror in the lens: a bright strip on the side of the light, sky below it.
        let mirrored = disc(pen, v2(size.x * shine.x * 0.5, size.y * 0.22), v2(0.62, 0.40))
            .outside(&disc(pen, v2(-size.x * shine.x * 0.35, size.y * 0.02), v2(0.74, 0.56)));
        pen.canvas.fill(&mirrored.softened(0.7 * unit).inside(&inner), tone.glow, 0.75);
        let pupil = disc(pen, v2(0.0, -size.y * 0.04), v2(0.94, 1.0) * shape.pupil);
        pen.canvas.fill(&pupil.softened(1.2 * unit).inside(&ball), tone.pupil, 0.6);
        pen.canvas.fill(&pupil, tone.pupil, 1.0);

        if let Some(scene) = scene {
            let lens = disc(pen, v2(0.0, 0.0), v2(0.88, 0.91));
            let middle = pen.put(center);
            let mut light = Canvas::like(pen.canvas);
            light.fill_with(&lens.softened(1.0 * unit).inside(&ball), |x, y| {
                let d = v2((x - middle.x) / (size.x * unit), (y - middle.y) / (size.y * unit));
                let bulge = 0.36 + 0.16 * d.dot(d);
                let (u, v) = ((0.5 - d.x * bulge) * scene.width as f32, (0.5 + d.y * bulge) * scene.height as f32);
                let p = scene.sample(u, v);
                (v3(p[0], p[1], p[2]) * smoothstep(1.05, 0.55, d.length()), 1.0)
            });
            pen.canvas.adjust(|x, y, p| {
                let l = light.pixels[y as usize * light.width + x as usize];
                [p[0] + l[0], p[1] + l[1], p[2] + l[2], p[3]]
            });
        }

        let height = (bottom - top).length();
        let lowered = pen.mask_of(Path::polygon(opening.iter().map(|p| *p + v2(0.0, height * 0.28)).collect()));
        let shadow = ball.clone().outside(&lowered);
        pen.canvas.multiply(&shadow.softened(0.9 * unit).inside(&ball), tone.ball_shade.lerp(tone.iris_top, 0.35), 0.75);

        let glint = disc(pen, v2(size.x * shine.x, size.y * shine.y), shape.glint_size);
        pen.canvas.fill(&glint, tone.glint, 1.0);
        let small = disc(pen, v2(-size.x * shine.x * 0.9, size.y * 0.42), shape.glint_size * 0.45);
        pen.canvas.fill(&small, tone.glint, 0.9);
        let wet: Vec<V2> =
            lower.iter().filter(|p| (p.x - center.x).abs() < size.x * 0.95).map(|p| pen.put(*p - v2(0.0, 2.2))).collect();
        let wet = pen.canvas.mask(&crate::raster::stroke(&wet, Nib::tapered(1.5 * unit)));
        pen.canvas.fill(&wet.inside(&ball), tone.glint, 0.55);
    }

    let lash_at = |t: f32| {
        let [inner, middle, outer] = shape.lash;
        let thickness = if t < 0.5 { lerp(inner, middle, t * 2.0) } else { lerp(middle, outer, t * 2.0 - 1.0) };
        thickness * lerp(0.55, 1.0, open)
    };
    let count = upper.len();
    // The far eye runs from right to left, so its normals point the other way.
    let up = if upper[count - 1].x > upper[0].x { 1.0 } else { -1.0 };
    let mut lash: Vec<V2> = upper.clone();
    let corner = upper[count - 1];
    let above = corner - (upper[count - 1] - upper[count - 3]).normalized().perpendicular() * (up * lash_at(1.0));
    let lifted = lerp(open, 1.0, joy);
    let wing = corner + v2(shape.wing.x, lerp(shape.wing.y * -0.4 + 3.0, shape.wing.y, open));
    lash.extend(smooth_curve(&[corner, corner.lerp(wing, 0.5) + v2(0.0, 1.6), wing]));
    lash.extend(smooth_curve(&[wing, wing.lerp(above, 0.5) + v2(0.0, 1.2), above]));
    for i in (0..count).rev() {
        let t = i as f32 / (count - 1) as f32;
        let normal = (upper[(i + 1).min(count - 1)] - upper[i.saturating_sub(1)]).normalized().perpendicular();
        lash.push(upper[i] - normal * (up * lash_at(t)));
    }
    let lash = pen.mask_of(Path::polygon(lash));
    pen.canvas.fill(&lash.softened(1.3 * unit), tone.lash_soft, 0.5);
    pen.canvas.fill(&lash, tone.lash, 1.0);
    for (t, tip) in shape.spikes {
        let tip = v2(tip.x, lerp(-tip.y * 0.8 + 4.0, tip.y, lifted));
        let (a, b) = (pick(&upper, t - 0.04), pick(&upper, t + 0.04));
        let root = pick(&upper, *t);
        let hollow = |side: V2| side.lerp(root + tip, 0.42) + v2(0.0, 1.8);
        let flick = smooth_curve(&[a, hollow(a), root + tip]).into_iter().chain(smooth_curve(&[root + tip, hollow(b), b]));
        pen.canvas.fill_path(&Path::polygon(flick.map(|p| pen.put(p)).collect()), tone.lash, 1.0);
    }

    // Light on the upper edge of the lashes keeps the thick line from looking flat.
    let gleam: Vec<V2> = (count * 11 / 20..count * 19 / 20)
        .map(|i| {
            let normal = (upper[(i + 1).min(count - 1)] - upper[i.saturating_sub(1)]).normalized().perpendicular();
            upper[i] - normal * (up * lash_at(i as f32 / (count - 1) as f32) * 0.72)
        })
        .collect();
    pen.ink_points(&gleam, Nib::tapered(1.3), tone.lash.lerp(tone.lash_soft, 0.55));

    let [from, to] = shape.lower_line.map(|share| (share * (lower.len() - 1) as f32) as usize);
    pen.ink_points(&lower[from..=to], Nib::new(2.3, 0.45, 0.25), tone.lash_soft.lerp(tone.lash, 0.65));
    let crease = between(shape.crease, shape.crease_closed, lerp(open, 1.0, 0.55 * joy), 0.0);
    pen.ink_points(&crease, Nib::new(1.7, 0.45, 0.4), tone.crease);
}
