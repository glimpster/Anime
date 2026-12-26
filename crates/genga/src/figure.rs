//! Draws a person: forms give the volume, ink and flat colour give the picture.

use crate::brush::{brow, stitches};
use crate::canvas::Canvas;
use crate::eye::{self, EyeShape, EyeTone, Glance};
use crate::form::{Form, Relief, Stance};
use crate::groom::{Tuft, dimmed, groom};
use crate::hair::{Gloss, HairLook, HairTone, Wind, on_new_cel};
use crate::math::{V2, V3, keys, lerp, smoothstep, v2, v3};
use crate::pen::Pen;
use crate::raster::{Mask, Nib, Path, curve, shape, stroke};
use crate::sculpt::{Open, Plan, Sculpt, Shell};

/// Everything that makes a person look like this person.
#[derive(Clone, Copy)]
pub struct Person {
    pub head: Plan,
    pub neck: Plan,
    /// Middle of the right eye. The left one mirrors it. The shape is drawn around the middle, outer corner to the right.
    pub eye_at: V2,
    pub eye: EyeShape,
    pub eye_size: f32,
    pub eye_tone: EyeTone,
    /// From the nose outward, measured from the middle of the eye.
    pub brow: &'static str,
    pub brow_width: f32,
    pub brow_color: V3,
    pub mouth: Mouth,
    pub skin: SkinTone,
    /// Lines of age and character on the front chart of the face.
    pub marks: &'static [&'static str],
    pub hair: &'static [Tuft],
    pub hair_tone: HairTone,
    pub gloss: Gloss,
    /// How much of the eyes and brows shows through the hair in front of them, 0..1.
    pub sheer: f32,
    /// Lower edge of the scalp as "angle,height" from the front to the back.
    pub hairline: &'static [(f32, f32)],
    pub glasses: Option<Glasses>,
    pub chest: Plan,
    pub outfit: Outfit,
}

#[derive(Clone, Copy, Debug)]
pub struct Glasses {
    /// Half the size of a lens.
    pub size: V2,
    /// 2 is round, higher values are more square.
    pub square: f32,
    pub thickness: f32,
    pub color: V3,
}

/// Clothes. All shapes are drawn on the front chart of the chest.
#[derive(Clone, Copy)]
pub struct Outfit {
    /// The innermost garment covers the whole chest.
    pub base: Cloth,
    /// A tube of cloth around the neck.
    pub collar: Option<Collar>,
    /// From the inside to the outside.
    pub panels: &'static [Panel],
    /// Folds of the base garment.
    pub folds: &'static [&'static str],
}

#[derive(Clone, Copy, Debug)]
pub struct Collar {
    pub plan: Plan,
    pub cloth: Cloth,
    /// The gap between the two sides on the front chart. Empty for a closed tube.
    pub opening: &'static str,
    pub seams: &'static [&'static str],
}

#[derive(Clone, Copy, Debug)]
pub struct Cloth {
    pub lit: V3,
    pub shade: V3,
    pub deep: V3,
    pub line: V3,
    /// Number of knitted ribs around a collar, or 0.
    pub ribs: usize,
}

/// A piece of cloth that lies on the chest, such as one side of a coat, a lapel or a tie.
#[derive(Clone, Copy, Debug)]
pub struct Panel {
    pub cloth: Cloth,
    pub shape: &'static str,
    /// How far the piece stands off the chest.
    pub rise: f32,
    /// Shadows of folds.
    pub folds: &'static [&'static str],
    pub lines: &'static [&'static str],
    pub seams: &'static [&'static str],
    /// The same piece also lies on the other side.
    pub mirrored: bool,
    /// Lies over the collar.
    pub outer: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Mouth {
    pub y: f32,
    pub half_width: f32,
    /// Fullness of the upper and the lower lip.
    pub lips: [f32; 2],
    /// How strongly the lips are coloured, 0..1.
    pub tint: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct SkinTone {
    pub lit: V3,
    /// Lit skin that turns away from the light.
    pub turned: V3,
    pub shade: V3,
    pub deep: V3,
    /// Border between light and shadow, where the light shines through the skin.
    pub edge: V3,
    pub line: V3,
    pub blush: V3,
    pub lip: V3,
}

impl SkinTone {
    /// All tones of a skin colour with the colour of its shadows.
    pub const fn of(lit: V3, shade: V3, line: V3) -> SkinTone {
        const fn mix(a: V3, b: V3, t: f32) -> V3 {
            v3(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t, a.z + (b.z - a.z) * t)
        }
        SkinTone {
            lit,
            turned: mix(lit, shade, 0.38),
            shade,
            deep: v3(shade.x * 0.58, shade.y * 0.52, shade.z * 0.80),
            edge: v3(lit.x * 0.92, lit.y * 0.48, lit.z * 0.42),
            line,
            blush: v3(lit.x * 0.92, lit.y * 0.26, lit.z * 0.28),
            lip: v3(lit.x * 0.68, lit.y * 0.22, lit.z * 0.26),
        }
    }
}

/// What the person does at one moment.
#[derive(Clone, Copy)]
pub struct Acting<'a> {
    pub head: Stance,
    pub chest: Stance,
    /// 0 is closed, 1 is the normal gaze.
    pub open: f32,
    pub gaze: V2,
    /// 0 is closed, 1 is an open vowel.
    pub mouth: f32,
    /// -1 is a frown, 1 a smile.
    pub smile: f32,
    /// How far the brows are drawn together and how far they are raised, -1..1.
    pub brows: V2,
    pub wind: Wind,
    pub scene: Option<&'a Canvas>,
}

#[derive(Clone, Copy, Debug)]
pub struct Light {
    /// Points from the person to the light.
    pub toward: V3,
    /// How far the light reaches around the form. 0 stops where it touches, higher values shade more.
    pub border: f32,
    /// Colour of what the light reaches and of what lies in shadow, as factors.
    pub key: V3,
    pub ambient: V3,
    /// What mirrors in shining hair, usually the sky, as a factor.
    pub sky: V3,
    /// Lights from behind that draw a bright edge: direction in the picture, width in drawing units, colour.
    pub rims: [Option<Rim>; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct Rim {
    pub toward: V2,
    pub width: f32,
    pub color: V3,
}

impl Light {
    /// Plain daylight, to judge a drawing.
    pub const STUDIO: Light =
        Light { toward: v3(-0.50, -0.44, 0.74), border: 0.12, key: V3::splat(1.0), ambient: V3::splat(1.0), sky: V3::splat(1.0), rims: [None, None] };

    fn on_skin(&self, tone: &SkinTone) -> SkinTone {
        SkinTone {
            lit: tone.lit * self.key,
            turned: tone.turned * self.key.lerp(self.ambient, 0.3),
            shade: tone.shade * self.ambient,
            deep: tone.deep * self.ambient,
            edge: tone.edge * self.key.lerp(self.ambient, 0.35),
            line: tone.line * self.ambient,
            blush: tone.blush * self.key,
            lip: tone.lip * self.key.lerp(self.ambient, 0.4),
        }
    }

    fn on_hair(&self, tone: &HairTone) -> HairTone {
        let between = self.key.lerp(self.ambient, 0.4);
        HairTone {
            root: tone.root * between,
            tip: tone.tip * self.key,
            shade: tone.shade * self.ambient,
            strand: tone.strand * self.ambient,
            shine: tone.shine * self.sky,
            line: tone.line * self.ambient,
        }
    }

    fn on_cloth(&self, cloth: &Cloth) -> Cloth {
        Cloth { lit: cloth.lit * self.key, shade: cloth.shade * self.ambient, deep: cloth.deep * self.ambient, line: cloth.line * self.ambient, ..*cloth }
    }

    fn on_eye(&self, tone: &EyeTone) -> EyeTone {
        let between = self.key.lerp(self.ambient, 0.35);
        EyeTone {
            ball: tone.ball * between,
            ball_shade: tone.ball_shade * self.ambient,
            iris_top: tone.iris_top * between,
            iris: tone.iris * between,
            iris_low: tone.iris_low * between,
            ring: tone.ring * self.ambient,
            pupil: tone.pupil * self.ambient,
            glint: tone.glint,
            glow: tone.glow * self.key,
            lash: tone.lash * self.ambient,
            lash_soft: tone.lash_soft * self.ambient,
            crease: tone.crease * self.ambient,
        }
    }
}

/// Where the head turns on the neck.
pub const NAPE: V3 = v3(0.0, 90.0, -60.0);

/// Where the chest turns.
pub const SPINE: V3 = v3(0.0, 420.0, -90.0);

const HEAD: u8 = 0;
const NECK: u8 = 1;
const CHEST: u8 = 2;
const COLLAR: u8 = 3;

/// Draws the person on a cel of its own, lights its edges and lays it on the canvas.
pub fn draw(pen: &mut Pen, person: &Person, acting: &Acting, light: &Light) {
    let unit = pen.unit();
    let mut cel = on_new_cel(pen, |pen| draw_unlit(pen, person, acting, light));
    for rim in light.rims.iter().flatten() {
        let toward = rim.toward.normalized();
        let wide = cel.rim(toward * (rim.width * 5.0 * unit)).softened(rim.width * 2.4 * unit);
        cel.glow(&wide, rim.color, 0.20);
        let edge = cel.rim(toward * (rim.width * unit)).softened(0.5 * unit);
        cel.glow(&edge, rim.color, 1.0);
    }
    pen.canvas.over(&cel, 1.0);
}

fn draw_unlit(pen: &mut Pen, person: &Person, acting: &Acting, light: &Light) {
    let person = &Person {
        skin: light.on_skin(&person.skin),
        hair_tone: light.on_hair(&person.hair_tone),
        eye_tone: light.on_eye(&person.eye_tone),
        brow_color: person.brow_color * light.ambient,
        outfit: Outfit {
            base: light.on_cloth(&person.outfit.base),
            collar: person.outfit.collar.map(|collar| Collar { cloth: light.on_cloth(&collar.cloth), ..collar }),
            ..person.outfit
        },
        ..*person
    };
    let unit = pen.unit();
    let head = Sculpt::new(&person.head);
    let neck = Sculpt::new(&person.neck);
    let stance = acting.head;
    let toward = light.toward.normalized();
    let hair = groom(person.hair, &head, &stance, &acting.wind, toward);
    let look = HairLook {
        tone: person.hair_tone,
        gloss: person.gloss,
        light: v2(toward.x, toward.y),
        shine: &|_| 0.0,
        strands: if person.gloss == Gloss::Ring { 0.13 } else { 0.028 },
        line_width: 1.3,
        shade: 0.5,
        seed: 7,
    };

    // The volume of the hairstyle closes the gaps between the locks.
    let mut volume = Relief::new(pen.canvas.width, pen.canvas.height, pen.place);
    volume.add(HEAD, &Shell { head: &head, gaps: [40.0, 22.0] }, &stance);
    let covered = |lower: f32| {
        volume.mask(|spot| (head.level(spot.height) < keys(person.hairline, spot.around.to_degrees().abs()) + lower) as u8 as f32)
    };
    let (scalp, volume) = (covered(0.0), covered(-30.0));

    let back = on_new_cel(pen, |pen| {
        pen.canvas.fill(&volume, dimmed(&person.hair_tone, 0.0).root, 1.0);
        hair.draw(pen, &look, true);
    });
    pen.canvas.over(&back, 1.0);

    let chest = Sculpt::new(&person.chest);
    let mix = |a: f32, b: f32| lerp(b, a, 0.45);
    let between = Stance {
        turn: mix(stance.turn, acting.chest.turn),
        nod: mix(stance.nod, acting.chest.nod),
        tilt: mix(stance.tilt, acting.chest.tilt),
        pivot: v3(0.0, 330.0, -90.0),
    };
    let mut relief = Relief::new(pen.canvas.width, pen.canvas.height, pen.place);
    relief.add(HEAD, &head, &stance);
    relief.add(NECK, &neck, &between);
    relief.add(CHEST, &chest, &acting.chest);
    let collar = person.outfit.collar.map(|collar| (Sculpt::new(&collar.plan), collar));
    if let Some((form, collar)) = &collar {
        let gap = if collar.opening.is_empty() { Path::polygon(Vec::new()) } else { shape(collar.opening) };
        relief.add(COLLAR, &Open { form, gap }, &between);
    }
    let dark = relief.above(|spot| light.border - spot.normal.dot(toward)).joined(&relief.cast(toward, 170.0));
    let dark = dark.calmed(&relief.mask(|_| 1.0), 1.5 * unit);

    for side in [-1.0, 1.0] {
        if stance.turn * side < 0.35 {
            draw_ear(pen, person, &head, &stance, side, toward);
        }
    }
    draw_skin(pen, person, &relief, &dark, toward, NECK);
    draw_base(pen, &person.outfit, &chest, &acting.chest, &relief, &dark, toward);
    draw_panels(pen, person.outfit.panels.iter().filter(|panel| !panel.outer), light, &chest, &acting.chest, &relief, &dark);
    if let Some((form, collar)) = &collar {
        draw_collar(pen, form, collar, &between, &relief, &dark, toward);
    }
    draw_panels(pen, person.outfit.panels.iter().filter(|panel| panel.outer), light, &chest, &acting.chest, &relief, &dark);
    draw_skin(pen, person, &relief, &dark, toward, HEAD);
    for side in [-1.0, 1.0] {
        if stance.turn * side >= 0.35 {
            draw_ear(pen, person, &head, &stance, side, toward);
        }
    }
    let skin = relief.part(HEAD);
    let eyes = draw_face(pen, person, acting, &head, &relief, &skin, &dark);

    let mut front_eyes = Vec::new();
    let front = on_new_cel(pen, |pen| {
        pen.canvas.fill(&scalp, dimmed(&person.hair_tone, 0.85).root, 1.0);
        contour(pen, &scalp, 1.8, toward, person.hair_tone.line);
        hair.draw(pen, &look, false);
    });
    let fall = v2(-toward.x, -toward.y).normalized() * lerp(9.0, 17.0, 1.0 - toward.z.max(0.0));
    let shadow = front.cast((fall + v2(0.0, 4.0)) * unit).calmed(&skin, 0.5 * unit);
    let darker = person.skin.shade / person.skin.lit.max(V3::splat(1e-3));
    pen.canvas.multiply(&shadow, darker, 0.9);
    // Wet eyes stay brighter than the skin around them, also in the shadow of the hair.
    for mut eye in eyes {
        eye.multiply(&shadow, darker, 0.3);
        pen.canvas.over(&eye, 1.0);
        eye.keep(&front.alpha());
        front_eyes.push(eye);
    }
    if let Some(glasses) = &person.glasses {
        let cel = on_new_cel(pen, |pen| draw_glasses(pen, glasses, person.eye_at, &head, &stance));
        let shadow = cel.cast((fall * 0.7 + v2(0.0, 3.0)) * unit).inside(&skin);
        pen.canvas.multiply(&shadow, darker, 0.7);
        pen.canvas.over(&cel, 1.0);
    }
    pen.canvas.over(&front, 1.0);
    for eye in front_eyes {
        pen.canvas.over(&eye, person.sheer);
    }
}

fn draw_skin(pen: &mut Pen, person: &Person, relief: &Relief, dark: &Mask, toward: V3, part: u8) {
    let tone = &person.skin;
    let unit = pen.unit();
    let skin = relief.part(part);
    pen.canvas.fill(&skin, tone.lit, 1.0);
    let turned = relief.mask(|spot| if spot.part == part { smoothstep(0.75, 0.2, spot.normal.z) } else { 0.0 });
    pen.canvas.fill(&turned.softened(3.0 * unit).inside(&skin), tone.turned, 0.6);
    let dark = dark.clone().inside(&skin);
    pen.canvas.fill(&dark.softened(2.4 * unit).inside(&skin), tone.edge, 0.7);
    pen.canvas.fill(&dark, tone.shade, 1.0);
    // Shadows grow deeper where the skin turns away from the light, and on the neck close to the chin.
    let deep = relief.mask(|spot| {
        let away = smoothstep(-0.10, -0.75, spot.normal.dot(toward));
        let covered = if part == NECK { smoothstep(0.55, 0.25, spot.height) } else { 0.0 };
        if spot.part == part { away.max(covered) } else { 0.0 }
    });
    pen.canvas.fill(&deep.inside(&dark), tone.deep, 0.8);
    contour(pen, &skin, 2.2, toward, tone.line);
}

/// Inks the outline of an area. The line swells where the form turns away from the light, as if drawn with a pen.
fn contour(pen: &mut Pen, area: &Mask, width: f32, toward: V3, color: V3) {
    let width = width * pen.unit() * pen.weight;
    let from_light = (v2(0.0, 0.55) - v2(toward.x, toward.y)).normalized();
    for line in area.outlines() {
        let count = line.len();
        if count < 8 {
            continue;
        }
        let turn: f32 = (0..count).map(|i| line[i].x * line[(i + 1) % count].y - line[(i + 1) % count].x * line[i].y).sum();
        let normal = |i: usize| {
            let reach = 4.min(count / 3);
            (line[(i + reach) % count] - line[(i + count - reach) % count]).normalized().perpendicular() * -turn.signum()
        };
        let edge = |side: f32| -> Vec<V2> {
            (0..count)
                .map(|i| {
                    let out = normal(i);
                    line[i] + out * (side * 0.5 * width * lerp(0.55, 1.35, smoothstep(-0.8, 0.9, out.dot(from_light))))
                })
                .collect()
        };
        let (outer, mut inner) = (edge(1.0), edge(-1.0));
        inner.reverse();
        pen.canvas.fill_path(&Path { contours: vec![outer, inner] }, color, 1.0);
    }
}

/// Fills a piece of cloth and its shadow.
fn lay_cloth(pen: &mut Pen, cloth: &Cloth, area: &Mask, dark: &Mask) {
    let unit = pen.unit();
    pen.canvas.fill(area, cloth.lit, 1.0);
    let dark = dark.clone().inside(area);
    pen.canvas.fill(&dark, cloth.shade, 1.0);
    let deep = dark.softened(20.0 * unit).inside(&dark);
    pen.canvas.fill_with(&dark, |x, y| (cloth.deep, 0.7 * smoothstep(0.6, 1.0, deep.at(x as i32, y as i32))));
}

fn draw_base(pen: &mut Pen, outfit: &Outfit, chest: &Sculpt, stance: &Stance, relief: &Relief, dark: &Mask, toward: V3) {
    let body = relief.part(CHEST);
    lay_cloth(pen, &outfit.base, &body, dark);
    let chart = chest.chart(stance);
    {
        let mut pen = pen.with_bend(&chart);
        for fold in outfit.folds {
            pen.fill_inside(fold, outfit.base.shade, &body);
        }
    }
    contour(pen, &body, 2.3, toward, outfit.base.line);
}

fn draw_panels<'a>(
    pen: &mut Pen,
    panels: impl Iterator<Item = &'a Panel>,
    light: &Light,
    chest: &Sculpt,
    stance: &Stance,
    relief: &Relief,
    dark: &Mask,
) {
    let unit = pen.unit();
    let body = relief.part(CHEST).joined(&relief.part(COLLAR));
    for panel in panels {
        let panel = &Panel { cloth: light.on_cloth(&panel.cloth), ..*panel };
        let sides: &[f32] = if panel.mirrored { &[-1.0, 1.0] } else { &[1.0] };
        for side in sides {
            let raised = |p: V2| stance.see(chest.face(v2(p.x * side, p.y)) + v3(0.0, 0.0, panel.rise));
            let mut cel = on_new_cel(pen, |pen| {
                let mut pen = pen.with_bend(&raised);
                let area = pen.mask(panel.shape);
                lay_cloth(&mut pen, &panel.cloth, &area, dark);
                for fold in panel.folds {
                    pen.fill_inside(fold, panel.cloth.shade, &area);
                }
                for line in panel.lines {
                    pen.ink(line, Nib::new(1.9, 0.2, 0.3), panel.cloth.line);
                }
                for seam in panel.seams {
                    stitches(&mut pen, seam, panel.cloth.deep);
                }
                let closed: Vec<V2> = pen.path(panel.shape).contours.concat();
                let closed: Vec<V2> = closed.iter().chain(closed.first()).copied().collect();
                pen.canvas.ink(&closed, Nib::even(2.4 * unit * pen.weight), panel.cloth.line, 1.0);
            });
            cel.cut(&relief.mask(|spot| (spot.part == HEAD) as u8 as f32));
            let shadow = cel.cast(v2(4.0, 7.0) * (unit * (panel.rise / 8.0).min(1.6))).softened(1.0 * unit).inside(&body);
            pen.canvas.multiply(&shadow, V3::splat(0.55), 0.7);
            pen.canvas.over(&cel, 1.0);
        }
    }
}

fn draw_collar(pen: &mut Pen, form: &Sculpt, collar: &Collar, stance: &Stance, relief: &Relief, dark: &Mask, toward: V3) {
    let unit = pen.unit();
    let area = relief.part(COLLAR);
    let cloth = &collar.cloth;
    // The collar stands off the clothes below it.
    let shadow = area.shifted(v2(3.0, 9.0) * unit).softened(1.2 * unit).inside(&relief.part(CHEST));
    pen.canvas.multiply(&shadow, V3::splat(0.5), 0.6);
    lay_cloth(pen, cloth, &area, dark);
    for i in 0..cloth.ribs {
        let angle = (i as f32 + 0.5) / cloth.ribs as f32 * std::f32::consts::TAU - std::f32::consts::PI;
        let rib: Vec<V2> = (0..=16)
            .map(|k| form.surface(angle, lerp(0.22, 0.80, k as f32 / 16.0)))
            .filter(|p| stance.rotate(v3(angle.sin(), 0.0, angle.cos())).z > 0.05 && p.y.is_finite())
            .map(|p| pen.place.apply(stance.see(p)))
            .collect();
        let mask = pen.canvas.mask(&stroke(&rib, Nib::tapered(1.7 * unit * pen.weight))).inside(&area);
        pen.canvas.fill(&mask, cloth.deep, 0.9);
    }
    {
        let chart = form.chart(stance);
        for side in [-1.0, 1.0] {
            let half = |p: V2| chart(v2(p.x * side, p.y));
            for seam in collar.seams {
                stitches(&mut pen.with_bend(&half), seam, cloth.deep);
            }
        }
    }
    contour(pen, &area, 2.2, toward, cloth.line);
}

fn draw_ear(pen: &mut Pen, person: &Person, head: &Sculpt, stance: &Stance, side: f32, toward: V3) {
    let (root, _) = head.around(side * 1.72, 8.0, -4.0, 0.62);
    let along = v3(side * 0.50, 0.0, -0.86);
    let place = |p: V2| stance.see(root + along * p.x + v3(0.0, p.y - 8.0, 0.0));
    let normal = stance.rotate(v3(side * 0.86, 0.0, 0.50));
    let tone = &person.skin;
    let lit = normal.dot(toward) > 0.15;
    let mut pen = pen.with_bend(&place);
    let ear = pen.fill("-6,-8! 4,-30 24,-42 44,-32 50,-6 42,24 28,48 12,60 -2,50 -8,30", if lit { tone.lit } else { tone.shade });
    pen.fill_inside("6,-6 18,-26 34,-24 38,-4 32,16 22,30 14,44 6,30", if lit { tone.shade } else { tone.deep }, &ear);
    pen.ink("-2,-16 6,-32 24,-42 44,-32 50,-6 42,24 28,48 12,60 0,52", Nib::new(2.3, 0.1, 0.3), tone.line);
    pen.ink("6,-10 18,-28 34,-24 40,-4 32,20", Nib::tapered(1.7), tone.line);
}

/// Draws nose and mouth, and gives back one cel for each eye with its brow.
fn draw_face(pen: &mut Pen, person: &Person, acting: &Acting, head: &Sculpt, relief: &Relief, skin: &Mask, dark: &Mask) -> Vec<Canvas> {
    let stance = &acting.head;
    let tone = &person.skin;
    let unit = pen.unit();
    let chart = head.chart(stance);
    let faces_us = |p: V2| stance.rotate((head.face(p) - v3(0.0, p.y, -60.0)).normalized()).z > 0.16;

    pen.canvas.fill(&relief.folds(HEAD, 2.2 * pen.weight), tone.line, 1.0);
    {
        let mut pen = pen.with_bend(&chart);
        for mark in person.marks.iter().filter(|mark| curve(mark).iter().all(|p| faces_us(*p))) {
            pen.ink_inside(mark, Nib::tapered(1.6), tone.line.lerp(tone.shade, 0.45), skin);
        }
    }

    if faces_us(v2(0.0, person.mouth.y)) {
        draw_mouth(&mut pen.with_bend(&chart), person, acting);
        let mut pen = pen.with_bend(&chart);
        if let Some(nose) = &person.head.nose {
            let (tip, base, wide) = (nose.tip, nose.base, nose.width[1]);
            for side in [-1.0, 1.0] {
                if side * stance.turn < -0.12 {
                    continue;
                }
                let nostril = format!("{},{} {},{} {},{}", side * wide * 0.28, base - 3.0, side * wide * 0.62, base - 6.5, side * wide * 0.95, base - 3.0);
                pen.ink(&nostril, Nib::tapered(1.8), tone.line.lerp(tone.shade, 0.25));
            }
            // A turned soft nose shows no fold. A short line stands for its ridge.
            let far = -stance.turn.signum();
            let turned = smoothstep(0.15, 0.40, stance.turn.abs());
            if turned > 0.0 && nose.sweep > 1.5 {
                let ridge = format!("{},{} {},{} {},{}", far * wide * 0.42, tip - 14.0, far * wide * 0.60, tip - 6.0, far * wide * 0.50, tip + 2.0);
                pen.ink(&ridge, Nib::tapered(2.2 * turned), tone.line.lerp(tone.shade, 0.2));
            }
            let gleam = pen.mask_of(Path::ellipse(v2(-2.5, tip - 5.0), 2.6, 3.6)).softened(1.0 * unit);
            pen.canvas.fill(&gleam, V3::splat(1.0), 0.65);
        }
    }

    let mut eyes = Vec::new();
    for side in [-1.0, 1.0] {
        let at = v2(person.eye_at.x * side, person.eye_at.y);
        if !faces_us(at) {
            continue;
        }
        // An eye drawn fully around the curve of the face looks squeezed on the far side. Animators keep it flatter.
        let middle = chart(at);
        let across = (chart(at + v2(24.0, 0.0)) - chart(at - v2(24.0, 0.0))) * (1.0 / 48.0);
        // The far eye keeps more of its width than the form allows, and grows toward the nose, not over the edge.
        let shown = across.length().clamp(0.1, 1.0);
        let wider = shown.max(0.45).powf(-0.62);
        let middle = middle - across * (side * 30.0 * person.eye_size * (wider - 1.0) * smoothstep(0.95, 0.75, shown));
        let across = across * wider;
        let down = (chart(at + v2(0.0, 24.0)) - chart(at - v2(0.0, 24.0))) * (1.0 / 48.0);
        let local = |p: V2| {
            let p = p * person.eye_size;
            let round = chart(v2(at.x + p.x * side, at.y + p.y));
            round.lerp(middle + across * (p.x * side) + down * p.y, 0.85)
        };
        let mut cel = on_new_cel(pen, |pen| {
            let mut pen = pen.with_bend(&local);
            let blush = pen.mask_of(Path::ellipse(v2(8.0, 62.0), 36.0, 14.0)).softened(11.0 * unit).inside(skin).outside(dark);
            pen.canvas.fill(&blush, tone.blush, 0.22);
            let glance = Glance { open: acting.open, gaze: v2(acting.gaze.x * side, acting.gaze.y), scene: acting.scene, side };
            eye::draw(&mut pen, &person.eye, &person.eye_tone, glance);
            let Acting { brows, .. } = acting;
            let moved = |p: V2| local(p + v2(-6.0 * brows.x, 13.0 * brows.x) * smoothstep(20.0, -50.0, p.x) - v2(0.0, 10.0 * brows.y));
            let mut pen = pen.with_bend(&moved);
            brow(&mut pen, person.brow, person.brow_width, person.brow_color, 31);
        });
        // The ridge of the nose hides what lies behind it.
        cel.cut(&relief.mask(|spot| (spot.part == HEAD && spot.around * side < -0.01) as u8 as f32));
        eyes.push(cel);
    }
    eyes
}

fn draw_glasses(pen: &mut Pen, glasses: &Glasses, eye_at: V2, head: &Sculpt, stance: &Stance) {
    let unit = pen.unit();
    let front = head.face(v2(18.0, eye_at.y)).z + 16.0;
    // The frame curves around the face.
    let place = |p: V2| pen.place.apply(stance.see(v3(p.x, p.y, front - p.x * p.x * 0.0018)));
    let on_rim = |side: f32, angle: f32| {
        let (s, c) = angle.sin_cos();
        let round = |value: f32| value.signum() * value.abs().powf(2.0 / glasses.square);
        eye_at * v2(side, 1.0) + v2(round(c) * glasses.size.x * side, round(s) * glasses.size.y + 7.0)
    };
    let nib = Nib::even(glasses.thickness * unit);
    for side in [-1.0, 1.0] {
        let rim: Vec<V2> = (0..=72).map(|k| place(on_rim(side, k as f32 / 72.0 * std::f32::consts::TAU))).collect();
        let lens = pen.canvas.mask(&Path::polygon(rim.clone()));
        pen.canvas.fill(&lens, V3::splat(1.0), 0.05);
        for (from, wide) in [(-0.35, 0.34), (0.16, 0.10)] {
            let slope = |x: f32, y: f32| place(v2(eye_at.x * side + (x + y * -0.45) * glasses.size.x, eye_at.y + 7.0 + y * glasses.size.y));
            let band = Path::polygon(vec![slope(from, -1.2), slope(from + wide, -1.2), slope(from + wide, 1.2), slope(from, 1.2)]);
            let band = pen.canvas.mask(&band).inside(&lens);
            pen.canvas.fill(&band, V3::splat(1.0), 0.13);
        }
        pen.canvas.ink(&rim, nib, glasses.color, 1.0);
        let hinge = on_rim(side, -0.35);
        if stance.rotate(v3(side, 0.0, 0.0)).z > 0.02 {
            let start = v3(hinge.x, hinge.y, front - hinge.x * hinge.x * 0.0018);
            let (end, _) = head.around(side * 1.72, -14.0, 5.0, 0.62);
            let arm = [start, start.lerp(end, 0.12) + v3(side * 6.0, 0.0, 0.0), end].map(|p| pen.place.apply(stance.see(p)));
            pen.canvas.ink(&arm, nib, glasses.color, 1.0);
        }
        let gleam: Vec<V2> = (0..=12).map(|k| place(on_rim(side, -2.3 + 0.9 * k as f32 / 12.0))).collect();
        pen.canvas.ink(&gleam, Nib::tapered(glasses.thickness * 0.4 * unit), V3::splat(0.9), 0.8);
    }
    let (left, right) = (on_rim(-1.0, std::f32::consts::PI * 1.08), on_rim(1.0, std::f32::consts::PI * 1.08));
    let bridge = crate::raster::smooth_curve(&[left, left.lerp(right, 0.5) - v2(0.0, 5.0), right]);
    let bridge: Vec<V2> = bridge.into_iter().map(place).collect();
    pen.canvas.ink(&bridge, nib, glasses.color, 1.0);
}

fn draw_mouth(pen: &mut Pen, person: &Person, acting: &Acting) {
    let tone = &person.skin;
    let Mouth { y, half_width: w, lips, .. } = person.mouth;
    let up = acting.smile * 8.0;
    let low = acting.mouth * 24.0;
    let corner = y - up;
    if acting.mouth > 0.02 {
        let inside = pen.fill(
            &format!("{},{corner}! {},{} 0,{} {},{} {w},{corner}! {},{} 0,{} {},{}", -w, -w * 0.5, y - 3.0, y - 2.0, w * 0.5, y - 3.0, w * 0.55, y + low * 0.85, y + low, -w * 0.55, y + low * 0.85),
            tone.deep * 0.45,
        );
        let teeth = format!("{},{} {},{} {},{} {},{}", -w * 0.8, y - 6.0, w * 0.8, y - 6.0, w * 0.6, y + 4.0 + low * 0.1, -w * 0.6, y + 4.0 + low * 0.1);
        pen.fill_inside(&teeth, V3::splat(0.92), &inside);
        let tongue = pen.mask_of(Path::ellipse(v2(0.0, y + low * 1.1), w * 0.55, low * 0.5)).inside(&inside);
        pen.canvas.fill(&tongue, tone.lip, 0.8);
        pen.ink(&format!("{},{corner} {},{} 0,{} {},{} {w},{corner}", -w, -w * 0.55, y + low * 0.85, y + low, w * 0.55, y + low * 0.85), Nib::tapered(2.0), tone.line);
    }
    let [upper, lower] = lips;
    let lip = pen.mask(&format!("{},{corner}! {},{} 0,{} {},{} {w},{corner}! 0,{}", -w, -w * 0.35, y - upper, y - upper * 0.7, w * 0.35, y - upper, y + 1.0));
    pen.canvas.fill(&lip.softened(0.6 * pen.unit()), tone.lip, 0.75 * person.mouth.tint);
    let under = pen.mask(&format!("{},{} 0,{} {},{} {},{} {},{}", -w * 0.8, y + low + 2.0, y + low + 3.0, w * 0.8, y + low + 2.0, w * 0.4, y + low + lower, -w * 0.4, y + low + lower));
    pen.canvas.fill(&under.softened(1.6 * pen.unit()), tone.lip, 0.55 * person.mouth.tint);
    let gleam = pen.mask_of(Path::ellipse(v2(-3.0, y + low + lower * 0.55), w * 0.22, 1.6)).softened(0.8 * pen.unit());
    pen.canvas.fill(&gleam, V3::splat(1.0), 0.5 * person.mouth.tint);
    pen.ink(&format!("{},{corner} {},{} 0,{} {},{} {w},{corner}", -w, -w * 0.45, y - 0.5, y + 1.8, w * 0.45, y - 0.5), Nib::new(2.3, 0.3, 0.3), tone.line);
    let shadow = format!("{},{}! 0,{} {},{}! 0,{}", -w * 0.42, y + low + lower + 3.0, y + low + lower + 1.5, w * 0.42, y + low + lower + 3.0, y + low + lower + 7.5);
    pen.fill(&shadow, tone.shade);
}
