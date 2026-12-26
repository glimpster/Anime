use crate::{backdrop, shot};
use crate::cast::front::{self, Face};
use crate::cast::{kagami, mira, varnhagen};
use crate::cast::hand::{Hand, HandPose, Sleeve};
use crate::cast::palette::Palette;
use crate::cast::profile::{self, Profile};
use genga::canvas::Canvas;
use genga::encode::write_png;
use genga::hair::{Wind, on_new_cel};
use genga::math::{Affine, Frame, V3, rgb, v2, v3};
use genga::pen::Pen;
use genga::post::{Grade, finish};
use genga::solid::{Body, CelLight};
use genga::world::{Camera, Staging, World};
use std::io::{Error, Result};
use std::path::Path;

/// Draws a model sheet of one character part, to check the drawing without rendering a shot.
pub fn model(name: &str, output: &Path, zoom: Option<[f32; 3]>) -> Result<()> {
    let (width, height) = (1920, 1080);
    let mut canvas = Canvas::new(width, height);
    canvas.flood(rgb(0x9fb0c4));
    match name {
        "front" => {
            let palette = Palette::neutral();
            for (column, face) in [
                Face::default(),
                Face { yaw: -0.22, open: 0.0, side_shadow: false, wet: 1.0, ..Face::default() },
                Face { pitch: 0.25, gaze: v2(0.0, 0.6), open: 0.7, ..Face::default() },
            ]
            .into_iter()
            .enumerate()
            {
                let place = Affine::scale(0.95, 0.95).then(Affine::translate(330.0 + column as f32 * 630.0, 500.0));
                front::draw(&mut Pen::new(&mut canvas, place, 0), &palette, face);
            }
        }
        "evening" => canvas = backdrop::evening(width, height),
        "mira" => {
            canvas.flood(rgb(0x9a90c0));
            let [scale, x, y] = zoom.unwrap_or([1.2, 150.0, 60.0]);
            let place = Affine::translate(-x, -y).then(Affine::scale(scale, scale)).then(Affine::translate(960.0, 540.0));
            let wind = Wind { time: 0.4, swing: 14.0, push: v2(46.0, -10.0), period: 2.4 };
            mira::draw(&mut Pen::new(&mut canvas, place, 0), &mira::Pose { wind, ..Default::default() });
        }
        "kagami" => {
            canvas.flood(rgb(0x1a2036));
            let [scale, x, y] = zoom.unwrap_or([1.2, 90.0, 80.0]);
            let place = Affine::translate(-x, -y).then(Affine::scale(scale, scale)).then(Affine::translate(960.0, 540.0));
            let pen = Pen::new(&mut canvas, place, 0);
            let mut cel = on_new_cel(&pen, |pen| kagami::draw(pen, &kagami::night(), &kagami::Pose::default()));
            kagami::light_in_the_dark(&mut cel, 1.0, -1.0, rgb(0xbfd6ff), rgb(0xff2a30));
            canvas.over(&cel, 1.0);
        }
        "varnhagen" => {
            canvas.flood(rgb(0x2a1a1c));
            let [scale, x, y] = zoom.unwrap_or([1.2, 90.0, 80.0]);
            let place = Affine::translate(-x, -y).then(Affine::scale(scale, scale)).then(Affine::translate(960.0, 540.0));
            varnhagen::draw(&mut Pen::new(&mut canvas, place, 0), &varnhagen::firelight(), &varnhagen::Pose::default());
        }
        "profile" => {
            let palette = Palette::neutral();
            for (column, profile) in [
                Profile { open: 1.0, wind: 0.0, lit_from_front: true },
                Profile { open: 0.0, wind: 0.4, lit_from_front: true },
                Profile { open: 0.9, wind: 0.0, lit_from_front: false },
            ]
            .into_iter()
            .enumerate()
            {
                let place = Affine::scale(0.95, 0.95).then(Affine::translate(330.0 + column as f32 * 620.0, 500.0));
                profile::draw(&mut Pen::new(&mut canvas, place, 0), &palette, profile);
            }
        }
        "hands" => {
            let palette = Palette::neutral();
            let facing = |x: f32, y: f32, turn: f32| {
                Frame { origin: v3(x, y, 0.0), z: v3(0.0, 0.0, -1.0), x: v3(-1.0, 0.0, 0.0), y: v3(0.0, 1.0, 0.0) }
                    .rotated_local(|d| d.rotated_y(turn))
            };
            let mut linked = HandPose::relaxed(facing(-0.32, 0.0, 1.2), false);
            linked.sleeve = Sleeve::Shirt { link: true };
            let poses = [
                linked,
                HandPose::relaxed(facing(-0.11, 0.0, 0.0), false),
                HandPose::pinching(facing(0.10, 0.0, 0.9), false),
                HandPose { sleeve: Sleeve::Suit, ..HandPose::pinching(facing(0.31, 0.0, 3.3), true) },
            ];
            let hands: Vec<Hand> = poses.iter().map(|pose| Hand::new(*pose, &palette)).collect();
            let world = World::new(|_| rgb(0x9fb0c4));
            let camera = Camera::looking(v3(0.0, 0.03, -1.1), v3(0.0, 0.03, 0.0), 26.0, 0.0);
            let staging = Staging {
                bodies: hands.iter().map(|hand| hand as &dyn Body).collect(),
                light: studio_light(),
                occluders: Vec::new(),
                moving_light: v3(1.0, 1.0, 1.0),
            };
            canvas = world.shoot(&camera, &staging, width, height).canvas;
        }
        _ => return Err(Error::other(format!("there is no model sheet called '{name}'"))),
    }
    let grade = Grade { vignette: 0.0, grain: 0.0, bloom: 0.0, ..Grade::default() };
    write_png(output, &finish(&canvas, &grade, 0), width, height)
}

/// Renders one picture of a shot.
pub fn still(name: &str, time: f32, output: &Path) -> Result<()> {
    let (width, height) = (1920, 1080);
    let picture = match name {
        "mira" => shot::mira_evening(time, width, height),
        "kagami" => shot::kagami_night(time, width, height),
        "varnhagen" => shot::varnhagen_fire(time, width, height),
        "kagami-eyes" => shot::kagami_eyes(time, width, height),
        "mira-eye" => shot::mira_eye(time, width, height),
        "varnhagen-eyes" => shot::varnhagen_eyes(time, width, height),
        "night" => shot::night_wide(time, width, height),
        "bridge" => shot::mira_bridge(time, width, height),
        "smile" => shot::kagami_smile(time, width, height),
        _ => return Err(Error::other(format!("there is no shot called '{name}'"))),
    };
    write_png(output, &picture, width, height)
}

fn studio_light() -> CelLight {
    CelLight {
        key: v3(-0.55, 0.6, -0.6).normalized(),
        lit: V3::splat(1.0),
        shade: rgb(0x9aa2c4),
        border: 0.12,
        rim: v3(1.0, 0.2, 0.3).normalized(),
        rim_color: V3::ZERO,
        rim_width: 0.3,
        ink: rgb(0x1a1220),
        ink_width: 4.0,
        ink_opacity: 1.0,
    }
}
