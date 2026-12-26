//! Sound made from numbers: instruments, weather, reverberation and a stereo tape to put them on.

use crate::math::{Random, lerp, saturate, smoothstep};
use std::f32::consts::TAU;
use std::fs::File;
use std::io::{BufWriter, Result, Write};
use std::path::Path;

pub const SAMPLES: f32 = 48_000.0;

/// A stereo tape of fixed length.
pub struct Tape {
    pub left: Vec<f32>,
    pub right: Vec<f32>,
}

fn count(seconds: f32) -> usize {
    (seconds * SAMPLES) as usize
}

impl Tape {
    pub fn new(seconds: f32) -> Tape {
        Tape { left: vec![0.0; count(seconds)], right: vec![0.0; count(seconds)] }
    }

    /// Adds a sound at a time in seconds. `side` is -1 for left and 1 for right.
    pub fn add(&mut self, at: f32, sound: &[f32], loudness: f32, side: f32) {
        let angle = (side + 1.0) * std::f32::consts::FRAC_PI_4;
        let (left, right) = (angle.cos() * loudness, angle.sin() * loudness);
        let start = count(at.max(0.0));
        for (i, sample) in sound.iter().enumerate().take(self.left.len().saturating_sub(start)) {
            self.left[start + i] += sample * left;
            self.right[start + i] += sample * right;
        }
    }

    pub fn mix(&mut self, other: &Tape, loudness: f32) {
        for (own, others) in [(&mut self.left, &other.left), (&mut self.right, &other.right)] {
            own.iter_mut().zip(others).for_each(|(a, b)| *a += b * loudness);
        }
    }

    /// Changes the loudness over time.
    pub fn shape(&mut self, loudness: impl Fn(f32) -> f32) {
        for side in [&mut self.left, &mut self.right] {
            side.iter_mut().enumerate().for_each(|(i, sample)| *sample *= loudness(i as f32 / SAMPLES));
        }
    }

    /// The sound of a large hall around everything on this tape, without the direct sound.
    pub fn hall(&self, seconds: f32) -> Tape {
        const COMBS: [usize; 8] = [1687, 1801, 1931, 2053, 2213, 2347, 2473, 2609];
        const DIFFUSERS: [usize; 4] = [605, 480, 371, 245];
        let input: Vec<f32> = self.left.iter().zip(&self.right).map(|(a, b)| (a + b) * 0.5).collect();
        let side = |spread: usize| {
            let mut out = vec![0.0f32; input.len()];
            for length in COMBS {
                let length = length + spread;
                let keep = 10f32.powf(-3.0 * length as f32 / SAMPLES / seconds);
                let (mut line, mut dull) = (vec![0.0f32; length], 0.0f32);
                for (i, sample) in input.iter().enumerate() {
                    let echo = line[i % length];
                    dull = echo * 0.62 + dull * 0.38;
                    line[i % length] = sample + dull * keep;
                    out[i] += echo * 0.125;
                }
            }
            for length in DIFFUSERS {
                let length = length + spread;
                let mut line = vec![0.0f32; length];
                for (i, sample) in out.iter_mut().enumerate() {
                    let echo = line[i % length];
                    let fresh = *sample + echo * 0.5;
                    line[i % length] = fresh;
                    *sample = echo - fresh * 0.5;
                }
            }
            out
        };
        Tape { left: side(0), right: side(37) }
    }

    /// Writes a 16-bit WAV file. Loud peaks are rounded instead of cut.
    pub fn write_wav(&self, path: &Path) -> Result<()> {
        let mut file = BufWriter::new(File::create(path)?);
        let bytes = (self.left.len() * 4) as u32;
        file.write_all(b"RIFF")?;
        file.write_all(&(36 + bytes).to_le_bytes())?;
        file.write_all(b"WAVEfmt ")?;
        file.write_all(&16u32.to_le_bytes())?;
        file.write_all(&1u16.to_le_bytes())?;
        file.write_all(&2u16.to_le_bytes())?;
        file.write_all(&(SAMPLES as u32).to_le_bytes())?;
        file.write_all(&(SAMPLES as u32 * 4).to_le_bytes())?;
        file.write_all(&4u16.to_le_bytes())?;
        file.write_all(&16u16.to_le_bytes())?;
        file.write_all(b"data")?;
        file.write_all(&bytes.to_le_bytes())?;
        for (left, right) in self.left.iter().zip(&self.right) {
            for sample in [left, right] {
                file.write_all(&((sample.tanh() * 32_000.0) as i16).to_le_bytes())?;
            }
        }
        file.flush()
    }
}

/// Frequency of a note such as "D4", "Bb2" or "F#5".
pub fn note(name: &str) -> f32 {
    let mut letters = name.chars();
    let base = match letters.next() {
        Some('C') => 0,
        Some('D') => 2,
        Some('E') => 4,
        Some('F') => 5,
        Some('G') => 7,
        Some('A') => 9,
        Some('B') => 11,
        _ => panic!("'{name}' is not a note"),
    };
    let rest = letters.as_str();
    let (shift, octave) = match rest.as_bytes().first() {
        Some(b'b') => (-1, &rest[1..]),
        Some(b'#') => (1, &rest[1..]),
        _ => (0, rest),
    };
    let Ok(octave) = octave.parse::<i32>() else { panic!("'{name}' is not a note") };
    440.0 * 2f32.powf((base + shift + 12 * octave - 57) as f32 / 12.0)
}

/// Simple one-pole filter that keeps what lies below `frequency`.
pub fn below(sound: &mut [f32], frequency: f32) {
    let share = 1.0 - (-TAU * frequency / SAMPLES).exp();
    let mut memory = 0.0;
    for sample in sound {
        memory += (*sample - memory) * share;
        *sample = memory;
    }
}

pub fn above(sound: &mut [f32], frequency: f32) {
    let mut low = sound.to_vec();
    below(&mut low, frequency);
    sound.iter_mut().zip(low).for_each(|(sample, low)| *sample -= low);
}

pub fn hiss(seconds: f32, seed: u32) -> Vec<f32> {
    let mut random = Random::new(seed);
    (0..count(seconds)).map(|_| random.next() * 2.0 - 1.0).collect()
}

/// A felt piano. `force` 0..1 makes the note louder and brighter.
pub fn piano(frequency: f32, force: f32, seconds: f32) -> Vec<f32> {
    let mut sound = vec![0.0f32; count(seconds)];
    let stiffness = 0.00022 * (frequency / 220.0).powf(1.1);
    let ring = 5.5 * (220.0 / frequency).powf(0.45);
    let partials = ((9_000.0 / frequency) as i32).clamp(3, 22);
    for k in 1..=partials {
        let n = k as f32;
        let pitch = frequency * n * (1.0 + stiffness * n * n).sqrt();
        if pitch > SAMPLES * 0.45 {
            break;
        }
        let strength = (-n * lerp(0.75, 0.30, force)).exp() / n.powf(0.35) * (0.35 + (n * 0.41).sin().abs());
        let fade = ring / (1.0 + 0.42 * (n - 1.0));
        for (detune, share) in [(0.9994, 0.5), (1.0005, 0.5)] {
            let step = TAU * pitch * detune / SAMPLES;
            for (i, sample) in sound.iter_mut().enumerate() {
                let t = i as f32 / SAMPLES;
                // A string first loses its energy fast and then rings on for a long time.
                let decay = 0.72 * (-t * 5.2 / fade).exp() + 0.28 * (-t * 1.5 / fade).exp();
                *sample += (step * i as f32 % TAU).sin() * strength * share * decay;
            }
        }
    }
    let mut felt = hiss(0.05, frequency as u32 + 3);
    below(&mut felt, 420.0);
    let last = sound.len().max(1) as f32;
    for (i, sample) in sound.iter_mut().enumerate() {
        let t = i as f32 / SAMPLES;
        let knock = felt.get(i).map_or(0.0, |f| f * (-t * 90.0).exp() * 0.9);
        let release = smoothstep(1.0, 0.86, i as f32 / last);
        *sample = (*sample * saturate(t / 0.004) + knock) * release * lerp(0.35, 1.0, force);
    }
    sound
}

/// A group of bowed strings on one note.
pub fn strings(frequency: f32, seconds: f32, attack: f32, release: f32, bright: f32, seed: u32) -> Vec<f32> {
    let mut random = Random::new(seed);
    let mut sound = vec![0.0f32; count(seconds)];
    for _ in 0..6 {
        let detune = 1.0 + (random.next() - 0.5) * 0.009;
        let (rate, start) = (4.6 + random.next() * 1.3, random.next() * TAU);
        let mut phase = random.next() * TAU;
        for (i, sample) in sound.iter_mut().enumerate() {
            let t = i as f32 / SAMPLES;
            let vibrato = 1.0 + 0.0032 * (TAU * rate * t + start).sin() * saturate(t / 0.8);
            phase = (phase + TAU * frequency * detune * vibrato / SAMPLES) % TAU;
            let mut wave = 0.0;
            let mut n = 1.0;
            while n < 13.0 && frequency * n < 9_000.0 {
                wave += (phase * n).sin() / n * (-n * frequency / (900.0 + 2_600.0 * bright)).exp();
                n += 1.0;
            }
            *sample += wave / 6.0;
        }
    }
    for (i, sample) in sound.iter_mut().enumerate() {
        let t = i as f32 / SAMPLES;
        *sample *= smoothstep(0.0, attack, t) * smoothstep(seconds, seconds - release, t);
    }
    sound
}

/// A deep blow, felt more than heard.
pub fn blow(seconds: f32) -> Vec<f32> {
    let mut phase = 0.0;
    let mut skin = hiss(seconds, 77);
    below(&mut skin, 160.0);
    (0..count(seconds))
        .map(|i| {
            let t = i as f32 / SAMPLES;
            phase += TAU * (36.0 + 62.0 * (-t * 16.0).exp()) / SAMPLES;
            phase.sin() * (-t * 3.0 / seconds * 1.7).exp() * saturate(t / 0.003) + skin[i] * 1.6 * (-t * 14.0).exp()
        })
        .collect()
}

pub fn heartbeat() -> Vec<f32> {
    (0..count(0.7))
        .map(|i| {
            let t = i as f32 / SAMPLES;
            let thud = |start: f32, pitch: f32| {
                let t = t - start;
                if t < 0.0 { 0.0 } else { (TAU * pitch * t * (1.0 - t * 0.6)).sin() * (-t * 17.0).exp() * saturate(t / 0.006) }
            };
            thud(0.0, 54.0) + 0.65 * thud(0.24, 47.0)
        })
        .collect()
}

pub fn thunder(seconds: f32, seed: u32) -> Vec<f32> {
    let mut deep = hiss(seconds, seed);
    below(&mut deep, 85.0);
    below(&mut deep, 140.0);
    let mut roll = hiss(seconds, seed + 1);
    below(&mut roll, 2.6);
    let mut crack = hiss(seconds, seed + 2);
    below(&mut crack, 1_300.0);
    (0..count(seconds))
        .map(|i| {
            let t = i as f32 / SAMPLES;
            let rumble = deep[i] * 15.0 * (0.55 + (roll[i] * 90.0).abs().min(1.6)) * (-t * 2.4 / seconds).exp() * saturate(t / 0.05);
            rumble + crack[i] * 0.9 * (-t * 7.0).exp() * saturate(t / 0.01)
        })
        .collect()
}

/// Rain on glass: a soft hiss and single drops.
pub fn rain(seconds: f32, seed: u32) -> Tape {
    let mut tape = Tape::new(seconds);
    for (side, own) in [(-1.0, 0), (1.0, 5)] {
        let mut bed = hiss(seconds, seed + own);
        above(&mut bed, 500.0);
        below(&mut bed, 5_200.0);
        below(&mut bed, 7_000.0);
        tape.add(0.0, &bed, 0.22, side);
    }
    let mut random = Random::new(seed + 9);
    for _ in 0..(seconds * 46.0) as i32 {
        let (at, pitch) = (random.next() * seconds, lerp(700.0, 3_800.0, random.next()));
        let drop: Vec<f32> = (0..count(0.03))
            .map(|i| {
                let t = i as f32 / SAMPLES;
                (TAU * pitch * t * (1.0 + t * 6.0)).sin() * (-t * 210.0).exp()
            })
            .collect();
        tape.add(at, &drop, 0.10 * random.next().powi(3) + 0.006, random.next() * 2.0 - 1.0);
    }
    tape
}

/// An open fire: a low breath and dry cracks.
pub fn fire(seconds: f32, seed: u32) -> Tape {
    let mut tape = Tape::new(seconds);
    let mut breath = hiss(seconds, seed);
    below(&mut breath, 260.0);
    above(&mut breath, 50.0);
    let mut swell = hiss(seconds, seed + 1);
    below(&mut swell, 3.0);
    breath.iter_mut().zip(&swell).for_each(|(sample, swell)| *sample *= 0.7 + (swell * 60.0).abs().min(1.3));
    tape.add(0.0, &breath, 0.75, -0.3);
    let mut random = Random::new(seed + 2);
    for i in 0..(seconds * 15.0) as u32 {
        let (at, hard) = (random.next() * seconds, random.next().powi(3));
        let mut crack = hiss(0.02 + 0.03 * hard, seed + 50 + i);
        above(&mut crack, lerp(900.0, 2_600.0, random.next()));
        crack.iter_mut().enumerate().for_each(|(i, sample)| *sample *= (-(i as f32) / SAMPLES * 330.0).exp());
        tape.add(at, &crack, 0.05 + 0.55 * hard, random.next() * 1.4 - 0.9);
    }
    tape
}

pub fn wind(seconds: f32, seed: u32) -> Tape {
    let mut tape = Tape::new(seconds);
    for (side, own) in [(-0.8, 0), (0.8, 3)] {
        let source = hiss(seconds, seed + own);
        let (mut low, mut band) = (0.0f32, 0.0f32);
        let sound: Vec<f32> = source
            .iter()
            .enumerate()
            .map(|(i, sample)| {
                let t = i as f32 / SAMPLES + own as f32;
                let gust = 0.5 + 0.3 * (t * 0.9).sin() + 0.2 * (t * 2.3 + 1.0).sin();
                let f = 2.0 * (std::f32::consts::PI * lerp(180.0, 620.0, gust) / SAMPLES).sin();
                low += f * band;
                let high = sample - low - 0.35 * band;
                band += f * high;
                band * lerp(0.35, 1.0, gust)
            })
            .collect();
        tape.add(0.0, &sound, 0.16, side);
    }
    tape
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_have_the_usual_pitch() {
        assert!((note("A4") - 440.0).abs() < 0.01);
        assert!((note("C4") - 261.63).abs() < 0.01);
        assert!((note("Bb3") - 233.08).abs() < 0.01);
    }

    #[test]
    fn the_hall_fades_out() {
        let mut tape = Tape::new(4.0);
        tape.add(0.0, &piano(note("A4"), 0.5, 0.5), 1.0, 0.0);
        let hall = tape.hall(1.5);
        let loudest = |part: &[f32]| part.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        assert!(loudest(&hall.left[count(3.5)..]) < 0.05 * loudest(&hall.left[..count(1.0)]));
    }
}
