//! Kagami's head seen from the side, facing right. Units match the front view: eyes at y = 0, chin at y = 410.

use super::front::{Guides, Strands, comb};
use super::palette::Palette;
use genga::math::{lerp, v2};
use genga::pen::Pen;
use genga::raster::Nib;

#[derive(Clone, Copy, Debug)]
pub struct Profile {
    /// 0 is closed, 1 is the normal gaze.
    pub open: f32,
    pub wind: f32,
    /// True when the light comes from the front of the face.
    pub lit_from_front: bool,
}

const HEAD: &str = "196,-262 222,-196 236,-130 240,-84 231,-48 217,-20 222,4 240,46 262,92 284,132 283,148! 262,166 240,170! 244,186 254,208 257,224 242,236! 248,250 250,270 236,288 228,304 236,330 240,360 226,392 194,410 150,404 90,376 20,326 -44,262 -66,206 -70,120 -60,0 -40,-200 60,-300";

pub fn draw(pen: &mut Pen, palette: &Palette, profile: Profile) {
    draw_neck(pen, palette, profile);
    let line = palette.skin_line;
    let skin = pen.fill(HEAD, palette.skin.lit);
    if profile.lit_from_front {
        pen.fill_inside(
            "40,-300 96,-200 118,-110 104,-40 96,30 120,90 112,150 84,210 96,262 130,310 176,350 210,376 214,420 60,460 -120,300 -120,-300",
            palette.skin.shade,
            &skin,
        );
    } else {
        pen.fill_inside(
            "260,-260 214,-190 206,-120 196,-60 176,-20 190,24 196,70 226,110 236,150 206,170 214,204 206,230 212,262 190,290 196,340 170,372 120,392 160,440 320,440 320,-260",
            palette.skin.shade,
            &skin,
        );
    }
    // Shadow under the hair.
    pen.fill_inside("214,-262! 196,-214 168,-150 128,-88 84,-40 60,20 30,60 -80,60 -80,-320 120,-340!", palette.skin.shade, &skin);

    pen.ink("214,-206 236,-130 240,-84 231,-48 217,-20 222,4 240,46 262,92 284,132 283,148! 262,166 240,170! 244,186 254,208 257,224 242,236! 248,250 250,270 236,288 228,304 236,330 240,360 226,392 194,410 150,404 90,376 20,326 -44,262 -62,200", Nib::new(6.2, 0.05, 0.2), line);
    // Nostril and wing.
    pen.ink("262,164 250,150 236,154", Nib::tapered(5.0), line);
    pen.ink("232,160 222,144 230,124", Nib::tapered(3.8), line);
    pen.ink("243,236 224,236 200,243", Nib::new(5.4, 0.0, 0.6), line);
    pen.fill("250,274! 236,284 222,284 232,294 238,290!", palette.skin.shade);
    pen.ink("188,196 178,216 176,232", Nib::tapered(2.6), line.lerp(palette.skin.shade, 0.45));

    draw_eye(pen, palette, profile);
    draw_ear(pen, palette);
    draw_hair(pen, palette, profile);
}

fn draw_neck(pen: &mut Pen, palette: &Palette, profile: Profile) {
    let line = palette.skin_line;
    let neck = pen.fill("-140,-60 -158,120 -176,220 -186,330 -204,440 -250,560 -260,690 170,690 132,580 108,500 104,430 120,370 40,300 -20,-40", palette.skin.lit);
    if profile.lit_from_front {
        pen.fill_inside("-300,-100 -300,700 40,700 20,600 -10,500 30,430 130,400 130,300 0,-100", palette.skin.shade, &neck);
    } else {
        pen.fill_inside("-300,-100 -200,200 -120,260 -60,350 40,420 120,460 90,520 110,700 260,700 200,-100", palette.skin.shade, &neck);
    }
    pen.ink("122,378 104,430 108,500! 122,530 128,560 170,680", Nib::new(5.4, 0.1, 0.3), line);
    pen.ink("-176,180 -186,330 -204,440 -250,560 -300,680", Nib::new(5.4, 0.2, 0.1), line);
    pen.ink("-40,300 10,430 70,560 110,640", Nib::tapered(4.0), line.lerp(palette.skin.shade, 0.3));
}

fn draw_eye(pen: &mut Pen, palette: &Palette, profile: Profile) {
    let open = profile.open.clamp(0.0, 1.0);
    let y = |closed: f32, opened: f32| lerp(closed, opened, open);
    let upper = format!("196,{:.1} 190,{:.1} 172,{:.1} 146,{:.1} 118,{:.1}", y(20.0, 0.0), y(24.0, -14.0), y(27.0, -18.0), y(23.0, -10.0), y(9.0, 7.0));
    if open > 0.06 {
        let white = pen.mask(&format!("{upper} 140,18 168,25 190,20"));
        pen.canvas.fill(&white, palette.eye_white.lit, 1.0);
        let iris = pen.mask("186,-22 194,-4 194,10 186,26 176,22 170,4 176,-18").inside(&white);
        pen.canvas.fill(&iris, palette.iris.shade, 1.0);
        let pupil = pen.mask("191,-8 194,2 191,14 185,10 184,-2").inside(&white);
        pen.canvas.fill(&pupil, palette.line, 1.0);
        let shadow = pen.mask(&format!("{upper} 140,4 170,-4 196,6")).inside(&white);
        pen.canvas.multiply(&shadow, genga::math::rgb(0xa8a8b8), 0.9);
        pen.fill("184,-8 187,-3 184,3 180,-2", palette.glint);
    }
    pen.fill(&format!("{upper} 104,{:.1}! 144,{:.1} 172,{:.1} 194,{:.1} 206,{:.1}!", y(6.0, 6.0), y(15.0, -19.0), y(19.0, -27.0), y(17.0, -22.0), y(24.0, -4.0)), palette.line);
    if open <= 0.3 {
        // Lashes lie on the cheek when the eye is closed.
        pen.ink("190,24 200,32 212,35", Nib::new(3.4, 0.0, 0.9), palette.line);
        pen.ink("178,27 188,36 198,40", Nib::new(3.0, 0.0, 0.9), palette.line);
    }
    pen.ink("190,22 168,28 142,22", Nib::tapered(2.8), palette.skin_line);
    pen.ink(&format!("204,{:.1} 176,{:.1} 142,{:.1} 114,{:.1}", y(0.0, -26.0), y(-6.0, -34.0), y(-4.0, -26.0), y(4.0, -8.0)), Nib::tapered(3.0), palette.skin_line);
    pen.ink("182,48 160,54 138,46", Nib::tapered(2.4), palette.skin_line.lerp(palette.skin.shade, 0.5));
    pen.fill("232,-52! 206,-72 160,-80 106,-56! 160,-66 204,-58 228,-40!", palette.line);
}

fn draw_ear(pen: &mut Pen, palette: &Palette) {
    let line = palette.skin_line;
    let ear = pen.fill("-52,-20 -70,-54 -110,-66 -136,-40 -134,4 -116,50 -98,96 -72,118 -54,98 -50,50", palette.skin.shade);
    pen.fill_inside("-60,-14 -78,-40 -106,-44 -118,-20 -108,20 -92,44 -92,80 -74,92 -62,60", palette.skin_deep, &ear);
    pen.ink("-50,-10 -70,-54 -110,-66 -136,-40 -134,4 -116,50 -98,96 -72,118 -54,98 -52,64", Nib::new(4.8, 0.2, 0.3), line);
    pen.ink("-62,-24 -84,-44 -108,-36 -112,-6 -96,28", Nib::tapered(3.4), line);
    pen.ink("-66,10 -58,34 -72,56 -88,54", Nib::tapered(3.4), line);
}

const HAIR: &str = "214,-206! 178,-178 132,-122 92,-86 50,-60 40,-10 30,64! 8,62 -14,20 -30,-22 -56,-62 -104,-84 -140,-60 -150,-10 -138,50 -146,110 -160,160 -178,196! -204,160 -236,80 -264,-20 -276,-140 -260,-264 -206,-370 -114,-442 0,-470 110,-452 196,-398 240,-328 246,-262 236,-214!";

const SIDE: Guides = &[
    [v2(232.0, -222.0), v2(176.0, -206.0), v2(108.0, -132.0), v2(48.0, -74.0), v2(20.0, 50.0)],
    [v2(240.0, -262.0), v2(160.0, -282.0), v2(60.0, -200.0), v2(-40.0, -110.0), v2(-130.0, -70.0)],
    [v2(236.0, -320.0), v2(140.0, -350.0), v2(10.0, -270.0), v2(-110.0, -160.0), v2(-170.0, 10.0)],
    [v2(214.0, -376.0), v2(100.0, -414.0), v2(-50.0, -350.0), v2(-180.0, -210.0), v2(-200.0, 80.0)],
    [v2(170.0, -418.0), v2(40.0, -458.0), v2(-110.0, -418.0), v2(-232.0, -260.0), v2(-226.0, 60.0)],
    [v2(120.0, -448.0), v2(-10.0, -468.0), v2(-146.0, -424.0), v2(-256.0, -260.0), v2(-258.0, -20.0)],
];

fn draw_hair(pen: &mut Pen, palette: &Palette, profile: Profile) {
    let line = palette.line;
    let sway = profile.wind * 26.0;
    for strand in [
        format!("226,-250! 236,-200 238,-160 {:.1},-122! 224,-160 216,-200 206,-236!", 226.0 - sway),
        format!("196,-214! 204,-170 200,-140 {:.1},-108! 184,-142 180,-170 172,-196!", 184.0 - sway),
        format!("150,-166! 154,-120 146,-90 {:.1},-58! 130,-92 128,-120 120,-150!", 128.0 - sway),
    ] {
        pen.fill(&strand, palette.hair.shade);
    }
    let hair = pen.fill(HAIR, palette.hair.shade);
    let middle = palette.hair.lit.lerp(palette.hair_light, 0.28);
    comb(pen, SIDE, Strands { count: 44, from: 0.08, to: 0.9, width: 17.0, seed: 23, color: palette.hair.lit }, &hair);
    comb(pen, SIDE, Strands { count: 38, from: 0.24, to: 0.62, width: 11.0, seed: 25, color: middle }, &hair);
    comb(pen, SIDE, Strands { count: 30, from: 0.32, to: 0.5, width: 7.0, seed: 28, color: palette.hair_light }, &hair);
    comb(pen, SIDE, Strands { count: 34, from: 0.02, to: 0.98, width: 4.2, seed: 33, color: line }, &hair);
    pen.ink(HAIR, Nib::even(5.0), line);
}
