//! People of the engine in the light of a film: evening, night and fire.

use crate::cast::{people, studies};
use crate::{backdrop, city, weather};
use genga::canvas::{Canvas, Paint};
use genga::figure::{self, Acting, Cloth, Collar, Light, NAPE, Outfit, Panel, Person, Rim, SPINE};
use genga::form::Stance;
use genga::hair::Wind;
use genga::math::{Affine, V2, V3, hash, lerp, rgb, v2, v3};
use genga::pen::Pen;
use genga::post::{Grade, finish};
use genga::raster::Path;
use genga::sculpt::Plan;

/// The sun stands low behind the city. Its light burns on every edge; the side toward the viewer lies in violet shade.
const SUNSET: Light = Light {
    toward: v3(-0.80, -0.22, 0.42),
    border: 0.16,
    key: v3(1.02, 0.74, 0.68),
    ambient: v3(0.66, 0.52, 0.80),
    sky: v3(1.25, 0.72, 0.86),
    rims: [
        Some(Rim { toward: v2(-1.0, -0.35), width: 2.6, color: v3(2.1, 0.85, 0.34) }),
        Some(Rim { toward: v2(0.8, -0.7), width: 2.2, color: v3(0.62, 0.52, 0.95) }),
    ],
};

/// One cold window light and the dark.
const NIGHT: Light = Light {
    toward: v3(-0.86, -0.30, 0.18),
    border: 0.22,
    key: v3(0.62, 0.76, 1.02),
    ambient: v3(0.13, 0.13, 0.26),
    sky: v3(0.62, 0.76, 1.02),
    rims: [
        Some(Rim { toward: v2(-1.0, -0.4), width: 2.0, color: v3(0.75, 1.0, 1.7) }),
        Some(Rim { toward: v2(1.0, -0.25), width: 2.8, color: v3(1.7, 0.10, 0.12) }),
    ],
};

pub fn lena_evening(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let mut plate = backdrop::evening(width, height);
    city::river(&mut plate, backdrop::water_line(backdrop::EVENING_VIEW, height), V3::splat(1.0), time);
    let mut scene = plate.resized(480, 270);
    scene.adjust(|_, _, p| [p[0] * 0.07, p[1] * 0.07, p[2] * 0.09, 1.0]);
    let mut canvas = plate.defocused(3.0 * scale);
    let place = Affine::scale(1.62 * scale, 1.62 * scale).then(Affine::translate(1090.0 * scale, 560.0 * scale));
    let acting = Acting {
        head: Stance { turn: 0.44, nod: -0.05, tilt: -0.07, pivot: NAPE },
        chest: Stance { turn: 0.10, nod: 0.0, tilt: 0.0, pivot: SPINE },
        open: 0.92,
        gaze: v2(-4.0, -1.0),
        mouth: 0.0,
        smile: 0.35,
        lead: 0.3,
        brows: v2(0.0, 0.3),
        wind: Wind { time: time + 0.4, swing: 34.0, push: v2(120.0, -46.0), period: 2.4 },
        scene: Some(&scene),
    };
    figure::draw(&mut Pen::new(&mut canvas, place, 0), &people::lena(), &acting, &SUNSET);
    let grade = Grade { bloom: 0.55, bloom_from: 0.62, vignette: 0.22, grain: 0.012, saturation: 1.08, ..Grade::default() };
    finish(&canvas, &grade, 0)
}

pub fn reiji_night(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let city = backdrop::night_city(width, height);
    let scene = city.resized(480, 270);
    let mut canvas = city.defocused(14.0 * scale);
    weather::wet_glass(&mut canvas, &city.defocused(3.0 * scale), time, 1.0, 5);
    let mut canvas = canvas.defocused(1.6 * scale);
    let place = Affine::scale(1.62 * scale, 1.62 * scale).then(Affine::translate(1010.0 * scale, 520.0 * scale));
    let acting = Acting {
        head: Stance { turn: 0.50, nod: 0.13, tilt: 0.03, pivot: NAPE },
        chest: Stance { turn: 0.15, nod: 0.0, tilt: 0.0, pivot: SPINE },
        open: 0.88,
        gaze: v2(-5.0, -2.0),
        mouth: 0.0,
        smile: 0.0,
        lead: 0.3,
        brows: v2(0.25, 0.0),
        wind: Wind::STILL,
        scene: Some(&scene),
    };
    figure::draw(&mut Pen::new(&mut canvas, place, 0), &people::kagami(), &acting, &NIGHT);
    let dark = Paint::Linear { from: v2(0.0, height as f32 * 0.55), to: v2(0.0, height as f32), start: V3::splat(1.0), end: rgb(0x8890b0) };
    canvas.tint(dark);
    let grade = Grade {
        bloom: 0.6,
        bloom_from: 0.6,
        vignette: 0.5,
        grain: 0.02,
        contrast: 1.12,
        shadows: v3(0.90, 0.97, 1.14),
        ..Grade::default()
    };
    finish(&canvas, &grade, 0)
}

/// Sun through leaves, from behind on the left. The face lies in bright green shade.
const LEAFLIGHT: Light = Light {
    toward: v3(-0.62, -0.60, 0.50),
    border: 0.10,
    key: v3(0.92, 0.87, 0.79),
    ambient: v3(0.60, 0.70, 0.74),
    sky: v3(1.15, 1.12, 0.80),
    rims: [
        Some(Rim { toward: v2(-0.8, -0.8), width: 2.4, color: v3(1.7, 1.6, 0.95) }),
        Some(Rim { toward: v2(0.9, 0.1), width: 1.6, color: v3(0.36, 0.62, 0.42) }),
    ],
};

/// The blue hour in the snow with the light of a shop window from the right.
const SNOWLIGHT: Light = Light {
    toward: v3(0.78, -0.18, 0.60),
    border: 0.12,
    key: v3(0.96, 0.77, 0.66),
    ambient: v3(0.42, 0.47, 0.76),
    sky: v3(0.78, 0.86, 1.15),
    rims: [Some(Rim { toward: v2(1.0, -0.3), width: 2.4, color: v3(1.9, 1.05, 0.45) }), Some(Rim { toward: v2(-0.9, -0.5), width: 1.8, color: v3(0.36, 0.52, 1.05) })],
};

/// A single lamp at the side of a dark room.
const LAMPLIGHT: Light = Light {
    toward: v3(-0.84, -0.34, 0.36),
    border: 0.10,
    key: v3(1.06, 0.80, 0.56),
    ambient: v3(0.20, 0.15, 0.20),
    sky: v3(1.0, 0.74, 0.50),
    rims: [Some(Rim { toward: v2(-1.0, -0.3), width: 2.0, color: v3(1.6, 0.95, 0.42) }), Some(Rim { toward: v2(1.0, -0.5), width: 1.6, color: v3(0.16, 0.22, 0.42) })],
};

/// A shirt that is open at the neck.
const OPEN_SHIRT: Collar = Collar {
    opening: "-40,220! 40,220! 58,290 82,352! 112,328 152,306 260,288 400,284! 400,420! -400,420! -400,284! -260,288 -152,306 -112,328 -82,352! -58,290",
    seams: &["52,262 68,300 84,338 108,318"],
    ..people::SHIRT_COLLAR
};

const OPEN_NECK: &str = "-84,284! 84,284! 56,316 30,384 0,430! -30,384 -56,316!";

const OPEN_JACKET: &[Panel] = &[
    Panel {
        cloth: people::LINEN,
        shape: "-116,300! -62,294! -50,328 -30,384 0,430! 30,384 50,328 62,294! 116,300! 104,400 72,520 30,640 0,680 -30,640 -72,520 -104,400!",
        rise: 1.0,
        folds: &["62,360! 74,420 66,500! 60,440", "-56,370! -70,430 -58,500! -54,440"],
        lines: &["0,430 3,520 0,680"],
        seams: &[],
        mirrored: false,
        outer: false,
    },
    people::FRONT,
];

/// The same for a narrow neck.
const OPEN_BLOUSE: Collar = Collar {
    plan: Plan {
        width: "0,222 70,224 74,232 82,252 92,272 104,292 112,314 116,332 0,342",
        front: "-60,222 14,224 18,232 22,252 34,272 52,292 74,314 86,332 -60,342",
        back: "-60,222 -130,224 -138,232 -148,252 -158,272 -166,292 -172,314 -172,332 -60,342",
        middle: "-60,222 -62,238 -66,264 -70,292 -72,332 -60,342",
        ..people::SHIRT_COLLAR.plan
    },
    cloth: people::LINEN,
    opening: "-36,200! 36,200! 52,262 74,318! 100,298 136,278 230,260 400,256! 400,400! -400,400! -400,256! -230,260 -136,278 -100,298 -74,318! -52,262",
    seams: &["46,238 62,272 76,306 98,288"],
};

const OPEN_BLOUSE_NECK: &str = "-66,250! 66,250! 48,284 28,350 0,392! -28,350 -48,284!";

/// A person in front of a finished background. `middle` is the place between the eyes, for a picture 1080 high.
struct Setting<'a> {
    person: &'a Person,
    light: &'a Light,
    middle: V2,
    zoom: f32,
}

fn set(canvas: &mut Canvas, setting: &Setting, acting: &Acting) {
    let scale = canvas.height as f32 / 1080.0;
    let place = Affine::scale(setting.zoom * scale, setting.zoom * scale).then(Affine::translate(setting.middle.x * scale, setting.middle.y * scale));
    let mut pen = Pen::new(canvas, place, 0);
    pen.weight = (1.7 / setting.zoom).clamp(0.6, 1.0);
    figure::draw(&mut pen, setting.person, acting, setting.light);
}

fn held(turn: f32, nod: f32, tilt: f32) -> (Stance, Stance) {
    (Stance { turn, nod, tilt, pivot: NAPE }, Stance { turn: turn * 0.35, nod: 0.0, tilt: tilt * 0.3, pivot: SPINE })
}

pub fn aoi_leaves(time: f32, width: usize, height: usize) -> Vec<u8> {
    let mut canvas = backdrop::foliage(width, height);
    let mut scene = canvas.resized(480, 270);
    scene.adjust(|_, _, p| [p[0] * 0.10, p[1] * 0.12, p[2] * 0.10, 1.0]);
    let (head, chest) = held(0.50, -0.04, 0.10);
    let acting = Acting {
        head,
        chest,
        open: 0.86,
        gaze: v2(3.0, 0.0),
        mouth: 0.0,
        smile: 0.42,
        lead: 0.45,
        brows: v2(0.0, 0.25),
        wind: Wind { time: time + 0.9, swing: 8.0, push: v2(14.0, -6.0), period: 2.4 },
        scene: Some(&scene),
    };
    let person = Person {
        neck: people::WOMAN_NECK,
        outfit: Outfit {
            base: people::LINEN,
            neckline: OPEN_BLOUSE_NECK,
            collar: Some(OPEN_BLOUSE),
            panels: &[],
            folds: &["150,360! 166,430 150,540 132,600! 140,500 150,420", "-150,360! -166,430 -150,540 -132,600! -140,500 -150,420"],
        },
        ..studies::aoi()
    };
    set(&mut canvas, &Setting { person: &person, light: &LEAFLIGHT, middle: v2(1010.0, 500.0), zoom: 1.75 }, &acting);
    finish(&canvas, &Grade { bloom: 0.60, bloom_from: 0.95, vignette: 0.18, grain: 0.010, saturation: 1.06, ..Grade::default() }, 0)
}

pub fn ren_evening(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let mut plate = backdrop::evening(width, height);
    city::river(&mut plate, backdrop::water_line(backdrop::EVENING_VIEW, height), V3::splat(1.0), time);
    let mut scene = plate.resized(480, 270);
    scene.adjust(|_, _, p| [p[0] * 0.07, p[1] * 0.07, p[2] * 0.09, 1.0]);
    let mut canvas = plate.defocused(4.0 * scale);
    let person = Person {
        neck: people::MAN_NECK,
        outfit: Outfit {
            base: people::WORSTED,
            neckline: OPEN_NECK,
            collar: Some(OPEN_SHIRT),
            panels: OPEN_JACKET,
            folds: &[],
        },
        ..studies::ren()
    };
    let (head, chest) = held(0.52, -0.06, -0.06);
    let acting = Acting {
        head,
        chest,
        open: 0.74,
        gaze: v2(-6.0, -1.0),
        mouth: 0.0,
        smile: 0.10,
        lead: -0.5,
        brows: v2(0.12, -0.10),
        wind: Wind { time: time + 0.4, swing: 8.0, push: v2(26.0, -8.0), period: 2.4 },
        scene: Some(&scene),
    };
    set(&mut canvas, &Setting { person: &person, light: &SUNSET, middle: v2(1080.0, 500.0), zoom: 1.75 }, &acting);
    finish(&canvas, &Grade { bloom: 0.55, bloom_from: 0.95, vignette: 0.24, grain: 0.012, saturation: 1.06, ..Grade::default() }, 0)
}

/// Flakes between the viewer and the wall of the night. Near ones are large and out of focus.
fn snowfall(canvas: &mut Canvas, count: i32, sizes: [f32; 2], blur: f32, seed: i32) {
    let scale = canvas.height as f32 / 1080.0;
    let mut flakes = Canvas::like(canvas);
    for i in 0..count {
        let random = |k: i32| hash(i, k, seed);
        let at = v2(random(1) * canvas.width as f32, random(2) * canvas.height as f32);
        let size = lerp(sizes[0], sizes[1], random(3) * random(3)) * scale;
        flakes.fill_path(&Path::ellipse(at, size, size * lerp(0.8, 1.2, random(4))), V3::splat(lerp(0.55, 1.0, random(5))), lerp(0.4, 0.95, random(6)));
    }
    canvas.over(&flakes.defocused(blur * scale), 1.0);
}

pub fn shiori_snow(_time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let city = backdrop::night_city(width, height);
    let mut scene = city.resized(480, 270);
    scene.adjust(|_, _, p| [p[0] * 0.5, p[1] * 0.5, p[2] * 0.6, 1.0]);
    let mut canvas = city.defocused(20.0 * scale);
    // The snow in the air lifts the dark of the night into blue.
    canvas.veil(rgb(0x4f68a8), |_, y| lerp(0.62, 0.40, y / height as f32));
    let lamp = v2(width as f32 * 0.93, height as f32 * 0.42);
    canvas.adjust(|x, y, p| {
        let near = (-(v2(x, y) - lamp).length().powi(2) / (520.0 * scale).powi(2)).exp();
        [p[0] + 0.95 * near, p[1] + 0.48 * near, p[2] + 0.16 * near, 1.0]
    });
    snowfall(&mut canvas, 420, [2.0, 8.0], 1.5, 3);
    let coat = Cloth { lit: rgb(0x8a3240), shade: rgb(0x55203a), deep: rgb(0x38142c), line: rgb(0x1c0a18), ribs: 0 };
    let panels = [Panel { cloth: Cloth { lit: rgb(0x9a3a48), ..coat }, ..people::LAPEL }];
    let person = Person {
        neck: people::WOMAN_NECK,
        outfit: Outfit {
            base: coat,
            neckline: "",
            collar: Some(Collar { plan: people::ROLL_NECK, cloth: people::WOOL, opening: "", seams: &[] }),
            panels: Box::leak(Box::new(panels)),
            folds: &["206,400! 214,470 204,560 190,640! 194,540 200,460", "-206,400! -214,470 -204,560 -190,640! -194,540 -200,460"],
        },
        ..studies::shiori()
    };
    let (head, chest) = held(-0.42, 0.10, 0.08);
    let acting = Acting { open: 0.72, gaze: v2(5.0, 1.0), smile: 0.16, lead: 0.5, wind: Wind { time: 0.3, swing: 8.0, push: v2(-24.0, -6.0), period: 2.4 }, scene: Some(&scene), ..Acting::calm(head, chest) };
    set(&mut canvas, &Setting { person: &person, light: &SNOWLIGHT, middle: v2(880.0, 500.0), zoom: 1.75 }, &acting);
    snowfall(&mut canvas, 46, [6.0, 26.0], 7.0, 9);
    finish(&canvas, &Grade { bloom: 0.55, bloom_from: 0.95, vignette: 0.30, grain: 0.012, ..Grade::default() }, 0)
}

pub fn genzo_lamp(_time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let library = backdrop::library(width, height);
    let mut canvas = library.defocused(9.0 * scale);
    let lamp = v2(width as f32 * 0.10, height as f32 * 0.34);
    canvas.adjust(|x, y, p| {
        let near = (-(v2(x, y) - lamp).length().powi(2) / (760.0 * scale).powi(2)).exp();
        let light = 0.10 + 1.25 * near;
        [p[0] * light + 0.30 * near * near, p[1] * light * 0.86 + 0.15 * near * near, p[2] * light * 0.7 + 0.04 * near * near, 1.0]
    });
    let person = Person {
        neck: people::MAN_NECK,
        outfit: Outfit {
            base: people::WORSTED,
            neckline: "",
            collar: Some(people::SHIRT_COLLAR),
            panels: people::SUIT,
            folds: &["244,430! 256,520 240,640 226,720! 232,600 238,510", "-244,430! -256,520 -240,640 -226,720! -232,600 -238,510"],
        },
        ..studies::genzo()
    };
    let (head, chest) = held(0.46, 0.10, 0.05);
    let acting = Acting { open: 0.72, gaze: v2(-7.0, 0.0), smile: -0.25, brows: v2(0.35, -0.1), lead: 0.5, ..Acting::calm(head, chest) };
    set(&mut canvas, &Setting { person: &person, light: &LAMPLIGHT, middle: v2(1060.0, 500.0), zoom: 1.75 }, &acting);
    finish(&canvas, &Grade { bloom: 0.45, bloom_from: 0.95, vignette: 0.48, grain: 0.018, contrast: 1.10, ..Grade::default() }, 0)
}
