//! Scenes that stand beside the greatest scenes of anime: people who belong to the place around them.

use crate::cast::{people, studies};
use crate::portrait::{OPEN_BLOUSE, OPEN_JACKET, OPEN_SHIRT, Setting, held, set};
use crate::city::{self, Night};
use crate::{backdrop, weather};
use genga::canvas::Canvas;
use genga::figure::{Acting, Cloth, Collar, Light, Outfit, Panel, Person, Rim, light_edges};
use genga::garden::{Bark, Plant, Wood, beam, branch, clump, grass, pond, rings, thicket};
use genga::hair::{Wind, on_new_cel};
use genga::math::{Affine, V2, V3, hash, lerp, noise2, rgb, smoothstep, v2, v3};
use genga::pen::Pen;
use genga::post::{Grade, finish};
use genga::raster::{Nib, Path, smooth_curve};
use genga::sky::{Outlook, Sky, tower};

const LEAVES: Plant = Plant {
    tones: [rgb(0x0b2c24), rgb(0x175040), rgb(0x2f7a4c), rgb(0x62a852), rgb(0xb4da72)],
    leaf: 15.0,
    slim: 0.46,
    lit: 0.8,
    droop: 0.45,
};

/// A garden in the rain, seen from the bench of a small pavilion.
fn garden(width: usize, height: usize) -> Canvas {
    let s = height as f32 / 1080.0;
    let at = |x: f32, y: f32| v2(x * s, y * s);
    let area = |left: f32, top: f32, right: f32, bottom: f32| [left * s, top * s, right * s, bottom * s];
    let plant = |plant: Plant| Plant { leaf: plant.leaf * s, ..plant };
    let sun = v2(-0.35, -1.0);
    let mist = rgb(0xa9cdb8);
    let mut canvas = Canvas::new(width, height);
    canvas.adjust(|x, y, _| {
        let c = rgb(0xd8ecd6).lerp(rgb(0x8fbfa4), smoothstep(0.0, 0.55, y / height as f32) * lerp(0.7, 1.0, x / width as f32));
        [c.x, c.y, c.z, 1.0]
    });
    thicket(&mut canvas, area(-60.0, 190.0, 1980.0, 520.0), 120.0 * s, &plant(LEAVES.in_mist(mist, 0.72, 0.6)), sun, 3);
    canvas.veil(mist, |_, y| 0.35 * smoothstep(620.0 * s, 300.0 * s, y));
    thicket(&mut canvas, area(-60.0, 300.0, 860.0, 620.0), 135.0 * s, &plant(LEAVES.in_mist(mist, 0.40, 0.8)), sun, 11);
    thicket(&mut canvas, area(1150.0, 260.0, 1990.0, 620.0), 150.0 * s, &plant(LEAVES.in_mist(mist, 0.32, 0.85)), sun, 17);
    canvas.veil(mist, |_, y| 0.30 * smoothstep(420.0 * s, 620.0 * s, y));
    thicket(&mut canvas, area(-60.0, 520.0, 420.0, 660.0), 90.0 * s, &plant(Plant { lit: 0.6, ..LEAVES.in_mist(mist, 0.14, 0.9) }), sun, 23);
    pond(&mut canvas, 640.0 * s, v3(0.62, 0.80, 0.72), rgb(0xcfe8d6), 5);
    rings(&mut canvas, area(0.0, 660.0, 1920.0, 960.0), 90, rgb(0xd8efe0), 7);
    // The near bank with hydrangeas.
    let bush = plant(Plant { leaf: 30.0, slim: 0.62, lit: 0.62, droop: 0.35, ..LEAVES });
    thicket(&mut canvas, area(-60.0, 830.0, 1100.0, 1060.0), 150.0 * s, &bush, sun, 31);
    let petals = plant(Plant { tones: [rgb(0x2b3a78), rgb(0x4356a0), rgb(0x6a7fc8), rgb(0x9aa8e4), rgb(0xd0d6fa)], leaf: 17.0, slim: 0.85, lit: 0.9, droop: 0.0 });
    for (i, (x, y, size)) in [(120.0, 850.0, 58.0), (300.0, 800.0, 50.0), (430.0, 900.0, 62.0), (640.0, 830.0, 52.0), (780.0, 910.0, 60.0), (220.0, 960.0, 66.0)].into_iter().enumerate() {
        clump(&mut canvas, at(x, y), at(size, size * 0.82), &petals, sun, 400 + i as i32);
    }
    // The old tree and its branches over the water.
    let bark = Bark { dark: rgb(0x16231f), middle: rgb(0x35493c), lit: rgb(0x86a486) };
    branch(&mut canvas, &[at(150.0, 1100.0), at(190.0, 700.0), at(160.0, 380.0), at(230.0, -60.0)], 150.0 * s, 96.0 * s, &bark, -1.0, 2);
    branch(&mut canvas, &[at(190.0, 300.0), at(360.0, 170.0), at(600.0, 120.0), at(860.0, 150.0)], 46.0 * s, 10.0 * s, &bark, -1.0, 4);
    let near = plant(Plant { leaf: 27.0, slim: 0.44, lit: 0.72, droop: 0.7, ..LEAVES });
    thicket(&mut canvas, area(-60.0, -60.0, 960.0, 190.0), 130.0 * s, &near, sun, 41);
    // The pavilion.
    let wood = Wood { lit: rgb(0x5d7462), shade: rgb(0x1f2c28), line: rgb(0x111a18) };
    beam(&mut canvas, at(1690.0, 1100.0), at(1690.0, -20.0), 116.0 * s, &wood, 3);
    beam(&mut canvas, at(-20.0, 965.0), at(1940.0, 965.0), 74.0 * s, &wood, 5);
    beam(&mut canvas, at(-20.0, 1070.0), at(1940.0, 1070.0), 60.0 * s, &Wood { lit: rgb(0x34463c), ..wood }, 6);
    beam(&mut canvas, at(1940.0, 10.0), at(860.0, 28.0), 120.0 * s, &Wood { lit: rgb(0x2a3a34), shade: rgb(0x0e1614), line: rgb(0x070c0b) }, 8);
    canvas
}

/// A jacket leaves the whole front of the shirt free.
const WIDE_NECK: &str = "-150,244! 150,244! 140,330 80,470 0,560! -80,470 -140,330!";

const TWEED: Cloth = Cloth { lit: rgb(0x8c8f92), shade: rgb(0x6d6b74), deep: rgb(0x4d4b57), line: rgb(0x1c1a22), ribs: 0 };
const BLOUSE: Cloth = Cloth { lit: rgb(0xe8e6ea), shade: rgb(0xb8b4c2), deep: rgb(0x8f8b9d), line: rgb(0x33303c), ribs: 0 };

/// The shade of a roof in a green garden. The light comes from the wet leaves behind the person.
const GARDEN_SHADE: Light = Light {
    toward: v3(-0.86, -0.30, -0.12),
    border: 0.62,
    key: v3(0.22, 0.56, 0.38),
    ambient: v3(0.30, 0.33, 0.28),
    sky: v3(0.20, 0.42, 0.30),
    rims: [
        Some(Rim { toward: v2(-0.9, -0.5), width: 1.8, color: v3(0.40, 1.05, 0.62) }),
        Some(Rim { toward: v2(0.8, -0.5), width: 1.2, color: v3(0.16, 0.42, 0.28) }),
    ],
    spill: 0.9,
};

pub fn garden_rain(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let mut canvas = garden(width, height);
    let scene = canvas.resized(480, 270);
    canvas = canvas.defocused(2.2 * scale);
    weather::rain(&mut canvas, time, 300, V3::splat(0.55), 0.35, -0.05, 9);
    let jacket = [Panel { cloth: BLOUSE, ..OPEN_JACKET[0] }, Panel { cloth: TWEED, ..people::FRONT }];
    let person = Person {
        neck: people::WOMAN_NECK,
        outfit: Outfit { base: TWEED, neckline: WIDE_NECK, collar: Some(Collar { cloth: BLOUSE, ..OPEN_BLOUSE }), panels: Box::leak(Box::new(jacket)), folds: &[] },
        ..studies::shiori()
    };
    let (head, chest) = held(0.60, 0.08, 0.06);
    let acting = Acting { open: 0.80, gaze: v2(-7.0, 1.0), smile: 0.12, lead: 0.4, brows: v2(-0.25, 0.1), wind: Wind::STILL, scene: Some(&scene), ..Acting::calm(head, chest) };
    set(&mut canvas, &Setting { person: &person, light: &GARDEN_SHADE, middle: v2(1230.0, 470.0), zoom: 1.45, air: (rgb(0x9fd0b4), 0.07) }, &acting);
    weather::rain(&mut canvas, time, 40, V3::splat(0.8), 0.30, -0.05, 19);
    finish(&canvas, &Grade { bloom: 0.40, bloom_from: 0.80, vignette: 0.22, grain: 0.012, ..Grade::default() }, 0)
}

/// The last sun stands behind the man. His face lies in violet shade.
const DUSK: Light = Light {
    toward: v3(-0.92, -0.16, -0.20),
    border: 0.52,
    key: v3(1.45, 0.66, 0.36),
    ambient: v3(0.36, 0.26, 0.42),
    sky: v3(1.30, 0.62, 0.50),
    rims: [
        Some(Rim { toward: v2(-1.0, -0.25), width: 2.6, color: v3(2.3, 0.90, 0.30) }),
        Some(Rim { toward: v2(0.8, -0.7), width: 1.6, color: v3(0.50, 0.36, 0.80) }),
    ],
    spill: 1.0,
};

/// Clouds burn over a roof of the city, seen from low down.
fn roof_sky() -> Sky {
    let mut puffs = Vec::new();
    puffs.extend(tower(v3(-13.0, 1.6, 24.0), 7.0, 12.0, 3));
    puffs.extend(tower(v3(12.0, 1.6, 26.0), 8.0, 15.0, 5));
    puffs.extend(tower(v3(0.0, 1.6, 40.0), 9.0, 8.0, 14));
    puffs.extend(tower(v3(30.0, 1.6, 38.0), 9.0, 13.0, 27));
    Sky { sun: v3(-0.62, 0.10, 0.80).normalized(), puffs, ..backdrop::evening_sky() }
}

fn roof(width: usize, height: usize) -> Canvas {
    let s = height as f32 / 1080.0;
    let at = |x: f32, y: f32| v2(x * s, y * s);
    let mut canvas = backdrop::sky_plate("roof", &roof_sky(), Outlook { horizon: 1.02, focal: 0.80 }, 0.03, width, height);
    // Houses, tanks and wires stand black before the light.
    let dark = |far: f32| rgb(0x1a1230).lerp(rgb(0x8a4a68), far);
    for (row, (base, size, far)) in [(1010.0, 60.0, 0.55), (1040.0, 100.0, 0.25)].into_iter().enumerate() {
        let mut x = -40.0;
        let mut i = row as i32 * 100;
        while x < 1960.0 {
            let random = |k: i32| hash(i, k, 71);
            let (wide, tall) = (lerp(50.0, 170.0, random(1)), size * lerp(0.4, 1.9, random(2)));
            let top = base - tall;
            canvas.fill_path(&Path::rectangle(x * s, top * s, wide * s, 400.0 * s), dark(far), 1.0);
            canvas.fill_path(&Path::rectangle(x * s, top * s, 3.0 * s, 400.0 * s), rgb(0xffa060) * lerp(1.2, 0.8, far), 0.8);
            canvas.fill_path(&Path::rectangle(x * s, top * s, wide * s, 2.5 * s), rgb(0xff9a68), 0.7);
            if random(3) > 0.5 {
                let mast = x + wide * random(4);
                canvas.ink(&[at(mast, top), at(mast, top - 55.0 * random(5) - 15.0)], Nib::even(2.4 * s), dark(far), 1.0);
                canvas.ink(&[at(mast - 14.0, top - 20.0), at(mast + 14.0, top - 20.0)], Nib::even(1.8 * s), dark(far), 1.0);
            }
            for window in 0..(wide / 14.0) as i32 {
                if hash(window, i, 9) > 0.72 {
                    let y = top + 14.0 + 18.0 * (hash(window, i, 10) * 4.0).floor();
                    canvas.fill_path(&Path::rectangle((x + 8.0 + window as f32 * 13.0) * s, y * s, 6.0 * s, 8.0 * s), rgb(0xffd890) * 1.4, 0.9);
                }
            }
            x += wide + 8.0 * random(6);
            i += 1;
        }
    }
    canvas
}

pub fn roof_dusk(time: f32, width: usize, height: usize) -> Vec<u8> {
    let s = height as f32 / 1080.0;
    let at = |x: f32, y: f32| v2(x * s, y * s);
    let mut canvas = roof(width, height);
    let mut scene = canvas.resized(480, 270);
    scene.adjust(|_, _, p| [p[0] * 0.06, p[1] * 0.06, p[2] * 0.09, 1.0]);
    // The fence of the roof.
    let wire = rgb(0x20142e);
    for k in -10..48 {
        let x = k as f32 * 46.0;
        canvas.ink(&[at(x, 760.0), at(x + 330.0, 1090.0)], Nib::even(2.6 * s), wire, 0.9);
        canvas.ink(&[at(x + 330.0, 760.0), at(x, 1090.0)], Nib::even(2.6 * s), wire, 0.9);
    }
    for (y, wide) in [(758.0, 15.0), (1000.0, 9.0)] {
        canvas.ink(&[at(-10.0, y), at(1930.0, y)], Nib::even(wide * s), wire, 1.0);
        canvas.ink(&[at(-10.0, y - wide * 0.4), at(1930.0, y - wide * 0.4)], Nib::even(2.6 * s), rgb(0xffa060) * 1.3, 0.9);
    }
    for x in [250.0, 830.0, 1700.0] {
        canvas.ink(&[at(x, 700.0), at(x, 1090.0)], Nib::even(20.0 * s), wire, 1.0);
        canvas.ink(&[at(x - 8.0, 700.0), at(x - 8.0, 1090.0)], Nib::even(3.0 * s), rgb(0xffa060) * 1.3, 0.9);
    }
    for (from, to, sag) in [((-20.0, 90.0), (1940.0, 330.0), 120.0), ((-20.0, 130.0), (1940.0, 390.0), 130.0), ((-20.0, 300.0), (1940.0, 470.0), 90.0)] {
        let middle = at((from.0 + to.0) * 0.5, (from.1 + to.1) * 0.5 + sag);
        canvas.ink(&smooth_curve(&[at(from.0, from.1), middle, at(to.0, to.1)]), Nib::even(3.0 * s), wire, 0.95);
    }
    let shirt = [Panel { cloth: people::LINEN, ..OPEN_JACKET[0] }, Panel { cloth: people::WORSTED, ..people::FRONT }];
    let person = Person {
        neck: people::MAN_NECK,
        outfit: Outfit { base: people::WORSTED, neckline: WIDE_NECK, collar: Some(OPEN_SHIRT), panels: Box::leak(Box::new(shirt)), folds: &[] },
        ..studies::ren()
    };
    let (head, chest) = held(0.62, -0.10, -0.08);
    let acting = Acting {
        open: 0.78,
        gaze: v2(-7.0, -2.0),
        lead: -0.4,
        brows: v2(0.15, 0.0),
        wind: Wind { time: time + 0.4, swing: 9.0, push: v2(20.0, -4.0), period: 2.4 },
        scene: Some(&scene),
        ..Acting::calm(head, chest)
    };
    set(&mut canvas, &Setting { person: &person, light: &DUSK, middle: v2(1180.0, 520.0), zoom: 1.55, air: (rgb(0x9a5a8a), 0.05) }, &acting);
    finish(&canvas, &Grade { bloom: 0.55, bloom_from: 0.85, vignette: 0.25, grain: 0.014, ..Grade::default() }, 0)
}

/// The cold light of a city through a window at night, and a red sign in the room behind.
const CITY_NIGHT: Light = Light {
    toward: v3(0.92, -0.14, 0.02),
    border: 0.50,
    key: v3(0.24, 0.46, 0.74),
    ambient: v3(0.10, 0.12, 0.24),
    sky: v3(0.35, 0.62, 1.05),
    rims: [
        Some(Rim { toward: v2(1.0, -0.3), width: 2.2, color: v3(0.50, 1.05, 1.70) }),
        Some(Rim { toward: v2(-1.0, -0.4), width: 2.0, color: v3(1.30, 0.12, 0.42) }),
    ],
    spill: 0.9,
};

pub fn window_night(time: f32, width: usize, height: usize) -> Vec<u8> {
    let s = height as f32 / 1080.0;
    let at = |x: f32, y: f32| v2(x * s, y * s);
    let mut city = Canvas::new(width, height);
    city.adjust(|x, y, _| {
        let cloud = noise2(x / (420.0 * s), y / (120.0 * s), 7) * 0.6 + noise2(x / (150.0 * s), y / (50.0 * s), 8) * 0.4;
        let c = rgb(0x070b1e).lerp(rgb(0x2a2c62), smoothstep(0.0, 800.0 * s, y)).lerp(rgb(0x4a3a72), 0.5 * smoothstep(0.45, 0.75, cloud));
        [c.x, c.y, c.z, 1.0]
    });
    let night = Night {
        wall: rgb(0x0b1026),
        haze: rgb(0x3c4c9c),
        windows: [rgb(0xffd9a0), rgb(0xbfe0ff), rgb(0xffb070)],
        signs: [rgb(0xff3a78), rgb(0x3ad8ff), rgb(0xffa030)],
    };
    city::metropolis(&mut city, 1000.0, &night, 12);
    let scene = city.resized(480, 270);
    let mut canvas = city.defocused(1.6 * s);
    weather::wet_glass(&mut canvas, &city, time, 0.9, 5);
    // The dark frame of the window.
    let frame = |canvas: &mut Canvas, left: f32, top: f32, wide: f32, high: f32| {
        canvas.fill_path(&Path::rectangle(left * s, top * s, wide * s, high * s), rgb(0x080a18), 1.0);
    };
    frame(&mut canvas, -10.0, -10.0, 1940.0, 56.0);
    frame(&mut canvas, -10.0, 985.0, 1940.0, 110.0);
    frame(&mut canvas, 1500.0, -10.0, 44.0, 1100.0);
    frame(&mut canvas, -10.0, -10.0, 330.0, 1100.0);
    canvas.ink(&[at(1544.0, 40.0), at(1544.0, 990.0)], Nib::even(3.0 * s), rgb(0x5a8cd8), 0.9);
    canvas.ink(&[at(320.0, 985.0), at(1930.0, 985.0)], Nib::even(3.0 * s), rgb(0x4a78c8), 0.9);
    let person = Person { neck: people::WOMAN_NECK, ..studies::aoi() };
    let (head, chest) = held(-1.02, 0.05, 0.04);
    let acting = Acting { open: 0.72, gaze: v2(6.0, 1.0), lead: 0.3, brows: v2(-0.35, 0.0), scene: Some(&scene), ..Acting::calm(head, chest) };
    set(&mut canvas, &Setting { person: &person, light: &CITY_NIGHT, middle: v2(760.0, 490.0), zoom: 1.55, air: (rgb(0x24366e), 0.10) }, &acting);
    finish(&canvas, &Grade { bloom: 0.60, bloom_from: 0.60, vignette: 0.40, grain: 0.018, contrast: 1.10, ..Grade::default() }, 0)
}

/// People far away, drawn by hand from behind. The origin lies at the crown, and 760 units reach to the ground.
struct Passerby {
    /// Shapes from the back to the front with the colours they have in light and in shade.
    parts: &'static [(&'static str, V3, V3)],
    /// Shapes that always lie in the shade, drawn over the parts, as "number of the part".
    shades: &'static [(usize, &'static str)],
    lines: &'static [&'static str],
}

const WOMAN_FROM_BEHIND: Passerby = Passerby {
    parts: &[
        ("6,560! 50,560! 47,640 42,718 44,742! 14,742! 15,718 9,640", rgb(0xe8bda6), rgb(0x9a6f7c)),
        ("-50,560! -6,560! -9,640 -13,716 -12,742! -42,742! -41,716 -47,640", rgb(0xe8bda6), rgb(0x9a6f7c)),
        ("10,730! 48,730! 53,752 46,762 12,762 8,752", rgb(0x5a3a34), rgb(0x2e1e2a)),
        ("-46,730! -8,730! -6,752 -10,762 -44,762 -51,752", rgb(0x5a3a34), rgb(0x2e1e2a)),
        ("-44,330! 44,330! 66,420 112,560 120,604! 70,590 20,612 -30,592 -72,600! -70,500 -58,410", rgb(0xf4efe6), rgb(0x9aa0c6)),
        ("-16,96! 16,96! 20,132 62,140 76,168 70,250 48,336! 0,344 -48,336! -70,250 -76,168 -62,140 -20,132", rgb(0xf4efe6), rgb(0x9aa0c6)),
        ("60,142! 80,156 96,230 100,310 104,372 100,396 90,398 86,372 78,310 66,240", rgb(0xf0c8b0), rgb(0xa87a86)),
        ("-60,142! -82,156 -104,214 -96,268 -60,300 -30,304! -34,284 -66,268 -76,226 -62,200", rgb(0xf0c8b0), rgb(0xa87a86)),
        ("0,-14 34,0 48,34 46,72 62,120 96,164 150,196! 120,200 160,232! 104,226 116,262! 66,226 40,246! 26,204 4,226! -18,196 -34,206! -44,150 -46,72 -46,30 -32,0", rgb(0x6a4636), rgb(0x2e2034)),
    ],
    shades: &[
        (4, "10,340! 44,330! 66,420 112,560 120,604! 70,590 40,604! 34,500"),
        (5, "14,140! 62,140 76,168 70,250 48,336! 14,342! 26,250"),
        (8, "8,-10! 34,0 48,34 46,72 62,120 96,164 150,196! 120,200 160,232! 104,226 116,262! 66,226 40,246! 26,190 20,100"),
    ],
    lines: &["-20,350 -34,450 -46,560", "6,352 10,460 4,580", "30,350 50,450 74,560", "10,20 24,70 34,140 60,190", "-16,20 -20,80 -12,150 -4,200"],
};

const MAN_FROM_BEHIND: Passerby = Passerby {
    parts: &[
        ("4,420! 56,420! 58,560 52,690 56,742! 14,742! 14,690 8,560", rgb(0x55607e), rgb(0x2a2c4c)),
        ("-56,420! -4,420! -8,560 -20,690 -20,742! -62,742! -58,690 -60,560", rgb(0x55607e), rgb(0x2a2c4c)),
        ("12,734! 58,734! 64,754 56,764 14,764 10,752", rgb(0x3a2e34), rgb(0x1c1826)),
        ("-64,734! -18,734! -16,752 -20,764 -62,764 -70,754", rgb(0x3a2e34), rgb(0x1c1826)),
        ("-20,92! 20,92! 24,126 80,138 98,176 88,290 66,436! 0,446 -66,436! -88,290 -98,176 -80,138 -24,126", rgb(0xf6f2ec), rgb(0x9aa0c8)),
        ("80,140! 104,160 116,250 114,340 104,420! 72,420! 84,340 86,250 74,190", rgb(0xf6f2ec), rgb(0x9aa0c8)),
        ("-80,140! -104,160 -116,250 -114,340 -104,420! -72,420! -84,340 -86,250 -74,190", rgb(0xf6f2ec), rgb(0x9aa0c8)),
        ("-19,70! 19,70! 20,112 0,122 -20,112", rgb(0xe6b698), rgb(0x9a6a74)),
        ("0,-12 34,-2 46,30 58,26! 48,52 60,66! 42,74 34,96! 22,84 14,102! 0,88 -14,102! -22,84 -36,94! -44,66 -56,60! -46,34 -52,14! -36,0", rgb(0x3e3a48), rgb(0x1c1a2c)),
    ],
    shades: &[
        (0, "30,420! 56,420! 58,560 52,690 56,742! 34,742! 34,600"),
        (1, "-26,420! -4,420! -8,560 -20,690 -20,742! -38,742! -34,600"),
        (4, "20,130! 80,138 98,176 88,290 66,436! 22,442! 40,300 34,200"),
        (5, "92,150! 104,160 116,250 114,340 104,420! 88,420! 100,300"),
        (8, "10,-8! 34,-2 46,30 58,26! 48,52 60,66! 42,74 34,96! 22,84 14,102! 8,60"),
    ],
    lines: &["-4,140 -2,260 0,440", "-62,190 -52,300 -56,430", "62,190 56,300 58,430", "-40,150 -52,176", "40,150 52,176"],
};

fn stand(canvas: &mut Canvas, who: &Passerby, ground: V2, tall: f32, light: &Light) {
    let scale = tall / 760.0;
    let place = Affine::translate(0.0, -760.0).then(Affine::scale(scale, scale)).then(Affine::translate(ground.x, ground.y));
    let pen = Pen::new(canvas, place, 0);
    let mut cel = on_new_cel(&pen, |pen| {
        for (i, (shape, lit, shade)) in who.parts.iter().enumerate() {
            let area = pen.fill(shape, *lit * light.key);
            for (_, dark) in who.shades.iter().filter(|(part, _)| *part == i) {
                pen.fill_inside(dark, *shade * light.ambient, &area);
            }
            let outline = pen.path(shape).contours.concat();
            let outline: Vec<V2> = outline.iter().chain(outline.first()).copied().collect();
            pen.canvas.ink(&outline, Nib::even((3.2 * scale).max(0.9)), *shade * light.ambient * 0.35, 1.0);
        }
        for line in who.lines {
            pen.ink(line, Nib::tapered(3.0), rgb(0x3a3458));
        }
    });
    light_edges(&mut cel, light, scale * 2.0);
    canvas.over(&cel, 1.0);
}

const NOON: Light = Light {
    toward: v3(-0.6, -0.7, 0.3),
    border: 0.1,
    key: v3(1.05, 1.0, 0.92),
    ambient: v3(0.72, 0.80, 0.98),
    sky: v3(1.0, 1.0, 1.0),
    rims: [Some(Rim { toward: v2(-0.7, -0.7), width: 2.0, color: v3(1.0, 0.95, 0.7) }), None],
    spill: 0.0,
};

fn summer_sky() -> Sky {
    let mut puffs = Vec::new();
    puffs.extend(tower(v3(9.0, 1.4, 24.0), 9.0, 15.0, 5));
    puffs.extend(tower(v3(24.0, 1.3, 30.0), 9.0, 9.0, 9));
    puffs.extend(tower(v3(-16.0, 1.3, 40.0), 8.0, 5.0, 14));
    puffs.extend(tower(v3(-34.0, 1.3, 46.0), 9.0, 8.0, 21));
    puffs.extend(tower(v3(-6.0, 7.0, 18.0), 2.6, 0.6, 31));
    Sky {
        sun: v3(-0.62, 0.72, 0.10).normalized(),
        sunlight: rgb(0xfff4dc) * 1.9,
        gradient: vec![(0.0, rgb(0xbfe6f4)), (0.10, rgb(0x86cbee)), (0.30, rgb(0x3f94dc)), (0.62, rgb(0x1a5cb8)), (1.0, rgb(0x0c3a8c))],
        halo: rgb(0xfff0d0) * 0.2,
        puffs,
        base: 1.3,
        ambient_high: rgb(0x9cc4ee) * 0.85,
        ambient_low: rgb(0x9ab4d8) * 0.55,
        veil: 0.25,
        veil_color: rgb(0xffffff),
        haze: 110.0,
        seed: 11,
    }
}

/// Two people on a hill in summer. The sky is larger than everything.
pub fn meadow_noon(_time: f32, width: usize, height: usize) -> Vec<u8> {
    let s = height as f32 / 1080.0;
    let at = |x: f32, y: f32| v2(x * s, y * s);
    let area = |left: f32, top: f32, right: f32, bottom: f32| [left * s, top * s, right * s, bottom * s];
    let sun = v2(-0.6, -0.8);
    let mut canvas = backdrop::sky_plate("summer", &summer_sky(), Outlook { horizon: 0.80, focal: 0.72 }, 0.0, width, height);
    // Hills one behind the other, each greener than the last.
    for (row, (base, rise, color)) in [(860.0, 90.0, rgb(0x86b4d0)), (880.0, 70.0, rgb(0x5f9ab0)), (905.0, 60.0, rgb(0x4a8a78))].into_iter().enumerate() {
        let mut outline: Vec<V2> = (0..=96).map(|k| k as f32 * 20.0).map(|x| at(x, base - rise * noise2(x / 330.0, 2.0, 50 + row as i32) - 18.0 * noise2(x / 60.0, 5.0, 60 + row as i32))).collect();
        outline.extend([at(1940.0, 1100.0), at(-20.0, 1100.0)]);
        canvas.fill_path(&Path::polygon(outline), color, 1.0);
    }
    let wood = Plant { leaf: 6.0 * s, slim: 0.6, lit: 0.8, droop: 0.2, ..LEAVES };
    thicket(&mut canvas, area(-20.0, 868.0, 1940.0, 915.0), 34.0 * s, &wood.in_mist(rgb(0x7ab0c0), 0.35, 1.0), sun, 71);
    // The near hill.
    let hill = |x: f32| 905.0 - 70.0 * smoothstep(200.0, 1000.0, x) * smoothstep(1960.0, 1250.0, x) + 6.0 * noise2(x / 90.0, 1.0, 5);
    let mut outline: Vec<V2> = (-1..=97).map(|k| k as f32 * 20.0).map(|x| at(x, hill(x))).collect();
    outline.extend([at(1960.0, 1100.0), at(-40.0, 1100.0)]);
    let ground = canvas.mask(&Path::polygon(outline));
    canvas.fill(&ground, genga::canvas::Paint::Linear { from: at(0.0, 830.0), to: at(0.0, 1080.0), start: rgb(0x8cc850), end: rgb(0x2f7a3c) }, 1.0);
    let greens = [rgb(0x1d5a38), rgb(0x2f7a3e), rgb(0x55a048), rgb(0x8cca54), rgb(0xcdea80)];
    for k in 0..24 {
        let x = k as f32 * 82.0 - 20.0;
        let top = hill(x + 40.0);
        grass(&mut canvas, area(x - 20.0, top - 2.0, x + 100.0, top + 60.0), [13.0 * s, 26.0 * s], 700, &greens[2..], 0.35, 80 + k);
    }
    stand(&mut canvas, &MAN_FROM_BEHIND, at(1010.0, 872.0), 272.0 * s, &NOON);
    stand(&mut canvas, &WOMAN_FROM_BEHIND, at(1145.0, 868.0), 250.0 * s, &NOON);
    grass(&mut canvas, area(-20.0, 862.0, 1940.0, 1000.0), [16.0 * s, 70.0 * s], 9000, &greens, 0.4, 120);
    grass(&mut canvas, area(-20.0, 1000.0, 1940.0, 1130.0), [70.0 * s, 150.0 * s], 3600, &greens, 0.45, 140);
    // Flowers between the blades.
    for i in 0..170 {
        let random = |k: i32| hash(i, k, 33);
        let near = random(1);
        let place = at(random(2) * 1920.0, lerp(880.0, 1070.0, near));
        let size = lerp(2.4, 9.0, near * near) * s;
        let color = [rgb(0xffffff), rgb(0xfff0a0), rgb(0xf6b8d8)][(random(3) * 2.99) as usize];
        for petal in 0..5 {
            let turn = petal as f32 * 1.257 + random(4);
            canvas.fill_path(&Path::ellipse(place + v2(turn.cos(), turn.sin() * 0.7) * size * 0.7, size * 0.55, size * 0.42), color, 1.0);
        }
        canvas.fill_path(&Path::ellipse(place, size * 0.36, size * 0.28), rgb(0xe8a030), 1.0);
    }
    // A tree at the edge frames the view and throws its shade over the grass.
    let bark = Bark { dark: rgb(0x2a2430), middle: rgb(0x5a4a48), lit: rgb(0xa88a6c) };
    canvas.multiply(&ground.clone().inside(&canvas.mask(&Path::ellipse(at(90.0, 1010.0), 560.0 * s, 92.0 * s)).softened(8.0 * s)), v3(0.42, 0.52, 0.72), 0.85);
    branch(&mut canvas, &[at(60.0, 1090.0), at(110.0, 760.0), at(70.0, 420.0), at(130.0, -40.0)], 130.0 * s, 74.0 * s, &bark, -1.0, 2);
    branch(&mut canvas, &[at(86.0, 420.0), at(230.0, 270.0), at(430.0, 190.0), at(640.0, 210.0)], 44.0 * s, 9.0 * s, &bark, -1.0, 4);
    let crown = Plant { tones: [rgb(0x12402e), rgb(0x1f6238), rgb(0x3f8c3e), rgb(0x7ec04c), rgb(0xd2ee7c)], leaf: 24.0 * s, slim: 0.5, lit: 0.85, droop: 0.4 };
    thicket(&mut canvas, area(-60.0, -80.0, 640.0, 330.0), 130.0 * s, &crown, sun, 91);
    finish(&canvas, &Grade { bloom: 0.35, bloom_from: 0.85, vignette: 0.14, grain: 0.008, saturation: 1.05, ..Grade::default() }, 0)
}
