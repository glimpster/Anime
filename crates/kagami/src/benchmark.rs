//! The scenes that every new picture has to stand beside. `BENCHMARK.md` lists them and says what the numbers cannot see.

use crate::scenes;
use crate::shot::Shot;
use genga::encode::read_png;
use genga::measure::{FaceBox, FaceReading, Reading, read};
use std::io::{Error, Result};
use std::path::Path;
use std::thread;

/// The numbers of one picture out of a famous scene. The picture itself belongs to its studio and is not stored here.
struct Reference {
    film: &'static str,
    reading: Reading,
}

const fn reference(film: &'static str, [range, masses, detail, painted, colour, accord, warmth]: [f32; 7], face: Option<[f32; 2]>) -> Reference {
    let face = match face {
        Some([apart, calm]) => Some(FaceReading { apart, calm }),
        None => None,
    };
    Reference { film, reading: Reading { range, masses, detail, painted, colour, accord, warmth, face } }
}

#[rustfmt::skip]
const REFERENCES: [Reference; 28] = [
    reference("Attack on Titan", [81.05, 24.40, 0.33, 57.12, 7.68, 68.92, 12.37], Some([3.18, 20.33])),
    reference("Attack on Titan", [47.07, 10.48, 1.13, 91.49, 3.42, 99.98, 3.60], Some([2.46, 25.40])),
    reference("Attack on Titan", [86.29, 27.59, 0.53, 73.78, 7.03, 99.27, 6.99], Some([2.05, 46.20])),
    reference("Cowboy Bebop", [64.46, 13.29, 1.49, 83.68, 2.91, 67.40, 4.58], Some([1.42, 45.64])),
    reference("Cowboy Bebop", [72.57, 12.41, 1.30, 75.52, 6.24, 71.77, 1.95], Some([2.10, 49.17])),
    reference("Cowboy Bebop", [41.96, 9.33, 0.68, 58.51, 1.36, 91.01, 0.42], Some([1.73, 48.82])),
    reference("Cowboy Bebop", [75.19, 21.83, 1.18, 58.33, 2.63, 95.38, 1.31], Some([1.18, 59.33])),
    reference("The End of Evangelion", [72.32, 18.24, 0.86, 68.23, 14.11, 99.27, 6.73], Some([7.34, 34.50])),
    reference("The End of Evangelion", [66.19, 15.85, 0.38, 61.28, 13.88, 89.02, 17.10], None),
    reference("Frieren", [63.87, 15.94, 0.82, 71.70, 3.92, 52.49, 6.19], Some([4.29, 43.85])),
    reference("Frieren", [53.18, 17.34, 0.48, 55.03, 5.33, 97.59, 2.45], None),
    reference("Ghost in the Shell", [69.17, 19.20, 1.14, 74.13, 3.23, 63.93, 0.59], Some([1.92, 50.50])),
    reference("Ghost in the Shell", [75.74, 13.80, 1.73, 75.87, 6.97, 92.91, 2.80], Some([5.35, 58.23])),
    reference("Ghost in the Shell", [76.29, 25.75, 0.73, 60.07, 2.66, 96.36, 0.62], None),
    reference("Ghost in the Shell", [65.49, 15.06, 0.77, 57.47, 3.37, 83.94, 3.37], Some([1.93, 56.34])),
    reference("Ghost in the Shell", [48.83, 10.20, 1.00, 95.31, 2.77, 62.09, 0.43], None),
    reference("Vinland Saga", [74.21, 17.07, 0.35, 63.89, 8.19, 99.07, 4.86], None),
    reference("Vinland Saga", [78.54, 23.85, 0.38, 47.05, 4.05, 98.58, 5.24], Some([1.14, 33.33])),
    reference("Vinland Saga", [74.15, 19.49, 1.22, 84.90, 2.98, 54.45, 0.03], None),
    reference("Vinland Saga", [69.47, 17.99, 0.63, 59.55, 7.71, 83.72, 5.26], Some([5.49, 46.95])),
    reference("Weathering with You", [57.07, 14.20, 0.62, 75.00, 7.65, 97.04, 7.40], None),
    reference("Weathering with You", [54.63, 11.76, 0.85, 75.17, 1.66, 77.40, 0.33], Some([0.49, 44.17])),
    reference("Weathering with You", [70.33, 18.13, 0.65, 74.65, 4.35, 86.05, 2.14], Some([2.45, 55.46])),
    reference("The Garden of Words", [57.31, 12.63, 2.17, 96.70, 4.52, 98.82, 2.16], None),
    reference("The Garden of Words", [73.21, 14.48, 0.98, 79.51, 5.00, 66.94, 1.24], Some([1.96, 60.22])),
    reference("The Garden of Words", [47.28, 9.12, 0.82, 88.54, 4.11, 93.73, 6.00], Some([4.00, 49.13])),
    reference("The Garden of Words", [54.45, 8.69, 0.78, 91.15, 4.11, 94.84, 4.96], Some([4.36, 67.38])),
    reference("The Garden of Words", [69.02, 14.53, 2.00, 99.48, 4.79, 88.12, 4.64], None),
];

/// One of our own scenes, and where its face lies.
struct Scene {
    name: &'static str,
    draw: Shot,
    face: Option<FaceBox>,
}

/// Only pictures that pass the benchmark belong here.
const SCENES: &[Scene] = &[
    Scene { name: "garden", draw: scenes::garden_rain, face: Some([0.587, 0.34, 0.700, 0.58]) },
    Scene { name: "roof", draw: scenes::roof_dusk, face: Some([0.540, 0.36, 0.655, 0.585]) },
    Scene { name: "window", draw: scenes::window_night, face: Some([0.375, 0.36, 0.535, 0.76]) },
    Scene { name: "fire", draw: scenes::fireside, face: Some([0.517, 0.24, 0.640, 0.52]) },
    Scene { name: "laughter", draw: scenes::laughter, face: Some([0.360, 0.36, 0.545, 0.76]) },
    Scene { name: "storm", draw: scenes::storm, face: Some([0.450, 0.36, 0.630, 0.78]) },
    Scene { name: "meadow", draw: scenes::meadow_noon, face: None },
];

/// What a good picture needs more of, or what it must not have too much of.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Wanted {
    More,
    Less,
}

struct Measure {
    name: &'static str,
    wanted: Wanted,
    value: fn(&Reading) -> Option<f32>,
}

const MEASURES: [Measure; 7] = [
    Measure { name: "range of tones", wanted: Wanted::More, value: |r| Some(r.range) },
    Measure { name: "large shapes", wanted: Wanted::More, value: |r| Some(r.masses) },
    Measure { name: "fine drawing", wanted: Wanted::More, value: |r| Some(r.detail) },
    Measure { name: "painted area", wanted: Wanted::More, value: |r| Some(r.painted) },
    Measure { name: "strength of colour", wanted: Wanted::Less, value: |r| Some(r.colour) },
    Measure { name: "face apart from place", wanted: Wanted::Less, value: |r| r.face.map(|face| face.apart) },
    Measure { name: "calm face", wanted: Wanted::More, value: |r| r.face.map(|face| face.calm) },
];

struct Verdict {
    measure: &'static str,
    wanted: Wanted,
    value: f32,
    limit: f32,
    /// The share of the references that this picture beats, in percent.
    beaten: f32,
}

impl Verdict {
    fn passes(&self) -> bool {
        match self.wanted {
            Wanted::More => self.value >= self.limit,
            Wanted::Less => self.value <= self.limit,
        }
    }
}

/// Compares a picture with the references. Even great pictures leave the common ground in one way, so the two most
/// extreme references do not count for the limit.
fn judge(reading: &Reading) -> Vec<Verdict> {
    const LEFT_OUT: usize = 2;
    MEASURES
        .iter()
        .filter_map(|measure| {
            let value = (measure.value)(reading)?;
            let mut known: Vec<f32> = REFERENCES.iter().filter_map(|reference| (measure.value)(&reference.reading)).collect();
            known.sort_by(|a, b| if measure.wanted == Wanted::More { a.total_cmp(b) } else { b.total_cmp(a) });
            let beaten = known.iter().filter(|other| if measure.wanted == Wanted::More { value > **other } else { value < **other }).count();
            Some(Verdict { measure: measure.name, wanted: measure.wanted, value, limit: known[LEFT_OUT], beaten: beaten as f32 / known.len() as f32 * 100.0 })
        })
        .collect()
}

/// The film whose picture has the most similar tones and colours.
fn closest(reading: &Reading) -> &'static str {
    let numbers = |r: &Reading| [r.range / 80.0, r.masses / 20.0, r.detail / 2.0, r.painted / 100.0, r.colour / 10.0, r.accord / 100.0, r.warmth / 10.0];
    let ours = numbers(reading);
    let apart = |reference: &Reference| numbers(&reference.reading).iter().zip(ours).map(|(a, b)| (a - b).powi(2)).sum::<f32>();
    REFERENCES.iter().min_by(|a, b| apart(a).total_cmp(&apart(b))).map_or("", |reference| reference.film)
}

/// Draws all scenes at once and measures them.
fn readings(height: usize) -> Result<Vec<(&'static str, Reading)>> {
    let width = height * 16 / 9;
    thread::scope(|scope| {
        let running: Vec<_> = SCENES.iter().map(|scene| (scene, scope.spawn(move || read(&(scene.draw)(0.0, width, height), width, height, scene.face)))).collect();
        running
            .into_iter()
            .map(|(scene, thread)| thread.join().map(|reading| (scene.name, reading)).map_err(|_| Error::other(format!("the scene '{}' could not be drawn", scene.name))))
            .collect()
    })
}

/// Draws our scenes, prints how they compare with the references, and fails if one of them falls below.
pub fn compare(height: usize) -> Result<()> {
    let mut failed = Vec::new();
    for (name, reading) in readings(height)? {
        println!("{name} (closest to {})", closest(&reading));
        for verdict in judge(&reading) {
            let sign = if verdict.wanted == Wanted::More { "at least" } else { "at most " };
            let mark = if verdict.passes() { "     " } else { "BELOW" };
            println!("  {mark} {:<22} {:>6.2}   {sign} {:>6.2}   better than {:>3.0} % of the references", verdict.measure, verdict.value, verdict.limit, verdict.beaten);
            if !verdict.passes() {
                failed.push(format!("{name}: {}", verdict.measure));
            }
        }
    }
    if failed.is_empty() { Ok(()) } else { Err(Error::other(format!("below the references: {}", failed.join(", ")))) }
}

/// Prints the numbers of one picture, as a line for the list of reference scenes.
pub fn measure(picture: &Path, face: Option<FaceBox>) -> Result<()> {
    let (bytes, width, height) = read_png(picture)?;
    println!("{:?}", read(&bytes, width, height, face));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_scene_falls_below_the_greatest_scenes() -> Result<()> {
        compare(540)
    }

    #[test]
    fn the_references_pass_except_for_the_few_extreme_ones() {
        for measure in &MEASURES {
            let below = REFERENCES.iter().filter(|reference| judge(&reference.reading).iter().any(|verdict| verdict.measure == measure.name && !verdict.passes())).count();
            assert!(below <= 2, "{} references fail in '{}'", below, measure.name);
        }
    }
}
