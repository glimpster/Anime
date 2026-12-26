mod cast;
mod sheet;

use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["model", name, output] => sheet::model(name, &PathBuf::from(output), None),
        ["model", name, output, scale, x, y] => match (scale.parse(), x.parse(), y.parse()) {
            (Ok(scale), Ok(x), Ok(y)) => sheet::model(name, &PathBuf::from(output), Some([scale, x, y])),
            _ => Err(std::io::Error::other("the zoom needs three numbers: scale, x and y")),
        },
        _ => Err(std::io::Error::other("usage: kagami model <name> <file.png> [scale x y]")),
    }
}
