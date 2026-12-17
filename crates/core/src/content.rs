//! What lessons are, and how downloaded ones are read. Lessons are not part of the program: each subject is published
//! on its own, and everything that arrives is treated as untrusted until it has been checked here.
//!
//! The program reads `subjects.toml` from the `subjects` repository, then each subject's repository as it is on its
//! `main` branch (`subject.toml` and `lessons/<id>.toml`, see `archive` and `pack`). `learn-pack` can also lay a subject
//! out as `<subject>/index.toml`, which lists its lessons with a checksum for each, and `<subject>/<lesson>.toml`.

use anyhow::{Context, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{figures, generate};

/// The newest kind of lesson this program can open (2 added worked examples, facts, checks inside steps, typed and
/// ordering questions, and the clock, fraction and number line figures). It goes up when a lesson needs something older programs lack;
/// an older program cannot read such a lesson and leaves it out.
pub const FORMAT: u16 = 2;
/// The largest file that will be read.
pub const MAX_BYTES: usize = 128 * 1024;
const MAX_SUBJECTS: usize = 64;
pub const MAX_LESSONS: usize = 200;

#[derive(Serialize, Deserialize)]
pub struct Subjects {
    pub subjects: Vec<String>,
}

/// A subject's `subject.toml`, as its authors write it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct About {
    pub title: String,
    pub summary: String,
    pub order: u16,
}

/// A subject as published. Fields added later are ignored by older programs.
#[derive(Serialize, Deserialize)]
pub struct Index {
    pub title: String,
    pub summary: String,
    pub order: u16,
    pub lesson: Vec<Entry>,
}

/// What is shown about a lesson before it is downloaded.
#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub order: u16,
    /// How far along the lesson is, in words for any age. Never an age.
    pub stage: String,
    /// See [`FORMAT`].
    pub format: u16,
    pub sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    pub title: String,
    pub summary: String,
    pub order: u16,
    /// See [`Entry::stage`].
    pub stage: String,
    /// The day its facts were last checked against its sources.
    pub checked: String,
    /// Where the facts come from. Needed unless the answers are computed.
    #[serde(default)]
    pub source: Vec<Source>,
    /// Shown before anything is asked.
    pub step: Vec<Step>,
    pub practice: Practice,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub title: String,
    pub url: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    #[serde(default)]
    pub kind: StepKind,
    pub title: String,
    pub text: String,
    /// See [`figures::figure`].
    pub figure: Option<String>,
    /// A question to try straight away, on the same page. It is not scored.
    pub check: Option<Written>,
}

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum StepKind {
    /// Teaching.
    #[default]
    Explain,
    /// A worked example, done one move at a time.
    Example,
    /// Something interesting that goes with it.
    Fact,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Practice {
    pub generator: generate::Kind,
    #[serde(default)]
    pub level: Vec<Level>,
    /// Written questions, for `generator = "written"`.
    #[serde(default)]
    pub question: Vec<Written>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    pub name: String,
    /// The largest number a sum or take-away uses.
    pub max: Option<u16>,
    /// The times tables asked.
    #[serde(default)]
    pub tables: Vec<u16>,
    /// Lowest and highest note, as steps of C major from C0 (middle C is 28).
    pub low: Option<i8>,
    pub high: Option<i8>,
    /// Whether rests (or, in a bar, eighths) are asked too.
    #[serde(default)]
    pub more: bool,
}

/// A question written in the lesson file.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Written {
    #[serde(default)]
    pub kind: Answering,
    pub prompt: String,
    /// The right answer, chosen or typed.
    #[serde(default)]
    pub answer: String,
    /// Wrong choices, for `kind = "choice"`.
    #[serde(default)]
    pub wrong: Vec<String>,
    /// Other ways of typing the answer that are right too, for `kind = "type"`.
    #[serde(default)]
    pub accept: Vec<String>,
    /// Things in their right order, shown shuffled, for `kind = "order"`.
    #[serde(default)]
    pub items: Vec<String>,
    /// See [`figures::figure`].
    pub figure: Option<String>,
    pub why: String,
}

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum Answering {
    /// Choose the answer from it and the wrong ones.
    #[default]
    Choice,
    /// Type the answer.
    Type,
    /// Put the items in order.
    Order,
}

/// An id is a file and address name, so nothing that could leave its folder.
pub fn plain_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

pub fn checksum(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn read<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> anyhow::Result<T> {
    ensure!(bytes.len() <= MAX_BYTES, "the file is too large");
    Ok(toml::from_str(std::str::from_utf8(bytes)?)?)
}

pub fn parse_subjects(bytes: &[u8]) -> anyhow::Result<Vec<String>> {
    let Subjects { subjects } = read(bytes)?;
    ensure!(subjects.len() <= MAX_SUBJECTS, "too many subjects");
    for (i, id) in subjects.iter().enumerate() {
        ensure!(plain_id(id) && !subjects[..i].contains(id), "subject name {id:?}");
    }
    Ok(subjects)
}

pub fn parse_index(bytes: &[u8]) -> anyhow::Result<Index> {
    let mut index: Index = read(bytes)?;
    ensure!(!index.lesson.is_empty() && index.lesson.len() <= MAX_LESSONS, "1 to {MAX_LESSONS} lessons");
    for (i, entry) in index.lesson.iter().enumerate() {
        ensure!(plain_id(&entry.id) && !index.lesson[..i].iter().any(|e| e.id == entry.id), "lesson id {:?}", entry.id);
        ensure!(entry.sha256.len() == 64 && entry.sha256.bytes().all(|b| b.is_ascii_hexdigit()), "checksum");
    }
    index.lesson.sort_by(|a, b| (a.order, &a.id).cmp(&(b.order, &b.id)));
    Ok(index)
}

/// Reads and checks a lesson's file.
pub fn parse_lesson(bytes: &[u8]) -> anyhow::Result<Lesson> {
    let lesson: Lesson = read(bytes)?;
    check(&lesson).context("the lesson is not complete")?;
    Ok(lesson)
}

fn check(lesson: &Lesson) -> anyhow::Result<()> {
    ensure!(!lesson.step.is_empty(), "teach before asking: no [[step]]");
    let date = lesson.checked.as_bytes();
    ensure!(date.len() == 10 && date[4] == b'-' && date[7] == b'-', "`checked` is not YYYY-MM-DD");
    for source in &lesson.source {
        ensure!(source.url.starts_with("https://"), "source is not https: {}", source.url);
    }
    for step in &lesson.step {
        if let Some(spec) = &step.figure {
            figures::figure(spec).with_context(|| format!("figure {spec:?}"))?;
        }
        if let Some(check) = &step.check {
            generate::check_written(check).with_context(|| format!("the check in {:?}", step.title))?;
        }
    }
    let practice = &lesson.practice;
    if !practice.generator.computed() {
        ensure!(!lesson.source.is_empty(), "written facts need a source");
    }
    generate::check(practice)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_that_could_leave_the_folder_are_refused() {
        for name in ["..", "a/b", "A", "", "a.toml"] {
            assert!(!plain_id(name), "{name:?}");
            assert!(parse_subjects(format!("subjects = [{name:?}]").as_bytes()).is_err());
        }
    }

    #[test]
    fn numbers_too_large_to_draw_are_refused_rather_than_crashing() {
        for spec in ["sum:65535+1", "take:1-65535", "array:65535x65535"] {
            assert!(figures::figure(spec).is_err(), "{spec}");
        }
    }
}
