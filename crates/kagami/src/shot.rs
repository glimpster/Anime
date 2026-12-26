//! The shots of the film. Every shot turns a time in seconds into a finished picture.

use crate::cast::mira;
use crate::{backdrop, city};
use genga::canvas::Canvas;
use genga::hair::{Wind, on_new_cel};
use genga::math::{Affine, V3, rgb, v2, v3};
use genga::pen::Pen;
use genga::post::{Grade, finish};

pub const RATE: f32 = 24.0;

/// Characters are drawn anew on every second picture, as in most hand-drawn films.
fn drawing(time: f32) -> i32 {
    (time * RATE / 2.0).floor() as i32
}

pub fn mira_evening(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let mut canvas = backdrop::evening(width, height);
    let drawing = drawing(time);
    let held = drawing as f32 * 2.0 / RATE;

    let place = Affine::rotate(-0.045)
        .then(Affine::scale(1.16 * scale, 1.16 * scale))
        .then(Affine::translate(1010.0 * scale, 520.0 * scale));
    let wind = Wind { time: held + 0.4, swing: 14.0, push: v2(46.0, -10.0), period: 2.4 };
    let pen = Pen::new(&mut canvas, place, drawing);
    let mut cel = on_new_cel(&pen, |pen| mira::draw(pen, &mira::Pose { wind, ..Default::default() }));
    light_from_behind(&mut cel, scale);
    canvas.over(&cel, 1.0);

    let grade = Grade { bloom: 0.55, bloom_from: 0.62, vignette: 0.22, grain: 0.012, saturation: 1.08, ..Grade::default() };
    finish(&canvas, &grade, (time * RATE) as i32)
}

/// Sinks the character into the evening: cooler on the right, a burning edge toward the sun.
fn light_from_behind(cel: &mut Canvas, scale: f32) {
    let width = cel.width as f32;
    let height = cel.height as f32;
    cel.tint(genga::canvas::Paint::Linear {
        from: v2(width * 0.30, height * 0.4),
        to: v2(width * 0.85, height * 0.75),
        start: v3(1.02, 0.95, 0.90),
        end: v3(0.72, 0.64, 0.88),
    });
    let wide = cel.rim(v2(-16.0, -5.0) * scale).softened(9.0 * scale);
    cel.glow(&wide, rgb(0xff8a4a), 0.42);
    let edge = cel.rim(v2(-4.0, -3.0) * scale).softened(0.8 * scale);
    cel.glow(&edge, rgb(0xffc77c), 1.0);
}

/// The evening sky with the city and the river below it.
pub fn evening_plate(canvas: &mut Canvas, time: f32) {
    let scale = canvas.height as f32 / 1080.0;
    let line = canvas.height as f32 * backdrop::EVENING_VIEW.horizon + 6.0 * scale;
    let site = city::Site { origin: v2(canvas.width as f32 * 0.26, line), pixels_per_metre: 0.86 * scale };
    let light = city::CityLight {
        high: rgb(0x5a4a86),
        low: rgb(0xe08a80),
        edge: rgb(0xffb070),
        sun_side: -1.0,
        window: rgb(0xffe0a0) * 1.3,
        lit: 0.16,
    };
    city::skyline(canvas, &site, &light);
    city::footbridge(canvas, &site, rgb(0x4a3a66));
    city::river(canvas, line, V3::splat(1.0), time);
}
