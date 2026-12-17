//! Makes a round of questions. One screen plays every subject, so a question is always the same shape: words,
//! maybe a picture and a sound, and a way to answer: choose one, type it, or put things in order.

mod math;
mod music;

pub(crate) use music::{value_name, value_sound};

use anyhow::ensure;
use serde::Deserialize;

use crate::{
    content::{Answering, Level, Practice, Written},
    figures::{self, Picture},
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
    pub ask: Ask,
    pub why: String,
    pub sound: Option<Sound>,
}

/// How a question is answered.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    /// One of `choices`; `answer` is the right one.
    Choose { choices: Vec<String>, answer: usize },
    /// Typed in. `accept` holds other ways of writing it that are right too.
    Type { answer: String, accept: Vec<String> },
    /// `items`, shown in this order, to be put in the order `right`.
    Order { items: Vec<String>, right: Vec<String> },
}

/// What the learner answered.
#[derive(Clone, Debug, PartialEq)]
pub enum Given {
    Choice(usize),
    Text(String),
    /// The places in `items`, in the order they were picked.
    Order(Vec<usize>),
}

/// Letters in one case, single spaces, no full stop at the end; numbers without the commas that group thousands.
fn plain(text: &str) -> String {
    let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
    let mut joined = words.join(" ");
    while joined.ends_with('.') && !joined.ends_with("..") {
        joined.pop();
    }
    let number: String = joined.chars().filter(|c| *c != ',' && *c != ' ').collect();
    if number_of(&number).is_some() { number } else { joined }
}

/// Only digits, a point and a sign: `f64` alone would also read words such as "infinity".
fn number_of(text: &str) -> Option<f64> {
    let digits = text.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+'));
    if digits { text.parse().ok() } else { None }
}

/// The same answer, written either way: `0.5` is `.5`, `Paris` is `paris`.
pub fn same(a: &str, b: &str) -> bool {
    let (a, b) = (plain(a), plain(b));
    match (number_of(&a), number_of(&b)) {
        (Some(x), Some(y)) => (x - y).abs() < 1e-9,
        _ => a == b,
    }
}

impl Ask {
    /// Whether `given` is an answer to this question at all, rather than a slip.
    pub fn takes(&self, given: &Given) -> bool {
        match (self, given) {
            (Self::Choose { choices, .. }, Given::Choice(i)) => *i < choices.len(),
            (Self::Type { .. }, Given::Text(text)) => !text.trim().is_empty() && text.len() <= 200,
            (Self::Order { items, .. }, Given::Order(picked)) => {
                let mut sorted = picked.clone();
                sorted.sort_unstable();
                sorted == (0..items.len()).collect::<Vec<_>>()
            }
            _ => false,
        }
    }

    pub fn is_right(&self, given: &Given) -> bool {
        match (self, given) {
            (Self::Choose { answer, .. }, Given::Choice(i)) => i == answer,
            (Self::Type { answer, accept }, Given::Text(text)) => {
                std::iter::once(answer).chain(accept).any(|right| same(right, text))
            }
            (Self::Order { items, right }, Given::Order(picked)) => {
                picked.len() == right.len() && picked.iter().zip(right).all(|(i, r)| items.get(*i) == Some(r))
            }
            _ => false,
        }
    }

    /// The right answer, as the learner would give it.
    pub fn right(&self) -> Given {
        match self {
            Self::Choose { answer, .. } => Given::Choice(*answer),
            Self::Type { answer, .. } => Given::Text(answer.clone()),
            Self::Order { items, right } => {
                let mut used = vec![false; items.len()];
                let mut picked = Vec::new();
                for want in right {
                    let at = (0..items.len()).find(|i| !used[*i] && items[*i] == *want).unwrap_or_default();
                    used[at] = true;
                    picked.push(at);
                }
                Given::Order(picked)
            }
        }
    }

    /// Every word it can show.
    pub fn words(&self) -> Vec<String> {
        match self {
            Self::Choose { choices, .. } => choices.clone(),
            Self::Type { answer, .. } => vec![answer.clone()],
            Self::Order { items, .. } => items.clone(),
        }
    }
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
            check_written(q)?;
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

/// Refuses a written question that could be shown wrongly or marked wrongly.
pub fn check_written(q: &Written) -> anyhow::Result<()> {
    let name = &q.prompt;
    ensure!(!q.prompt.is_empty() && !q.why.is_empty(), "{name}: needs a prompt and a reason");
    if let Some(spec) = &q.figure {
        figures::figure(spec).map_err(|e| anyhow::anyhow!("{name}: figure {spec:?}: {e}"))?;
    }
    match q.kind {
        Answering::Choice => {
            ensure!(!q.answer.is_empty(), "{name}: no answer");
            ensure!((1..=5).contains(&q.wrong.len()), "{name}: needs 1 to 5 wrong choices");
            ensure!(q.accept.is_empty() && q.items.is_empty(), "{name}: accept and items are for other kinds");
            let mut all: Vec<&str> = q.wrong.iter().map(String::as_str).chain([q.answer.as_str()]).collect();
            all.sort_unstable();
            all.dedup();
            ensure!(all.len() == q.wrong.len() + 1, "{name}: two choices are the same");
        }
        Answering::Type => {
            ensure!((1..=40).contains(&q.answer.chars().count()), "{name}: an answer of 1 to 40 letters");
            ensure!(q.wrong.is_empty() && q.items.is_empty(), "{name}: wrong and items are for other kinds");
            ensure!(q.accept.len() <= 10 && q.accept.iter().all(|a| !a.trim().is_empty()), "{name}: accept");
        }
        Answering::Order => {
            ensure!((2..=8).contains(&q.items.len()), "{name}: 2 to 8 items, in the right order");
            ensure!(q.answer.is_empty() && q.wrong.is_empty() && q.accept.is_empty(), "{name}: only items");
            ensure!(q.items.iter().all(|i| !i.is_empty()), "{name}: an empty item");
            ensure!(q.items.iter().any(|i| *i != q.items[0]), "{name}: the items are all the same");
        }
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
    order.into_iter().map(|i| ask(&practice.question[i], random)).collect()
}

/// A written question, its choices or items shuffled.
fn ask(q: &Written, random: &mut Random) -> Question {
    let ask = match q.kind {
        Answering::Choice => {
            let mut choices: Vec<String> = q.wrong.clone();
            choices.push(q.answer.clone());
            random.shuffle(&mut choices);
            let answer = choices.iter().position(|c| *c == q.answer).unwrap_or_default();
            Ask::Choose { choices, answer }
        }
        Answering::Type => Ask::Type { answer: q.answer.clone(), accept: q.accept.clone() },
        Answering::Order => {
            let mut items = q.items.clone();
            random.shuffle(&mut items);
            // Never shown already in order.
            while items == q.items {
                items.rotate_left(1);
            }
            Ask::Order { items, right: q.items.clone() }
        }
    };
    // The lesson was checked when it was read, so its figure draws.
    let figure = q.figure.as_deref().and_then(|spec| figures::figure(spec).ok());
    let (figure, sound) = figure.map_or((None, None), |f| (Some(f.picture), f.sound));
    Question { prompt: q.prompt.clone(), figure, ask, why: q.why.clone(), sound }
}

/// A written question asked on its own, such as a check inside a step. The same seed gives the same order.
pub fn one(q: &Written, seed: u32) -> Question {
    ask(q, &mut Random::new(seed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_answers_are_read_kindly() {
        for (a, b) in [("Paris", " paris. "), ("0.5", ".5"), ("1,000", "1000"), ("New  York", "new york")] {
            assert!(same(a, b), "{a} {b}");
        }
        for (a, b) in [("12", "21"), ("cat", "cats"), ("1.5", "15"), ("infinity", "inf")] {
            assert!(!same(a, b), "{a} {b}");
        }
    }

    #[test]
    fn an_order_is_right_only_in_its_order_even_with_repeats() {
        let ask = Ask::Order {
            items: vec!["b".into(), "a".into(), "b".into()],
            right: vec!["a".into(), "b".into(), "b".into()],
        };
        let right = ask.right();
        assert!(ask.takes(&right) && ask.is_right(&right));
        assert!(ask.is_right(&Given::Order(vec![1, 2, 0])));
        assert!(!ask.is_right(&Given::Order(vec![0, 1, 2])));
        assert!(!ask.takes(&Given::Order(vec![0, 0, 1])));
        assert!(!ask.takes(&Given::Text("a".into())));
    }
}
