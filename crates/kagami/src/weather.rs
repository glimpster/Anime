//! Rain on a window, rain in the air, dust and sparks.

use genga::canvas::Canvas;
use genga::math::{V2, V3, hash, lerp, noise2, saturate, smoothstep, v2};
use genga::raster::{Mask, Nib, Path, smooth_curve, stroke};

/// A drop shows the scene behind it upside down, with a dark upper and a bright lower edge.
fn drop(canvas: &mut Canvas, behind: &Canvas, center: V2, size: V2, brightness: f32) {
    let mask = canvas.mask(&Path::ellipse(center, size.x, size.y));
    let (width, height) = (behind.width as f32, behind.height as f32);
    canvas.fill_with(&mask, |x, y| {
        let offset = v2((x - center.x) / size.x, (y - center.y) / size.y);
        let lens = 1.0 + 1.6 * offset.dot(offset);
        let reach = height * 0.16 * lens;
        let seen = behind.sample(
            (center.x - offset.x * reach).clamp(1.0, width - 1.0),
            (center.y - offset.y * reach).clamp(1.0, height - 1.0),
        );
        let edge = smoothstep(0.55, 1.0, offset.dot(offset).sqrt());
        let shade = lerp(1.0, lerp(0.25, 1.9, saturate(offset.y * 0.5 + 0.5)), edge) * brightness;
        (V3 { x: seen[0], y: seen[1], z: seen[2] } * shade, 0.95)
    });
    let gleam = canvas.mask(&Path::ellipse(center + v2(-size.x * 0.3, -size.y * 0.38), size.x * 0.17, size.y * 0.13));
    canvas.fill(&gleam, V3::splat(0.8 * brightness), 0.8);
}

/// Covers the picture with a wet window. `behind` is the sharp scene that shows inside the drops.
pub fn wet_glass(canvas: &mut Canvas, behind: &Canvas, time: f32, density: f32, seed: i32) {
    let (width, height) = (canvas.width as f32, canvas.height as f32);
    let scale = height / 1080.0;
    let count = (520.0 * density) as i32;
    for i in 0..count {
        let random = |k: i32| hash(i, k, seed);
        let radius = lerp(1.2, 6.5, random(3).powi(4)) * scale;
        let center = v2(random(1) * width, random(2) * height);
        drop(canvas, behind, center, v2(radius, radius * lerp(1.0, 1.35, random(4))), 1.0);
    }
    let runs = (26.0 * density) as i32;
    for i in 0..runs {
        let random = |k: i32| hash(i, k, seed + 90);
        let speed = lerp(0.05, 0.42, random(1));
        let progress = (random(2) + time * speed).fract() * 1.35 - 0.15;
        // A run stops and starts: it waits, then slips down fast.
        let slip = progress + 0.035 * (progress * 40.0 + random(6) * 9.0).sin();
        let radius = lerp(4.0, 8.5, random(3)) * scale;
        let across = |y: f32| random(4) * width + (noise2(y / (90.0 * scale), i as f32 * 3.7, seed) - 0.5) * 34.0 * scale;
        let head = slip * height;
        let tail = head - lerp(0.12, 0.5, random(5)) * height;
        let course: Vec<V2> = (0..=24)
            .map(|k| {
                let y = lerp(tail, head, k as f32 / 24.0);
                v2(across(y), y)
            })
            .collect();
        let course = smooth_curve(&course);
        let film = canvas.mask(&stroke(&course, Nib::new(radius * 1.25, 0.7, 0.02)));
        let bend = 26.0 * scale;
        canvas.fill_with(&film, |x, y| {
            let side = (x - across(y)) / radius;
            let seen = behind.sample((x - side * bend).clamp(1.0, width - 1.0), (y - bend).clamp(1.0, height - 1.0));
            let light = 0.85 + 0.55 * smoothstep(0.1, 0.6, side);
            (V3 { x: seen[0], y: seen[1], z: seen[2] } * light, 0.55)
        });
        drop(canvas, behind, v2(across(head), head), v2(radius, radius * 1.5), 1.15);
    }
}

/// The shadows of running water that a lit, wet window throws into the room. Only what is bright shows them.
/// `size` is 1 for a portrait and grows with a closer view.
pub fn water_shadows(cel: &mut Canvas, time: f32, strength: f32, size: f32, seed: i32) {
    let scale = cel.height as f32 / 1080.0 * size;
    cel.adjust(|x, y, p| {
        let (x, y) = (x / scale, y / scale);
        let lean = x + y * 0.22 + (noise2(x / 70.0, y / 95.0 - time * 0.5, seed) - 0.5) * 46.0;
        let slow = noise2(lean / 17.0, y / 420.0 - time * 0.42, seed + 1);
        let quick = noise2(lean / 8.0, y / 150.0 - time * 1.25, seed + 2);
        let bands = smoothstep(0.52, 0.74, slow * 0.7 + quick * 0.3);
        let edge = smoothstep(0.44, 0.52, slow * 0.7 + quick * 0.3) * (1.0 - bands);
        let light = smoothstep(0.12, 0.42, V3 { x: p[0], y: p[1], z: p[2] }.luminance());
        let factor = 1.0 + light * strength * (edge * 0.35 - bands * 0.62);
        [p[0] * factor, p[1] * factor, p[2] * lerp(1.0, factor, 0.8), p[3]]
    });
}

/// Falling rain as thin streaks. `slant` moves the lower end sideways.
pub fn rain(canvas: &mut Canvas, time: f32, count: i32, color: V3, opacity: f32, slant: f32, seed: i32) {
    let (width, height) = (canvas.width as f32, canvas.height as f32);
    let scale = height / 1080.0;
    let mut streaks = Path::default();
    for i in 0..count {
        let random = |k: i32| hash(i, k, seed);
        let depth = random(1);
        let length = lerp(40.0, 210.0, depth) * scale;
        let turn = (time * lerp(1.5, 3.4, depth) + random(2)).fract();
        let y = lerp(-0.25, 1.1, turn) * height;
        let x = hash(i, (time * lerp(1.5, 3.4, depth) + random(2)) as i32 + 40, seed) * width * 1.2 - width * 0.1;
        let line = [v2(x, y), v2(x + slant * length, y + length)];
        streaks = streaks.join(stroke(&line, Nib::new(lerp(0.8, 2.2, depth) * scale, 0.5, 0.3)));
    }
    let mask = canvas.mask(&streaks);
    canvas.glow(&mask, color, opacity);
}

/// Glowing specks that rise from a fire or drift in sunlight.
pub fn specks(canvas: &mut Canvas, time: f32, count: i32, drift: V2, color: V3, size: f32, seed: i32) {
    let (width, height) = (canvas.width as f32, canvas.height as f32);
    let scale = height / 1080.0;
    for i in 0..count {
        let random = |k: i32| hash(i, k, seed);
        let pace = lerp(0.6, 1.5, random(1));
        let wander = |k: f32| (noise2(time * 0.7 + random(5) * 30.0, k, seed + i) - 0.5) * 90.0 * scale;
        let x = (random(2) * width + time * drift.x * scale * pace + wander(1.0)).rem_euclid(width);
        let y = (random(3) * height + time * drift.y * scale * pace + wander(9.0)).rem_euclid(height);
        let radius = size * scale * lerp(0.4, 1.6, random(4).powi(2));
        let twinkle = 0.45 + 0.55 * (time * lerp(2.0, 6.0, random(6)) + random(7) * 6.0).sin().abs();
        let center: Mask = canvas.mask(&Path::ellipse(v2(x, y), radius, radius));
        canvas.glow(&center.softened(radius * 0.9), color, twinkle);
        canvas.glow(&center.softened(radius * 0.25), color, twinkle);
    }
}

/// Snowflakes in the air. Near ones are large and out of focus.
pub fn snow(canvas: &mut Canvas, count: i32, sizes: [f32; 2], blur: f32, seed: i32) {
    let scale = canvas.height as f32 / 1080.0;
    let mut flakes = Canvas::like(canvas);
    for i in 0..count {
        let random = |k: i32| hash(i, k, seed);
        let at = v2(random(1) * canvas.width as f32, random(2) * canvas.height as f32);
        let size = lerp(sizes[0], sizes[1], random(3) * random(3)) * scale;
        flakes.fill_path(&Path::ellipse(at, size, size * lerp(0.8, 1.2, random(4))), V3::splat(lerp(0.55, 1.0, random(5))), lerp(0.4, 0.95, random(6)));
    }
    canvas.over(&flakes.defocused(blur * scale), 1.0);
}
