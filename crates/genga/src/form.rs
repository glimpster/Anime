//! Solid forms under a drawing. A form gives a flat drawing its volume: it turns the lines, finds the outline and
//! throws the shadows. The drawing itself stays ink and flat colour.

use crate::math::{Affine, V2, V3, saturate, smoothstep, v2, v3};
use crate::raster::Mask;
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

/// Distance of the viewer in drawing units. Near parts look slightly larger than far ones.
const VIEWER: f32 = 2600.0;
/// Fine pixels per pixel along one side.
const FINE: usize = 2;
const ROWS: usize = 200;
const COLUMNS: usize = 256;

pub trait Form: Sync {
    /// The surface at an angle around the upright axis and at a share of the height. The angle is 0 in front, PI / 2
    /// at the viewer's right and PI at the back. The height runs from 0 at the top to 1 at the bottom.
    /// `x` grows to the right, `y` down and `z` toward the viewer.
    fn surface(&self, around: f32, height: f32) -> V3;

    /// The surface that the light falls on. Animators leave small forms such as the lips out of the shadows, although
    /// they show in the outline.
    fn lit_surface(&self, around: f32, height: f32) -> V3 {
        self.surface(around, height)
    }

    /// Whether the form has cloth or skin at this place. An open collar has a gap in front.
    fn has(&self, _around: f32, _height: f32) -> bool {
        true
    }
}

/// How a form is held. All angles are in radians.
#[derive(Clone, Copy, Debug)]
pub struct Stance {
    /// Turned to the viewer's left.
    pub turn: f32,
    /// Bowed down.
    pub nod: f32,
    /// Leaned to the viewer's right.
    pub tilt: f32,
    pub pivot: V3,
}

impl Stance {
    pub const FRONT: Stance = Stance { turn: 0.0, nod: 0.0, tilt: 0.0, pivot: v3(0.0, 0.0, 0.0) };

    pub fn rotate(&self, d: V3) -> V3 {
        let (s, c) = self.nod.sin_cos();
        let d = v3(d.x, d.y * c + d.z * s, d.z * c - d.y * s);
        let (s, c) = self.turn.sin_cos();
        let d = v3(d.x * c - d.z * s, d.y, d.x * s + d.z * c);
        let (s, c) = self.tilt.sin_cos();
        v3(d.x * c - d.y * s, d.x * s + d.y * c, d.z)
    }

    pub fn apply(&self, p: V3) -> V3 {
        self.rotate(p - self.pivot) + self.pivot
    }

    /// Where a point of the form appears in the drawing.
    pub fn see(&self, p: V3) -> V2 {
        flat(self.apply(p))
    }
}

/// Projects a point in front of the viewer onto the drawing.
pub fn flat(p: V3) -> V2 {
    let near = VIEWER / (VIEWER - p.z);
    v2(p.x * near, p.y * near)
}

/// What the viewer sees at one fine pixel.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    /// Distance toward the viewer in drawing units.
    pub depth: f32,
    pub normal: V3,
    /// Angle and height share on the form.
    pub around: f32,
    pub height: f32,
    /// Number of the form.
    pub part: u16,
}

const NOTHING: u16 = u16::MAX;
const EMPTY: Spot = Spot { depth: f32::MIN, normal: v3(0.0, 0.0, 1.0), around: 0.0, height: 0.0, part: NOTHING };

/// A piece of surface given by its points, row by row, such as a lock of hair.
pub struct Net {
    /// Number of points in one row.
    pub columns: usize,
    pub knots: Vec<Knot>,
}

#[derive(Clone, Copy, Debug)]
pub struct Knot {
    /// Turned with the figure.
    pub at: V3,
    /// The direction in which the light finds the surface.
    pub normal: V3,
    /// Whether the outer side shows, from -1 to 1.
    pub facing: f32,
    /// Place across and along the net.
    pub across: f32,
    pub along: f32,
}

/// All forms of a figure as the viewer sees them.
pub struct Relief {
    /// The first pixel of the picture that the relief covers.
    x: i32,
    y: i32,
    width: usize,
    height: usize,
    spots: Vec<Spot>,
    place: Affine,
}

struct Corner {
    at: V2,
    spot: Spot,
}

impl Relief {
    /// `place` maps drawing units to pixels of a picture of the given size.
    pub fn new(width: usize, height: usize, place: Affine) -> Relief {
        let (width, height) = (width * FINE, height * FINE);
        Relief { x: 0, y: 0, width, height, spots: vec![EMPTY; width * height], place }
    }

    /// A relief that covers only the part of the picture in which the nets lie.
    pub fn around(nets: &[Net], width: usize, height: usize, place: Affine) -> Relief {
        let (mut low, mut high) = (V2::splat(f32::MAX), V2::splat(f32::MIN));
        for knot in nets.iter().flat_map(|net| &net.knots) {
            let p = place.apply(flat(knot.at));
            (low, high) = (v2(low.x.min(p.x), low.y.min(p.y)), v2(high.x.max(p.x), high.y.max(p.y)));
        }
        let first = |low: f32, limit: usize| (low - 2.0).clamp(0.0, limit as f32) as usize;
        let last = |high: f32, limit: usize| (high + 3.0).clamp(0.0, limit as f32) as usize;
        let (x, y) = (first(low.x, width), first(low.y, height));
        let (wide, tall) = (last(high.x, width).saturating_sub(x), last(high.y, height).saturating_sub(y));
        let place = place.then(Affine::translate(-(x as f32), -(y as f32)));
        Relief { x: x as i32, y: y as i32, ..Relief::new(wide, tall, place) }
    }

    /// Adds the sides of a net that face the viewer, or with `inner` those that face away. What lies behind one of the
    /// `bodies` stays out.
    pub fn add_net(&mut self, part: u16, net: &Net, inner: bool, bodies: &[&Relief]) {
        let corners: Vec<Corner> = net
            .knots
            .iter()
            .map(|knot| Corner {
                at: self.place.apply(flat(knot.at)) * FINE as f32,
                spot: Spot { depth: knot.at.z, normal: knot.normal, around: knot.across, height: knot.along, part },
            })
            .collect();
        let (left, top) = (self.x * FINE as i32, self.y * FINE as i32);
        let in_front = |x: usize, y: usize, spot: &Spot| {
            bodies.iter().all(|body| {
                let (x, y) = (x as i32 + left - body.x * FINE as i32, y as i32 + top - body.y * FINE as i32);
                let beside = x < 0 || y < 0 || x >= body.width as i32 || y >= body.height as i32;
                beside || spot.depth > body.spots[y as usize * body.width + x as usize].depth - 6.0
            })
        };
        let rows = net.knots.len() / net.columns;
        for row in 0..rows.saturating_sub(1) {
            for column in 0..net.columns - 1 {
                let first = row * net.columns + column;
                let ring = [first, first + 1, first + net.columns + 1, first + net.columns];
                if (ring.iter().map(|i| net.knots[*i].facing).sum::<f32>() <= 0.0) != inner {
                    continue;
                }
                let [a, b, c, d] = ring.map(|i| &corners[i]);
                self.triangle(&in_front, a, b, c);
                self.triangle(&in_front, a, c, d);
            }
        }
    }

    fn unit(&self) -> f32 {
        self.place.mean_scale() * FINE as f32
    }

    pub fn add(&mut self, part: u16, form: &dyn Form, stance: &Stance) {
        let net = |surface: &(dyn Fn(f32, f32) -> V3 + Sync)| -> Vec<V3> {
            (0..(ROWS + 1) * (COLUMNS + 1))
                .into_par_iter()
                .map(|i| {
                    let (row, column) = (i / (COLUMNS + 1), i % (COLUMNS + 1));
                    stance.apply(surface(column as f32 / COLUMNS as f32 * TAU - PI, row as f32 / ROWS as f32))
                })
                .collect()
        };
        let points = net(&|around, height| form.surface(around, height));
        let lit = net(&|around, height| form.lit_surface(around, height));
        let at = |row: usize, column: usize| lit[row * (COLUMNS + 1) + column];
        let place = self.place;
        let (at, points) = (&at, &points);
        let corners: Vec<Corner> = (0..=ROWS)
            .into_par_iter()
            .flat_map_iter(|row| {
                (0..=COLUMNS).map(move |column| {
                    let p = points[row * (COLUMNS + 1) + column];
                    let (left, right) = (if column == 0 { COLUMNS - 1 } else { column - 1 }, if column == COLUMNS { 1 } else { column + 1 });
                    // At the poles the ring shrinks to a point, so the neighbour ring gives the direction around.
                    let ring = row.clamp(1, ROWS - 1);
                    let across = at(ring, right) - at(ring, left);
                    let down = at((row + 1).min(ROWS), column) - at(row.saturating_sub(1), column);
                    let spot = Spot {
                        depth: p.z,
                        normal: across.cross(down).normalized(),
                        around: column as f32 / COLUMNS as f32 * TAU - PI,
                        height: row as f32 / ROWS as f32,
                        part,
                    };
                    Corner { at: place.apply(flat(p)) * FINE as f32, spot }
                })
            })
            .collect();
        let has = |_: usize, _: usize, spot: &Spot| form.has(spot.around, spot.height);
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                let first = row * (COLUMNS + 1) + column;
                let (a, b, c, d) = (&corners[first], &corners[first + 1], &corners[first + COLUMNS + 2], &corners[first + COLUMNS + 1]);
                self.triangle(&has, a, b, c);
                self.triangle(&has, a, c, d);
            }
        }
    }

    fn triangle(&mut self, has: &dyn Fn(usize, usize, &Spot) -> bool, a: &Corner, b: &Corner, c: &Corner) {
        let area = (b.at.x - a.at.x) * (c.at.y - a.at.y) - (b.at.y - a.at.y) * (c.at.x - a.at.x);
        if area.abs() < 1e-6 {
            return;
        }
        let range = |low: f32, high: f32, limit: usize| (low.floor().max(0.0) as usize, (high.ceil() + 1.0).clamp(0.0, limit as f32) as usize);
        let (x0, x1) = range(a.at.x.min(b.at.x).min(c.at.x), a.at.x.max(b.at.x).max(c.at.x), self.width);
        let (y0, y1) = range(a.at.y.min(b.at.y).min(c.at.y), a.at.y.max(b.at.y).max(c.at.y), self.height);
        for y in y0..y1 {
            for x in x0..x1 {
                let p = v2(x as f32 + 0.5, y as f32 + 0.5);
                let side = |from: V2, to: V2| ((to.x - from.x) * (p.y - from.y) - (to.y - from.y) * (p.x - from.x)) / area;
                let (wc, wa) = (side(a.at, b.at), side(b.at, c.at));
                let wb = 1.0 - wa - wc;
                if wa < -1e-4 || wb < -1e-4 || wc < -1e-4 {
                    continue;
                }
                let depth = a.spot.depth * wa + b.spot.depth * wb + c.spot.depth * wc;
                let around = a.spot.around * wa + b.spot.around * wb + c.spot.around * wc;
                let height = a.spot.height * wa + b.spot.height * wb + c.spot.height * wc;
                if depth <= self.spots[y * self.width + x].depth {
                    continue;
                }
                let normal = (a.spot.normal * wa + b.spot.normal * wb + c.spot.normal * wc).normalized();
                let spot = Spot { depth, normal, around, height, part: a.spot.part };
                if has(x, y, &spot) {
                    self.spots[y * self.width + x] = spot;
                }
            }
        }
    }

    fn fine_mask(&self, value: impl Fn(usize, usize) -> f32 + Sync) -> Mask {
        let mut coverage = vec![0.0f32; self.width * self.height];
        coverage.par_chunks_mut(self.width).enumerate().for_each(|(y, row)| row.iter_mut().enumerate().for_each(|(x, out)| *out = value(x, y)));
        Mask { x: 0, y: 0, width: self.width, height: self.height, coverage }
    }

    fn coarse(&self, fine: &Mask) -> Mask {
        Mask::from_function(self.x, self.y, self.width / FINE, self.height / FINE, |x, y| {
            let (x, y) = ((x - self.x) * FINE as i32, (y - self.y) * FINE as i32);
            let sum: f32 = (0..FINE as i32).flat_map(|j| (0..FINE as i32).map(move |i| fine.at(x + i, y + j))).sum();
            sum / (FINE * FINE) as f32
        })
    }

    /// The area whose spots satisfy a condition, given as a share 0..1.
    pub fn mask(&self, value: impl Fn(&Spot) -> f32 + Sync) -> Mask {
        let fine = self.fine_mask(|x, y| {
            let spot = &self.spots[y * self.width + x];
            if spot.part == NOTHING { 0.0 } else { value(spot) }
        });
        self.coarse(&fine)
    }

    pub fn part(&self, part: u16) -> Mask {
        self.mask(|spot| (spot.part == part) as u8 as f32)
    }

    /// The area where a signed value on the surface is above zero, with a smooth border.
    pub fn above(&self, value: impl Fn(&Spot) -> f32 + Sync) -> Mask {
        let fine = self.fine_mask(|x, y| {
            let spot = &self.spots[y * self.width + x];
            if spot.part == NOTHING {
                return 0.0;
            }
            let here = value(spot);
            let at = |x: usize, y: usize| {
                let beside = &self.spots[y.min(self.height - 1) * self.width + x.min(self.width - 1)];
                if beside.part == NOTHING { here } else { value(beside) }
            };
            let slope = (at(x + 1, y) - here).abs().max((at(x, y + 1) - here).abs()).clamp(1e-4, 0.2);
            saturate(here / slope * 0.5 + 0.5)
        });
        self.coarse(&fine)
    }

    /// The area that the forms themselves keep in the dark. `toward` points to the light, `reach` is the length of
    /// the longest shadow in drawing units. Forms that rise less than `least` throw none.
    pub fn cast(&self, toward: V3, reach: f32, least: f32) -> Mask {
        const STEP: f32 = 2.5;
        let toward = toward.normalized();
        let step = v2(toward.x, toward.y) * (STEP * self.unit());
        let hidden = self.fine_mask(|x, y| {
            let spot = &self.spots[y * self.width + x];
            if spot.part == NOTHING || spot.normal.dot(toward) <= 0.0 {
                return 0.0;
            }
            for k in 2..(reach / STEP) as i32 {
                let (px, py) = (x as f32 + step.x * k as f32, y as f32 + step.y * k as f32);
                if px < 0.0 || py < 0.0 || px >= self.width as f32 || py >= self.height as f32 {
                    break;
                }
                let depth = spot.depth + toward.z * STEP * k as f32;
                let between = self.spots[py as usize * self.width + px as usize].depth - depth;
                if between > least && between < 90.0 {
                    return 1.0;
                }
            }
            0.0
        });
        let mut smooth = hidden.softened(0.9 * self.unit());
        smooth.coverage.par_iter_mut().for_each(|c| *c = smoothstep(0.40, 0.60, *c));
        self.coarse(&smooth)
    }

    /// Lines where one place of a form hides another place of the same form, such as the ridge of a turned nose.
    /// The line fades where the two places meet, like a lifted pen.
    pub fn folds(&self, part: u16, width: f32) -> Mask {
        let step = 1.0 / self.unit();
        // A surface seen edge-on also falls off quickly. Only a larger difference than its slope explains is a fold.
        let slope = |spot: &Spot| (1.0 / spot.normal.z.max(0.06).powi(2) - 1.0).sqrt() * step;
        let jump = |a: &Spot, x: usize, y: usize| {
            let b = &self.spots[y.min(self.height - 1) * self.width + x.min(self.width - 1)];
            if a.part != part || b.part != part {
                return 0.0;
            }
            smoothstep(2.0, 16.0, (a.depth - b.depth).abs() - 3.0 * slope(a).max(slope(b)))
        };
        let edge = self.fine_mask(|x, y| {
            let spot = &self.spots[y * self.width + x];
            jump(spot, x + 1, y).max(jump(spot, x, y + 1))
        });
        let sigma = width * self.unit() * 0.5;
        let mut line = edge.softened(sigma);
        line.coverage.par_iter_mut().for_each(|c| *c = smoothstep(0.35, 0.75, *c * sigma * 2.2));
        self.coarse(&line)
    }

    /// The spot under a pixel of the picture.
    pub fn at(&self, x: f32, y: f32) -> Option<&Spot> {
        let (x, y) = (((x - self.x as f32) * FINE as f32) as i32, ((y - self.y as f32) * FINE as f32) as i32);
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return None;
        }
        Some(&self.spots[y as usize * self.width + x as usize]).filter(|spot| spot.part != NOTHING)
    }
}
