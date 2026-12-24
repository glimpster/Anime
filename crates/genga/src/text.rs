use crate::math::{V2, v2};
use crate::raster::Path;
use ttf_parser::{Face, OutlineBuilder};

pub struct Font {
    data: &'static [u8],
}

struct Pen {
    contours: Vec<Vec<V2>>,
    current: Vec<V2>,
    offset: f32,
    scale: f32,
}

impl Pen {
    fn point(&self, x: f32, y: f32) -> V2 {
        v2(self.offset + x * self.scale, -y * self.scale)
    }
    fn last(&self) -> V2 {
        self.current.last().copied().unwrap_or_default()
    }
}

impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.current = vec![self.point(x, y)];
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.current.push(self.point(x, y));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, b, c) = (self.last(), self.point(x1, y1), self.point(x, y));
        for i in 1..=8 {
            let t = i as f32 / 8.0;
            self.current.push(a.lerp(b, t).lerp(b.lerp(c, t), t));
        }
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b, c, d) = (self.last(), self.point(x1, y1), self.point(x2, y2), self.point(x, y));
        for i in 1..=10 {
            let t = i as f32 / 10.0;
            let (ab, bc, cd) = (a.lerp(b, t), b.lerp(c, t), c.lerp(d, t));
            self.current.push(ab.lerp(bc, t).lerp(bc.lerp(cd, t), t));
        }
    }
    fn close(&mut self) {
        self.contours.push(std::mem::take(&mut self.current));
    }
}

impl Font {
    pub const fn new(data: &'static [u8]) -> Font {
        Font { data }
    }

    /// Returns the outline of a line of text and its width. The baseline starts at the origin.
    pub fn outline(&self, text: &str, size: f32, spacing: f32) -> (Path, f32) {
        let face = match Face::parse(self.data, 0) {
            Ok(face) => face,
            Err(error) => panic!("a built-in font is damaged: {error}"),
        };
        let scale = size / face.units_per_em() as f32;
        let mut pen = Pen { contours: Vec::new(), current: Vec::new(), offset: 0.0, scale };
        for character in text.chars() {
            let Some(glyph) = face.glyph_index(character) else {
                panic!("a built-in font has no letter '{character}'");
            };
            face.outline_glyph(glyph, &mut pen);
            pen.offset += face.glyph_hor_advance(glyph).unwrap_or(0) as f32 * scale + spacing;
        }
        (Path { contours: pen.contours }, pen.offset - spacing)
    }

    /// Like `outline`, with the middle of the line at the origin.
    pub fn centered(&self, text: &str, size: f32, spacing: f32) -> (Path, f32) {
        let (path, width) = self.outline(text, size, spacing);
        (path.map(|p| v2(p.x - width * 0.5, p.y)), width)
    }
}
