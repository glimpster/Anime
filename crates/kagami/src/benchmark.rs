//! The scenes that every new picture has to stand beside.

use genga::encode::read_png;
use genga::measure::{FaceBox, read};
use std::io::Result;
use std::path::Path;

/// Prints the numbers of one picture, as a line for the list of reference scenes.
pub fn measure(picture: &Path, face: Option<FaceBox>) -> Result<()> {
    let (bytes, width, height) = read_png(picture)?;
    println!("{:?}", read(&bytes, width, height, face));
    Ok(())
}
