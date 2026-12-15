//! Turns a lesson's sound into samples, the same on every system: soft triangle tones, and a click on each beat
//! when the beats are to be counted.

use crate::generate::Sound;

/// Seconds a tone takes to rise and to fall, so it does not click.
const ATTACK: f32 = 0.02;
const RELEASE: f32 = 0.06;

fn tone(out: &mut [f32], rate: f32, from: f32, seconds: f32, frequency: f32, volume: f32) {
    let start = (from * rate) as usize;
    let length = (seconds * rate) as usize;
    for (i, sample) in out.iter_mut().skip(start).take(length).enumerate() {
        let t = i as f32 / rate;
        let envelope = (t / ATTACK).min((seconds - t) / RELEASE).clamp(0.0, 1.0);
        let turn = (t * frequency).fract();
        let triangle = 4.0 * (turn - 0.5).abs() - 1.0;
        *sample += triangle * envelope * volume;
    }
}

/// Mono samples from -1 to 1.
pub fn render(sound: &Sound, rate: u32) -> Vec<f32> {
    let rate = rate as f32;
    let beat = 60.0 / f32::from(sound.bpm.max(1));
    let beats: f32 = sound.tones.iter().map(|t| t.beats).sum();
    let mut out = vec![0.0; (beats * beat * rate).ceil() as usize];
    let mut from = 0.0;
    for t in &sound.tones {
        if let Some(midi) = t.midi {
            let frequency = 440.0 * ((f32::from(midi) - 69.0) / 12.0).exp2();
            tone(&mut out, rate, from, t.beats * beat * 0.95, frequency, 0.3);
        }
        from += t.beats * beat;
    }
    if sound.clicks {
        // A click on each beat, the first of four higher, so silence can be counted too.
        for i in 0..beats.ceil() as u32 {
            let frequency = if i % 4 == 0 { 1400.0 } else { 1000.0 };
            tone(&mut out, rate, i as f32 * beat, 0.05, frequency, 0.12);
        }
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
    fn a_beat_at_sixty_lasts_a_second_and_stays_in_range() {
        let out = render(&sound(Some(69), true), 8000);
        assert_eq!(out.len(), 8000);
        assert!(out.iter().all(|s| s.abs() <= 1.0));
        assert!(out.iter().any(|s| s.abs() > 0.2));
    }

    #[test]
    fn a_rest_is_silent_apart_from_its_click() {
        assert!(render(&sound(None, false), 8000).iter().all(|s| *s == 0.0));
        let clicked = render(&sound(None, true), 8000);
        assert!(clicked[..400].iter().any(|s| *s != 0.0));
        assert!(clicked[400..].iter().all(|s| *s == 0.0));
    }
}
