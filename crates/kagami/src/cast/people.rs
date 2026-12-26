//! People who are described by measures instead of being drawn from one side only.

use genga::eye::{EyeShape, EyeTone};
use genga::figure::{Cloth, Collar, Mouth, Outfit, Panel, Person, SkinTone};
use genga::groom::Tuft;
use genga::hair::HairTone;
use genga::math::{rgb, v2};
use genga::sculpt::{Nose, Plan, hill};

const WOMAN: Plan = Plan {
    width: "0,-236 43,-230 86,-208 127,-160 148,-104 153,-60 150,0 146,38 139,70 127,100 113,122 98,140 80,157 60,172 41,184 24,194 0,200",
    front: "-35,-236 12,-230 60,-208 108,-160 133,-104 138,-60 131,-24 122,0 122,24 126,60 127,95 128,118 126,135 122,148 124,168 121,184 115,194 106,200",
    back: "-35,-236 -82,-230 -128,-208 -176,-160 -201,-104 -206,-60 -204,-20 -182,14 -132,42 -100,72 -88,100 -77,122 -58,140 -32,156 0,171 38,184 74,194 106,200",
    middle: "-35,-236 -46,-186 -50,-100 -48,0 -38,40 -30,70 -22,100 -12,122 2,140 22,156 46,171 70,184 92,194 106,200",
    square: "2.1,-236 2.3,-120 2.7,-20 2.6,30 2.2,90 1.9,140 1.8,200",
    slant: 0.0,
    nose: Some(Nose { root: -8.0, tip: 73.0, base: 86.0, length: 21.0, sweep: 2.0, width: [8.0, 10.5], wings: 3.0 }),
    hills: &[
        // Eye sockets, cheekbones, lips, the hollow under them and the chin.
        hill(92.0, -4.0, 46.0, 26.0, -13.0),
        hill(100.0, 50.0, 40.0, 32.0, 7.0),
        hill(0.0, 118.0, 23.0, 7.5, 6.0),
        hill(0.0, 134.5, 20.0, 7.0, 5.5),
        hill(0.0, 126.0, 30.0, 3.2, -3.5),
        hill(0.0, 149.0, 26.0, 7.0, -4.0),
        hill(0.0, 176.0, 26.0, 14.0, 5.0),
    ],
};

const WOMAN_NECK: Plan = Plan {
    width: "0,80 56,92 57,200 60,262 78,312 130,350 190,385 200,420 0,470",
    front: "-50,80 4,92 0,200 -14,280 -6,320 10,350 30,385 40,420 0,470",
    back: "-50,80 -112,92 -116,200 -134,280 -160,320 -190,350 -210,385 -210,420 -50,470",
    middle: "-50,80 -54,92 -58,200 -74,280 -84,320 -90,350 -90,385 -90,420 -50,470",
    square: "2.25,80 2.25,470",
    slant: 0.0,
    nose: None,
    hills: &[],
};

const WOMAN_CHEST: Plan = Plan {
    width: "0,268 58,275 92,300 142,326 196,350 230,390 242,450 238,540 228,640 224,800 0,860",
    front: "-60,268 -16,280 2,310 20,345 42,390 64,450 78,520 74,600 66,700 66,800 0,860",
    back: "-60,268 -128,280 -162,310 -190,345 -208,390 -218,450 -218,540 -208,800 -60,860",
    middle: "-60,268 -76,300 -88,350 -90,450 -80,600 -80,800 -60,860",
    square: "2.25,268 2.25,860",
    slant: 0.0,
    nose: None,
    hills: &[hill(74.0, 520.0, 62.0, 58.0, 24.0)],
};

/// A tube around the neck, open to no side.
const ROLL_NECK: Plan = Plan {
    width: "0,206 62,208 69,216 70,240 72,268 80,292 96,316 0,330",
    front: "-60,206 4,210 12,218 10,240 4,268 6,292 20,318 -60,330",
    back: "-60,206 -122,208 -130,216 -138,240 -148,268 -160,292 -180,316 -60,330",
    middle: "-60,206 -62,240 -72,268 -80,316 -60,330",
    square: "2.25,206 2.25,330",
    slant: 0.0,
    nose: None,
    hills: &[],
};

const WOOL: Cloth = Cloth { lit: rgb(0xe9e2da), shade: rgb(0xa79cab), deep: rgb(0x7d7390), line: rgb(0x453a4c), ribs: 34 };
const NAVY: Cloth = Cloth { lit: rgb(0x3f4a78), shade: rgb(0x262b4e), deep: rgb(0x181a36), line: rgb(0x0f1024), ribs: 0 };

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

const LAPEL: Panel = Panel {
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
    upper: "-46,15 -40,1 -24,-16 2,-23 30,-17 50,-1",
    upper_closed: "-46,17 -34,25 -12,31 12,31 34,24 50,8",
    lower: "-46,15 -34,23 -14,30 12,30 34,20 50,-1",
    lower_closed: "-46,17 -34,26 -12,32 12,32 34,25 50,8",
    crease: "-36,-19 -20,-31 6,-37 36,-29 57,-12",
    crease_closed: "-34,4 -12,8 14,8 38,0 57,-8",
    iris: v2(0.0, -2.0),
    iris_size: v2(30.0, 36.0),
    lash: [0.8, 6.5, 8.5],
    wing: v2(12.0, -7.0),
    spikes: &[(0.84, v2(22.0, -8.0))],
    glint: v2(-0.36, -0.28),
    glint_size: v2(0.27, 0.24),
};

const LONG_HAIR: &[Tuft] = &[
    // Long hair behind the shoulders, then the sides, then the fringe.
    Tuft::new("180,-236,46 180,-150,50 180,0,54 180,200,44 178,560,34", "96,-236,46 98,-150,50 100,0,50 106,200,46 114,560,58", 7, 40.0).both().rooted(0.14).full(2.2).wavy(13.0).cut(4, 0.85),
    Tuft::new("104,-236,46 104,-150,50 104,0,52 104,160,48 96,470,60", "58,-236,46 62,-160,50 68,-60,46 78,80,40 66,410,48", 4, 36.0).both().on(1.0).rooted(0.14).cut(4, 0.85).full(2.2).wavy(13.0),
    Tuft::new("68,-236,46 67,-170,50 67,-90,45 70,0,36 58,230,16", "46,-236,46 48,-170,50 54,-90,43 62,-10,32 56,140,8", 2, 20.0).both().on(2.0).rooted(0.14).full(1.8).wavy(7.0).cut(2, 0.9).airy(0.6),
    Tuft::new("-60,-236,46 -58,-180,52 -55,-110,46 -52,-50,34 -50,12,14", "60,-236,46 58,-180,52 55,-110,46 51,-50,34 46,6,14", 6, 40.0).on(3.0).rooted(0.12).cut(4, 1.2).full(1.7).airy(0.35),
    Tuft::new("-40,-236,48 -38,-180,56 -36,-110,51 -33,-50,39 -30,14,16", "36,-236,48 34,-180,56 30,-110,51 25,-60,39 18,2,16", 5, 15.0).on(4.0).rooted(0.10).cut(2, 1.4).full(1.7).airy(0.35),
];

pub fn lena() -> Person {
    Person {
        head: WOMAN,
        neck: WOMAN_NECK,
        eye_at: v2(72.0, 0.0),
        eye: GENTLE_EYE,
        eye_size: 0.92,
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
        brow: "-44,-40 -28,-51 -6,-59 20,-62 44,-56 66,-41",
        brow_width: 6.5,
        brow_color: rgb(0x33242e),
        mouth: Mouth { y: 126.5, half_width: 23.0, lips: [5.0, 8.0] },
        skin: SkinTone {
            lit: rgb(0xfbdac8),
            turned: rgb(0xf2bfae),
            shade: rgb(0xcf979f),
            deep: rgb(0xa6708c),
            edge: rgb(0xf09a80),
            line: rgb(0x6e3643),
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
        outfit: Outfit {
            base: NAVY,
            collar: Some(Collar { plan: ROLL_NECK, cloth: WOOL, opening: "", seams: &[] }),
            folds: &["206,400! 214,470 204,560 190,640! 194,540 200,460", "150,430! 160,520 140,640! 142,520", "-206,400! -214,470 -204,560 -190,640! -194,540 -200,460", "-150,430! -160,520 -140,640! -142,520"],
            panels: &[SWEATER, LAPEL],
        },
        hairline: &[(0.0, -150.0), (40.0, -130.0), (62.0, -90.0), (78.0, -40.0), (100.0, -30.0), (125.0, 40.0), (180.0, 90.0)],
    }
}

const MAN: Plan = Plan {
    width: "0,-236 40,-230 80,-208 117,-160 135,-104 140,-60 137,0 134,40 129,80 121,115 109,145 92,170 70,192 48,208 27,220 0,226",
    front: "-35,-236 12,-230 60,-208 108,-160 131,-104 138,-60 137,-34 125,-4 124,24 128,64 129,108 130,140 129,158 124,176 127,198 124,212 118,220 110,226",
    back: "-35,-236 -82,-230 -128,-208 -176,-160 -201,-104 -206,-60 -204,-20 -184,16 -134,52 -104,86 -94,118 -84,144 -62,166 -26,186 18,204 66,218 110,226",
    middle: "-35,-236 -46,-186 -52,-100 -50,0 -36,80 -24,118 -8,148 18,172 48,194 80,212 110,226",
    square: "2.1,-236 2.3,-120 2.8,-20 2.7,30 2.3,100 2.0,160 1.9,226",
    slant: 0.0,
    nose: Some(Nose { root: -12.0, tip: 98.0, base: 113.0, length: 33.0, sweep: 1.25, width: [8.5, 12.5], wings: 4.5 }),
    hills: &[
        // Brow ridge, eye sockets, cheekbones, hollow cheeks, lips and chin.
        hill(54.0, -34.0, 52.0, 12.0, 6.0),
        hill(82.0, -2.0, 46.0, 24.0, -14.0),
        hill(98.0, 54.0, 36.0, 28.0, 8.0),
        hill(84.0, 116.0, 30.0, 32.0, -6.0),
        hill(0.0, 146.0, 27.0, 7.5, 5.5),
        hill(0.0, 164.0, 23.0, 7.0, 5.5),
        hill(0.0, 155.0, 34.0, 3.2, -4.0),
        hill(0.0, 180.0, 30.0, 8.0, -5.0),
        hill(0.0, 206.0, 30.0, 14.0, 6.0),
    ],
};

const MAN_NECK: Plan = Plan {
    width: "0,80 70,92 74,200 80,262 104,312 150,350 200,385 210,420 0,470",
    front: "-50,80 14,92 12,190 18,214 6,240 2,290 10,340 36,385 40,420 0,470",
    back: "-50,80 -126,92 -130,200 -150,280 -176,320 -200,350 -220,385 -220,420 -50,470",
    middle: "-50,80 -56,92 -60,200 -76,280 -86,320 -90,350 -90,385 -90,420 -50,470",
    square: "2.25,80 2.25,470",
    slant: 0.0,
    nose: None,
    hills: &[],
};

const MAN_CHEST: Plan = Plan {
    width: "0,292 60,296 112,312 180,334 244,360 282,402 296,470 292,560 280,660 276,800 0,860",
    front: "-60,292 -10,300 16,322 36,355 58,400 80,460 92,530 90,600 82,700 80,800 0,860",
    back: "-60,292 -138,300 -176,322 -206,355 -224,400 -234,460 -234,550 -224,800 -60,860",
    middle: "-60,292 -80,316 -92,360 -92,460 -82,600 -82,800 -60,860",
    square: "2.25,292 2.25,860",
    slant: 0.0,
    nose: None,
    hills: &[hill(84.0, 480.0, 90.0, 60.0, 10.0)],
};

const SHARP_EYE: EyeShape = EyeShape {
    upper: "-44,12 -36,3 -20,-7 4,-10 29,-8 50,-4",
    upper_closed: "-44,14 -34,17 -12,20 14,20 36,13 50,2",
    lower: "-44,12 -31,16 -12,19 14,18 35,11 50,-4",
    lower_closed: "-44,14 -34,18 -12,21 14,21 36,14 50,2",
    crease: "-38,-6 -20,-15 6,-19 34,-15 55,-7",
    crease_closed: "-36,3 -14,3 12,3 38,-3 55,-8",
    iris: v2(1.0, 1.0),
    iris_size: v2(16.5, 19.0),
    lash: [1.4, 5.4, 5.6],
    wing: v2(10.0, -2.0),
    spikes: &[],
    glint: v2(-0.34, -0.20),
    glint_size: v2(0.22, 0.19),
};

const WORSTED: Cloth = Cloth { lit: rgb(0x34384e), shade: rgb(0x1e2032), deep: rgb(0x131422), line: rgb(0x090a14), ribs: 0 };
const LINEN: Cloth = Cloth { lit: rgb(0xf4f3f6), shade: rgb(0xa8a9c2), deep: rgb(0x8283a4), line: rgb(0x33334c), ribs: 0 };
const SILK: Cloth = Cloth { lit: rgb(0x8c1f2c), shade: rgb(0x561220), deep: rgb(0x3a0c18), line: rgb(0x1c060e), ribs: 0 };

/// The collar of a shirt. Its opening gives the two leaves their shape.
const SHIRT_COLLAR: Collar = Collar {
    plan: Plan {
        width: "0,244 76,246 80,256 89,280 101,300 116,320 126,345 130,366 0,376",
        front: "-60,244 18,246 22,256 25,280 37,300 58,320 84,345 98,366 -60,376",
        back: "-60,244 -140,246 -150,256 -162,280 -172,300 -180,320 -186,345 -186,366 -60,376",
        middle: "-60,244 -62,262 -68,290 -72,320 -74,366 -60,376",
        square: "2.25,244 2.25,376",
        slant: 0.32,
        nose: None,
        hills: &[],
    },
    cloth: LINEN,
    opening: "0,256! 20,300 46,350! 84,328 130,306 260,288 400,284! 400,420! -400,420! -400,284! -260,288 -130,306 -84,328 -46,350! -20,300",
    seams: &["8,268 24,300 45,342 80,322"],
};

const SUIT: &[Panel] = &[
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
    Panel {
        cloth: Cloth { lit: rgb(0x3d4159), ..WORSTED },
        shape: "92,302! 132,316 164,350 180,398! 150,414 172,436! 132,540 40,680! 46,580 74,460 100,360!",
        rise: 15.0,
        folds: &["92,302! 112,350 96,460 60,600 40,680! 44,590 68,470 92,360"],
        lines: &["180,396 150,414 122,404"],
        seams: &["128,310 158,350 171,392", "164,442 124,536 56,648"],
        mirrored: true,
        outer: true,
    },
];

const PARTED_HAIR: &[Tuft] = &[
    // Back and sides, cut short above the collar and around the ears.
    Tuft::new("180,-236,42 180,-150,48 180,-20,42 180,70,28 180,136,8", "116,-236,42 118,-150,44 122,-40,34 126,40,20 132,116,6", 6, 30.0).both().rooted(0.18).cut(4, 1.3),
    Tuft::new("116,-236,42 114,-160,42 112,-90,30 110,-50,18 108,-24,8", "76,-226,42 80,-160,40 84,-90,26 85,-30,12 80,40,2", 5, 22.0).both().on(1.0).rooted(0.18),
    // A few locks stand off the crown and break its outline.
    Tuft::new("160,-214,40 156,-150,50 152,-70,52 150,20,66", "40,-230,40 62,-206,54 84,-160,58 100,-90,68", 8, 11.0).both().on(2.0).rooted(0.10).loose(0.9).cut(1, 1.0),
    // From the parting to the near side.
    Tuft::new("32,-222,34 62,-200,50 86,-130,42 94,-70,26 98,-34,12", "30,-180,20 52,-164,40 70,-118,36 78,-70,24 84,-34,8", 4, 24.0).on(2.0).rooted(0.30),
    // From the parting across the forehead.
    Tuft::new("32,-226,34 -4,-222,50 -52,-186,48 -78,-116,40 -86,-36,26", "30,-190,20 6,-188,48 -32,-154,52 -60,-96,42 -72,-24,20", 5, 30.0).on(3.0).rooted(0.30),
    Tuft::new("30,-196,20 10,-190,50 -22,-154,52 -46,-100,42 -58,-34,20", "28,-178,14 18,-170,42 6,-132,46 -10,-86,38 -24,-22,18", 5, 20.0).on(4.0).rooted(0.30).cut(3, 1.6),
    Tuft::new("28,-184,14 24,-172,36 18,-130,42 8,-84,34 -4,-30,16", "32,-184,14 38,-168,34 44,-122,34 48,-84,26 48,-44,10", 3, 12.0).on(5.0).rooted(0.30).cut(2, 1.6),
];

pub fn kagami() -> Person {
    Person {
        head: MAN,
        neck: MAN_NECK,
        glasses: None,
        chest: MAN_CHEST,
        eye_at: v2(66.0, 0.0),
        eye: SHARP_EYE,
        eye_size: 0.94,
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
        brow: "-50,-9 -32,-21 -8,-30 20,-36 44,-35 66,-25",
        brow_width: 9.0,
        brow_color: rgb(0x17131d),
        mouth: Mouth { y: 155.0, half_width: 30.0, lips: [4.0, 7.0] },
        skin: SkinTone {
            lit: rgb(0xf3d3c0),
            turned: rgb(0xe3b5a4),
            shade: rgb(0xb98890),
            deep: rgb(0x8c627c),
            edge: rgb(0xd98a72),
            line: rgb(0x43242f),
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
            shine: rgb(0xb4c4f0),
            line: rgb(0x07070d),
        },
        hairline: &[(0.0, -176.0), (34.0, -184.0), (52.0, -140.0), (72.0, -60.0), (84.0, -10.0), (100.0, -36.0), (125.0, 50.0), (180.0, 96.0)],
        outfit: Outfit {
            base: WORSTED,
            collar: Some(SHIRT_COLLAR),
            folds: &["244,430! 256,520 240,640 226,720! 232,600 238,510", "188,450! 200,560 176,690! 180,560", "-244,430! -256,520 -240,640 -226,720! -232,600 -238,510", "-188,450! -200,560 -176,690! -180,560"],
            panels: SUIT,
        },
    }
}
