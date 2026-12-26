//! The shots of the film. Every shot turns a time in seconds into a finished picture.

use crate::cast::{bridge, kagami, mira, varnhagen};
use crate::{backdrop, city, weather};
use genga::canvas::{Canvas, Paint};
use genga::hair::{Wind, on_new_cel};
use genga::math::{Affine, V2, V3, ease, ease_out, hash, hold, lerp, noise2, rgb, smoothstep, v2, v3};
use genga::pen::Pen;
use genga::raster::{Nib, Path, smooth_curve};
use genga::post::{Grade, finish};

pub const RATE: f32 = 24.0;

/// A shot gets a time in seconds and a picture size.
pub type Shot = fn(f32, usize, usize) -> Vec<u8>;

pub const SHOTS: &[(&str, Shot)] = &[
    ("night", night_wide),
    ("kagami-eyes", kagami_eyes),
    ("kagami", kagami_night),
    ("varnhagen", varnhagen_fire),
    ("varnhagen-eyes", varnhagen_eyes),
    ("bridge", mira_bridge),
    ("mira", mira_evening),
    ("mira-eye", mira_eye),
    ("smile", kagami_smile),
    ("lena", crate::portrait::lena_evening),
    ("reiji", crate::portrait::reiji_night),
    ("aoi", crate::portrait::aoi_leaves),
    ("ren", crate::portrait::ren_evening),
    ("shiori", crate::portrait::shiori_snow),
    ("genzo", crate::portrait::genzo_lamp),
    ("garden", crate::scenes::garden_rain),
    ("roof", crate::scenes::roof_dusk),
    ("window", crate::scenes::window_night),
    ("meadow", crate::scenes::meadow_noon),
    ("fire", crate::scenes::fireside),
    ("title", crate::film::title),
    ("film", crate::film::picture),
];

/// Characters are drawn anew on every second picture, as in most hand-drawn films.
fn drawing(time: f32) -> i32 {
    (time * RATE / 2.0).floor() as i32
}

pub fn mira_evening(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let mut plate = backdrop::evening(width, height);
    city::river(&mut plate, backdrop::water_line(backdrop::EVENING_VIEW, height), V3::splat(1.0), time);
    // The far city moves less than the person in front, so the picture gains depth.
    let mut canvas = framed(&plate, v2(0.5 + 0.004 * time, 0.5), 1.03, width, height);
    let drawing = drawing(time);
    let held = drawing as f32 * 2.0 / RATE;

    let zoom = 1.16 + 0.006 * time;
    let place = Affine::rotate(-0.045 + 0.006 * (held * 1.1).sin())
        .then(Affine::scale(zoom * scale, zoom * scale))
        .then(Affine::translate((1030.0 - 11.0 * time) * scale, (520.0 + 2.0 * (held * 1.6).sin()) * scale));
    let wind = Wind { time: held + 0.4, swing: 14.0, push: v2(46.0, -10.0), period: 2.4 };
    let pen = Pen::new(&mut canvas, place, drawing);
    let look = v2(-7.0 + 5.0 * ease(1.9, 2.2, held), -1.0);
    let pose = mira::Pose { open: 0.93 * blink(held, &[1.85]), gaze: look, wind, ..Default::default() };
    let mut cel = on_new_cel(&pen, |pen| mira::draw(pen, &pose));
    light_from_behind(&mut cel, scale);
    canvas.over(&cel, 1.0);

    let grade = Grade { bloom: 0.55, bloom_from: 0.62, vignette: 0.22, grain: 0.012, saturation: 1.08, ..Grade::default() };
    finish(&canvas, &grade, (time * RATE) as i32)
}

/// Cuts a picture of the size of the screen out of a plate. `center` is given in shares of the plate.
fn framed(plate: &Canvas, center: V2, zoom: f32, width: usize, height: usize) -> Canvas {
    let place = Affine::translate(-center.x * plate.width as f32, -center.y * plate.height as f32)
        .then(Affine::scale(zoom, zoom))
        .then(Affine::translate(width as f32 * 0.5, height as f32 * 0.5));
    plate.placed(place, width, height)
}

/// Frankfurt in a storm: the opening of the film.
pub fn night_wide(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let mut plate = backdrop::storm(width, height);
    let line = backdrop::water_line(backdrop::NIGHT_VIEW, height);
    let flash = lightning(time - 3.1);
    plate.adjust(|x, y, p| {
        let sky = smoothstep(line, line - 300.0 * scale, y);
        let near = (-(x / width as f32 - 0.74).abs() * 3.0).exp();
        let light = 1.0 + flash * sky * 4.5 * near;
        [p[0] * light, p[1] * light, p[2] * (light + flash * sky * 0.8 * near), 1.0]
    });
    let beacon = 0.2 + 0.8 * smoothstep(-0.2, 0.9, (time * std::f32::consts::TAU / 2.8).sin());
    for (metres, high) in [(6.2, 300.0), (85.0, 240.0), (-600.0, 257.0), (-189.0, 233.0)] {
        let at = v2(width as f32 * 0.52 + metres * 1.75 * scale, line - high * 1.75 * scale);
        let lamp = plate.mask(&Path::ellipse(at, 3.4 * scale, 3.4 * scale));
        plate.fill(&lamp.softened(1.0 * scale), rgb(0xff2418) * (9.0 * beacon), 1.0);
        plate.glow(&lamp.softened(16.0 * scale), rgb(0xff2418), 9.0 * beacon);
    }
    city::river(&mut plate, line, v3(0.85, 0.9, 1.1), time * 1.4);
    let mut canvas = framed(&plate, v2(0.52, 0.52 - 0.004 * time), 1.04 + 0.018 * time, width, height);
    weather::rain(&mut canvas, time, 420, rgb(0x9ab0dc), 0.10, -0.10, 3);
    weather::rain(&mut canvas, time * 1.25, 120, rgb(0xc4d4f4), 0.16, -0.12, 8);
    let grade = Grade { bloom: 0.75, bloom_from: 0.5, vignette: 0.55, grain: 0.024, contrast: 1.12, shadows: v3(0.90, 0.97, 1.14), ..Grade::default() };
    finish(&canvas, &grade, (time * RATE) as i32)
}

/// Two quick flashes and a slow fade.
fn lightning(time: f32) -> f32 {
    let burst = |start: f32, fade: f32| if time < start { 0.0 } else { (-(time - start) / fade).exp() };
    0.7 * burst(0.0, 0.05) + burst(0.13, 0.28)
}

/// The camera sinks from the clouds to Mira, who stands on the Iron Footbridge.
pub fn mira_bridge(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let drawing = drawing(time);
    let held = drawing as f32 * 2.0 / RATE;
    let mut plate = backdrop::grand_evening(width, height);
    let line = backdrop::water_line(backdrop::GRAND_VIEW, plate.height);
    city::river(&mut plate, line, V3::splat(1.0), time);
    let sink = ease(0.2, 5.4, time);
    let top = 0.5 / backdrop::GRAND_HEIGHT;
    let mut canvas = framed(&plate, v2(0.5, lerp(top + 0.01, 1.0 - top - 0.01, sink)), 1.02, width, height);

    for i in 0..9 {
        // Birds far away over the water.
        let random = |k: i32| hash(i, k, 19);
        let at = v2(
            (260.0 + 46.0 * time + random(1) * 420.0) * scale,
            (560.0 - 12.0 * time + random(2) * 130.0 + (1.0 - sink) * 520.0) * scale,
        );
        let size = lerp(7.0, 13.0, random(3)) * scale;
        let beat = (held * 9.0 + random(4) * 6.0).sin();
        let wing = |side: f32| [at, at + v2(side * size * 0.6, -size * 0.45 * beat), at + v2(side * size * 1.3, -size * 0.1 * beat)];
        for side in [-1.0, 1.0] {
            canvas.ink(&smooth_curve(&wing(side)), Nib::new(2.4 * scale, 0.9, 0.2), rgb(0x3a2c50), 0.9);
        }
    }

    // What is near moves more than the sky.
    let ground = 1172.0 + (1.0 - sink) * 1180.0;
    let place = Affine::scale(3.1 * scale, 3.1 * scale).then(Affine::translate(1290.0 * scale, ground * scale));
    let wind = Wind { time: held + 0.4, swing: 3.4, push: v2(5.0, -2.0), period: 2.2 };
    let pen = Pen::new(&mut canvas, place, drawing);
    let mut cel = on_new_cel(&pen, |pen| {
        bridge::parapet(&mut pen.moved(Affine::translate(0.0, -14.0)), -460.0, 260.0, 74.0);
        bridge::mira_from_behind(pen, &wind);
    });
    let edge = cel.rim(v2(-2.0, -1.4) * scale).softened(0.6 * scale);
    cel.glow(&edge, rgb(0xffc07a), 1.1);
    canvas.over(&cel, 1.0);
    weather::specks(&mut canvas, time, 26, v2(120.0, -14.0), rgb(0xffc890) * 1.3, 2.0, 5);
    let grade = Grade { bloom: 0.6, bloom_from: 0.62, vignette: 0.24, grain: 0.012, saturation: 1.08, ..Grade::default() };
    finish(&canvas, &grade, (time * RATE) as i32)
}

/// The corner of Kagami's mouth moves. Nothing else does.
pub fn kagami_smile(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let drawing = drawing(time);
    let held = drawing as f32 * 2.0 / RATE;
    let beacon = 0.12 + 0.88 * smoothstep(-0.1, 0.8, ((time - 1.4) * std::f32::consts::TAU / 2.8).sin());
    let mut canvas = Canvas::new(width, height);
    canvas.flood(rgb(0x060812));
    let zoom = 3.0 + 0.10 * time;
    let place = Affine::scale(-1.0, 1.0).then(close_on(v2(-20.0, 172.0), zoom, width, height));
    let mut pen = Pen::new(&mut canvas, place, drawing);
    pen.weight = 0.68;
    let pose = kagami::Pose { smile: ease(1.5, 2.3, held), ..Default::default() };
    let mut cel = on_new_cel(&pen, |pen| kagami::draw(pen, &kagami::night(), &pose));
    weather::water_shadows(&mut cel, held, 0.7, zoom * 0.8, 21);
    // Above the cheeks everything sinks into black.
    cel.tint(Paint::Linear { from: v2(0.0, height as f32 * 0.02), to: v2(0.0, height as f32 * 0.42), start: V3::splat(0.0), end: V3::splat(0.92) });
    let red = V3::splat(1.0).lerp(v3(3.6, 0.5, 0.55), beacon * 0.8);
    cel.tint(Paint::Linear { from: v2(width as f32 * 0.62, 0.0), to: v2(width as f32 * 0.05, 0.0), start: V3::splat(1.0), end: red });
    let edge = cel.rim(v2(-7.0, -2.0) * scale).softened(1.2 * scale);
    cel.glow(&edge, rgb(0xff2028), 0.9 * beacon);
    canvas.over(&cel, 1.0);
    let grade = Grade { bloom: 0.6, bloom_from: 0.6, vignette: 0.75, grain: 0.024, contrast: 1.14, shadows: v3(0.92, 0.96, 1.12), ..Grade::default() };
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
    weather::water_shadows(&mut cel, held, 0.8, 1.0, 12);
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

/// Places the point `focus` of a drawing in the middle of the picture.
fn close_on(focus: V2, zoom: f32, width: usize, height: usize) -> Affine {
    let scale = zoom * height as f32 / 1080.0;
    Affine::translate(-focus.x, -focus.y).then(Affine::scale(scale, scale)).then(Affine::translate(width as f32 * 0.5, height as f32 * 0.5))
}

/// Kagami's eyes open in the dark. The city mirrors in them.
pub fn kagami_eyes(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let drawing = drawing(time);
    let held = drawing as f32 * 2.0 / RATE;
    let beacon = 0.15 + 0.85 * smoothstep(-0.1, 0.8, ((time - 0.5) * std::f32::consts::TAU / 2.8).sin());
    let mut scene = backdrop::night_city(480, 270);
    scene.adjust(|_, _, p| [p[0] * 1.5, p[1] * 1.5, p[2] * 1.7, 1.0]);

    let zoom = 3.5 + 0.16 * time;
    let mut canvas = Canvas::new(width, height);
    canvas.flood(rgb(0x070a16));
    let place = close_on(v2(6.0, 8.0), zoom, width, height);
    let place = Affine::scale(-1.0, 1.0).then(place).then(Affine::translate(-30.0 * scale, 0.0));
    let mut pen = Pen::new(&mut canvas, place, drawing);
    pen.weight = 0.62;
    let open = ease_out(0.7, 1.0, held) * blink(held, &[2.5]);
    let look = v2(5.0 * (1.0 - ease(1.3, 1.6, held)), 0.0);
    let pose = kagami::Pose { open, gaze: look, scene: Some(&scene), ..Default::default() };
    let mut cel = on_new_cel(&pen, |pen| kagami::draw(pen, &kagami::night(), &pose));
    weather::water_shadows(&mut cel, held, 0.7, zoom * 0.8, 12);
    let from = v2(width as f32 * 0.55, 0.0);
    let to = v2(0.0, height as f32 * 0.5);
    let red = V3::splat(1.0).lerp(v3(3.4, 0.55, 0.6), beacon * 0.75);
    cel.tint(Paint::Linear { from, to, start: V3::splat(1.0), end: red });
    canvas.over(&cel, 1.0);
    let grade = Grade { bloom: 0.6, bloom_from: 0.6, vignette: 0.75, grain: 0.024, contrast: 1.14, shadows: v3(0.92, 0.96, 1.12), ..Grade::default() };
    finish(&canvas, &grade, (time * RATE) as i32)
}

/// Mira's eye with the whole evening in it.
pub fn mira_eye(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let drawing = drawing(time);
    let held = drawing as f32 * 2.0 / RATE;
    let mut scene = backdrop::evening(480, 270);
    city::river(&mut scene, backdrop::water_line(backdrop::EVENING_VIEW, 270), V3::splat(1.0), 0.0);
    scene.adjust(|_, _, p| [p[0] * 0.42, p[1] * 0.42, p[2] * 0.42, 1.0]);

    let mut canvas = backdrop::evening(width, height);
    city::river(&mut canvas, backdrop::water_line(backdrop::EVENING_VIEW, height), V3::splat(1.0), time);
    let mut canvas = canvas.defocused(18.0 * scale);
    let place = close_on(v2(52.0, 4.0), 4.6 + 0.18 * time, width, height);
    let mut pen = Pen::new(&mut canvas, place, drawing);
    pen.weight = 0.62;
    let wind = Wind { time: held + 0.4, swing: 9.0, push: v2(26.0, -6.0), period: 2.4 };
    let look = v2(-7.0 * (1.0 - ease(1.2, 1.5, held)), -1.0);
    let pose = mira::Pose { open: blink(held, &[1.25]), gaze: look, wind, scene: Some(&scene), ..Default::default() };
    let mut cel = on_new_cel(&pen, |pen| mira::draw(pen, &pose));
    cel.tint(Paint::Linear {
        from: v2(width as f32 * 0.1, 0.0),
        to: v2(width as f32, height as f32 * 0.6),
        start: v3(0.86, 0.78, 0.74),
        end: v3(0.72, 0.62, 0.78),
    });
    canvas.over(&cel, 1.0);
    let grade = Grade { bloom: 0.6, bloom_from: 0.62, vignette: 0.3, grain: 0.012, saturation: 1.1, ..Grade::default() };
    finish(&canvas, &grade, (time * RATE) as i32)
}

/// Varnhagen's eyes with the fire in them.
pub fn varnhagen_eyes(time: f32, width: usize, height: usize) -> Vec<u8> {
    let drawing = drawing(time);
    let held = drawing as f32 * 2.0 / RATE;
    let fire = flicker(held);
    let scene = flames(held, 240, 135);

    let mut canvas = Canvas::new(width, height);
    canvas.flood(rgb(0x140a0a));
    let place = close_on(v2(2.0, 0.0), 3.5 + 0.14 * time, width, height);
    let mut pen = Pen::new(&mut canvas, place, drawing);
    pen.weight = 0.68;
    let look = v2(4.0 * ease(0.9, 1.2, held), 0.0);
    let pose = varnhagen::Pose { open: blink(held, &[0.95]) * (1.0 - 0.22 * ease(1.6, 2.4, held)), gaze: look, scene: Some(&scene), ..Default::default() };
    let mut cel = on_new_cel(&pen, |pen| varnhagen::draw(pen, &varnhagen::firelight(), &pose));
    let (left, right) = (v2(0.0, height as f32 * 0.7), v2(width as f32, height as f32 * 0.4));
    cel.tint(Paint::Linear { from: left, to: right, start: v3(1.05, 0.92, 0.82) * (0.80 + 0.24 * fire), end: v3(0.62, 0.52, 0.60) });
    canvas.over(&cel, 1.0);
    weather::specks(&mut canvas, time, 18, v2(30.0, -80.0), rgb(0xff8a3a) * 2.2, 2.6, 9);
    let grade = Grade { bloom: 0.5, bloom_from: 0.62, vignette: 0.7, grain: 0.024, contrast: 1.12, saturation: 0.94, ..Grade::default() };
    finish(&canvas, &grade, (time * RATE) as i32)
}

/// A small picture of an open fire, only seen mirrored in an eye.
fn flames(time: f32, width: usize, height: usize) -> Canvas {
    let mut canvas = Canvas::new(width, height);
    canvas.adjust(|x, y, _| {
        let (u, v) = (x / width as f32 - 0.5, 1.0 - y / height as f32);
        let lick = noise2(u * 9.0, v * 3.0 - time * 3.4, 3) * 0.7 + noise2(u * 21.0, v * 7.0 - time * 5.2, 4) * 0.3;
        let heat = smoothstep(0.42, 0.62, lick + 0.36 - v * 0.55 - u.abs() * 0.9);
        let color = rgb(0xff5a14).lerp(rgb(0xffe09a), smoothstep(0.3, 1.0, heat)) * (1.5 * heat);
        [color.x, color.y, color.z, 1.0]
    });
    canvas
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
    let speaking = if (0.6..1.9).contains(&held) || (2.6..4.0).contains(&held) { mouth(held) } else { 0.0 };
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
