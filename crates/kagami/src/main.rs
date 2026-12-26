mod backdrop;
mod benchmark;
mod cast;
mod city;
mod film;
mod portrait;
mod scenes;
mod score;
mod sheet;
mod shot;
mod weather;

use std::io::{Error, Result};
use std::path::Path;

const USAGE: &str = "usage: kagami model <name> <file.png> [scale x y]
       kagami still <shot> <seconds> <file.png> [<height>]
       kagami film <file.mp4> [picture height]
       kagami measure <file.png> [left top right bottom]
       kagami benchmark [picture height]";

fn number(word: &str) -> Result<f32> {
    word.parse().map_err(|_| Error::other(format!("'{word}' is not a number")))
}

fn main() -> Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["model", name, output] => sheet::model(name, Path::new(output), None),
        ["model", name, output, scale, x, y] => sheet::model(name, Path::new(output), Some([number(scale)?, number(x)?, number(y)?])),
        ["still", name, time, output] => sheet::still(name, number(time)?, Path::new(output), 1080),
        ["still", name, time, output, height] => sheet::still(name, number(time)?, Path::new(output), number(height)? as usize),
        ["film", output] => film::render(Path::new(output), 1920, 1080),
        ["film", output, height] => {
            let height = number(height)? as usize;
            film::render(Path::new(output), height * 16 / 9, height)
        }
        ["benchmark"] => benchmark::compare(1080),
        ["benchmark", height] => benchmark::compare(number(height)? as usize),
        ["measure", picture] => benchmark::measure(Path::new(picture), None),
        ["measure", picture, left, top, right, bottom] => {
            benchmark::measure(Path::new(picture), Some([number(left)?, number(top)?, number(right)?, number(bottom)?]))
        }
        _ => Err(Error::other(USAGE)),
    }
}
