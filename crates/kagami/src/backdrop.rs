//! The painted backgrounds of the film.

use genga::canvas::{Canvas, Paint};
use std::hash::{Hash, Hasher};
use crate::city::{CityLight, Site, footbridge, skyline};
use genga::math::{fractal2, hash, lerp, rgb, smoothstep, v2, v3};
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

/// The evening sky with the city on the far bank. The river still has to be painted below `water_line`.
pub fn evening(width: usize, height: usize) -> Canvas {
    let name = format!("evening-{width}x{height}-{:016x}", fingerprint(&(evening_sky(), 5)));
    cached(&name, || {
        let mut canvas = evening_sky().paint(EVENING_VIEW, 0.026, width * 2, height * 2).halved();
        evening_city(&mut canvas, water_line(EVENING_VIEW, height), 0.26, 0.86);
        canvas
    })
}

/// A sky without anything in front of it.
pub fn sky_plate(name: &str, sky: &Sky, view: Outlook, sun_radius: f32, width: usize, height: usize) -> Canvas {
    let name = format!("{name}-{width}x{height}-{:016x}", fingerprint(&(sky, view, sun_radius.to_bits())));
    cached(&name, || sky.paint(view, sun_radius, width * 2, height * 2).halved())
}

pub fn water_line(view: Outlook, height: usize) -> f32 {
    height as f32 * (view.horizon + 0.0055)
}

fn evening_city(canvas: &mut Canvas, line: f32, middle: f32, pixels_per_metre: f32) {
    let scale = canvas.width as f32 / 1920.0;
    let site = Site { origin: v2(canvas.width as f32 * middle, line), pixels_per_metre: pixels_per_metre * scale };
    let light = CityLight {
        high: rgb(0x5a4a86),
        low: rgb(0xe08a80),
        edge: rgb(0xffb070),
        sun_side: -1.0,
        window: rgb(0xffe0a0) * 1.3,
        lit: 0.16,
    };
    skyline(canvas, &site, &light);
    footbridge(canvas, &site, rgb(0x4a3a66));
}

/// A tall picture, higher than the screen, so the camera can sink from the sky down to the bridge.
pub const GRAND_VIEW: Outlook = Outlook { horizon: 0.80, focal: 0.60 };
pub const GRAND_HEIGHT: f32 = 1.55;

fn grand_sky() -> Sky {
    let mut puffs = Vec::new();
    puffs.extend(tower(v3(15.0, 1.7, 25.0), 7.0, 15.0, 5));
    puffs.extend(tower(v3(-21.0, 1.7, 33.0), 7.5, 10.0, 9));
    puffs.extend(tower(v3(-3.0, 1.6, 46.0), 7.0, 6.0, 14));
    puffs.extend(tower(v3(34.0, 1.6, 40.0), 8.0, 12.0, 27));
    puffs.extend(tower(v3(-42.0, 1.6, 44.0), 8.0, 9.0, 33));
    puffs.extend(tower(v3(12.0, 1.6, 56.0), 9.0, 7.5, 41));
    Sky { sun: v3(-0.24, 0.085, 0.95).normalized(), puffs, ..evening_sky() }
}

pub fn grand_evening(width: usize, screen_height: usize) -> Canvas {
    let height = (screen_height as f32 * GRAND_HEIGHT) as usize;
    let name = format!("grand-{width}x{height}-{:016x}", fingerprint(&(grand_sky(), 3)));
    cached(&name, || {
        let mut canvas = grand_sky().paint(GRAND_VIEW, 0.020, width * 2, height * 2).halved();
        evening_city(&mut canvas, water_line(GRAND_VIEW, height), 0.40, 0.72);
        canvas
    })
}

pub const NIGHT_VIEW: Outlook = Outlook { horizon: 0.84, focal: 0.95 };

/// Storm clouds over the city at night, silver from the moon above and copper from the streets below.
fn storm_sky() -> Sky {
    let mut puffs = Vec::new();
    puffs.extend(tower(v3(-12.0, 3.2, 24.0), 9.0, 7.0, 2));
    puffs.extend(tower(v3(11.0, 3.2, 28.0), 9.0, 8.0, 6));
    puffs.extend(tower(v3(0.0, 3.0, 42.0), 12.0, 6.0, 11));
    puffs.extend(tower(v3(26.0, 3.2, 40.0), 11.0, 9.0, 17));
    puffs.extend(tower(v3(-30.0, 3.2, 42.0), 11.0, 8.0, 23));
    puffs.extend(tower(v3(3.0, 7.5, 18.0), 7.0, 3.0, 29));
    puffs.extend(tower(v3(-16.0, 9.5, 26.0), 9.0, 3.0, 31));
    Sky {
        sun: v3(0.42, 1.05, 0.62).normalized(),
        sunlight: rgb(0x9fb8e8) * 0.75,
        gradient: vec![(0.0, rgb(0x3a3350)), (0.12, rgb(0x232a4a)), (0.4, rgb(0x10183a)), (1.0, rgb(0x070c22))],
        halo: rgb(0x9ab4e8) * 0.25,
        puffs,
        base: 2.6,
        ambient_high: rgb(0x2a3a6a) * 0.6,
        ambient_low: rgb(0x9a5a4a) * 0.42,
        veil: 0.3,
        veil_color: rgb(0x3a4668),
        haze: 70.0,
        seed: 9,
    }
}

pub fn storm(width: usize, height: usize) -> Canvas {
    let name = format!("storm-{width}x{height}-{:016x}", fingerprint(&(storm_sky(), 3)));
    cached(&name, || {
        let mut canvas = storm_sky().paint(NIGHT_VIEW, 0.012, width * 2, height * 2).halved();
        let scale = width as f32 / 1920.0;
        let site = Site { origin: v2(width as f32 * 0.52, water_line(NIGHT_VIEW, height)), pixels_per_metre: 1.75 * scale };
        let light = CityLight {
            high: rgb(0x0f1530),
            low: rgb(0x33304a),
            edge: rgb(0x2c3a66),
            sun_side: 1.0,
            window: rgb(0xffca82) * 2.4,
            lit: 0.26,
        };
        skyline(&mut canvas, &site, &light);
        canvas
    })
}

/// The bank towers at night, seen from the thirty-eighth floor.
pub fn night_city(width: usize, height: usize) -> Canvas {
    cached(&format!("night-{width}x{height}-4"), || {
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

/// Sunlit leaves behind a lens that is focused on something nearer.
pub fn foliage(width: usize, height: usize) -> Canvas {
    cached(&format!("foliage-{width}x{height}-3"), || {
        let scale = height as f32 / 1080.0;
        let (wide, high) = (width as f32, height as f32);
        let mut canvas = Canvas::new(width, height);
        canvas.adjust(|x, y, _| {
            let toward_sun = 1.0 - (v2(x / wide - 0.12, (y / high + 0.10) * 0.8).length() / 1.1).min(1.0);
            let c = rgb(0x1f4a3a).lerp(rgb(0x7fae4a), smoothstep(0.05, 0.6, toward_sun)).lerp(rgb(0xf4f2b8) * 1.25, smoothstep(0.55, 1.0, toward_sun));
            [c.x, c.y, c.z, 1.0]
        });
        let tones = [0x1d4636, 0x2c6440, 0x4a8644, 0x7aac48, 0xb4cf62, 0x173a34];
        for (layer, (count, size, blur)) in [(420, 46.0, 13.0), (260, 64.0, 8.0)].into_iter().enumerate() {
            for i in 0..count {
                let random = |k: i32| hash(i + 5000 * layer as i32, k, 41);
                let at = v2(random(1) * wide, random(2).powf(0.8) * high);
                // Leaves hang in clusters and leave the light through between them.
                if fractal2(at.x / (260.0 * scale), at.y / (220.0 * scale), 3, 12) < 0.47 {
                    continue;
                }
                let light = 1.0 - (at.x / wide * 0.8 + at.y / high * 0.35);
                let tone = rgb(tones[(random(3) * 5.99) as usize]) * lerp(0.55, 1.35, light);
                let turn = random(4) * 3.1;
                let long = size * lerp(0.6, 1.4, random(5)) * scale;
                let leaf = Path::ellipse(v2(0.0, 0.0), long, long * 0.42).map(|p| at + p.rotated(turn));
                canvas.fill_path(&leaf, tone, 0.9);
            }
            canvas = canvas.defocused(blur * scale);
        }
        let mut discs = Canvas::new(width, height);
        for i in 0..90 {
            let random = |k: i32| hash(i, k, 77);
            let at = v2(random(1) * wide, random(2).powf(1.4) * high * 0.9);
            let light = (1.0 - at.x / wide * 0.75) * lerp(0.25, 1.0, random(3));
            let disc = Path::ellipse(at, 1.0, 1.0).map(|p| at + (p - at) * (lerp(12.0, 44.0, random(4)) * scale));
            discs.fill_path(&disc, rgb(0xfff6b0) * (0.55 * light), 1.0);
        }
        canvas.add_light(&discs.defocused(2.5 * scale), 0.8);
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
