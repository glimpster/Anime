//! Painted skies: a colour gradient, a sun, thin high clouds and heaped clouds that are placed by hand and lit through.

use crate::canvas::Canvas;
use crate::math::{V3, fractal2, lerp, saturate, smoothstep, v3};
use rayon::prelude::*;

/// One rounded mass of a heaped cloud. Distances are in kilometres, `y` is height above the ground.
#[derive(Clone, Copy, Debug)]
pub struct Puff {
    pub center: V3,
    pub radii: V3,
}

#[derive(Clone, Debug)]
pub struct Sky {
    /// Direction toward the sun.
    pub sun: V3,
    pub sunlight: V3,
    /// Colours from the horizon (0) to straight up (1).
    pub gradient: Vec<(f32, V3)>,
    /// Colour of the sky around the sun.
    pub halo: V3,
    pub puffs: Vec<Puff>,
    /// Height at which the heaped clouds are cut off flat.
    pub base: f32,
    /// Light that reaches the shadow side of the clouds from above and from below.
    pub ambient_high: V3,
    pub ambient_low: V3,
    /// Thin streaks far above, 0..1.
    pub veil: f32,
    pub veil_color: V3,
    /// Distance at which the clouds fade into the sky.
    pub haze: f32,
    pub seed: i32,
}

/// The view of the sky: the horizon lies `horizon` picture heights below the upper edge.
#[derive(Clone, Copy, Debug)]
pub struct Outlook {
    pub horizon: f32,
    /// Picture heights per unit of tangent. Larger values look closer.
    pub focal: f32,
}

fn cell_noise(p: V3, seed: i32) -> f32 {
    let (fx, fy, fz) = (p.x.floor(), p.y.floor(), p.z.floor());
    let (ix, iy, iz) = (fx as i32, fy as i32, fz as i32);
    let local = v3(p.x - fx, p.y - fy, p.z - fz);
    let mut nearest = 4.0f32;
    for dz in -1..=1 {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let mut h = (ix + dx).wrapping_mul(374_761_393) ^ (iy + dy).wrapping_mul(668_265_263) ^ (iz + dz).wrapping_mul(1_274_126_177) ^ seed.wrapping_mul(97_531);
                h = (h ^ (h >> 13)).wrapping_mul(1_103_515_245);
                h ^= h >> 16;
                let unit = |shift: i32| ((h >> shift) & 1023) as f32 / 1023.0;
                let q = v3(dx as f32 + unit(0), dy as f32 + unit(10), dz as f32 + unit(20)) - local;
                nearest = nearest.min(q.dot(q));
            }
        }
    }
    nearest.sqrt()
}

/// Round bulges on bulges, like cauliflower. About 0..1.
fn billows(p: V3, octaves: u32, seed: i32) -> f32 {
    let (mut sum, mut weight, mut total, mut q) = (0.0, 1.0, 0.0, p);
    for octave in 0..octaves {
        sum += weight * (1.0 - cell_noise(q, seed + octave as i32)).max(0.0);
        total += weight;
        weight *= 0.52;
        q = q * 2.13 + v3(3.1, 1.7, 5.3);
    }
    sum / total
}

impl Sky {
    fn density(&self, p: V3, detail: u32) -> f32 {
        let mut shape = -10.0f32;
        for puff in &self.puffs {
            let d = p - puff.center;
            let q = v3(d.x / puff.radii.x, d.y / puff.radii.y, d.z / puff.radii.z);
            let size = puff.radii.x.min(puff.radii.y);
            shape = shape.max((1.0 - q.length()) * size);
        }
        if shape < -0.75 {
            return 0.0;
        }
        let bulge = billows(p * 0.62, detail, self.seed);
        let floor = smoothstep(self.base - 0.12, self.base + 0.35, p.y + (bulge - 0.5) * 0.5);
        saturate((shape + (bulge - 0.42) * 2.1) * 3.4) * floor
    }

    /// The clear sky in one direction.
    pub fn air(&self, direction: V3) -> V3 {
        let height = direction.y.max(0.0);
        let mut color = self.gradient.last().map_or(V3::ZERO, |stop| stop.1);
        for pair in self.gradient.windows(2) {
            if height <= pair[1].0 {
                color = pair[0].1.lerp(pair[1].1, smoothstep(0.0, 1.0, (height - pair[0].0) / (pair[1].0 - pair[0].0)));
                break;
            }
        }
        let near = direction.dot(self.sun).max(0.0);
        color + self.halo * (0.55 * near.powf(9.0) + 0.9 * near.powf(90.0) + 2.2 * near.powf(1400.0))
    }

    fn veiled(&self, direction: V3, color: V3) -> V3 {
        if self.veil <= 0.0 || direction.y < 0.015 {
            return color;
        }
        let reach = 9.0 / (direction.y + 0.03);
        let (x, z) = (direction.x * reach, direction.z * reach);
        let warp = fractal2(x * 0.05, z * 0.05, 3, self.seed + 3) * 6.0;
        let streak = fractal2(x * 0.035 + warp * 0.3, z * 0.20 + x * 0.05 + warp, 6, self.seed + 5);
        let amount = smoothstep(0.50, 0.86, streak) * self.veil * smoothstep(0.015, 0.09, direction.y);
        let near = direction.dot(self.sun).max(0.0);
        color.lerp(self.veil_color + self.halo * (0.5 * near.powf(6.0)), amount)
    }

    fn shaded(&self, direction: V3, dither: f32, disc: V3) -> V3 {
        let clear = self.veiled(direction, self.air(direction)) + disc;
        let ceiling = self.puffs.iter().map(|p| p.center.y + p.radii.y + 1.2).fold(0.0, f32::max);
        if direction.y < 0.002 || self.puffs.is_empty() {
            return clear;
        }
        let (start, end) = ((self.base - 0.2) / direction.y, (ceiling / direction.y).min(140.0));
        let nearest = self.puffs.iter().map(|p| p.center.length() - p.radii.length() - 1.5).fold(f32::MAX, f32::min);
        let farthest = self.puffs.iter().map(|p| p.center.length() + p.radii.length() + 1.5).fold(0.0, f32::max);
        let (start, end) = (start.max(nearest).max(0.5), end.min(farthest));
        if end <= start {
            return clear;
        }
        const COARSE: f32 = 0.42;
        const FINE: f32 = 0.10;
        let along = direction.dot(self.sun);
        let forward = 0.75 + 1.9 * saturate(along).powf(10.0);
        let (mut distance, mut left, mut color) = (start + dither * FINE, 1.0f32, V3::ZERO);
        let mut inside = 0;
        while distance < end && left > 0.02 {
            let p = direction * distance;
            let density = self.density(p, if inside > 0 { 5 } else { 2 });
            if density <= 0.0 {
                distance += if inside > 0 { FINE * 1.6 } else { COARSE };
                inside = (inside - 1).max(0);
                continue;
            }
            if inside == 0 {
                distance -= COARSE * 0.8;
                inside = 7;
                continue;
            }
            inside = 7;
            let mut depth = 0.0;
            let mut step = 0.12;
            let mut q = p;
            for _ in 0..6 {
                q += self.sun * step;
                depth += self.density(q, 3) * step;
                step *= 1.7;
            }
            // Single light plus a weaker, deeper reaching part that stands for light scattered many times.
            let direct = (-depth * 3.4).exp() * 0.82 + (-depth * 0.7).exp() * 0.24;
            let powder = 1.0 - (-density * 3.0).exp() * 0.35;
            let rise = saturate((p.y - self.base) / 3.6);
            let ambient = self.ambient_low.lerp(self.ambient_high, rise);
            let light = self.sunlight * (direct * powder * forward) + ambient * (0.62 + 0.38 * (-depth * 0.4).exp());
            let far = 1.0 - (-distance / self.haze).exp();
            let light = light.lerp(self.air(v3(direction.x, direction.y * 0.6, direction.z).normalized()), far);
            let share = 1.0 - (-density * FINE * 26.0).exp();
            color += light * (share * left);
            left *= 1.0 - share;
            distance += FINE;
        }
        color + clear * left
    }

    /// `sun_radius` is the size of the sun's disc in picture heights. It is drawn round, also far from the middle.
    pub fn paint(&self, outlook: Outlook, sun_radius: f32, width: usize, height: usize) -> Canvas {
        let sun = v3(
            width as f32 * 0.5 + self.sun.x / self.sun.z * outlook.focal * height as f32,
            (outlook.horizon - self.sun.y / self.sun.z * outlook.focal) * height as f32,
            sun_radius * height as f32,
        );
        let mut canvas = Canvas::new(width, height);
        canvas.pixels.par_chunks_mut(width).enumerate().for_each(|(y, row)| {
            for (x, pixel) in row.iter_mut().enumerate() {
                let direction = outlook.direction(x as f32 + 0.5, y as f32 + 0.5, width, height);
                let dither = crate::math::hash(x as i32, y as i32, self.seed);
                let away = ((x as f32 + 0.5 - sun.x).powi(2) + (y as f32 + 0.5 - sun.y).powi(2)).sqrt() / sun.z.max(1e-3);
                let disc = self.sunlight * (5.0 * smoothstep(1.03, 0.97, away) + 0.9 * (-away * 0.55).exp());
                let c = self.shaded(direction, dither, disc);
                *pixel = [c.x, c.y, c.z, 1.0];
            }
        });
        canvas
    }
}

impl Outlook {
    pub fn direction(&self, x: f32, y: f32, width: usize, height: usize) -> V3 {
        let scale = 1.0 / (self.focal * height as f32);
        v3((x - width as f32 * 0.5) * scale, (self.horizon * height as f32 - y) * scale, 1.0).normalized()
    }
}

/// Heaps puffs on each other so that they form a tower. `spread` and `rise` are its half width and its height.
pub fn tower(center: V3, spread: f32, rise: f32, seed: i32) -> Vec<Puff> {
    let random = |i: i32, k: i32| crate::math::hash(i, k, seed);
    (0..16)
        .map(|i| {
            let level = (i as f32 / 15.0).powf(0.9);
            let narrow = lerp(1.0, 0.34, level.powf(0.8));
            let radius = spread * lerp(0.44, 0.30, level) * lerp(0.8, 1.25, random(i, 1));
            Puff {
                center: center
                    + v3(
                        (random(i, 2) * 2.0 - 1.0) * spread * narrow,
                        level * rise + radius * 0.35,
                        (random(i, 3) * 2.0 - 1.0) * spread * narrow * 0.7,
                    ),
                radii: v3(radius * 1.15, radius * 0.95, radius),
            }
        })
        .collect()
}
