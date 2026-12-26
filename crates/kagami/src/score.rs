//! Music and sounds of the trailer. All times are in beats, so that cuts and notes fall together.

use crate::film::BEAT;
use genga::sound::{Tape, blow, fire, heartbeat, note, piano, rain, strings, thunder, wind};

struct Score {
    dry: Tape,
    wet: Tape,
}

impl Score {
    fn keys(&mut self, beat: f32, name: &str, force: f32) {
        let frequency = note(name);
        let side = ((frequency / 260.0).log2() * 0.22).clamp(-0.5, 0.5);
        // Nobody plays exactly on the beat.
        let late = genga::math::hash(beat as i32, frequency as i32, 3) * 0.018;
        self.wet.add(beat * BEAT + late, &piano(frequency, force, 5.0), 0.42, side);
    }

    fn bow(&mut self, beat: f32, beats: f32, names: &[&str], loudness: f32, attack: f32, bright: f32) {
        for (i, name) in names.iter().enumerate() {
            let seconds = beats * BEAT + 0.5;
            let sound = strings(note(name), seconds, attack, 0.7, bright, i as u32 * 13 + (beat * 10.0) as u32);
            let side = (i as f32 / names.len() as f32 - 0.4) * 1.1;
            self.wet.add(beat * BEAT, &sound, loudness, side);
        }
    }
}

/// `starts` are the first beats of the cuts, in the order of the film.
pub fn trailer(beats: f32) -> Tape {
    let seconds = beats * BEAT;
    let mut score = Score { dry: Tape::new(seconds), wet: Tape::new(seconds) };

    // Weather and rooms.
    let mut outside = rain(seconds, 4);
    outside.shape(|t| {
        let b = t / BEAT;
        let level = genga::math::keys(
            &[(0.0, 0.0), (1.0, 1.0), (5.9, 1.0), (6.0, 0.55), (14.9, 0.6), (15.0, 0.06), (24.9, 0.04), (25.0, 0.0), (42.0, 0.0), (42.05, 0.5), (46.9, 0.6), (47.0, 0.22), (52.0, 0.0)],
            b,
        );
        level * 0.55
    });
    score.dry.mix(&outside, 1.0);
    let mut hearth = fire(10.0 * BEAT, 6);
    hearth.shape(|t| genga::math::keys(&[(0.0, 0.9), (6.0, 0.9), (6.05, 1.2), (9.6, 1.3), (10.0, 0.0)], t / BEAT));
    add_tape(&mut score.dry, &hearth, 15.0 * BEAT);
    let mut air = wind(17.0 * BEAT, 8);
    air.shape(|t| genga::math::keys(&[(0.0, 0.2), (1.0, 1.0), (16.0, 0.9), (17.0, 0.0)], t / BEAT));
    add_tape(&mut score.dry, &air, 25.0 * BEAT);
    score.wet.add(3.45, &thunder(5.5, 12), 0.55, 0.35);

    // The storm: a lonely motif that falls.
    score.keys(0.5, "D2", 0.35);
    for (beat, name, force) in [(1.0, "A4", 0.30), (2.0, "D5", 0.36), (3.0, "F5", 0.42), (4.0, "E5", 0.36), (5.0, "A4", 0.28)] {
        score.keys(beat, name, force);
    }

    // His eyes open.
    score.dry.add(6.0 * BEAT, &blow(2.6), 0.75, 0.0);
    score.bow(6.0, 9.0, &["D2", "A2"], 0.24, 1.2, 0.2);
    for (beat, name, force) in [(6.0, "D1", 0.6), (7.0, "Bb4", 0.32), (7.5, "A4", 0.28), (8.5, "E5", 0.34), (9.0, "D5", 0.28)] {
        score.keys(beat, name, force);
    }

    // At the window: the motif again, fuller, with a bass that walks down.
    let window = [
        (10.0, "Bb1", 0.5), (10.0, "F3", 0.3), (10.5, "D5", 0.42), (11.0, "F5", 0.46), (11.5, "A5", 0.50), (12.0, "A1", 0.45),
        (12.0, "E3", 0.3), (12.5, "G5", 0.42), (13.0, "E5", 0.38), (13.5, "G1", 0.45), (13.5, "D3", 0.3), (14.0, "D5", 0.34), (14.5, "C#5", 0.30),
    ];
    window.iter().for_each(|(beat, name, force)| score.keys(*beat, name, *force));

    // The old man: almost no music, only weight.
    score.dry.add(15.0 * BEAT, &blow(3.0), 0.6, 0.0);
    score.bow(15.0, 6.2, &["G1", "D2", "Bb2"], 0.26, 1.6, 0.12);
    score.bow(18.0, 3.2, &["C#3"], 0.13, 1.4, 0.2);
    for (beat, name, force) in [(16.0, "G2", 0.34), (17.5, "Bb2", 0.30), (18.5, "C#3", 0.32), (20.0, "D3", 0.28)] {
        score.keys(beat, name, force);
    }
    score.bow(21.0, 3.7, &["Eb2", "Bb2", "D3", "A3"], 0.24, 2.4, 0.5);
    for beat in [21.0, 22.0, 23.0, 23.75, 24.35] {
        score.dry.add(beat * BEAT, &heartbeat(), 0.85, 0.0);
    }

    // The sky opens. Four chords that climb and never quite come home.
    let chords: [(f32, [&str; 6], [&str; 4]); 8] = [
        (25.0, ["Bb2", "F3", "Bb3", "D4", "F4", "D4"], ["Bb2", "F3", "D4", "A4"]),
        (27.0, ["C3", "G3", "C4", "E4", "G4", "E4"], ["C3", "G3", "E4", "G4"]),
        (29.0, ["D3", "A3", "D4", "F4", "A4", "F4"], ["D3", "A3", "F4", "A4"]),
        (31.0, ["A2", "E3", "C4", "E4", "G4", "E4"], ["A2", "E3", "C4", "G4"]),
        (33.0, ["Bb2", "F3", "Bb3", "D4", "F4", "D4"], ["Bb2", "F3", "D4", "F4"]),
        (35.0, ["C3", "G3", "C4", "E4", "G4", "E4"], ["C3", "G3", "E4", "C5"]),
        (37.0, ["F3", "C4", "F4", "A4", "C5", "A4"], ["F2", "C4", "A4", "C5"]),
        (39.0, ["Bb2", "F3", "D4", "F4", "Bb4", "F4"], ["Bb2", "F4", "D5", "F5"]),
    ];
    score.keys(25.0, "Bb1", 0.6);
    for (start, broken, held) in chords {
        let rise = genga::math::progress(25.0, 41.0, start);
        let last = start > 38.0;
        for k in 0..if last { 12 } else { 8 } {
            let beat = start + k as f32 * 0.25;
            score.keys(beat, broken[k % 6], 0.24 + 0.16 * rise + if k % 4 == 0 { 0.08 } else { 0.0 });
        }
        let beats = if last { 2.9 } else { 2.0 };
        score.bow(start, beats, &held, 0.13 + 0.12 * rise, 0.5, 0.35 + 0.5 * rise);
    }
    let melody = [
        (25.5, "F5", 0.5), (26.0, "G5", 0.5), (26.5, "A5", 0.56), (28.0, "G5", 0.5), (28.5, "C6", 0.6), (30.0, "A5", 0.55), (30.5, "F5", 0.5),
        (31.0, "E5", 0.48), (32.0, "G5", 0.5), (33.0, "F5", 0.55), (33.5, "G5", 0.55), (34.0, "A5", 0.62), (34.5, "D6", 0.7), (35.5, "C6", 0.64),
        (36.0, "G5", 0.56), (37.0, "A5", 0.64), (37.5, "C6", 0.7), (38.0, "F6", 0.78), (39.0, "D6", 0.74), (39.5, "F6", 0.78), (40.0, "A6", 0.84),
        (41.0, "G6", 0.80),
    ];
    melody.iter().for_each(|(beat, name, force)| score.keys(*beat, name, *force));

    // The smile: everything stops, two notes from the beginning, one wrong bass.
    score.bow(42.0, 5.0, &["D1", "D2"], 0.30, 0.3, 0.1);
    for (beat, name, force) in [(42.75, "D6", 0.22), (43.5, "A5", 0.20), (44.0, "G#1", 0.5), (44.0, "D1", 0.6), (45.25, "F5", 0.2), (46.0, "E5", 0.2)] {
        score.keys(beat, name, force);
    }
    score.bow(44.0, 3.0, &["G#2", "D3", "A3"], 0.16, 2.2, 0.8);

    // The title.
    score.dry.add(47.0 * BEAT, &blow(4.0), 1.0, 0.0);
    for (name, force) in [("D1", 0.9), ("D2", 0.8), ("A2", 0.6), ("F4", 0.6), ("A4", 0.6), ("E5", 0.6), ("D5", 0.5)] {
        score.keys(47.0, name, force);
    }
    score.bow(47.0, 5.0, &["D2", "A2", "F3", "E4"], 0.18, 0.2, 0.4);
    score.keys(49.0, "A5", 0.3);
    score.keys(50.0, "D6", 0.26);

    // Before the sky opens and before the smile the room falls silent for a moment.
    let hall = score.wet.hall(3.4);
    let mut whole = score.dry;
    whole.mix(&score.wet, 0.9);
    whole.mix(&hall, 0.55);
    whole.shape(|t| {
        let b = t / BEAT;
        let breath = genga::math::keys(&[(24.6, 1.0), (24.95, 0.15), (25.0, 1.0)], b);
        let stop = genga::math::keys(&[(41.9, 1.0), (42.0, 0.30), (42.6, 0.8), (46.8, 0.9), (47.0, 1.0)], b);
        let end = genga::math::smoothstep(beats, beats - 2.0, b);
        breath * stop * end * 0.95
    });
    whole
}

fn add_tape(tape: &mut Tape, part: &Tape, at: f32) {
    tape.add(at, &part.left, std::f32::consts::SQRT_2 * 0.707, -1.0);
    tape.add(at, &part.right, std::f32::consts::SQRT_2 * 0.707, 1.0);
}
