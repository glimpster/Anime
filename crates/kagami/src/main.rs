mod backdrop;
mod cast;
mod city;
mod sheet;
mod shot;
mod weather;

use std::io::{Error, Result};
use std::path::Path;

const USAGE: &str = "usage: kagami model <name> <file.png> [scale x y]
       kagami still <shot> <seconds> <file.png>";

fn number(word: &str) -> Result<f32> {
    word.parse().map_err(|_| Error::other(format!("'{word}' is not a number")))
}

fn main() -> Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["model", name, output] => sheet::model(name, Path::new(output), None),
        ["model", name, output, scale, x, y] => sheet::model(name, Path::new(output), Some([number(scale)?, number(x)?, number(y)?])),
        ["still", name, time, output] => sheet::still(name, number(time)?, Path::new(output)),
        _ => Err(Error::other(USAGE)),
    }
}
