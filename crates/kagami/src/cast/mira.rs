//! Mira Falkenberg, public prosecutor, seen from her left front. Units: the origin lies between the eyes, the chin at y = 266.

use genga::brush::{Guide, brow, grown, ink_all, shade, soft, stitches, strays};
use genga::eye::{self, EyeShape, EyeTone, Glance};
use genga::canvas::Canvas;
use genga::hair::{Gloss, HairLook, HairTone, Lock, Wind, draw_locks, on_new_cel};
use genga::math::{Affine, V2, V3, rgb, smoothstep, v2};
use genga::pen::Pen;
use genga::raster::{Mask, Nib};

#[derive(Clone, Copy)]
pub struct Pose<'a> {
    /// 0 is closed, 1 is the normal gaze.
    pub open: f32,
    pub gaze: V2,
    /// 0 is closed, 1 is an open vowel.
    pub mouth: f32,
    pub wind: Wind,
    /// What the character sees. It mirrors in the eyes.
    pub scene: Option<&'a Canvas>,
}

impl Default for Pose<'_> {
    fn default() -> Self {
        Pose { open: 1.0, gaze: v2(-7.0, -1.0), mouth: 0.0, wind: Wind::STILL, scene: None }
    }
}

struct Colors {
    skin: V3,
    skin_shade: V3,
    skin_deep: V3,
    skin_edge: V3,
    skin_line: V3,
    blush: V3,
    lip: V3,
    coat: V3,
    coat_shade: V3,
    coat_deep: V3,
    coat_line: V3,
    blouse: V3,
    blouse_shade: V3,
    rim: V3,
    hair: HairTone,
    eye: EyeTone,
}

fn evening() -> Colors {
    Colors {
        skin: rgb(0xf7cdb4),
        skin_shade: rgb(0xc48c96),
        skin_deep: rgb(0x9a6480),
        skin_edge: rgb(0xf08a64),
        skin_line: rgb(0x7c3c48),
        blush: rgb(0xf07e6e),
        lip: rgb(0xcc6a70),
        coat: rgb(0xf2d8b2),
        coat_shade: rgb(0xb58f93),
        coat_deep: rgb(0x8a6679),
        coat_line: rgb(0x65404c),
        blouse: rgb(0x5c5470),
        blouse_shade: rgb(0x3b3450),
        rim: rgb(0xffe6a8),
        hair: HairTone {
            root: rgb(0x9c6d56),
            tip: rgb(0xdca57a),
            shade: rgb(0x704a54),
            strand: rgb(0x7f5349),
            shine: rgb(0xffd9ac),
            line: rgb(0x57353c),
        },
        eye: EyeTone {
            ball: rgb(0xfdeee6),
            ball_shade: rgb(0xb08fa8),
            iris_top: rgb(0x10302f),
            iris: rgb(0x2c7560),
            iris_low: rgb(0x8fcf90),
            ring: rgb(0x14302f),
            pupil: rgb(0x0c1a1e),
            glint: rgb(0xffffff),
            glow: rgb(0xffd98e),
            lash: rgb(0x331a22),
            lash_soft: rgb(0x9a5548),
            crease: rgb(0xa3585a),
        },
    }
}

const NEAR_EYE: EyeShape = EyeShape {
    upper: "24,15 31,1 50,-16 78,-22 106,-16 128,-1",
    upper_closed: "26,17 40,25 62,31 88,31 112,24 128,8",
    lower: "24,15 38,23 60,30 86,30 110,20 128,-1",
    lower_closed: "26,17 40,26 62,32 88,32 112,25 128,8",
    crease: "38,-19 56,-31 84,-36 114,-28 136,-11",
    crease_closed: "40,4 62,8 90,8 116,0 136,-8",
    iris: v2(70.0, -2.0),
    iris_size: v2(31.5, 37.0),
    lash: [0.8, 6.5, 8.5],
    wing: v2(13.0, -7.0),
    lower_line: [0.4, 1.0],
    pupil: 0.45,
    spikes: &[(0.84, v2(24.0, -8.0))],
    glint: v2(-0.36, -0.28),
    glint_size: v2(0.27, 0.24),
};

const FAR_EYE: EyeShape = EyeShape {
    upper: "-43,15 -48,1 -62,-15 -81,-21 -99,-14 -112,1",
    upper_closed: "-43,17 -54,25 -68,30 -84,30 -99,23 -111,8",
    lower: "-43,15 -53,23 -67,29 -83,29 -99,19 -112,1",
    lower_closed: "-43,17 -54,26 -68,31 -84,31 -99,24 -111,8",
    crease: "-51,-18 -64,-29 -84,-34 -104,-25 -117,-10",
    crease_closed: "-54,4 -68,8 -86,7 -103,0 -116,-8",
    iris: v2(-82.0, -2.0),
    iris_size: v2(24.0, 36.5),
    lash: [0.8, 6.0, 7.5],
    wing: v2(-8.0, -6.0),
    lower_line: [0.4, 1.0],
    pupil: 0.45,
    spikes: &[(0.86, v2(-15.0, -7.0))],
    glint: v2(-0.36, -0.28),
    glint_size: v2(0.27, 0.24),
};

const FACE: &str = "-60,-250 -110,-190 -130,-125 -135,-80 -128,-38 -125,-12 -131,24 -131,60 -122,104 -103,148 -74,194 -46,224 -22,238 0,238 30,225 76,192 120,148 156,100 182,50 200,0 224,-120 176,-250";
const FACE_LINE: &str = "-130,-125 -135,-80 -128,-38 -125,-12 -131,24 -131,60 -122,104 -103,148 -74,194 -46,224 -22,238 0,238 30,225 76,192 120,148 156,100 178,58";

pub fn draw(pen: &mut Pen, pose: &Pose) {
    let colors = evening();
    let wind = pose.wind;

    let mut back = on_new_cel(pen, |pen| draw_ponytail(pen, &colors, &wind));
    light_hair(&mut back, pen, &colors);
    pen.canvas.over(&back, 1.0);
    draw_body(&mut pen.moved(Affine::translate(0.0, -20.0)), &colors);
    let face = draw_face(pen, &colors, pose);
    let mut front = on_new_cel(pen, |pen| draw_front_hair(pen, &colors, &wind));
    let unit = pen.unit();
    light_hair(&mut front, pen, &colors);
    let shadow = front.cast(v2(7.0, 13.0) * unit).inside(&face);
    pen.canvas.multiply(&shadow, V3::splat(1.0).lerp(rgb(0xd08a90), 0.9), 0.8);
    pen.canvas.over(&front, 1.0);
}

/// The sun behind her: warm on the left, cool on the right, with a bright edge.
fn light_hair(cel: &mut Canvas, pen: &Pen, colors: &Colors) {
    let unit = pen.unit();
    let paint = pen.gradient(v2(-60.0, -200.0), v2(420.0, 60.0), rgb(0xfffaf0), rgb(0xe2c6d0));
    cel.tint(paint);
    let rim = cel.rim(v2(-3.4, -3.0) * unit * pen.weight).softened(0.7 * unit * pen.weight);
    cel.paint_over(&rim, colors.rim, 0.85);
}

fn draw_face(pen: &mut Pen, colors: &Colors, pose: &Pose) -> Mask {
    let unit = pen.unit();
    let skin = pen.fill(FACE, colors.skin);
    let warm = pen.gradient(v2(-140.0, 0.0), v2(200.0, 60.0), rgb(0xffe6c2), rgb(0xf0b8a2));
    pen.canvas.fill(&skin, warm, 0.85);
    draw_ear(&mut pen.moved(Affine::translate(-9.0, 0.0)), colors);
    shade(
        pen,
        "250,-200 150,-190 158,-120 150,-66 160,-14 150,34 126,72 116,106 100,142 72,176 42,200 16,220 4,260 120,280 300,100",
        colors.skin_shade,
        colors.skin_edge,
        &skin,
    );

    let cheek = pen.mask_of(genga::raster::Path::ellipse(v2(76.0, 70.0), 38.0, 15.0)).softened(12.0 * unit).inside(&skin);
    pen.canvas.fill(&cheek, colors.blush, 0.28);
    let cheek = pen.mask_of(genga::raster::Path::ellipse(v2(-98.0, 68.0), 22.0, 14.0)).softened(11.0 * unit).inside(&skin);
    pen.canvas.fill(&cheek, colors.blush, 0.28);
    for i in 0..4 {
        let x = 52.0 + i as f32 * 11.0;
        pen.ink_points(&[v2(x + 5.0, 58.0), v2(x - 4.0, 71.0)], Nib::tapered(1.5), colors.blush);
    }

    // Eye sockets and the side of the nose.
    let socket = pen.mask("20,-20 34,-42 80,-56 130,-40 140,-4 128,-20 88,-44 44,-34 26,4").softened(5.0 * unit).inside(&skin);
    pen.canvas.fill(&socket, colors.skin_shade, 0.5);
    let socket = pen.mask("-36,2 -44,-32 -70,-46 -104,-36 -122,-10 -108,-26 -80,-38 -50,-26").softened(5.0 * unit).inside(&skin);
    pen.canvas.fill(&socket, colors.skin_shade, 0.5);
    draw_nose(&mut pen.moved(Affine::translate(1.0, -11.0)), colors, &skin);
    draw_mouth(&mut pen.moved(Affine::translate(0.0, -17.0)), colors, pose.mouth);

    eye::draw(pen, &FAR_EYE, &colors.eye, Glance { open: pose.open, gaze: v2(pose.gaze.x * 0.75, pose.gaze.y), scene: pose.scene, side: 1.0, squint: 0.0 });
    eye::draw(pen, &NEAR_EYE, &colors.eye, Glance { open: pose.open, gaze: pose.gaze, scene: pose.scene, side: 1.0, squint: 0.0 });

    let brow_color = rgb(0x8d5c44);
    brow(pen, "32,-38 46,-49 66,-57 90,-62 114,-57 140,-42", 7.5, brow_color, 31);
    brow(pen, "-46,-36 -62,-49 -82,-59 -102,-54 -120,-41", 6.8, brow_color, 32);

    pen.ink(FACE_LINE, Nib::new(2.3, 0.12, 0.10), colors.skin_line);
    let covered = skin.shifted(v2(5.0, 1.0) * unit);
    let rim = pen.mask("-170,-260 -60,-260 -100,0 -80,150 -40,230 -60,290 -170,200").inside(&skin).outside(&covered);
    pen.canvas.fill(&rim.softened(0.8 * unit).inside(&skin), colors.rim, 0.9);
    skin
}

fn draw_ear(pen: &mut Pen, colors: &Colors) {
    let ear = pen.fill("176,40 190,-14! 208,-36 228,-40 240,-20 238,12 228,42 216,68 200,84 180,96", colors.skin_shade);
    pen.fill_inside("204,-14 220,-26 232,-14 228,14 214,40 206,60 198,40", colors.skin_shade.lerp(colors.skin_deep, 0.45), &ear);
    pen.ink("200,-26 214,-40 230,-38 240,-18 238,12 228,42 216,68 200,80", Nib::new(2.4, 0.1, 0.3), colors.skin_line);
    pen.ink("208,-20 222,-28 232,-14 226,16", Nib::tapered(1.8), colors.skin_line);
}

fn draw_nose(pen: &mut Pen, colors: &Colors, skin: &Mask) {
    let unit = pen.unit();
    let bridge = pen.mask("2,-30! 4,10 -10,60 -16,100! -26,90 -24,50 -14,0").softened(4.0 * unit).inside(skin);
    pen.canvas.fill(&bridge, colors.skin_shade, 0.38);
    shade(pen, "-20,76! -14,96 -9,109 -14,118 -26,122 -39,120! -28,113 -25,98", colors.skin_shade, colors.skin_edge, skin);
    pen.ink("-56,90 -60,100 -57,109 -49,113", Nib::new(1.8, 0.6, 0.35), colors.skin_line);
    pen.ink("-39,120 -32,118 -25,121", Nib::tapered(2.4), colors.skin_line);
    pen.ink("-11,102 -8,110 -13,117", Nib::tapered(1.4), colors.skin_line);
    let gleam = pen.mask("-51,95 -48,92 -46,96 -49,99").softened(0.8 * unit);
    pen.canvas.fill(&gleam, rgb(0xfffdf6), 0.8);
}

fn draw_mouth(pen: &mut Pen, colors: &Colors, open: f32) {
    if open > 0.02 {
        let drop = |y: f32| y + open * 26.0;
        let inside = pen.fill(
            &format!("-60,173! -46,169 -34,171 -20,169 0,173! -6,{:.1} -30,{:.1} -52,{:.1}", drop(174.0), drop(180.0), drop(174.0)),
            rgb(0x7c2f3a),
        );
        pen.fill_inside("-54,168 -34,170 -6,168 -8,177 -34,179 -52,177", rgb(0xfff4ea), &inside);
        pen.ink(&format!("-60,173 -52,{:.1} -30,{:.1} -6,{:.1} 0,173", drop(174.0), drop(180.0), drop(174.0)), Nib::tapered(2.0), colors.skin_line);
    }
    let lip = pen.mask("-58,173! -45,168 -36,170 -26,167 0,173! -20,174 -37,175 -48,174");
    pen.canvas.fill(&lip, colors.lip, 0.8);
    pen.ink("-61,172 -50,172 -37,174 -22,172 2,172", Nib::new(2.1, 0.3, 0.35), colors.skin_line);
    let low = open * 24.0;
    let under = pen.mask(&format!("-54,{0:.1} -36,{1:.1} -8,{0:.1} -22,{2:.1} -40,{2:.1}", 177.0 + low, 176.0 + low, 186.0 + low));
    pen.canvas.fill(&under.softened(1.6 * pen.unit()), colors.lip, 0.42);
    let wet = pen.mask(&format!("-38,{0:.1} -32,{1:.1} -24,{0:.1} -31,{2:.1}", 181.0 + low, 179.6 + low, 182.6 + low));
    pen.canvas.fill(&wet.softened(0.7 * pen.unit()), rgb(0xfff4ea), 0.6);
    pen.fill(&format!("-44,{:.1}! -32,{:.1} -16,{:.1}! -24,{:.1} -36,{:.1}", 189.0 + low, 187.0 + low, 189.0 + low, 193.0 + low, 193.0 + low), colors.skin_shade);
}

fn draw_body(pen: &mut Pen, colors: &Colors) {
    let neck = pen.fill("0,225 20,258 25,296 16,330 -34,366 40,470 220,420 240,280 221,204 209,150 200,70 100,160", colors.skin);
    shade(pen, "-10,215 14,254 58,276 92,306 108,350 92,400 80,470 260,470 260,60 100,140", colors.skin_shade, colors.skin_edge, &neck);
    pen.ink("19,256 25,296 18,326 2,346", Nib::new(2.2, 0.1, 0.4), colors.skin_line);
    pen.ink("204,80 210,150 222,206", Nib::new(2.2, 0.1, 0.1), colors.skin_line);
    pen.ink("164,206 128,280 70,356", Nib::tapered(1.8), colors.skin_deep);
    pen.ink("20,366 44,374 66,366", Nib::tapered(1.8), colors.skin_deep);

    let line = colors.coat_line;
    // Coat, then jacket, then blouse collar: each lies inside the one before.
    let coat = pen.fill("226,200 276,262 330,292 400,322 470,360 516,430 540,540 556,760 60,760 40,560 100,420 180,320", colors.coat);
    let far = pen.fill("-34,350 -60,372 -120,396 -186,424 -226,480 -250,570 -266,760 60,760 40,560 20,440", colors.coat);
    // Low sun from the left, blue sky from the right: the cloth turns from one into the other.
    let warm = pen.gradient(v2(200.0, 330.0), v2(480.0, 420.0), rgb(0xfde2b4), rgb(0xd8b0a4));
    pen.canvas.fill(&coat, warm, 0.9);
    let warm = pen.gradient(v2(-230.0, 430.0), v2(0.0, 480.0), rgb(0xffe8bc), rgb(0xe0b8a4));
    pen.canvas.fill(&far, warm, 0.9);
    shade(pen, "392,300 420,350 408,420 436,500 424,600 450,760 620,760 620,300", colors.coat_shade, colors.skin_edge, &coat);
    soft(pen, "470,360 540,440 570,760 500,760 500,560 480,460", 12.0, rgb(0x8f7fb4), 0.75, &coat);
    // The storm flap over the chest, with the folds that hang from the shoulder.
    shade(pen, "214,424! 262,452 316,474 372,476 414,452! 420,500 372,506 312,500 262,486 206,470!", colors.coat_shade, colors.skin_edge, &coat);
    soft(pen, "240,380 292,410 330,460 300,470 256,440 224,410", 7.0, colors.coat_shade, 0.75, &coat);
    soft(pen, "336,350 384,390 398,450 372,470 356,420 322,380", 6.0, colors.coat_shade, 0.7, &coat);
    pen.fill_inside("256,392 286,418 312,464! 282,446 248,420!", colors.coat_shade, &coat);
    pen.fill_inside("352,372 380,404 390,456! 366,424 334,392!", colors.coat_shade, &coat);
    pen.fill_inside("236,520 270,560 290,640! 256,600 220,560!", colors.coat_shade, &coat);
    pen.fill_inside("456,470 480,540 484,640! 462,580 446,520!", colors.coat_deep, &coat);
    pen.ink("226,414 262,452 316,474 372,476 414,452", Nib::new(2.0, 0.2, 0.2), line);
    stitches(pen, "232,406 266,440 318,462 370,464 408,442", colors.coat_deep);
    pen.fill_inside("-60,430 -84,500 -80,590 -60,760 60,760 40,560 -10,420", colors.coat_shade, &far);
    pen.fill_inside("-186,440 -176,500 -196,580! -200,520!", colors.coat_shade, &far);
    pen.ink("276,262 330,292 400,322 470,360 516,430 540,540 556,760", Nib::new(2.5, 0.1, 0.0), line);
    pen.ink("-60,372 -120,396 -186,424 -226,480 -250,570 -266,760", Nib::new(2.5, 0.1, 0.0), line);
    pen.ink("436,356 414,420 420,500 412,600", Nib::new(2.0, 0.1, 0.4), line);
    stitches(pen, "424,374 403,428 409,500", colors.coat_deep);
    pen.ink("-172,424 -158,480 -166,560", Nib::new(1.8, 0.1, 0.5), line);
    let folds = ["262,372 294,408 314,456", "346,352 378,398 392,450", "452,420 470,480 466,560", "486,410 502,470 498,540", "-120,430 -132,490 -124,560", "-206,470 -214,530 -204,600"];
    ink_all(pen, &folds, Nib::tapered(1.8), colors.coat_deep);
    let strap = pen.fill("292,276! 340,292 402,318 462,350 470,366 452,376! 392,350 330,324 284,306! 280,290", colors.coat);
    pen.fill_inside("280,300 340,318 400,344 452,370 480,372 470,340 440,350 380,322 300,292", colors.coat_shade, &strap);
    pen.ink("292,276! 340,292 402,318 462,350 470,366 452,376! 392,350 330,324 284,306! 280,290 292,276", Nib::even(1.9), line);
    stitches(pen, "300,288 340,300 400,325 456,354", colors.coat_deep);
    pen.fill("298,290 305,285 313,289 314,298 306,303 299,298", colors.coat_deep);
    pen.ink("301,294 304,289 309,288", Nib::tapered(1.6), colors.rim);

    let suit = pen.fill("230,240! 240,290 214,356 160,430 100,560! -20,560 -70,440 -62,384 -34,350! 30,440 120,380 200,290", colors.blouse);
    pen.fill_inside("240,240 200,340 130,420 80,560 260,560", colors.blouse_shade, &suit);
    pen.fill_inside("-40,400 -20,470 10,560 60,560 40,450", colors.blouse_shade, &suit);
    pen.ink("70,428 88,470 84,560", Nib::new(2.0, 0.1, 0.0), rgb(0x241c34));
    pen.ink("-38,410 -14,470 10,540", Nib::new(2.0, 0.1, 0.0), rgb(0x241c34));

    let white = rgb(0xfff4ea);
    let gray = rgb(0xc4a5b8);
    let gap = pen.fill("18,356! 60,400 74,440 60,520 20,520 -10,440 -8,370!", colors.skin_shade);
    pen.fill_inside("30,400 74,420 80,540 20,540", colors.skin_deep, &gap);
    let blouse = pen.fill("36,452! 74,430 90,560 10,560!", white);
    pen.fill_inside("52,440 100,420 100,570 60,570", gray, &blouse);
    let collar = pen.fill("212,196! 230,236 208,300 150,368 96,416 70,462! 46,440 40,410! 92,364 150,300 188,246!", white);
    pen.fill_inside("212,196 214,250 180,310 110,374 60,424 56,470 240,400 250,200", gray, &collar);
    pen.ink("212,196! 230,236 208,300 150,368 96,416 70,462! 46,440 40,410! 92,364 150,300 188,246! 212,196", Nib::even(1.9), line);
    let collar = pen.fill("14,336! -14,346 -40,372 -50,420! -20,446 26,452! 20,420 24,376!", white);
    pen.fill_inside("14,336 0,372 -2,410 10,456 40,456 40,330", gray, &collar);
    pen.ink("14,336! -14,346 -40,372 -50,420! -20,446 26,452! 20,420 24,376! 14,336", Nib::even(1.9), line);

    let lapel = pen.fill("222,186! 258,196 290,240 288,300 262,352! 226,372 236,398! 196,450 160,540! 122,540 150,440 210,356 240,290 238,236!", colors.coat);
    pen.fill_inside("222,186 262,230 262,300 224,370 170,440 140,540 110,540 230,300", colors.coat_shade, &lapel);
    pen.ink("222,186! 258,196 290,240 288,300 262,352! 226,372 236,398! 196,450 160,540", Nib::new(2.3, 0.0, 0.1), line);
    pen.ink("238,236 240,290 210,356 150,440 122,540", Nib::new(2.0, 0.1, 0.1), line);
    soft(pen, "250,200 280,250 276,300 250,340 244,300 254,250", 5.0, colors.coat, 0.6, &lapel);
    stitches(pen, "258,206 280,246 278,298 254,344", colors.coat_deep);
    stitches(pen, "226,398 188,450 152,536", colors.coat_deep);
    let lapel = pen.fill("-30,346! -66,352 -100,384 -108,424! -78,440 -92,462! -80,510 -60,560! -30,560 -56,470 -62,400!", colors.coat);
    pen.fill_inside("-30,346 -50,390 -44,470 -20,560 -46,560 -72,480 -76,400", colors.coat_shade, &lapel);
    pen.ink("-30,346! -66,352 -100,384 -108,424! -78,440 -92,462! -80,510 -60,560", Nib::new(2.3, 0.0, 0.1), line);
    pen.ink("-32,350 -62,400 -56,470 -30,560", Nib::new(2.0, 0.1, 0.1), line);
    stitches(pen, "-40,356 -66,362 -92,388 -98,418", colors.coat_deep);
}

fn shine(p: V2) -> f32 {
    // A ring around the skull.
    let ring = ((p.x - 90.0) / 190.0).powi(2) + ((p.y + 40.0) / 215.0).powi(2);
    (1.0 - ((ring - 1.0) / 0.17).powi(2)).max(0.0) * smoothstep(-40.0, -130.0, p.y)
}

fn look<'a>(colors: &Colors, shine: &'a dyn Fn(V2) -> f32, seed: i32) -> HairLook<'a> {
    HairLook { tone: colors.hair, gloss: Gloss::Ring, light: v2(-0.86, -0.5), shine, strands: 0.12, line_width: 1.35, shade: 0.5, seed }
}

fn draw_ponytail(pen: &mut Pen, colors: &Colors, wind: &Wind) {
    let guides: [Guide; 12] = [
        (6.0, "288,-168 330,-240 420,-270 520,-230 620,-226 760,-280", 1, 1.0),
        (22.0, "288,-168 340,-226 430,-236 530,-184 640,-166 770,-206", 3, 1.5),
        (30.0, "286,-150 330,-96 380,-6 430,90 500,176 590,236", 4, 1.6),
        (5.0, "288,-150 326,-70 356,30 380,120 430,220 500,300", 1, 1.0),
        (38.0, "290,-146 352,-116 420,-40 490,56 580,136 700,170", 4, 1.6),
        (7.0, "288,-152 370,-130 450,-30 530,80 640,140 790,150", 1, 1.0),
        (42.0, "290,-152 360,-154 444,-96 530,2 634,62 770,70", 4, 1.6),
        (9.0, "288,-158 390,-170 480,-100 580,-10 700,20 850,-20", 2, 1.6),
        (38.0, "286,-162 350,-200 446,-176 540,-98 650,-48 790,-70", 4, 1.6),
        (12.0, "288,-164 380,-214 480,-180 580,-100 690,-84 840,-130", 2, 1.8),
        (5.0, "288,-166 360,-250 470,-240 570,-160 690,-150 830,-200", 1, 1.0),
        (8.0, "286,-148 344,-90 400,10 452,120 540,220 640,262", 2, 1.6),
    ];
    draw_locks(pen, &grown(&guides, 0.5, 0.42, wind, 40), &look(colors, &shine, 2));
}

fn draw_front_hair(pen: &mut Pen, colors: &Colors, wind: &Wind) {
    // Hair pulled back over the skull to the band.
    const CAP: &str = "-60,-262 -44,-312 20,-348 108,-358 200,-336 268,-280 302,-204 298,-134 272,-64 250,0 232,30 226,-10 202,-44 178,-70 160,-120 142,-190 110,-250 20,-262";
    pen.fill(CAP, colors.hair.root);
    let back = [
        (11.0, "216,66 236,24 258,-44 290,-146"),
        (15.0, "228,14 244,-40 266,-100 292,-152"),
        (17.0, "214,-44 238,-86 264,-134 292,-156"),
        (18.0, "192,-72 220,-116 254,-148 294,-160"),
        (20.0, "178,-120 212,-160 252,-172 294,-163"),
        (22.0, "162,-176 200,-210 250,-202 296,-166"),
        (24.0, "134,-226 184,-256 246,-232 298,-170"),
        (28.0, "110,-290 170,-300 240,-264 298,-174"),
        (24.0, "104,-334 176,-322 244,-280 299,-180"),
    ];
    let locks: Vec<Lock> = back.iter().map(|(width, spine)| Lock::new(*width, 0.1, 0.4, spine).lifted(0.35)).collect();
    draw_locks(pen, &locks, &look(colors, &shine, 5));
    pen.ink("-60,-262 -44,-312 20,-348 108,-358 200,-336 268,-280 302,-204 298,-134 272,-64 250,0 218,66", Nib::new(2.3, 0.2, 0.2), colors.hair.line);
    pen.fill("284,-186! 300,-190 310,-160 304,-128 290,-122! 282,-150", rgb(0x3b2a3c));
    pen.ink("284,-186! 300,-190 310,-160 304,-128 290,-122!", Nib::even(2.0), colors.hair.line);

    let fringe: [Guide; 14] = [
        (15.0, "118,-324 168,-256 180,-172 168,-92 150,-16 146,56", 3, 1.3),
        (13.0, "117,-326 154,-262 162,-184 146,-104 122,-40 104,2", 3, 1.4),
        (12.0, "116,-318 166,-262 188,-180 184,-84 176,10 188,104 226,180", 1, 1.4),
        (7.0, "120,-320 176,-270 200,-190 200,-90 206,0 230,90 280,160", 1, 1.0),
        (22.0, "98,-338 20,-330 -74,-280 -138,-196 -176,-100 -200,-10 -208,56", 3, 1.2),
        (27.0, "100,-338 40,-318 -42,-270 -114,-198 -156,-130 -182,-78", 3, 1.4),
        (30.0, "102,-336 50,-304 -18,-248 -84,-170 -130,-90 -160,-36", 3, 1.5),
        (8.0, "104,-336 60,-292 0,-230 -60,-150 -96,-70 -108,-10", 2, 1.5),
        (30.0, "106,-334 76,-288 20,-226 -40,-156 -92,-92 -130,-56", 3, 1.6),
        (28.0, "110,-332 102,-276 64,-208 14,-142 -30,-92 -64,-56", 3, 1.6),
        (6.0, "110,-333 96,-270 60,-190 20,-120 -10,-70 -24,-24", 1, 1.0),
        (18.0, "112,-332 124,-280 116,-212 86,-146 46,-96 14,-66", 3, 1.7),
        (12.0, "114,-332 146,-280 158,-210 146,-146 116,-92", 2, 1.5),
        (4.0, "116,-334 156,-280 170,-200 160,-120 140,-60", 1, 1.0),
    ];
    draw_locks(pen, &grown(&fringe, 0.5, 0.38, wind, 300), &look(colors, &shine, 9));

    let courses = [
        "40,-340 110,-368 200,-360 280,-316 340,-282",
        "120,-350 200,-350 280,-296 330,-232 396,-214",
        "-110,-210 -160,-160 -178,-100 -172,-40 -150,10",
        "200,20 224,80 262,140 320,180 390,190",
        "210,50 230,110 280,180 350,226",
        "10,-346 60,-372 130,-378 210,-370 270,-346",
    ];
    strays(pen, &courses, 1.0, colors.hair.tip.lerp(colors.hair.strand, 0.4), wind, 700);
}
