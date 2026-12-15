//! Makes a round of questions. One screen plays every subject, so a question is always the same shape: words,
//! maybe a picture and a sound, some choices and the right one.

mod math;
mod music;

pub(crate) use music::{value_name, value_sound};

use anyhow::ensure;
use serde::Deserialize;

use crate::{
    content::{Level, Practice},
    figures::Picture,
};

/// Questions in a round.
pub const ROUND: usize = 8;

#[derive(Clone, Copy, Deserialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// Questions typed into the lesson file.
    Written,
    Add,
    Subtract,
    Multiply,
    TrebleNotes,
    NoteValues,
    CountBar,
}

impl Kind {
    /// The program works the answer out, so no source is needed for each one.
    pub fn computed(self) -> bool {
        matches!(self, Self::Add | Self::Subtract | Self::Multiply)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tone {
    /// `None` is silence.
    pub midi: Option<u8>,
    pub beats: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sound {
    pub bpm: u16,
    /// Whether a click marks each beat.
    pub clicks: bool,
    pub tones: Vec<Tone>,
}

#[derive(Clone)]
pub struct Question {
    pub prompt: String,
    pub figure: Option<Picture>,
    pub choices: Vec<String>,
    /// Which choice is right.
    pub answer: usize,
    pub why: String,
    pub sound: Option<Sound>,
}

/// A small repeatable random source (xorshift): the same seed gives the same round.
pub(crate) struct Random(u32);

impl Random {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9) | 1)
    }

    pub fn below(&mut self, below: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as usize % below.max(1)
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.below(i + 1);
            items.swap(i, j);
        }
    }

    /// `count` items from the pool: every one comes up before one repeats, and never twice in a row.
    pub fn bag<T: Clone + PartialEq>(&mut self, pool: &[T], count: usize) -> Vec<T> {
        let mut out: Vec<T> = Vec::new();
        while out.len() < count && !pool.is_empty() {
            let mut bag = pool.to_vec();
            self.shuffle(&mut bag);
            if out.last() == bag.first() {
                bag.rotate_left(1);
            }
            out.extend(bag);
        }
        out.truncate(count);
        out
    }
}

/// Refuses a lesson whose practice could not be made or could be marked wrong.
pub fn check(practice: &Practice) -> anyhow::Result<()> {
    if practice.generator == Kind::Written {
        ensure!((4..=200).contains(&practice.question.len()), "write 4 to 200 questions");
        for q in &practice.question {
            ensure!(
                (1..=5).contains(&q.wrong.len()) && !q.why.is_empty(),
                "{}: needs 1 to 5 wrong choices and a reason",
                q.prompt
            );
            let mut all: Vec<&str> = q.wrong.iter().map(String::as_str).chain([q.answer.as_str()]).collect();
            all.sort_unstable();
            all.dedup();
            ensure!(all.len() == q.wrong.len() + 1, "{}: two choices are the same", q.prompt);
        }
        return Ok(());
    }
    ensure!(practice.question.is_empty(), "written questions need generator = \"written\"");
    ensure!(!practice.level.is_empty(), "no [[practice.level]]");
    for level in &practice.level {
        check_level(practice.generator, level)?;
    }
    Ok(())
}

fn check_level(kind: Kind, level: &Level) -> anyhow::Result<()> {
    match kind {
        Kind::Add | Kind::Subtract => {
            ensure!(level.max.is_some_and(|m| (5..=1000).contains(&m)), "{}: max must be 5 to 1000", level.name);
        }
        Kind::Multiply => {
            let fine = !level.tables.is_empty() && level.tables.iter().all(|t| (1..=12).contains(t));
            ensure!(fine, "{}: tables must be 1 to 12", level.name);
        }
        Kind::TrebleNotes => {
            let fine = matches!((level.low, level.high), (Some(low), Some(high))
                if music::LOWEST <= low && low < high && high <= music::HIGHEST);
            ensure!(fine, "{}: low and high must lie from middle C to high A", level.name);
        }
        Kind::NoteValues | Kind::CountBar | Kind::Written => {}
    }
    Ok(())
}

/// The questions of one round. `level` counts from 0; one past the end is the last.
pub fn round(practice: &Practice, level: usize, seed: u32) -> Vec<Question> {
    let mut random = Random::new(seed);
    let level = practice.level.get(level).or_else(|| practice.level.last());
    match (practice.generator, level) {
        (Kind::Written, _) => written(practice, &mut random),
        (Kind::Add | Kind::Subtract | Kind::Multiply, Some(level)) => {
            math::round(practice.generator, level, &mut random)
        }
        (Kind::TrebleNotes, Some(level)) => music::treble(level, &mut random),
        (Kind::NoteValues, Some(level)) => music::values(level, &mut random),
        (Kind::CountBar, Some(level)) => music::bars(level, &mut random),
        (_, None) => Vec::new(),
    }
}

fn written(practice: &Practice, random: &mut Random) -> Vec<Question> {
    let mut order: Vec<usize> = (0..practice.question.len()).collect();
    random.shuffle(&mut order);
    order.truncate(ROUND);
    order
        .into_iter()
        .map(|i| {
            let q = &practice.question[i];
            let mut choices: Vec<String> = q.wrong.clone();
            choices.push(q.answer.clone());
            random.shuffle(&mut choices);
            let answer = choices.iter().position(|c| *c == q.answer).unwrap_or_default();
            Question { prompt: q.prompt.clone(), figure: None, choices, answer, why: q.why.clone(), sound: None }
        })
        .collect()
}
