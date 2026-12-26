use crate::canvas::{Canvas, Paint};
use crate::math::{Affine, V2, V3, noise2, v2};
use crate::raster::{Mask, Nib, Path, curve, shape, stroke};

/// Draws a character sheet written in its own units onto a canvas.
pub struct Pen<'a> {
    pub canvas: &'a mut Canvas,
    pub place: Affine,
    /// Changes the drawing before it is placed, for example to turn a head.
    pub bend: &'a dyn Fn(V2) -> V2,
    pub flipped: bool,
    /// Number of the current drawing. Lines move slightly between drawings, as they do when drawn by hand.
    pub drawing: i32,
    pub wobble: f32,
    /// Thickness of all lines compared with the drawing. Close shots use thinner lines, as if drawn on a larger sheet.
    pub weight: f32,
}

pub fn unbent(p: V2) -> V2 {
    p
}

impl<'a> Pen<'a> {
    pub fn new(canvas: &'a mut Canvas, place: Affine, drawing: i32) -> Pen<'a> {
        Pen { canvas, place, bend: &unbent, flipped: false, drawing, wobble: 0.5, weight: 1.0 }
    }

    pub fn with_bend<'b>(&'b mut self, bend: &'b dyn Fn(V2) -> V2) -> Pen<'b> {
        Pen { canvas: self.canvas, place: self.place, bend, flipped: self.flipped, drawing: self.drawing, wobble: self.wobble, weight: self.weight }
    }

    pub fn moved<'b>(&'b mut self, first: Affine) -> Pen<'b> {
        Pen {
            place: first.then(self.place),
            canvas: self.canvas,
            bend: self.bend,
            flipped: self.flipped,
            drawing: self.drawing,
            wobble: self.wobble,
            weight: self.weight,
        }
    }

    /// Pixels per drawing unit.
    pub fn unit(&self) -> f32 {
        self.place.mean_scale()
    }

    /// A gradient between two points of the drawing.
    pub fn gradient(&self, from: V2, to: V2, start: V3, end: V3) -> Paint {
        Paint::Linear { from: self.put(from), to: self.put(to), start, end }
    }

    pub fn put(&self, p: V2) -> V2 {
        let p = if self.flipped { v2(-p.x, p.y) } else { p };
        let placed = self.place.apply((self.bend)(p));
        let shake = |seed: i32| (noise2(p.x * 0.013, p.y * 0.013, self.drawing * 31 + seed) - 0.5) * 2.0 * self.wobble;
        placed + v2(shake(1), shake(2))
    }

    pub fn line(&self, specification: &str) -> Vec<V2> {
        curve(specification).into_iter().map(|p| self.put(p)).collect()
    }

    pub fn path(&self, specification: &str) -> Path {
        shape(specification).map(|p| self.put(p))
    }

    pub fn mask(&self, specification: &str) -> Mask {
        self.canvas.mask(&self.path(specification))
    }

    pub fn mask_of(&self, path: Path) -> Mask {
        let path = path.map(|p| self.put(p));
        self.canvas.mask(&path)
    }

    fn sized(&self, nib: Nib) -> Nib {
        Nib { width: nib.width * self.place.mean_scale() * self.weight, ..nib }
    }

    pub fn stroke_mask(&self, specification: &str, nib: Nib) -> Mask {
        self.canvas.mask(&stroke(&self.line(specification), self.sized(nib)))
    }

    pub fn ink(&mut self, specification: &str, nib: Nib, color: V3) {
        let mask = self.stroke_mask(specification, nib);
        self.canvas.fill(&mask, color, 1.0);
    }

    pub fn ink_inside(&mut self, specification: &str, nib: Nib, color: V3, clip: &Mask) {
        let mask = self.stroke_mask(specification, nib).inside(clip);
        self.canvas.fill(&mask, color, 1.0);
    }

    pub fn ink_points(&mut self, points: &[V2], nib: Nib, color: V3) {
        let points: Vec<V2> = points.iter().map(|p| self.put(*p)).collect();
        self.canvas.ink(&points, self.sized(nib), color, 1.0);
    }

    pub fn fill(&mut self, specification: &str, paint: impl Into<Paint>) -> Mask {
        let mask = self.mask(specification);
        self.canvas.fill(&mask, paint, 1.0);
        mask
    }

    /// Paints a shape only where `clip` is covered. This is how shadow cels are cut.
    pub fn fill_inside(&mut self, specification: &str, paint: impl Into<Paint>, clip: &Mask) -> Mask {
        let mask = self.mask(specification).inside(clip);
        self.canvas.fill(&mask, paint, 1.0);
        mask
    }
}
