use crate::math::{Affine, V2, V3, lerp, saturate, v2, v3};
use crate::raster::{Mask, Nib, Path, rasterize, stroke};
use rayon::prelude::*;
use std::ops::Range;

/// Premultiplied colour in linear light plus opacity.
pub type Pixel = [f32; 4];

#[derive(Clone)]
pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Pixel>,
}

#[derive(Clone, Copy, Debug)]
pub enum Paint {
    Flat(V3),
    Linear { from: V2, to: V2, start: V3, end: V3 },
    Radial { center: V2, radius: f32, inner: V3, outer: V3 },
}

impl From<V3> for Paint {
    fn from(color: V3) -> Paint {
        Paint::Flat(color)
    }
}

impl Paint {
    #[inline(always)]
    fn at(&self, x: f32, y: f32) -> V3 {
        match *self {
            Paint::Flat(color) => color,
            Paint::Linear { from, to, start, end } => {
                let axis = to - from;
                let t = saturate((v2(x, y) - from).dot(axis) / axis.dot(axis).max(1e-6));
                start.lerp(end, t * t * (3.0 - 2.0 * t))
            }
            Paint::Radial { center, radius, inner, outer } => {
                let t = saturate((v2(x, y) - center).length() / radius);
                inner.lerp(outer, t * t * (3.0 - 2.0 * t))
            }
        }
    }
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Canvas {
        Canvas { width, height, pixels: vec![[0.0; 4]; width * height] }
    }

    pub fn like(other: &Canvas) -> Canvas {
        Canvas::new(other.width, other.height)
    }

    pub fn flood(&mut self, color: V3) {
        self.pixels.fill([color.x, color.y, color.z, 1.0]);
    }

    /// Writes the raw picture, so that a slow painting is done only once.
    pub fn save(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let mut bytes = Vec::with_capacity(16 + self.pixels.len() * 16);
        bytes.extend((self.width as u64).to_le_bytes());
        bytes.extend((self.height as u64).to_le_bytes());
        bytes.extend(self.pixels.iter().flatten().flat_map(|value| value.to_le_bytes()));
        // A finished file appears at once, so an interrupted run leaves no half picture behind.
        let draft = path.with_extension("draft");
        std::fs::write(&draft, bytes)?;
        std::fs::rename(draft, path)
    }

    /// Reads a picture written by `save`. Returns nothing if there is no such file.
    pub fn load(path: &std::path::Path) -> std::io::Result<Option<Canvas>> {
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let damaged = || std::io::Error::other(format!("{} is damaged", path.display()));
        let (head, body) = bytes.split_at_checked(16).ok_or_else(damaged)?;
        let size = |part: &[u8]| part.iter().rev().fold(0usize, |sum, byte| sum << 8 | *byte as usize);
        let (width, height) = (size(&head[..8]), size(&head[8..]));
        if body.len() != width * height * 16 {
            return Err(damaged());
        }
        let value = |part: &[u8]| f32::from_le_bytes([part[0], part[1], part[2], part[3]]);
        let pixels = body.chunks_exact(16).map(|p| [value(&p[..4]), value(&p[4..8]), value(&p[8..12]), value(&p[12..])]).collect();
        Ok(Some(Canvas { width, height, pixels }))
    }

    pub fn mask(&self, path: &Path) -> Mask {
        rasterize(path, self.width, self.height)
    }

    /// Paints every covered pixel with the colour and opacity that `color` returns for it.
    pub fn fill_with(&mut self, mask: &Mask, color: impl Fn(f32, f32) -> (V3, f32)) {
        let (rows, columns) = self.shared_area(mask);
        for row in rows {
            let y = (mask.y + row as i32) as usize;
            for column in columns.clone() {
                let coverage = mask.coverage[row * mask.width + column];
                if coverage <= 0.0 {
                    continue;
                }
                let x = (mask.x + column as i32) as usize;
                let (c, opacity) = color(x as f32 + 0.5, y as f32 + 0.5);
                let alpha = coverage * opacity;
                let pixel = &mut self.pixels[y * self.width + x];
                let keep = 1.0 - alpha;
                *pixel = [
                    pixel[0] * keep + c.x * alpha,
                    pixel[1] * keep + c.y * alpha,
                    pixel[2] * keep + c.z * alpha,
                    pixel[3] * keep + alpha,
                ];
            }
        }
    }

    pub fn fill(&mut self, mask: &Mask, paint: impl Into<Paint>, opacity: f32) {
        let paint = paint.into();
        self.fill_with(mask, |x, y| (paint.at(x, y), opacity));
    }

    /// The rows and columns of the mask that lie inside the picture.
    fn shared_area(&self, mask: &Mask) -> (Range<usize>, Range<usize>) {
        let inside = |start: i32, length: usize, limit: usize| {
            let low = (-start).clamp(0, length as i32) as usize;
            let high = (limit as i32 - start).clamp(low as i32, length as i32) as usize;
            low..high
        };
        (inside(mask.y, mask.height, self.height), inside(mask.x, mask.width, self.width))
    }

    /// The opacity of this cel, to light its edge or to let it throw a shadow.
    pub fn alpha(&self) -> Mask {
        let covered = |y: usize| self.pixels[y * self.width..(y + 1) * self.width].iter().any(|p| p[3] > 0.0);
        let Some(top) = (0..self.height).find(|y| covered(*y)) else { return Mask::default() };
        let bottom = (0..self.height).rev().find(|y| covered(*y)).unwrap_or(top);
        Mask::from_function(0, top as i32, self.width, bottom + 1 - top, |x, y| self.pixels[y as usize * self.width + x as usize][3])
    }

    /// The shadow that this cel throws when it is moved by `by` pixels. Beyond the border of the picture the cel goes on.
    pub fn cast(&self, by: V2) -> Mask {
        let (across, down) = (by.x.round() as i32, by.y.round() as i32);
        Mask::from_function(0, 0, self.width, self.height, |x, y| {
            let x = (x - across).clamp(0, self.width as i32 - 1) as usize;
            let y = (y - down).clamp(0, self.height as i32 - 1) as usize;
            self.pixels[y * self.width + x][3]
        })
    }

    /// The edge of this cel on the side `toward`, as wide as `toward` in pixels. This is where a light from behind
    /// catches the drawing. The border of the picture does not count as an edge.
    pub fn rim(&self, toward: V2) -> Mask {
        let (across, down) = (toward.x.round() as i32, toward.y.round() as i32);
        let alpha = |x: i32, y: i32| {
            let x = x.clamp(0, self.width as i32 - 1) as usize;
            let y = y.clamp(0, self.height as i32 - 1) as usize;
            self.pixels[y * self.width + x][3]
        };
        let mut rim = self.alpha();
        for (i, coverage) in rim.coverage.iter_mut().enumerate() {
            let (x, y) = ((i % rim.width) as i32 + rim.x, (i / rim.width) as i32 + rim.y);
            *coverage *= 1.0 - alpha(x + across, y + down);
        }
        rim
    }

    /// Paints only where this cel already has paint. The outline of the cel stays as it is.
    pub fn paint_over(&mut self, mask: &Mask, paint: impl Into<Paint>, opacity: f32) {
        let paint = paint.into();
        self.modulate_at(mask, |x, y, pixel, amount| {
            let color = paint.at(x, y);
            let a = amount * opacity;
            [
                lerp(pixel[0], color.x * pixel[3], a),
                lerp(pixel[1], color.y * pixel[3], a),
                lerp(pixel[2], color.z * pixel[3], a),
                pixel[3],
            ]
        });
    }

    /// Removes the paint inside the mask.
    pub fn cut(&mut self, mask: &Mask) {
        self.modulate_at(mask, |_, _, pixel, amount| pixel.map(|value| value * (1.0 - amount)));
    }

    /// Erases everything outside `mask`.
    pub fn keep(&mut self, mask: &Mask) {
        self.adjust(|x, y, p| {
            let amount = mask.at(x as i32, y as i32);
            p.map(|value| value * amount)
        });
    }

    /// Multiplies this cel with a colour that changes across the picture.
    pub fn tint(&mut self, paint: impl Into<Paint>) {
        let paint = paint.into();
        self.adjust(|x, y, p| {
            let color = paint.at(x, y);
            [p[0] * color.x, p[1] * color.y, p[2] * color.z, p[3]]
        });
    }

    /// Darkens what is already there, like a transparent shadow cel.
    pub fn multiply(&mut self, mask: &Mask, color: V3, opacity: f32) {
        self.modulate_at(mask, |_, _, pixel, amount| {
            let factor = V3::splat(1.0).lerp(color, amount * opacity);
            [pixel[0] * factor.x, pixel[1] * factor.y, pixel[2] * factor.z, pixel[3]]
        });
    }

    /// Adds light without changing opacity.
    pub fn glow(&mut self, mask: &Mask, color: V3, strength: f32) {
        self.modulate_at(mask, |_, _, pixel, amount| {
            let light = color * (amount * strength * pixel[3]);
            [pixel[0] + light.x, pixel[1] + light.y, pixel[2] + light.z, pixel[3]]
        });
    }

    fn modulate_at(&mut self, mask: &Mask, change: impl Fn(f32, f32, Pixel, f32) -> Pixel) {
        let (rows, columns) = self.shared_area(mask);
        for row in rows {
            let y = (mask.y + row as i32) as usize;
            for column in columns.clone() {
                let amount = mask.coverage[row * mask.width + column];
                if amount > 0.0 {
                    let x = (mask.x + column as i32) as usize;
                    let pixel = &mut self.pixels[y * self.width + x];
                    *pixel = change(x as f32 + 0.5, y as f32 + 0.5, *pixel, amount);
                }
            }
        }
    }

    pub fn fill_path(&mut self, path: &Path, paint: impl Into<Paint>, opacity: f32) {
        let mask = self.mask(path);
        self.fill(&mask, paint, opacity);
    }

    pub fn ink(&mut self, points: &[V2], nib: Nib, color: V3, opacity: f32) {
        let mask = self.mask(&stroke(points, nib));
        self.fill(&mask, color, opacity);
    }

    /// Lays another cel of the same size on top.
    pub fn over(&mut self, top: &Canvas, opacity: f32) {
        self.pixels.par_iter_mut().zip(&top.pixels).for_each(|(below, above)| {
            let keep = 1.0 - above[3] * opacity;
            for channel in 0..4 {
                below[channel] = below[channel] * keep + above[channel] * opacity;
            }
        });
    }

    pub fn add_light(&mut self, light: &Canvas, strength: f32) {
        self.pixels.par_iter_mut().zip(&light.pixels).for_each(|(below, above)| {
            for channel in 0..3 {
                below[channel] += above[channel] * strength;
            }
        });
    }

    /// Mixes the picture toward `color` by the amount that `amount` returns for each pixel.
    pub fn veil(&mut self, color: V3, amount: impl Fn(f32, f32) -> f32 + Sync) {
        let width = self.width;
        self.pixels.par_chunks_mut(width).enumerate().for_each(|(y, row)| {
            for (x, pixel) in row.iter_mut().enumerate() {
                let a = saturate(amount(x as f32 + 0.5, y as f32 + 0.5));
                pixel[0] = lerp(pixel[0], color.x, a);
                pixel[1] = lerp(pixel[1], color.y, a);
                pixel[2] = lerp(pixel[2], color.z, a);
                pixel[3] = lerp(pixel[3], 1.0, a);
            }
        });
    }

    /// Changes each pixel on its own.
    pub fn adjust(&mut self, change: impl Fn(f32, f32, Pixel) -> Pixel + Sync) {
        let width = self.width;
        self.pixels.par_chunks_mut(width).enumerate().for_each(|(y, row)| {
            for (x, pixel) in row.iter_mut().enumerate() {
                *pixel = change(x as f32 + 0.5, y as f32 + 0.5, *pixel);
            }
        });
    }

    #[inline(always)]
    pub fn sample(&self, x: f32, y: f32) -> Pixel {
        let (x, y) = (x - 0.5, y - 0.5);
        let (xf, yf) = (x.floor(), y.floor());
        let (u, v) = (x - xf, y - yf);
        let clamp_x = |i: i32| i.clamp(0, self.width as i32 - 1) as usize;
        let clamp_y = |i: i32| i.clamp(0, self.height as i32 - 1) as usize;
        let (xi, yi) = (xf as i32, yf as i32);
        let (top, bottom) = (clamp_y(yi) * self.width, clamp_y(yi + 1) * self.width);
        let (left, right) = (clamp_x(xi), clamp_x(xi + 1));
        let (a, b) = (&self.pixels[top + left], &self.pixels[top + right]);
        let (c, d) = (&self.pixels[bottom + left], &self.pixels[bottom + right]);
        let mut out = [0.0; 4];
        for channel in 0..4 {
            out[channel] = lerp(lerp(a[channel], b[channel], u), lerp(c[channel], d[channel], u), v);
        }
        out
    }

    /// Draws this picture through a camera move. `placement` maps picture points to screen points.
    pub fn placed(&self, placement: Affine, width: usize, height: usize) -> Canvas {
        let determinant = placement.a * placement.d - placement.b * placement.c;
        let inverse = 1.0 / determinant;
        let mut out = Canvas::new(width, height);
        out.pixels.par_chunks_mut(width).enumerate().for_each(|(y, row)| {
            for (x, pixel) in row.iter_mut().enumerate() {
                let dx = x as f32 + 0.5 - placement.e;
                let dy = y as f32 + 0.5 - placement.f;
                let sx = (placement.d * dx - placement.c * dy) * inverse;
                let sy = (-placement.b * dx + placement.a * dy) * inverse;
                if sx >= 0.0 && sy >= 0.0 && sx <= self.width as f32 && sy <= self.height as f32 {
                    *pixel = self.sample(sx, sy);
                }
            }
        });
        out
    }

    pub fn halved(&self) -> Canvas {
        let (width, height) = (self.width.div_ceil(2), self.height.div_ceil(2));
        let mut out = Canvas::new(width, height);
        out.pixels.par_chunks_mut(width).enumerate().for_each(|(y, row)| {
            let (y0, y1) = (y * 2, (y * 2 + 1).min(self.height - 1));
            for (x, pixel) in row.iter_mut().enumerate() {
                let (x0, x1) = (x * 2, (x * 2 + 1).min(self.width - 1));
                let corners = [
                    &self.pixels[y0 * self.width + x0],
                    &self.pixels[y0 * self.width + x1],
                    &self.pixels[y1 * self.width + x0],
                    &self.pixels[y1 * self.width + x1],
                ];
                for channel in 0..4 {
                    pixel[channel] = corners.iter().map(|c| c[channel]).sum::<f32>() * 0.25;
                }
            }
        });
        out
    }

    pub fn resized(&self, width: usize, height: usize) -> Canvas {
        let (sx, sy) = (self.width as f32 / width as f32, self.height as f32 / height as f32);
        let mut out = Canvas::new(width, height);
        out.pixels.par_chunks_mut(width).enumerate().for_each(|(y, row)| {
            for (x, pixel) in row.iter_mut().enumerate() {
                *pixel = self.sample((x as f32 + 0.5) * sx, (y as f32 + 0.5) * sy);
            }
        });
        out
    }

    fn transposed(&self) -> Canvas {
        let mut out = Canvas::new(self.height, self.width);
        out.pixels.par_chunks_mut(self.height).enumerate().for_each(|(x, column)| {
            for (y, pixel) in column.iter_mut().enumerate() {
                *pixel = self.pixels[y * self.width + x];
            }
        });
        out
    }

    fn box_blur_rows(&mut self, radius: f32) {
        let whole = radius.floor() as i32;
        let part = radius - whole as f32;
        let weight = 1.0 / (2.0 * radius + 1.0);
        let width = self.width as i32;
        self.pixels.par_chunks_mut(self.width).for_each_init(Vec::new, |copy: &mut Vec<Pixel>, row| {
            copy.clear();
            copy.extend_from_slice(row);
            let at = |i: i32| copy[i.clamp(0, width - 1) as usize];
            let mut sum = [0.0f32; 4];
            for i in -whole..=whole {
                let p = at(i);
                for channel in 0..4 {
                    sum[channel] += p[channel];
                }
            }
            for x in 0..width {
                let (outer_left, outer_right) = (at(x - whole - 1), at(x + whole + 1));
                let leaving = at(x - whole);
                let pixel = &mut row[x as usize];
                for channel in 0..4 {
                    pixel[channel] = (sum[channel] + part * (outer_left[channel] + outer_right[channel])) * weight;
                    sum[channel] += outer_right[channel] - leaving[channel];
                }
            }
        });
    }

    /// A soft Gaussian-like blur. Large blurs run on a smaller copy.
    pub fn blurred(&self, sigma: f32) -> Canvas {
        if sigma < 0.3 {
            return self.clone();
        }
        if sigma > 10.0 && self.width > 64 {
            return self.halved().blurred(sigma * 0.5).resized(self.width, self.height);
        }
        let radius = (((sigma * sigma * 4.0 + 1.0).sqrt()) - 1.0) * 0.5;
        let mut out = self.clone();
        for _ in 0..3 {
            out.box_blur_rows(radius);
        }
        let mut turned = out.transposed();
        for _ in 0..3 {
            turned.box_blur_rows(radius);
        }
        turned.transposed()
    }

    /// Blur of a round camera aperture. Bright points grow into discs.
    pub fn defocused(&self, radius: f32) -> Canvas {
        if radius < 0.6 {
            return self.clone();
        }
        if radius > 9.0 && self.width > 64 {
            return self.halved().defocused(radius * 0.5).resized(self.width, self.height);
        }
        let (width, height) = (self.width, self.height);
        let mut sums = vec![[0.0f32; 4]; (width + 1) * height];
        sums.par_chunks_mut(width + 1).enumerate().for_each(|(y, row)| {
            let mut sum = [0.0f32; 4];
            for x in 0..width {
                let p = self.pixels[y * width + x];
                for channel in 0..4 {
                    sum[channel] += p[channel];
                }
                row[x + 1] = sum;
            }
        });
        let reach = radius.ceil() as i32;
        let spans: Vec<(i32, f32)> = (-reach..=reach)
            .filter_map(|dy| {
                let half = radius * radius + 0.25 - (dy * dy) as f32;
                (half > 0.0).then(|| (dy, half.sqrt()))
            })
            .collect();
        let mut out = Canvas::new(width, height);
        out.pixels.par_chunks_mut(width).enumerate().for_each(|(y, row)| {
            for (x, pixel) in row.iter_mut().enumerate() {
                let mut sum = [0.0f32; 4];
                let mut area = 0.0;
                let center = x as f32 + 0.5;
                for (dy, half) in &spans {
                    let sy = (y as i32 + dy).clamp(0, height as i32 - 1) as usize;
                    let line = &sums[sy * (width + 1)..(sy + 1) * (width + 1)];
                    let (left, right) = ((center - half).max(0.0), (center + half).min(width as f32));
                    let up_to = |edge: f32, channel: usize| {
                        let cell = edge as usize;
                        let next = (cell + 1).min(width);
                        lerp(line[cell][channel], line[next][channel], edge - cell as f32)
                    };
                    for (channel, total) in sum.iter_mut().enumerate() {
                        *total += up_to(right, channel) - up_to(left, channel);
                    }
                    area += right - left;
                }
                let weight = 1.0 / area;
                *pixel = sum.map(|channel| channel * weight);
            }
        });
        out
    }

    pub fn color_at(&self, x: usize, y: usize) -> V3 {
        let p = self.pixels[y * self.width + x];
        v3(p[0], p[1], p[2])
    }
}
