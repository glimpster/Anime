//! The trailer: the order of the shots, their subtitles and the title.

use crate::score;
use crate::shot::{self, RATE, Shot};
use genga::canvas::{Canvas, Paint};
use genga::encode::Movie;
use genga::math::{Affine, V3, noise2, rgb, smoothstep, v2};
use genga::post::{Grade, finish};
use genga::raster::Path as Outline;
use genga::text::Font;
use rayon::prelude::*;
use std::io::Result;
use std::path::Path;

/// Seconds per beat. Every cut falls on a beat, and a beat is exactly 20 pictures long.
pub const BEAT: f32 = 20.0 / RATE;

const TITLE: Font = Font::new(include_bytes!("../fonts/Cinzel.ttf"));
const SUBTITLE: Font = Font::new(include_bytes!("../fonts/FiraSans-Medium.ttf"));

struct Cut {
    beats: f32,
    shot: Shot,
    /// Lines with their first and last second within the cut.
    lines: &'static [(f32, f32, &'static str)],
}

const CUTS: &[Cut] = &[
    Cut { beats: 6.0, shot: shot::night_wide, lines: &[(1.2, 4.7, "Thirty-eight floors up. From here, you can't see anyone's face.")] },
    Cut { beats: 4.0, shot: shot::kagami_eyes, lines: &[(1.0, 3.2, "My job is to dismiss people.")] },
    Cut { beats: 5.0, shot: shot::kagami_night, lines: &[(0.4, 2.4, "Thousands a year.")] },
    Cut { beats: 6.0, shot: shot::varnhagen_fire, lines: &[(0.5, 2.2, "A company is a body."), (2.5, 4.4, "What is weak gets cut off.")] },
    Cut { beats: 4.0, shot: shot::varnhagen_eyes, lines: &[] },
    Cut { beats: 8.0, shot: shot::mira_bridge, lines: &[(3.2, 6.2, "A young prosecutor. She has been after him for three years.")] },
    Cut { beats: 5.0, shot: shot::mira_evening, lines: &[] },
    Cut { beats: 4.0, shot: shot::mira_eye, lines: &[] },
    Cut { beats: 5.0, shot: shot::kagami_smile, lines: &[(1.3, 3.7, "And someone reads the copies.")] },
    Cut { beats: 6.0, shot: title, lines: &[] },
];

fn beats() -> f32 {
    CUTS.iter().map(|cut| cut.beats).sum()
}

/// One finished picture of the film at a time in seconds.
pub fn picture(time: f32, width: usize, height: usize) -> Vec<u8> {
    let mut start = 0.0;
    for cut in CUTS {
        let length = cut.beats * BEAT;
        if time < start + length - 0.5 / RATE {
            let within = time - start;
            let mut picture = (cut.shot)(within, width, height);
            for (_, _, text) in cut.lines.iter().filter(|(from, to, _)| (*from..*to).contains(&within)) {
                subtitle(&mut picture, text, width, height);
            }
            fade(&mut picture, smoothstep(0.0, 1.2, time) * smoothstep(beats() * BEAT, beats() * BEAT - 1.0, time));
            return picture;
        }
        start += length;
    }
    vec![0; width * height * 3]
}

pub fn render(output: &Path, width: usize, height: usize) -> Result<()> {
    let sound = output.with_extension("wav");
    if let Some(folder) = output.parent() {
        std::fs::create_dir_all(folder)?;
    }
    score::trailer(beats()).write_wav(&sound)?;
    // Several pictures are drawn at the same time below. Painting the backgrounds here first keeps them from
    // writing the same background file at once.
    for cut in CUTS {
        (cut.shot)(0.0, width, height);
    }
    let count = (beats() * BEAT * RATE).round() as usize;
    let mut movie = Movie::create(output, width, height, RATE as u32, Some(&sound))?;
    let group = rayon::current_num_threads();
    for first in (0..count).step_by(group) {
        let frames: Vec<usize> = (first..(first + group).min(count)).collect();
        let pictures: Vec<Vec<u8>> = frames.par_iter().map(|frame| picture(*frame as f32 / RATE, width, height)).collect();
        for finished in &pictures {
            movie.push(finished)?;
        }
        eprintln!("{} of {count} pictures", first + pictures.len());
    }
    movie.finish()?;
    std::fs::remove_file(&sound)
}

fn fade(picture: &mut [u8], light: f32) {
    if light < 1.0 {
        picture.iter_mut().for_each(|value| *value = (*value as f32 * light) as u8);
    }
}

/// Yellow letters with a thin black outline, as the script asks for.
fn subtitle(picture: &mut [u8], text: &str, width: usize, height: usize) {
    let scale = height as f32 / 1080.0;
    let (path, _) = SUBTITLE.centered(text, 47.0 * scale, 0.6 * scale);
    let path = path.transformed(Affine::translate(width as f32 * 0.5, height as f32 * 0.925));
    let letters = genga::raster::rasterize(&path, width, height);
    let mut outline = letters.clone();
    for i in 0..12 {
        let angle = i as f32 / 12.0 * std::f32::consts::TAU;
        outline = outline.joined(&genga::raster::rasterize(
            &path.clone().map(|p| p + v2(angle.cos(), angle.sin()) * (2.6 * scale)),
            width,
            height,
        ));
    }
    let shadow = outline.softened(5.0 * scale);
    let (yellow, black) = ([255.0, 226.0, 64.0], [8.0, 7.0, 10.0]);
    for (mask, color, opacity) in [(&shadow, black, 0.55), (&outline, black, 1.0), (&letters, yellow, 1.0)] {
        for y in mask.y.max(0)..(mask.y + mask.height as i32).min(height as i32) {
            for x in mask.x.max(0)..(mask.x + mask.width as i32).min(width as i32) {
                let cover = mask.at(x, y) * opacity;
                let place = (y as usize * width + x as usize) * 3;
                for (value, tone) in picture[place..place + 3].iter_mut().zip(color) {
                    *value = (*value as f32 + (tone - *value as f32) * cover).round() as u8;
                }
            }
        }
    }
}

/// The name means mirror: white letters above the water, red ones below.
pub fn title(time: f32, width: usize, height: usize) -> Vec<u8> {
    let scale = height as f32 / 1080.0;
    let (w, h) = (width as f32, height as f32);
    let line = h * 0.515;
    let mut letters = Canvas::new(width, height);
    let (path, _) = TITLE.centered("KAGAMI", 212.0 * scale * (1.0 + 0.010 * time), 58.0 * scale);
    let mask = letters.mask(&path.transformed(Affine::translate(w * 0.5, line - 9.0 * scale)));
    let paint = Paint::Linear { from: v2(0.0, line - 170.0 * scale), to: v2(0.0, line), start: rgb(0xf4f7ff), end: rgb(0x9fb0d6) };
    letters.fill(&mask, paint, 1.0);

    let appear = |x: f32| smoothstep(0.0, 0.55, time * 1.5 - (x / w - 0.18).abs() * 0.9);
    let mut canvas = Canvas::new(width, height);
    canvas.adjust(|x, y, _| {
        let v = (y - line) / h;
        let haze = noise2(x / (420.0 * scale) + time * 0.10, y / (90.0 * scale), 3) * (-v.abs() * 9.0).exp();
        let base = if v < 0.0 { rgb(0x1a2748) } else { rgb(0x4a0c14) } * (haze * 0.55 * smoothstep(0.0, 1.2, time));
        let light = appear(x);
        let color = if y < line {
            let p = letters.sample(x, y);
            base + V3 { x: p[0], y: p[1], z: p[2] } * light
        } else {
            let depth = (y - line) / (190.0 * scale);
            let wave = noise2(x / (150.0 * scale), depth * 16.0 - time * 1.9, 5) - 0.5 + 0.6 * (noise2(x / (44.0 * scale), depth * 34.0 - time * 3.1, 6) - 0.5);
            let p = letters.sample(x + wave * 30.0 * scale * (0.15 + depth), 2.0 * line - y);
            base + rgb(0xff1c22) * (p[3] * light * 1.25 * (1.0 - 0.62 * depth).max(0.0))
        };
        [color.x, color.y, color.z, 1.0]
    });
    let edge = canvas.mask(&Outline::rectangle(0.0, line - 0.8 * scale, w, 1.6 * scale));
    canvas.fill_with(&edge, |x, _| (rgb(0xe8eeff) * 1.4, smoothstep(0.62, 0.0, (x / w - 0.5).abs() * 1.35) * smoothstep(0.1, 0.9, time)));
    let grade = Grade { bloom: 0.9, bloom_from: 0.5, vignette: 0.5, grain: 0.022, ..Grade::default() };
    finish(&canvas, &grade, (time * RATE) as i32)
}
