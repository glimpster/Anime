//! People who are described by measures instead of being drawn from one side only.

use genga::eye::{EyeShape, EyeTone};
use genga::figure::{Mouth, Person, SkinTone};
use genga::groom::Tuft;
use genga::hair::HairTone;
use genga::math::{rgb, v2};
use genga::sculpt::{Nose, Plan, hill};

const WOMAN: Plan = Plan {
    width: "0,-245 43,-238 86,-215 130,-165 153,-105 158,-60 154,0 148,45 138,90 118,134 86,174 50,206 22,222 0,227",
    front: "-35,-245 12,-238 60,-215 108,-165 134,-105 139,-60 133,-5 135,40 136,90 134,130 131,165 126,194 110,217 82,227",
    back: "-35,-245 -82,-238 -128,-215 -176,-165 -201,-105 -206,-60 -204,-20 -186,30 -140,75 -72,105 -20,135 28,172 60,206 82,227",
    middle: "-35,-245 -48,-190 -56,-100 -56,0 -48,60 -28,110 8,150 46,186 70,214 82,227",
    nose: Some(Nose { root: -14.0, tip: 88.0, base: 106.0, length: 38.0, width: [9.0, 14.0], wings: 6.0 }),
    hills: &[
        // Eye sockets, cheekbones, lips, the hollow under them and the chin.
        hill(84.0, -4.0, 52.0, 30.0, -12.0),
        hill(98.0, 58.0, 42.0, 40.0, 7.0),
        hill(0.0, 145.0, 24.0, 9.0, 7.0),
        hill(0.0, 164.0, 21.0, 8.0, 6.0),
        hill(0.0, 154.0, 30.0, 3.5, -4.0),
        hill(0.0, 181.0, 26.0, 9.0, -5.0),
        hill(0.0, 206.0, 26.0, 14.0, 6.0),
    ],
};

const WOMAN_NECK: Plan = Plan {
    width: "0,80 56,92 57,200 60,262 78,312 130,350 190,385 200,420 0,470",
    front: "-50,80 4,92 0,200 -14,280 -6,320 10,350 30,385 40,420 0,470",
    back: "-50,80 -112,92 -116,200 -134,280 -160,320 -190,350 -210,385 -210,420 -50,470",
    middle: "-50,80 -54,92 -58,200 -74,280 -84,320 -90,350 -90,385 -90,420 -50,470",
    nose: None,
    hills: &[],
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
    Tuft::new("180,-238,6 180,-150,34 180,0,40 180,160,34 178,330,10", "96,-238,6 98,-150,32 100,0,34 102,160,30 108,320,14", 7, 27.0).both(),
    Tuft::new("96,-238,8 98,-150,36 98,0,38 96,140,30 92,300,16", "58,-238,8 62,-160,36 66,-60,34 70,70,30 66,220,18", 4, 22.0).both().on(1.0),
    Tuft::new("58,-238,10 56,-170,36 58,-90,34 62,0,28 60,96,20", "40,-238,10 40,-170,36 44,-90,32 52,-10,24 54,70,14", 2, 15.0).both().on(2.0),
    Tuft::new("-44,-238,12 -42,-180,36 -40,-110,34 -38,-50,24 -36,-8,14", "46,-238,12 42,-180,36 38,-110,34 34,-50,24 32,-14,14", 8, 19.0).on(3.0),
];

pub fn lena() -> Person {
    Person {
        head: WOMAN,
        neck: WOMAN_NECK,
        eye_at: v2(75.0, 0.0),
        eye: GENTLE_EYE,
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
        mouth: Mouth { y: 154.0, half_width: 27.0, lips: [6.0, 9.0] },
        skin: SkinTone {
            lit: rgb(0xffe6d6),
            turned: rgb(0xf8cdbb),
            shade: rgb(0xd9a3a6),
            deep: rgb(0xb07a92),
            edge: rgb(0xf09a80),
            line: rgb(0x6e3643),
            blush: rgb(0xf2786c),
            lip: rgb(0xd86a6c),
        },
        hair: LONG_HAIR,
        hair_tone: HairTone {
            root: rgb(0x3a3350),
            tip: rgb(0x5d5480),
            shade: rgb(0x211c36),
            strand: rgb(0x2a2440),
            shine: rgb(0xc9d0ff),
            line: rgb(0x151022),
        },
        hairline: &[(0.0, -160.0), (40.0, -140.0), (62.0, -90.0), (78.0, -40.0), (100.0, -30.0), (125.0, 40.0), (180.0, 90.0)],
    }
}
