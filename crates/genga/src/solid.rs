//! Rounded bodies described by distance functions and drawn as inked cels.

use crate::math::{V3, lerp, saturate, smoothstep, v3};
use crate::world::{Camera, FIRST_BODY_SURFACE, Plate};
use rayon::prelude::*;

/// What a cel painter needs to know about one point of a body.
#[derive(Clone, Copy, Debug)]
pub struct Cel {
    pub color: V3,
    /// Moves the border between light and shadow. Folds are drawn with this.
    pub fold: f32,
    /// Strength of a hard highlight, for metal and hair.
    pub shine: f32,
}

pub trait Body: Sync {
    /// Centre and radius of a sphere that contains the body.
    fn bounds(&self) -> (V3, f32);
    /// Distance to the surface and the number of the nearest part. Ink lines run between parts.
    fn nearest(&self, p: V3) -> (f32, u32);
    fn cel(&self, p: V3, normal: V3, part: u32) -> Cel;
}

#[derive(Clone, Copy, Debug)]
pub struct CelLight {
    /// Direction toward the main light.
    pub key: V3,
    pub lit: V3,
    pub shade: V3,
    /// Position of the light border, -1..1. Higher values give more shadow.
    pub border: f32,
    pub rim: V3,
    pub rim_color: V3,
    pub rim_width: f32,
    pub ink: V3,
    /// Line width in pixels of a 2160-row picture.
    pub ink_width: f32,
    pub ink_opacity: f32,
}

pub fn sphere(p: V3, center: V3, radius: f32) -> f32 {
    (p - center).length() - radius
}

/// Approximate distance to an axis-aligned ellipsoid. Exact at the surface.
pub fn ellipsoid(p: V3, radii: V3) -> f32 {
    let scaled = v3(p.x / radii.x, p.y / radii.y, p.z / radii.z);
    let k0 = scaled.length();
    let k1 = v3(scaled.x / radii.x, scaled.y / radii.y, scaled.z / radii.z).length();
    if k1 < 1e-9 { -radii.x.min(radii.y).min(radii.z) } else { k0 * (k0 - 1.0) / k1 }
}

pub fn rounded_box(p: V3, half: V3, radius: f32) -> f32 {
    let q = p.abs() - half + V3::splat(radius);
    q.max(V3::ZERO).length() + q.x.max(q.y).max(q.z).min(0.0) - radius
}

pub fn capsule(p: V3, a: V3, b: V3, radius: f32) -> f32 {
    let (pa, ba) = (p - a, b - a);
    let t = saturate(pa.dot(ba) / ba.dot(ba).max(1e-9));
    (pa - ba * t).length() - radius
}

/// A capsule whose radius changes from `from` to `to`.
#[inline]
pub fn limb(p: V3, a: V3, b: V3, from: f32, to: f32) -> f32 {
    let (pa, ba) = (p - a, b - a);
    let t = saturate(pa.dot(ba) / ba.dot(ba).max(1e-9));
    (pa - ba * t).length() - lerp(from, to, t)
}

/// Joins two distances with a soft fillet of about size `k`.
#[inline(always)]
pub fn blend(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// Removes `b` from `a` with a soft edge.
#[inline(always)]
pub fn carve(a: f32, b: f32, k: f32) -> f32 {
    -blend(-a, b, k)
}

fn normal_at(body: &dyn Body, p: V3, e: f32) -> V3 {
    let (a, b, c, d) = (v3(1.0, -1.0, -1.0), v3(-1.0, -1.0, 1.0), v3(-1.0, 1.0, -1.0), v3(1.0, 1.0, 1.0));
    (a * body.nearest(p + a * e).0 + b * body.nearest(p + b * e).0 + c * body.nearest(p + c * e).0 + d * body.nearest(p + d * e).0)
        .normalized()
}

/// Draws one body into the plate.
pub fn march(body: &dyn Body, camera: &Camera, light: &CelLight, mirror: Option<(V3, V3)>, plate: &mut Plate) {
    let (center, radius) = body.bounds();
    let (width, height) = (plate.width, plate.height);
    let (middle, depth) = camera.project(center, width, height);
    if depth < -radius {
        return;
    }
    let reach = if depth > radius * 1.2 {
        radius * camera.scale_at((depth * depth - radius * radius).sqrt() / depth * (depth * depth - radius * radius).sqrt(), height)
    } else {
        f32::MAX
    };
    let limit = |value: f32, size: usize| value.clamp(0.0, size as f32) as usize;
    let (x0, x1) = (limit(middle.x - reach, width), limit(middle.x + reach + 1.0, width));
    let (y0, y1) = (limit(middle.y - reach, height), limit(middle.y + reach + 1.0, height));
    let pixel_size = 1.0 / (camera.focal * height as f32);
    const BLOCK: usize = 4;

    plate.bands(BLOCK).for_each(|(band, colors, depths, surfaces)| {
        let first_row = band * BLOCK;
        if first_row + BLOCK <= y0 || first_row >= y1 {
            return;
        }
        let rows = colors.len() / width;
        for block in (x0 / BLOCK)..x1.div_ceil(BLOCK) {
            let first_column = block * BLOCK;
            let middle = camera.ray((first_column + BLOCK / 2) as f32, (first_row + BLOCK / 2) as f32, width, height);
            let cone = pixel_size * BLOCK as f32 * 0.75;
            let Some(start) = approach(body, camera.eye, middle, center, radius, cone) else { continue };
            for row in 0..rows {
                for x in first_column..(first_column + BLOCK).min(width) {
                    let index = row * width + x;
                    let ray = camera.ray(x as f32 + 0.5, (first_row + row) as f32 + 0.5, width, height);
                    let stretch = 1.0 / ray.length();
                    let mut distance = start;
                    let mut found = None;
                    for _ in 0..90 {
                        let (gap, part) = body.nearest(camera.eye + ray * distance);
                        if gap < distance * pixel_size * 0.35 {
                            found = Some(part);
                            break;
                        }
                        distance += gap * stretch;
                        if distance > depths[index] || distance > depth + radius * 1.5 {
                            break;
                        }
                    }
                    let Some(part) = found else { continue };
                    let p = camera.eye + ray * distance;
                    if distance >= depths[index] || mirror.is_some_and(|(point, normal)| (p - point).dot(normal) < 0.0) {
                        continue;
                    }
                    let normal = normal_at(body, p, (distance * pixel_size).max(2e-4));
                    depths[index] = distance;
                    surfaces[index] = FIRST_BODY_SURFACE + part;
                    colors[index] = shaded(body.cel(p, normal, part), normal, ray.normalized(), light);
                }
            }
        }
    });
}

/// Marches one wide ray for a block of pixels. Returns a safe start distance, or nothing if the block is empty.
fn approach(body: &dyn Body, eye: V3, ray: V3, center: V3, radius: f32, cone: f32) -> Option<f32> {
    let length = ray.length();
    let direction = ray / length;
    let along = (center - eye).dot(direction);
    let aside = ((center - eye) - direction * along).length();
    if aside > radius + cone * along.max(0.0) {
        return None;
    }
    let half = (radius * radius - aside * aside).max(0.0).sqrt();
    let mut distance = (along - half).max(0.01);
    let end = along + half + radius * 0.1;
    for _ in 0..64 {
        let gap = body.nearest(eye + direction * distance).0;
        let width = cone * distance;
        if gap < width {
            return Some(((distance - width) / length).max(0.005));
        }
        distance += (gap - width * 0.5).max(width * 0.5);
        if distance > end {
            return None;
        }
    }
    Some((distance / length).max(0.005))
}

fn shaded(cel: Cel, normal: V3, view: V3, light: &CelLight) -> V3 {
    let facing = normal.dot(light.key) + cel.fold;
    let lit = smoothstep(light.border - 0.018, light.border + 0.018, facing);
    let mut color = cel.color * light.shade.lerp(light.lit, lit);
    let edge = 1.0 + normal.dot(view);
    let rim = smoothstep(1.0 - light.rim_width, 1.0 - light.rim_width + 0.05, edge) * smoothstep(0.0, 0.12, normal.dot(light.rim));
    color += light.rim_color * rim;
    if cel.shine > 0.0 {
        let half = (light.key - view).normalized();
        color += light.lit * (cel.shine * smoothstep(0.93, 0.95, normal.dot(half)));
    }
    color
}
