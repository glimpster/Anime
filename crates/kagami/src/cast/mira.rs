//! Mira Falkenberg, public prosecutor, seen from her left front. Units: the origin lies between the eyes, the chin at y = 266.

use super::eye::{self, EyeShape, EyeTone};
use genga::canvas::Canvas;
use genga::hair::{HairLook, HairTone, Lock, Wind, draw_locks, on_new_cel};
use genga::math::{V2, V3, rgb, smoothstep, v2};
use genga::pen::Pen;
use genga::raster::{Mask, Nib};

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// 0 is closed, 1 is the normal gaze.
    pub open: f32,
    pub gaze: V2,
    /// 0 is closed, 1 is an open vowel.
    pub mouth: f32,
    pub wind: Wind,
}

impl Default for Pose {
    fn default() -> Pose {
        Pose { open: 1.0, gaze: v2(0.0, 0.0), mouth: 0.0, wind: Wind::STILL }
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
        skin: rgb(0xffe2cd),
        skin_shade: rgb(0xdba3a4),
        skin_deep: rgb(0xb57688),
        skin_edge: rgb(0xf39a72),
        skin_line: rgb(0x8a434c),
        blush: rgb(0xf58f7c),
        lip: rgb(0xd97a78),
        coat: rgb(0xf2d8b2),
        coat_shade: rgb(0xb58f93),
        coat_deep: rgb(0x8a6679),
        coat_line: rgb(0x65404c),
        blouse: rgb(0x5c5470),
        blouse_shade: rgb(0x3b3450),
        rim: rgb(0xffe6a8),
        hair: HairTone {
            root: rgb(0xb07a48),
            tip: rgb(0xe3ad65),
            shade: rgb(0x96684c),
            strand: rgb(0x9c6a48),
            shine: rgb(0xffe0a0),
            line: rgb(0x5e3338),
        },
        eye: EyeTone {
            ball: rgb(0xfff6ee),
            ball_shade: rgb(0xc8a9b8),
            iris_top: rgb(0x173c3a),
            iris: rgb(0x2f8064),
            iris_low: rgb(0x9fd98a),
            ring: rgb(0x14302f),
            pupil: rgb(0x0c1a1e),
            glint: rgb(0xffffff),
            glow: rgb(0xf5e59a),
            lash: rgb(0x3a1f26),
            lash_soft: rgb(0x9a5548),
            crease: rgb(0xa3585a),
        },
    }
}

const NEAR_EYE: EyeShape = EyeShape {
    upper: "28,14 34,-1 52,-19 78,-25 104,-17 122,3",
    upper_closed: "30,16 42,24 62,30 86,30 108,24 124,10",
    lower: "28,14 40,21 60,27 84,28 106,20 122,3",
    lower_closed: "30,16 42,25 62,31 86,31 108,25 124,10",
    crease: "34,-20 54,-35 84,-39 112,-29 130,-9",
    crease_closed: "40,2 62,6 90,6 114,0 132,-8",
    iris: v2(70.0, -1.0),
    iris_size: v2(25.0, 31.0),
    lash: [2.0, 7.0, 8.0],
    wing: v2(15.0, -7.0),
    spikes: &[(0.70, v2(13.0, -14.0)), (0.84, v2(20.0, -13.0))],
    glint: v2(-0.36, -0.30),
    glint_size: v2(0.27, 0.25),
};

const FAR_EYE: EyeShape = EyeShape {
    upper: "-42,14 -46,-2 -60,-19 -79,-23 -96,-14 -107,4",
    upper_closed: "-42,16 -52,24 -66,29 -82,29 -96,23 -106,10",
    lower: "-42,14 -51,21 -65,27 -81,27 -96,19 -107,4",
    lower_closed: "-42,16 -52,25 -66,30 -82,30 -96,24 -106,10",
    crease: "-46,-20 -60,-33 -81,-36 -101,-26 -113,-8",
    crease_closed: "-50,2 -66,6 -84,5 -100,0 -112,-8",
    iris: v2(-79.0, -1.0),
    iris_size: v2(18.5, 30.5),
    lash: [2.0, 6.5, 7.0],
    wing: v2(-9.0, -6.0),
    spikes: &[(0.72, v2(-8.0, -13.0)), (0.86, v2(-12.0, -11.0))],
    glint: v2(-0.36, -0.30),
    glint_size: v2(0.27, 0.25),
};

const FACE: &str = "-60,-250 -112,-190 -132,-125 -138,-80 -131,-36 -128,-10 -134,28 -134,68 -124,116 -104,164 -74,214 -44,248 -20,262 6,262 40,246 92,210 140,166 176,112 200,56 214,0 230,-120 180,-250";
const FACE_LINE: &str = "-132,-125 -138,-80 -131,-36 -128,-10 -134,28 -134,68 -124,116 -104,164 -74,214 -44,248 -20,262 6,262 40,246 92,210 140,166 176,112 194,68";

pub fn draw(pen: &mut Pen, pose: &Pose) {
    let colors = evening();
    let wind = pose.wind;

    let mut back = on_new_cel(pen, |pen| draw_ponytail(pen, &colors, &wind));
    light_hair(&mut back, pen, &colors);
    pen.canvas.over(&back, 1.0);
    draw_body(pen, &colors);
    let face = draw_face(pen, &colors, pose);
    let mut front = on_new_cel(pen, |pen| draw_front_hair(pen, &colors, &wind));
    let unit = pen.unit();
    light_hair(&mut front, pen, &colors);
    let shadow = front.alpha().shifted(v2(7.0, 13.0) * unit).inside(&face);
    pen.canvas.multiply(&shadow, V3::splat(1.0).lerp(rgb(0xd08a90), 0.9), 0.8);
    pen.canvas.over(&front, 1.0);
}

/// The sun behind her: warm on the left, cool on the right, with a bright edge.
fn light_hair(cel: &mut Canvas, pen: &Pen, colors: &Colors) {
    let unit = pen.unit();
    let paint = pen.gradient(v2(-60.0, -200.0), v2(420.0, 60.0), rgb(0xfffaf0), rgb(0xe2c6d0));
    cel.tint(paint);
    let rim = cel.rim(v2(-3.4, -3.0) * unit).softened(0.7 * unit);
    cel.paint_over(&rim, colors.rim, 0.85);
}

/// Cuts a shadow out of a painted area. Its border glows in a warm, saturated tone, as thin skin does.
fn shade(pen: &mut Pen, specification: &str, color: V3, edge: V3, area: &Mask) -> Mask {
    let unit = pen.unit();
    let mask = pen.mask(specification).inside(area);
    let border = mask.softened(2.6 * unit).inside(area);
    pen.canvas.fill(&border, edge, 0.75);
    pen.canvas.fill(&mask, color, 1.0);
    mask
}

fn draw_face(pen: &mut Pen, colors: &Colors, pose: &Pose) -> Mask {
    let unit = pen.unit();
    let ear = pen.fill("196,-14! 208,-36 228,-40 240,-20 238,12 228,42 216,68 200,80 192,60", colors.skin_shade);
    pen.fill_inside("204,-14 220,-26 232,-14 228,14 214,40 206,60 198,40", colors.skin_deep, &ear);
    pen.ink("200,-26 214,-40 230,-38 240,-18 238,12 228,42 216,68 200,80", Nib::new(2.4, 0.1, 0.3), colors.skin_line);
    pen.ink("208,-20 222,-28 232,-14 226,16", Nib::tapered(1.8), colors.skin_line);

    let skin = pen.fill(FACE, colors.skin);
    let warm = pen.gradient(v2(-140.0, 0.0), v2(200.0, 60.0), rgb(0xfff0da), rgb(0xfbcbb4));
    pen.canvas.fill(&skin, warm, 0.6);
    shade(
        pen,
        "250,-200 150,-190 158,-120 150,-60 160,-10 150,40 128,82 118,120 104,160 74,196 40,222 14,244 2,280 120,300 300,100",
        colors.skin_shade,
        colors.skin_edge,
        &skin,
    );

    let cheek = pen.mask_of(genga::raster::Path::ellipse(v2(72.0, 78.0), 40.0, 17.0)).softened(12.0 * unit).inside(&skin);
    pen.canvas.fill(&cheek, colors.blush, 0.34);
    let cheek = pen.mask_of(genga::raster::Path::ellipse(v2(-98.0, 76.0), 24.0, 15.0)).softened(11.0 * unit).inside(&skin);
    pen.canvas.fill(&cheek, colors.blush, 0.34);
    for i in 0..4 {
        let x = 52.0 + i as f32 * 11.0;
        pen.ink_points(&[v2(x + 5.0, 66.0), v2(x - 4.0, 80.0)], Nib::tapered(1.5), colors.blush);
    }

    // Eye sockets and the side of the nose.
    let socket = pen.mask("20,-20 34,-42 80,-56 130,-40 140,-4 128,-20 88,-44 44,-34 26,4").softened(5.0 * unit).inside(&skin);
    pen.canvas.fill(&socket, colors.skin_shade, 0.5);
    let socket = pen.mask("-36,2 -44,-32 -70,-46 -104,-36 -122,-10 -108,-26 -80,-38 -50,-26").softened(5.0 * unit).inside(&skin);
    pen.canvas.fill(&socket, colors.skin_shade, 0.5);
    let bridge = pen.mask("2,-30! 4,10 -10,60 -16,100! -26,90 -24,50 -14,0").softened(4.0 * unit).inside(&skin);
    pen.canvas.fill(&bridge, colors.skin_shade, 0.38);
    shade(pen, "-20,76! -14,96 -9,109 -14,118 -26,122 -39,120! -28,113 -25,98", colors.skin_shade, colors.skin_edge, &skin);
    pen.ink("-56,90 -60,100 -57,109 -49,113", Nib::new(1.8, 0.6, 0.35), colors.skin_line);
    pen.ink("-39,120 -32,118 -25,121", Nib::tapered(2.4), colors.skin_line);
    pen.ink("-11,102 -8,110 -13,117", Nib::tapered(1.4), colors.skin_line);
    let gleam = pen.mask("-51,94 -47,91 -44,96 -48,100").softened(0.8 * unit);
    pen.canvas.fill(&gleam, rgb(0xfffdf6), 0.8);

    draw_mouth(pen, colors, pose.mouth);

    eye::draw(pen, &FAR_EYE, &colors.eye, pose.open, v2(pose.gaze.x * 0.75, pose.gaze.y));
    eye::draw(pen, &NEAR_EYE, &colors.eye, pose.open, pose.gaze);

    let brow = rgb(0x8d5c44);
    pen.fill("31,-48! 44,-56 64,-62 88,-65 114,-59 139,-42! 113,-54 88,-59 62,-55 34,-42!", brow);
    pen.fill("-45,-46! -60,-56 -82,-62 -102,-56 -120,-40! -101,-51 -82,-56 -62,-50 -47,-41!", brow);

    pen.ink(FACE_LINE, Nib::new(2.3, 0.12, 0.10), colors.skin_line);
    let covered = skin.shifted(v2(5.0, 1.0) * unit);
    let rim = pen.mask("-170,-260 -60,-260 -100,0 -80,150 -40,230 -60,290 -170,200").inside(&skin).outside(&covered);
    pen.canvas.fill(&rim.softened(0.8 * unit).inside(&skin), colors.rim, 0.9);
    skin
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
    pen.fill(&format!("-44,{:.1}! -32,{:.1} -16,{:.1}! -24,{:.1} -36,{:.1}", 187.0 + low, 185.0 + low, 187.0 + low, 191.0 + low, 191.0 + low), colors.skin_shade);
}

fn draw_body(pen: &mut Pen, colors: &Colors) {
    let neck = pen.fill("0,225 20,258 25,296 16,330 -34,366 40,470 220,420 240,280 214,190 204,90 100,160", colors.skin);
    shade(pen, "-10,215 14,254 58,276 92,306 108,350 92,400 80,470 260,470 260,60 100,140", colors.skin_shade, colors.skin_edge, &neck);
    pen.ink("19,256 25,296 18,326 2,346", Nib::new(2.2, 0.1, 0.4), colors.skin_line);
    pen.ink("204,80 210,150 222,206", Nib::new(2.2, 0.1, 0.1), colors.skin_line);
    pen.ink("164,206 128,280 70,356", Nib::tapered(1.8), colors.skin_deep);
    pen.ink("20,366 44,374 66,366", Nib::tapered(1.8), colors.skin_deep);

    let line = colors.coat_line;
    // Coat, then jacket, then blouse collar: each lies inside the one before.
    let coat = pen.fill("226,200 276,262 330,292 400,322 470,360 516,430 540,540 556,760 60,760 40,560 100,420 180,320", colors.coat);
    let far = pen.fill("-34,350 -60,372 -120,396 -186,424 -226,480 -250,570 -266,760 60,760 40,560 20,440", colors.coat);
    shade(pen, "392,300 420,350 408,420 436,500 424,600 450,760 620,760 620,300", colors.coat_shade, colors.skin_edge, &coat);
    pen.fill_inside("250,380 300,440 330,520 340,620! 312,540 270,470 222,420!", colors.coat_shade, &coat);
    pen.fill_inside("330,372 372,430 384,500! 352,450 306,400!", colors.coat_shade, &coat);
    pen.fill_inside("-60,430 -84,500 -80,590 -60,760 60,760 40,560 -10,420", colors.coat_shade, &far);
    pen.fill_inside("-186,440 -176,500 -196,580! -200,520!", colors.coat_shade, &far);
    pen.ink("276,262 330,292 400,322 470,360 516,430 540,540 556,760", Nib::new(2.5, 0.1, 0.0), line);
    pen.ink("-60,372 -120,396 -186,424 -226,480 -250,570 -266,760", Nib::new(2.5, 0.1, 0.0), line);
    pen.ink("436,356 414,420 420,500 412,600", Nib::new(2.0, 0.1, 0.4), line);
    pen.ink("424,372 402,430 408,500", Nib::new(1.2, 0.1, 0.5), colors.coat_deep);
    pen.ink("-172,424 -158,480 -166,560", Nib::new(1.8, 0.1, 0.5), line);
    for fold in ["262,372 300,420 326,486", "340,350 376,400 392,460", "452,420 470,480 466,560", "-120,430 -132,490 -124,560"] {
        pen.ink(fold, Nib::tapered(1.8), colors.coat_deep);
    }
    let strap = pen.fill("292,276! 340,292 402,318 462,350 470,366 452,376! 392,350 330,324 284,306! 280,290", colors.coat);
    pen.fill_inside("280,300 340,318 400,344 452,370 480,372 470,340 440,350 380,322 300,292", colors.coat_shade, &strap);
    pen.ink("292,276! 340,292 402,318 462,350 470,366 452,376! 392,350 330,324 284,306! 280,290 292,276", Nib::even(1.9), line);
    pen.fill("300,290 306,286 312,290 312,297 306,301 300,297", colors.coat_deep);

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
    pen.ink("262,212 280,246 278,298 256,340", Nib::new(1.1, 0.1, 0.1), colors.coat_deep);
    let lapel = pen.fill("-30,346! -66,352 -100,384 -108,424! -78,440 -92,462! -80,510 -60,560! -30,560 -56,470 -62,400!", colors.coat);
    pen.fill_inside("-30,346 -50,390 -44,470 -20,560 -46,560 -72,480 -76,400", colors.coat_shade, &lapel);
    pen.ink("-30,346! -66,352 -100,384 -108,424! -78,440 -92,462! -80,510 -60,560", Nib::new(2.3, 0.0, 0.1), line);
    pen.ink("-32,350 -62,400 -56,470 -30,560", Nib::new(2.0, 0.1, 0.1), line);
}

fn shine(p: V2) -> f32 {
    // A ring around the skull.
    let ring = ((p.x - 90.0) / 190.0).powi(2) + ((p.y + 40.0) / 215.0).powi(2);
    (1.0 - ((ring - 1.0) / 0.17).powi(2)).max(0.0) * smoothstep(-40.0, -130.0, p.y)
}

fn look<'a>(colors: &Colors, shine: &'a dyn Fn(V2) -> f32, seed: i32) -> HairLook<'a> {
    HairLook { tone: colors.hair, light: v2(-0.86, -0.5), shine, strands: 0.09, line_width: 1.8, shade: 0.55, seed }
}

/// A guide lock, the number of thinner locks on top of it, and how far those spread.
type Guide = (f32, &'static str, usize, f32);

fn grown(guides: &[Guide], root: f32, belly: f32, wind: &Wind, seed: i32) -> Vec<Lock> {
    let mut locks = Vec::new();
    for (i, (width, spine, count, spread)) in guides.iter().enumerate() {
        let seed = seed + i as i32 * 17;
        let lock = Lock::new(*width, root, belly, spine);
        locks.push(lock.clone().blown(wind, seed));
        locks.extend(lock.split(*count, *spread, seed).into_iter().enumerate().map(|(k, l)| l.lifted(0.5).blown(wind, seed + k as i32 % 3)));
    }
    locks
}

fn draw_ponytail(pen: &mut Pen, colors: &Colors, wind: &Wind) {
    let guides: [Guide; 6] = [
        (24.0, "288,-168 340,-226 430,-232 530,-176 640,-160 760,-196", 2, 1.8),
        (38.0, "286,-160 350,-196 440,-170 530,-90 640,-40 770,-60", 3, 1.7),
        (42.0, "290,-150 360,-150 440,-90 520,10 620,70 750,84", 3, 1.7),
        (36.0, "290,-144 350,-110 410,-30 470,70 560,150 670,190", 3, 1.7),
        (26.0, "286,-140 330,-86 366,10 400,110 460,200 540,262", 2, 1.8),
        (15.0, "288,-154 380,-176 480,-120 590,-10 700,26 830,-10", 2, 2.4),
    ];
    draw_locks(pen, &grown(&guides, 0.5, 0.42, wind, 40), &look(colors, &shine, 2));
}

fn draw_front_hair(pen: &mut Pen, colors: &Colors, wind: &Wind) {
    // Hair pulled back over the skull to the band.
    const CAP: &str = "-60,-262 -44,-312 20,-348 108,-358 200,-336 268,-280 302,-204 298,-134 272,-64 250,0 232,30 218,-10 212,-90 190,-190 110,-250 20,-262";
    pen.fill(CAP, colors.hair.root);
    let back = [
        (13.0, "214,60 236,20 258,-50 290,-146"),
        (20.0, "226,-10 246,-60 266,-110 292,-154"),
        (26.0, "214,-90 242,-134 264,-156 294,-160"),
        (28.0, "190,-160 226,-196 262,-190 296,-164"),
        (32.0, "150,-220 196,-250 252,-228 298,-168"),
        (32.0, "100,-250 160,-290 236,-262 298,-172"),
        (28.0, "50,-270 120,-322 216,-296 298,-178"),
    ];
    let locks: Vec<Lock> = back.iter().map(|(width, spine)| Lock::new(*width, 0.1, 0.35, spine).lifted(0.35)).collect();
    draw_locks(pen, &locks, &look(colors, &shine, 5));
    pen.ink("-60,-262 -44,-312 20,-348 108,-358 200,-336 268,-280 302,-204 298,-134 272,-64 250,0", Nib::new(2.3, 0.2, 0.2), colors.hair.line);
    pen.fill("284,-186! 300,-190 310,-160 304,-128 290,-122! 282,-150", rgb(0x3b2a3c));
    pen.ink("284,-186! 300,-190 310,-160 304,-128 290,-122!", Nib::even(2.0), colors.hair.line);

    let fringe: [Guide; 10] = [
        (30.0, "110,-338 176,-312 232,-250 258,-170 262,-90 246,-20", 2, 1.2),
        (28.0, "108,-334 156,-302 200,-240 222,-166 232,-90 228,-34", 2, 1.2),
        (11.0, "112,-332 162,-276 186,-190 188,-90 178,10 190,110 226,190", 1, 1.4),
        (30.0, "98,-338 40,-322 -40,-280 -106,-200 -142,-104 -170,-30", 2, 1.4),
        (32.0, "102,-336 46,-306 -20,-250 -82,-174 -122,-96 -156,-58", 2, 1.4),
        (32.0, "106,-334 74,-288 18,-226 -44,-168 -96,-124 -140,-112", 2, 1.5),
        (26.0, "110,-332 102,-276 64,-212 10,-160 -42,-122 -84,-104", 2, 1.5),
        (14.0, "110,-332 124,-280 116,-216 82,-160 36,-118 -6,-98", 2, 1.7),
        (7.0, "108,-336 66,-270 30,-196 10,-130 14,-70 32,-34", 1, 1.0),
        (6.0, "112,-334 150,-280 166,-210 160,-140 136,-86", 1, 1.0),
    ];
    draw_locks(pen, &grown(&fringe, 0.5, 0.45, wind, 300), &look(colors, &shine, 9));
}

pub fn over_sky(canvas: &mut Canvas) {
    canvas.adjust(|_, y, _| {
        let c = rgb(0x5a6fb0).lerp(rgb(0xf6b48a), smoothstep(0.0, 1080.0, y));
        [c.x, c.y, c.z, 1.0]
    });
}
