//! Turns a lesson's sound into samples, the same on every system: notes on a piano, and a click on each beat when
//! the beats are to be counted. The piano is the recorded one once [`load_piano`] has its file, and until then the
//! synthesized one.

use zuujis_sound::{banks, recorded, synth::Instrument};

use crate::generate::Sound;

/// Seconds a click takes to rise and to fall.
const ATTACK: f32 = 0.002;
const RELEASE: f32 = 0.03;

/// The recording's file name, and the version that changes when its contents do.
pub fn piano_file() -> (&'static str, &'static str) {
    (banks::PIANO.file, banks::PIANO.version)
}

/// Hands over the recorded piano's file. Each thread that renders needs it once.
pub fn load_piano(bytes: &[u8]) -> Result<(), String> {
    recorded::load(banks::PIANO.file, bytes)
}

pub fn has_piano() -> bool {
    recorded::is_loaded(Some(&banks::PIANO))
}

/// Adds `samples` into `out` from the sample `start`, making room for a note that rings past the last beat.
fn mix(out: &mut Vec<f32>, start: usize, samples: &[f32], gain: f32) {
    let end = start + samples.len();
    if out.len() < end {
        out.resize(end, 0.0);
    }
    for (into, sample) in out[start..].iter_mut().zip(samples) {
        *into += sample * gain;
    }
}

fn click(rate: f32, frequency: f32, volume: f32) -> Vec<f32> {
    let seconds = 0.05;
    (0..(seconds * rate) as usize)
        .map(|i| {
            let t = i as f32 / rate;
            let envelope = (t / ATTACK).min((seconds - t) / RELEASE).clamp(0.0, 1.0);
            let turn = (t * frequency).fract();
            (4.0 * (turn - 0.5).abs() - 1.0) * envelope * volume
        })
        .collect()
}

/// Mono samples from -1 to 1.
pub fn render(sound: &Sound, rate: u32) -> Vec<f32> {
    let beat = 60.0 / f64::from(sound.bpm.max(1));
    let beats: f64 = sound.tones.iter().map(|t| f64::from(t.beats)).sum();
    let rate_hz = f64::from(rate);
    let mut out = vec![0.0; (beats * beat * rate_hz).ceil() as usize];
    let level = recorded::balance(Instrument::Piano, rate_hz);
    let mut from = 0.0;
    for t in &sound.tones {
        let length = f64::from(t.beats) * beat;
        if let Some(midi) = t.midi {
            let note = recorded::note(Instrument::Piano, midi, length * 0.95, 0.8, rate_hz);
            mix(&mut out, (from * rate_hz) as usize, &note, level);
        }
        from += length;
    }
    if sound.clicks {
        // A click on each beat, the first of four higher, so silence can be counted too.
        for i in 0..beats.ceil() as u32 {
            let frequency = if i % 4 == 0 { 1400.0 } else { 1000.0 };
            let start = (f64::from(i) * beat * rate_hz) as usize;
            mix(&mut out, start, &click(rate as f32, frequency, 0.12), 1.0);
        }
    }
    for sample in &mut out {
        *sample = sample.clamp(-1.0, 1.0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generate::Tone;

    fn sound(midi: Option<u8>, clicks: bool) -> Sound {
        Sound { bpm: 60, clicks, tones: vec![Tone { midi, beats: 1.0 }] }
    }

    #[test]
    fn a_note_lasts_at_least_its_beat_and_stays_in_range() {
        let out = render(&sound(Some(69), true), 8000);
        assert!(out.len() >= 8000);
        assert!(out.iter().all(|s| s.abs() <= 1.0));
        assert!(out.iter().any(|s| s.abs() > 0.2));
    }

    #[test]
    fn the_shipped_recording_is_the_one_the_library_expects() {
        let before = render(&sound(Some(60), false), 8000);
        load_piano(include_bytes!("../../../web/sounds/piano.ogg")).unwrap();
        assert!(has_piano());
        let after = render(&sound(Some(60), false), 8000);
        assert_ne!(before, after);
        assert!(after.iter().any(|s| s.abs() > 0.2));
    }

    #[test]
    fn a_rest_is_silent_apart_from_its_click() {
        let rest = render(&sound(None, false), 8000);
        assert_eq!(rest.len(), 8000);
        assert!(rest.iter().all(|s| *s == 0.0));
        let clicked = render(&sound(None, true), 8000);
        assert!(clicked[..400].iter().any(|s| *s != 0.0));
        assert!(clicked[400..].iter().all(|s| *s == 0.0));
    }
}
