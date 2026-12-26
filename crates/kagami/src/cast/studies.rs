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
    width: "0,0 54,14 64,50 66,92 65,190 68,223.12 78,249.04 108,274 150,302 196,344 206,392 0,442",
    front: "-60,0 -56,14 -30,50 4,92 0,197.2 -12,247.6 -8,282 10,322 30,357 40,392 0,442",
    back: "-60,0 -148,14 -132,50 -121,92 -122,190 -138,233.2 -160,272 -186,312 -206,357 -206,392 -50,442",
    middle: "-60,0 -84,14 -70,50 -58,92 -58,197.2 -74,254.8 -84,292 -90,322 -90,357 -90,392 -50,442",
    round: Round::Square("2.25,0 2.25,442"),
    slant: 0.0,
    nose: None,
    hills: &[],
};

const SLIM_CHEST: Plan = Plan {
    width: "0,240 58,247 92,272 142,298 196,322 230,362 242,422 238,512 228,612 224,772 0,832",
    front: "-60,240 -16,252 2,282 20,317 42,362 64,422 78,492 74,572 66,672 66,772 0,832",
    back: "-60,240 -128,252 -162,282 -190,317 -208,362 -218,422 -218,512 -208,772 -60,832",
    middle: "-60,240 -76,272 -88,322 -90,422 -80,572 -80,772 -60,832",
    round: Round::Square("2.25,240 2.25,832"),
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

const TIED_HAIR: &[Tuft] = &[
    // The tail at the neck. From the part the hair runs back to it over the ears, in a few broad locks.
    Tuft::new("180,20,8 180,34,20 180,66,26 178,130,28 176,250,16", "180,12,26 180,24,54 180,62,86 180,130,104 180,280,84", 3).rooted(0.7).parted(0.5).wavy(6.0).airy(0.7),
    Tuft::new("164,22,16 164,40,40 167,62,56 170,130,62 173,262,40", "196,22,16 196,40,42 194,62,60 190,130,70 187,290,50", 3).rooted(0.8).parted(0.5).wavy(8.0).airy(0.7),
    Tuft::new("-14,-212,30 90,-211,36 124,-180,36 146,-120,34 168,-44,26 179,8,20", "-8,-148,6 26,-164,30 62,-134,34 106,-74,30 152,0,21 178,24,18", 4).both().rooted(0.8).parted(0.95).loose(0.35).tips(0).airy(0.08),
    Tuft::new("-7,-143,3 24,-162,28 62,-134,33 106,-74,30 152,0,21 178,24,18", "85,-38,2 100,-50,12 126,-28,18 152,8,19 178,36,16", 3).both().on(0.6).bare().parted(0.95).loose(0.35).tips(0).airy(0.08),
    // Loose strands open like a curtain over the forehead.
    Tuft::new("0,-160,14 18,-162,34 46,-114,42 66,-54,38 75,8,28 77,72,20", "-3,-150,14 8,-150,32 24,-112,38 40,-70,36 51,-30,26 57,4,14", 2).on(3.0).rooted(0.45).parted(0.35).loose(0.4).tips(2),
    Tuft::new("-6,-160,14 -26,-162,34 -50,-114,42 -67,-54,38 -75,8,28 -78,60,20", "-3,-150,14 -14,-150,32 -30,-112,38 -46,-70,36 -57,-30,26 -62,0,14", 2).on(3.0).rooted(0.45).parted(0.35).loose(0.4).tips(2),
    Tuft::new("80,-50,6 84,0,14 85,60,18 80,140,20", "88,-34,6 93,10,14 92,60,18 86,120,18", 1).both().on(2.0).rooted(0.3).parted(0.2).wavy(7.0),
];

/// A woman of about 26 with her hair tied at the neck.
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
        hair: TIED_HAIR,
        hair_tone: HairTone::of(rgb(0x5b4038), rgb(0xe0b592)),
        volume: [30.0, 24.0],
        gloss: Gloss::Streaks,
        hairline: &[(0.0, -139.0), (14.0, -134.0), (32.0, -120.0), (47.0, -98.0), (62.0, -72.0), (76.0, -40.0), (88.0, 10.0), (100.0, -30.0), (125.0, 10.0), (150.0, 28.0), (180.0, 34.0)],
        glasses: None,
        chest: SLIM_CHEST,
        throat: Throat { neck: &["44,190 34,226 12,260.56"], chest: &["16,272 40,272 90,284 150,302"] },
        outfit: Outfit { base: LINEN, neckline: "-120,226! 120,226! 112,290 74,344 0,374 -74,344 -112,290!", collar: None, panels: &[], folds: &[] },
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
    width: "0,0 62,14 76,50 80,92 82,190 88,231.2 108,261.6 144,287.2 188,318 224,364 228,400 0,450",
    front: "-60,0 -56,14 -30,50 6,92 4,190 12,215.2 0,234.4 -2,274.4 10,320 36,365 40,400 0,450",
    back: "-60,0 -156,14 -142,50 -132,92 -134,200 -152,266.4 -176,300 -200,330 -220,365 -220,400 -50,450",
    middle: "-60,0 -88,14 -74,50 -62,92 -64,200 -78,266.4 -86,300 -90,330 -90,365 -90,400 -50,450",
    round: Round::Square("2.25,0 2.25,450"),
    slant: 0.0,
    nose: None,
    hills: &[],
};

const BROAD_CHEST: Plan = Plan {
    width: "0,272 60,276 112,292 180,314 244,340 282,382 296,450 292,540 280,640 276,780 0,840",
    front: "-60,272 -10,280 16,302 36,335 58,380 80,440 92,510 90,580 82,680 80,780 0,840",
    back: "-60,272 -138,280 -176,302 -206,335 -224,380 -234,440 -234,530 -224,780 -60,840",
    middle: "-60,272 -80,296 -92,340 -92,440 -82,580 -82,780 -60,840",
    round: Round::Square("2.25,272 2.25,840"),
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
    Tuft::new("180,-212,36 180,-132,44 180,-20,38 180,70,28 180,142,14", "112,-212,36 114,-132,42 118,-50,34 124,24,22 130,100,12", 3).both().rooted(0.5).parted(0.45).loose(0.8).tips(2).wavy(6.0),
    Tuft::new("116,-212,36 110,-150,42 106,-90,36 106,-46,24 114,12,14", "70,-205,36 74,-150,46 78,-100,38 84,-46,24 94,24,10", 2).both().on(1.0).rooted(0.5).parted(0.4).loose(0.9).tips(1).wavy(6.0),
    // The hair parts above the right eye. The short side falls over the temple.
    Tuft::new("30,-206,36 58,-186,50 78,-142,48 87,-86,36 94,-8,18", "26,-202,36 38,-178,54 48,-136,54 56,-84,42 62,-26,22", 3).on(2.0).rooted(0.4).parted(0.35).loose(0.7).tips(1).wavy(7.0),
    // The long side falls over the brow in a few large locks of unequal length.
    Tuft::new("24,-206,36 -18,-192,50 -56,-150,50 -78,-92,40 -88,0,20", "28,-202,36 10,-180,54 -14,-142,56 -34,-92,46 -46,-18,24", 3).on(3.0).rooted(0.4).parted(0.35).loose(0.7).tips(1).wavy(8.0),
    Tuft::new("26,-202,36 12,-178,56 -6,-140,59 -20,-92,49 -32,-12,26", "30,-202,36 36,-176,56 42,-138,57 44,-96,46 40,-40,26", 3).on(4.0).rooted(0.4).parted(0.30).loose(0.8).tips(1).wavy(9.0),
    // Loose locks break the outline.
    Tuft::new("170,-196,32 160,-160,50 150,-110,58 146,-46,66", "40,-206,34 56,-190,52 80,-154,60 98,-104,66", 3).both().on(2.0).rooted(0.3).parted(0.2).loose(0.9).tips(0),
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
        volume: [40.0, 22.0],
        gloss: Gloss::Streaks,
        hairline: &[(0.0, -158.0), (16.0, -162.0), (28.0, -168.0), (38.0, -156.0), (54.0, -122.0), (70.0, -52.0), (80.0, -24.0), (89.0, 34.0), (94.0, 6.0), (100.0, -30.0), (125.0, 50.0), (180.0, 96.0)],
        glasses: None,
        chest: BROAD_CHEST,
        throat: Throat { neck: &["58,200 42,244 14,284"], chest: &["16,292 50,294 110,310 180,330"] },
        outfit: Outfit { base: LINEN, neckline: "-130,242.4! 130,242.4! 122,310 78,360 0,388 -78,360 -122,310!", collar: None, panels: &[], folds: &[] },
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
    Tuft::new("180,-212,40 180,-132,46 180,-30,44 180,60,42 180,140,32", "108,-212,40 110,-132,46 113,-30,42 115,60,36 118,150,22", 3).both().hanging().rooted(0.7).parted(0.80).loose(0.55).tips(2),
    Tuft::new("116,-212,40 113,-132,46 111,-30,42 112,60,36 106,152,18", "66,-212,40 72,-138,47 77,-50,40 82,50,32 74,158,10", 2).both().hanging().on(1.0).rooted(0.7).parted(0.70).loose(0.5).tips(2),
    // The part lies on one side. The long side sweeps across the forehead.
    Tuft::new("36,-210,38 -4,-200,50 -44,-164,53 -72,-104,48 -84,-36,40 -86,66,26", "34,-172,14 14,-168,42 -14,-140,49 -40,-98,45 -56,-50,37 -67,4,22", 3).on(3.0).rooted(0.6).parted(0.55).loose(0.4).tips(1),
    Tuft::new("36,-206,38 10,-190,54 -22,-150,57 -44,-102,51 -58,-54,41 -66,-4,26", "36,-186,30 30,-172,54 14,-134,57 -4,-94,51 -20,-56,41 -31,-20,27", 2).on(4.0).rooted(0.6).parted(0.40).loose(0.4).tips(2),
    // The short side falls softly over the temple.
    Tuft::new("22,-210,38 58,-194,50 78,-146,50 86,-80,42 88,0,34 84,98,20", "26,-172,14 42,-162,40 56,-126,46 66,-80,41 72,-24,33 76,48,18", 3).on(2.5).rooted(0.6).parted(0.55).loose(0.4).tips(1),
    Tuft::new("26,-206,38 50,-188,54 66,-144,55 74,-96,47 78,-46,37 80,10,24", "24,-190,30 34,-174,54 45,-136,56 53,-96,49 58,-58,39 62,-24,25", 1).on(3.6).rooted(0.6).parted(0.40).loose(0.4).tips(2),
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
        volume: [40.0, 22.0],
        gloss: Gloss::Dashes,
        hairline: &[(0.0, -156.0), (20.0, -160.0), (36.0, -156.0), (54.0, -138.0), (68.0, -96.0), (78.0, -44.0), (88.0, 6.0), (100.0, -30.0), (125.0, 40.0), (180.0, 90.0)],
        glasses: None,
        chest: SLIM_CHEST,
        throat: Throat { neck: &["44,190 34,226 12,260.56"], chest: &["16,272 40,272 90,284 150,302"] },
        outfit: Outfit { base: DARK_WOOL, neckline: "-120,226! 120,226! 100,294 60,352 0,402 -60,352 -100,294!", collar: None, panels: &[], folds: &[] },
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
        throat: Throat { neck: &["58,200 42,244 14,284", "20,196 24,223.2 14,242.4"], chest: &["16,292 50,294 110,310 180,330"] },
        outfit: Outfit { base: DARK_WOOL, neckline: "-130,242.4! 130,242.4! 104,300 60,342 0,364 -60,342 -104,300!", collar: None, panels: &[], folds: &[] },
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
