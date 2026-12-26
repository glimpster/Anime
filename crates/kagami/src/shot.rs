//! The shots of the film. Every shot turns a time in seconds into a finished picture.

use crate::cast::{kagami, mira, varnhagen};
use crate::{backdrop, city, weather};
use genga::canvas::{Canvas, Paint};
use genga::hair::{Wind, on_new_cel};
use genga::math::{Affine, V3, hash, hold, noise2, rgb, smoothstep, v2, v3};
use genga::pen::Pen;
use genga::raster::Path;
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

/// Kagami at the window of his office at night. A warning light on the next tower turns the room red and dark again.
pub fn kagami_night(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let drawing = drawing(time);
    let held = drawing as f32 * 2.0 / RATE;
    let beacon = 0.35 + 0.65 * smoothstep(-0.2, 0.9, (time * std::f32::consts::TAU / 2.8).sin());

    let mut city = backdrop::night_city(width, height);
    for (x, y) in [(0.13, 0.20), (0.36, 0.34), (0.83, 0.13)] {
        let lamp = city.mask(&Path::ellipse(v2(x * width as f32, y * height as f32), 5.0 * scale, 5.0 * scale));
        city.fill(&lamp, rgb(0xff2018) * (14.0 * beacon), 1.0);
    }
    let mut canvas = city.defocused(15.0 * scale);
    weather::wet_glass(&mut canvas, &city.defocused(3.0 * scale), time, 1.0, 5);
    let mut canvas = canvas.defocused(1.6 * scale);

    let zoom = 1.18 + 0.012 * time;
    let place = Affine::scale(-zoom * scale, zoom * scale).then(Affine::translate(870.0 * scale, (490.0 + 2.0 * time) * scale));
    let wind = Wind { time: held, swing: 2.0, push: v2(0.0, 0.0), period: 4.0 };
    let pen = Pen::new(&mut canvas, place, drawing);
    let pose = kagami::Pose { open: blink(held, &[1.9]), wind, ..Default::default() };
    let mut cel = on_new_cel(&pen, |pen| kagami::draw(pen, &kagami::night(), &pose));
    kagami::light_in_the_dark(&mut cel, scale, 1.0, rgb(0xbfd6ff), rgb(0xff2028) * beacon);
    canvas.over(&cel, 1.0);

    let grade = Grade {
        bloom: 0.6,
        bloom_from: 0.6,
        vignette: 0.5,
        grain: 0.02,
        contrast: 1.12,
        shadows: v3(0.90, 0.97, 1.14),
        ..Grade::default()
    };
    finish(&canvas, &grade, (time * RATE) as i32)
}

/// The light of an open fire: never still, never quite dark.
fn flicker(time: f32) -> f32 {
    0.80 + 0.34 * noise2(time * 3.1, 0.0, 6) + 0.16 * noise2(time * 9.0, 4.0, 7)
}

/// Varnhagen in his library, lit by the fire on the left.
pub fn varnhagen_fire(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let drawing = drawing(time);
    let held = drawing as f32 * 2.0 / RATE;
    let fire = flicker(held);

    let mut canvas = backdrop::library(width, height).defocused(11.0 * scale);
    let hearth = v2(-0.05 * width as f32, 0.95 * height as f32);
    canvas.adjust(|x, y, p| {
        let away = (v2(x, y) - hearth).length() / height as f32;
        let light = V3::splat(0.10) + rgb(0xff9a4a) * (1.9 * fire * (-away * 1.5).exp());
        let glow = rgb(0xff7a2a) * (0.42 * fire * (-away * 2.6).exp());
        [p[0] * light.x + glow.x, p[1] * light.y + glow.y, p[2] * light.z + glow.z, 1.0]
    });

    let zoom = 1.16 + 0.02 * time;
    let place = Affine::scale(zoom * scale, zoom * scale).then(Affine::translate(960.0 * scale, (500.0 + 3.0 * time) * scale));
    let pen = Pen::new(&mut canvas, place, drawing);
    let speaking = if (0.6..3.6).contains(&held) { mouth(held) } else { 0.0 };
    let pose = varnhagen::Pose { open: blink(held, &[2.3]), mouth: speaking, ..Default::default() };
    let mut cel = on_new_cel(&pen, |pen| varnhagen::draw(pen, &varnhagen::firelight(), &pose));
    let (left, right) = (v2(width as f32 * 0.42, height as f32 * 0.6), v2(width as f32 * 0.70, height as f32 * 0.4));
    cel.tint(Paint::Linear { from: left, to: right, start: v3(1.06, 1.0, 0.94) * (0.84 + 0.2 * fire), end: v3(0.62, 0.56, 0.66) });
    let edge = cel.rim(v2(-4.0, 1.0) * scale).softened(0.8 * scale);
    cel.glow(&edge, rgb(0xffa050), 0.8 * fire);
    let wide = cel.rim(v2(-20.0, 5.0) * scale).softened(9.0 * scale);
    cel.glow(&wide, rgb(0xff7a30), 0.25 * fire);
    canvas.over(&cel, 1.0);
    weather::specks(&mut canvas, time, 34, v2(26.0, -70.0), rgb(0xff8a3a) * 2.2, 1.9, 3);

    let grade = Grade {
        bloom: 0.5,
        bloom_from: 0.62,
        vignette: 0.62,
        grain: 0.024,
        contrast: 1.12,
        saturation: 0.92,
        shadows: v3(1.02, 0.97, 1.02),
        ..Grade::default()
    };
    finish(&canvas, &grade, (time * RATE) as i32)
}

/// Mouth positions of quiet speech: closed, half open, open, changed on every second drawing.
fn mouth(time: f32) -> f32 {
    let beat = (time * RATE / 4.0) as i32;
    [0.0, 0.45, 0.8, 0.3, 0.6][(hash(beat, 1, 77) * 4.99) as usize]
}

/// How far the eyes are open when they blink at the given times.
fn blink(time: f32, moments: &[f32]) -> f32 {
    moments.iter().map(|moment| 1.0 - hold(moment - 0.10, moment - 0.02, moment + 0.05, moment + 0.22, time)).fold(1.0, f32::min)
}

/// Sinks the character into the evening: cooler on the right, a burning edge toward the sun.
fn light_from_behind(cel: &mut Canvas, scale: f32) {
    let width = cel.width as f32;
    let height = cel.height as f32;
    cel.tint(Paint::Linear {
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
