//! Turns a subject's folder, as its authors write it (`subject.toml` and `lessons/*.toml`), into the files that are
//! published. Anything the program would refuse is refused here first. The app reads a subject the same way.

use std::{fs, path::Path};

use anyhow::{Context, ensure};

use crate::{
    archive::Files,
    content::{self, About, Entry, FORMAT, Index, Lesson},
};

pub struct Packed {
    pub index: Index,
    /// Each lesson's id, file and reading.
    pub lessons: Vec<(String, Vec<u8>, Lesson)>,
}

/// A subject's folder, refusing anything the program would refuse.
pub fn read(folder: &Path) -> anyhow::Result<Packed> {
    build(files(folder)?, true)
}

/// The files in a subject's folder, as the authors wrote them.
pub fn files(folder: &Path) -> anyhow::Result<Files> {
    let about = fs::read(folder.join("subject.toml")).context("subject.toml")?;
    let mut lessons = Vec::new();
    for file in fs::read_dir(folder.join("lessons")).context("the lessons folder")? {
        let path = file?.path();
        if path.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        let at = path.display().to_string();
        let id = path.file_stem().and_then(|n| n.to_str()).context("UTF-8 name")?.to_owned();
        ensure!(content::plain_id(&id), "{at}: file name");
        lessons.push((id, fs::read(&path).with_context(|| at.clone())?));
    }
    Ok(Files { about, lessons })
}

/// Reads a subject. When `strict`, a lesson that cannot be read is an error; otherwise it is left out, which is
/// how an older app passes over a lesson made for a newer one. Either way a subject needs one lesson.
pub fn build(files: Files, strict: bool) -> anyhow::Result<Packed> {
    let about = std::str::from_utf8(&files.about).context("subject.toml")?;
    let about: About = toml::from_str(about).context("subject.toml")?;
    ensure!(files.lessons.len() <= content::MAX_LESSONS, "too many lessons");
    let mut lessons = Vec::new();
    for (id, bytes) in files.lessons {
        match content::parse_lesson(&bytes) {
            Ok(lesson) => lessons.push((id, bytes, lesson)),
            Err(e) if strict => return Err(e.context(format!("lessons/{id}.toml"))),
            Err(e) => log::warn!("lessons/{id}.toml is left out: {e:#}"),
        }
    }
    ensure!(!lessons.is_empty(), "none of its lessons could be read, so it may need a newer Zuujis Learn");
    lessons.sort_by(|a, b| (a.2.order, &a.0).cmp(&(b.2.order, &b.0)));
    let lesson = lessons
        .iter()
        .map(|(id, bytes, lesson)| Entry {
            id: id.clone(),
            title: lesson.title.clone(),
            summary: lesson.summary.clone(),
            order: lesson.order,
            stage: lesson.stage.clone(),
            format: FORMAT,
            sha256: content::checksum(bytes),
        })
        .collect();
    let index = Index { title: about.title, summary: about.summary, order: about.order, lesson };
    Ok(Packed { index, lessons })
}

impl Packed {
    /// Writes `index.toml` and the lessons into `out`.
    pub fn write(&self, out: &Path) -> anyhow::Result<()> {
        fs::create_dir_all(out)?;
        let index = toml::to_string(&self.index)?;
        content::parse_index(index.as_bytes()).context("the index")?;
        fs::write(out.join("index.toml"), index)?;
        for (id, bytes, _) in &self.lessons {
            fs::write(out.join(format!("{id}.toml")), bytes)?;
        }
        Ok(())
    }
}

/// Packs every subject folder inside `from` and names them in `out/subjects.toml`, as the published site is laid out.
pub fn all(from: &Path, out: &Path) -> anyhow::Result<()> {
    let mut subjects = Vec::new();
    for folder in fs::read_dir(from)? {
        let folder = folder?.path();
        if !folder.is_dir() {
            continue;
        }
        let id = folder.file_name().and_then(|n| n.to_str()).context("UTF-8 name")?.to_owned();
        read(&folder).with_context(|| id.clone())?.write(&out.join(&id))?;
        subjects.push(id);
    }
    subjects.sort();
    fs::write(out.join("subjects.toml"), toml::to_string(&content::Subjects { subjects })?)?;
    Ok(())
}
