//! People of the engine in the light of a film: evening, night and fire.

use crate::cast::people;
use crate::{backdrop, city, weather};
use genga::canvas::Paint;
use genga::figure::{self, Acting, Light, NAPE, Rim, SPINE};
use genga::form::Stance;
use genga::hair::Wind;
use genga::math::{Affine, V3, rgb, v2, v3};
use genga::pen::Pen;
use genga::post::{Grade, finish};

/// The sun stands low behind the city. Its light burns on every edge; the side toward the viewer lies in violet shade.
const SUNSET: Light = Light {
    toward: v3(-0.80, -0.22, 0.42),
    border: 0.16,
    key: v3(1.02, 0.74, 0.68),
    ambient: v3(0.66, 0.52, 0.80),
    sky: v3(1.25, 0.72, 0.86),
    rims: [
        Some(Rim { toward: v2(-1.0, -0.35), width: 2.6, color: v3(2.1, 0.85, 0.34) }),
        Some(Rim { toward: v2(0.8, -0.7), width: 2.2, color: v3(0.62, 0.52, 0.95) }),
    ],
    spill: 0.0,
};

/// One cold window light and the dark.
const NIGHT: Light = Light {
    toward: v3(-0.86, -0.30, 0.18),
    border: 0.22,
    key: v3(0.62, 0.76, 1.02),
    ambient: v3(0.13, 0.13, 0.26),
    sky: v3(0.62, 0.76, 1.02),
    rims: [
        Some(Rim { toward: v2(-1.0, -0.4), width: 2.0, color: v3(0.75, 1.0, 1.7) }),
        Some(Rim { toward: v2(1.0, -0.25), width: 2.8, color: v3(1.7, 0.10, 0.12) }),
    ],
    spill: 0.0,
};

pub fn lena_evening(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let mut plate = backdrop::evening(width, height);
    city::river(&mut plate, backdrop::water_line(backdrop::EVENING_VIEW, height), V3::splat(1.0), time);
    let mut scene = plate.resized(480, 270);
    scene.adjust(|_, _, p| [p[0] * 0.07, p[1] * 0.07, p[2] * 0.09, 1.0]);
    let mut canvas = plate.defocused(3.0 * scale);
    let place = Affine::scale(1.62 * scale, 1.62 * scale).then(Affine::translate(1090.0 * scale, 560.0 * scale));
    let acting = Acting {
        head: Stance { turn: 0.44, nod: -0.05, tilt: -0.07, pivot: NAPE },
        chest: Stance { turn: 0.10, nod: 0.0, tilt: 0.0, pivot: SPINE },
        open: 0.92,
        gaze: v2(-4.0, -1.0),
        mouth: 0.0,
        smile: 0.35,
        lead: 0.3,
        brows: v2(0.0, 0.3),
        wind: Wind { time: time + 0.4, swing: 34.0, push: v2(120.0, -46.0), period: 2.4 },
        scene: Some(&scene),
        costume: None,
    };
    figure::draw(&mut Pen::new(&mut canvas, place, 0), &people::lena(), &acting, &SUNSET);
    let grade = Grade { bloom: 0.55, bloom_from: 0.62, vignette: 0.22, grain: 0.012, saturation: 1.08, ..Grade::default() };
    finish(&canvas, &grade, 0)
}

pub fn reiji_night(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let city = backdrop::night_city(width, height);
    let scene = city.resized(480, 270);
    let mut canvas = city.defocused(14.0 * scale);
    weather::wet_glass(&mut canvas, &city.defocused(3.0 * scale), time, 1.0, 5);
    let mut canvas = canvas.defocused(1.6 * scale);
    let place = Affine::scale(1.62 * scale, 1.62 * scale).then(Affine::translate(1010.0 * scale, 520.0 * scale));
    let acting = Acting {
        head: Stance { turn: 0.50, nod: 0.13, tilt: 0.03, pivot: NAPE },
        chest: Stance { turn: 0.15, nod: 0.0, tilt: 0.0, pivot: SPINE },
        open: 0.88,
        gaze: v2(-5.0, -2.0),
        mouth: 0.0,
        smile: 0.0,
        lead: 0.3,
        brows: v2(0.25, 0.0),
        wind: Wind::STILL,
        scene: Some(&scene),
        costume: None,
    };
    figure::draw(&mut Pen::new(&mut canvas, place, 0), &people::kagami(), &acting, &NIGHT);
    let dark = Paint::Linear { from: v2(0.0, height as f32 * 0.55), to: v2(0.0, height as f32), start: V3::splat(1.0), end: rgb(0x8890b0) };
    canvas.tint(dark);
    let grade = Grade {
        bloom: 0.6,
        bloom_from: 0.6,
        vignette: 0.5,
        grain: 0.02,
        contrast: 1.12,
        shadows: v3(0.90, 0.97, 1.14),
        ..Grade::default()
    };
    finish(&canvas, &grade, 0)
}
