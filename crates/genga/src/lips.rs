//! The mouth: two lips with their own planes, the line between them, and what an open mouth shows.

use crate::canvas::Canvas;
use crate::figure::SkinTone;
use crate::hair::on_new_cel;
use crate::math::{V2, V3, lerp, saturate, smoothstep, v2};
use crate::pen::Pen;
use crate::raster::{Mask, Nib, Path, smooth_curve};

#[derive(Clone, Copy, Debug)]
pub struct Mouth {
    /// Height of the line between the lips.
    pub y: f32,
    pub half_width: f32,
    /// Fullness of the upper and the lower lip.
    pub lips: [f32; 2],
    /// How strongly the lips are coloured, 0..1.
    pub tint: f32,
    /// How deep the notch in the middle of the upper lip is, 0..1.
    pub bow: f32,
    /// How far the corners lie above the middle at rest, in drawing units.
    pub corners: f32,
}

/// What the mouth does.
#[derive(Clone, Copy, Debug)]
pub struct Speech {
    /// 0 is closed, 1 is an open vowel.
    pub open: f32,
    /// How far the left and the right corner of the picture smile, or sink if negative.
    pub smile: [f32; 2],
    /// How much higher the right corner lies than the left one, in drawing units.
    pub tilt: f32,
}

/// The courses of a mouth. All of them run from the left corner at -1 to the right corner at 1.
struct Course {
    mouth: Mouth,
    half: f32,
    corners: [f32; 2],
    joy: f32,
    round: f32,
    /// How far the lower lip sinks.
    drop: f32,
}

impl Course {
    fn new(mouth: &Mouth, speech: &Speech) -> Course {
        let smile = 0.5 * (speech.smile[0] + speech.smile[1]);
        let joy = smile.max(0.0);
        // Without a smile or anger the open mouth becomes round: narrower, with an arched upper lip.
        let round = speech.open * (1.0 - joy) * smoothstep(-0.35, 0.0, smile);
        let drop = speech.open * lerp(24.0, 22.0, joy);
        let corner = |side: usize| mouth.y - mouth.corners - speech.smile[side] * 6.5 + drop * (0.10 + 0.25 * round) + (0.5 - side as f32) * speech.tilt;
        let corners = [corner(0), corner(1)];
        Course { mouth: *mouth, half: mouth.half_width * (1.0 + 0.22 * joy - 0.10 * speech.open - 0.20 * round), corners, joy, round, drop }
    }

    fn at(&self, x: f32, y: f32) -> V2 {
        v2(self.half * x, y)
    }

    /// The height of the corners, carried toward the middle.
    fn base(&self, x: f32) -> f32 {
        let corner = self.corners[(x > 0.0) as usize];
        lerp(self.mouth.y, corner, x.abs().powf(lerp(2.4, 1.7, self.joy)))
    }

    /// The bend of the line between the lips. The middle hangs a little, and beside it the line swings up.
    fn bend(&self, x: f32) -> f32 {
        let calm = 1.0 - 0.7 * saturate(self.drop / 14.0);
        let hanging = 1.9 * (-(x / 0.17).powi(2)).exp();
        let swing = 1.1 * (1.0 - 0.6 * self.joy) * (-((x.abs() - 0.42) / 0.20).powi(2)).exp();
        calm * (hanging - swing)
    }

    /// The lower edge of the upper lip.
    fn upper(&self, x: f32) -> f32 {
        self.base(x) + self.bend(x) + 1.4 * self.joy * (1.0 - x * x) - 4.5 * self.round * (1.0 - x * x)
    }

    /// How far the lower lip has left the upper one, 0..1.
    fn parted(&self, x: f32) -> f32 {
        let bowl = (1.0 - x.abs().powf(lerp(2.4, 2.9, self.round))).max(0.0).powf(0.62);
        bowl * saturate(self.drop * 0.5)
    }

    /// The upper edge of the lower lip.
    fn lower(&self, x: f32) -> f32 {
        lerp(self.upper(x), self.base(x) + self.drop, self.parted(x))
    }

    fn top(&self, x: f32) -> f32 {
        let side = 1.0 - smoothstep(0.24, 1.0, x.abs()).powf(0.85);
        let notch = 0.42 * self.mouth.bow * (-(x / 0.13).powi(2)).exp();
        // Open and laughing mouths stretch the lips.
        self.upper(x) - self.mouth.lips[0] * (side - notch) * (1.0 - 0.18 * self.joy) * lerp(1.0, 0.82, saturate(self.drop / 24.0))
    }

    fn bottom(&self, x: f32) -> f32 {
        let full = (1.0 - (x.abs() / 0.92).min(1.0).powf(2.3)).powf(0.60);
        // The lower edge is one round course, although the line above it bends. The open jaw stretches the lip thinner.
        self.lower(x) - self.bend(x) * (1.0 - self.parted(x)) * full + self.mouth.lips[1] * full * (1.0 - 0.12 * self.joy) * lerp(1.0, 0.68, saturate(self.drop / 24.0))
    }

    /// The area between two courses.
    fn between(&self, from: f32, to: f32, above: impl Fn(f32) -> f32, below: impl Fn(f32) -> f32) -> Path {
        let line = |course: &dyn Fn(f32) -> f32| -> Vec<V2> {
            (0..=48).map(|k| lerp(from, to, k as f32 / 48.0)).map(|x| self.at(x, course(x))).collect()
        };
        let (mut outline, mut back) = (line(&above), line(&below));
        back.reverse();
        outline.extend(back);
        Path::polygon(outline)
    }

    /// A pen line along a course whose thickness follows the hand.
    fn line(&self, from: f32, to: f32, course: impl Fn(f32) -> f32, width: impl Fn(f32) -> f32) -> Path {
        self.between(from, to, |x| course(x) - 0.5 * width(x), |x| course(x) + 0.5 * width(x))
    }
}

/// Draws the mouth on a cel of its own. `dark` is the shadow of the face, and `light` tells from which side the light
/// comes: -1 from the left of the picture, 1 from the right.
pub fn draw(pen: &Pen, mouth: &Mouth, speech: &Speech, tone: &SkinTone, dark: &Mask, light: f32) -> Canvas {
    let course = Course::new(mouth, speech);
    let [upper, lower] = mouth.lips;
    let tint = mouth.tint;
    let unit = pen.unit();
    let ink = pen.weight;
    let colour = |by: f32| tone.lip * by;
    let mut cel = on_new_cel(pen, |pen| {
        // The upper lip looks down, so it lies in shade even when it has no colour of its own.
        let top = pen.mask_of(course.between(-0.97, 0.97, |x| course.top(x), |x| course.upper(x)));
        pen.canvas.fill(&top.softened(0.25 * unit), tone.shade.lerp(colour(0.80), tint), lerp(0.55, 0.96, tint));
        let bottom = pen.mask_of(course.between(-0.90, 0.90, |x| course.lower(x), |x| course.bottom(x)));
        pen.canvas.fill(&bottom.softened(lerp(1.0, 0.35, tint) * unit), tone.lit.lerp(tone.lip, lerp(0.35, 1.0, tint)), lerp(0.40, 0.90, tint));
        // The lower lip rounds away from the light, and the upper lip throws a narrow shadow on it.
        let far = |x: f32| smoothstep(0.05, 0.85, -x * light);
        let turned = pen.mask_of(course.between(-0.90, 0.90, |x| lerp(course.bottom(x), course.lower(x), far(x)), |x| course.bottom(x))).inside(&bottom);
        pen.canvas.fill(&turned.softened(0.4 * unit), colour(0.72).lerp(tone.shade, 1.0 - tint), 0.55);
        if speech.open < 0.05 {
            let under = pen.mask_of(course.between(-0.82, 0.82, |x| course.lower(x), |x| course.lower(x) + 0.24 * lower * (1.0 - x * x)));
            pen.canvas.fill(&under, colour(0.62).lerp(tone.shade, 1.0 - tint), lerp(0.5, 0.8, tint));
        } else {
            draw_inside(pen, &course, tone, light);
        }

        // A wet light with a hard edge, broken by a fold of the lip.
        for (from, to) in [(-0.34, 0.02), (0.08, 0.20)] {
            let (from, to) = if light < 0.0 { (from, to) } else { (-to, -from) };
            let swell = |x: f32| (saturate((x - from) / (to - from)) * std::f32::consts::PI).sin().max(0.0).powf(0.6);
            let middle = |x: f32| lerp(course.lower(x), course.bottom(x), 0.46);
            let gleam = pen.mask_of(course.line(from, to, middle, |x| lower * 0.22 * swell(x)));
            pen.canvas.fill(&gleam, tone.lit.lerp(V3::splat(1.0), 0.7), 0.85 * tint);
        }
        // The edge of the bow catches the light.
        let edge = pen.mask_of(course.line(-0.34, 0.34, |x| course.top(x) - 0.8, |x| 1.1 * (1.0 - (x / 0.34).powi(2)))).softened(0.4 * unit);
        pen.canvas.fill(&edge, tone.lit.lerp(V3::splat(1.0), 0.5), 0.55 * tint * smoothstep(3.0, 6.0, upper));

        // The pen presses in the corners and under the middle of the upper lip.
        let pressed = |x: f32| (0.95 + 1.5 * smoothstep(0.62, 0.93, x.abs()) + 0.9 * (-(x / 0.20).powi(2)).exp()) * smoothstep(1.0, 0.93, x.abs());
        let open = 1.0 + 0.45 * speech.open;
        let line = pen.mask_of(course.line(-1.0, 1.0, |x| course.upper(x), |x| (pressed(x) * open * ink).max(0.05)));
        pen.canvas.fill(&line, tone.line, 1.0);
        if speech.open >= 0.05 {
            let line = pen.mask_of(course.line(-0.95, 0.95, |x| course.lower(x), |x| 1.5 * ink * (1.0 - x.abs().powi(3)).max(0.05)));
            pen.canvas.fill(&line, tone.line.lerp(tone.lip, 0.25), smoothstep(0.05, 0.2, speech.open));
        }
        // Only the middle of the lower edge is drawn. The sides melt into the skin.
        let under = pen.mask_of(course.line(-0.42, 0.42, |x| course.bottom(x) + 0.2, |x| 1.15 * ink * (1.0 - (x / 0.42).powi(2)).max(0.03)));
        pen.canvas.fill(&under, tone.line.lerp(tone.shade, 0.45), 0.85);
        let hollow = pen.mask_of(course.between(-0.52, 0.52, |x| course.bottom(x) + 1.8, |x| course.bottom(x) + 1.8 + (2.0 + 0.22 * lower) * (1.0 - (x / 0.52).powi(2)).max(0.0).powf(0.55)));
        pen.canvas.fill(&hollow.softened(0.35 * unit), tone.shade, 0.90);

        for (side, smile) in [(-1.0, speech.smile[0]), (1.0, speech.smile[1])] {
            draw_corner(pen, &course, tone, side, smile);
        }
    });
    let darker = tone.shade / tone.lit.max(V3::splat(1e-3));
    cel.multiply(dark, darker, 0.75);
    cel
}

/// Teeth, tongue and the dark behind them.
fn draw_inside(pen: &mut Pen, course: &Course, tone: &SkinTone, light: f32) {
    let unit = pen.unit();
    let Course { drop, joy, round, .. } = *course;
    let gap = pen.mask_of(course.between(-0.96, 0.96, |x| course.upper(x), |x| course.lower(x)));
    pen.canvas.fill(&gap, tone.lip * 0.16, 1.0);

    let back = |x: f32| lerp(course.lower(x), course.upper(x), lerp(0.42, 0.55, round) * (1.0 - (x / 0.74).powi(2)).max(0.0).powf(0.5));
    let tongue = pen.mask_of(course.between(-0.74, 0.74, back, |x| course.lower(x) + 2.0)).inside(&gap);
    pen.canvas.fill(&tongue, tone.lip.lerp(tone.lit, 0.12), 0.90 * smoothstep(5.0, 12.0, drop));
    let shade = pen.mask_of(course.between(-0.74, 0.74, back, |x| back(x) + drop * 0.14)).softened(0.8 * unit).inside(&tongue);
    pen.canvas.fill(&shade, tone.lip * 0.45, 0.8 * smoothstep(5.0, 12.0, drop));

    // The upper teeth form one shape. Single teeth would look like a skull.
    let white = tone.lit.lerp(V3::splat(1.0), 0.80) * 0.95;
    let reach = lerp(0.70, 0.90, joy);
    let long = (2.4 + drop * lerp(0.10, 0.24, joy)).min(drop * 0.55);
    let edge = |x: f32| course.upper(x) + long * (1.0 - (x.abs() / reach).min(1.0).powf(3.5));
    let teeth = pen.mask_of(course.between(-reach, reach, |x| course.upper(x), edge)).inside(&gap);
    pen.canvas.fill(&teeth, white, 1.0);
    let cover = pen.mask_of(course.between(-reach, reach, |x| course.upper(x), |x| course.upper(x) + long * lerp(0.28, 0.75, smoothstep(0.2, 0.9, -x * light)))).inside(&teeth);
    pen.canvas.fill(&cover, white * V3::splat(0.70).lerp(tone.shade, 0.25), 0.8);
    // The lower teeth show only when the mouth is wide open without being round.
    let low = smoothstep(14.0, 22.0, drop) * (1.0 - round);
    if low > 0.0 {
        let edge = |x: f32| course.lower(x) - 2.6 * low * (1.0 - (x / 0.52).powi(2)).max(0.0).powf(0.4);
        let teeth = pen.mask_of(course.between(-0.52, 0.52, edge, |x| course.lower(x))).inside(&gap);
        pen.canvas.fill(&teeth, white * 0.62, 1.0);
    }
}

/// The small dent at the end of the mouth, and the fold that a smile or a frown draws beside it.
fn draw_corner(pen: &mut Pen, course: &Course, tone: &SkinTone, side: f32, smile: f32) {
    let corner = course.at(side, course.base(side));
    let unit = pen.unit();
    let dent = pen.mask_of(Path::ellipse(corner + v2(side * 1.0, 0.8), 2.6, 1.7)).softened(1.0 * unit);
    pen.canvas.fill(&dent, tone.shade, 0.40);
    let soft = tone.line.lerp(tone.shade, 0.35);
    let joy = smoothstep(0.15, 0.7, smile);
    if joy > 0.0 {
        let fold = [corner + v2(side * 1.0, -2.8 * joy), corner + v2(side * 2.3, -0.5), corner + v2(side * 1.9, 2.4 * joy)];
        pen.ink_points(&smooth_curve(&fold), Nib::tapered(1.25 * joy), tone.line.lerp(tone.shade, 0.55));
    }
    let grief = smoothstep(0.15, 0.6, -smile);
    if grief > 0.0 {
        let fold = [corner + v2(side * 0.6, 0.6), corner + v2(side * 2.6, 3.0), corner + v2(side * 3.2, 6.2)];
        pen.ink_points(&smooth_curve(&fold), Nib::new(1.4 * grief, 0.1, 0.7), soft);
    }
}
