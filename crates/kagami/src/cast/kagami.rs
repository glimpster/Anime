//! Reiji Kagami from his left front. Units: the origin lies between the eyes, the chin at y = 296.

use genga::brush::{Guide, Hatching, brow, grown, hatch, ink_all, shade, soft, strays};
use genga::eye::{self, EyeShape, EyeTone, Glance};
use genga::canvas::Canvas;
use genga::hair::{Gloss, HairLook, HairTone, Wind, draw_locks, on_new_cel};
use genga::math::{V2, V3, rgb, saturate, smoothstep, v2, v3};
use genga::pen::Pen;
use genga::raster::{Mask, Nib};

#[derive(Clone, Copy)]
pub struct Pose<'a> {
    /// 0 is closed, 1 is the normal gaze.
    pub open: f32,
    pub gaze: V2,
    /// 0 is closed, 1 is an open vowel.
    pub mouth: f32,
    /// 0 is calm, 1 is a thin smile.
    pub smile: f32,
    pub wind: Wind,
    /// What the character sees. It mirrors in the eyes.
    pub scene: Option<&'a Canvas>,
}

impl Default for Pose<'_> {
    fn default() -> Self {
        Pose { open: 1.0, gaze: v2(0.0, 0.0), mouth: 0.0, smile: 0.0, wind: Wind::STILL, scene: None }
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

/// A dark room: cold light from the window in front of him, everything else sinks into blue black.
pub fn night() -> Colors {
    Colors {
        skin: rgb(0xcdd5e8),
        skin_far: rgb(0xa3aecb),
        skin_shade: rgb(0x4d4f74),
        skin_deep: rgb(0x2b2c4a),
        skin_edge: rgb(0x7f7a9e),
        skin_line: rgb(0x15131f),
        lip: rgb(0x9a7c8c),
        shirt: rgb(0xd7e0f0),
        shirt_shade: rgb(0x565f88),
        suit: rgb(0x2b3350),
        suit_shade: rgb(0x11142a),
        suit_light: rgb(0x55659a),
        tie: rgb(0x3a1220),
        line: rgb(0x07070f),
        hair: HairTone {
            root: rgb(0x10121e),
            tip: rgb(0x1f2640),
            shade: rgb(0x07080f),
            strand: rgb(0x2d3656),
            shine: rgb(0x9dbbe8),
            line: rgb(0x04050a),
        },
        eye: EyeTone {
            ball: rgb(0xd5dbea),
            ball_shade: rgb(0x5a628a),
            iris_top: rgb(0x0c0a12),
            iris: rgb(0x241a24),
            iris_low: rgb(0x5a3a3e),
            ring: rgb(0x0a070c),
            pupil: rgb(0x030204),
            glint: rgb(0xf4f8ff),
            glow: rgb(0x9a4a48),
            lash: rgb(0x08070d),
            lash_soft: rgb(0x3a3450),
            crease: rgb(0x1c1828),
        },
    }
}

const NEAR_EYE: EyeShape = EyeShape {
    upper: "25,15 38,2 60,-8 86,-11 112,-8 133,1",
    upper_closed: "28,15 42,20 62,24 86,24 110,18 132,6",
    lower: "25,15 40,19 62,21 86,19 110,12 133,1",
    lower_closed: "28,15 42,21 62,25 86,25 110,19 132,6",
    crease: "40,-13 60,-21 86,-24 114,-19 139,-7",
    crease_closed: "42,2 62,5 88,5 114,0 137,-6",
    iris: v2(72.0, 1.0),
    iris_size: v2(19.0, 21.0),
    lash: [1.4, 5.5, 6.5],
    wing: v2(11.0, -3.0),
    lower_line: [0.4, 1.0],
    pupil: 0.45,
    spikes: &[],
    glint: v2(-0.36, -0.10),
    glint_size: v2(0.17, 0.16),
};

const FAR_EYE: EyeShape = EyeShape {
    upper: "-43,15 -51,3 -64,-7 -82,-10 -98,-6 -110,2",
    upper_closed: "-43,15 -53,20 -67,24 -83,23 -98,17 -110,7",
    lower: "-43,15 -53,18 -67,20 -83,18 -98,11 -110,2",
    lower_closed: "-43,15 -53,21 -67,25 -83,24 -98,18 -110,7",
    crease: "-51,-13 -65,-20 -84,-23 -102,-17 -116,-6",
    crease_closed: "-51,2 -66,5 -84,4 -102,-1 -115,-5",
    iris: v2(-80.0, 1.0),
    iris_size: v2(15.0, 20.5),
    lash: [1.4, 5.0, 6.0],
    wing: v2(-6.0, -2.0),
    lower_line: [0.4, 1.0],
    pupil: 0.45,
    spikes: &[],
    glint: v2(-0.36, -0.10),
    glint_size: v2(0.20, 0.16),
};

const FACE: &str = "-60,-260 -104,-210 -122,-140 -130,-70 -121,-24 -120,0 -127,30 -124,72 -112,122 -101,166 -93,202 -76,244 -52,280 -30,297 14,299 42,284 92,240 138,190 170,134 184,80 196,20 226,-120 180,-250";
const FACE_LINE: &str = "-122,-140 -130,-70 -121,-24 -120,0 -127,30 -124,72 -112,122 -101,166 -93,202 -76,244 -52,280 -30,297 14,299 42,284 92,240 138,190 170,134 182,88";
/// Everything that turns away from the window.
const SHADOW: &str = "60,-300 40,-200 22,-120 10,-60 24,-30 30,-4 20,24 30,42! 64,46 102,58! 96,84 70,122 42,160! 34,190 36,214 24,240 10,262 2,310 200,320 300,-300";

pub fn draw(pen: &mut Pen, colors: &Colors, pose: &Pose) {
    draw_back_hair(pen, colors, &pose.wind);
    draw_body(pen, colors);
    let face = draw_face(pen, colors, pose);
    let front = on_new_cel(pen, |pen| draw_front_hair(pen, colors, &pose.wind));
    let unit = pen.unit();
    let shadow = front.cast(v2(9.0, 15.0) * unit).inside(&face);
    pen.canvas.multiply(&shadow, rgb(0x6a6c92), 0.85);
    pen.canvas.over(&front, 1.0);
}

fn draw_face(pen: &mut Pen, colors: &Colors, pose: &Pose) -> Mask {
    let line = colors.skin_line;
    let skin = pen.fill(FACE, colors.skin);
    let paint = pen.gradient(v2(-130.0, 40.0), v2(60.0, 60.0), colors.skin, colors.skin_far);
    pen.canvas.fill(&skin, paint, 1.0);
    draw_ear(pen, colors);
    let shadow = shade(pen, SHADOW, colors.skin_shade, colors.skin_edge, &skin);
    soft(pen, "120,-260 90,-60 130,40 120,120 70,220 30,300 260,320 300,-260", 22.0, colors.skin_deep, 0.85, &skin);

    // Hollow of the far cheek, socket and temple on the lit side.
    shade(pen, "-131,-68! -112,-40 -104,-26 -118,-14 -126,-10!", colors.skin_edge, colors.skin_far, &skin);
    soft(pen, "-126,84 -108,92 -92,130 -88,172 -100,184 -130,140", 7.0, colors.skin_edge, 0.6, &skin);
    soft(pen, "-40,-34 -60,-30 -96,-26 -112,-12 -96,-20 -60,-20 -42,2 -28,10", 3.5, colors.skin_edge, 0.8, &skin);

    let half = colors.skin.lerp(colors.skin_edge, 0.42);
    let lit = skin.clone().outside(&shadow);
    soft(pen, "-60,-230 -20,-200 14,-150 10,-80 -4,-60 -30,-90 -80,-110 -118,-120 -110,-180", 9.0, half, 0.55, &lit);
    soft(pen, "40,60 70,66 80,84 50,122 20,164 6,176 14,140 26,100", 8.0, half, 0.7, &lit);
    soft(pen, "-104,222 -60,232 -20,234 24,226 6,300 -60,300", 7.0, half, 0.6, &lit);
    draw_nose(pen, colors, &skin);
    draw_mouth(pen, colors, pose, &skin);

    let hatching = Hatching { color: colors.skin_line, width: 1.15, spacing: 4.6, angle: 2.28, length: 58.0, opacity: 0.7, seed: 4 };
    hatch(pen, "30,46 68,48 98,64 92,94 72,126 52,156 40,182 62,190 96,140 118,90 116,56 80,40", hatching, &shadow);
    hatch(pen, "20,-120 14,-66 26,-34 50,-38 44,-70 44,-130", Hatching { seed: 7, ..hatching }, &shadow);

    // The eyes lie deep: a second, darker shadow under the brow.
    soft(pen, "20,-46 60,-50 120,-44 146,-18 138,2 110,-14 80,-22 50,-18 24,8 12,0", 3.0, colors.skin_deep, 0.9, &skin);
    let mut near = colors.eye;
    near.ball = near.ball.lerp(near.ball_shade, 0.42);
    near.ball_shade = near.ball_shade * 0.5;
    near.glow = rgb(0xff2e20);
    near.iris_low = rgb(0xa8241c);
    eye::draw(pen, &FAR_EYE, &colors.eye, Glance { open: pose.open, gaze: v2(pose.gaze.x * 0.75, pose.gaze.y), scene: pose.scene, side: 1.0, squint: 0.0 });
    eye::draw(pen, &NEAR_EYE, &near, Glance { open: pose.open, gaze: pose.gaze, scene: pose.scene, side: 1.0, squint: 0.0 });
    ink_all(pen, &["44,31 66,37 92,35", "36,24 46,32 58,38"], Nib::tapered(1.6), line);
    ink_all(pen, &["-54,28 -68,33 -86,31"], Nib::tapered(1.5), colors.skin_edge.lerp(line, 0.4));

    brow(pen, "14,-9 34,-22 66,-33 104,-42 134,-37 162,-22", 10.5, colors.line, 31);
    brow(pen, "-36,-9 -50,-21 -70,-32 -92,-38 -113,-33 -129,-21", 9.5, colors.line, 32);
    // The line between the brows.
    pen.ink("6,-44 1,-30 3,-16", Nib::tapered(1.8), line);
    pen.ink("-24,-40 -21,-30 -24,-20", Nib::tapered(1.4), line);

    pen.ink(FACE_LINE, Nib::new(2.6, 0.12, 0.10), line);
    pen.ink("146,104 132,140 104,172", Nib::tapered(1.8), colors.skin_deep);
    skin
}

fn draw_ear(pen: &mut Pen, colors: &Colors) {
    let line = colors.skin_line;
    let ear = pen.fill("180,-10! 194,-34 214,-38 228,-18 226,16 216,48 204,76 190,92 180,70", colors.skin_shade);
    pen.fill_inside("192,-12 208,-24 220,-12 216,18 202,44 194,66 186,44", colors.skin_deep, &ear);
    pen.ink("184,-24 200,-38 218,-34 228,-14 226,16 216,48 204,76 190,92", Nib::new(2.4, 0.1, 0.3), line);
    ink_all(pen, &["196,-18 210,-25 220,-12 214,18", "200,8 206,26 198,44"], Nib::tapered(1.7), line);
}

fn draw_nose(pen: &mut Pen, colors: &Colors, skin: &Mask) {
    let line = colors.skin_line;
    shade(
        pen,
        "2,-36! -8,0 -18,40 -30,82 -40,108 -44,122 -34,132 -20,138 -2,134 8,120 4,104 0,70 12,30 30,0!",
        colors.skin_shade,
        colors.skin_edge,
        skin,
    );
    soft(pen, "2,-20 -4,40 -12,90 -6,110 6,90 10,40 20,0", 5.0, colors.skin_deep, 0.7, skin);
    pen.ink("-23,-14 -27,14 -36,50 -50,88 -61,108 -62,120 -54,127 -44,128", Nib::new(2.2, 0.75, 0.2), line);
    pen.ink("-42,131 -34,127 -24,131", Nib::tapered(3.2), line);
    pen.ink("-8,108 -1,117 -2,128 -10,134", Nib::tapered(1.9), line);
}

fn draw_mouth(pen: &mut Pen, colors: &Colors, pose: &Pose, skin: &Mask) {
    let line = colors.skin_line;
    let corner = 198.0 - pose.smile * 9.0;
    let far = 197.0 - pose.smile * 3.0;
    let drop = |y: f32| y + pose.mouth * 24.0;
    if pose.mouth > 0.02 {
        let inside = pen.fill(
            &format!("-70,{far:.1}! -52,196 -34,199 -14,196 12,{corner:.1}! 2,{:.1} -30,{:.1} -58,{:.1}", drop(200.0), drop(206.0), drop(200.0)),
            colors.skin_deep * 0.5,
        );
        pen.fill_inside("-62,194 -34,198 6,194 4,203 -34,206 -60,203", colors.skin, &inside);
        pen.ink(&format!("-70,{far:.1} -58,{:.1} -30,{:.1} 2,{:.1} 12,{corner:.1}", drop(200.0), drop(206.0), drop(200.0)), Nib::tapered(1.8), line);
    }
    let lip = pen.mask(&format!("-70,{far:.1}! -50,191 -37,193 -22,190 12,{corner:.1}! -14,199 -36,201 -54,199")).inside(skin);
    pen.canvas.fill(&lip, colors.lip, 0.65);
    pen.ink(&format!("-76,{:.1} -54,197 -37,200 -16,197 {:.1},{corner:.1}", far - 1.0, 16.0 + pose.smile * 5.0), Nib::new(2.7, 0.25, 0.3), line);
    let low = pose.mouth * 22.0;
    pen.fill_inside(
        &format!("-56,{:.1}! -36,{:.1} -10,{:.1}! -22,{:.1} -42,{:.1}", 215.0 + low, 212.0 + low, 215.0 + low, 222.0 + low, 222.0 + low),
        colors.skin_edge,
        skin,
    );
    if pose.smile > 0.0 {
        pen.ink("30,150 44,172 44,196", Nib::tapered(2.0 * pose.smile), line);
    }
}

fn draw_body(pen: &mut Pen, colors: &Colors) {
    let line = colors.line;
    let neck = pen.fill("-10,250 24,292 30,340 22,384 -20,430 60,520 230,470 250,320 214,190 198,80 80,180", colors.skin_shade);
    shade(pen, "-10,300 20,308 34,340 42,392 20,440 -30,440", colors.skin_far, colors.skin_edge, &neck);
    soft(pen, "0,240 60,280 120,260 190,170 230,300 200,420 110,380 60,320", 12.0, colors.skin_deep, 0.9, &neck);
    pen.ink("24,292 32,318 40,342 30,366 24,394 8,420", Nib::new(2.4, 0.1, 0.4), line);
    pen.ink("196,86 208,170 226,240", Nib::new(2.4, 0.1, 0.1), line);
    pen.ink("170,210 130,310 72,410", Nib::tapered(2.2), line);

    let suit = pen.fill("236,252 290,312 372,348 470,388 560,448 610,560 640,760 -330,760 -310,620 -270,520 -200,462 -110,428 -50,404 20,440", colors.suit);
    shade(pen, "200,240 240,360 270,470 280,600 300,760 700,760 700,240", colors.suit_shade, colors.suit, &suit);
    pen.fill_inside("-60,420 -70,500 -40,620 0,760 -120,760 -130,600 -110,480!", colors.suit_shade, &suit);
    pen.ink("236,252 290,312 372,348 470,388 560,448 610,560 640,760", Nib::new(2.8, 0.1, 0.0), line);
    pen.ink("-50,404 -110,428 -200,462 -270,520 -310,620 -330,760", Nib::new(2.8, 0.1, 0.0), line);
    ink_all(pen, &["492,430 470,520 482,640", "-214,480 -190,560 -200,680", "300,400 330,480 340,580", "-150,470 -164,540 -156,640"], Nib::tapered(1.9), line);

    let shirt = pen.fill("22,424! 90,480 110,560 80,760 -20,760 -44,600 -40,470!", colors.shirt);
    shade(pen, "40,430 60,500 50,600 40,760 200,760 200,430", colors.shirt_shade, colors.suit_light, &shirt);
    let tie = pen.fill("-2,452! 38,462 34,500! 52,600 46,760 -26,760 -20,600 0,498!", colors.tie);
    pen.fill_inside("20,450 24,500 30,600 24,760 80,760 80,450", colors.line, &tie);
    pen.ink("0,498 16,504 34,500", Nib::even(1.8), line);
    pen.ink("-2,452! 0,498! -20,600 -26,760", Nib::even(1.8), line);
    pen.ink("38,462! 34,500! 52,600 46,760", Nib::even(1.8), line);

    let collar = pen.fill("222,216! 240,262 222,330 160,400 100,452 66,506! 44,480 34,444! 90,392 160,326 200,270!", colors.shirt_shade);
    pen.fill_inside("222,216 228,260 196,330 130,392 66,450 52,496 240,440 260,220", colors.skin_deep, &collar);
    pen.ink("222,216! 240,262 222,330 160,400 100,452 66,506! 44,480 34,444! 90,392 160,326 200,270! 222,216", Nib::even(2.0), line);
    let collar = pen.fill("22,392! -10,402 -40,428 -58,486! -24,496 2,470! 14,440 24,420!", colors.shirt);
    pen.fill_inside("22,392 4,430 -10,470 -20,500 30,500 40,390", colors.shirt_shade, &collar);
    pen.ink("22,392! -10,402 -40,428 -58,486! -24,496 2,470! 14,440 24,420! 22,392", Nib::even(2.0), line);

    let lapel = pen.fill("236,240! 262,286 262,360 226,432! 206,452 220,474! 170,560 100,700! 80,640 96,540 160,430 226,350 244,290!", colors.suit_shade);
    pen.fill_inside("250,250 262,330 224,420 168,520 96,690 130,690 260,480 300,300", colors.suit, &lapel);
    pen.ink("236,240! 262,286 262,360 226,432! 206,452 220,474! 170,560 100,700", Nib::new(2.3, 0.0, 0.1), line);
    pen.ink("244,290 226,350 160,430 96,540 80,640", Nib::new(2.3, 0.0, 0.1), line);
    let lapel = pen.fill("-36,400! -74,424 -112,470 -124,520! -92,528 -104,552! -70,640 -30,740! -34,640 -56,540 -58,480!", colors.suit);
    pen.fill_inside("-36,400 -60,470 -66,560 -44,680 -20,740 -20,400", colors.suit_shade, &lapel);
    pen.ink("-36,400! -74,424 -112,470 -124,520! -92,528 -104,552! -70,640 -30,740", Nib::new(2.3, 0.0, 0.1), line);
    pen.ink("-58,480 -56,540 -34,640 -30,740", Nib::new(2.3, 0.0, 0.1), line);
    ink_all(pen, &["-100,470 -80,540 -50,640", "-280,540 -262,620 -270,720"], Nib::tapered(1.4), colors.suit_light);
}

fn shine(p: V2) -> f32 {
    let ring = ((p.x - 80.0) / 196.0).powi(2) + ((p.y + 20.0) / 224.0).powi(2);
    (1.0 - ((ring - 1.0) / 0.20).powi(2)).max(0.0) * smoothstep(-50.0, -150.0, p.y) * smoothstep(230.0, 60.0, p.x)
}

fn look<'a>(colors: &Colors, seed: i32) -> HairLook<'a> {
    HairLook { tone: colors.hair, gloss: Gloss::Ring, light: v2(-0.9, -0.42), shine: &shine, strands: 0.17, line_width: 1.4, shade: 0.55, seed }
}

fn draw_back_hair(pen: &mut Pen, colors: &Colors, wind: &Wind) {
    let guides: [Guide; 5] = [
        (30.0, "200,-240 270,-160 280,-60 262,40 236,120 214,176", 2, 1.4),
        (28.0, "220,-240 292,-170 306,-70 290,30 262,110 250,170", 2, 1.4),
        (22.0, "190,-200 250,-120 256,-20 236,70 214,130 196,160", 2, 1.4),
        (18.0, "240,-220 306,-150 318,-60 306,30 286,96 282,140", 2, 1.4),
        (10.0, "230,-120 270,-20 262,70 246,140 250,200", 1, 1.4),
    ];
    pen.fill("120,-250 230,-240 300,-150 300,-30 270,60 236,130 206,170 190,90 180,0", colors.hair.shade);
    draw_locks(pen, &grown(&guides, 0.6, 0.4, wind, 60), &look(colors, 3));
}

fn draw_front_hair(pen: &mut Pen, colors: &Colors, wind: &Wind) {
    const CAP: &str = "-70,-250 -56,-292 -10,-342 46,-380 106,-397 168,-382 232,-330 272,-262 298,-196 304,-110 284,-40 250,-10 214,-32 196,-52 186,-110 160,-190 110,-250 20,-262";
    pen.fill(CAP, colors.hair.root);
    // The crown lies behind the parting and closes the shape of the skull.
    let crown: [Guide; 5] = [
        (26.0, "150,-330 70,-368 -30,-342 -104,-280 -146,-190", 3, 1.3),
        (24.0, "120,-338 60,-352 0,-338 -70,-292 -124,-220", 3, 1.3),
        (26.0, "50,-336 140,-372 218,-338 276,-262 304,-170", 3, 1.3),
        (24.0, "80,-338 140,-352 196,-332 246,-280 282,-210", 3, 1.3),
        (5.0, "60,-340 130,-380 214,-352 282,-280 318,-190", 1, 1.0),
    ];
    draw_locks(pen, &grown(&crown, 0.35, 0.42, wind, 100), &look(colors, 12));
    let side: [Guide; 7] = [
        (28.0, "104,-324 196,-336 278,-262 308,-156 300,-50 264,50", 3, 1.3),
        (8.0, "112,-312 200,-296 268,-216 286,-110 264,-6 226,64", 1, 1.3),
        (26.0, "112,-310 188,-290 250,-216 272,-124 262,-36 240,30", 3, 1.3),
        (24.0, "112,-304 172,-272 224,-202 246,-120 244,-50 230,6", 3, 1.3),
        (20.0, "111,-298 160,-256 202,-190 222,-116 224,-56 214,-18", 2, 1.3),
        (6.0, "111,-298 158,-244 194,-172 212,-104 212,-40 196,14", 1, 1.2),
        (11.0, "111,-296 152,-244 184,-178 200,-110 198,-50 186,0", 1, 1.2),
    ];
    draw_locks(pen, &grown(&side, 0.5, 0.42, wind, 200), &look(colors, 6));
    let fringe: [Guide; 11] = [
        (26.0, "112,-322 34,-342 -58,-318 -124,-246 -156,-152 -168,-66", 3, 1.4),
        (30.0, "108,-320 44,-334 -40,-302 -108,-226 -144,-134 -156,-46", 3, 1.5),
        (10.0, "107,-318 50,-326 -26,-282 -88,-200 -122,-106 -128,-24", 2, 1.5),
        (32.0, "107,-316 60,-322 -10,-274 -74,-196 -118,-116 -140,-56", 3, 1.6),
        (30.0, "108,-314 74,-300 18,-244 -42,-176 -92,-116 -126,-80", 3, 1.6),
        (7.0, "108,-314 80,-284 34,-214 -10,-140 -40,-74 -52,-14", 1, 1.6),
        (24.0, "109,-312 92,-284 52,-228 2,-170 -48,-124 -92,-94", 3, 1.6),
        (9.0, "109,-311 100,-270 74,-206 42,-144 20,-90 14,-36", 2, 1.6),
        (13.0, "110,-310 110,-274 86,-226 46,-182 2,-146 -40,-122", 2, 1.7),
        (4.0, "110,-309 122,-262 116,-200 96,-140 74,-88", 1, 1.0),
        (3.0, "104,-324 30,-366 -60,-350 -140,-280 -190,-190", 1, 1.0),
    ];
    draw_locks(pen, &grown(&fringe, 0.5, 0.4, wind, 300), &look(colors, 9));
    let courses = ["60,-352 120,-384 200,-368 262,-312", "-40,-310 -110,-272 -156,-200 -172,-120", "280,-200 326,-130 330,-50 316,20"];
    strays(pen, &courses, 0.9, colors.hair.strand, wind, 800);
}

/// Cold light from the window and a red one from behind. `window_side` is -1 if the window lies on the left, else 1.
pub fn light_in_the_dark(cel: &mut Canvas, scale: f32, window_side: f32, window: V3, back: V3) {
    let middle = cel.width as f32 * 0.5;
    let reach = 420.0 * scale;
    let share = |x: f32, side: f32| smoothstep(0.12, 0.55, (x - middle) / reach * side);
    let lights = [
        (v2(3.0 * window_side, -2.0), 0.7, window, 0.7, window_side),
        (v2(12.0 * window_side, -4.0), 6.0, window, 0.25, window_side),
        (v2(-5.0 * window_side, -2.0), 0.9, back, 1.1, -window_side),
        (v2(-15.0 * window_side, -4.0), 2.2, back, 0.42, -window_side),
    ];
    for (toward, blur, color, strength, side) in lights {
        let rim = cel.rim(toward * scale).softened(blur * scale);
        // Strands that already shine catch more of the light, so the edge breaks up like hair does.
        cel.adjust(|x, y, p| {
            let structure = 0.35 + 2.6 * saturate(v3(p[0], p[1], p[2]).luminance() * 2.0).sqrt();
            let amount = rim.at(x as i32, y as i32) * strength * share(x, side) * structure.min(1.6) * p[3];
            [p[0] + color.x * amount, p[1] + color.y * amount, p[2] + color.z * amount, p[3]]
        });
    }
}
