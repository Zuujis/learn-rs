//! Every subject and lesson, read from `content/`. A subject is a folder with a `subject.toml`; each other file in it
//! is one lesson. [`Catalog::load`] refuses anything incomplete, so a bad lesson stops the tests and the start.

use anyhow::{Context, bail, ensure};
use serde::Deserialize;

use crate::{figures, generate};

mod files {
    include!(concat!(env!("OUT_DIR"), "/content.rs"));
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Subject {
    #[serde(skip)]
    pub id: &'static str,
    pub title: String,
    pub summary: String,
    pub order: u16,
    #[serde(skip)]
    pub lessons: Vec<Lesson>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    #[serde(skip)]
    pub id: &'static str,
    pub title: String,
    pub summary: String,
    pub order: u16,
    /// How far along the lesson is, in words for any age. Never an age.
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
    pub title: String,
    pub text: String,
    /// See [`figures::figure`].
    pub figure: Option<String>,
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Written {
    pub prompt: String,
    pub answer: String,
    pub wrong: Vec<String>,
    pub why: String,
}

pub struct Catalog {
    pub subjects: Vec<Subject>,
}

fn plain_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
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
    }
    let practice = &lesson.practice;
    if !practice.generator.computed() {
        ensure!(!lesson.source.is_empty(), "written facts need a source");
    }
    generate::check(practice)
}

impl Catalog {
    pub fn load() -> anyhow::Result<Self> {
        let mut subjects = Vec::new();
        for &(folder, name, text) in files::FILES {
            if name != "subject" {
                continue;
            }
            ensure!(plain_id(folder), "subject folder name {folder:?}");
            let mut subject: Subject = toml::from_str(text).with_context(|| format!("{folder}/subject.toml"))?;
            subject.id = folder;
            subjects.push(subject);
        }
        for &(folder, name, text) in files::FILES {
            if name == "subject" {
                continue;
            }
            let at = format!("content/{folder}/{name}.toml");
            let Some(subject) = subjects.iter_mut().find(|s| s.id == folder) else { bail!("{at}: no subject.toml") };
            ensure!(plain_id(name), "{at}: file name");
            let mut lesson: Lesson = toml::from_str(text).with_context(|| at.clone())?;
            lesson.id = name;
            check(&lesson).with_context(|| at.clone())?;
            subject.lessons.push(lesson);
        }
        subjects.sort_by_key(|s| (s.order, s.id));
        for subject in &mut subjects {
            ensure!(!subject.lessons.is_empty(), "subject {} has no lessons", subject.id);
            subject.lessons.sort_by_key(|l| (l.order, l.id));
        }
        Ok(Self { subjects })
    }

    pub fn subject(&self, id: &str) -> Option<&Subject> {
        self.subjects.iter().find(|s| s.id == id)
    }
}

impl Subject {
    pub fn lesson(&self, id: &str) -> Option<&Lesson> {
        self.lessons.iter().find(|l| l.id == id)
    }
}
