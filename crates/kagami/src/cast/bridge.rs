//! Mira from behind on the Iron Footbridge, small in the picture. Units: her feet stand at the origin, she is 172 tall.

use genga::brush::{Guide, grown, ink_all};
use genga::hair::{Gloss, HairLook, HairTone, Wind, draw_locks};
use genga::math::{Affine, V2, V3, hash, lerp, rgb, v2};
use genga::pen::Pen;
use genga::raster::{Nib, Path};

pub fn mira_from_behind(pen: &mut Pen, wind: &Wind) {
    let line = rgb(0x3f2538);
    let coat = rgb(0xc79f8c);
    let coat_shade = rgb(0x86627c);
    let coat_deep = rgb(0x5d4364);
    let dark = rgb(0x2c2440);
    let sway = |p: f32| (wind.time * 2.6 + p).sin();

    pen.fill("-11,-56 0,-56 -2,-26 -3.5,-4! -11,-4! -13,-28", dark);
    pen.fill("0,-56 13,-56 11.5,-28 10.5,-4! 3,-4! 2,-26", dark * 0.75);
    pen.fill("-13,0! -12,-6 -4,-6 -3,0!", rgb(0x1c1426));
    pen.fill("2.5,0! 3,-6 11,-6 12,0!", rgb(0x1c1426));

    let hem = |x: f32, y: f32, share: f32| (x + (5.0 + 4.5 * sway(share)) * share, y - 2.2 * share * (1.0 + sway(share + 1.0)));
    let (a, b, c, d) = (hem(-18.0, -44.0, 0.2), hem(-2.0, -41.0, 0.8), hem(13.0, -44.0, 1.6), hem(25.0, -51.0, 2.6));
    let outline = format!(
        "-4,-143! -11,-140 -17,-136 -18,-122 -14,-105! -16,-84 -18,-64 {:.1},{:.1}! {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}! 22,-70 17,-88 14,-105! 18,-122 17,-136 11,-140 4,-143!",
        a.0, a.1, b.0, b.1, c.0, c.1, d.0, d.1
    );
    let body = pen.fill(&outline, coat);
    pen.fill_inside("3,-146 5,-124 3,-105 8,-80 6,-60 12,-30 80,-30 60,-146", coat_shade, &body);
    pen.fill_inside("-13,-105 -8,-105 -10,-84 -14,-60 -17,-38 -24,-38 -18,-80", coat_shade, &body);
    pen.fill_inside("-4,-100 -1,-100 0,-76 -3,-52 -5,-52 -3,-76", coat_shade, &body);
    pen.fill_inside("12,-100 15,-96 21,-74 32,-52 24,-46 16,-72", coat_deep, &body);
    pen.fill_inside("-10,-137 -2,-132 -4,-120 -10,-112 -8,-124", coat_shade, &body);

    pen.ink(&format!("0.5,-101 1.5,-76 {:.1},{:.1}", b.0, b.1), Nib::new(0.7, 0.2, 0.4), line);
    let folds = ["-9,-101 -11,-84 -14,-66", "7,-101 10,-84 15,-66", "-5,-101 -6,-90 -8,-80", "11,-101 15,-88 21,-74", "-12,-134 -6,-124 -8,-112", "8,-134 6,-122 9,-111", "-1,-141 -1,-126 0,-109"];
    ink_all(pen, &folds, Nib::tapered(0.65), line);
    pen.ink(&format!("{outline} -4,-143"), Nib::even(0.75), line);
    // The storm flap across the shoulders.
    pen.ink("-16,-128 -8,-125 0,-124 8,-125 16,-128", Nib::even(0.6), line);

    let belt = pen.fill("-14.4,-108! 14.4,-108! 14.8,-102! -14.8,-102!", coat_shade);
    pen.fill_inside("-15,-104 15,-104 15,-101 -15,-101", coat_deep, &belt);
    pen.ink("-14.4,-108! 14.4,-108!", Nib::even(0.6), line);
    pen.ink("-14.8,-102! 14.8,-102!", Nib::even(0.6), line);
    let end = |x: f32, y: f32, p: f32| (x + 3.0 * sway(p), y + 2.4 * sway(p + 1.3));
    let (e, f) = (end(14.0, -95.0, 0.4), end(24.0, -91.0, 1.2));
    pen.ink(&format!("5,-105 {:.1},{:.1} {:.1},{:.1}", e.0, e.1, f.0, f.1), Nib::new(2.6, 0.7, 0.8), coat_shade);

    // Arms: both hands rest in the coat pockets.
    let arm = pen.fill("-13,-139 -18.5,-135 -21.5,-124 -24.5,-108 -23,-99 -16.5,-88 -13,-91 -16.5,-103 -15.5,-116 -12,-128", coat);
    pen.fill_inside("-15,-132 -18,-118 -20,-106 -17,-94 -10,-88 -8,-130", coat_shade, &arm);
    pen.ink("-13,-139 -18.5,-135 -21.5,-124 -24.5,-108 -23,-99 -16.5,-88", Nib::even(0.75), line);
    pen.ink("-15.5,-126 -16.5,-112 -17,-103 -14,-93", Nib::tapered(0.65), line);
    pen.ink("-24,-107 -20,-106", Nib::tapered(0.6), line);
    pen.fill("13,-139 18.5,-135 21.5,-124 24.5,-108 23,-99 16.5,-88 13,-91 16.5,-103 15.5,-116 12,-128", coat_shade);
    pen.ink("13,-139 18.5,-135 21.5,-124 24.5,-108 23,-99 16.5,-88", Nib::even(0.75), line);
    pen.ink("15.5,-126 16.5,-112 17,-103 14,-93", Nib::tapered(0.65), line);

    let tone = HairTone {
        root: rgb(0x8c5f48),
        tip: rgb(0xbf8a60),
        shade: rgb(0x55353f),
        strand: rgb(0x6b4740),
        shine: rgb(0xffd294),
        line: rgb(0x452834),
    };
    pen.fill("-4,-152 4,-152 5,-140 -5,-140", rgb(0xa8747a));
    let head = pen.fill("0.5,-171.5 -5.5,-169.5 -8.6,-163.5 -8.4,-156.5 -5.6,-150 -2,-147.6 3,-147.6 6.4,-150 9,-156.5 9.2,-163.5 6.4,-169.5", tone.root);
    pen.fill_inside("4,-173 2.6,-160 5,-146 20,-144 20,-173", tone.shade, &head);
    // The hair runs from all sides to the band.
    for i in 0..26 {
        let angle = i as f32 / 26.0 * std::f32::consts::TAU;
        let rim = v2(0.4 + angle.cos() * 8.6, -159.6 + angle.sin() * 11.6);
        let band = v2(1.6, -160.6);
        let color = if hash(i, 1, 5) > 0.55 { tone.tip } else { tone.strand };
        pen.ink_points(&[rim, rim.lerp(band, 0.5) + v2(0.0, -0.8), band], Nib::new(0.55, 0.3, 0.6), color);
    }
    let ear = pen.fill("-8.4,-160 -9.6,-160.6 -9.8,-157 -8.6,-154", rgb(0xd89a8c));
    pen.fill_inside("-9,-159 -8,-159 -8,-155 -9,-155", rgb(0xa8747a), &ear);
    let collar = pen.fill("-7.5,-150! 0,-147.5 7.5,-150! 10.5,-140 0,-136 -10.5,-140!", coat);
    pen.fill_inside("2,-151 14,-151 14,-134 2,-134", coat_shade, &collar);
    pen.ink("-7.5,-150! 0,-147.5 7.5,-150! 10.5,-140 0,-136 -10.5,-140! -7.5,-150!", Nib::even(0.7), line);

    let dim = |_: V2| 0.0;
    let look = HairLook { tone, gloss: Gloss::Ring, light: v2(-0.86, -0.5), shine: &dim, strands: 1.1, line_width: 0.42, shade: 0.5, seed: 4 };
    let tail: [Guide; 6] = [
        (2.4, "1.5,-160.5 9,-164 21,-160 35,-151 52,-150", 3, 1.6),
        (3.0, "1.5,-160.5 9,-160.5 20,-152 33,-140 49,-136", 3, 1.6),
        (2.8, "1.5,-160.5 7,-157 16,-147 27,-133 41,-125", 3, 1.6),
        (2.0, "1.5,-160.5 10,-167 24,-166 40,-160 60,-163", 2, 1.8),
        (0.7, "1.5,-160.5 7,-152 15,-138 22,-122 33,-112", 1, 1.0),
        (0.6, "1.5,-160.5 14,-171 30,-172 48,-168 68,-176", 1, 1.0),
    ];
    draw_locks(pen, &grown(&tail, 0.5, 0.42, wind, 40), &look);
    pen.fill("0.2,-163 3.2,-163 3.6,-158 0.4,-158", rgb(0x33203a));
    ink_all(pen, &["-8,-166 -13,-170 -16,-167", "-5,-150 -9,-146 -8,-142"], Nib::tapered(0.4), tone.tip);
}

/// The parapet of the bridge with the padlocks that couples leave there. It reaches from `left` to `right`.
pub fn parapet(pen: &mut Pen, left: f32, right: f32, height: f32) {
    let iron = rgb(0x3c2c4c);
    let edge = rgb(0xffb27a);
    let bar = |pen: &mut Pen, from: V2, to: V2, width: f32| {
        pen.ink_points(&[from, to], Nib::even(width), iron);
        let lift = v2(-0.28, -0.32) * width;
        pen.ink_points(&[from + lift, to + lift], Nib::even(width * 0.18), edge);
    };
    let step = 46.0;
    let count = ((right - left) / step) as i32;
    for i in 0..=count {
        let x = left + i as f32 * step;
        bar(pen, v2(x, 0.0), v2(x + step, -height), 1.5);
        bar(pen, v2(x + step, 0.0), v2(x, -height), 1.5);
    }
    for i in 0..=count / 2 {
        let x = left + i as f32 * step * 2.0;
        bar(pen, v2(x, 6.0), v2(x, -height - 3.0), 4.2);
    }
    bar(pen, v2(left, -height), v2(right, -height), 5.0);
    bar(pen, v2(left, -height * 0.52), v2(right, -height * 0.52), 1.8);
    bar(pen, v2(left, -3.0), v2(right, -3.0), 4.0);

    let metals = [0xd8a24a, 0xc9ced8, 0xb8452f, 0x3f78b0, 0xe6c56a, 0x9aa3b5, 0xd77a8a];
    for i in 0..((right - left) / 5.2) as i32 {
        let random = |k: i32| hash(i, k, 61);
        if random(9) > 0.72 {
            continue;
        }
        let row = if random(1) < 0.6 { 0.52 } else { lerp(0.12, 0.86, random(2)) };
        let place = v2(left + (i as f32 + random(3)) * 5.2, -height * row + 2.0);
        let size = lerp(2.0, 3.5, random(4));
        let metal: V3 = rgb(metals[(random(5) * 6.99) as usize]) * lerp(0.45, 0.8, random(6));
        let mut pen = pen.moved(Affine::rotate((random(7) - 0.5) * 0.7).then(Affine::translate(place.x, place.y)));
        pen.ink_points(
            &[v2(-size * 0.4, 0.4), v2(-size * 0.34, -size * 0.7), v2(size * 0.34, -size * 0.7), v2(size * 0.4, 0.4)],
            Nib::even(0.6),
            rgb(0xa9a4b8),
        );
        let body = pen.mask_of(Path::rectangle(-size * 0.62, 0.0, size * 1.24, size * 1.15));
        pen.canvas.fill(&body, metal, 1.0);
        let gleam = pen.mask_of(Path::rectangle(-size * 0.62, 0.0, size * 0.3, size * 1.15));
        pen.canvas.fill(&gleam, edge, 0.8);
    }
}
