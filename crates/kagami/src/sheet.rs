use crate::cast::{costumes, kagami, keys, mira, people, varnhagen};
use crate::shot;
use genga::canvas::Canvas;
use genga::costume::Costume;
use genga::encode::write_png;
use genga::figure::{self, Acting, Light, NAPE, Person, SPINE};
use genga::form::Stance;
use genga::hair::{Wind, on_new_cel};
use genga::math::{Affine, rgb, v2, v3};
use genga::pen::Pen;
use genga::post::{Grade, finish};
use genga::visage::{self, Visage};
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
        "ren-ahead" => key(&mut canvas, &keys::REN_AHEAD, &costumes::WINDY_SUIT, false),
        "shiori-smiling" => key(&mut canvas, &keys::SHIORI_SMILING, &costumes::TRENCH, false),
        "aoi-crying" => key(&mut canvas, &keys::AOI_CRYING, &costumes::KNITWEAR, true),
        "genzo-at-fire" => key(&mut canvas, &keys::GENZO_AT_FIRE, &costumes::WINTER_COAT, false),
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

/// The part of a drawing that one cel of a grid shows.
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
