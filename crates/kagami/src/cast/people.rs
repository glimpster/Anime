//! People who are described by measures instead of being drawn from one side only.

use genga::eye::{EyeShape, EyeTone};
use genga::figure::{Askew, Cloth, Collar, Ear, NoseInk, Outfit, Panel, Person, SkinTone, Throat};
use genga::groom::{Gloss, Tuft};
use genga::hair::HairTone;
use genga::lips::Mouth;
use genga::math::{rgb, v2};
use genga::sculpt::{Nose, Plan, Round, hill, hint};

const WOMAN: Plan = Plan {
    width: "0,-212 34,-208 66,-195 96,-168 117,-130 127,-92 129,-60 127,0 125,28 121,56 114,84 103,108 87,130 67,150 46,168 27,181 12,188 0,190",
    front: "-35,-212 6,-208 48,-195 92,-168 122,-126 132,-90 135,-60 128,-24 119,0 119,22 123,54 124,84 125,108 123,124 119,137 121,156 118,172 112,183 104,190",
    back: "-35,-212 -76,-208 -118,-195 -162,-168 -192,-126 -204,-90 -206,-60 -204,-20 -182,14 -134,40 -108,64 -100,88 -90,106 -64,122 -32,137 4,152 40,166 76,179 104,190",
    middle: "-35,-212 -42,-180 -48,-110 -48,0 -38,36 -30,64 -22,92 -12,112 2,130 22,146 46,161 70,174 92,184 104,190",
    round: Round::Square("2.1,-212 2.3,-110 2.7,-20 2.6,30 2.45,90 2.2,130 2.0,165 1.9,190"),
    slant: 0.0,
    nose: Some(Nose { root: -8.0, tip: 64.0, base: 75.0, length: 18.0, sweep: 2.0, width: [7.0, 9.5], wings: 2.5 }),
    hills: &[
        // Eye sockets, cheekbones, lips, the hollow under them and the chin.
        hint(84.0, -4.0, 42.0, 26.0, -12.0),
        hill(88.0, 44.0, 36.0, 30.0, 6.5),
        hint(0.0, 110.0, 20.0, 6.5, 4.5),
        hint(0.0, 124.0, 17.0, 6.0, 4.0),
        hint(0.0, 117.0, 26.0, 2.8, -2.5),
        hint(0.0, 137.0, 22.0, 6.0, -3.0),
        hint(0.0, 165.0, 22.0, 12.0, 4.5),
    ],
};

pub const WOMAN_NECK: Plan = Plan {
    width: "0,0 52,14 60,50 62,92 63,200 66,262 82,312 130,350 190,385 200,420 0,470",
    front: "-60,0 -56,14 -30,50 4,92 0,200 -14,280 -6,320 10,350 30,385 40,420 0,470",
    back: "-60,0 -146,14 -128,50 -116,92 -116,200 -134,280 -160,320 -190,350 -210,385 -210,420 -50,470",
    middle: "-60,0 -84,14 -70,50 -58,92 -58,200 -74,280 -84,320 -90,350 -90,385 -90,420 -50,470",
    round: Round::Square("2.25,0 2.25,470"),
    slant: 0.0,
    nose: None,
    hills: &[],
};

const WOMAN_CHEST: Plan = Plan {
    width: "0,268 58,275 92,300 142,326 196,350 230,390 242,450 238,540 228,640 224,800 0,860",
    front: "-60,268 -16,280 2,310 20,345 42,390 64,450 78,520 74,600 66,700 66,800 0,860",
    back: "-60,268 -128,280 -162,310 -190,345 -208,390 -218,450 -218,540 -208,800 -60,860",
    middle: "-60,268 -76,300 -88,350 -90,450 -80,600 -80,800 -60,860",
    round: Round::Square("2.25,268 2.25,860"),
    slant: 0.0,
    nose: None,
    hills: &[hill(74.0, 520.0, 62.0, 58.0, 24.0)],
};

/// A tube around the neck, open to no side.
pub const ROLL_NECK: Plan = Plan {
    width: "0,206 67,208 74,216 75,240 77,268 84,292 98,316 0,330",
    front: "-60,206 4,210 12,218 10,240 4,268 6,292 20,318 -60,330",
    back: "-60,206 -122,208 -130,216 -138,240 -148,268 -160,292 -180,316 -60,330",
    middle: "-60,206 -62,240 -72,268 -80,316 -60,330",
    round: Round::Square("2.25,206 2.25,330"),
    slant: 0.0,
    nose: None,
    hills: &[],
};

pub const WOOL: Cloth = Cloth { lit: rgb(0xe9e2da), shade: rgb(0xa79cab), deep: rgb(0x7d7390), line: rgb(0x453a4c), ribs: 34 };
pub const NAVY: Cloth = Cloth { lit: rgb(0x3f4a78), shade: rgb(0x262b4e), deep: rgb(0x181a36), line: rgb(0x0f1024), ribs: 0 };

const SWEATER: Panel = Panel {
    cloth: WOOL,
    shape: "-96,286! 0,296 96,286! 104,360 92,440 70,560 40,700 0,760 -40,700 -70,560 -92,440 -104,360!",
    rise: 1.0,
    folds: &["-74,350! -70,440 -44,540! -58,440"],
    lines: &["22,352 48,378 62,420"],
    seams: &[],
    mirrored: false,
    outer: false,
};

pub const LAPEL: Panel = Panel {
    cloth: Cloth { lit: rgb(0x4b578a), ..NAVY },
    shape: "82,292! 114,310 140,346 152,392! 126,410 146,430! 112,540 58,640! 62,540 78,430 88,350!",
    rise: 14.0,
    folds: &["82,292! 96,340 92,430 70,560 58,640! 60,540 74,420 80,340"],
    lines: &["152,392 126,410 104,402"],
    seams: &["112,312 134,348 143,388", "138,434 106,538 66,622"],
    mirrored: true,
    outer: true,
};

const GENTLE_EYE: EyeShape = EyeShape {
    upper: "-30,13 -28,-4 -20,-19 -6,-28 10,-27 24,-15 33,4",
    upper_closed: "-31,15 -27,20 -18,25 -4,28 11,26 24,18 33,6",
    lower: "-30,13 -24,24 -12,31 4,32 19,24 33,4",
    lower_closed: "-31,15 -25,22 -13,27 4,28 19,22 33,6",
    crease: "-25,-24 -13,-35 4,-39 20,-34 34,-19",
    crease_closed: "-27,2 -13,8 4,9 20,3 34,-6",
    iris: v2(-0.5, 1.5),
    iris_size: v2(19.5, 28.5),
    lash: [1.2, 7.5, 7.0],
    wing: v2(9.0, -3.0),
    lower_line: [0.30, 0.76],
    pupil: 0.56,
    spikes: &[(0.90, v2(18.0, -11.0)), (0.78, v2(14.0, -17.0))],
    glint: v2(-0.50, -0.42),
    glint_size: v2(0.46, 0.30),
};

const LONG_HAIR: &[Tuft] = &[
    // Long hair behind the shoulders, then the sides, then the fringe.
    Tuft::new("180,-212,36 180,-132,39 180,0,36 180,200,25 178,560,12", "96,-212,36 98,-132,39 100,0,36 106,200,31 114,560,36", 3).both().hanging().rooted(0.14).wavy(13.0),
    Tuft::new("104,-212,36 104,-132,39 104,0,36 104,160,31 96,470,36", "62,-212,36 66,-140,39 72,-60,34 82,80,27 70,410,31", 2).both().hanging().on(1.0).rooted(0.14).wavy(13.0),
    Tuft::new("70,-212,36 69,-148,39 69,-84,35 72,0,27 60,220,11", "50,-212,36 52,-148,39 57,-84,34 65,-10,22 58,120,5", 2).both().on(2.0).rooted(0.14).wavy(7.0).airy(0.12),
    // The fringe opens over the brows and falls to both sides.
    Tuft::new("-64,-212,36 -62,-156,41 -60,-100,35 -64,-50,25 -68,2,9", "-6,-212,36 -8,-156,42 -14,-100,36 -20,-56,27 -24,-10,12", 3).on(3.0).rooted(0.5).parted(0.5).tips(2).airy(0.35),
    Tuft::new("64,-212,36 62,-156,41 60,-100,35 64,-50,25 68,2,9", "8,-212,36 10,-156,42 18,-100,36 28,-60,27 34,-20,12", 3).on(3.4).rooted(0.5).parted(0.5).tips(2).airy(0.35),
    Tuft::new("-14,-212,37 -14,-156,44 -13,-100,39 -9,-50,30 -4,4,14", "16,-212,37 16,-156,44 16,-100,39 14,-60,30 12,-18,14", 2).on(4.0).rooted(0.5).parted(0.45).tips(1).airy(0.35),
];

pub fn lena() -> Person {
    Person {
        head: WOMAN,
        neck: WOMAN_NECK,
        eye_at: v2(72.0, 0.0),
        eye: GENTLE_EYE,
        eye_size: 1.0,
        eye_tone: EyeTone {
            ball: rgb(0xfdf6f4),
            ball_shade: rgb(0xa99fc0),
            iris_top: rgb(0x1a2247),
            iris: rgb(0x3b5aa8),
            iris_low: rgb(0x8fc4ee),
            ring: rgb(0x151a38),
            pupil: rgb(0x0b0d1e),
            glint: rgb(0xffffff),
            glow: rgb(0xb8ecff),
            lash: rgb(0x231522),
            lash_soft: rgb(0x9a5558),
            crease: rgb(0xa5605f),
        },
        brow: "-32,-47 -20,-56 0,-62 22,-62 42,-54 56,-41",
        brow_width: 6.0,
        brow_color: rgb(0x33242e),
        nose: NoseInk { ridge: 0.45, wedge: [0.0, 0.0], under: 0.0, nostrils: 1.6 },
        ear: Ear { depth: -62.0, top: -34.0, bottom: 68.0 },
        hollows: &[],
        mouth: Mouth { y: 117.0, half_width: 19.0, lips: [4.0, 6.5], tint: 0.35, bow: 0.6, corners: 0.0 },
        askew: Askew::NONE,
        skin: SkinTone {
            lit: rgb(0xfbdac8),
            turned: rgb(0xf2bfae),
            shade: rgb(0xcf979f),
            deep: rgb(0xa6708c),
            edge: rgb(0xf09a80),
            line: rgb(0x43202a),
            blush: rgb(0xf2786c),
            lip: rgb(0xd86a6c),
        },
        marks: &[],
        sheer: 0.30,
        hair: LONG_HAIR,
        hair_tone: HairTone {
            root: rgb(0x3a3350),
            tip: rgb(0x5d5480),
            shade: rgb(0x211c36),
            strand: rgb(0x2a2440),
            shine: rgb(0xc9d0ff),
            line: rgb(0x151022),
        },
        glasses: None,
        chest: WOMAN_CHEST,
        throat: Throat { neck: &[], chest: &[] },
        outfit: Outfit {
            base: NAVY,
            collar: Some(Collar { plan: ROLL_NECK, cloth: WOOL, opening: "", seams: &[] }),
            neckline: "",
            folds: &["206,400! 214,470 204,560 190,640! 194,540 200,460", "150,430! 160,520 140,640! 142,520", "-206,400! -214,470 -204,560 -190,640! -194,540 -200,460", "-150,430! -160,520 -140,640! -142,520"],
            panels: &[SWEATER, LAPEL],
        },
        volume: [40.0, 22.0],
        gloss: Gloss::Dashes,
        hairline: &[(0.0, -108.0), (30.0, -108.0), (62.0, -84.0), (78.0, -40.0), (100.0, -30.0), (125.0, 40.0), (180.0, 90.0)],
    }
}

const MAN: Plan = Plan {
    width: "0,-212 34,-208 66,-195 96,-168 117,-130 127,-92 130,-60 125,0 123,40 118,80 111,112 100,136 82,159 62,181 42,201 25,215 12,222 0,226",
    front: "-35,-212 6,-208 48,-195 92,-168 122,-126 132,-90 138,-60 137,-34 125,-4 124,24 128,64 129,108 130,132 129,152 124,170 127,194 124,212 118,220 110,226",
    back: "-35,-212 -76,-208 -118,-195 -162,-168 -192,-126 -204,-90 -206,-60 -204,-20 -184,16 -134,52 -108,86 -100,118 -90,140 -60,160 -20,178 24,195 68,212 110,226",
    middle: "-35,-212 -42,-180 -48,-110 -50,0 -36,80 -24,118 -8,148 18,172 48,194 80,212 110,226",
    round: Round::Square("2.1,-212 2.3,-110 2.8,-20 2.7,30 2.45,100 2.2,150 2.0,190 1.9,226"),
    slant: 0.0,
    nose: Some(Nose { root: -12.0, tip: 95.0, base: 110.0, length: 32.0, sweep: 1.25, width: [8.0, 12.0], wings: 4.5 }),
    hills: &[
        // Brow ridge, eye sockets, cheekbones, hollow cheeks, lips and chin.
        hint(50.0, -34.0, 48.0, 12.0, 6.0),
        hint(78.0, -2.0, 42.0, 24.0, -14.0),
        hill(90.0, 56.0, 38.0, 34.0, 5.5),
        hint(78.0, 118.0, 28.0, 30.0, -1.5),
        hint(0.0, 139.0, 34.0, 7.5, 5.0),
        hint(0.0, 157.0, 27.0, 7.0, 5.0),
        hint(0.0, 148.0, 42.0, 3.2, -4.0),
        hint(0.0, 173.0, 32.0, 8.0, -5.0),
        hint(0.0, 201.0, 30.0, 14.0, 6.0),
    ],
};

pub const MAN_NECK: Plan = Plan {
    width: "0,0 58,14 68,50 72,92 74,200 80,262 104,312 150,350 200,385 210,420 0,470",
    front: "-60,0 -56,14 -30,50 14,92 12,190 18,214 6,240 2,290 10,340 36,385 40,420 0,470",
    back: "-60,0 -154,14 -140,50 -129,92 -130,200 -150,280 -176,320 -200,350 -220,385 -220,420 -50,470",
    middle: "-60,0 -86,14 -72,50 -60,92 -60,200 -76,280 -86,320 -90,350 -90,385 -90,420 -50,470",
    round: Round::Square("2.25,0 2.25,470"),
    slant: 0.0,
    nose: None,
    hills: &[],
};

const MAN_CHEST: Plan = Plan {
    width: "0,292 60,296 112,312 180,334 244,360 282,402 296,470 292,560 280,660 276,800 0,860",
    front: "-60,292 -10,300 16,322 36,355 58,400 80,460 92,530 90,600 82,700 80,800 0,860",
    back: "-60,292 -138,300 -176,322 -206,355 -224,400 -234,460 -234,550 -224,800 -60,860",
    middle: "-60,292 -80,316 -92,360 -92,460 -82,600 -82,800 -60,860",
    round: Round::Square("2.25,292 2.25,860"),
    slant: 0.0,
    nose: None,
    hills: &[hill(84.0, 480.0, 90.0, 60.0, 10.0)],
};

const SHARP_EYE: EyeShape = EyeShape {
    upper: "-41,13 -33,4 -18,-6 4,-10 26,-8 44,-1",
    upper_closed: "-41,14 -31,18 -12,21 12,20 30,13 44,3",
    lower: "-41,13 -29,18 -11,21 12,20 30,13 44,-1",
    lower_closed: "-41,14 -31,19 -11,22 12,21 30,14 44,3",
    crease: "-35,-7 -18,-16 6,-20 32,-16 50,-7",
    crease_closed: "-33,3 -14,3 10,3 34,-3 50,-8",
    iris: v2(0.0, 0.0),
    iris_size: v2(19.0, 21.0),
    lash: [1.4, 6.0, 5.6],
    wing: v2(9.0, -1.0),
    lower_line: [0.12, 1.0],
    pupil: 0.46,
    spikes: &[(0.90, v2(15.0, -8.0))],
    glint: v2(-0.50, -0.18),
    glint_size: v2(0.42, 0.28),
};

pub const WORSTED: Cloth = Cloth { lit: rgb(0x34384e), shade: rgb(0x1e2032), deep: rgb(0x131422), line: rgb(0x090a14), ribs: 0 };
pub const LINEN: Cloth = Cloth { lit: rgb(0xf4f3f6), shade: rgb(0xa8a9c2), deep: rgb(0x8283a4), line: rgb(0x33334c), ribs: 0 };
const SILK: Cloth = Cloth { lit: rgb(0x8c1f2c), shade: rgb(0x561220), deep: rgb(0x3a0c18), line: rgb(0x1c060e), ribs: 0 };

/// The collar of a shirt. Its opening gives the two leaves their shape.
pub const SHIRT_COLLAR: Collar = Collar {
    plan: Plan {
        width: "0,244 76,246 80,256 89,280 101,300 116,320 126,345 130,366 0,376",
        front: "-60,244 18,246 22,256 25,280 37,300 58,320 84,345 98,366 -60,376",
        back: "-60,244 -140,246 -150,256 -162,280 -172,300 -180,320 -186,345 -186,366 -60,376",
        middle: "-60,244 -62,262 -68,290 -72,320 -74,366 -60,376",
        round: Round::Square("2.25,244 2.25,376"),
        slant: 0.32,
        nose: None,
        hills: &[],
    },
    cloth: LINEN,
    opening: "0,256! 20,300 46,350! 84,328 130,306 260,288 400,284! 400,420! -400,420! -400,284! -260,288 -130,306 -84,328 -46,350! -20,300",
    seams: &["8,268 24,300 45,342 80,322"],
};

/// One side of a jacket with its lapel.
pub const FRONT: Panel = Panel {
    cloth: Cloth { lit: rgb(0x3d4159), ..WORSTED },
    shape: "92,302! 132,316 164,350 180,398! 150,414 172,436! 132,540 40,680! 46,580 74,460 100,360!",
    rise: 15.0,
    folds: &["92,302! 112,350 96,460 60,600 40,680! 44,590 68,470 92,360"],
    lines: &["180,396 150,414 122,404"],
    seams: &["128,310 158,350 171,392", "164,442 124,536 56,648"],
    mirrored: true,
    outer: true,
};

pub const SUIT: &[Panel] = &[
    Panel {
        cloth: LINEN,
        shape: "-104,300! -50,288 0,292 50,288 104,300! 92,400 62,520 26,640 0,680 -26,640 -62,520 -92,400!",
        rise: 1.0,
        folds: &["40,330! 56,400 54,480! 42,410", "-36,330! -52,410 -48,480! -38,400"],
        lines: &[],
        seams: &[],
        mirrored: false,
    outer: false,
    },
    Panel {
        cloth: SILK,
        shape: "-19,296! 0,290 19,296! 14,330! 27,480 34,600 0,680 -34,600 -27,480 -14,330!",
        rise: 9.0,
        folds: &["6,330! 27,480 34,600 0,680! 12,560 10,440", "-19,322! 0,330 19,322! 14,338 0,342 -14,338"],
        lines: &["-15,328 0,334 15,328", "-4,340 -8,420 -4,500"],
        seams: &[],
        mirrored: false,
    outer: false,
    },
    FRONT,
];

const PARTED_HAIR: &[Tuft] = &[
    // Back and sides, cut short above the collar and around the ears.
    Tuft::new("180,-212,35 180,-132,40 180,-20,35 180,70,24 180,136,7", "116,-212,35 118,-132,37 122,-40,29 126,40,17 132,116,5", 3).both().rooted(0.5),
    Tuft::new("116,-212,35 114,-140,35 112,-84,25 110,-50,15 108,-24,7", "76,-193,35 80,-140,34 84,-84,22 85,-30,10 80,40,2", 3).both().on(1.0).rooted(0.5),
    // A few locks stand off the crown and break its outline.
    Tuft::new("160,-183,34 156,-132,42 152,-68,44 150,20,55", "40,-196,34 62,-177,45 84,-140,49 100,-84,57", 4).both().on(2.0).rooted(0.10).loose(0.9),
    // From the parting to the near side.
    Tuft::new("32,-190,29 62,-172,42 86,-116,35 94,-68,22 98,-34,10", "30,-156,17 52,-143,34 70,-106,30 78,-68,20 84,-34,7", 3).on(2.0).rooted(0.30),
    // From the parting across the forehead.
    Tuft::new("32,-193,27 -4,-190,27 -52,-161,27 -78,-105,34 -86,-36,22", "30,-164,17 6,-162,27 -32,-135,33 -60,-89,35 -72,-24,17", 3).on(3.0).rooted(0.30),
    Tuft::new("30,-169,17 10,-164,27 -22,-135,33 -46,-92,35 -58,-34,17", "28,-154,12 18,-148,33 6,-118,38 -10,-81,32 -24,-22,15", 3).on(4.0).rooted(0.30),
    Tuft::new("28,-159,12 24,-150,27 18,-116,35 8,-79,29 -4,-30,13", "32,-159,12 38,-146,29 44,-110,29 48,-79,22 48,-44,8", 2).on(5.0).rooted(0.30),
];

pub fn kagami() -> Person {
    Person {
        head: MAN,
        neck: MAN_NECK,
        glasses: None,
        chest: MAN_CHEST,
        throat: Throat { neck: &[], chest: &[] },
        eye_at: v2(66.0, 0.0),
        eye: SHARP_EYE,
        eye_size: 0.90,
        eye_tone: EyeTone {
            ball: rgb(0xf4f1f4),
            ball_shade: rgb(0x9a93ae),
            iris_top: rgb(0x2a1416),
            iris: rgb(0x5e2c26),
            iris_low: rgb(0xb0644a),
            ring: rgb(0x1c0d10),
            pupil: rgb(0x0a0608),
            glint: rgb(0xffffff),
            glow: rgb(0xe89a70),
            lash: rgb(0x140c12),
            lash_soft: rgb(0x6e4048),
            crease: rgb(0x8a5258),
        },
        brow: "-44,-10 -28,-20 -6,-28 18,-34 40,-33 60,-24",
        brow_width: 8.0,
        brow_color: rgb(0x17131d),
        nose: NoseInk { ridge: 0.30, wedge: [0.0, 0.0], under: 5.0, nostrils: 1.8 },
        ear: Ear { depth: -62.0, top: -34.0, bottom: 68.0 },
        hollows: &[],
        mouth: Mouth { y: 148.0, half_width: 39.0, lips: [4.0, 7.5], tint: 0.5, bow: 0.6, corners: 0.0 },
        askew: Askew::NONE,
        skin: SkinTone {
            lit: rgb(0xf3d3c0),
            turned: rgb(0xe3b5a4),
            shade: rgb(0xb98890),
            deep: rgb(0x8c627c),
            edge: rgb(0xd98a72),
            line: rgb(0x2a151d),
            blush: rgb(0xe08a78),
            lip: rgb(0xbd6c68),
        },
        marks: &["-32,19 -44,28 -60,33 -78,31", "32,19 44,28 60,33 78,31"],
        sheer: 0.12,
        hair: PARTED_HAIR,
        hair_tone: HairTone {
            root: rgb(0x1c1e2c),
            tip: rgb(0x2e3248),
            shade: rgb(0x0e0f1a),
            strand: rgb(0x11131f),
            shine: rgb(0x6b7bb0),
            line: rgb(0x07070d),
        },
        volume: [40.0, 22.0],
        gloss: Gloss::Streaks,
        hairline: &[(0.0, -148.0), (30.0, -150.0), (52.0, -122.0), (72.0, -60.0), (84.0, -10.0), (100.0, -36.0), (125.0, 50.0), (180.0, 96.0)],
        outfit: Outfit {
            base: WORSTED,
            collar: Some(SHIRT_COLLAR),
            neckline: "",
            folds: &["244,430! 256,520 240,640 226,720! 232,600 238,510", "188,450! 200,560 176,690! 180,560", "-244,430! -256,520 -240,640 -226,720! -232,600 -238,510", "-188,450! -200,560 -176,690! -180,560"],
            panels: SUIT,
        },
    }
}
