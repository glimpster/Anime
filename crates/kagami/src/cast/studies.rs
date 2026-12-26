//! Four adults drawn as studies of the human face. Each head follows from three drawings: front, three-quarter, profile.

use genga::eye::{EyeShape, EyeTone};
use genga::figure::{Askew, Cloth, Ear, NoseInk, Outfit, Person, SkinTone, Throat};
use genga::groom::{Gloss, Tuft};
use genga::hair::HairTone;
use genga::lips::Mouth;
use genga::math::{rgb, v2};
use genga::sculpt::{Nose, Plan, Round};

const SOFT_HEAD: Plan = Plan {
    width: "0,-212 34,-208 66,-195 96,-168 116,-130 125,-92 126,-60 123,-20 124,20 122,42 118,62 111,82 101,101 89,118 75,135 60,151 45,165 31,177 17,186 0,190",
    front: "-35,-212 6,-208 48,-195 90,-168 118,-130 129,-92 132,-60 129,-36 121,-14 121,10 122,40 123,70 123,90 123,102 126,111 121.5,117 125.5,124 119,133 116,144 117,158 116,170 112,180 96,190",
    back: "-35,-212 -76,-208 -118,-195 -162,-168 -192,-126 -204,-90 -206,-60 -204,-20 -178,12 -118,36 -66,55 -42,75 -30,95 -18,115 -6,131 8,147 24,161 42,173 62,182 96,190",
    middle: "-35,-212 -42,-180 -34,-130 -18,-92 -4,-60 8,-20 14,20 18,60 24,90 32,117 46,140 62,160 78,175 88,184 96,190",
    round: Round::Quarter("-88,-212 -40,-206 -2,-195 32,-168 56,-130 70,-92 78,-60 79,-34 76,-6 79,20 77,45 71,72 63,98 56,117 45,136 36,152 27,166 18,177 6,186 -14,190"),
    slant: 0.0,
    nose: Some(Nose { root: -10.0, tip: 72.0, base: 86.0, length: 24.0, sweep: 1.55, width: [7.0, 10.0], wings: 2.0 }),
    hills: &[],
};

const SLIM_NECK: Plan = Plan {
    width: "0,0 64,14 76,50 78,92 77,181 80,206 92,226 126,245 171,267 220,304 230,352 0,402",
    front: "-60,0 -56,14 -28,50 9,92 5,186 -8,225 -4,252 16,282 37,317 48,352 5,402",
    back: "-60,0 -155,14 -138,50 -126,92 -127,181 -144,214 -168,244 -196,275 -218,317 -218,352 -49,402",
    middle: "-60,0 -86,14 -71,50 -58,92 -58,186 -75,231 -86,259 -92,282 -92,317 -92,352 -49,402",
    round: Round::Square("2.25,0 2.25,402"),
    slant: 0.0,
    nose: None,
    hills: &[],
};

const SLIM_CHEST: Plan = Plan {
    width: "0,219 68,225 109,244 163,264 220,282 256,322 269,382 264,472 254,572 249,732 0,792",
    front: "-60,219 -12,229 7,252 26,279 50,322 74,382 89,452 85,532 76,632 76,732 5,792",
    back: "-60,219 -133,229 -170,252 -200,279 -220,322 -231,382 -231,472 -220,732 -60,792",
    middle: "-60,219 -77,244 -90,282 -92,382 -82,532 -82,732 -60,792",
    round: Round::Square("2.25,219 2.25,792"),
    slant: 0.0,
    nose: None,
    hills: &[],
};

const CLEAR_EYE: EyeShape = EyeShape {
    upper: "-33,9 -28,-3 -17,-14 -2,-19 14,-17 27,-8 35,3",
    upper_closed: "-33,11 -27,15 -16,19 -2,21 14,19 26,13 35,5",
    lower: "-33,9 -24,16 -10,21 6,21 21,15 35,3",
    lower_closed: "-33,11 -25,17 -11,21 6,22 21,16 35,5",
    crease: "-23,-18 -10,-27 6,-29 22,-24 36,-11",
    crease_closed: "-27,2 -13,8 4,9 20,3 36,-4",
    iris: v2(0.0, -1.5),
    iris_size: v2(17.5, 23.0),
    lash: [1.4, 6.2, 6.6],
    wing: v2(8.0, -4.0),
    lower_line: [0.45, 0.95],
    pupil: 0.48,
    spikes: &[(0.93, v2(11.0, -7.0)), (0.80, v2(6.0, -9.0))],
    glint: v2(-0.42, -0.42),
    glint_size: v2(0.36, 0.28),
};

const LINEN: Cloth = Cloth { lit: rgb(0xe9e6e2), shade: rgb(0xa7a3b4), deep: rgb(0x837f96), line: rgb(0x3c3644), ribs: 0 };

const FAIR: SkinTone = SkinTone::of(rgb(0xfbe3d4), rgb(0xd7a29d), rgb(0x4b2a30));

const LAYERED_HAIR: &[Tuft] = &[
    // Long hair behind the shoulders, then the sides, then the locks that frame the face.
    Tuft::new("180,-212,40 180,-132,52 180,0,54 180,180,42 178,400,26", "98,-212,40 100,-132,52 102,0,54 108,170,48 114,400,40", 4).both().hanging().rooted(0.3).parted(0.65).wavy(10.0),
    Tuft::new("108,-212,40 106,-132,52 104,0,52 102,140,44 98,330,40", "62,-212,40 66,-140,52 71,-50,46 76,70,36 70,290,34", 2).both().hanging().on(1.0).rooted(0.3).parted(0.62).wavy(10.0),
    Tuft::new("82,-206,40 82,-146,52 82,-70,44 80,10,30 74,90,22 64,196,14", "44,-206,40 50,-146,54 55,-76,40 54,0,16 49,70,12 48,150,10", 2).both().on(2.0).rooted(0.5).parted(0.55).wavy(6.0).airy(0.4),
    // The fringe opens above the right eye. The long side sweeps over the brow.
    Tuft::new("22,-208,40 -14,-196,54 -46,-150,58 -64,-96,46 -72,-12,24", "24,-196,40 8,-180,58 -12,-138,60 -26,-88,48 -36,-4,20", 3).on(3.0).rooted(0.6).parted(0.60).tips(1).loose(0.5).airy(0.4),
    Tuft::new("24,-204,40 14,-184,58 0,-140,60 -12,-92,48 -26,-8,20", "26,-200,40 30,-178,58 32,-134,58 28,-90,46 18,-10,18", 2).on(4.0).rooted(0.6).parted(0.55).tips(1).loose(0.5).airy(0.4),
    Tuft::new("22,-208,40 50,-190,54 66,-146,56 74,-92,46 78,0,24", "24,-200,40 34,-180,58 40,-138,58 44,-92,46 46,-10,20", 2).on(3.4).rooted(0.6).parted(0.58).tips(1).loose(0.5).airy(0.4),
];

/// A woman of about 26 with long layered hair.
pub fn aoi() -> Person {
    Person {
        head: SOFT_HEAD,
        neck: SLIM_NECK,
        eye_at: v2(71.0, 0.0),
        eye: CLEAR_EYE,
        eye_size: 1.0,
        eye_tone: EyeTone::of([rgb(0x2a1614), rgb(0x7a4628), rgb(0xd99c58)], rgb(0x2a1a1e), rgb(0x9a5f5a)),
        brow: "-35,-34 -20,-40 4,-45 26,-45 45,-38 57,-29",
        brow_width: 5.0,
        brow_color: rgb(0x3b2a2a),
        nose: NoseInk { ridge: 0.42, wedge: [0.45, 11.0], under: 0.0, nostrils: 1.4 },
        mouth: Mouth { y: 117.0, half_width: 25.0, lips: [5.0, 8.0], tint: 0.62, bow: 0.8, corners: 0.8 },
        askew: Askew { eye: v2(0.8, 1.2), eye_size: 0.985, lid: 0.03, brow: 1.6, mouth: 0.8, nose: 0.9, chin: -1.4 },
        ear: Ear { depth: -24.0, top: -22.0, bottom: 74.0 },
        skin: FAIR,
        hollows: &[],
        marks: &[],
        sheer: 0.2,
        hair: LAYERED_HAIR,
        hair_tone: HairTone::of(rgb(0x5b4038), rgb(0xe0b592)),
        volume: [44.0, 38.0],
        gloss: Gloss::Streaks,
        hairline: &[(0.0, -146.0), (30.0, -142.0), (50.0, -112.0), (66.0, -72.0), (80.0, -36.0), (90.0, 20.0), (125.0, 60.0), (180.0, 110.0)],
        glasses: None,
        chest: SLIM_CHEST,
        throat: Throat { neck: &["52,181 40,209 14,235"], chest: &["19,244 47,244 106,253 171,267"] },
        outfit: Outfit { base: LINEN, neckline: "-139,209! 139,209! 131,258 87,304 0,334 -87,304 -131,258!", collar: None, panels: &[], folds: &[] },
    }
}

const STRONG_HEAD: Plan = Plan {
    width: "0,-212 34,-208 66,-195 96,-168 114,-130 121,-92 122,-60 119,-20 120,20 119,45 116,72 111,98 105,120 94,138 78,156 62,173 47,188 34,200 22,208 0,212",
    front: "-35,-212 6,-208 48,-195 90,-168 118,-130 130,-92 136,-60 138,-36 125,-10 122,10 123,40 124,75 125,100 126,118 129,129 124,137 128,146 121,157 119,170 122,186 120,198 112,206 96,212",
    back: "-35,-212 -76,-208 -118,-195 -162,-168 -192,-126 -204,-90 -206,-60 -204,-20 -178,14 -120,40 -72,62 -52,85 -44,108 -34,126 -14,144 6,160 26,175 48,189 68,200 96,212",
    middle: "-35,-212 -42,-180 -34,-130 -18,-92 -4,-60 6,-20 10,20 12,60 16,100 26,130 42,155 60,176 78,194 90,204 96,212",
    round: Round::Quarter("-88,-212 -40,-206 -2,-195 32,-168 54,-130 68,-92 77,-60 81,-34 72,-6 76,20 74,48 69,78 63,106 57,130 48,150 39,168 31,184 23,197 8,207 -14,212"),
    slant: 0.0,
    nose: Some(Nose { root: -12.0, tip: 86.0, base: 102.0, length: 33.0, sweep: 1.15, width: [8.5, 12.0], wings: 4.0 }),
    hills: &[],
};

const STRONG_NECK: Plan = Plan {
    width: "0,0 73,14 90,50 94,92 97,181 104,213 126,236 165,256 211,279 249,324 254,360 0,410",
    front: "-60,0 -56,14 -28,50 11,92 9,181 18,200 5,215 3,246 16,281 44,325 48,360 5,410",
    back: "-60,0 -164,14 -149,50 -138,92 -140,188 -159,240 -185,266 -211,290 -233,325 -233,360 -49,410",
    middle: "-60,0 -90,14 -75,50 -62,92 -64,188 -79,240 -88,266 -92,290 -92,325 -92,360 -49,410",
    round: Round::Square("2.25,0 2.25,410"),
    slant: 0.0,
    nose: None,
    hills: &[],
};

const BROAD_CHEST: Plan = Plan {
    width: "0,244 71,247 131,259 203,276 271,300 311,342 326,410 322,500 309,600 305,740 0,800",
    front: "-60,244 -6,250 22,267 44,295 67,340 91,400 104,470 102,540 93,640 91,740 5,800",
    back: "-60,244 -144,250 -185,267 -218,295 -237,340 -248,400 -248,490 -237,740 -60,800",
    middle: "-60,244 -82,262 -95,300 -95,400 -84,540 -84,740 -60,800",
    round: Round::Square("2.25,244 2.25,800"),
    slant: 0.0,
    nose: None,
    hills: &[],
};

const CALM_EYE: EyeShape = EyeShape {
    upper: "-34,8 -27,0 -14,-7 2,-10 18,-9 32,-1 38,6",
    upper_closed: "-34,10 -26,13 -13,15 3,16 18,14 31,10 38,8",
    lower: "-34,8 -23,13 -8,16 8,16 24,12 38,6",
    lower_closed: "-34,10 -24,15 -9,17 8,17 24,13 38,8",
    crease: "-28,-6 -12,-14 4,-16 22,-14 40,-3",
    crease_closed: "-28,2 -13,5 4,6 22,2 40,-1",
    iris: v2(1.0, -1.5),
    iris_size: v2(15.5, 18.0),
    lash: [1.6, 5.0, 4.6],
    wing: v2(6.0, 0.5),
    lower_line: [0.30, 1.0],
    pupil: 0.46,
    spikes: &[],
    glint: v2(-0.42, -0.30),
    glint_size: v2(0.32, 0.26),
};

const UNRULY_HAIR: &[Tuft] = &[
    Tuft::new("180,-212,56 180,-132,66 180,-20,54 180,80,36 180,190,18", "112,-212,56 114,-132,62 118,-50,50 124,34,34 130,140,16", 3).both().rooted(0.5).parted(0.5).loose(0.8).tips(2).wavy(6.0),
    Tuft::new("116,-212,56 110,-150,64 106,-90,56 104,-30,42 108,66,18", "62,-205,56 66,-150,64 68,-100,48 68,-46,28 70,62,7", 2).both().on(1.0).rooted(0.5).parted(0.5).loose(0.9).tips(1).wavy(6.0),
    // The fringe falls over the brows and between the eyes, in large locks of unequal length.
    Tuft::new("34,-206,56 64,-186,66 78,-142,62 84,-86,46 86,30,18", "30,-202,56 40,-178,70 42,-136,68 42,-84,52 38,-4,22", 3).on(2.0).rooted(0.5).parted(0.50).loose(0.7).tips(1).wavy(7.0),
    Tuft::new("22,-206,56 -22,-192,66 -60,-150,64 -78,-92,46 -86,24,18", "26,-202,56 4,-180,70 -18,-142,70 -34,-92,54 -42,12,22", 3).on(3.0).rooted(0.5).parted(0.50).loose(0.7).tips(1).wavy(8.0),
    Tuft::new("24,-202,56 10,-178,74 -8,-140,72 -20,-92,56 -26,22,22", "30,-202,56 36,-176,74 38,-138,70 34,-92,54 20,2,20", 2).on(4.0).rooted(0.5).parted(0.45).loose(0.8).tips(1).wavy(9.0),
];

/// A man of about 31 with unruly hair.
pub fn ren() -> Person {
    Person {
        head: STRONG_HEAD,
        neck: STRONG_NECK,
        eye_at: v2(66.0, 0.0),
        eye: CALM_EYE,
        eye_size: 1.0,
        eye_tone: EyeTone::of([rgb(0x1c2226), rgb(0x3d5560), rgb(0x8fb0b4)], rgb(0x1a1418), rgb(0x7a4c4c)),
        brow: "-42,-15 -28,-22 -6,-27 18,-30 40,-28 58,-19",
        brow_width: 8.0,
        brow_color: rgb(0x231a1c),
        nose: NoseInk { ridge: 0.28, wedge: [0.36, 13.0], under: 0.0, nostrils: 1.6 },
        mouth: Mouth { y: 137.0, half_width: 33.0, lips: [4.5, 8.5], tint: 0.12, bow: 0.5, corners: 0.0 },
        askew: Askew { eye: v2(0.0, -1.5), eye_size: 1.0, lid: 0.05, brow: 2.6, mouth: -1.3, nose: 1.6, chin: 1.8 },
        ear: Ear { depth: -26.0, top: -22.0, bottom: 88.0 },
        skin: SkinTone::of(rgb(0xf2d0b8), rgb(0xc08c84), rgb(0x3a1f24)),
        hollows: &[],
        marks: &[],
        sheer: 0.15,
        hair: UNRULY_HAIR,
        hair_tone: HairTone::of(rgb(0x3f383b), rgb(0x7f8898)),
        volume: [50.0, 30.0],
        gloss: Gloss::Streaks,
        hairline: &[(0.0, -158.0), (16.0, -162.0), (28.0, -168.0), (38.0, -156.0), (54.0, -122.0), (70.0, -52.0), (80.0, -24.0), (89.0, 34.0), (94.0, 6.0), (100.0, -30.0), (125.0, 50.0), (180.0, 96.0)],
        glasses: None,
        chest: BROAD_CHEST,
        throat: Throat { neck: &["68,188 50,222 17,253"], chest: &["19,259 59,261 129,273 203,290"] },
        outfit: Outfit { base: LINEN, neckline: "-150,221! 150,221! 141,273 92,320 0,348 -92,320 -141,273!", collar: None, panels: &[], folds: &[] },
    }
}

const CALM_HEAD: Plan = Plan {
    width: "0,-212 34,-208 66,-195 96,-168 116,-130 124,-92 125,-60 122,-20 123,20 121,45 117,70 110,93 100,115 87,136 71,156 55,172 39,185 25,194 13,199 0,201",
    front: "-35,-212 6,-208 48,-195 90,-168 118,-130 129,-92 133,-60 132,-36 122,-12 121,10 122,40 123,75 123,95 123,108 127,117 122,124 126.5,132 119,142 116,154 117,168 116,181 111,192 96,201",
    back: "-35,-212 -76,-208 -118,-195 -162,-168 -192,-126 -204,-90 -206,-60 -204,-20 -178,14 -118,38 -68,60 -46,80 -36,100 -26,120 -10,138 8,155 28,170 48,183 66,193 96,201",
    middle: "-35,-212 -42,-180 -34,-130 -18,-92 -4,-60 7,-20 12,20 16,60 21,95 30,124 46,148 62,168 78,184 88,195 96,201",
    round: Round::Quarter("-88,-212 -40,-206 -2,-195 32,-168 56,-130 70,-92 78,-60 80,-34 74,-6 79,22 77,48 71,76 64,102 57,123 47,143 38,160 29,175 19,188 6,197 -14,201"),
    slant: 0.0,
    nose: Some(Nose { root: -12.0, tip: 80.0, base: 94.0, length: 28.0, sweep: 1.25, width: [7.5, 11.0], wings: 3.0 }),
    hills: &[],
};

const HEAVY_EYE: EyeShape = EyeShape {
    upper: "-34,8 -28,-4 -16,-14 0,-18 17,-15 30,-5 38,6",
    upper_closed: "-33,10 -26,14 -14,17 1,18 16,16 29,12 38,7",
    lower: "-34,8 -24,15 -9,19 8,19 24,14 38,6",
    lower_closed: "-33,10 -24,16 -10,18 6,18 24,15 38,7",
    crease: "-28,-15 -14,-25 4,-28 22,-24 40,-9",
    crease_closed: "-28,1 -13,6 4,7 22,3 40,-3",
    iris: v2(0.0, -2.0),
    iris_size: v2(16.5, 22.0),
    lash: [1.6, 5.6, 6.4],
    wing: v2(8.0, -1.0),
    lower_line: [0.35, 1.0],
    pupil: 0.48,
    spikes: &[(0.94, v2(10.0, -4.0))],
    glint: v2(-0.40, -0.30),
    glint_size: v2(0.30, 0.26),
};

const BOBBED_HAIR: &[Tuft] = &[
    Tuft::new("180,-212,44 180,-132,54 180,-30,56 180,60,54 180,160,34", "106,-212,44 108,-132,54 110,-30,56 112,60,52 112,170,28", 3).both().hanging().rooted(0.7).parted(0.80).loose(0.4).tips(1),
    Tuft::new("112,-212,44 110,-132,54 108,-30,56 108,60,50 100,176,20", "66,-212,44 70,-138,54 74,-50,46 76,50,34 66,184,8", 2).both().hanging().on(1.0).rooted(0.7).parted(0.74).loose(0.4).tips(1),
    // The side locks run past the cheek to the jaw.
    Tuft::new("86,-208,44 86,-146,54 84,-60,46 80,30,30 62,186,7", "46,-208,44 52,-146,54 57,-70,40 55,10,16 45,160,6", 2).both().on(2.0).rooted(0.7).parted(0.66).loose(0.4).tips(1).airy(0.4),
    // A full fringe ends above the eyes.
    Tuft::new("10,-210,44 -24,-196,56 -50,-150,58 -64,-96,44 -70,-14,22", "12,-206,44 4,-184,60 -2,-142,62 -6,-94,50 -8,-20,24", 3).on(3.0).rooted(0.7).parted(0.72).loose(0.35).tips(1).airy(0.4),
    Tuft::new("12,-210,44 40,-196,56 58,-150,58 68,-96,44 72,-10,22", "10,-206,44 4,-184,60 -2,-142,62 -6,-94,50 -8,-18,24", 3).on(3.4).rooted(0.7).parted(0.72).loose(0.35).tips(1).airy(0.4),
    // A few thin locks fall out of order and break the outline.
    Tuft::new("-8,-206,46 -14,-180,64 -18,-138,66 -16,-92,54 -4,-10,24", "2,-206,46 0,-180,64 -4,-138,66 -2,-92,54 6,-4,24", 1).on(4.4).rooted(0.4).parted(0.35).tips(0).airy(0.6),
    Tuft::new("60,-206,48 72,-150,68 78,-70,66 82,20,56 74,120,40", "54,-206,48 66,-150,68 72,-70,66 76,20,56 68,128,38", 1).both().on(3.0).rooted(0.3).parted(0.2).loose(0.9).tips(0).airy(0.8),
];

/// A woman of about 35 with a bob.
pub fn shiori() -> Person {
    Person {
        head: CALM_HEAD,
        neck: SLIM_NECK,
        eye_at: v2(68.0, 0.0),
        eye: HEAVY_EYE,
        eye_size: 1.0,
        eye_tone: EyeTone::of([rgb(0x20242e), rgb(0x434c5c), rgb(0x8d98a8)], rgb(0x17121a), rgb(0x7d4a50)),
        brow: "-37,-26 -20,-34 4,-40 26,-41 46,-34 59,-23",
        brow_width: 5.5,
        brow_color: rgb(0x1f1a22),
        nose: NoseInk { ridge: 0.18, wedge: [0.0, 0.0], under: 7.0, nostrils: 1.9 },
        mouth: Mouth { y: 124.0, half_width: 28.0, lips: [7.0, 11.0], tint: 0.92, bow: 0.9, corners: 0.4 },
        askew: Askew { eye: v2(0.0, 1.0), eye_size: 0.98, lid: 0.04, brow: -1.6, mouth: 1.3, nose: -1.1, chin: 1.2 },
        ear: Ear { depth: -26.0, top: -22.0, bottom: 80.0 },
        skin: SkinTone { lip: rgb(0xb84f58), ..SkinTone::of(rgb(0xf6dccb), rgb(0xc4938f), rgb(0x3e2229)) },
        hollows: &["34,-14! 46,-22 58,-25! 50,-16 42,-8 36,0 33,6!"],
        marks: &["34,17 44,24 58,27 72,25"],
        sheer: 0.12,
        hair: BOBBED_HAIR,
        hair_tone: HairTone::of(rgb(0x3a3547), rgb(0x9aa2c8)),
        volume: [46.0, 40.0],
        gloss: Gloss::Dashes,
        hairline: &[(0.0, -156.0), (20.0, -160.0), (36.0, -156.0), (54.0, -138.0), (68.0, -96.0), (78.0, -44.0), (88.0, 6.0), (100.0, -30.0), (125.0, 40.0), (180.0, 90.0)],
        glasses: None,
        chest: SLIM_CHEST,
        throat: Throat { neck: &["52,181 40,209 14,235"], chest: &["19,244 47,244 106,253 171,267"] },
        outfit: Outfit { base: DARK_WOOL, neckline: "-139,209! 139,209! 118,261 71,312 0,362 -71,312 -118,261!", collar: None, panels: &[], folds: &[] },
    }
}

const DARK_WOOL: Cloth = Cloth { lit: rgb(0x4a4458), shade: rgb(0x2c2838), deep: rgb(0x1e1b28), line: rgb(0x100d16), ribs: 0 };

const OLD_HEAD: Plan = Plan {
    width: "0,-212 34,-208 66,-195 96,-168 114,-130 120,-92 120,-60 118,-20 120,10 121,35 116,60 111,85 109,108 107,128 97,146 82,163 66,178 51,191 37,203 25,211 0,216",
    front: "-35,-212 6,-208 48,-195 90,-168 118,-130 130,-92 136,-60 140,-36 126,-10 121,10 122,40 123,75 124,102 124,122 126,133 120,140 124,149 117,160 118,173 123,188 121,201 112,210 96,216",
    back: "-35,-212 -76,-208 -118,-195 -162,-168 -192,-126 -204,-90 -206,-60 -204,-20 -178,14 -120,40 -72,62 -54,85 -46,108 -36,128 -16,146 4,162 24,178 46,192 66,203 96,216",
    middle: "-35,-212 -42,-180 -34,-130 -18,-92 -4,-60 6,-20 10,20 12,60 16,100 26,130 42,155 60,178 78,196 90,208 96,216",
    round: Round::Quarter("-88,-212 -40,-206 -2,-195 32,-168 54,-130 68,-92 77,-60 83,-34 72,-6 79,16 76,40 67,66 60,92 57,115 54,135 48,154 40,172 32,188 24,201 8,211 -14,216"),
    slant: 0.0,
    nose: Some(Nose { root: -12.0, tip: 90.0, base: 107.0, length: 37.0, sweep: 1.0, width: [9.5, 14.0], wings: 5.5 }),
    hills: &[],
};

const TIRED_EYE: EyeShape = EyeShape {
    upper: "-32,7 -26,0 -14,-6 1,-8 16,-6 29,2 38,9",
    upper_closed: "-32,9 -25,11 -13,13 2,14 17,13 29,11 38,10",
    lower: "-32,7 -22,11 -8,14 8,14 23,12 38,9",
    lower_closed: "-32,9 -23,12 -9,14 7,14 23,12 38,10",
    crease: "-32,-6 -16,-14 4,-15 24,-9 44,6",
    crease_closed: "-32,0 -16,2 4,3 24,3 44,6",
    iris: v2(0.0, -1.5),
    iris_size: v2(13.0, 15.5),
    lash: [1.8, 4.2, 3.8],
    wing: v2(5.0, 2.5),
    lower_line: [0.10, 1.0],
    pupil: 0.46,
    spikes: &[],
    glint: v2(-0.42, -0.22),
    glint_size: v2(0.30, 0.26),
};

const GREY_HAIR: &[Tuft] = &[
    Tuft::new("180,-200,10 180,-132,30 180,-20,30 180,60,20 180,124,8", "120,-200,10 122,-132,28 126,-50,27 130,10,17 134,76,6", 3).both().rooted(0.6).parted(0.55).tips(1),
    // Combed back from a high forehead and from the temples.
    Tuft::new("84,-24,3 98,-40,13 118,-20,17 138,22,12", "50,-112,4 72,-142,20 104,-128,24 136,-64,22", 3).both().on(1.0).bare().parted(0.55).loose(0.6).tips(1).airy(0.3),
    Tuft::new("50,-112,4 72,-150,22 110,-140,28 148,-80,25", "24,-152,4 46,-190,28 100,-198,34 152,-136,31", 3).both().on(1.6).bare().parted(0.6).loose(0.6).tips(1).airy(0.3),
    Tuft::new("26,-150,4 40,-192,30 100,-206,36 158,-156,33", "-26,-146,4 -34,-192,30 -110,-208,36 -168,-164,33", 5).on(2.0).bare().parted(0.65).loose(0.6).tips(1).airy(0.3),
];

/// A man of about 62 with grey hair and a face full of lines.
pub fn genzo() -> Person {
    Person {
        head: OLD_HEAD,
        neck: STRONG_NECK,
        eye_at: v2(63.0, 0.0),
        eye: TIRED_EYE,
        eye_size: 1.0,
        eye_tone: EyeTone::of([rgb(0x221a18), rgb(0x4e3c30), rgb(0x93775c)], rgb(0x1c1416), rgb(0x74484a)),
        brow: "-42,-13 -28,-22 -6,-28 18,-30 40,-24 56,-10",
        brow_width: 11.0,
        brow_color: rgb(0x6a6468),
        nose: NoseInk { ridge: 0.10, wedge: [0.12, 17.0], under: 6.0, nostrils: 2.2 },
        mouth: Mouth { y: 140.0, half_width: 35.0, lips: [3.0, 7.0], tint: 0.06, bow: 0.25, corners: -1.6 },
        askew: Askew { eye: v2(0.5, 2.2), eye_size: 0.96, lid: 0.14, brow: -3.5, mouth: -2.0, nose: 2.4, chin: -2.8 },
        ear: Ear { depth: -28.0, top: -24.0, bottom: 98.0 },
        skin: SkinTone::of(rgb(0xe9c4a6), rgb(0xb07f74), rgb(0x36201f)),
        hollows: &["28,-12! 40,-20 52,-22! 44,-12 36,-3 32,8!", "105,58! 100,84 90,108 80,128! 88,104 96,82!"],
        marks: &[
            "32,17 44,26 60,29 80,23", "-32,17 -44,26 -60,29 -80,23",
            "36,28 50,37 68,39", "-36,28 -50,37 -68,39",
            "101,10 111,5 117,-4", "102,14 112,14 119,10", "100,19 109,24 115,27",
            "-101,10 -111,5 -117,-4", "-102,14 -112,14 -119,10", "-100,19 -109,24 -115,27",
            "-62,-84 -30,-90 -6,-89", "10,-89 34,-91 62,-84", "-46,-66 0,-71 48,-66",
            "-8,-24 -11,-34 -9,-44", "9,-24 13,-36 12,-46",
            "20,92 33,102 43,118 48,136", "-20,92 -33,102 -43,118 -48,136",
            "44,146 49,155 48,166", "-44,146 -49,155 -48,166",
        ],
        sheer: 0.0,
        hair: GREY_HAIR,
        hair_tone: HairTone::of(rgb(0xa9a5a8), rgb(0xdedce2)),
        volume: [26.0, 12.0],
        gloss: Gloss::Streaks,
        hairline: &[(0.0, -145.0), (24.0, -149.0), (44.0, -120.0), (62.0, -90.0), (76.0, -44.0), (82.0, -14.0), (90.0, 40.0), (95.0, 8.0), (100.0, -30.0), (125.0, 50.0), (180.0, 90.0)],
        glasses: None,
        chest: BROAD_CHEST,
        throat: Throat { neck: &["68,188 50,222 17,253", "24,185 28,206 17,221"], chest: &["19,259 59,261 129,273 203,290"] },
        outfit: Outfit { base: DARK_WOOL, neckline: "-150,221! 150,221! 122,266 71,302 0,324 -71,302 -122,266!", collar: None, panels: &[], folds: &[] },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use genga::figure::{NAPE, eye_frame};
    use genga::form::Stance;
    use genga::sculpt::Sculpt;

    #[test]
    fn the_near_eye_keeps_its_place_and_a_natural_width_while_the_head_turns() {
        for person in [aoi(), ren(), shiori(), genzo()] {
            let head = Sculpt::new(&person.head);
            let mut last = 1.0;
            for degrees in 0..=90 {
                let stance = Stance { turn: (degrees as f32).to_radians(), nod: 0.0, tilt: 0.0, pivot: NAPE };
                // The chart moves places behind the edge of the face onto the edge. The near eye never lies there.
                let moved = (head.chart(&stance)(person.eye_at) - stance.see(head.face(person.eye_at))).length();
                assert!(moved < 0.5, "at {degrees} degrees the eye is {moved} away from its place");
                let width = eye_frame(&head, &stance, person.eye_at, person.eye_size).across.length();
                assert!((0.36..1.2).contains(&width), "at {degrees} degrees the eye has {width} of its width");
                assert!((width - last).abs() < 0.08, "at {degrees} degrees the width jumps from {last} to {width}");
                last = width;
            }
        }
    }
}
