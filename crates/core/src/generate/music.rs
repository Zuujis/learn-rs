//! Note names on the treble staff, note lengths, and counting a bar of 4/4. Lengths are counted in eighth notes.

use super::{Ask, Question, ROUND, Random, Sound, Tone};
use crate::{content::Level, figures::Picture, staff};

pub(super) const LOWEST: i8 = staff::LOWEST;
pub(super) const HIGHEST: i8 = staff::HIGHEST;
const BPM: u16 = 84;
/// The pitch rhythm examples are written and played on: B on the middle line.
const RHYTHM: i8 = 34;

pub(super) fn treble(level: &Level, random: &mut Random) -> Vec<Question> {
    let pool: Vec<i8> = (level.low.unwrap_or(LOWEST)..=level.high.unwrap_or(HIGHEST)).collect();
    random
        .bag(&pool, ROUND)
        .into_iter()
        .map(|pitch| {
            let letter = staff::letter(pitch);
            Question {
                prompt: "Which note is this?".to_owned(),
                figure: Some(Picture::Staff(staff::one_note(pitch))),
                ask: Ask::Choose {
                    choices: staff::LETTERS.iter().map(|l| (*l).to_owned()).collect(),
                    answer: staff::LETTERS.iter().position(|l| *l == letter).unwrap_or_default(),
                },
                why: format!("It is {letter}: {}.", staff::place(pitch)),
                sound: Some(Sound {
                    bpm: BPM,
                    clicks: false,
                    tones: vec![Tone { midi: Some(staff::midi(pitch)), beats: 2.0 }],
                }),
            }
        })
        .collect()
}

pub(crate) fn value_name(len: u8, rest: bool) -> String {
    let length = match len {
        1 => "eighth",
        2 => "quarter",
        4 => "half",
        _ => "whole",
    };
    format!("{length} {}", if rest { "rest" } else { "note" })
}

fn beats(len: u8) -> &'static str {
    match len {
        1 => "half a beat",
        2 => "1 beat",
        4 => "2 beats",
        _ => "4 beats",
    }
}

pub(crate) fn value_sound(len: u8, rest: bool) -> Sound {
    let midi = (!rest).then(|| staff::midi(RHYTHM));
    Sound { bpm: BPM, clicks: true, tones: vec![Tone { midi, beats: f32::from(len) / 2.0 }] }
}

pub(super) fn values(level: &Level, random: &mut Random) -> Vec<Question> {
    let mut pool: Vec<(u8, bool)> = [1, 2, 4, 8].into_iter().map(|len| (len, false)).collect();
    if level.more {
        pool.extend([1, 2, 4, 8].into_iter().map(|len| (len, true)));
    }
    const LENS: [u8; 4] = [1, 2, 4, 8];
    random
        .bag(&pool, ROUND)
        .into_iter()
        .map(|(len, rest)| Question {
            prompt: "In 4/4, how many beats does this last?".to_owned(),
            figure: Some(Picture::Staff(staff::value(len, rest))),
            ask: Ask::Choose {
                choices: ["½", "1", "2", "4"].map(str::to_owned).to_vec(),
                answer: LENS.iter().position(|l| *l == len).unwrap_or_default(),
            },
            why: format!("It is the {}: {}.", value_name(len, rest), beats(len)),
            sound: Some(value_sound(len, rest)),
        })
        .collect()
}

/// The eight half beats of a bar, as they are counted. `1&` is the “and” after 1.
const COUNTS: [&str; 8] = ["1", "1&", "2", "2&", "3", "3&", "4", "4&"];

/// One bar of notes and rests, as (length, is a rest), written the way printed music normally writes it: a whole or
/// half rest only where it fills the bar or half a bar, and two short rests that make one longer rest are not left
/// apart.
fn one_bar(eighths: bool, random: &mut Random) -> Vec<(u8, bool)> {
    let mut events: Vec<(u8, bool)> = Vec::new();
    let mut at: u8 = 0;
    while at < 8 {
        let choices: &[u8] = if at % 2 == 1 {
            &[1]
        } else if at == 0 {
            if eighths { &[1, 2, 2, 4, 8] } else { &[2, 2, 4, 8] }
        } else if at + 4 <= 8 {
            if eighths { &[1, 2, 2, 4] } else { &[2, 2, 4] }
        } else if eighths {
            &[1, 2]
        } else {
            &[2]
        };
        let len = choices[random.below(choices.len())];
        let mut rest = random.below(3) == 0;
        let previous = events.last().copied();
        // A half rest starts on beat 1 or 3.
        if len == 4 && !at.is_multiple_of(4) {
            rest = false;
        }
        // Two eighth rests in one beat are a quarter rest; two quarter rests in half a bar are a half rest; two half
        // rests are a whole rest.
        if previous == Some((len, true)) && (at % (len * 2)) == len {
            rest = false;
        }
        events.push((len, rest));
        at += len;
    }
    events
}

pub(super) fn bars(level: &Level, random: &mut Random) -> Vec<Question> {
    (0..ROUND)
        .map(|_| {
            let events = one_bar(level.more, random);
            // Ask about something after the first where there is one: the first always starts on 1.
            let mark = if events.len() > 1 { 1 + random.below(events.len() - 1) } else { 0 };
            let at: u8 = events[..mark].iter().map(|e| e.0).sum();
            let (len, rest) = events[mark];
            let tones = events
                .iter()
                .map(|&(len, rest)| Tone { midi: (!rest).then(|| staff::midi(RHYTHM)), beats: f32::from(len) / 2.0 })
                .collect();
            let name = value_name(len, rest);
            Question {
                prompt: format!("On which count does the coloured {name} start?"),
                figure: Some(Picture::Staff(staff::colour_note(&staff::bar(&events), mark))),
                ask: Ask::Choose { choices: COUNTS.map(str::to_owned).to_vec(), answer: usize::from(at) },
                why: format!(
                    "Add up what comes before it: {} {}. So it starts on {}.",
                    f32::from(at) / 2.0,
                    if at == 2 { "beat" } else { "beats" },
                    COUNTS[usize::from(at)]
                ),
                sound: Some(Sound { bpm: BPM, clicks: true, tones }),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bar_holds_four_beats_and_is_written_properly() {
        for seed in 0..3000 {
            for eighths in [false, true] {
                let events = one_bar(eighths, &mut Random::new(seed));
                assert_eq!(events.iter().map(|e| e.0).sum::<u8>(), 8, "{events:?}");
                let mut at = 0u32;
                for (i, &(len, rest)) in events.iter().enumerate() {
                    assert!(eighths || len > 1, "{events:?}");
                    assert!(len == 1 || at.is_multiple_of(2), "{events:?}");
                    assert!(len != 8 || at == 0, "{events:?}");
                    assert!(!(rest && len == 4 && !at.is_multiple_of(4)), "{events:?}");
                    let pairs_up =
                        rest && at.is_multiple_of(u32::from(len) * 2) && events.get(i + 1) == Some(&(len, true));
                    assert!(!pairs_up, "{events:?}");
                    at += u32::from(len);
                }
            }
        }
    }
}
