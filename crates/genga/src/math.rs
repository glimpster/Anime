use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn v2(x: f32, y: f32) -> V2 {
    V2 { x, y }
}

pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

macro_rules! vector_operators {
    ($vector:ident, $($field:ident),+) => {
        impl Add for $vector { type Output = Self; #[inline(always)] fn add(self, o: Self) -> Self { Self { $($field: self.$field + o.$field),+ } } }
        impl Sub for $vector { type Output = Self; #[inline(always)] fn sub(self, o: Self) -> Self { Self { $($field: self.$field - o.$field),+ } } }
        impl Mul for $vector { type Output = Self; #[inline(always)] fn mul(self, o: Self) -> Self { Self { $($field: self.$field * o.$field),+ } } }
        impl Mul<f32> for $vector { type Output = Self; #[inline(always)] fn mul(self, s: f32) -> Self { Self { $($field: self.$field * s),+ } } }
        impl Div<f32> for $vector { type Output = Self; #[inline(always)] fn div(self, s: f32) -> Self { self * (1.0 / s) } }
        impl Neg for $vector { type Output = Self; #[inline(always)] fn neg(self) -> Self { Self { $($field: -self.$field),+ } } }
        impl AddAssign for $vector { #[inline(always)] fn add_assign(&mut self, o: Self) { *self = *self + o; } }
        impl SubAssign for $vector { #[inline(always)] fn sub_assign(&mut self, o: Self) { *self = *self - o; } }
        impl MulAssign<f32> for $vector { #[inline(always)] fn mul_assign(&mut self, s: f32) { *self = *self * s; } }
        impl $vector {
            #[inline(always)] pub fn dot(self, o: Self) -> f32 { 0.0 $(+ self.$field * o.$field)+ }
            #[inline(always)] pub fn length(self) -> f32 { self.dot(self).sqrt() }
            #[inline(always)] pub fn normalized(self) -> Self { let l = self.length(); if l > 1e-12 { self * (1.0 / l) } else { self } }
            #[inline(always)] pub fn lerp(self, o: Self, t: f32) -> Self { self + (o - self) * t }
        }
    };
}

vector_operators!(V2, x, y);
vector_operators!(V3, x, y, z);

impl V2 {
    pub const fn splat(s: f32) -> V2 {
        V2 { x: s, y: s }
    }
    #[inline(always)]
    pub fn perpendicular(self) -> V2 {
        v2(-self.y, self.x)
    }
    pub fn rotated(self, angle: f32) -> V2 {
        let (s, c) = angle.sin_cos();
        v2(self.x * c - self.y * s, self.x * s + self.y * c)
    }
}

impl Div for V3 {
    type Output = V3;
    #[inline(always)]
    fn div(self, o: V3) -> V3 {
        v3(self.x / o.x, self.y / o.y, self.z / o.z)
    }
}

impl V3 {
    pub const ZERO: V3 = v3(0.0, 0.0, 0.0);
    pub const UP: V3 = v3(0.0, 1.0, 0.0);
    #[inline(always)]
    pub const fn splat(s: f32) -> V3 {
        v3(s, s, s)
    }
    #[inline(always)]
    pub fn cross(self, o: V3) -> V3 {
        v3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    #[inline(always)]
    pub fn min(self, o: V3) -> V3 {
        v3(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z))
    }
    #[inline(always)]
    pub fn max(self, o: V3) -> V3 {
        v3(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z))
    }
    #[inline(always)]
    pub fn abs(self) -> V3 {
        v3(self.x.abs(), self.y.abs(), self.z.abs())
    }
    #[inline(always)]
    pub fn luminance(self) -> f32 {
        self.dot(v3(0.2126, 0.7152, 0.0722))
    }
    pub fn rotated_y(self, angle: f32) -> V3 {
        let (s, c) = angle.sin_cos();
        v3(self.x * c + self.z * s, self.y, -self.x * s + self.z * c)
    }
    pub fn rotated_x(self, angle: f32) -> V3 {
        let (s, c) = angle.sin_cos();
        v3(self.x, self.y * c - self.z * s, self.y * s + self.z * c)
    }
    pub fn rotated_z(self, angle: f32) -> V3 {
        let (s, c) = angle.sin_cos();
        v3(self.x * c - self.y * s, self.x * s + self.y * c, self.z)
    }
}

/// An orthonormal frame. `x`, `y` and `z` are the world directions of the local axes.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub origin: V3,
    pub x: V3,
    pub y: V3,
    pub z: V3,
}

impl Frame {
    pub const IDENTITY: Frame = Frame {
        origin: V3::ZERO,
        x: v3(1.0, 0.0, 0.0),
        y: v3(0.0, 1.0, 0.0),
        z: v3(0.0, 0.0, 1.0),
    };
    /// Builds a frame whose `y` axis points along `along` and whose `z` axis is as close to `facing` as possible.
    pub fn along(origin: V3, along: V3, facing: V3) -> Frame {
        let y = along.normalized();
        let x = y.cross(facing).normalized();
        let z = x.cross(y);
        Frame { origin, x, y, z }
    }
    #[inline(always)]
    pub fn to_world(&self, p: V3) -> V3 {
        self.origin + self.direction(p)
    }
    #[inline(always)]
    pub fn direction(&self, d: V3) -> V3 {
        self.x * d.x + self.y * d.y + self.z * d.z
    }
    #[inline(always)]
    pub fn to_local(&self, p: V3) -> V3 {
        self.direction_to_local(p - self.origin)
    }
    #[inline(always)]
    pub fn direction_to_local(&self, d: V3) -> V3 {
        v3(d.dot(self.x), d.dot(self.y), d.dot(self.z))
    }
    pub fn rotated_local(&self, rotate: impl Fn(V3) -> V3) -> Frame {
        Frame {
            origin: self.origin,
            x: self.direction(rotate(v3(1.0, 0.0, 0.0))),
            y: self.direction(rotate(v3(0.0, 1.0, 0.0))),
            z: self.direction(rotate(v3(0.0, 0.0, 1.0))),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Affine {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub e: f32,
    pub f: f32,
}

impl Affine {
    pub const IDENTITY: Affine = Affine { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 };
    pub fn translate(x: f32, y: f32) -> Affine {
        Affine { e: x, f: y, ..Affine::IDENTITY }
    }
    pub fn scale(x: f32, y: f32) -> Affine {
        Affine { a: x, d: y, ..Affine::IDENTITY }
    }
    pub fn rotate(angle: f32) -> Affine {
        let (s, c) = angle.sin_cos();
        Affine { a: c, b: s, c: -s, d: c, e: 0.0, f: 0.0 }
    }
    /// Applies `self` first and `next` second.
    pub fn then(self, next: Affine) -> Affine {
        Affine {
            a: next.a * self.a + next.c * self.b,
            b: next.b * self.a + next.d * self.b,
            c: next.a * self.c + next.c * self.d,
            d: next.b * self.c + next.d * self.d,
            e: next.a * self.e + next.c * self.f + next.e,
            f: next.b * self.e + next.d * self.f + next.f,
        }
    }
    #[inline(always)]
    pub fn apply(&self, p: V2) -> V2 {
        v2(self.a * p.x + self.c * p.y + self.e, self.b * p.x + self.d * p.y + self.f)
    }
    pub fn mean_scale(&self) -> f32 {
        (self.a * self.d - self.b * self.c).abs().sqrt()
    }
}

#[inline(always)]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline(always)]
pub fn saturate(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

/// Position of `x` between `from` and `to`, limited to 0..1.
#[inline(always)]
pub fn progress(from: f32, to: f32, x: f32) -> f32 {
    saturate((x - from) / (to - from))
}

#[inline(always)]
pub fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = progress(from, to, x);
    t * t * (3.0 - 2.0 * t)
}

/// Smooth start and stop with zero acceleration at both ends.
#[inline(always)]
pub fn ease(from: f32, to: f32, x: f32) -> f32 {
    let t = progress(from, to, x);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

#[inline(always)]
pub fn ease_out(from: f32, to: f32, x: f32) -> f32 {
    let t = 1.0 - progress(from, to, x);
    1.0 - t * t * t
}

#[inline(always)]
pub fn ease_in(from: f32, to: f32, x: f32) -> f32 {
    let t = progress(from, to, x);
    t * t * t
}

/// Rises between `from` and `peak_from`, holds, then falls between `peak_to` and `to`.
pub fn hold(from: f32, peak_from: f32, peak_to: f32, to: f32, x: f32) -> f32 {
    ease(from, peak_from, x) * (1.0 - ease(peak_to, to, x))
}

/// Eased interpolation through `(time, value)` keys.
pub fn keys(track: &[(f32, f32)], time: f32) -> f32 {
    let (Some(first), Some(last)) = (track.first(), track.last()) else {
        return 0.0;
    };
    if time <= first.0 {
        return first.1;
    }
    for pair in track.windows(2) {
        if let [(t0, a), (t1, b)] = pair
            && time <= *t1
        {
            return lerp(*a, *b, ease(*t0, *t1, time));
        }
    }
    last.1
}

/// Eased interpolation through `(time, position)` keys.
pub fn keys3(track: &[(f32, V3)], time: f32) -> V3 {
    let channel = |get: fn(&V3) -> f32| {
        let values: Vec<(f32, f32)> = track.iter().map(|(t, v)| (*t, get(v))).collect();
        keys(&values, time)
    };
    v3(channel(|v| v.x), channel(|v| v.y), channel(|v| v.z))
}

#[inline(always)]
fn scramble(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^ (h >> 16)
}

/// A repeatable pseudo-random value in 0..1 for an integer lattice point.
#[inline(always)]
pub fn hash(x: i32, y: i32, z: i32) -> f32 {
    let h = scramble(
        (x as u32)
            .wrapping_mul(0x9e37_79b1)
            .wrapping_add((y as u32).wrapping_mul(0x85eb_ca77))
            .wrapping_add((z as u32).wrapping_mul(0xc2b2_ae3d)),
    );
    (h >> 8) as f32 * (1.0 / 16_777_216.0)
}

#[inline(always)]
fn fade(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Smooth value noise in 0..1.
#[inline]
pub fn noise2(x: f32, y: f32, seed: i32) -> f32 {
    let (xf, yf) = (x.floor(), y.floor());
    let (xi, yi) = (xf as i32, yf as i32);
    let (u, v) = (fade(x - xf), fade(y - yf));
    lerp(
        lerp(hash(xi, yi, seed), hash(xi + 1, yi, seed), u),
        lerp(hash(xi, yi + 1, seed), hash(xi + 1, yi + 1, seed), u),
        v,
    )
}

#[inline]
pub fn noise3(p: V3) -> f32 {
    let (xf, yf, zf) = (p.x.floor(), p.y.floor(), p.z.floor());
    let (xi, yi, zi) = (xf as i32, yf as i32, zf as i32);
    let (u, v, w) = (fade(p.x - xf), fade(p.y - yf), fade(p.z - zf));
    let layer = |z: i32| {
        lerp(
            lerp(hash(xi, yi, z), hash(xi + 1, yi, z), u),
            lerp(hash(xi, yi + 1, z), hash(xi + 1, yi + 1, z), u),
            v,
        )
    };
    lerp(layer(zi), layer(zi + 1), w)
}

/// Layered value noise in 0..1.
pub fn fractal2(x: f32, y: f32, octaves: u32, seed: i32) -> f32 {
    let (mut sum, mut amplitude, mut total, mut frequency) = (0.0, 0.5, 0.0, 1.0);
    for octave in 0..octaves {
        sum += amplitude * noise2(x * frequency, y * frequency, seed + octave as i32 * 17);
        total += amplitude;
        amplitude *= 0.5;
        frequency *= 2.03;
    }
    sum / total
}

#[inline]
pub fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

/// Converts a `0xRRGGBB` screen colour to linear light, the space all drawing happens in.
/// It is `const`, so that palettes can be constants. That is why the power is worked out by hand.
pub const fn rgb(hex: u32) -> V3 {
    const fn channel(value: u32) -> f32 {
        let c = (value & 255) as f64 / 255.0;
        if c <= 0.04045 {
            return (c / 12.92) as f32;
        }
        let base = (c + 0.055) / 1.055;
        // base^2.4 = base^2 * (base^2)^(1/5), with the fifth root by Newton's method.
        let square = base * base;
        let mut root = 1.0;
        let mut round = 0;
        while round < 24 {
            root = (4.0 * root + square / (root * root * root * root)) / 5.0;
            round += 1;
        }
        (square * root) as f32
    }
    v3(channel(hex >> 16), channel(hex >> 8), channel(hex))
}

/// A small, fast random stream for light sampling.
pub struct Random(u32);

impl Random {
    pub fn new(seed: u32) -> Random {
        Random(scramble(seed.wrapping_add(0x9e37_79b9)) | 1)
    }
    #[inline(always)]
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 * (1.0 / 16_777_216.0)
    }
}
