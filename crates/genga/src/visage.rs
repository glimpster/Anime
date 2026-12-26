//! Heads drawn by hand for one moment, as on a key drawing. A form in space gives the right perspective, but only a
//! drawing decides which lines a face needs. Origin between the eyes, chin at 200, y grows downward.

use crate::brush::soft;
use crate::canvas::Canvas;
use crate::costume::Costume;
use crate::eye::EyeTone;
use crate::figure::{Light, SkinTone, light_edges};
use crate::hair::{HairTone, on_new_cel};
use crate::math::{Affine, V2, V3, lerp, smoothstep, v2};
use crate::pen::Pen;
use crate::raster::{Mask, Nib, Path, curve, stroke};

#[derive(Clone, Copy, Debug)]
pub struct Visage {
    pub skin: SkinTone,
    pub hair_tone: HairTone,
    pub eye_tone: EyeTone,
    pub brow_color: V3,
    /// The whole head lies in the shade. The light only reaches the shapes that a part lists as `other`.
    pub shaded: bool,
    pub neck: Skin,
    pub face: Skin,
    /// An ear, or an ear on each side.
    pub ears: &'static [Skin],
    pub eyes: &'static [Eye],
    pub brows: &'static [&'static str],
    pub mouth: Mouth,
    /// Small lights on the nose and the lips.
    pub glints: &'static [&'static str],
    /// The course of a tear from the lid down to its drop, and its width.
    pub tears: &'static [(&'static str, f32)],
    /// Locks behind the neck.
    pub behind: &'static [Lock],
    pub front: &'static [Lock],
}

/// The colour is that of the skin line.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub course: &'static str,
    pub nib: Nib,
}

/// A line that begins and ends thin.
pub const fn thin(course: &'static str, width: f32) -> Line {
    Line { course, nib: Nib::new(width, 0.25, 0.25) }
}

/// A line that keeps its width until its end and only begins or ends thin where the drawing says so.
pub const fn firm(course: &'static str, width: f32, enter: f32, leave: f32) -> Line {
    Line { course, nib: Nib::new(width, enter, leave) }
}

#[derive(Clone, Copy, Debug)]
pub struct Skin {
    pub shape: &'static str,
    /// Shadows on skin in the light. Light on skin in the shade.
    pub other: &'static [&'static str],
    pub deeps: &'static [&'static str],
    pub blushes: &'static [&'static str],
    pub lines: &'static [Line],
}

#[derive(Clone, Copy, Debug)]
pub struct Eye {
    /// What the lids leave open. Empty for a closed eye.
    pub opening: &'static str,
    pub iris: V2,
    /// Half the width and height of the iris.
    pub size: V2,
    /// Size of the pupil compared with the iris.
    pub pupil: f32,
    /// The thick line of the upper lid with its lashes.
    pub lashes: &'static [&'static str],
    pub lines: &'static [Line],
    /// Folds of skin around the eye.
    pub folds: &'static [Line],
}

#[derive(Clone, Copy, Debug)]
pub struct Mouth {
    /// Dark inside of an open mouth. Empty for a closed one.
    pub inside: &'static str,
    pub teeth: &'static [&'static str],
    pub tongue: &'static str,
    /// Coloured lips, and how strong their colour is.
    pub lips: &'static [&'static str],
    pub tint: f32,
    pub lines: &'static [Line],
}

/// A mass of hair. Its blades grow out of the closed shape and melt into it, so only the outer edge is one clear line.
#[derive(Clone, Copy, Debug)]
pub struct Lock {
    pub shape: &'static str,
    /// The course of single locks from the root to the tip, and their greatest width.
    pub blades: &'static [(&'static str, f32)],
    pub other: &'static [&'static str],
    pub deeps: &'static [&'static str],
    /// Reflections of the sky.
    pub shines: &'static [&'static str],
    pub lines: &'static [&'static str],
}

/// Where the head sits on the body.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub shift: V2,
    /// Turns the head around the nape, clockwise in the picture.
    pub tilt: f32,
    pub size: f32,
    /// All heads are drawn looking to the left. A mirrored one looks to the right.
    pub mirrored: bool,
}

/// The joint between head and neck in a drawn head.
const NAPE: V2 = v2(70.0, 130.0);

impl Pose {
    fn placed(&self) -> Affine {
        Affine::translate(-NAPE.x, -NAPE.y).then(Affine::rotate(self.tilt)).then(Affine::scale(self.size, self.size)).then(Affine::translate(NAPE.x + self.shift.x, NAPE.y + self.shift.y)).then(Affine::scale(if self.mirrored { -1.0 } else { 1.0 }, 1.0))
    }
}

/// Draws the head together with its body and lights the edges of both.
pub fn draw(pen: &mut Pen, visage: &Visage, pose: &Pose, costume: Option<&Costume>, light: &Light, scene: Option<&Canvas>) {
    let unit = pen.unit();
    let visage = &Visage {
        skin: light.on_skin(&visage.skin),
        hair_tone: light.on_hair(&visage.hair_tone),
        eye_tone: light.on_eye(&visage.eye_tone),
        brow_color: visage.brow_color * light.ambient,
        ..*visage
    };
    let place = pose.placed();
    let upright = Pose { tilt: pose.tilt * 0.35, ..*pose }.placed();
    let mut cel = on_new_cel(pen, |pen| {
        if let Some(costume) = costume {
            costume.draw(pen, costume.behind, light);
        }
        for lock in visage.behind {
            draw_lock(&mut pen.moved(place), visage, lock);
        }
        draw_skin(&mut pen.moved(upright), visage, &visage.neck);
        if let Some(costume) = costume {
            costume.draw(pen, costume.front, light);
        }
        draw_head(&mut pen.moved(place), visage, light, scene, if pose.mirrored { -1.0 } else { 1.0 });
        if let Some(costume) = costume {
            costume.draw(pen, costume.over, light);
        }
    });
    light_edges(&mut cel, light, unit);
    pen.canvas.over(&cel, 1.0);
}

fn draw_head(pen: &mut Pen, visage: &Visage, light: &Light, scene: Option<&Canvas>, facing: f32) {
    let unit = pen.unit();
    for ear in visage.ears {
        draw_skin(pen, visage, ear);
    }
    let area = draw_skin(pen, visage, &visage.face);
    draw_mouth(pen, visage, &area);
    for glint in visage.glints {
        pen.fill_inside(glint, visage.skin.lit.lerp(V3::splat(1.0), 0.25), &area);
    }
    let brows = |pen: &mut Pen| {
        for brow in visage.brows {
            pen.fill(brow, visage.brow_color);
        }
    };
    brows(pen);
    let front = on_new_cel(pen, |pen| {
        for lock in visage.front {
            draw_lock(pen, visage, lock);
        }
    });
    let fall = v2(-light.toward.x.signum() * 3.0, 9.0);
    let shadow = front.cast(fall * unit).inside(&area);
    let darker = if visage.shaded { V3::splat(0.80) } else { visage.skin.shade / visage.skin.lit.max(V3::splat(1e-3)) };
    pen.canvas.multiply(&shadow, darker, 0.9);
    for eye in visage.eyes {
        draw_eye(pen, visage, eye, scene, light.toward.x.signum() * facing);
    }
    for (course, width) in visage.tears {
        draw_tear(pen, visage, course, *width, &area);
    }
    pen.canvas.over(&front, 1.0);
}

/// Water has no colour of its own. It darkens the skin a little and mirrors the light on one edge and in its drop.
fn draw_tear(pen: &mut Pen, visage: &Visage, course: &str, width: f32, area: &Mask) {
    let unit = pen.unit();
    let spine = pen.line(course);
    let Some(&end) = spine.last() else { return };
    let drop = Path::ellipse(end - v2(0.0, width * 0.5 * unit), width * 0.72 * unit, width * 1.05 * unit);
    let trail = pen.canvas.mask(&stroke(&spine, Nib::new(width * unit, 0.5, 0.9)));
    let water = trail.joined(&pen.canvas.mask(&drop)).inside(area);
    pen.canvas.multiply(&water.softened(0.8 * unit).inside(area), V3::splat(0.86), 0.8);
    pen.canvas.fill(&water, visage.skin.lit, 0.30);
    let edge = water.clone().outside(&water.shifted(v2(width * 0.30 * unit, 0.0)));
    pen.canvas.fill(&edge, visage.eye_tone.glint, 0.75);
    let light = Path::ellipse(end - v2(width * 0.15 * unit, width * 0.8 * unit), width * 0.22 * unit, width * 0.30 * unit);
    pen.canvas.fill_path(&light, visage.eye_tone.glint, 1.0);
}

fn tones(shaded: bool, lit: V3, shade: V3) -> (V3, V3) {
    if shaded { (shade, lit) } else { (lit, shade) }
}

fn draw_skin(pen: &mut Pen, visage: &Visage, skin: &Skin) -> Mask {
    let tone = &visage.skin;
    let unit = pen.unit();
    let (ground, other) = tones(visage.shaded, tone.lit, tone.shade);
    let area = pen.fill(skin.shape, ground);
    for blush in skin.blushes {
        soft(pen, blush, 13.0, tone.blush, 0.10, &area);
    }
    for shape in skin.other {
        let mask = pen.mask(shape).inside(&area);
        // Where light ends on skin, a small band glows in a strong colour.
        pen.canvas.fill(&mask.softened(3.2 * unit).scaled(1.5).inside(&area), tone.edge.lerp(tone.shade, 0.35), 0.55);
        pen.canvas.fill(&mask, other, 1.0);
    }
    for shape in skin.deeps {
        pen.fill_inside(shape, tone.shade.lerp(tone.deep, 0.55), &area);
    }
    for line in skin.lines {
        pen.ink(line.course, line.nib, tone.line);
    }
    area
}

fn draw_mouth(pen: &mut Pen, visage: &Visage, area: &Mask) {
    let (mouth, tone) = (&visage.mouth, &visage.skin);
    for lip in mouth.lips {
        let mask = pen.mask(lip).inside(area);
        pen.canvas.fill(&mask, tone.lip, mouth.tint);
    }
    if !mouth.inside.is_empty() {
        let inside = pen.fill(mouth.inside, tone.line.lerp(tone.lip, 0.45));
        if !mouth.tongue.is_empty() {
            pen.fill_inside(mouth.tongue, tone.lip.lerp(tone.shade, 0.35), &inside);
        }
        for teeth in mouth.teeth {
            pen.fill_inside(teeth, visage.eye_tone.ball, &inside);
        }
    }
    for line in mouth.lines {
        pen.ink(line.course, line.nib, tone.line);
    }
}

fn draw_eye(pen: &mut Pen, visage: &Visage, eye: &Eye, scene: Option<&Canvas>, side: f32) {
    let (tone, unit) = (&visage.eye_tone, pen.unit());
    if !eye.opening.is_empty() {
        let (center, size) = (eye.iris, eye.size);
        let paint = pen.gradient(center - v2(0.0, size.y), center + v2(0.0, size.y * 0.4), tone.ball_shade, tone.ball);
        let ball = pen.fill(eye.opening, paint);
        let disc = |pen: &Pen, offset: V2, share: V2| pen.mask_of(Path::ellipse(center + offset * size, size.x * share.x, size.y * share.y)).inside(&ball);
        let whole = disc(pen, v2(0.0, 0.0), v2(1.0, 1.0));
        pen.canvas.fill(&whole, tone.ring, 1.0);
        let inner = disc(pen, v2(0.0, 0.03), v2(0.86, 0.92));
        let paint = pen.gradient(center - v2(0.0, size.y * 0.7), center + v2(0.0, size.y * 0.85), tone.iris_top, tone.iris_low);
        pen.canvas.fill(&inner, paint, 1.0);
        // Light that has passed through the lens collects at the bottom of the iris.
        let bowl = disc(pen, v2(0.0, 0.46), v2(0.62, 0.42));
        pen.canvas.fill(&bowl.softened(1.4 * unit).inside(&inner), tone.glow, 0.75);
        let pupil = disc(pen, v2(0.0, 0.02), v2(eye.pupil, eye.pupil * 1.06));
        pen.canvas.fill(&pupil.softened(1.0 * unit).inside(&whole), tone.pupil, 0.6);
        pen.canvas.fill(&pupil, tone.pupil, 1.0);
        if let Some(scene) = scene {
            let middle = pen.put(center);
            let lens = whole.clone().softened(0.8 * unit).inside(&whole);
            let pixels = (size.x * unit, size.y * unit);
            pen.canvas.fill_with(&lens, |x, y| {
                let d = v2((x - middle.x) / pixels.0, (y - middle.y) / pixels.1);
                let p = scene.sample((0.5 - d.x * 0.4) * scene.width as f32, (0.5 + d.y * 0.4) * scene.height as f32);
                (V3 { x: p[0], y: p[1], z: p[2] } * 9.0, 0.16 * smoothstep(1.0, 0.3, d.length()))
            });
        }
        // The lid throws its shadow on the ball and the iris.
        let lowered = pen.path(eye.opening).map(|p| p + v2(0.0, size.y * 0.42 * unit));
        let lid = ball.clone().outside(&pen.canvas.mask(&lowered));
        pen.canvas.multiply(&lid, tone.ball_shade.lerp(V3::splat(0.6), 0.4), 0.8);
        // A window of sky in the upper part of the lens, on the side of the light. Both eyes show it on the same side.
        let sky = disc(pen, v2(0.36 * side, -0.36), v2(0.42, 0.34));
        pen.canvas.fill(&sky, tone.glint, 0.95);
        let drop = disc(pen, v2(-0.42 * side, 0.46), v2(0.15, 0.13));
        pen.canvas.fill(&drop, tone.glint, 0.8);
    }
    for fold in eye.folds {
        pen.ink(fold.course, fold.nib, tone.crease);
    }
    for line in eye.lines {
        pen.ink(line.course, line.nib, tone.lash.lerp(tone.lash_soft, 0.25));
    }
    for lash in eye.lashes {
        pen.fill(lash, tone.lash);
    }
}

/// The two edges of a lock that swells behind its root and ends in a point.
fn blade(course: &str, width: f32) -> [Vec<V2>; 2] {
    let spine = curve(course);
    let last = spine.len() - 1;
    let edge = |side: f32| {
        (0..=last)
            .map(|i| {
                let t = i as f32 / last as f32;
                let along = (spine[(i + 1).min(last)] - spine[i.saturating_sub(1)]).normalized();
                let swell = lerp(0.55, 1.0, smoothstep(0.0, 0.35, t)) * (1.0 - t.powf(2.2)).powf(0.9);
                spine[i] + along.perpendicular() * (side * 0.5 * width * swell)
            })
            .collect()
    };
    [edge(-1.0), edge(1.0)]
}

fn draw_lock(pen: &mut Pen, visage: &Visage, lock: &Lock) {
    let tone = &visage.hair_tone;
    let (ground, other) = tones(visage.shaded, tone.tip, tone.shade);
    let blades: Vec<[Vec<V2>; 2]> = lock.blades.iter().map(|(course, width)| blade(course, *width)).collect();
    let mut area = pen.mask(lock.shape);
    for [left, right] in &blades {
        area = area.joined(&pen.mask_of(Path::polygon(left.iter().chain(right.iter().rev()).copied().collect())));
    }
    let width = 2.0 * pen.unit() * pen.weight;
    // The line lies below the colour, so that it only shows around the whole mass.
    let line = area.softened(width * 0.8).scaled(5.0);
    pen.canvas.fill(&line, tone.line, 1.0);
    pen.canvas.fill(&area, ground, 1.0);
    for shape in lock.other {
        pen.fill_inside(shape, other, &area);
    }
    for shape in lock.deeps {
        pen.fill_inside(shape, tone.shade.lerp(tone.line, if visage.shaded { 0.45 } else { 0.25 }), &area);
    }
    for shape in lock.shines {
        pen.fill_inside(shape, tone.shine.lerp(ground, 0.45), &area);
    }
    for [left, right] in &blades {
        // Each lock shows a little of its own edge near the tip. The rest belongs to the mass.
        for (edge, from) in [(left, 0.55), (right, 0.72)] {
            let start = (edge.len() as f32 * from) as usize;
            let course: Vec<V2> = edge[start..].iter().map(|p| pen.put(*p)).collect();
            let mask = pen.canvas.mask(&stroke(&course, Nib::new(1.5 * pen.unit() * pen.weight, 0.7, 0.0))).inside(&area);
            pen.canvas.fill(&mask, tone.line, 0.9);
        }
    }
    for line in lock.lines {
        pen.ink_inside(line, Nib::new(1.5, 0.3, 0.3), tone.line, &area);
    }
}
