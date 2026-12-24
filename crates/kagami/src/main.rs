mod cast;
mod sheet;

use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["model", name, output] => sheet::model(name, &PathBuf::from(output)),
        _ => Err(std::io::Error::other("usage: kagami model <name> <file.png>")),
    }
}
