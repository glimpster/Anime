//! The painted backgrounds of the film.

use genga::canvas::{Canvas, Paint};
use std::hash::{Hash, Hasher};
use crate::city::{CityLight, Site, skyline};
use genga::math::{V3, fractal2, hash, lerp, rgb, smoothstep, v2, v3};
use genga::raster::Path;
use genga::sky::{Outlook, Sky, tower};

pub const EVENING_VIEW: Outlook = Outlook { horizon: 0.90, focal: 1.15 };

/// The hour after sunset over the river Main: deep blue above, burning clouds, a last strip of sun.
pub fn evening_sky() -> Sky {
    let mut puffs = Vec::new();
    puffs.extend(tower(v3(-7.4, 1.7, 26.0), 4.8, 7.0, 3));
    puffs.extend(tower(v3(13.5, 1.6, 30.0), 6.0, 9.8, 8));
    puffs.extend(tower(v3(3.0, 1.6, 44.0), 6.0, 4.6, 12));
    puffs.extend(tower(v3(-24.0, 1.6, 40.0), 6.4, 5.0, 21));
    puffs.extend(tower(v3(28.0, 1.6, 46.0), 7.0, 6.6, 33));
    Sky {
        sun: v3(-0.50, 0.075, 0.86).normalized(),
        sunlight: rgb(0xffa766) * 1.65,
        gradient: vec![
            (0.0, rgb(0xffc48a) * 1.05),
            (0.07, rgb(0xf9a08e)),
            (0.20, rgb(0xb588b8)),
            (0.42, rgb(0x5f78c0)),
            (0.70, rgb(0x2b4b9c)),
            (1.0, rgb(0x16306f)),
        ],
        halo: rgb(0xff9a4c) * 0.9,
        puffs,
        base: 1.5,
        ambient_high: rgb(0x7f7fc4) * 0.62,
        ambient_low: rgb(0xc07f9c) * 0.55,
        veil: 0.75,
        veil_color: rgb(0xffa9a0),
        haze: 95.0,
        seed: 4,
    }
}

pub fn evening(width: usize, height: usize) -> Canvas {
    let name = format!("evening-{width}x{height}-{:016x}", fingerprint(&(evening_sky(), 3)));
    cached(&name, || {
        let mut canvas = evening_sky().paint(EVENING_VIEW, 0.026, width * 2, height * 2).halved();
        crate::shot::evening_plate(&mut canvas, 0.0);
        canvas
    })
}

/// The bank towers at night, seen from the thirty-eighth floor.
pub fn night_city(width: usize, height: usize) -> Canvas {
    cached(&format!("night-{width}x{height}-3"), || {
        let scale = height as f32 / 1080.0;
        let mut canvas = Canvas::new(width, height);
        canvas.adjust(|x, y, _| {
            let v = y / height as f32;
            let cloud = fractal2(x / (520.0 * scale), y / (190.0 * scale), 5, 31);
            let base = rgb(0x0a1024).lerp(rgb(0x2a3158), smoothstep(0.1, 0.95, v));
            let c = base.lerp(rgb(0x4a4668), smoothstep(0.45, 0.8, cloud) * 0.55 * smoothstep(1.0, 0.2, v));
            [c.x, c.y, c.z, 1.0]
        });
        for (distance, metres, seed_shift) in [(0.55, 2.4, -240.0), (0.0, 4.2, 120.0)] {
            let site = Site { origin: v2(width as f32 * 0.5 + seed_shift * scale, height as f32 * (1.05 + metres * 0.06)), pixels_per_metre: metres * scale };
            let light = CityLight {
                high: rgb(0x11172e).lerp(rgb(0x2a3158), distance),
                low: rgb(0x1c2342),
                edge: rgb(0x3a4a80),
                sun_side: -1.0,
                window: rgb(0xffd49a) * 3.2,
                lit: 0.22,
            };
            skyline(&mut canvas, &site, &light);
        }
        canvas
    })
}

/// Varnhagen's library: dark shelves full of old books.
pub fn library(width: usize, height: usize) -> Canvas {
    cached(&format!("library-{width}x{height}-2"), || {
        let scale = height as f32 / 1080.0;
        let mut canvas = Canvas::new(width, height);
        canvas.flood(rgb(0x1a0d0c));
        let covers = [0x6b1f1c, 0x7a4a22, 0x2c3a2e, 0x253348, 0x4a2430, 0x8a6a3a, 0x3a2418, 0x5a1a22];
        let shelf = 300.0 * scale;
        for row in 0..5 {
            let bottom = shelf * (row as f32 + 0.72);
            let mut x = -40.0 * scale;
            let mut i = row * 1000;
            while x < width as f32 {
                let random = |k: i32| hash(i, k, 17);
                let thick = lerp(22.0, 58.0, random(1)) * scale;
                let tall = lerp(170.0, 246.0, random(2)) * scale;
                let color = rgb(covers[(random(3) * 7.99) as usize]) * lerp(0.6, 1.3, random(4));
                if random(5) > 0.06 {
                    let book = canvas.mask(&Path::rectangle(x, bottom - tall, thick - 2.0 * scale, tall));
                    let paint = Paint::Linear { from: v2(x, 0.0), to: v2(x + thick, 0.0), start: color * 1.5, end: color * 0.35 };
                    canvas.fill(&book, paint, 1.0);
                    for band in [0.14, 0.2, 0.78, 0.84] {
                        let gold = canvas.mask(&Path::rectangle(x + 2.0 * scale, bottom - tall * (1.0 - band), thick - 6.0 * scale, 3.0 * scale));
                        canvas.fill(&gold, rgb(0xd8a24c) * 1.6, 0.8);
                    }
                }
                x += thick;
                i += 1;
            }
            let board = canvas.mask(&Path::rectangle(0.0, bottom, width as f32, 26.0 * scale));
            let paint = Paint::Linear { from: v2(0.0, bottom), to: v2(0.0, bottom + 26.0 * scale), start: rgb(0x8a5230), end: rgb(0x2a1410) };
            canvas.fill(&board, paint, 1.0);
        }
        canvas
    })
}

fn fingerprint(description: &impl std::fmt::Debug) -> u64 {
    let mut hasher = std::hash::DefaultHasher::new();
    format!("{description:?}").hash(&mut hasher);
    hasher.finish()
}

/// Paints a background once and keeps it on disk. The name has to change when the painting changes.
fn cached(name: &str, paint: impl FnOnce() -> Canvas) -> Canvas {
    let path = std::path::Path::new(".cache").join(format!("{name}.plate"));
    match Canvas::load(&path) {
        Ok(Some(canvas)) => canvas,
        Ok(None) => {
            let canvas = paint();
            if let Err(error) = canvas.save(&path) {
                panic!("cannot store the background {}: {error}", path.display());
            }
            canvas
        }
        Err(error) => panic!("cannot read the background {}: {error}", path.display()),
    }
}

/// A plain wall colour for model sheets.
pub fn wall() -> V3 {
    rgb(0x9fb0c4)
}
