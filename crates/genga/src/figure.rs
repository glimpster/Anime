//! Draws a person: forms give the volume, ink and flat colour give the picture.

use crate::brush::brow;
use crate::canvas::Canvas;
use crate::eye::{self, EyeShape, EyeTone, Glance};
use crate::form::{Relief, Stance};
use crate::groom::{Tuft, dimmed, groom};
use crate::hair::{HairLook, HairTone, Wind, on_new_cel};
use crate::math::{V2, V3, lerp, smoothstep, v2, v3};
use crate::pen::Pen;
use crate::raster::{Mask, Nib, Path};
use crate::sculpt::{Plan, Sculpt};

/// Everything that makes a person look like this person.
pub struct Person {
    pub head: Plan,
    pub neck: Plan,
    /// Middle of the right eye. The left one mirrors it. The shape is drawn around the middle, outer corner to the right.
    pub eye_at: V2,
    pub eye: EyeShape,
    pub eye_tone: EyeTone,
    /// From the nose outward, measured from the middle of the eye.
    pub brow: &'static str,
    pub brow_width: f32,
    pub brow_color: V3,
    pub mouth: Mouth,
    pub skin: SkinTone,
    pub hair: &'static [Tuft],
    pub hair_tone: HairTone,
    /// Lower edge of the scalp as "angle,height" from the front to the back.
    pub hairline: &'static [(f32, f32)],
}

#[derive(Clone, Copy, Debug)]
pub struct Mouth {
    pub y: f32,
    pub half_width: f32,
    /// Fullness of the upper and the lower lip.
    pub lips: [f32; 2],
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

/// What the person does at one moment.
#[derive(Clone, Copy)]
pub struct Acting<'a> {
    pub head: Stance,
    /// 0 is closed, 1 is the normal gaze.
    pub open: f32,
    pub gaze: V2,
    /// 0 is closed, 1 is an open vowel.
    pub mouth: f32,
    /// -1 is a frown, 1 a smile.
    pub smile: f32,
    pub wind: Wind,
    pub scene: Option<&'a Canvas>,
}

#[derive(Clone, Copy, Debug)]
pub struct Light {
    /// Points from the person to the light.
    pub toward: V3,
    /// How far the light reaches around the form. 0 stops where it touches, higher values shade more.
    pub border: f32,
}

/// Where the head turns on the neck.
pub const NAPE: V3 = v3(0.0, 90.0, -60.0);

const HEAD: u8 = 0;
const NECK: u8 = 1;

pub fn draw(pen: &mut Pen, person: &Person, acting: &Acting, light: &Light) {
    let head = Sculpt::new(&person.head);
    let neck = Sculpt::new(&person.neck);
    let stance = acting.head;
    let toward = light.toward.normalized();
    let hair = groom(person.hair, &head, &stance, &acting.wind, toward);
    let look = HairLook {
        tone: person.hair_tone,
        light: v2(toward.x, toward.y),
        shine: &|_| 0.0,
        strands: 0.13,
        line_width: 1.3,
        shade: 0.5,
        seed: 7,
    };

    let back = on_new_cel(pen, |pen| hair.draw(pen, &look, true));
    pen.canvas.over(&back, 1.0);

    let mut relief = Relief::new(pen.canvas.width, pen.canvas.height, pen.place);
    let half = Stance { turn: stance.turn * 0.4, nod: stance.nod * 0.3, tilt: stance.tilt * 0.4, pivot: v3(0.0, 330.0, -90.0) };
    relief.add(HEAD, &head, &stance);
    relief.add(NECK, &neck, &half);
    let dark = relief.above(|spot| light.border - spot.normal.dot(toward)).joined(&relief.cast(toward, 170.0));

    for side in [-1.0, 1.0] {
        if stance.turn * side < 0.35 {
            draw_ear(pen, person, &head, &stance, side, toward);
        }
    }
    draw_skin(pen, person, &relief, &dark, NECK);
    draw_skin(pen, person, &relief, &dark, HEAD);
    for side in [-1.0, 1.0] {
        if stance.turn * side >= 0.35 {
            draw_ear(pen, person, &head, &stance, side, toward);
        }
    }
    let skin = relief.part(HEAD);
    draw_face(pen, person, acting, &head, &relief, &skin);

    let scalp = relief.mask(|spot| {
        let limit = crate::math::keys(person.hairline, spot.around.to_degrees().abs());
        (spot.part == HEAD && head.level(spot.height) < limit) as u8 as f32
    });
    let front = on_new_cel(pen, |pen| {
        pen.canvas.fill(&scalp, dimmed(&person.hair_tone, 0.2).root, 1.0);
        hair.draw(pen, &look, false);
    });
    let unit = pen.unit();
    let fall = v2(-toward.x, -toward.y).normalized() * lerp(9.0, 17.0, 1.0 - toward.z.max(0.0));
    let shadow = front.cast((fall + v2(0.0, 4.0)) * unit).inside(&skin);
    pen.canvas.multiply(&shadow, person.skin.shade / person.skin.lit.max(V3::splat(1e-3)), 0.9);
    pen.canvas.over(&front, 1.0);
}

fn draw_skin(pen: &mut Pen, person: &Person, relief: &Relief, dark: &Mask, part: u8) {
    let tone = &person.skin;
    let unit = pen.unit();
    let skin = relief.part(part);
    pen.canvas.fill(&skin, tone.lit, 1.0);
    let turned = relief.mask(|spot| if spot.part == part { smoothstep(0.75, 0.2, spot.normal.z) } else { 0.0 });
    pen.canvas.fill(&turned.softened(3.0 * unit).inside(&skin), tone.turned, 0.6);
    let dark = dark.clone().inside(&skin);
    pen.canvas.fill(&dark.softened(2.4 * unit).inside(&skin), tone.edge, 0.7);
    pen.canvas.fill(&dark, tone.shade, 1.0);
    // The deepest part of a shadow lies away from its border.
    let deep = dark.softened(26.0 * unit).inside(&dark);
    pen.canvas.fill_with(&dark, |x, y| (tone.deep, 0.75 * smoothstep(0.62, 1.0, deep.at(x as i32, y as i32))));
    let nib = Nib::even(2.3 * unit * pen.weight);
    for line in skin.outlines() {
        let closed: Vec<V2> = line.iter().chain(line.first()).copied().collect();
        pen.canvas.ink(&closed, nib, tone.line, 1.0);
    }
}

fn draw_ear(pen: &mut Pen, person: &Person, head: &Sculpt, stance: &Stance, side: f32, toward: V3) {
    let (root, _) = head.around(side * 1.72, 8.0, -4.0);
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

fn draw_face(pen: &mut Pen, person: &Person, acting: &Acting, head: &Sculpt, relief: &Relief, skin: &Mask) {
    let stance = &acting.head;
    let tone = &person.skin;
    let unit = pen.unit();
    let chart = head.chart(stance);
    let faces_us = |p: V2| stance.rotate(head.face(p) - v3(0.0, p.y, -60.0)).z > 0.0;

    pen.canvas.fill(&relief.folds(HEAD, 2.2), tone.line, 1.0);

    if faces_us(v2(0.0, person.mouth.y)) {
        draw_mouth(&mut pen.with_bend(&chart), person, acting);
        let mut pen = pen.with_bend(&chart);
        if let Some(nose) = &person.head.nose {
            let (tip, base, wide) = (nose.tip, nose.base, nose.width[1]);
            for side in [-1.0, 1.0] {
                let nostril = format!("{},{} {},{} {},{}", side * wide * 0.28, base - 3.0, side * wide * 0.62, base - 6.5, side * wide * 0.95, base - 3.0);
                pen.ink(&nostril, Nib::tapered(2.1), tone.line);
            }
            let gleam = pen.mask_of(Path::ellipse(v2(-2.5, tip - 5.0), 2.6, 3.6)).softened(1.0 * unit);
            pen.canvas.fill(&gleam, V3::splat(1.0), 0.65);
        }
    }

    for side in [-1.0, 1.0] {
        let at = v2(person.eye_at.x * side, person.eye_at.y);
        if !faces_us(at) {
            continue;
        }
        let local = |p: V2| chart(v2(at.x + p.x * side, at.y + p.y));
        let mut cel = on_new_cel(pen, |pen| {
            let mut pen = pen.with_bend(&local);
            let blush = pen.mask_of(Path::ellipse(v2(8.0, 62.0), 36.0, 14.0)).softened(11.0 * unit).inside(skin);
            pen.canvas.fill(&blush, tone.blush, 0.22);
            let glance = Glance { open: acting.open, gaze: v2(acting.gaze.x * side, acting.gaze.y), scene: acting.scene, side };
            eye::draw(&mut pen, &person.eye, &person.eye_tone, glance);
            brow(&mut pen, person.brow, person.brow_width, person.brow_color, 31);
        });
        // The ridge of the nose hides what lies behind it.
        cel.cut(&relief.mask(|spot| (spot.part == HEAD && spot.around * side < -0.01) as u8 as f32));
        pen.canvas.over(&cel, 1.0);
    }
}

fn draw_mouth(pen: &mut Pen, person: &Person, acting: &Acting) {
    let tone = &person.skin;
    let Mouth { y, half_width: w, lips } = person.mouth;
    let up = acting.smile * 6.0;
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
    pen.canvas.fill(&lip.softened(0.6 * pen.unit()), tone.lip, 0.6);
    let under = pen.mask(&format!("{},{} 0,{} {},{} {},{} {},{}", -w * 0.8, y + low + 2.0, y + low + 3.0, w * 0.8, y + low + 2.0, w * 0.4, y + low + lower, -w * 0.4, y + low + lower));
    pen.canvas.fill(&under.softened(1.6 * pen.unit()), tone.lip, 0.42);
    let gleam = pen.mask_of(Path::ellipse(v2(-3.0, y + low + lower * 0.55), w * 0.22, 1.6)).softened(0.8 * pen.unit());
    pen.canvas.fill(&gleam, V3::splat(1.0), 0.5);
    pen.ink(&format!("{},{corner} {},{} 0,{} {},{} {w},{corner}", -w, -w * 0.45, y - 0.5, y + 1.8, w * 0.45, y - 0.5), Nib::new(2.3, 0.3, 0.3), tone.line);
    let shadow = format!("{},{}! 0,{} {},{}! 0,{}", -w * 0.42, y + low + lower + 3.0, y + low + lower + 1.5, w * 0.42, y + low + lower + 3.0, y + low + lower + 7.5);
    pen.fill(&shadow, tone.shade);
}
