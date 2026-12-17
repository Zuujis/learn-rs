//! The second lesson: count notes and rests in 4/4.

use acorde_core::{Duration, Note, Pitch, Score, Step};
use serde::Serialize;

use crate::engrave::render;

pub const ROUND: usize = 8;
const BEAT: u8 = 2;
const BAR: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Value {
    pub len: u8,
    pub rest: bool,
    pub name: &'static str,
    pub beats: &'static str,
    pub answer: &'static str,
}

fn value(len: u8, rest: bool) -> Value {
    let name = match (rest, len) {
        (false, 1) => "eighth note",
        (false, 2) => "quarter note",
        (false, 4) => "half note",
        (false, 8) => "whole note",
        (true, 1) => "eighth rest",
        (true, 2) => "quarter rest",
        (true, 4) => "half rest",
        _ => "whole rest",
    };
    let beats = match len {
        1 => "half a beat",
        2 => "1 beat",
        4 => "2 beats",
        _ => "4 beats",
    };
    let answer = match len {
        1 => "½",
        2 => "1",
        4 => "2",
        _ => "4",
    };
    Value { len, rest, name, beats, answer }
}

pub fn values() -> Vec<Value> {
    [false, true]
        .into_iter()
        .flat_map(|rest| [1, 2, 4, 8].into_iter().map(move |len| value(len, rest)))
        .collect()
}

#[derive(Serialize)]
pub struct Question {
    pub len: u8,
    pub rest: bool,
    pub answer: &'static str,
    pub name: &'static str,
    pub explanation: &'static str,
}

pub fn round(level: u8, seed: u32) -> Vec<Question> {
    let allowed: Vec<(u8, bool)> = match level {
        1 => [1, 2, 4, 8].into_iter().map(|len| (len, false)).collect(),
        _ => values().into_iter().map(|item| (item.len, item.rest)).collect(),
    };
    let mut random = seed | 1;
    let mut next = || {
        random ^= random << 13;
        random ^= random >> 17;
        random ^= random << 5;
        random as usize
    };
    let mut asked = Vec::new();
    while asked.len() < ROUND {
        let mut bag = allowed.clone();
        for i in (1..bag.len()).rev() {
            bag.swap(i, next() % (i + 1));
        }
        if asked.last() == bag.first() {
            bag.rotate_left(1);
        }
        asked.extend(bag);
    }
    asked.truncate(ROUND);
    asked.into_iter().map(|(len, rest)| {
        let item = value(len, rest);
        Question { len, rest, answer: item.answer, name: item.name, explanation: item.beats }
    }).collect()
}

#[derive(Serialize)]
pub struct BarEvent {
    pub len: u8,
    pub rest: bool,
    pub start: u8,
}

#[derive(Serialize)]
pub struct BarQuestion {
    pub events: Vec<BarEvent>,
    pub marked: usize,
    pub start: u8,
    pub start_label: &'static str,
}

fn start_label(start: u8) -> &'static str {
    ["1", "and", "2", "and", "3", "and", "4", "and"][start as usize]
}

pub fn bar(seed: u32) -> BarQuestion {
    let mut random = seed | 1;
    let mut next = || {
        random ^= random << 13;
        random ^= random >> 17;
        random ^= random << 5;
        random as usize
    };
    let mut events = Vec::new();
    let mut at = 0;
    while at < BAR {
        let choices: &[u8] = if at % BEAT == 1 {
            &[1]
        } else if at + 8 <= BAR {
            &[1, 2, 4, 8]
        } else if at + 4 <= BAR {
            &[1, 2, 4]
        } else {
            &[1, 2]
        };
        let len = choices[next() % choices.len()];
        let rest = next() % 2 == 0;
        events.push(BarEvent { len, rest, start: at });
        at += len;
    }
    let marked = next() % events.len();
    let start = events[marked].start;
    BarQuestion { events, marked, start, start_label: start_label(start) }
}

fn duration(len: u8) -> Duration {
    match len {
        1 => Duration::Eighth,
        2 => Duration::Quarter,
        4 => Duration::Half,
        _ => Duration::Whole,
    }
}

pub fn svg(len: u8, rest: bool) -> Result<String, String> {
    let mut score = Score::new("", 96, 4, 4, 0, 1);
    score.metadata.title = String::new();
    let note = if rest {
        Note::rest(duration(len))
    } else {
        Note::new(Pitch::new(Step::C, 4), duration(len))
    };
    score.parts[0].staves[0].measures[0].voices[0] = vec![note];
    render(&score, 520.0, 1)
}

pub fn bar_svg(question: &BarQuestion) -> Result<String, String> {
    let mut score = Score::new("", 96, 4, 4, 0, 1);
    score.metadata.title = String::new();
    score.parts[0].staves[0].measures[0].voices[0] = question.events.iter().map(|event| {
        if event.rest { Note::rest(duration(event.len)) } else { Note::new(Pitch::new(Step::C, 4), duration(event.len)) }
    }).collect();
    render(&score, 760.0, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_beat_table_is_the_lesson() {
        assert_eq!(values().iter().map(|v| (v.rest, v.len, v.beats)).collect::<Vec<_>>(), vec![
            (false, 1, "half a beat"), (false, 2, "1 beat"), (false, 4, "2 beats"), (false, 8, "4 beats"),
            (true, 1, "half a beat"), (true, 2, "1 beat"), (true, 4, "2 beats"), (true, 8, "4 beats"),
        ]);
    }

    #[test]
    fn generated_bars_are_four_beats_and_starts_are_sums() {
        for seed in 0..500 {
            let question = bar(seed);
            assert_eq!(question.events.iter().map(|event| event.len).sum::<u8>(), BAR);
            for (index, event) in question.events.iter().enumerate() {
                if event.len == 1 && event.start % BEAT == 0 {
                    assert_eq!(event.start % BEAT, 0);
                    assert_eq!(question.events[index + 1].len, 1);
                    assert_eq!(question.events[index + 1].start, event.start + 1);
                }
            }
            assert_eq!(question.start, question.events[..question.marked].iter().map(|event| event.len).sum::<u8>());
            assert_eq!(question.start_label, start_label(question.start));
        }
    }

    #[test]
    fn rounds_stay_in_level_and_cover_the_values() {
        for seed in 0..500 {
            for level in 1..=2 {
                let questions = round(level, seed);
                assert!(questions.windows(2).all(|pair| (pair[0].len, pair[0].rest) != (pair[1].len, pair[1].rest)));
                if level == 1 { assert!(questions.iter().all(|question| !question.rest)); }
                for item in values().into_iter().filter(|item| level == 2 || !item.rest) {
                    assert!(questions.iter().any(|question| question.len == item.len && question.rest == item.rest));
                }
            }
        }
    }

    #[test]
    fn every_value_engraves_the_matching_symbol() {
        // The score is drawn without a music font, so a rest is a group named "acorde-rest" holding its shape.
        for item in values() {
            let drawing = svg(item.len, item.rest).unwrap();
            let class = if item.rest { "class=\"acorde-rest\"" } else { "acorde-notehead" };
            assert!(drawing.contains(class), "{}: {drawing}", item.name);
            if item.len == 1 && !item.rest { assert!(drawing.contains("acorde-flag") || drawing.contains("acorde-beam"), "{}: {drawing}", item.name); }
            else { assert!(!drawing.contains("acorde-flag") && !drawing.contains("acorde-beam"), "{}: {drawing}", item.name); }
            // Everything shorter than a whole note has a stem; a whole note and every rest has none.
            if !item.rest && item.len <= 4 { assert!(drawing.contains("acorde-stem"), "{}: {drawing}", item.name); }
            if item.rest || item.len == 8 { assert!(!drawing.contains("acorde-stem"), "{}: {drawing}", item.name); }
        }
    }

    /// The first filled block of a rest, as (top, bottom).
    fn rest_block(drawing: &str) -> (f32, f32) {
        let block = drawing.split("class=\"acorde-rest\"").nth(1).expect(drawing).split("<rect ").nth(1).expect(drawing);
        let number = |name: &str| -> f32 {
            block.split(name).nth(1).unwrap().split('"').next().unwrap().parse().unwrap()
        };
        let top = number(" y=\"");
        (top, top + number("height=\""))
    }

    #[test]
    fn rests_use_the_named_staff_lines() {
        let whole = svg(8, true).unwrap();
        let half = svg(4, true).unwrap();
        // Staff lines are drawn from the bottom line up.
        let lines: Vec<f32> = whole.split("class=\"acorde-staff-line\"").skip(1).filter_map(|part| part.split("y1=\"").nth(1)?.split('\"').next()?.parse().ok()).collect();
        assert_eq!(lines.len(), 5);
        // A whole rest hangs from the fourth line; a half rest sits on the middle line.
        assert!((rest_block(&whole).0 - lines[3]).abs() < 0.1, "{whole}");
        assert!((rest_block(&half).1 - lines[2]).abs() < 0.1, "{half}");
    }
}
