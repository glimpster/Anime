use crate::cast::{costumes, kagami, keys, mira, people, studies, varnhagen};
use crate::shot;
use genga::canvas::Canvas;
use genga::costume::Costume;
use genga::encode::write_png;
use genga::figure::{self, Acting, Light, NAPE, Person, SPINE};
use genga::form::Stance;
use genga::hair::{Wind, on_new_cel};
use genga::math::{Affine, V2, rgb, v2, v3};
use genga::pen::Pen;
use genga::post::{Grade, finish};
use genga::sculpt::QUARTER;
use genga::visage::{self, Visage};
use rayon::prelude::*;
use std::f32::consts::FRAC_PI_2;
use std::io::{Error, Result};
use std::path::Path;

/// Draws a model sheet of one character part, to check the drawing without rendering a shot.
pub fn model(name: &str, output: &Path, zoom: Option<[f32; 3]>) -> Result<()> {
    let (width, height) = (1920, 1080);
    let mut canvas = Canvas::new(width, height);
    canvas.flood(rgb(0x9fb0c4));
    let [scale, x, y] = zoom.unwrap_or([1.2, 90.0, 80.0]);
    let place = Affine::translate(-x, -y).then(Affine::scale(scale, scale)).then(Affine::translate(960.0, 540.0));
    match name {
        "mira" => {
            canvas.flood(rgb(0x9a90c0));
            let wind = Wind { time: 0.4, swing: 14.0, push: v2(46.0, -10.0), period: 2.4 };
            mira::draw(&mut Pen::new(&mut canvas, place, 0), &mira::Pose { wind, ..Default::default() });
        }
        "kagami" => {
            canvas.flood(rgb(0x1a2036));
            let pen = Pen::new(&mut canvas, place, 0);
            let mut cel = on_new_cel(&pen, |pen| kagami::draw(pen, &kagami::night(), &kagami::Pose::default()));
            kagami::light_in_the_dark(&mut cel, 1.0, -1.0, rgb(0xbfd6ff), rgb(0xff2a30));
            canvas.over(&cel, 1.0);
        }
        "varnhagen" => {
            canvas.flood(rgb(0x2a1a1c));
            varnhagen::draw(&mut Pen::new(&mut canvas, place, 0), &varnhagen::firelight(), &varnhagen::Pose::default());
        }
        "aoi" => portrait(&mut canvas, &studies::aoi(), zoom.unwrap_or([25.0, 2.0, 1.5])),
        "ren" => portrait(&mut canvas, &studies::ren(), zoom.unwrap_or([25.0, 2.0, 1.5])),
        "shiori" => portrait(&mut canvas, &studies::shiori(), zoom.unwrap_or([25.0, 2.0, 1.5])),
        "genzo" => portrait(&mut canvas, &studies::genzo(), zoom.unwrap_or([25.0, 2.0, 1.5])),
        "ren-ahead" => key(&mut canvas, &keys::REN_AHEAD, &costumes::WINDY_SUIT, false),
        "shiori-smiling" => key(&mut canvas, &keys::SHIORI_SMILING, &costumes::TRENCH, false),
        "aoi-crying" => key(&mut canvas, &keys::AOI_CRYING, &costumes::KNITWEAR, true),
        "genzo-at-fire" => key(&mut canvas, &keys::GENZO_AT_FIRE, &costumes::WINTER_COAT, false),
        "aoi-moods" => moods(&mut canvas, &studies::aoi()),
        "ren-moods" => moods(&mut canvas, &studies::ren()),
        "shiori-moods" => moods(&mut canvas, &studies::shiori()),
        "genzo-moods" => moods(&mut canvas, &studies::genzo()),
        "mouths" => mouths(&mut canvas),
        "elders" => studies(&mut canvas, &[studies::shiori(), studies::genzo()]),
        "studies" => studies(&mut canvas, &[studies::aoi(), studies::ren()]),
        "lena" => portrait(&mut canvas, &people::lena(), zoom.unwrap_or([25.0, 2.0, 1.5])),
        "lena-sides" => turnaround(&mut canvas, &people::lena()),
        "reiji" => portrait(&mut canvas, &people::kagami(), zoom.unwrap_or([25.0, 2.0, 1.5])),
        "reiji-sides" => turnaround(&mut canvas, &people::kagami()),
        _ => return Err(Error::other(format!("there is no model called '{name}'"))),
    }
    let grade = Grade { bloom: 0.0, vignette: 0.0, grain: 0.0, ..Grade::default() };
    write_png(output, &finish(&canvas, &grade, 0), width, height)
}

/// One person from many sides.
fn turnaround(canvas: &mut Canvas, person: &Person) {
    let views = [(0.0, 0.0), (0.35, 0.0), (0.7, 0.0), (1.571, 0.0), (0.0, 0.25), (-0.5, -0.2), (0.6, 0.25), (2.6, 0.0)];
    for (i, (turn, nod)) in views.into_iter().enumerate() {
        let place = Affine::scale(0.80, 0.80).then(Affine::translate(240.0 + 480.0 * (i % 4) as f32, 250.0 + 540.0 * (i / 4) as f32));
        let head = Stance { turn, nod, tilt: 0.0, pivot: NAPE };
        let chest = Stance { turn: turn * 0.6, nod: 0.0, tilt: 0.0, pivot: SPINE };
        let pen = Pen::new(canvas, place, 0);
        let cel = on_new_cel(&pen, |pen| figure::draw(pen, person, &Acting::calm(head, chest), &Light::STUDIO));
        canvas.over(&cel, 1.0);
    }
}

/// Front, three-quarter view and profile of several people in rows.
fn studies(canvas: &mut Canvas, people: &[Person]) {
    let turns = [0.0, QUARTER, FRAC_PI_2];
    let views = people.iter().flat_map(|person| {
        turns.map(|turn| {
            let head = Stance { turn, nod: 0.0, tilt: 0.0, pivot: NAPE };
            let chest = Stance { turn: turn * 0.6, nod: 0.0, tilt: 0.0, pivot: SPINE };
            (*person, Acting::calm(head, chest))
        })
    });
    grid(canvas, turns.len(), View { focus: v2(0.0, 27.0), tall: 680.0 }, &views.collect::<Vec<_>>());
}

/// The face of one person in eight moods.
fn moods(canvas: &mut Canvas, person: &Person) {
    let mood = |turn: f32, nod: f32, tilt: f32| {
        let head = Stance { turn, nod, tilt, pivot: NAPE };
        Acting::calm(head, Stance { turn: turn * 0.4, nod: 0.0, tilt: 0.0, pivot: SPINE })
    };
    let moods = [
        Acting { smile: 0.55, open: 0.92, brows: v2(0.0, 0.25), lead: 0.5, ..mood(0.35, 0.0, -0.05) },
        Acting { smile: 1.0, mouth: 0.75, open: 0.0, brows: v2(-0.15, 0.6), lead: -0.35, ..mood(0.30, -0.06, 0.08) },
        Acting { mouth: 0.55, open: 1.18, brows: v2(-0.2, 1.0), lead: 0.3, ..mood(0.10, 0.0, 0.0) },
        Acting { smile: -0.45, open: 0.80, brows: v2(1.0, -0.35), lead: 0.6, gaze: v2(-3.0, 0.0), ..mood(0.45, 0.14, 0.0) },
        Acting { smile: -0.55, open: 0.72, brows: v2(-0.9, 0.0), lead: -0.4, gaze: v2(-3.0, 4.0), ..mood(-0.30, 0.16, 0.08) },
        Acting { smile: -0.30, mouth: 0.90, open: 1.05, brows: v2(1.0, 0.0), lead: -0.5, ..mood(0.50, -0.05, 0.0) },
        Acting { open: 0.45, gaze: v2(0.0, 6.0), smile: 0.1, lead: 0.4, ..mood(0.40, 0.20, -0.06) },
        Acting { open: 0.0, smile: 0.25, lead: -0.5, ..mood(-0.45, -0.14, 0.10) },
    ];
    grid(canvas, 4, View { focus: v2(0.0, 26.0), tall: 640.0 }, &moods.map(|acting| (*person, acting)));
}

/// The mouths of the four study people from close by.
fn mouths(canvas: &mut Canvas) {
    let held = |turn: f32| Acting::calm(Stance { turn, nod: 0.0, tilt: 0.0, pivot: v3(0.0, 90.0, 110.0) }, Stance { pivot: SPINE, ..Stance::FRONT });
    let shapes = [
        held(0.0),
        held(QUARTER),
        Acting { smile: 0.6, lead: 0.6, ..held(0.0) },
        Acting { smile: 0.9, mouth: 0.8, ..held(0.3) },
        Acting { mouth: 0.35, ..held(0.0) },
        Acting { mouth: 1.0, smile: -0.4, ..held(0.3) },
    ];
    let people = [studies::aoi(), studies::ren(), studies::shiori(), studies::genzo()];
    let views: Vec<_> = people.iter().flat_map(|person| shapes.map(|acting| (*person, acting))).collect();
    grid(canvas, shapes.len(), View { focus: v2(0.0, 128.0), tall: 118.0 }, &views);
}

/// The part of a drawing that one cel of a grid shows.
#[derive(Clone, Copy)]
struct View {
    /// What lies in the middle.
    focus: V2,
    /// Height of the cel in drawing units.
    tall: f32,
}

/// Draws people side by side, each on a cel of its own.
fn grid(canvas: &mut Canvas, columns: usize, view: View, views: &[(Person, Acting)]) {
    let (width, height) = (canvas.width / columns, canvas.height / views.len().div_ceil(columns));
    let scale = height as f32 / view.tall;
    let place = Affine::translate(-view.focus.x, -view.focus.y).then(Affine::scale(scale, scale)).then(Affine::translate(0.5 * width as f32, 0.5 * height as f32));
    // Close shots are drawn on larger paper with the same pencil.
    let weight = (1.7 / scale).clamp(0.6, 1.0);
    let cels: Vec<Canvas> = views
        .par_iter()
        .map(|(person, acting)| {
            let mut cel = Canvas::new(width, height);
            figure::draw(&mut Pen { weight, ..Pen::new(&mut cel, place, 0) }, person, acting, &Light::STUDIO);
            cel
        })
        .collect();
    for (i, cel) in cels.iter().enumerate() {
        let corner = Affine::translate((i % columns * width) as f32, (i / columns * height) as f32);
        canvas.over(&cel.placed(corner, canvas.width, canvas.height), 1.0);
    }
}

/// One person large. `view` holds how far the head is turned and bowed, in degrees, and the scale.
fn portrait(canvas: &mut Canvas, person: &Person, view: [f32; 3]) {
    let [turn, nod, scale] = view;
    let place = Affine::translate(0.0, -20.0).then(Affine::scale(scale, scale)).then(Affine::translate(960.0, 540.0));
    let head = Stance { turn: turn.to_radians(), nod: nod.to_radians(), tilt: -0.05, pivot: NAPE };
    let chest = Stance { turn: turn.to_radians() * 0.4 - 0.15, nod: 0.0, tilt: 0.0, pivot: SPINE };
    let acting = Acting { open: 0.9, smile: 0.2, lead: 0.3, ..Acting::calm(head, chest) };
    let mut pen = Pen::new(canvas, place, 0);
    // Close shots are drawn on larger paper with the same pencil.
    pen.weight = (1.7 / scale).clamp(0.6, 1.0);
    figure::draw(&mut pen, person, &acting, &Light::STUDIO);
}

/// Writes one picture of a shot, to check it without rendering the film.
pub fn still(name: &str, time: f32, output: &Path, height: usize) -> Result<()> {
    let width = height * 16 / 9;
    let Some((_, shot)) = shot::SHOTS.iter().find(|(known, _)| *known == name) else {
        return Err(Error::other(format!("there is no shot called '{name}'")));
    };
    write_png(output, &shot(time, width, height), width, height)
}

/// A light like that of a low sun, to judge key drawings in the shade.
const LOW_SUN: Light = Light {
    toward: v3(-0.92, -0.16, -0.20),
    border: 0.5,
    key: v3(1.10, 0.92, 0.78),
    ambient: v3(0.72, 0.66, 0.78),
    sky: v3(1.0, 0.95, 1.0),
    rims: [None, None],
    spill: 0.6,
};

/// A key drawing on the left close up, on the right as large as it is in a scene.
fn key(canvas: &mut Canvas, visage: &Visage, costume: &Costume, mirrored: bool) {
    for (x, y, zoom) in [(640.0, 560.0, 2.0), (1500.0, 420.0, 1.05)] {
        let place = Affine::scale(zoom, zoom).then(Affine::translate(x, y));
        let mut pen = Pen::new(canvas, place, 0);
        pen.weight = (1.7 / zoom).clamp(0.6, 1.0);
        let pose = visage::Pose { shift: v2(-62.0, 14.0), tilt: 0.0, size: 1.0, mirrored };
        visage::draw(&mut pen, visage, &pose, Some(costume), &LOW_SUN, None);
    }
}
