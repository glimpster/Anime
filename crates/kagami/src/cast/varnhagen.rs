//! Konrad Varnhagen, 81, from his left front. Units: the origin lies between the eyes, the chin at y = 306.

use genga::brush::{Hatching, hatch, ink_all, shade, soft, strays};
use genga::eye::{self, EyeShape, EyeTone, Glance};
use genga::canvas::Canvas;
use genga::hair::{Gloss, HairLook, HairTone, Lock, Wind, comb, draw_locks, on_new_cel};
use genga::math::{V2, V3, hash, rgb, smoothstep, v2};
use genga::pen::Pen;
use genga::raster::{Mask, Nib, Path, curve};

#[derive(Clone, Copy)]
pub struct Pose<'a> {
    /// 0 is closed, 1 is the normal gaze.
    pub open: f32,
    pub gaze: V2,
    /// 0 is closed, 1 is an open vowel.
    pub mouth: f32,
    /// What the character sees. It mirrors in the eyes.
    pub scene: Option<&'a Canvas>,
}

impl Default for Pose<'_> {
    fn default() -> Self {
        Pose { open: 1.0, gaze: v2(0.0, 0.0), mouth: 0.0, scene: None }
    }
}

pub struct Colors {
    skin: V3,
    skin_far: V3,
    skin_shade: V3,
    skin_deep: V3,
    skin_edge: V3,
    skin_line: V3,
    lip: V3,
    shirt: V3,
    shirt_shade: V3,
    suit: V3,
    suit_shade: V3,
    suit_light: V3,
    tie: V3,
    line: V3,
    hair: HairTone,
    eye: EyeTone,
}

pub fn firelight() -> Colors {
    Colors {
        skin: rgb(0xf6c496),
        skin_far: rgb(0xdc9a72),
        skin_shade: rgb(0x7c4644),
        skin_deep: rgb(0x47262f),
        skin_edge: rgb(0xd46a40),
        skin_line: rgb(0x2a1318),
        lip: rgb(0xa85c50),
        shirt: rgb(0xf4d6b4),
        shirt_shade: rgb(0x7a5458),
        suit: rgb(0x4a3236),
        suit_shade: rgb(0x20141c),
        suit_light: rgb(0x9a5a42),
        tie: rgb(0x5c1c22),
        line: rgb(0x150a10),
        hair: HairTone {
            root: rgb(0xc4a294),
            tip: rgb(0xeccfb2),
            shade: rgb(0x7a565c),
            strand: rgb(0x8a6664),
            shine: rgb(0xfff2da),
            line: rgb(0x452a30),
        },
        eye: EyeTone {
            ball: rgb(0xf0d8c0),
            ball_shade: rgb(0x8a625e),
            iris_top: rgb(0x33505c),
            iris: rgb(0x7fa9b4),
            iris_low: rgb(0xd2e4e0),
            ring: rgb(0x22323a),
            pupil: rgb(0x0c0a0e),
            glint: rgb(0xfff0d8),
            glow: rgb(0xffc488),
            lash: rgb(0x26141a),
            lash_soft: rgb(0x6a3e3c),
            crease: rgb(0x4e282c),
        },
    }
}

const NEAR_EYE: EyeShape = EyeShape {
    upper: "33,13 44,3 62,-5 84,-6 104,0 120,11",
    upper_closed: "33,14 46,17 64,20 86,20 104,17 120,12",
    lower: "33,13 46,17 64,20 84,20 104,17 120,11",
    lower_closed: "33,14 46,18 64,21 86,21 104,18 120,12",
    crease: "32,-2 48,-12 72,-17 100,-11 126,4",
    crease_closed: "34,4 50,2 74,0 100,3 124,8",
    iris: v2(72.0, 5.0),
    iris_size: v2(14.5, 15.5),
    lash: [1.0, 3.4, 3.6],
    wing: v2(5.0, 2.0),
    lower_line: [0.4, 1.0],
    pupil: 0.45,
    spikes: &[],
    glint: v2(-0.30, -0.18),
    glint_size: v2(0.24, 0.22),
};

const FAR_EYE: EyeShape = EyeShape {
    upper: "-46,13 -54,4 -66,-4 -82,-5 -95,1 -105,10",
    upper_closed: "-46,14 -56,17 -68,20 -82,20 -95,16 -105,11",
    lower: "-46,13 -56,17 -68,19 -82,19 -95,15 -105,10",
    lower_closed: "-46,14 -56,18 -68,21 -82,21 -95,17 -105,11",
    crease: "-44,-3 -56,-12 -76,-16 -96,-9 -109,3",
    crease_closed: "-46,4 -58,2 -76,0 -95,3 -108,7",
    iris: v2(-80.0, 5.0),
    iris_size: v2(11.5, 15.0),
    lash: [1.0, 3.2, 3.4],
    wing: v2(-3.0, 1.0),
    lower_line: [0.4, 1.0],
    pupil: 0.45,
    spikes: &[],
    glint: v2(-0.30, -0.18),
    glint_size: v2(0.26, 0.22),
};

const FACE: &str = "-60,-240 -98,-204 -116,-150 -128,-96 -135,-54 -122,-18 -121,0 -131,28 -128,62 -112,106 -107,150 -101,196 -88,238 -72,272 -50,296 -22,308 16,308 44,295 66,272 98,254 140,218 172,162 188,100 200,20 226,-120 180,-260";
const FACE_LINE: &str = "-106,-180 -117,-146 -128,-96 -135,-54 -122,-18 -121,0 -131,28 -128,62 -112,106 -107,150 -101,196 -88,238 -72,272 -50,296 -22,308 16,308 44,295 66,272 98,254 140,218 172,162 186,108";
const SHADOW: &str = "120,-300 84,-190 62,-120 52,-64! 24,-42 30,-20! 26,8 34,24 58,36! 92,44 112,58 100,92! 82,112 78,150 60,170! 38,176 40,212 28,236! 34,262 24,290 12,330 220,330 300,-300";

pub fn draw(pen: &mut Pen, colors: &Colors, pose: &Pose) {
    draw_body(pen, colors);
    let skin = draw_face(pen, colors, pose);
    let hair = on_new_cel(pen, |pen| draw_hair(pen, colors));
    let unit = pen.unit();
    let shadow = hair.cast(v2(3.0, 6.0) * unit).softened(2.0 * unit).inside(&skin);
    pen.canvas.multiply(&shadow, rgb(0xb08078), 0.7);
    pen.canvas.over(&hair, 1.0);
}

fn draw_face(pen: &mut Pen, colors: &Colors, pose: &Pose) -> Mask {
    let line = colors.skin_line;
    let skin = pen.fill(FACE, colors.skin);
    let paint = pen.gradient(v2(-130.0, 60.0), v2(90.0, 20.0), colors.skin, colors.skin_far);
    pen.canvas.fill(&skin, paint, 1.0);

    // The skull shows through: hollow temples, sunken cheeks, bags under the eyes.
    soft(pen, "-126,84 -104,74 -84,110 -78,160 -96,200 -130,170", 8.0, colors.skin_edge, 0.55, &skin);
    soft(pen, "-126,-130 -100,-120 -96,-80 -112,-56 -140,-70", 8.0, colors.skin_edge, 0.40, &skin);
    soft(pen, "-40,-30 -70,-34 -104,-22 -118,0 -108,12 -92,-8 -66,-14 -46,4", 3.0, colors.skin_shade, 0.55, &skin);
    soft(pen, "-44,24 -62,38 -86,40 -106,24 -86,30 -62,30", 3.0, colors.skin_edge, 0.8, &skin);

    draw_ear(pen, colors);
    let shadow = shade(pen, SHADOW, colors.skin_shade, colors.skin_edge, &skin);
    soft(pen, "170,-260 120,-60 150,40 130,130 96,210 60,320 280,330 320,-260", 20.0, colors.skin_deep, 0.85, &skin);
    soft(pen, "22,-40 60,-34 110,-26 134,-4 124,14 100,-8 70,-14 44,-8 30,10", 3.0, colors.skin_deep, 0.75, &skin);
    soft(pen, "34,26 60,42 92,42 118,24 124,40 92,60 56,54", 4.0, colors.skin_deep, 0.55, &skin);
    soft(pen, "84,96 112,86 116,140 96,190 74,200 78,150", 8.0, colors.skin_deep, 0.7, &skin);

    draw_nose(pen, colors, &skin);
    draw_mouth(pen, colors, pose, &skin);

    let hatching = Hatching { color: line, width: 1.1, spacing: 5.0, angle: 2.2, length: 24.0, opacity: 0.55, seed: 3 };
    hatch(pen, "62,40 96,48 116,62 104,96 86,118 82,150 110,130 130,80 120,44", hatching, &shadow);
    hatch(pen, "40,180 44,214 32,240 36,264 28,296 60,276 70,230 62,180", Hatching { seed: 5, ..hatching }, &shadow);
    hatch(pen, "66,-120 56,-66 84,-60 110,-90 100,-150", Hatching { seed: 6, ..hatching }, &shadow);
    hatch(pen, "-124,92 -106,86 -92,120 -90,160 -104,170", Hatching { seed: 8, opacity: 0.35, length: 18.0, ..hatching }, &skin);

    let mut near = colors.eye;
    near.ball = near.ball.lerp(near.ball_shade, 0.35);
    eye::draw(pen, &FAR_EYE, &colors.eye, Glance { open: pose.open, gaze: v2(pose.gaze.x * 0.75, pose.gaze.y), scene: pose.scene, side: 1.0, squint: 0.0 });
    eye::draw(pen, &NEAR_EYE, &near, Glance { open: pose.open, gaze: pose.gaze, scene: pose.scene, side: 1.0, squint: 0.0 });
    // Loose skin that hangs over the outer corner of the eye.
    pen.ink("78,-20 104,-13 122,2 130,16", Nib::new(2.4, 0.4, 0.3), line);
    pen.ink("-84,-19 -100,-10 -110,4", Nib::new(2.0, 0.4, 0.3), line);

    draw_wrinkles(pen, colors);
    draw_brows(pen, colors);
    pen.ink(FACE_LINE, Nib::new(2.4, 0.2, 0.10), line);
    skin
}

fn draw_wrinkles(pen: &mut Pen, colors: &Colors) {
    let line = colors.skin_line;
    let light = colors.skin_line.lerp(colors.skin_shade, 0.35);
    let deep = [
        "-102,-132 -60,-146 -10,-142 50,-140 106,-122",
        "-108,-108 -64,-121 -14,-116 46,-116 116,-96",
        "-20,-52 -15,-34 -20,-16",
        "0,-54 6,-34 2,-14",
        "36,24 54,36 80,40 108,30",
        "-48,24 -64,34 -84,36 -102,26",
        "2,112 22,136 36,172 36,212",
        "-84,128 -96,156 -98,190",
        "30,214 38,238 34,264",
        "-60,240 -36,232 -8,240",
    ];
    ink_all(pen, &deep, Nib::tapered(2.0), line);
    let fine = [
        "-84,-160 -40,-168 20,-164",
        "-96,-84 -54,-94 -10,-90",
        "30,-92 74,-90 118,-74",
        "12,-40 16,-28 14,-18",
        "-30,-44 -28,-34 -31,-24",
        "126,6 144,-2 160,-4",
        "126,13 148,15 164,20",
        "122,20 140,32 154,44",
        "44,38 62,50 90,52 112,42",
        "52,52 72,62 96,60",
        "-54,40 -72,46 -92,42",
        "-110,14 -120,12 -126,8",
        "-110,20 -120,24 -127,30",
        "60,86 78,116 80,152",
        "98,84 116,124 108,172",
        "20,150 30,176 30,200",
        "46,190 54,220 48,250",
        "-106,200 -98,216 -94,232",
        "120,170 104,206 80,236",
        "146,120 138,160 116,196",
        "128,-6 146,-20 160,-32",
        "124,26 138,42 146,62",
        "-112,2 -122,-4 -130,-12",
        "58,-24 82,-30 108,-24",
        "48,-6 70,-12 96,-9",
        "-52,-10 -72,-14 -92,-9",
        "20,34 34,58 40,84",
        "8,50 18,70 22,94",
        "-26,-66 -10,-72 10,-68",
        "-70,262 -50,252 -30,254",
        "0,262 18,256 34,262",
    ];
    ink_all(pen, &fine, Nib::tapered(1.35), light);
    for i in 0..7 {
        let x = -66.0 + i as f32 * 11.0 + hash(i, 1, 2) * 4.0;
        pen.ink_points(&[v2(x + 1.5, 176.0 + hash(i, 2, 2) * 4.0), v2(x, 188.0 + hash(i, 3, 2) * 3.0)], Nib::tapered(1.1), light);
        pen.ink_points(&[v2(x + 5.0, 212.0), v2(x + 5.5, 219.0 + hash(i, 4, 2) * 4.0)], Nib::tapered(1.0), light);
    }
    for (x, y, r) in [(70.0, -176.0, 7.0), (98.0, -150.0, 5.0), (44.0, -186.0, 4.0), (150.0, 60.0, 6.0), (-70.0, -176.0, 4.5), (132.0, 88.0, 4.0)] {
        let spot = pen.mask_of(Path::ellipse(v2(x, y), r, r * 0.8)).softened(1.4 * pen.unit());
        pen.canvas.multiply(&spot, rgb(0xb87a62), 0.55);
    }
}

fn draw_brows(pen: &mut Pen, colors: &Colors) {
    let hairs = |pen: &mut Pen, from: V2, middle: V2, to: V2, size: f32, seed: i32| {
        for i in 0..64 {
            let random = |k: i32| hash(i, k, seed);
            let t = i as f32 / 63.0;
            let base = from.lerp(middle, t).lerp(middle.lerp(to, t), t) + v2(0.0, (random(1) - 0.5) * 9.0);
            let lean = (to - from).normalized();
            let up = 1.0 - t * 0.9;
            let tip = base + lean * (size * (0.5 + 0.7 * random(2))) + v2(0.0, -size * up * (0.35 + 0.6 * random(3)) + size * 0.3 * t);
            let bow = base.lerp(tip, 0.5) + v2(0.0, -2.0);
            let color = match (random(4) * 3.0) as i32 {
                0 => colors.hair.line,
                1 => colors.hair.tip,
                _ => colors.hair.shine,
            };
            pen.ink_points(&genga::raster::smooth_curve(&[base, bow, tip]), Nib::new(2.1, 0.1, 0.8), color);
        }
    };
    hairs(pen, v2(16.0, -20.0), v2(70.0, -56.0), v2(138.0, -22.0), 22.0, 21);
    hairs(pen, v2(-32.0, -20.0), v2(-78.0, -52.0), v2(-122.0, -22.0), 17.0, 22);
}

fn draw_ear(pen: &mut Pen, colors: &Colors) {
    let line = colors.skin_line;
    let ear = pen.fill("184,-14! 198,-46 222,-54 240,-32 240,8 230,48 222,84 208,112 192,116 184,80", colors.skin_shade);
    pen.fill_inside("196,-16 212,-34 230,-24 228,14 214,50 208,84 196,66", colors.skin_deep, &ear);
    pen.ink("186,-28 202,-48 224,-54 240,-32 240,8 230,48 222,84 208,112 192,116", Nib::new(2.4, 0.1, 0.3), line);
    ink_all(pen, &["198,-24 214,-38 230,-26 228,10", "202,4 212,30 204,56", "206,70 214,88 206,104"], Nib::tapered(1.6), line);
}

fn draw_nose(pen: &mut Pen, colors: &Colors, skin: &Mask) {
    let line = colors.skin_line;
    shade(
        pen,
        "2,-40! -10,-8 -20,24 -34,56 -46,92 -56,120 -52,136 -40,142 -20,144 -2,138 8,122 4,100 0,64 12,24 28,2!",
        colors.skin_shade,
        colors.skin_edge,
        skin,
    );
    soft(pen, "2,-14 -6,40 -14,90 -8,116 8,100 12,40 22,4", 5.0, colors.skin_deep, 0.7, skin);
    pen.ink("-27,-14 -33,12 -46,40 -60,66 -71,98 -77,122 -72,136 -60,140 -50,137", Nib::new(2.4, 0.5, 0.2), line);
    pen.ink("-52,139 -42,133 -30,139", Nib::tapered(3.4), line);
    pen.ink("-12,102 0,112 3,126 -4,138 -16,142", Nib::tapered(2.4), line);
    pen.ink("-6,96 6,104 12,118", Nib::tapered(1.5), line);
    let gleam = pen.mask("-70,104 -65,98 -61,108 -66,118").softened(1.2 * pen.unit());
    pen.canvas.fill(&gleam, rgb(0xffe8c4), 0.75);
}

fn draw_mouth(pen: &mut Pen, colors: &Colors, pose: &Pose, skin: &Mask) {
    let line = colors.skin_line;
    let drop = |y: f32| y + pose.mouth * 22.0;
    if pose.mouth > 0.02 {
        let inside = pen.fill(
            &format!("-78,206! -56,199 -36,202 -12,199 20,208! 4,{:.1} -30,{:.1} -62,{:.1}", drop(207.0), drop(212.0), drop(207.0)),
            colors.skin_deep * 0.45,
        );
        pen.fill_inside("-66,196 -34,202 8,198 4,206 -34,209 -64,205", rgb(0xd8b48c), &inside);
        pen.ink(&format!("-78,206 -62,{:.1} -30,{:.1} 4,{:.1} 20,208", drop(207.0), drop(212.0), drop(207.0)), Nib::tapered(1.8), line);
    }
    let lip = pen.mask("-76,205! -54,197 -36,200 -14,197 18,207! -14,204 -36,206 -56,204").inside(skin);
    pen.canvas.fill(&lip, colors.lip, 0.6);
    pen.ink("-82,209 -74,204 -56,202 -36,205 -14,202 14,206 24,213", Nib::new(2.6, 0.2, 0.25), line);
    let low = pose.mouth * 20.0;
    pen.fill_inside(
        &format!("-58,{:.1}! -34,{:.1} -4,{:.1}! -18,{:.1} -42,{:.1}", 222.0 + low, 218.0 + low, 223.0 + low, 230.0 + low, 229.0 + low),
        colors.skin_edge.lerp(colors.skin_shade, 0.45),
        skin,
    );
}

fn draw_body(pen: &mut Pen, colors: &Colors) {
    let line = colors.line;
    let neck = pen.fill("-20,260 22,300 40,352 30,400 -20,440 60,520 240,480 262,330 226,200 206,90 80,190", colors.skin_shade);
    shade(pen, "-24,300 14,314 34,350 44,404 20,450 -40,450", colors.skin_far, colors.skin_edge, &neck);
    soft(pen, "10,260 60,290 130,268 190,180 240,320 210,430 120,390 70,330", 12.0, colors.skin_deep, 0.9, &neck);
    pen.ink("22,302 36,330 44,360 32,392 10,424", Nib::new(2.4, 0.1, 0.4), line);
    pen.ink("210,112 224,190 244,262", Nib::new(2.4, 0.1, 0.1), line);
    ink_all(
        pen,
        &["180,214 140,310 82,420", "60,296 58,350 44,410", "84,286 88,350 70,420", "110,276 116,340 104,396", "200,150 202,220 180,290"],
        Nib::tapered(1.9),
        line,
    );

    let suit = pen.fill("250,262 300,330 380,372 474,418 556,486 604,590 640,760 -330,760 -300,630 -250,540 -180,486 -100,452 -44,428 30,450", colors.suit);
    shade(pen, "190,250 230,380 250,480 268,610 280,760 700,760 700,240", colors.suit_shade, colors.suit, &suit);
    pen.fill_inside("-60,440 -76,520 -50,640 -10,760 -120,760 -130,610 -104,500!", colors.suit_shade, &suit);
    pen.ink("250,262 300,330 380,372 474,418 556,486 604,590 640,760", Nib::new(2.8, 0.1, 0.0), line);
    pen.ink("-44,428 -100,452 -180,486 -250,540 -300,630 -330,760", Nib::new(2.8, 0.1, 0.0), line);
    ink_all(pen, &["470,452 452,540 468,660", "-196,500 -176,580 -186,700", "300,420 326,500 334,600", "-140,490 -154,560 -146,660"], Nib::tapered(1.9), line);
    for i in 0..9 {
        // Pinstripes of an old, expensive cloth.
        let x = -290.0 + i as f32 * 24.0;
        let stripe = pen.stroke_mask(&format!("{:.0},470 {:.0},620 {:.0},760", x + 34.0, x + 8.0, x), Nib::even(1.1)).inside(&suit);
        pen.canvas.fill(&stripe, colors.suit_light, 0.35);
    }

    let vest = pen.fill("-20,500! 40,560 110,520 200,420 150,600 110,760 -60,760 -50,620!", colors.suit);
    pen.fill_inside("60,560 200,420 150,760 50,760", colors.suit_shade, &vest);
    pen.ink("26,560 34,650 30,760", Nib::even(1.9), line);
    let shirt = pen.fill("26,440! 96,500 60,600 30,640 -8,600 -36,520 -34,476!", colors.shirt);
    shade(pen, "44,440 64,520 40,640 200,640 200,440", colors.shirt_shade, colors.suit_light, &shirt);
    let tie = pen.fill("0,474! 40,484 38,522! 50,590 28,650 0,600 0,520!", colors.tie);
    pen.fill_inside("22,474 26,522 34,600 20,660 90,660 90,474", colors.suit_shade, &tie);
    pen.ink("0,474! 0,520! 0,600 28,650 50,590 38,522! 40,484!", Nib::even(1.7), line);
    pen.ink("0,520 18,527 38,522", Nib::even(1.7), line);

    let collar = pen.fill("236,232! 254,280 236,350 170,424 104,476 70,530! 48,504 38,466! 96,412 170,344 212,286!", colors.shirt_shade);
    pen.fill_inside("236,232 240,280 206,352 136,416 70,474 56,520 240,460 270,240", colors.skin_deep, &collar);
    pen.ink("236,232! 254,280 236,350 170,424 104,476 70,530! 48,504 38,466! 96,412 170,344 212,286! 236,232", Nib::even(2.0), line);
    let collar = pen.fill("28,412! -6,424 -38,450 -56,508! -22,518 4,492! 18,460 30,440!", colors.shirt);
    pen.fill_inside("28,412 8,450 -6,490 -16,522 30,522 44,410", colors.shirt_shade, &collar);
    pen.ink("28,412! -6,424 -38,450 -56,508! -22,518 4,492! 18,460 30,440! 28,412", Nib::even(2.0), line);

    let lapel = pen.fill("250,256! 278,304 276,380 238,452! 216,472 230,496! 178,590 120,720! 96,660 112,560 176,450 240,370 258,308!", colors.suit_shade);
    pen.fill_inside("264,268 274,350 234,440 178,540 112,710 146,710 270,500 310,320", colors.suit, &lapel);
    pen.ink("250,256! 278,304 276,380 238,452! 216,472 230,496! 178,590 120,720", Nib::new(2.3, 0.0, 0.1), line);
    pen.ink("258,308 240,370 176,450 112,560 96,660", Nib::new(2.3, 0.0, 0.1), line);
    let lapel = pen.fill("-34,422! -74,446 -112,492 -126,544! -92,552 -104,576! -74,660 -40,750! -40,660 -58,560 -58,502!", colors.suit);
    pen.fill_inside("-34,422 -60,492 -66,580 -48,700 -30,750 -20,420", colors.suit_shade, &lapel);
    pen.ink("-34,422! -74,446 -112,492 -126,544! -92,552 -104,576! -74,660 -40,750", Nib::new(2.3, 0.0, 0.1), line);
    pen.ink("-58,502 -58,560 -40,660 -40,750", Nib::new(2.3, 0.0, 0.1), line);
}

fn shine(p: V2) -> f32 {
    let ring = ((p.x - 90.0) / 176.0).powi(2) + ((p.y + 10.0) / 236.0).powi(2);
    (1.0 - ((ring - 1.0) / 0.26).powi(2)).max(0.0) * smoothstep(-60.0, -160.0, p.y) * smoothstep(250.0, 40.0, p.x)
}

fn draw_hair(pen: &mut Pen, colors: &Colors) {
    const CAP: &str = "-106,-176! -112,-210 -76,-262 0,-298 96,-308 190,-284 264,-212 296,-110 290,-10 268,58 246,92 236,60 228,-20 214,-56 198,-56 192,34! 180,20 180,-40 184,-90 170,-150 146,-196 110,-226 60,-236 0,-230 -60,-214!";
    // The hair begins thinly, so the skin shines through along the forehead.
    let cap = pen.mask(CAP);
    pen.canvas.fill(&cap.softened(5.0 * pen.unit()).inside(&cap), colors.hair.root, 1.0);
    // Combed straight back from the forehead, thin enough to see the comb's tracks.
    let guides = [
        (9.0, "182,-34 206,-60 232,-34 242,40 240,112"),
        (13.0, "178,-48 208,-68 240,-34 254,44 246,120"),
        (17.0, "174,-68 212,-78 250,-38 268,40 254,122"),
        (18.0, "162,-104 208,-114 254,-76 284,10 266,108"),
        (20.0, "144,-148 198,-166 256,-126 290,-50 286,32"),
        (21.0, "120,-182 184,-212 252,-176 292,-96 296,-10"),
        (22.0, "88,-200 158,-250 238,-218 288,-140 298,-50"),
        (22.0, "50,-206 114,-274 210,-256 274,-184 296,-90"),
        (22.0, "12,-202 66,-282 170,-284 250,-224 290,-130"),
        (22.0, "-26,-194 16,-280 118,-296 214,-262 278,-176"),
        (22.0, "-64,-186 -40,-262 50,-296 160,-288 248,-232"),
        (18.0, "-98,-178 -92,-238 -20,-288 90,-304 200,-274"),
    ];
    let look = HairLook { tone: colors.hair, gloss: Gloss::Ring, light: v2(-0.9, -0.42), shine: &shine, strands: 0.24, line_width: 1.25, shade: 0.5, seed: 14 };
    let mut locks = Vec::new();
    for (i, (width, spine)) in guides.iter().enumerate() {
        let lock = Lock::new(*width, 0.05, 0.42, spine).lifted(0.35);
        locks.push(lock.clone());
        locks.extend(lock.split(4, 1.1, 60 + i as i32));
    }
    // Short hair in front of the ear grows straight down.
    for (width, spine) in [(7.0, "188,-74 192,-30 192,8 188,44"), (7.0, "180,-70 184,-30 184,6 181,32"), (5.0, "196,-66 199,-30 198,0 195,26")] {
        locks.extend(Lock::new(width, 0.4, 0.3, spine).split(3, 1.2, width as i32 + 90));
    }
    draw_locks(pen, &locks, &look);
    let courses: Vec<Vec<V2>> = guides.iter().map(|(_, spine)| curve(spine)).collect();
    comb(pen, &courses, 520, &Wind::STILL, &HairLook { line_width: 1.5, ..look });
    pen.ink("-104,-176! -112,-210 -76,-262 0,-298 96,-308 190,-284 264,-212 296,-110 290,-10 270,70 250,112", Nib::new(2.2, 0.2, 0.3), colors.hair.line);
    let courses = [
        "-60,-190 -66,-230 -30,-286 40,-316 120,-320",
        "120,-300 210,-292 276,-226 308,-140",
        "280,20 280,70 262,110 262,140",
        "20,-204 20,-250 60,-300 130,-316",
    ];
    strays(pen, &courses, 0.9, colors.hair.tip, &Wind::STILL, 5);
}
