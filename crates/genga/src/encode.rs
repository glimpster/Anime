use std::fs::File;
use std::io::{BufReader, BufWriter, Error, Result, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};

pub fn write_png(path: &Path, bytes: &[u8], width: usize, height: usize) -> Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut encoder = png::Encoder::new(BufWriter::new(File::create(path)?), width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(Error::other)?;
    writer.write_image_data(bytes).map_err(Error::other)?;
    writer.finish().map_err(Error::other)
}

/// Reads a picture with 8 bits for each of the three colours, and gives back its bytes, width and height.
pub fn read_png(path: &Path) -> Result<(Vec<u8>, usize, usize)> {
    let mut reader = png::Decoder::new(BufReader::new(File::open(path)?)).read_info().map_err(Error::other)?;
    let size = reader.output_buffer_size().ok_or_else(|| Error::other("the picture is too large"))?;
    let mut bytes = vec![0; size];
    let frame = reader.next_frame(&mut bytes).map_err(Error::other)?;
    if (frame.color_type, frame.bit_depth) != (png::ColorType::Rgb, png::BitDepth::Eight) {
        return Err(Error::other(format!("{} is not a picture with 8 bits for red, green and blue", path.display())));
    }
    bytes.truncate(frame.buffer_size());
    Ok((bytes, frame.width as usize, frame.height as usize))
}

/// Sends finished frames to ffmpeg, which only compresses them.
pub struct Movie {
    process: Child,
    input: ChildStdin,
}

impl Movie {
    /// `sound` is a finished sound file that becomes the sound track.
    pub fn create(path: &Path, width: usize, height: usize, rate: u32, sound: Option<&Path>) -> Result<Movie> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let size = format!("{width}x{height}");
        let rate = rate.to_string();
        let mut command = Command::new("ffmpeg");
        command.args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", &size, "-r", &rate, "-i", "-"]);
        if let Some(sound) = sound {
            command.arg("-i").arg(sound).args(["-map", "0:v", "-map", "1:a", "-c:a", "aac", "-b:a", "256k"]);
        }
        let mut process = command
            .args(["-vf", "scale=out_color_matrix=bt709:out_range=tv", "-c:v", "libx264", "-preset", "slow", "-crf", "16"])
            .args(["-tune", "animation", "-pix_fmt", "yuv420p", "-colorspace", "bt709", "-color_primaries", "bt709"])
            .args(["-color_trc", "bt709", "-movflags", "+faststart"])
            .arg(path)
            .stdin(Stdio::piped())
            .spawn()?;
        let input = process.stdin.take().ok_or_else(|| Error::other("ffmpeg did not open its input"))?;
        Ok(Movie { process, input })
    }

    pub fn push(&mut self, frame: &[u8]) -> Result<()> {
        self.input.write_all(frame)
    }

    pub fn finish(mut self) -> Result<()> {
        drop(self.input);
        let status = self.process.wait()?;
        if status.success() { Ok(()) } else { Err(Error::other(format!("ffmpeg failed: {status}"))) }
    }
}
