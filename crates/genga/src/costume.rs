//! Clothes and bodies drawn by hand for one moment, piece by piece, as on a key drawing. The units are those of the head.

use crate::brush::stitches;
use crate::figure::{Cloth, Light, Rim, light_edges};
use crate::hair::on_new_cel;
use crate::math::{V2, V3, smoothstep, v2};
use crate::pen::Pen;
use crate::raster::Nib;

#[derive(Clone, Copy, Debug)]
pub struct Costume {
    /// The whole body lies in the shade. The light only reaches the shapes that a piece lists as `other`.
    pub shaded: bool,
    /// Where the skin of neck and chest can show between the pieces.
    pub bare: &'static str,
    /// Pieces behind the neck, such as the inner side of a collar.
    pub behind: &'static [Piece],
    pub front: &'static [Piece],
    /// Pieces in front of the face and the hair, such as a hand.
    pub over: &'static [Piece],
}

#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub cloth: Cloth,
    pub shape: &'static str,
    /// Shadows and folds on a piece in the light. Light on a piece in the shade.
    pub other: &'static [&'static str],
    /// The darkest folds.
    pub deeps: &'static [&'static str],
    pub lines: &'static [&'static str],
    pub seams: &'static [&'static str],
    /// How far the piece throws a shadow on what lies below it.
    pub lift: f32,
    /// Skin that joins two pieces, such as finger and palm, has no outline of its own.
    pub outlined: bool,
    /// How much its own edges catch of each light from behind, 0..1.
    pub edge: [f32; 2],
}

impl Piece {
    pub const fn new(cloth: Cloth, shape: &'static str) -> Piece {
        Piece { cloth, shape, other: &[], deeps: &[], lines: &[], seams: &[], lift: 0.0, outlined: true, edge: [0.0; 2] }
    }
}

impl Costume {
    pub fn draw(&self, pen: &mut Pen, pieces: &[Piece], light: &Light) {
        let unit = pen.unit();
        let fall = v2(-light.toward.x.signum() * 0.5, 1.0);
        for piece in pieces {
            let cloth = light.on_cloth(&piece.cloth);
            let (ground, other) = if self.shaded { (cloth.shade, cloth.lit) } else { (cloth.lit, cloth.shade) };
            let mut cel = on_new_cel(pen, |pen| {
                let area = pen.fill(piece.shape, ground);
                // Cloth grows a little darker away from the head, where less light arrives.
                let foot = pen.put(v2(0.0, 620.0)).y;
                let top = pen.put(v2(0.0, 260.0)).y;
                pen.canvas.fill_with(&area, |_, y| (cloth.deep, 0.35 * smoothstep(top, foot, y)));
                for shape in piece.other {
                    pen.fill_inside(shape, other, &area);
                }
                for shape in piece.deeps {
                    pen.fill_inside(shape, cloth.deep, &area);
                }
                for line in piece.lines {
                    pen.ink_inside(line, Nib::new(2.0, 0.25, 0.25), cloth.line, &area);
                }
                for seam in piece.seams {
                    stitches(pen, seam, cloth.line.lerp(cloth.deep, 0.5));
                }
                if piece.outlined {
                    let outline: Vec<V2> = pen.path(piece.shape).contours.concat();
                    let outline: Vec<V2> = outline.iter().chain(outline.first()).copied().collect();
                    pen.canvas.ink(&outline, Nib::even(2.5 * unit * pen.weight), cloth.line, 1.0);
                }
            });
            let mut rims = light.rims;
            for (rim, share) in rims.iter_mut().zip(piece.edge) {
                *rim = rim.filter(|_| share > 0.0).map(|rim| Rim { width: rim.width * 0.7, color: rim.color * share, ..rim });
            }
            light_edges(&mut cel, &Light { rims, ..*light }, unit);
            if piece.lift > 0.0 {
                let shadow = cel.cast(fall * (piece.lift * unit)).inside(&pen.canvas.alpha());
                pen.canvas.multiply(&shadow, V3::splat(0.62), 0.8);
            }
            pen.canvas.over(&cel, 1.0);
        }
    }
}
