//! Painted nature. Leaves, grass and water are laid down in a few flat tones from dark to light, as background painters
//! do with gouache. Every stroke is a shape of its own, so a plate stays sharp at any size.

use crate::canvas::{Canvas, Paint};
use crate::math::{V2, V3, hash, lerp, noise2, smoothstep, v2};
use crate::raster::{Nib, Path, smooth_curve, stroke};

/// How a plant is painted.
#[derive(Clone, Copy, Debug)]
pub struct Plant {
    /// From the deepest shadow to the brightest leaf.
    pub tones: [V3; 5],
    /// Length of a leaf in pixels, and its width compared with the length.
    pub leaf: f32,
    pub slim: f32,
    /// How much of the light reaches the leaves, 0..1. Plants in the shade have few bright leaves.
    pub lit: f32,
    /// How far the leaves hang down instead of pointing outward, 0..1.
    pub droop: f32,
}

impl Plant {
    /// The same plant further away, where the air takes its colours.
    pub fn in_mist(self, mist: V3, amount: f32, size: f32) -> Plant {
        Plant { tones: self.tones.map(|tone| tone.lerp(mist, amount)), leaf: self.leaf * size, ..self }
    }
}

/// A leaf with a point at each end.
fn leaf(at: V2, along: V2, slim: f32) -> Vec<V2> {
    const HALF: [(f32, f32); 4] = [(0.16, 0.30), (0.42, 0.50), (0.70, 0.34), (0.88, 0.13)];
    let side = v2(-along.y, along.x) * slim;
    let edge = |(t, w): &(f32, f32), sign: f32| at + along * *t + side * (*w * sign);
    std::iter::once(at).chain(HALF.iter().map(|p| edge(p, 1.0))).chain([at + along]).chain(HALF.iter().rev().map(|p| edge(p, -1.0))).collect()
}

/// One round clump of leaves. The light comes from `light`, which points to it.
pub fn clump(canvas: &mut Canvas, middle: V2, size: V2, plant: &Plant, light: V2, seed: i32) {
    let light = light.normalized();
    // Between the leaves one sees the dark inside of the plant.
    let inside: Vec<V2> = (0..28)
        .map(|k| k as f32 / 28.0 * std::f32::consts::TAU)
        .map(|turn| middle + v2(turn.cos(), turn.sin()) * size * (0.86 * lerp(0.62, 1.10, noise2(turn * 2.2 + seed as f32, 3.0, seed))))
        .collect();
    canvas.fill_path(&Path::polygon(inside), plant.tones[0].lerp(plant.tones[1], 0.4), 1.0);
    let crowd = size.x * size.y / (plant.leaf * plant.leaf * plant.slim);
    for (level, (dense, from)) in [(2.2, -1.0), (3.2, 0.18), (2.8, 0.38), (2.0, 0.55), (1.0, 0.70)].into_iter().enumerate() {
        let mut leaves = Path::default();
        for i in 0..(crowd * dense) as i32 {
            let random = |k: i32| hash(i, k, seed * 31 + level as i32);
            let (turn, far) = (random(1) * std::f32::consts::TAU, random(2).sqrt());
            let off = v2(turn.cos(), turn.sin()) * far;
            // The edge of a clump is ragged.
            let ragged = lerp(0.72, 1.12, noise2(turn * 2.2 + seed as f32, 3.0, seed));
            let patch = noise2(off.x * 3.1 + 40.0, off.y * 3.1 + 40.0, seed + 5) - 0.5;
            let bright = 0.5 + 0.42 * off.dot(light) + 0.55 * patch;
            if bright < lerp(1.15, from, plant.lit.max(0.05)) && level > 0 {
                continue;
            }
            let outward = off.lerp(v2(0.0, 1.0), plant.droop) + v2(random(3) - 0.5, random(4) - 0.5) * 1.1;
            let along = outward.normalized() * (plant.leaf * lerp(0.6, 1.25, random(5)));
            leaves.contours.push(leaf(middle + off * size * ragged, along, plant.slim * lerp(0.6, 1.15, random(6))));
        }
        canvas.fill_path(&leaves, plant.tones[level], 1.0);
    }
}

/// The mass of leaves of a tree or a hedge. `reach` holds the left, top, right and bottom edge. Clumps lie over each
/// other from the top down, so that the lit head of each one stands before the shadow of the one above it.
pub fn thicket(canvas: &mut Canvas, [left, top, right, bottom]: [f32; 4], clump_size: f32, plant: &Plant, light: V2, seed: i32) {
    let rows = ((bottom - top) / (clump_size * 0.62)).ceil().max(1.0) as i32;
    for row in 0..rows {
        let columns = ((right - left) / (clump_size * 0.95)).ceil().max(1.0) as i32;
        for column in 0..columns {
            let random = |k: i32| hash(column, row * 7 + k, seed);
            let x = lerp(left, right, (column as f32 + 0.5 + (random(1) - 0.5) * 0.9) / columns as f32);
            // The top edge rises and falls like a row of trees.
            let hill = (noise2(x / (clump_size * 3.2), 0.5, seed + 3) - 0.35) * clump_size * 2.4;
            let y = lerp(top, bottom, (row as f32 + random(2) * 0.8) / rows as f32) - hill * (1.0 - row as f32 / rows as f32);
            let size = clump_size * lerp(0.55, 1.05, random(3));
            // Lower clumps lie in the shade of the upper ones.
            let shade = Plant { lit: plant.lit * lerp(1.0, 0.62, row as f32 / rows as f32) * lerp(0.7, 1.1, random(4)), ..*plant };
            clump(canvas, v2(x, y), v2(size, size * 0.72), &shade, light, seed + column * 57 + row * 1013);
        }
    }
}

/// How a stem or a trunk is painted.
#[derive(Clone, Copy, Debug)]
pub struct Bark {
    pub dark: V3,
    pub middle: V3,
    pub lit: V3,
}

/// A trunk or a branch along a course of places. The light comes from the left if `side` is -1.
pub fn branch(canvas: &mut Canvas, course: &[V2], width: f32, tip: f32, bark: &Bark, side: f32, seed: i32) {
    let line = smooth_curve(course);
    let last = (line.len() - 1).max(1) as f32;
    let wide = |i: usize| lerp(width, tip, i as f32 / last);
    let across = |i: usize| (line[(i + 1).min(line.len() - 1)] - line[i.saturating_sub(1)]).normalized().perpendicular();
    let band = |from: f32, to: f32, rough: f32, seed: i32| {
        let edge = |share: f32, k: i32| {
            (0..line.len()).map(move |i| (i, share + rough * (noise2(i as f32 * 0.16, k as f32 * 9.0, seed) - 0.5)))
        };
        let near = edge(from, 1).map(|(i, share)| line[i] + across(i) * (share * wide(i)));
        let far = edge(to, 2).map(|(i, share)| line[i] + across(i) * (share * wide(i)));
        let mut outline: Vec<V2> = near.collect();
        outline.extend(far.collect::<Vec<_>>().into_iter().rev());
        Path { contours: vec![outline] }
    };
    // The side of a line that points to the light depends on the direction in which the line runs.
    let toward = if across(line.len() / 2).x * side > 0.0 { 1.0 } else { -1.0 };
    canvas.fill_path(&band(-0.5, 0.5, 0.10, seed), bark.dark, 1.0);
    canvas.fill_path(&band(-0.08 * toward, 0.5 * toward, 0.22, seed + 1), bark.middle, 1.0);
    canvas.fill_path(&band(0.28 * toward, 0.47 * toward, 0.24, seed + 2), bark.lit, 1.0);
    let grooves = (width / 7.0) as i32;
    for i in 0..grooves {
        let random = |k: i32| hash(i, k, seed + 9);
        let (from, long) = (random(1) * 0.9, lerp(0.05, 0.3, random(2)));
        let (start, end) = ((from * last) as usize, ((from + long).min(1.0) * last) as usize);
        let share = random(3) - 0.5;
        let groove: Vec<V2> = (start..=end).map(|k| line[k] + across(k) * ((share * 0.92 + 0.05 * (noise2(k as f32 * 0.4, i as f32, seed) - 0.5)) * wide(k))).collect();
        if groove.len() > 2 {
            canvas.ink(&groove, Nib::tapered(lerp(1.0, 3.0, random(4)) * (width / 90.0).clamp(0.4, 1.4)), bark.dark, 0.75);
        }
    }
}

/// Blades of grass or reeds that grow from a band between two heights. Near blades are longer.
pub fn grass(canvas: &mut Canvas, [left, top, right, bottom]: [f32; 4], tall: [f32; 2], count: usize, tones: &[V3], lean: f32, seed: i32) {
    const ROWS: i32 = 14;
    for row in 0..ROWS {
        let depth = row as f32 / (ROWS - 1) as f32;
        let mut blades = vec![Path::default(); tones.len()];
        for i in 0..(count as i32 / ROWS) {
            let random = |k: i32| hash(i, k, seed + row * 131);
            let root = v2(lerp(left, right, random(1)), lerp(top, bottom, depth) + (random(2) - 0.5) * (bottom - top) / ROWS as f32);
            let long = lerp(tall[0], tall[1], depth) * lerp(0.5, 1.2, random(3));
            let sway = (lean + (random(4) - 0.5) * 0.9 + (noise2(root.x / (tall[1] * 3.0), depth * 4.0, seed) - 0.5) * 0.8) * long;
            let course = [root, root + v2(sway * 0.25, -long * 0.55), root + v2(sway, -long * lerp(0.8, 1.0, random(5)))];
            // Patches of light move over the field.
            let light = noise2(root.x / (tall[1] * 4.0), depth * 5.0 + 9.0, seed + 2) * 0.75 + random(6) * 0.4;
            let tone = ((light * tones.len() as f32) as usize).min(tones.len() - 1);
            let blade = stroke(&smooth_curve(&course), Nib::new(long * 0.055 + 0.6, 0.6, 0.05));
            blades[tone].contours.extend(blade.contours);
        }
        for (blade, tone) in blades.iter().zip(tones) {
            canvas.fill_path(blade, *tone, 1.0);
        }
    }
}

/// Still water below the height `line`. It mirrors what is painted above it. `tint` is the colour that the water gives
/// to the mirrored light, `glow` the colour of the sky on the ripples.
pub fn pond(canvas: &mut Canvas, line: f32, tint: V3, glow: V3, seed: i32) {
    let scale = canvas.height as f32 / 1080.0;
    let above = canvas.clone();
    let deep = canvas.height as f32 - line;
    canvas.adjust(|x, y, p| {
        if y < line {
            return p;
        }
        let down = y - line;
        let near = down / deep;
        // Ripples lie closer together in the distance.
        let wave = noise2(x / (150.0 * scale * (0.3 + near)), y / (5.0 * scale * (0.35 + near)), seed) - 0.5;
        let small = noise2(x / (36.0 * scale * (0.3 + near)), y / (2.6 * scale * (0.35 + near)), seed + 1) - 0.5;
        let shift = (wave * 34.0 + small * 14.0) * scale * (0.25 + near);
        let mut sum = V3::ZERO;
        for k in 0..5 {
            let up = line - down * 1.15 - (k as f32 - 2.0) * 7.0 * scale * (0.4 + near) + shift * 0.8;
            let c = above.sample((x + shift).clamp(0.0, canvas_edge(&above)), up.clamp(0.0, line - 1.0));
            sum = sum + V3 { x: c[0], y: c[1], z: c[2] } * 0.2;
        }
        let glint = smoothstep(0.24, 0.40, wave * 0.7 + small * 0.6) * lerp(0.75, 0.25, near);
        let c = (sum * tint).lerp(glow, glint);
        [c.x, c.y, c.z, 1.0]
    });
}

fn canvas_edge(canvas: &Canvas) -> f32 {
    canvas.width as f32 - 1.0
}

/// Rings that drops leave on water between two heights.
pub fn rings(canvas: &mut Canvas, [left, top, right, bottom]: [f32; 4], count: i32, color: V3, seed: i32) {
    let scale = canvas.height as f32 / 1080.0;
    for i in 0..count {
        let random = |k: i32| hash(i, k, seed);
        let near = random(2);
        let at = v2(lerp(left, right, random(1)), lerp(top, bottom, near));
        let size = lerp(8.0, 46.0, random(3)) * lerp(0.35, 1.0, near) * scale;
        for ring in [1.0, 0.55] {
            let edge: Vec<V2> = (0..=40).map(|k| k as f32 / 40.0 * std::f32::consts::TAU).map(|a| at + v2(a.cos() * size * ring, a.sin() * size * ring * 0.26)).collect();
            canvas.ink(&edge, Nib::even(lerp(0.8, 1.8, near) * scale), color, lerp(0.25, 0.7, random(4)) * ring);
        }
    }
}

/// How painted wood looks.
#[derive(Clone, Copy, Debug)]
pub struct Wood {
    pub lit: V3,
    pub shade: V3,
    pub line: V3,
}

/// A wooden beam between two places. The grain runs along it. The first long side is the one in the light.
pub fn beam(canvas: &mut Canvas, from: V2, to: V2, width: f32, wood: &Wood, seed: i32) {
    let along = to - from;
    let across = along.normalized().perpendicular() * width;
    let area = canvas.mask(&Path::polygon(vec![from - across * 0.5, to - across * 0.5, to + across * 0.5, from + across * 0.5]));
    canvas.fill(&area, Paint::Linear { from: from - across * 0.5, to: from + across * 0.5, start: wood.lit, end: wood.shade }, 1.0);
    let count = (width / 5.0).clamp(3.0, 40.0) as i32;
    let mut grain = Path::default();
    for i in 0..count {
        let random = |k: i32| hash(i, k, seed);
        let (start, long) = (random(1) * 0.8, lerp(0.15, 0.6, random(2)));
        let place = random(3) - 0.5;
        let line: Vec<V2> = (0..=20)
            .map(|k| start + long * k as f32 / 20.0)
            .filter(|t| *t <= 1.0)
            .map(|t| from + along * t + across * (place + 0.05 * (noise2(t * 9.0, i as f32 * 3.0, seed) - 0.5)))
            .collect();
        if line.len() > 2 {
            grain = grain.join(stroke(&line, Nib::tapered(lerp(0.8, 2.6, random(4)) * (width / 60.0).clamp(0.5, 1.6))));
        }
    }
    canvas.fill(&canvas.mask(&grain).inside(&area), wood.line, 0.55);
    let edge = [from - across * 0.485, to - across * 0.485];
    canvas.ink(&edge, Nib::even((width * 0.03).clamp(1.0, 3.5)), wood.lit * 1.5, 0.8);
    canvas.ink(&[from + across * 0.49, to + across * 0.49], Nib::even((width * 0.025).clamp(1.0, 3.0)), wood.line, 1.0);
}
