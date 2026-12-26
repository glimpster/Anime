use crate::cast::{kagami, mira, people, varnhagen};
use crate::shot;
use genga::canvas::Canvas;
use genga::encode::write_png;
use genga::figure::{self, Acting, Light, NAPE, Person, SPINE};
use genga::form::Stance;
use genga::hair::{Wind, on_new_cel};
use genga::math::{Affine, rgb, v2};
use genga::pen::Pen;
use genga::post::{Grade, finish};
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
        let acting = Acting { head, chest, open: 1.0, gaze: v2(0.0, 0.0), mouth: 0.0, smile: 0.0, brows: v2(0.0, 0.0), wind: Wind::STILL, scene: None };
        let pen = Pen::new(canvas, place, 0);
        let cel = on_new_cel(&pen, |pen| figure::draw(pen, person, &acting, &Light::STUDIO));
        canvas.over(&cel, 1.0);
    }
}

/// One person large. `view` holds how far the head is turned and bowed, in degrees, and the scale.
fn portrait(canvas: &mut Canvas, person: &Person, view: [f32; 3]) {
    let [turn, nod, scale] = view;
    let place = Affine::translate(0.0, -20.0).then(Affine::scale(scale, scale)).then(Affine::translate(960.0, 540.0));
    let head = Stance { turn: turn.to_radians(), nod: nod.to_radians(), tilt: -0.05, pivot: NAPE };
    let chest = Stance { turn: turn.to_radians() * 0.4 - 0.15, nod: 0.0, tilt: 0.0, pivot: SPINE };
    let acting = Acting { head, chest, open: 0.9, gaze: v2(0.0, 0.0), mouth: 0.0, smile: 0.2, brows: v2(0.0, 0.0), wind: Wind::STILL, scene: None };
    figure::draw(&mut Pen::new(canvas, place, 0), person, &acting, &Light::STUDIO);
}

/// Writes one picture of a shot, to check it without rendering the film.
pub fn still(name: &str, time: f32, output: &Path) -> Result<()> {
    let (width, height) = (1920, 1080);
    let Some((_, shot)) = shot::SHOTS.iter().find(|(known, _)| *known == name) else {
        return Err(Error::other(format!("there is no shot called '{name}'")));
    };
    write_png(output, &shot(time, width, height), width, height)
}
