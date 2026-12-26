//! Scenes that stand beside the greatest scenes of anime: people who belong to the place around them.

use crate::cast::{costumes, keys};
use crate::city::{self, Night};
use crate::{backdrop, weather};
use genga::canvas::Canvas;
use genga::costume::Costume;
use genga::figure::{Light, Rim, light_edges};
use genga::garden::{Bark, Plant, Wood, beam, branch, clump, grass, pond, rings, thicket};
use genga::hair::on_new_cel;
use genga::math::{Affine, V2, V3, hash, lerp, noise2, rgb, smoothstep, v2, v3};
use genga::pen::Pen;
use genga::post::{Grade, finish};
use genga::raster::{Nib, Path, smooth_curve};
use genga::sky::{Outlook, Sky, tower};
use genga::visage::{self, Pose, Visage};

/// How a person stands in a finished picture. `middle` is the place between the eyes, for a picture 1080 high.
struct Setting<'a> {
    light: &'a Light,
    middle: V2,
    zoom: f32,
    pose: Pose,
    /// The air between the viewer and the person, and how much of it there is, 0..1. It gives dark clothes and hair the
    /// colour of the place.
    air: (V3, f32),
}

fn stage(canvas: &mut Canvas, setting: &Setting, visage: &Visage, costume: &Costume, scene: Option<&Canvas>) {
    let scale = canvas.height as f32 / 1080.0;
    let place = Affine::scale(setting.zoom * scale, setting.zoom * scale).then(Affine::translate(setting.middle.x * scale, setting.middle.y * scale));
    let mut pen = Pen::new(canvas, place, 0);
    pen.weight = (1.7 / setting.zoom).clamp(0.6, 1.0);
    let mut cel = on_new_cel(&pen, |pen| visage::draw(pen, visage, &setting.pose, Some(costume), setting.light, scene));
    let (air, amount) = setting.air;
    let height = cel.height as f32;
    cel.adjust(|_, y, p| {
        // Near the ground the air is thicker.
        let amount = amount * lerp(0.6, 1.4, y / height);
        let mixed = |value: f32, air: f32| lerp(value, air * p[3], amount);
        [mixed(p[0], air.x), mixed(p[1], air.y), mixed(p[2], air.z), p[3]]
    });
    canvas.over(&cel, 1.0);
}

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

/// The shade of a roof in a green garden. The light comes from the wet leaves behind the person.
const GARDEN_SHADE: Light = Light {
    toward: v3(-0.86, -0.30, -0.12),
    border: 0.62,
    key: v3(0.60, 0.92, 0.66),
    ambient: v3(0.44, 0.50, 0.44),
    sky: v3(0.36, 0.62, 0.46),
    rims: [
        Some(Rim { toward: v2(-0.9, -0.5), width: 1.8, color: v3(0.40, 1.05, 0.62) }),
        Some(Rim { toward: v2(0.8, -0.5), width: 1.2, color: v3(0.16, 0.42, 0.28) }),
    ],
    spill: 0.9,
};

/// Drops fall into an open hand, burst and run off its edge.
fn caught_rain(canvas: &mut Canvas, palm: V2, s: f32) {
    let light = rgb(0xe4fff0) * 1.2;
    for i in 0..11 {
        let random = |k: i32| hash(i, k, 61);
        let from = palm + v2((random(1) - 0.5) * 170.0, -60.0 - 330.0 * random(2)) * s;
        canvas.ink(&[from, from + v2(-1.5, 30.0 + 34.0 * random(3)) * s], Nib::new(3.0 * s, 0.1, 0.9), light, 0.9);
    }
    for (x, y, burst) in [(-30.0, 2.0, 1.0), (30.0, -6.0, 0.7)] {
        let at = palm + v2(x, y) * s;
        for k in 0..5 {
            let random = |n: i32| hash(k, n, 62 + x as i32);
            let angle = lerp(-2.75, -0.40, (k as f32 + 0.2 + 0.6 * random(1)) / 5.0);
            let direction = v2(angle.cos(), angle.sin());
            let reach = lerp(18.0, 50.0, random(2)) * burst;
            canvas.ink(&[at + direction * (reach * 0.3 * s), at + direction * (reach * s)], Nib::new(2.6 * s, 0.7, 0.2), light, 0.9);
            let size = lerp(1.6, 3.6, random(3)) * burst * s;
            canvas.fill_path(&Path::ellipse(at + direction * ((reach + lerp(8.0, 20.0, random(4))) * s), size, size * 1.2), light, 0.95);
        }
    }
    for (x, y) in [(-46.0, 58.0), (6.0, 96.0), (52.0, 74.0)] {
        let at = palm + v2(x, y) * s;
        canvas.fill_path(&Path::ellipse(at, 3.0 * s, 4.6 * s), light, 0.85);
        canvas.ink(&[at - v2(0.0, 14.0) * s, at], Nib::new(2.4 * s, 0.1, 1.0), light, 0.6);
    }
}

pub fn garden_rain(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let mut canvas = garden(width, height);
    let scene = canvas.resized(480, 270);
    canvas = canvas.defocused(1.2 * scale);
    weather::rain(&mut canvas, time, 300, V3::splat(0.55), 0.35, -0.05, 9);
    let setting = Setting {
        light: &GARDEN_SHADE,
        middle: v2(1300.0, 400.0),
        zoom: 1.08,
        pose: Pose { shift: v2(-62.0, 14.0), tilt: -0.10, size: 0.96, mirrored: false },
        air: (rgb(0x9fd0b4), 0.04),
    };
    stage(&mut canvas, &setting, &keys::SHIORI_SMILING, &costumes::TRENCH, Some(&scene));
    caught_rain(&mut canvas, v2(530.0, 706.0) * scale, scale);
    finish(&canvas, &Grade { bloom: 0.40, bloom_from: 0.80, vignette: 0.22, grain: 0.012, ..Grade::default() }, 0)
}

/// The last sun stands behind the man. His face lies in violet shade.
const DUSK: Light = Light {
    toward: v3(-0.92, -0.16, -0.20),
    border: 0.52,
    key: v3(1.45, 0.76, 0.46),
    ambient: v3(0.62, 0.48, 0.66),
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
    let gradient = vec![(0.0, rgb(0xffc48a)), (0.08, rgb(0xf5a08e)), (0.22, rgb(0xb88ab4)), (0.45, rgb(0x7476b4)), (0.72, rgb(0x46508e)), (1.0, rgb(0x2a3468))];
    Sky { sun: v3(-0.62, 0.10, 0.80).normalized(), gradient, puffs, ..backdrop::evening_sky() }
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

pub fn roof_dusk(_time: f32, width: usize, height: usize) -> Vec<u8> {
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
    let setting = Setting {
        light: &DUSK,
        middle: v2(1200.0, 410.0),
        zoom: 1.08,
        pose: Pose { shift: v2(-62.0, 8.0), tilt: -0.06, size: 0.94, mirrored: false },
        air: (rgb(0x9a5a8a), 0.05),
    };
    stage(&mut canvas, &setting, &keys::REN_AHEAD, &costumes::WINDY_SUIT, Some(&scene));
    finish(&canvas, &Grade { bloom: 0.55, bloom_from: 0.85, vignette: 0.25, grain: 0.014, saturation: 0.86, ..Grade::default() }, 0)
}

/// The cold light of a city through a window at night, and a red sign in the room behind.
const CITY_NIGHT: Light = Light {
    toward: v3(0.92, -0.14, 0.02),
    border: 0.50,
    key: v3(0.44, 0.66, 0.98),
    ambient: v3(0.24, 0.26, 0.46),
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
    let setting = Setting {
        light: &CITY_NIGHT,
        middle: v2(800.0, 500.0),
        zoom: 1.62,
        pose: Pose { shift: v2(-62.0, 14.0), tilt: 0.05, size: 0.96, mirrored: true },
        air: (rgb(0x24366e), 0.10),
    };
    stage(&mut canvas, &setting, &keys::AOI_CRYING, &costumes::KNITWEAR, Some(&scene));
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

const COTTON: (V3, V3) = (rgb(0xf6f1e8), rgb(0x98a2ca));
const TAN: (V3, V3) = (rgb(0xecc3a8), rgb(0xa27684));

/// She has put her weight on the right leg and holds her hat against the wind.
const WOMAN_FROM_BEHIND: Passerby = Passerby {
    parts: &[
        ("-20,540! 18,540! 22,610 16,660 20,716 22,740! -6,742! -10,700 -20,640", TAN.0, TAN.1),
        ("26,540! 62,540! 58,610 66,664 58,716 60,742! 34,742! 34,700 26,640", TAN.0, TAN.1),
        ("-12,730! 24,728! 28,750 20,762 -10,762 -16,750", rgb(0x7a4a3c), rgb(0x3a2430)),
        ("30,730! 62,730! 68,752 60,763 32,763 28,750", rgb(0x7a4a3c), rgb(0x3a2430)),
        // The dress swings to the right.
        ("-34,318! 0,326 40,314! 66,392 108,476 168,548 196,586! 150,584 112,606 70,590 28,610 -10,592 -52,602! -58,520 -50,420", COTTON.0, COTTON.1),
        ("-52,150! -20,136 24,134 56,146! 62,196 50,256 40,316! 2,328 -36,320! -46,262 -58,200", COTTON.0, COTTON.1),
        // The left arm hangs down, the right one reaches to the hat.
        ("-54,148! -70,166 -82,232 -90,300 -96,366 -100,398 -92,412 -82,400 -74,360 -66,300 -54,226!", TAN.0, TAN.1),
        ("50,144! 74,150 104,126 118,92 104,60 82,30 66,18! 56,26 60,38! 78,64 88,92 78,114 56,130!", TAN.0, TAN.1),
        ("4,20! 34,24 44,56 46,100 66,146 104,190 158,226! 124,226 146,262! 100,250 98,280! 62,250 34,268! 26,236 2,250! -18,226 -34,236! -44,180 -42,110 -40,56 -30,26!", rgb(0x6e4836), rgb(0x30223a)),
        // The hat.
        ("-88,38! -60,26 -34,22 -30,-6 -14,-26 10,-30 32,-20 40,4 42,20 66,20 92,28! 70,42 30,50 -20,52 -64,48", rgb(0xf0d8a0), rgb(0xa88a78)),
        ("-34,14! 0,20 41,8! 42,20 0,32 -34,26!", rgb(0x8a3a44), rgb(0x4c2438)),
    ],
    shades: &[
        (0, "4,540! 18,540! 22,610 16,660 20,716 22,740! 8,741! 6,660"),
        (1, "46,540! 62,540! 58,610 66,664 58,716 60,742! 48,742! 50,660"),
        (4, "-34,318! 0,326 40,314! 44,336 0,344 -36,336!"),
        (4, "20,346! 40,330! 66,392 108,476 168,548 196,586! 150,584 112,606! 80,540 50,460"),
        (4, "-20,360! -14,440 -20,520 -30,600! -10,592! 0,500 -4,420"),
        (5, "26,250! 60,200! 50,256 40,316! 10,326! 22,290"),
        (6, "-66,300! -54,226! -60,170! -66,230 -78,310 -88,390! -74,360"),
        (8, "14,30! 34,24 44,56 46,100 66,146 104,190 158,226! 124,226 146,262! 100,250 98,280! 62,250 34,268! 40,220 22,150 14,90"),
        (9, "-64,48! -20,52 30,50 70,42 92,28! 40,38 -20,40"),
    ],
    lines: &["-6,350 -16,450 -26,590", "20,350 40,450 72,586", "36,336 80,440 140,570", "8,60 14,120 34,190 70,236", "-14,60 -16,130 -6,200 8,236", "28,60 34,120 60,180 104,216"],
};

/// He stands with his hands in his pockets and one leg relaxed.
const MAN_FROM_BEHIND: Passerby = Passerby {
    parts: &[
        ("6,410! 60,404! 66,500 58,590 60,680 64,742! 26,744! 22,660 12,560", rgb(0x55607e), rgb(0x282a4a)),
        ("-58,404! -2,410! -4,520 -22,600 -34,680 -36,742! -76,740! -72,670 -64,580 -66,490", rgb(0x55607e), rgb(0x282a4a)),
        ("22,734! 64,734! 72,754 62,765 26,765 18,752", rgb(0x4a3a3a), rgb(0x1e1a2a)),
        ("-78,732! -36,734! -34,752 -42,765 -84,763 -92,752", rgb(0x4a3a3a), rgb(0x1e1a2a)),
        ("-16,100! 18,100! 26,124 58,136 82,152! 78,230 66,320 70,414! 30,430 -20,428 -66,414! -64,320 -78,230 -84,154! -58,136 -24,124", COTTON.0, COTTON.1),
        // Elbows point outward, the hands are in the pockets.
        ("70,144! 94,166 112,226 124,288 110,346 84,398 64,416! 50,398! 72,358 86,300 76,240 62,190", COTTON.0, COTTON.1),
        ("-72,146! -98,168 -114,228 -126,290 -112,348 -86,398 -66,416! -52,398! -72,356 -88,300 -78,240 -64,190", COTTON.0, COTTON.1),
        ("-20,84! 22,84! 24,114 2,122 -22,114", TAN.0, TAN.1),
        ("-6,-24 24,-26 48,-8 60,18 60,44 72,58! 56,62 52,84! 42,80 32,104! 22,96 12,112! 2,98 -14,108! -22,92 -36,98! -42,82 -50,78! -54,52 -56,24 -46,-4 -26,-20", rgb(0x3e3a48), rgb(0x1a182c)),
    ],
    shades: &[
        (0, "36,408! 60,404! 66,500 58,590 60,680 64,742! 46,743! 44,640 46,520"),
        (0, "6,410! 24,410! 20,480 24,560 12,560!"),
        (1, "-24,410! -2,410! -4,520 -22,600 -34,680 -36,742! -52,741! -50,660 -34,560"),
        (4, "28,126! 58,136 82,152! 78,230 66,320 70,414! 30,430! 48,340 42,240"),
        (4, "-66,414! -20,428 30,430 70,414! 66,396 20,408 -30,406 -66,394!"),
        (4, "-30,150! -10,200 -14,280 -26,340! -20,270 -26,210"),
        (5, "96,180! 112,226 124,288 110,346 84,398 64,416! 58,408! 88,350 104,290"),
        (6, "-66,300! -88,300! -78,240 -64,190! -84,240 -98,300 -84,356 -62,400! -52,398! -72,356"),
        (8, "16,-26! 48,-8 60,18 60,44 72,58! 56,62 52,84! 42,80 32,104! 22,96 12,112! 4,80 16,50 24,14"),
    ],
    lines: &["0,132 2,260 0,400", "-40,140 -46,166", "42,140 50,166", "-54,360 -40,380 -24,388", "2,420 0,470"],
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
fn meadow(width: usize, height: usize, people: bool) -> Canvas {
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
    if people {
        stand(&mut canvas, &MAN_FROM_BEHIND, at(1000.0, 878.0), 330.0 * s, &NOON);
        stand(&mut canvas, &WOMAN_FROM_BEHIND, at(1150.0, 874.0), 306.0 * s, &NOON);
    }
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
    canvas
}

fn summer_grade() -> Grade {
    Grade { bloom: 0.35, bloom_from: 0.85, vignette: 0.14, grain: 0.008, saturation: 0.80, ..Grade::default() }
}

pub fn meadow_noon(_time: f32, width: usize, height: usize) -> Vec<u8> {
    finish(&meadow(width, height, true), &summer_grade(), 0)
}

/// The sun stands high behind the woman. Sky and grass fill the shade with light.
const SUMMER_SHADE: Light = Light {
    toward: v3(-0.7, -0.6, -0.2),
    border: 0.5,
    key: v3(1.25, 1.04, 0.80),
    ambient: v3(0.92, 0.88, 0.88),
    sky: v3(1.0, 1.02, 1.1),
    rims: [
        Some(Rim { toward: v2(-0.7, -0.7), width: 2.2, color: v3(1.5, 1.30, 0.85) }),
        Some(Rim { toward: v2(0.8, -0.5), width: 1.4, color: v3(0.50, 0.62, 0.85) }),
    ],
    spill: 0.6,
};

/// She laughs, and the wind carries petals through the picture.
pub fn laughter(_time: f32, width: usize, height: usize) -> Vec<u8> {
    let s = height as f32 / 1080.0;
    let mut canvas = meadow(width, height, false).defocused(2.6 * s);
    // Late sun from the upper left warms the air in front of the sky and the grass.
    canvas.tint(v3(1.10, 0.99, 0.86));
    canvas.veil(rgb(0xffdcae), |x, y| lerp(0.10, 0.56, smoothstep(1400.0 * s, 0.0, v2(x, y * 1.3).length())));
    let petal = |canvas: &mut Canvas, place: V2, long: f32, i: i32, seed: i32| {
        let random = |k: i32| hash(i, k, seed);
        let turn = random(3) * std::f32::consts::TAU;
        let along = v2(turn.cos(), turn.sin()) * (long * s);
        let across = along.perpendicular() * lerp(0.25, 0.55, random(5));
        let outline = smooth_curve(&[place - along, place + across, place + along * 0.8, place + along * 0.6 - across * 0.4, place - across, place - along]);
        canvas.fill_path(&Path::polygon(outline), rgb(0xfff2f4).lerp(rgb(0xf4a8c0), random(6)), 0.95);
    };
    for i in 0..46 {
        let random = |k: i32| hash(i, k, 41);
        petal(&mut canvas, v2(random(1) * 1920.0, random(2) * 1080.0) * s, lerp(4.0, 10.0, random(4)), i, 41);
    }
    let setting = Setting {
        light: &SUMMER_SHADE,
        middle: v2(930.0, 520.0),
        zoom: 1.62,
        pose: Pose { shift: v2(-62.0, 10.0), tilt: 0.10, size: 0.98, mirrored: false },
        air: (rgb(0xe8dcc8), 0.02),
    };
    stage(&mut canvas, &setting, &keys::AOI_LAUGHING, &costumes::SUMMER_BLOUSE, None);
    // The near ones leave the face free.
    for (i, (x, y)) in [(210.0, 150.0), (420.0, 480.0), (300.0, 860.0), (560.0, 90.0), (1500.0, 820.0), (1690.0, 260.0), (1320.0, 980.0)].into_iter().enumerate() {
        petal(&mut canvas, v2(x, y) * s, 13.0 + 1.8 * i as f32, i as i32, 57);
    }
    finish(&canvas, &Grade { saturation: 0.84, ..summer_grade() }, 0)
}

/// Lightning on the left, and the grey light of a storm everywhere else.
const LIGHTNING: Light = Light {
    toward: v3(-0.9, -0.3, -0.2),
    border: 0.5,
    key: v3(0.86, 1.02, 1.30),
    ambient: v3(0.40, 0.42, 0.58),
    sky: v3(0.72, 0.86, 1.20),
    rims: [
        Some(Rim { toward: v2(-1.0, -0.3), width: 2.4, color: v3(1.1, 1.45, 2.1) }),
        Some(Rim { toward: v2(0.8, -0.7), width: 1.4, color: v3(0.22, 0.30, 0.55) }),
    ],
    spill: 0.9,
};

/// A man shouts against a storm over the city.
pub fn storm(time: f32, width: usize, height: usize) -> Vec<u8> {
    let s = height as f32 / 1080.0;
    let at = |x: f32, y: f32| v2(x * s, y * s);
    let mut canvas = roof(width, height);
    let strike = at(420.0, 300.0);
    canvas.adjust(|x, y, p| {
        let bright = p[0] * 0.3 + p[1] * 0.5 + p[2] * 0.2;
        let cloud = noise2(x / (360.0 * s), y / (150.0 * s), 21) * 0.6 + noise2(x / (110.0 * s), y / (56.0 * s), 22) * 0.4;
        let flash = (-(v2(x, y) - strike).length().powi(2) / (620.0 * s).powi(2)).exp();
        let c = rgb(0x0a1020).lerp(rgb(0x7088b0), (bright * lerp(0.35, 1.5, cloud)).min(1.0)) * (0.75 + 1.5 * flash * lerp(0.4, 1.3, cloud));
        [c.x, c.y, c.z, 1.0]
    });
    let mut bolt = vec![at(470.0, -20.0)];
    for i in 1..=34 {
        let wide = (noise2(i as f32 / 5.0, 1.0, 77) - 0.5) * 240.0 + (hash(i, 1, 77) - 0.5) * 34.0;
        bolt.push(at(450.0 - i as f32 * 4.0 + wide, i as f32 * 26.0 - 10.0));
    }
    let ray = canvas.mask(&genga::raster::stroke(&bolt, Nib::new(6.5 * s, 1.0, 0.1)));
    canvas.glow(&ray.softened(26.0 * s), rgb(0x90b8ff), 2.2);
    canvas.glow(&ray, V3::splat(1.0), 2.0);
    for (from, turn) in [(9, 1.0), (16, -1.0), (24, 1.0)] {
        let start = bolt[from];
        let fork: Vec<V2> = (0..12).map(|k| start + at(turn * k as f32 * 19.0, k as f32 * 15.0) + at(1.0, 0.4) * ((hash(k, from as i32, 78) - 0.5) * 26.0 * (k as f32).min(1.0))).collect();
        canvas.ink(&fork, Nib::new(3.0 * s, 0.9, 0.0), rgb(0xd8e6ff) * 1.6, 0.9);
    }
    let scene = canvas.resized(480, 270);
    let mut canvas = canvas.defocused(2.0 * s);
    weather::rain(&mut canvas, time, 900, V3::splat(0.55), 0.40, 0.42, 9);
    let setting = Setting {
        light: &LIGHTNING,
        middle: v2(1130.0, 520.0),
        zoom: 1.60,
        pose: Pose { shift: v2(-62.0, 6.0), tilt: -0.10, size: 0.98, mirrored: false },
        air: (rgb(0x33405e), 0.06),
    };
    stage(&mut canvas, &setting, &keys::REN_SHOUTING, &costumes::WINDY_SUIT, Some(&scene));
    weather::rain(&mut canvas, time + 0.4, 170, V3::splat(0.8), 0.50, 0.42, 19);
    finish(&canvas, &Grade { bloom: 0.5, bloom_from: 0.85, vignette: 0.32, grain: 0.018, contrast: 1.08, saturation: 0.95, ..Grade::default() }, 0)
}

/// A fire on the ground, close to the old man. The rest of the forest is blue.
const FIRESIDE: Light = Light {
    toward: v3(-0.74, 0.30, 0.60),
    border: 0.26,
    key: v3(0.98, 0.70, 0.50),
    ambient: v3(0.16, 0.15, 0.24),
    sky: v3(1.10, 0.62, 0.36),
    rims: [
        Some(Rim { toward: v2(-1.0, 0.25), width: 2.4, color: v3(1.9, 0.80, 0.26) }),
        Some(Rim { toward: v2(0.9, -0.6), width: 2.0, color: v3(0.26, 0.42, 0.85) }),
    ],
    spill: 0.0,
};

/// A forest in winter at night. The fire burns outside the picture, below on the left.
fn winter_forest(width: usize, height: usize) -> Canvas {
    let s = height as f32 / 1080.0;
    let at = |x: f32, y: f32| v2(x * s, y * s);
    let fire = at(260.0, 1010.0);
    let mut canvas = Canvas::new(width, height);
    canvas.adjust(|x, y, _| {
        let c = rgb(0x101b38).lerp(rgb(0x4a6496), smoothstep(80.0 * s, 760.0 * s, y) * lerp(0.7, 1.0, noise2(x / (300.0 * s), y / (200.0 * s), 4)));
        [c.x, c.y, c.z, 1.0]
    });
    // Rows of trunks, from the mist to the dark.
    let mist = rgb(0x5a6488);
    for (row, (count, thick, base)) in [(34, 22.0, 760.0), (22, 40.0, 800.0), (11, 84.0, 860.0)].into_iter().enumerate() {
        let far = [0.72, 0.42, 0.10][row];
        let tone = |color: V3| color.lerp(mist, far);
        let bark = Bark { dark: tone(rgb(0x0a0f20)), middle: tone(rgb(0x182138)), lit: tone(rgb(0x5a5a78)) };
        for i in 0..count {
            let random = |k: i32| hash(i, k, 200 + row as i32);
            let x = (i as f32 + random(1)) / count as f32 * 2000.0 - 40.0;
            let lean = (random(2) - 0.5) * 90.0;
            let wide = thick * lerp(0.6, 1.3, random(3));
            branch(&mut canvas, &[at(x, base + 60.0), at(x + lean * 0.3, 480.0), at(x + lean, -40.0)], wide * 1.25 * s, wide * 0.75 * s, &bark, -1.0, i + row as i32 * 50);
            for k in 0..3 {
                let (y, side) = (lerp(40.0, 520.0, random(4 + k)), if random(8 + k) > 0.5 { 1.0 } else { -1.0 });
                let reach = lerp(60.0, 220.0, random(12 + k)) * lerp(0.5, 1.2, thick / 84.0);
                let from = x + lean * (1.0 - y / 1000.0);
                branch(&mut canvas, &[at(from, y), at(from + side * reach * 0.5, y - reach * 0.35), at(from + side * reach, y - reach * 0.45)], wide * 0.28 * s, 2.0 * s, &bark, -1.0, i * 7 + k);
            }
        }
        canvas.veil(mist, |_, y| [0.34, 0.24, 0.0][row] * smoothstep(300.0 * s, 800.0 * s, y));
    }
    // Snow on the ground, one bank behind the other.
    for (row, (base, lit, dark)) in [(790.0, rgb(0x6c86b8), rgb(0x3a5088)), (880.0, rgb(0x7f98c6), rgb(0x33487e)), (980.0, rgb(0x6a80b0), rgb(0x22335f))].into_iter().enumerate() {
        let mut outline: Vec<V2> = (-1..=97).map(|k| k as f32 * 20.0).map(|x| at(x, base - 60.0 * noise2(x / 380.0, 3.0, 90 + row as i32) - 8.0 * noise2(x / 50.0, 6.0, 95 + row as i32))).collect();
        outline.extend([at(1960.0, 1100.0), at(-40.0, 1100.0)]);
        canvas.fill_path(&Path::polygon(outline), genga::canvas::Paint::Linear { from: at(0.0, base - 50.0), to: at(0.0, base + 130.0), start: lit, end: dark }, 1.0);
    }
    // The fire paints everything near it.
    canvas.adjust(|x, y, p| {
        let near = (-(v2(x, y) - fire).length().powi(2) / (760.0 * s).powi(2)).exp();
        [p[0] * (1.0 + 6.0 * near) + 0.16 * near, p[1] * (1.0 + 2.2 * near) + 0.06 * near, p[2] * (1.0 - 0.25 * near), 1.0]
    });
    canvas
}

pub fn fireside(time: f32, width: usize, height: usize) -> Vec<u8> {
    let s = height as f32 / 1080.0;
    let forest = winter_forest(width, height);
    let mut scene = forest.resized(480, 270);
    scene.adjust(|_, _, p| [p[0] * 0.5, p[1] * 0.4, p[2] * 0.3, 1.0]);
    let mut canvas = forest.defocused(1.5 * s);
    weather::snow(&mut canvas, 380, [1.5, 5.0], 0.8, 3);
    let setting = Setting {
        light: &FIRESIDE,
        middle: v2(1180.0, 400.0),
        zoom: 1.10,
        pose: Pose { shift: v2(-62.0, 0.0), tilt: -0.05, size: 0.98, mirrored: false },
        air: (rgb(0x3a4468), 0.10),
    };
    stage(&mut canvas, &setting, &keys::GENZO_AT_FIRE, &costumes::WINTER_COAT, Some(&scene));
    weather::snow(&mut canvas, 34, [5.0, 17.0], 5.0, 9);
    weather::specks(&mut canvas, time + 2.0, 60, v2(60.0, -150.0), v3(3.2, 1.2, 0.30), 2.6, 7);
    finish(&canvas, &Grade { bloom: 0.55, bloom_from: 0.80, vignette: 0.38, grain: 0.016, contrast: 1.06, saturation: 0.78, ..Grade::default() }, 0)
}
