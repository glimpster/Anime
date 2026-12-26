//! Measures a finished picture: its tones, its large shapes, its detail, its colours, and how well a face belongs to the
//! place around it. The numbers say nothing about the drawing itself. They show where a picture is emptier, flatter or
//! more strangely coloured than the pictures it is compared with.

use crate::math::{V2, V3, rgb, v2, v3};

/// One picture as numbers. All values except the shares are distances in the colour space Oklab, times 100.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    /// Distance between the darkest and the brightest tones.
    pub range: f32,
    /// How different the large areas of the picture are in tone.
    pub masses: f32,
    /// Strength of the fine drawing.
    pub detail: f32,
    /// The share of the picture that holds any drawing, in percent.
    pub painted: f32,
    /// How strong the colours are.
    pub colour: f32,
    /// The share of all colour that belongs to the main colour and its neighbours, in percent.
    pub accord: f32,
    /// How much the colour changes between the light and the dark parts.
    pub warmth: f32,
    pub face: Option<FaceReading>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceReading {
    /// Distance between the colour of the face and the colour of the picture around it.
    pub apart: f32,
    /// The share of the face that has its most common tone, in percent.
    pub calm: f32,
}

/// The left, top, right and bottom edge of a face as shares of the picture.
pub type FaceBox = [f32; 4];

const WIDTH: usize = 640;

/// A picture in Oklab: lightness, green to red, blue to yellow.
struct Lab {
    width: usize,
    height: usize,
    pixels: Vec<V3>,
}

fn oklab(color: V3) -> V3 {
    let l = (0.412_221_46 * color.x + 0.536_332_55 * color.y + 0.051_445_995 * color.z).cbrt();
    let m = (0.211_903_5 * color.x + 0.680_699_5 * color.y + 0.107_396_96 * color.z).cbrt();
    let s = (0.088_302_46 * color.x + 0.281_718_85 * color.y + 0.629_978_7 * color.z).cbrt();
    v3(
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    )
}

impl Lab {
    /// Every picture is brought to the same size first, so that its resolution does not count.
    fn new(bytes: &[u8], width: usize, height: usize) -> Lab {
        let small = v2(WIDTH as f32, (WIDTH * height / width) as f32);
        let step = v2(width as f32 / small.x, height as f32 / small.y);
        let light: Vec<V3> = bytes.chunks_exact(3).map(|p| rgb((p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32)).collect();
        let edges = |i: usize, step: f32, end: usize| (i as f32 * step) as usize..(((i + 1) as f32 * step) as usize).clamp((i as f32 * step) as usize + 1, end);
        let pixels = (0..small.y as usize)
            .flat_map(|y| (0..WIDTH).map(move |x| (x, y)))
            .map(|(x, y)| {
                let (columns, rows) = (edges(x, step.x, width), edges(y, step.y, height));
                let count = (columns.len() * rows.len()) as f32;
                let sum = rows.flat_map(|row| light[row * width + columns.start..row * width + columns.end].iter()).fold(V3::ZERO, |sum, p| sum + *p);
                oklab(sum * (1.0 / count))
            })
            .collect();
        Lab { width: WIDTH, height: small.y as usize, pixels }
    }

    fn at(&self, x: usize, y: usize) -> V3 {
        self.pixels[y * self.width + x]
    }

    /// The pixels of each cell of a grid.
    fn cells(&self, columns: usize, rows: usize) -> impl Iterator<Item = Vec<V3>> + '_ {
        (0..columns * rows).map(move |i| {
            let (column, row) = (i % columns, i / columns);
            let across = column * self.width / columns..(column + 1) * self.width / columns;
            (row * self.height / rows..(row + 1) * self.height / rows).flat_map(|y| across.clone().map(move |x| self.at(x, y))).collect()
        })
    }
}

fn mean(values: &[V3]) -> V3 {
    values.iter().fold(V3::ZERO, |sum, p| sum + *p) * (1.0 / values.len().max(1) as f32)
}

fn spread(values: impl Iterator<Item = f32> + Clone) -> f32 {
    let count = values.clone().count().max(1) as f32;
    let middle = values.clone().sum::<f32>() / count;
    (values.map(|value| (value - middle).powi(2)).sum::<f32>() / count).sqrt()
}

fn hue(p: &V3) -> V2 {
    v2(p.y, p.z)
}

/// The share of all colour within 60 degrees of the best direction.
fn accord(pixels: &[V3]) -> f32 {
    const PARTS: usize = 72;
    let mut wheel = [0.0f32; PARTS];
    for p in pixels {
        let angle = p.z.atan2(p.y) / std::f32::consts::TAU + 0.5;
        wheel[(angle * PARTS as f32) as usize % PARTS] += hue(p).length();
    }
    let near = |start: usize| (0..PARTS / 3).map(|i| wheel[(start + i) % PARTS]).sum::<f32>();
    (0..PARTS).map(near).fold(0.0, f32::max) / wheel.iter().sum::<f32>().max(1e-6)
}

fn read_face(picture: &Lab, [left, top, right, bottom]: FaceBox) -> FaceReading {
    let inside = |i: usize| {
        let (x, y) = ((i % picture.width) as f32 / picture.width as f32, (i / picture.width) as f32 / picture.height as f32);
        x >= left && x < right && y >= top && y < bottom
    };
    let (face, place): (Vec<_>, Vec<_>) = picture.pixels.iter().enumerate().partition(|(i, _)| inside(*i));
    let only = |part: Vec<(usize, &V3)>| part.into_iter().map(|(_, p)| *p).collect::<Vec<V3>>();
    let (face, place) = (only(face), only(place));
    // The width of the window is about the difference that two neighbouring tones of a face have.
    const TONE: f32 = 0.06;
    let near = |tone: f32| face.iter().filter(|p| (p.x - tone).abs() < TONE * 0.5).count();
    let most = (0..100).map(|i| near(i as f32 / 100.0)).max().unwrap_or(0);
    FaceReading { apart: (hue(&mean(&face)) - hue(&mean(&place))).length() * 100.0, calm: most as f32 / face.len().max(1) as f32 * 100.0 }
}

/// Measures a picture of 8-bit screen colours.
pub fn read(bytes: &[u8], width: usize, height: usize, face: Option<FaceBox>) -> Reading {
    let picture = Lab::new(bytes, width, height);
    let mut sorted = picture.pixels.clone();
    sorted.sort_by(|a, b| a.x.total_cmp(&b.x));
    let count = sorted.len();
    let areas: Vec<f32> = picture.cells(16, 9).map(|cell| mean(&cell).x).collect();
    let drawn = |cell: &[V3]| spread(cell.iter().map(|p| p.x)) > 0.018;
    let (columns, rows) = (32, 18);
    let painted = picture.cells(columns, rows).filter(|cell| drawn(cell)).count() as f32 / (columns * rows) as f32;
    let mut detail = 0.0;
    for y in 1..picture.height - 1 {
        for x in 1..picture.width - 1 {
            let around: f32 = (y - 1..=y + 1).flat_map(|v| (x - 1..=x + 1).map(move |u| (u, v))).map(|(u, v)| picture.at(u, v).x).sum();
            detail += (picture.at(x, y).x - around / 9.0).abs();
        }
    }
    Reading {
        range: (sorted[count * 98 / 100].x - sorted[count * 2 / 100].x) * 100.0,
        masses: spread(areas.iter().copied()) * 100.0,
        detail: detail / ((picture.width - 2) * (picture.height - 2)) as f32 * 100.0,
        painted: painted * 100.0,
        colour: picture.pixels.iter().map(|p| hue(p).length()).sum::<f32>() / count as f32 * 100.0,
        accord: accord(&picture.pixels) * 100.0,
        warmth: (hue(&mean(&sorted[count * 2 / 3..])) - hue(&mean(&sorted[..count / 3]))).length() * 100.0,
        face: face.map(|face| read_face(&picture, face)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(color: impl Fn(usize, usize) -> [u8; 3]) -> Reading {
        let bytes: Vec<u8> = (0..360).flat_map(|y| (0..640).map(move |x| (x, y))).flat_map(|(x, y)| color(x, y)).collect();
        read(&bytes, 640, 360, Some([0.25, 0.25, 0.75, 0.75]))
    }

    #[test]
    fn an_empty_picture_has_nothing_and_a_drawn_one_has_everything() {
        let empty = picture(|_, _| [90, 90, 90]);
        assert!(empty.range < 0.1 && empty.masses < 0.1 && empty.detail < 0.1 && empty.painted < 0.1 && empty.colour < 0.1);
        let drawn = picture(|x, y| if (x / 3 + y / 3) % 2 == 0 { [250, 160, 60] } else { [10, 20, 80] });
        assert!(drawn.range > 50.0 && drawn.detail > 5.0 && drawn.painted > 99.0 && drawn.warmth > 5.0);
    }

    #[test]
    fn a_face_in_the_colour_of_its_place_lies_close_to_it() {
        let face = |x: usize, y: usize| (160..480).contains(&x) && (90..270).contains(&y);
        let pasted = picture(|x, y| if face(x, y) { [250, 220, 200] } else { [20, 90, 50] });
        let placed = picture(|x, y| if face(x, y) { [90, 100, 70] } else { [20, 90, 50] });
        let apart = |reading: Reading| reading.face.map_or(f32::MAX, |face| face.apart);
        assert!(apart(placed) < apart(pasted));
    }
}
