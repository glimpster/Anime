//! Kagami's head seen from the front. Units: the origin lies between the eyes, the chin at y = 410.

use super::palette::Palette;
use genga::math::{Affine, V2, V3, hash, lerp, v2};
use genga::pen::Pen;
use genga::raster::{Mask, Nib, Path, smooth_curve, stroke};

#[derive(Clone, Copy, Debug)]
pub struct Face {
    /// 0 is closed, 1 is the normal calm gaze.
    pub open: f32,
    /// Where the eyes look, -1..1 on each axis.
    pub gaze: V2,
    /// Turn to the viewer's right, in radians. Good up to about 0.35.
    pub yaw: f32,
    /// Positive looks down.
    pub pitch: f32,
    /// Share of the face that lies in shadow on the viewer's right side.
    pub side_shadow: bool,
    /// 0 is dry and combed, 1 has wet strands hanging into the forehead.
    pub wet: f32,
}

impl Default for Face {
    fn default() -> Face {
        Face { open: 1.0, gaze: v2(0.0, 0.0), yaw: 0.0, pitch: 0.0, side_shadow: true, wet: 0.0 }
    }
}

/// Wraps the flat drawing around a head-shaped ellipsoid and turns it.
fn turned(face: Face, lift: f32) -> impl Fn(V2) -> V2 {
    let (sin_yaw, cos_yaw) = face.yaw.sin_cos();
    let (sin_pitch, cos_pitch) = face.pitch.sin_cos();
    move |p: V2| {
        let (x, y) = (p.x / 400.0, (p.y + 20.0) / 600.0);
        let round = (1.0 - x * x - y * y).max(0.0);
        let z = 280.0 * round * round + lift * round;
        let turned_x = p.x * cos_yaw + z * sin_yaw;
        let depth = z * cos_yaw - p.x * sin_yaw;
        let pivot = 160.0;
        v2(turned_x, pivot + (p.y - pivot) * cos_pitch + depth * sin_pitch)
    }
}

const FACE: &str = "-226,-170 -240,-70 -240,20 -232,100 -212,186 -196,236 -158,312 -108,370 -62,404 -30,414 30,414 62,404 108,370 158,312 196,236 212,186 232,100 240,20 240,-70 226,-170 180,-300 60,-360 -60,-360 -180,-300";

pub fn draw(pen: &mut Pen, palette: &Palette, face: Face) {
    let base = turned(face, 0.0);
    let feature = turned(face, 12.0);
    let nose = turned(face, 60.0);
    let fringe = turned(face, 34.0);
    let ear_shift = Affine::translate(-9.0 - face.yaw * 26.0, -face.pitch * 120.0);

    draw_back_hair(pen, palette);
    draw_neck(pen, palette, face);
    for flipped in [false, true] {
        let mut side = pen.moved(if flipped { Affine::translate(9.0 - face.yaw * 26.0, -face.pitch * 120.0) } else { ear_shift });
        side.flipped = flipped;
        draw_ear(&mut side, palette, face.side_shadow && !flipped);
    }

    {
        let mut pen = pen.with_bend(&base);
        let skin = pen.fill(FACE, palette.skin.lit);
        if face.side_shadow {
            pen.fill_inside(
                "150,-380 126,-250 132,-150 168,-92 192,-46 176,6 146,52 156,96 150,150 116,214 88,262 78,300 66,340 38,376 24,420 200,460 320,300 340,-100 300,-380",
                palette.skin.shade,
                &skin,
            );
        }
        // Shadow of the fringe on the forehead.
        pen.fill_inside(
            "130,-296! 60,-262 -10,-222 -84,-184 -146,-136 -190,-78 -214,-10 -226,40 -270,40 -280,-200 -200,-400 100,-400!",
            palette.skin.shade,
            &skin,
        );
        pen.fill_inside("110,-300! 160,-228 196,-150 214,-60 222,40 270,40 290,-200 200,-380!", palette.skin.shade, &skin);
        pen.ink("-240,-70 -240,20 -232,100 -212,186 -196,236 -158,312 -108,370 -62,404 -30,414 30,414 62,404 108,370 158,312 196,236 212,186 232,100 240,20 240,-70", Nib::new(6.4, 0.12, 0.12), palette.skin_line);
    }

    {
        let mut pen = pen.with_bend(&feature);
        for flipped in [false, true] {
            pen.flipped = flipped;
            draw_eye(&mut pen, palette, face, face.side_shadow && !flipped);
        }
        pen.flipped = false;
        draw_mouth(&mut pen, palette);
    }
    draw_nose(&mut pen.with_bend(&nose), palette, face);
    draw_front_hair(&mut pen.with_bend(&fringe), palette, face);
}

fn draw_ear(pen: &mut Pen, palette: &Palette, shaded: bool) {
    let tone = if shaded { palette.skin.shade } else { palette.skin.lit };
    let ear = pen.fill("240,-34 262,-58 286,-52 294,-14 286,36 274,84 258,118 238,112", tone);
    pen.fill_inside("240,-20 262,-34 276,-24 276,10 262,40 268,64 254,92 236,96", if shaded { palette.skin_deep } else { palette.skin.shade }, &ear);
    pen.ink("240,-34 262,-58 286,-52 294,-14 286,36 274,84 258,118 238,112", Nib::new(5.0, 0.1, 0.3), palette.skin_line);
    pen.ink("252,-30 270,-36 278,-14 270,22", Nib::tapered(3.4), palette.skin_line);
    pen.ink("256,20 264,44 256,70", Nib::tapered(3.0), palette.skin_line);
}

fn draw_neck(pen: &mut Pen, palette: &Palette, face: Face) {
    let neck = pen.fill("-138,220 -134,360 -132,470 -150,560 -240,640 240,640 150,560 132,470 134,360 138,220", palette.skin.lit);
    let drop = 40.0 + face.pitch * 160.0;
    let mut lowered = pen.moved(Affine::translate(face.yaw * 60.0, drop));
    lowered.fill_inside("-260,120 -200,300 -132,372 -60,420 0,436 40,470 46,560 60,700 320,700 300,120", palette.skin.shade, &neck);
    pen.ink("-138,240 -134,360 -132,470 -150,560 -240,640", Nib::new(5.4, 0.05, 0.4), palette.skin_line);
    pen.ink("138,240 134,360 132,470 150,560 240,640", Nib::new(5.4, 0.05, 0.4), palette.skin_line);
    pen.ink("-104,470 -70,540 -30,596", Nib::tapered(3.6), palette.skin_deep);
    pen.ink("100,480 66,546 26,600", Nib::tapered(3.6), palette.skin_line);
}

fn draw_eye(pen: &mut Pen, palette: &Palette, face: Face, shaded: bool) {
    let open = face.open.clamp(0.0, 1.0);
    let line = palette.line;
    // The upper lid slides between the open curve and the closed curve.
    let lid = |open_points: [V2; 5], closed_points: [V2; 5]| -> String {
        open_points
            .iter()
            .zip(&closed_points)
            .map(|(a, b)| {
                let p = b.lerp(*a, open);
                format!("{:.1},{:.1} ", p.x, p.y)
            })
            .collect()
    };
    let upper = lid(
        [v2(52.0, 15.0), v2(78.0, -5.0), v2(112.0, -14.0), v2(148.0, -11.0), v2(180.0, 4.0)],
        [v2(52.0, 17.0), v2(78.0, 24.0), v2(112.0, 28.0), v2(148.0, 23.0), v2(180.0, 10.0)],
    );
    let lower = "173,11 148,22 113,26 80,23 58,18";

    if open > 0.06 {
        let white = pen.mask(&format!("{upper} {lower}"));
        pen.canvas.fill(&white, if shaded { palette.eye_white.shade } else { palette.eye_white.lit }, 1.0);
        let gaze = if pen.flipped { v2(-face.gaze.x, face.gaze.y) } else { face.gaze };
        let center = v2(113.0 + gaze.x * 20.0, 3.0 + gaze.y * 12.0);
        let disc = |pen: &Pen, dx: f32, dy: f32, rx: f32, ry: f32| {
            pen.mask_of(Path::ellipse(v2(center.x + dx, center.y + dy), rx, ry)).inside(&white)
        };
        let iris = disc(pen, 0.0, 0.0, 24.0, 26.0);
        pen.canvas.fill(&iris, palette.iris.shade, 1.0);
        let inner = disc(pen, 0.0, 7.0, 18.5, 17.5);
        pen.canvas.fill(&inner, palette.iris.lit.lerp(palette.iris.shade, if shaded { 0.6 } else { 0.0 }), 1.0);
        let pupil = disc(pen, 0.0, 0.0, 10.5, 12.0);
        pen.canvas.fill(&pupil, line, 1.0);
        // The lid throws a shadow on the eyeball.
        let shadow = pen.mask_of(genga::raster::shape(&format!("{upper} {lower}"))).inside(&white);
        let lifted = pen.moved(Affine::translate(0.0, 9.0)).mask(&format!("{upper} {lower}"));
        let shadow = shadow.outside(&lifted);
        pen.canvas.multiply(&shadow, genga::math::rgb(0xb0aeb8), 0.9);
        let side = if pen.flipped { 9.0 } else { -9.0 };
        let glint = disc(pen, side, -7.0, 4.6, 5.4);
        pen.canvas.fill(&glint, palette.glint, 0.95);
    }

    // Lash line: thick, heaviest toward the outer corner.
    let lash = lid(
        [v2(182.0, 2.0), v2(150.0, -18.0), v2(112.0, -22.0), v2(76.0, -11.0), v2(48.0, 14.0)],
        [v2(182.0, 7.0), v2(150.0, 18.0), v2(112.0, 22.5), v2(76.0, 19.0), v2(48.0, 14.0)],
    );
    pen.fill(&format!("{upper} 191,{:.1}! {lash}", lerp(7.0, 3.0, open)), line);
    pen.ink("170,14 142,26 108,30", Nib::new(3.2, 0.1, 0.8), palette.skin_line);
    let crease = lid(
        [v2(60.0, -6.0), v2(86.0, -25.0), v2(120.0, -31.0), v2(156.0, -26.0), v2(188.0, -9.0)],
        [v2(62.0, 0.0), v2(90.0, -8.0), v2(122.0, -10.0), v2(156.0, -8.0), v2(184.0, -4.0)],
    );
    pen.ink(&crease, Nib::new(3.2, 0.5, 0.3), palette.skin_line);

    pen.ink("66,46 104,56 146,48", Nib::tapered(2.6), palette.skin_line.lerp(palette.skin.shade, 0.5));

    pen.fill("34,-47! 74,-62 126,-73 172,-68 210,-44! 168,-55 126,-57 76,-46 37,-34!", line);
}

fn draw_nose(pen: &mut Pen, palette: &Palette, face: Face) {
    if face.side_shadow {
        pen.fill("8,-40 16,20 14,90 9,138 4,166! 24,172 39,161 37,138 26,104 24,30 34,-34!", palette.skin.shade);
    }
    pen.fill("-24,164! -8,169 4,174 18,171 32,164! 20,183 2,187 -14,182", palette.skin.shade);
    pen.ink("-31,161 -36,148 -30,134", Nib::tapered(3.6), palette.skin_line);
    pen.ink("37,160 42,146 35,132", Nib::tapered(4.0), palette.skin_line);
    pen.ink("-15,169 1,174 18,168", Nib::tapered(5.0), palette.skin_line);
    pen.ink("22,-18 17,24 22,78", Nib::tapered(2.6), palette.skin_line.lerp(palette.skin.shade, 0.35));
}

fn draw_mouth(pen: &mut Pen, palette: &Palette) {
    pen.fill("-48,251 -16,244 0,247 16,244 48,251 22,256 -22,256", palette.lip);
    pen.ink("-64,254 -38,251 -13,249 0,252 13,249 38,251 64,255", Nib::new(5.4, 0.22, 0.22), palette.skin_line);
    pen.fill("-28,281! 0,276 28,281! 14,289 0,291 -14,289", palette.skin.shade);
    let soft = palette.skin_line.lerp(palette.skin.shade, 0.45);
    pen.ink("-74,190 -86,208 -90,222", Nib::tapered(2.8), soft);
    pen.ink("76,190 88,208 92,222", Nib::tapered(2.8), soft);
}

fn draw_back_hair(pen: &mut Pen, palette: &Palette) {
    pen.fill("-234,60 -252,-40 -262,-180 -234,-340 -100,-440 100,-440 234,-340 262,-180 252,-40 234,60 200,120 -200,120", palette.hair.shade);
}

const HAIR: &str = "-229,46! -248,6 -262,-84 -274,-190 -260,-304 -212,-396 -124,-454 -16,-478 84,-472 176,-436 242,-362 272,-262 272,-152 256,-54 231,40! 229,-20 220,-90 202,-158 176,-218 144,-258 112,-298! 74,-262 12,-228 -56,-198 -116,-158 -168,-104 -200,-40!";

/// Curves that describe how the hair is combed, from the hairline to the crown.
pub type Guides<'a> = &'a [[V2; 5]];

const LONG_SIDE: Guides = &[
    [v2(112.0, -299.0), v2(58.0, -262.0), v2(-34.0, -214.0), v2(-122.0, -160.0), v2(-204.0, -36.0)],
    [v2(112.0, -310.0), v2(40.0, -304.0), v2(-66.0, -268.0), v2(-164.0, -196.0), v2(-226.0, 20.0)],
    [v2(108.0, -340.0), v2(18.0, -358.0), v2(-94.0, -330.0), v2(-196.0, -240.0), v2(-250.0, -20.0)],
    [v2(100.0, -398.0), v2(0.0, -422.0), v2(-116.0, -396.0), v2(-218.0, -296.0), v2(-264.0, -90.0)],
    [v2(88.0, -462.0), v2(0.0, -470.0), v2(-108.0, -450.0), v2(-210.0, -368.0), v2(-268.0, -190.0)],
];

const SHORT_SIDE: Guides = &[
    [v2(114.0, -298.0), v2(158.0, -248.0), v2(196.0, -180.0), v2(222.0, -100.0), v2(233.0, 20.0)],
    [v2(114.0, -318.0), v2(174.0, -300.0), v2(218.0, -232.0), v2(244.0, -146.0), v2(248.0, -10.0)],
    [v2(104.0, -380.0), v2(176.0, -376.0), v2(234.0, -310.0), v2(258.0, -204.0), v2(258.0, -60.0)],
    [v2(92.0, -462.0), v2(168.0, -438.0), v2(232.0, -368.0), v2(266.0, -256.0), v2(268.0, -130.0)],
];

pub struct Strands {
    pub count: usize,
    pub from: f32,
    pub to: f32,
    pub width: f32,
    pub seed: i32,
    pub color: V3,
}

/// Draws many strands between the guides. Each strand covers only a part of its curve, which forms the shine.
pub fn comb(pen: &mut Pen, guides: Guides, strands: Strands, clip: &Mask) {
    for i in 0..strands.count {
        let jitter = |k: i32| hash(i as i32, k, strands.seed) - 0.5;
        let place = (i as f32 + 0.5 + jitter(1) * 0.9) / strands.count as f32 * (guides.len() - 1) as f32;
        let row = (place.max(0.0) as usize).min(guides.len() - 2);
        let share = place - row as f32;
        let mut points = [V2::default(); 5];
        for (point, (a, b)) in points.iter_mut().zip(guides[row].iter().zip(&guides[row + 1])) {
            *point = a.lerp(*b, share);
        }
        let whole = smooth_curve(&points);
        let last = (whole.len() - 1) as f32;
        let from = ((strands.from + jitter(2) * 0.16).clamp(0.0, 1.0) * last) as usize;
        let to = ((strands.to + jitter(3) * 0.22).clamp(0.0, 1.0) * last) as usize;
        if to > from + 3 {
            let nib = Nib::new(strands.width * (0.55 + 0.9 * hash(i as i32, 4, strands.seed)), 0.5, 0.5);
            let placed: Vec<V2> = whole[from..=to].iter().map(|p| pen.put(*p)).collect();
            let nib = Nib { width: nib.width * pen.place.mean_scale(), ..nib };
            let mask = pen.canvas.mask(&stroke(&placed, nib)).inside(clip);
            pen.canvas.fill(&mask, strands.color, 1.0);
        }
    }
}

fn draw_front_hair(pen: &mut Pen, palette: &Palette, face: Face) {
    let line = palette.line;
    // A few strands leave the comb. Water makes them longer.
    let mut strands = vec![
        "28,-240! -10,-206 -34,-172 -42,-138! -52,-176 -36,-210 0,-240!".to_string(),
        "-86,-186! -118,-150 -136,-112 -142,-74! -154,-116 -142,-156 -112,-192!".to_string(),
        "-150,-130! -176,-90 -190,-44 -190,2! -206,-46 -200,-92 -174,-136!".to_string(),
    ];
    if face.wet > 0.0 {
        let drop = face.wet * 70.0;
        strands.push(format!("70,-276! 40,-200 28,-130 34,{:.1}! 14,-130 20,-206 40,-270!", -96.0 + drop));
        strands.push(format!("10,-250! -30,-180 -62,-110 -58,{:.1}! -82,-112 -56,-190 -20,-250!", -76.0 + drop));
        strands.push(format!("-90,-206! -150,-140 -178,-70 -176,{:.1}! -194,-70 -174,-150 -120,-216!", -20.0 + drop));
        strands.push(format!("118,-290! 142,-220 150,-150 140,{:.1}! 162,-150 158,-226 136,-290!", -106.0 + drop));
    }
    for strand in &strands {
        pen.fill(strand, palette.hair.shade);
    }
    let hair = pen.fill(HAIR, palette.hair.shade);
    let middle = palette.hair.lit.lerp(palette.hair_light, 0.28);
    for (guides, amount) in [(LONG_SIDE, 1.0f32), (SHORT_SIDE, 0.55)] {
        let count = |n: f32| (n * amount) as usize;
        comb(pen, guides, Strands { count: count(34.0), from: 0.12, to: 0.88, width: 17.0, seed: 3, color: palette.hair.lit }, &hair);
        comb(pen, guides, Strands { count: count(30.0), from: 0.26, to: 0.62, width: 11.0, seed: 5, color: middle }, &hair);
        comb(pen, guides, Strands { count: count(24.0), from: 0.34, to: 0.52, width: 7.0, seed: 8, color: palette.hair_light }, &hair);
        comb(pen, guides, Strands { count: count(26.0), from: 0.02, to: 0.98, width: 4.2, seed: 13, color: line }, &hair);
    }
    pen.ink("112,-298 108,-350 98,-420 84,-470", Nib::new(6.0, 0.1, 0.5), line);
    pen.ink(HAIR, Nib::even(5.0), line);

    pen.fill("-238,-40! -230,10 -222,52! -240,40 -250,-20!", palette.hair.shade);
    pen.fill("238,-40! 232,10 224,52! 242,40 250,-20!", palette.hair.shade);
}
