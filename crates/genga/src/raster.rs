use crate::math::{Affine, V2, lerp, noise2, saturate, smoothstep, v2};
use std::collections::HashMap;

const CURVE_STEPS: usize = 14;
const LINES_PER_PIXEL: i32 = 8;

/// One or more flattened outlines. Overlapping outlines merge (non-zero winding).
#[derive(Clone, Debug, Default)]
pub struct Path {
    pub contours: Vec<Vec<V2>>,
}

impl Path {
    pub fn polygon(points: Vec<V2>) -> Path {
        Path { contours: vec![points] }
    }

    pub fn rectangle(x: f32, y: f32, width: f32, height: f32) -> Path {
        Path::polygon(vec![v2(x, y), v2(x + width, y), v2(x + width, y + height), v2(x, y + height)])
    }

    pub fn ellipse(center: V2, radius_x: f32, radius_y: f32) -> Path {
        let points = (0..72)
            .map(|i| {
                let (s, c) = (i as f32 / 72.0 * std::f32::consts::TAU).sin_cos();
                v2(center.x + c * radius_x, center.y + s * radius_y)
            })
            .collect();
        Path::polygon(points)
    }

    /// Whether the point lies inside, by the even-odd rule.
    pub fn contains(&self, p: V2) -> bool {
        let crossings = self.contours.iter().flat_map(|line| line.iter().zip(line.iter().cycle().skip(1)));
        crossings.filter(|(a, b)| (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x)).count() % 2 == 1
    }

    pub fn map(mut self, f: impl Fn(V2) -> V2) -> Path {
        for point in self.contours.iter_mut().flatten() {
            *point = f(*point);
        }
        self
    }

    pub fn transformed(self, affine: Affine) -> Path {
        self.map(|p| affine.apply(p))
    }

    pub fn join(mut self, other: Path) -> Path {
        self.contours.extend(other.contours);
        self
    }

    /// Clips every outline to the half plane `y >= limit`, for shapes that must end on a straight edge.
    pub fn kept_below(self, limit: f32) -> Path {
        let clip = |points: Vec<V2>| {
            let mut kept = Vec::with_capacity(points.len());
            for (i, p) in points.iter().enumerate() {
                let q = points[(i + 1) % points.len()];
                if p.y >= limit {
                    kept.push(*p);
                }
                if (p.y >= limit) != (q.y >= limit) {
                    kept.push(p.lerp(q, (limit - p.y) / (q.y - p.y)));
                }
            }
            kept
        };
        Path { contours: self.contours.into_iter().map(clip).filter(|c| c.len() > 2).collect() }
    }
}

struct Knot {
    at: V2,
    corner: bool,
}

/// Drawing data is written as text such as `"10,20 40,25! 80,10"`. A `!` marks a sharp corner.
fn parse_knots(specification: &str) -> Vec<Knot> {
    specification
        .split_whitespace()
        .map(|token| {
            let corner = token.ends_with('!');
            let numbers = token.trim_end_matches('!').split_once(',');
            match numbers.map(|(x, y)| (x.parse(), y.parse())) {
                Some((Ok(x), Ok(y))) => Knot { at: v2(x, y), corner },
                _ => panic!("drawing data contains the invalid point '{token}' in '{specification}'"),
            }
        })
        .collect()
}

fn tangent(before: V2, at: V2, after: V2) -> V2 {
    let (d0, d1) = ((at - before).length().max(1e-4), (after - at).length().max(1e-4));
    ((at - before) * (d1 / d0) + (after - at) * (d0 / d1)) / (d0 + d1)
}

fn flatten(knots: &[Knot], closed: bool) -> Vec<V2> {
    let count = knots.len();
    if count < 2 {
        return knots.iter().map(|k| k.at).collect();
    }
    let segments = if closed { count } else { count - 1 };
    let mut points = Vec::with_capacity(segments * CURVE_STEPS + 1);
    for i in 0..segments {
        let j = (i + 1) % count;
        let (a, b) = (&knots[i], &knots[j]);
        let chord = b.at - a.at;
        let length = chord.length();
        let start_is_free = a.corner || (!closed && i == 0);
        let end_is_free = b.corner || (!closed && j == count - 1);
        let start = (!start_is_free).then(|| tangent(knots[(i + count - 1) % count].at, a.at, b.at) * length);
        let end = (!end_is_free).then(|| tangent(a.at, b.at, knots[(j + 1) % count].at) * length);
        let (start, end) = match (start, end) {
            (Some(s), Some(e)) => (s, e),
            (Some(s), None) => (s, chord * 1.5 - s * 0.5),
            (None, Some(e)) => (chord * 1.5 - e * 0.5, e),
            (None, None) => (chord, chord),
        };
        for step in 0..CURVE_STEPS {
            let t = step as f32 / CURVE_STEPS as f32;
            let (t2, t3) = (t * t, t * t * t);
            points.push(
                a.at * (2.0 * t3 - 3.0 * t2 + 1.0)
                    + start * (t3 - 2.0 * t2 + t)
                    + b.at * (-2.0 * t3 + 3.0 * t2)
                    + end * (t3 - t2),
            );
        }
    }
    if !closed && let Some(last) = knots.last() {
        points.push(last.at);
    }
    points
}

/// A smooth open curve through the listed points.
pub fn curve(specification: &str) -> Vec<V2> {
    flatten(&parse_knots(specification), false)
}

/// A smooth closed outline through the listed points.
pub fn shape(specification: &str) -> Path {
    Path::polygon(flatten(&parse_knots(specification), true))
}

pub fn smooth_curve(points: &[V2]) -> Vec<V2> {
    let knots: Vec<Knot> = points.iter().map(|p| Knot { at: *p, corner: false }).collect();
    flatten(&knots, false)
}

pub fn smooth_shape(points: &[V2]) -> Path {
    let knots: Vec<Knot> = points.iter().map(|p| Knot { at: *p, corner: false }).collect();
    Path::polygon(flatten(&knots, true))
}

/// How the pressure of the pen changes along a line.
#[derive(Clone, Copy, Debug)]
pub struct Nib {
    pub width: f32,
    /// Share of the line over which the pen lands, 0..1.
    pub enter: f32,
    /// Share of the line over which the pen lifts, 0..1.
    pub leave: f32,
}

impl Nib {
    pub const fn even(width: f32) -> Nib {
        Nib { width, enter: 0.0, leave: 0.0 }
    }
    pub const fn tapered(width: f32) -> Nib {
        Nib { width, enter: 0.35, leave: 0.45 }
    }
    pub const fn new(width: f32, enter: f32, leave: f32) -> Nib {
        Nib { width, enter, leave }
    }
    fn pressure(&self, t: f32) -> f32 {
        let landing = if self.enter > 0.0 { saturate(t / self.enter) } else { 1.0 };
        let lifting = if self.leave > 0.0 { saturate((1.0 - t) / self.leave) } else { 1.0 };
        let p = landing.min(lifting);
        lerp(0.06, 1.0, (p * (2.0 - p)).sqrt())
    }
}

/// Turns a centre line into a pen stroke with changing width.
pub fn stroke(points: &[V2], nib: Nib) -> Path {
    if points.len() < 2 {
        return Path::default();
    }
    let mut distances = Vec::with_capacity(points.len());
    let mut total = 0.0;
    distances.push(0.0);
    for pair in points.windows(2) {
        total += (pair[1] - pair[0]).length();
        distances.push(total);
    }
    let total = total.max(1e-4);
    let sides: Vec<(V2, V2)> = points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let before = points[i.saturating_sub(1)];
            let after = points[(i + 1).min(points.len() - 1)];
            let t = distances[i] / total;
            let unevenness = lerp(0.9, 1.1, noise2(p.x * 0.02, p.y * 0.02, 5));
            let half = 0.5 * nib.width * nib.pressure(t) * unevenness;
            let normal = (after - before).normalized().perpendicular() * half;
            (*p + normal, *p - normal)
        })
        .collect();
    let contours = sides
        .windows(2)
        .map(|w| {
            let mut quad = vec![w[0].0, w[1].0, w[1].1, w[0].1];
            if signed_area(&quad) < 0.0 {
                quad.reverse();
            }
            quad
        })
        .collect();
    Path { contours }
}

fn signed_area(points: &[V2]) -> f32 {
    (0..points.len())
        .map(|i| {
            let (p, q) = (points[i], points[(i + 1) % points.len()]);
            p.x * q.y - q.x * p.y
        })
        .sum()
}

/// Antialiased coverage of a shape inside its bounding box.
#[derive(Clone, Debug, Default)]
pub struct Mask {
    pub x: i32,
    pub y: i32,
    pub width: usize,
    pub height: usize,
    pub coverage: Vec<f32>,
}

impl Mask {
    #[inline(always)]
    pub fn at(&self, x: i32, y: i32) -> f32 {
        let (column, row) = (x - self.x, y - self.y);
        if column < 0 || row < 0 || column >= self.width as i32 || row >= self.height as i32 {
            return 0.0;
        }
        self.coverage[row as usize * self.width + column as usize]
    }

    fn combined(mut self, other: &Mask, combine: impl Fn(f32, f32) -> f32) -> Mask {
        for row in 0..self.height {
            for column in 0..self.width {
                let coverage = &mut self.coverage[row * self.width + column];
                *coverage = combine(*coverage, other.at(self.x + column as i32, self.y + row as i32));
            }
        }
        self
    }

    pub fn inside(self, other: &Mask) -> Mask {
        self.combined(other, |a, b| a * b)
    }

    pub fn outside(self, other: &Mask) -> Mask {
        self.combined(other, |a, b| a * (1.0 - b))
    }

    pub fn scaled(mut self, strength: f32) -> Mask {
        for coverage in &mut self.coverage {
            *coverage = saturate(*coverage * strength);
        }
        self
    }

    /// The area that at least one of the two masks covers.
    pub fn joined(&self, other: &Mask) -> Mask {
        if self.coverage.is_empty() {
            return other.clone();
        }
        if other.coverage.is_empty() {
            return self.clone();
        }
        let (x0, y0) = (self.x.min(other.x), self.y.min(other.y));
        let x1 = (self.x + self.width as i32).max(other.x + other.width as i32);
        let y1 = (self.y + self.height as i32).max(other.y + other.height as i32);
        Mask::from_function(x0, y0, (x1 - x0) as usize, (y1 - y0) as usize, |x, y| {
            let (a, b) = (self.at(x, y), other.at(x, y));
            a + b - a * b
        })
    }

    pub fn from_function(x: i32, y: i32, width: usize, height: usize, coverage: impl Fn(i32, i32) -> f32) -> Mask {
        let mut out = Vec::with_capacity(width * height);
        for row in 0..height as i32 {
            for column in 0..width as i32 {
                out.push(coverage(x + column, y + row));
            }
        }
        Mask { x, y, width, height, coverage: out }
    }

    /// The border of the mask as smooth closed lines in pixels.
    pub fn outlines(&self) -> Vec<Vec<V2>> {
        let mut next: HashMap<(i32, i32), (V2, (i32, i32))> = HashMap::new();
        for y in self.y - 1..self.y + self.height as i32 {
            for x in self.x - 1..self.x + self.width as i32 {
                let corners = [(x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1)];
                let value = corners.map(|(x, y)| self.at(x, y) - 0.5);
                if value.iter().all(|v| *v < 0.0) || value.iter().all(|v| *v >= 0.0) {
                    continue;
                }
                // Every crossed side of the cell gets a key that the neighbour cell shares.
                let keys = [(2 * x + 1, 2 * y), (2 * x + 2, 2 * y + 1), (2 * x + 1, 2 * y + 2), (2 * x, 2 * y + 1)];
                let crossing = |side: usize| {
                    let (a, b) = (side, (side + 1) % 4);
                    let t = value[a] / (value[a] - value[b]);
                    let put = |(x, y): (i32, i32)| v2(x as f32 + 0.5, y as f32 + 0.5);
                    put(corners[a]).lerp(put(corners[b]), t)
                };
                for side in 0..4 {
                    // The line enters where the mask begins and leaves at the next side where it ends.
                    if value[side] < 0.0 && value[(side + 1) % 4] >= 0.0 {
                        let leaving = (1..4).map(|k| (side + k) % 4).find(|s| value[*s] >= 0.0 && value[(*s + 1) % 4] < 0.0);
                        if let Some(leaving) = leaving {
                            next.insert(keys[side], (crossing(side), keys[leaving]));
                        }
                    }
                }
            }
        }
        let mut lines = Vec::new();
        while let Some(start) = next.keys().min().copied() {
            let mut line = Vec::new();
            let mut key = start;
            while let Some((point, following)) = next.remove(&key) {
                line.push(point);
                key = following;
            }
            if line.len() > 12 {
                lines.push(rounded(&line));
            }
        }
        lines
    }

    /// The same mask moved by a distance in pixels. The result may reach beyond the picture.
    pub fn shifted(&self, by: V2) -> Mask {
        let (whole_x, whole_y) = (by.x.floor(), by.y.floor());
        let (u, v) = (by.x - whole_x, by.y - whole_y);
        let (x, y) = (self.x + whole_x as i32, self.y + whole_y as i32);
        let source = |column: i32, row: i32| self.at(self.x + column - x, self.y + row - y);
        Mask::from_function(x, y, self.width + 1, self.height + 1, |column, row| {
            lerp(
                lerp(source(column, row), source(column - 1, row), u),
                lerp(source(column, row - 1), source(column - 1, row - 1), u),
                v,
            )
        })
    }

    /// A soft Gaussian-like blur. The mask grows to keep its soft border.
    pub fn softened(&self, sigma: f32) -> Mask {
        if sigma < 0.3 || self.coverage.is_empty() {
            return self.clone();
        }
        let radius = (((sigma * sigma * 4.0 + 1.0).sqrt()) - 1.0) * 0.5;
        let margin = (radius.ceil() as i32 + 1) * 3;
        let (width, height) = (self.width + 2 * margin as usize, self.height + 2 * margin as usize);
        let mut rows = Mask::from_function(self.x - margin, self.y - margin, width, height, |x, y| self.at(x, y));
        for _ in 0..3 {
            box_blur(&mut rows.coverage, width, radius);
        }
        let mut columns = turned(&rows.coverage, width, height);
        for _ in 0..3 {
            box_blur(&mut columns, height, radius);
        }
        rows.coverage = turned(&columns, height, width);
        rows
    }

    /// The same area drawn with a calmer line: corners and dents smaller than `size` pixels disappear. Where the mask
    /// touches the edge of `area`, it keeps touching it.
    pub fn calmed(&self, area: &Mask, size: f32) -> Mask {
        let (soft, whole) = (self.softened(size), area.softened(size));
        let edge = (0.25 / size.max(0.5)).min(0.4);
        Mask::from_function(area.x, area.y, area.width, area.height, |x, y| {
            let share = soft.at(x, y) / whole.at(x, y).max(1e-3);
            smoothstep(0.5 - edge, 0.5 + edge, share) * area.at(x, y)
        })
    }
}

/// Removes the small steps that the pixel grid leaves in a closed line, and most of its points.
fn rounded(line: &[V2]) -> Vec<V2> {
    const REACH: i32 = 6;
    let count = line.len() as i32;
    let weight = |k: i32| (-(k * k) as f32 / 12.0).exp();
    let total: f32 = (-REACH..=REACH).map(weight).sum();
    let smooth = |i: i32| (-REACH..=REACH).fold(v2(0.0, 0.0), |sum, k| sum + line[(i + k).rem_euclid(count) as usize] * (weight(k) / total));
    (0..count).step_by(3).map(smooth).collect()
}

fn turned(values: &[f32], width: usize, height: usize) -> Vec<f32> {
    let mut out = vec![0.0; values.len()];
    for y in 0..height {
        for x in 0..width {
            out[x * height + y] = values[y * width + x];
        }
    }
    out
}

fn box_blur(values: &mut [f32], width: usize, radius: f32) {
    let whole = radius.floor() as i32;
    let part = radius - whole as f32;
    let weight = 1.0 / (2.0 * radius + 1.0);
    let mut copy = Vec::with_capacity(width);
    for row in values.chunks_mut(width) {
        copy.clear();
        copy.extend_from_slice(row);
        let at = |i: i32| if i < 0 || i >= width as i32 { 0.0 } else { copy[i as usize] };
        let mut sum: f32 = (-whole..=whole).map(at).sum();
        for (x, value) in row.iter_mut().enumerate() {
            let x = x as i32;
            let (before, after) = (at(x - whole - 1), at(x + whole + 1));
            *value = ((sum + part * (before + after)) * weight).max(0.0);
            sum += after - at(x - whole);
        }
    }
}

/// Measures how much of each pixel the path covers. The result is limited to a `width` x `height` image.
pub fn rasterize(path: &Path, width: usize, height: usize) -> Mask {
    let (mut low, mut high) = (v2(f32::MAX, f32::MAX), v2(f32::MIN, f32::MIN));
    for p in path.contours.iter().flatten() {
        low = v2(low.x.min(p.x), low.y.min(p.y));
        high = v2(high.x.max(p.x), high.y.max(p.y));
    }
    let x0 = (low.x.floor().max(0.0)) as i32;
    let y0 = (low.y.floor().max(0.0)) as i32;
    let x1 = (high.x.ceil().min(width as f32)) as i32;
    let y1 = (high.y.ceil().min(height as f32)) as i32;
    if x1 <= x0 || y1 <= y0 {
        return Mask::default();
    }
    let (columns, rows) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let line_count = rows as i32 * LINES_PER_PIXEL;
    let density = LINES_PER_PIXEL as f32;

    let mut crossings: Vec<(i32, f32, i32)> = Vec::new();
    for contour in &path.contours {
        for (i, p) in contour.iter().enumerate() {
            let q = contour[(i + 1) % contour.len()];
            if p.y == q.y {
                continue;
            }
            let (top, bottom, winding) = if p.y < q.y { (*p, q, 1) } else { (q, *p, -1) };
            let first = (((top.y - y0 as f32) * density - 0.5).ceil() as i32).max(0);
            let last = (((bottom.y - y0 as f32) * density - 0.5).ceil() as i32).min(line_count);
            let slope = (bottom.x - top.x) / (bottom.y - top.y);
            for line in first..last {
                let y = y0 as f32 + (line as f32 + 0.5) / density;
                let x = (top.x + (y - top.y) * slope - x0 as f32).clamp(0.0, columns as f32);
                crossings.push((line, x, winding));
            }
        }
    }
    crossings.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));

    let stride = columns + 2;
    let mut coverage = vec![0.0f32; columns * rows];
    let mut steps = vec![0.0f32; stride];
    let share = 1.0 / density;
    let mut index = 0;
    for row in 0..rows {
        let row_end = (row as i32 + 1) * LINES_PER_PIXEL;
        let mut touched = false;
        while index < crossings.len() && crossings[index].0 < row_end {
            touched = true;
            let line = crossings[index].0;
            let mut winding = 0;
            while index < crossings.len() && crossings[index].0 == line {
                let (_, x, direction) = crossings[index];
                let next = winding + direction;
                let sign = if winding == 0 { share } else if next == 0 { -share } else { 0.0 };
                if sign != 0.0 {
                    let cell = x as usize;
                    let fraction = x - cell as f32;
                    steps[cell] += sign * (1.0 - fraction);
                    steps[cell + 1] += sign * fraction;
                }
                winding = next;
                index += 1;
            }
        }
        if touched {
            let mut sum = 0.0;
            for (target, step) in coverage[row * columns..(row + 1) * columns].iter_mut().zip(&steps) {
                sum += step;
                *target = saturate(sum);
            }
            steps.fill(0.0);
        }
    }
    Mask { x: x0, y: y0, width: columns, height: rows, coverage }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_outline_of_a_disc_is_one_round_line() {
        let disc = rasterize(&Path::ellipse(v2(50.0, 40.0), 20.0, 20.0), 100, 100);
        let lines = disc.outlines();
        assert_eq!(lines.len(), 1);
        assert!(lines[0].iter().all(|p| ((*p - v2(50.0, 40.0)).length() - 20.0).abs() < 0.6));
    }

    #[test]
    fn a_rectangle_covers_exactly_its_area() {
        let mask = rasterize(&Path::rectangle(2.25, 3.0, 4.5, 2.5), 20, 20);
        let area: f32 = mask.coverage.iter().sum();
        assert!((area - 4.5 * 2.5).abs() < 1e-3, "area was {area}");
    }

    #[test]
    fn overlapping_outlines_merge_instead_of_cancelling() {
        let path = Path::rectangle(0.0, 0.0, 10.0, 10.0).join(Path::rectangle(5.0, 0.0, 10.0, 10.0));
        let area: f32 = rasterize(&path, 32, 32).coverage.iter().sum();
        assert!((area - 150.0).abs() < 1e-2, "area was {area}");
    }

    #[test]
    fn softening_keeps_the_amount_of_coverage() {
        let mask = rasterize(&Path::rectangle(20.0, 20.0, 12.0, 9.0), 64, 64).softened(3.0);
        let area: f32 = mask.coverage.iter().sum();
        assert!((area - 108.0).abs() < 0.5, "area was {area}");
    }

    #[test]
    fn shapes_outside_the_image_are_clipped() {
        let mask = rasterize(&Path::rectangle(-5.0, -5.0, 10.0, 10.0), 8, 8);
        let area: f32 = mask.coverage.iter().sum();
        assert!((area - 25.0).abs() < 1e-3, "area was {area}");
    }
}
