use crate::canvas::Canvas;
use crate::math::{V3, hash, lerp, linear_to_srgb, saturate, smoothstep, v3};
use rayon::prelude::*;

/// The look of the finished film.
#[derive(Clone, Copy, Debug)]
pub struct Grade {
    pub exposure: f32,
    pub contrast: f32,
    pub saturation: f32,
    /// Tint of the dark tones.
    pub shadows: V3,
    /// Tint of the bright tones.
    pub highlights: V3,
    pub bloom: f32,
    pub bloom_from: f32,
    pub vignette: f32,
    pub grain: f32,
}

impl Default for Grade {
    fn default() -> Grade {
        Grade {
            exposure: 1.0,
            contrast: 1.06,
            saturation: 1.0,
            shadows: v3(0.94, 0.99, 1.08),
            highlights: v3(1.0, 1.0, 1.0),
            bloom: 0.35,
            bloom_from: 0.55,
            vignette: 0.30,
            grain: 0.022,
        }
    }
}

/// Lets bright areas bleed into their surroundings like light in a lens.
pub fn bloomed(canvas: &Canvas, from: f32, strength: f32) -> Canvas {
    let mut bright = canvas.halved();
    bright.adjust(|_, _, p| {
        let peak = p[0].max(p[1]).max(p[2]);
        let keep = smoothstep(from, from + 0.45, peak);
        [p[0] * keep, p[1] * keep, p[2] * keep, 1.0]
    });
    let scale = canvas.height as f32 / 1080.0;
    let near = bright.blurred(7.0 * scale);
    let far = bright.halved().blurred(26.0 * scale);
    let mut out = canvas.clone();
    out.add_light(&near.resized(canvas.width, canvas.height), strength * 0.45);
    out.add_light(&far.resized(canvas.width, canvas.height), strength * 0.55);
    out
}

/// Rolls bright values off softly instead of cutting them.
#[inline(always)]
fn shoulder(x: f32) -> f32 {
    const KNEE: f32 = 0.78;
    if x <= KNEE { x } else { KNEE + (1.0 - KNEE) * (1.0 - (-(x - KNEE) / (1.0 - KNEE)).exp()) }
}

/// Produces the 8-bit picture. `drawing` changes the grain from frame to frame.
pub fn finish(canvas: &Canvas, grade: &Grade, frame: i32) -> Vec<u8> {
    let canvas = &if grade.bloom > 0.0 { bloomed(canvas, grade.bloom_from, grade.bloom) } else { canvas.clone() };
    let (width, height) = (canvas.width, canvas.height);
    let grain_cell = (height as f32 / 1080.0 * 1.6).max(1.0);
    let mut bytes = vec![0u8; width * height * 3];
    bytes.par_chunks_mut(width * 3).enumerate().for_each(|(y, row)| {
        for x in 0..width {
            let color = canvas.color_at(x, y) * grade.exposure;
            let luminance = color.luminance();
            let color = V3::splat(luminance).lerp(color, grade.saturation).max(V3::ZERO);
            let tone = smoothstep(0.0, 0.5, luminance);
            let color = color * grade.shadows.lerp(grade.highlights, tone);
            let u = (x as f32 + 0.5) / width as f32 - 0.5;
            let v = (y as f32 + 0.5) / height as f32 - 0.5;
            let falloff = 1.0 - grade.vignette * smoothstep(0.12, 0.62, u * u + v * v * 1.1);
            let (gx, gy) = ((x as f32 / grain_cell) as i32, (y as f32 / grain_cell) as i32);
            let noise = hash(gx, gy, frame * 7 + 1) + hash(gx, gy, frame * 7 + 2) - 1.0;
            let fine = hash(x as i32, y as i32, frame * 7 + 3) - 0.5;
            for (channel, value) in [color.x, color.y, color.z].into_iter().enumerate() {
                let display = linear_to_srgb(shoulder(value * falloff));
                let contrasted = lerp(0.42, display, grade.contrast);
                let grained = contrasted + noise * grade.grain * (1.0 - 0.6 * display) + fine * (1.5 / 255.0);
                row[x * 3 + channel] = (saturate(grained) * 255.0 + 0.5) as u8;
            }
        }
    });
    bytes
}
