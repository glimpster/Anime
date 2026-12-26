//! The painted backgrounds of the film.

use genga::canvas::Canvas;
use std::hash::{Hash, Hasher};
use genga::math::{V3, rgb, v3};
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
