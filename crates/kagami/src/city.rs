//! The Frankfurt skyline, drawn in metres and placed on the horizon of a picture.

use genga::canvas::{Canvas, Paint};
use genga::math::{V2, V3, hash, lerp, rgb, v2};
use genga::raster::{Nib, Path, smooth_curve};

#[derive(Clone, Copy, Debug)]
pub struct CityLight {
    /// Colour of the walls at the top of the towers and down in the haze.
    pub high: V3,
    pub low: V3,
    /// Colour of the edge that faces the sun, and its side: -1 is left, 1 is right.
    pub edge: V3,
    pub sun_side: f32,
    pub window: V3,
    /// Share of the windows that are lit.
    pub lit: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Site {
    /// Picture position of the middle of the city on the ground.
    pub origin: V2,
    pub pixels_per_metre: f32,
}

impl Site {
    fn at(&self, x: f32, height: f32) -> V2 {
        v2(self.origin.x + x * self.pixels_per_metre, self.origin.y - height * self.pixels_per_metre)
    }

    fn outline(&self, points: &[(f32, f32)]) -> Path {
        Path::polygon(points.iter().map(|(x, y)| self.at(*x, *y)).collect())
    }
}

/// Outlines of well-known towers: distance from the middle of the city and height, in metres.
const TOWERS: &[&[(f32, f32)]] = &[
    // Messeturm with its pyramid.
    &[(-620.0, 0.0), (-620.0, 188.0), (-615.0, 188.0), (-615.0, 221.0), (-600.0, 257.0), (-585.0, 221.0), (-585.0, 188.0), (-580.0, 188.0), (-580.0, 0.0)],
    &[(-520.0, 0.0), (-520.0, 150.0), (-514.0, 158.0), (-486.0, 158.0), (-486.0, 0.0)],
    &[(-440.0, 0.0), (-440.0, 162.0), (-428.0, 170.0), (-398.0, 170.0), (-398.0, 0.0)],
    // Deutsche Bank, two bevelled towers.
    &[(-330.0, 0.0), (-330.0, 140.0), (-320.0, 155.0), (-300.0, 155.0), (-292.0, 143.0), (-292.0, 0.0)],
    &[(-282.0, 0.0), (-282.0, 143.0), (-273.0, 155.0), (-254.0, 155.0), (-245.0, 140.0), (-245.0, 0.0)],
    // Four.
    &[(-206.0, 0.0), (-206.0, 226.0), (-172.0, 233.0), (-168.0, 0.0)],
    &[(-150.0, 0.0), (-150.0, 166.0), (-118.0, 173.0), (-118.0, 0.0)],
    // Omniturm with its shifted middle.
    &[(-96.0, 0.0), (-96.0, 70.0), (-102.0, 74.0), (-102.0, 104.0), (-96.0, 108.0), (-96.0, 190.0), (-60.0, 190.0), (-60.0, 108.0), (-66.0, 104.0), (-66.0, 74.0), (-60.0, 70.0), (-60.0, 0.0)],
    // Commerzbank with its steps and mast.
    &[(-20.0, 0.0), (-20.0, 226.0), (-14.0, 226.0), (-14.0, 246.0), (0.0, 246.0), (0.0, 259.0), (5.0, 259.0), (6.2, 300.0), (7.4, 259.0), (15.0, 259.0), (15.0, 238.0), (30.0, 238.0), (30.0, 0.0)],
    // Main Tower, round, with its mast.
    &[(66.0, 0.0), (66.0, 192.0), (70.0, 200.0), (84.0, 200.0), (85.0, 240.0), (86.2, 200.0), (102.0, 200.0), (106.0, 192.0), (106.0, 0.0)],
    &[(118.0, 0.0), (118.0, 142.0), (146.0, 142.0), (146.0, 0.0)],
    &[(196.0, 0.0), (196.0, 110.0), (206.0, 118.0), (232.0, 118.0), (232.0, 0.0)],
    // Cathedral.
    &[(330.0, 0.0), (330.0, 60.0), (334.0, 66.0), (340.0, 78.0), (343.0, 95.0), (346.0, 78.0), (352.0, 66.0), (356.0, 60.0), (356.0, 0.0)],
    // European Central Bank, two leaning slabs.
    &[(760.0, 0.0), (752.0, 176.0), (774.0, 185.0), (782.0, 0.0)],
    &[(790.0, 0.0), (796.0, 158.0), (818.0, 165.0), (812.0, 0.0)],
];

fn building(canvas: &mut Canvas, site: &Site, points: &[(f32, f32)], light: &CityLight, distance: f32, seed: i32) {
    let path = site.outline(points);
    let mask = canvas.mask(&path);
    let top = points.iter().map(|p| p.1).fold(0.0, f32::max);
    let wall = |color: V3| color.lerp(light.low, distance);
    let paint = Paint::Linear { from: site.at(0.0, top.max(180.0)), to: site.at(0.0, 0.0), start: wall(light.high), end: light.low };
    canvas.fill(&mask, paint, 1.0);

    let (left, right) = points.iter().fold((f32::MAX, f32::MIN), |(l, r), p| (l.min(p.0), r.max(p.0)));
    let edge = if light.sun_side < 0.0 { left } else { right };
    let strip = site.outline(&[(edge - 1.0, 0.0), (edge - 1.0, 400.0), (edge + 7.0 * -light.sun_side, 400.0), (edge + 7.0 * -light.sun_side, 0.0)]);
    let sunny = canvas.mask(&strip).inside(&mask);
    canvas.fill(&sunny, light.edge, 0.75 * (1.0 - distance));

    let (step_x, step_y) = (4.4, 4.0);
    let columns = ((right - left) / step_x) as i32;
    for row in 1..(top / step_y) as i32 {
        // Whole floors are lit or dark, as in offices.
        let floor = hash(row, seed, 5);
        for column in 0..columns {
            if hash(column * 7 + row * 131, seed, 9) > light.lit * lerp(0.3, 1.7, floor) {
                continue;
            }
            let (x, y) = (left + 1.2 + column as f32 * step_x, row as f32 * step_y);
            let (a, b) = (site.at(x, y + 2.0), site.at(x + 3.0, y));
            let window = canvas.mask(&Path::rectangle(a.x, a.y, b.x - a.x, b.y - a.y)).inside(&mask);
            // Most rooms have warm lamps, some have cold tubes or a screen.
            let color = if hash(column + 9, row, seed) > 0.80 { V3::splat(light.window.luminance()) * rgb(0xc8dcff) } else { light.window };
            canvas.fill(&window, color, lerp(0.25, 1.0, hash(column, row, seed)) * (1.0 - 0.6 * distance));
        }
    }
}

pub fn skyline(canvas: &mut Canvas, site: &Site, light: &CityLight) {
    let block = |x: f32, width: f32, height: f32, seed: i32| {
        let notch = height * lerp(0.82, 0.97, hash(seed, 4, 3));
        let split = x + width * lerp(0.3, 0.7, hash(seed, 5, 3));
        vec![(x, 0.0), (x, height), (split, height), (split, notch), (x + width, notch), (x + width, 0.0)]
    };
    for (layer, count, tallest, distance) in [(0, 70, 95.0, 0.62), (1, 64, 62.0, 0.36)] {
        for i in 0..count {
            let seed = layer * 400 + i;
            let x = (i as f32 + hash(seed, 1, 3)) / count as f32 * 3200.0 - 1600.0;
            let height = tallest * lerp(0.35, 1.0, hash(seed, 2, 3).powi(2));
            building(canvas, site, &block(x, lerp(34.0, 80.0, hash(seed, 3, 3)), height, seed), light, distance, seed);
        }
        if layer == 0 {
            for (i, tower) in TOWERS.iter().enumerate() {
                building(canvas, site, tower, light, 0.12 + 0.2 * hash(i as i32, 6, 3), 900 + i as i32);
            }
        }
    }
}

/// Mirrors the picture above the water line into the river and breaks it with waves.
pub fn river(canvas: &mut Canvas, line: f32, tint: V3, time: f32) {
    let above = canvas.clone();
    let height = canvas.height as f32;
    let scale = height / 1080.0;
    canvas.adjust(|x, y, pixel| {
        if y < line {
            return pixel;
        }
        let depth = (y - line) / (height - line).max(1.0);
        let near = 0.25 + depth;
        let wave = |k: f32, speed: f32, seed: i32| {
            genga::math::noise2(x / (scale * 90.0 * near) * k, (y - line) / (scale * 5.0 * near) * k + time * speed, seed) - 0.5
        };
        let swell = wave(1.0, 0.8, 1) + 0.6 * wave(2.1, 1.3, 2) + 0.4 * wave(4.3, 2.0, 3);
        let sample = above.sample(x + swell * 26.0 * scale * near, line - (y - line) * 2.6 + swell * 130.0 * scale * near);
        let dark = lerp(0.80, 0.5, depth);
        let crest = genga::math::smoothstep(0.42, 0.72, swell) * 0.5;
        [
            sample[0] * dark * tint.x + crest * sample[0],
            sample[1] * dark * tint.y + crest * sample[1],
            sample[2] * dark * tint.z + crest * sample[2],
            1.0,
        ]
    });
}

/// A thin iron footbridge in front of the city.
pub fn footbridge(canvas: &mut Canvas, site: &Site, color: V3) {
    let points: Vec<V2> = (0..=6).map(|i| site.at(-1500.0 + i as f32 * 500.0, if i % 2 == 0 { 16.0 } else { 44.0 })).collect();
    canvas.ink(&smooth_curve(&points), Nib::even(1.6), color, 0.9);
    canvas.ink(&[site.at(-1600.0, 15.0), site.at(1600.0, 15.0)], Nib::even(2.4), color, 0.9);
}
