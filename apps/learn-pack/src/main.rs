//! `learn-pack <subject folder> <out folder>` checks a subject's lessons and writes what is published.
//! `learn-pack --all <folder of subjects> <out folder>` does every subject in a folder and lists them.

use std::path::Path;

use anyhow::{bail, ensure};
use egui::FontId;
use learn_core::{
    content::Lesson,
    pack::{self, Packed},
    session::Session,
};

/// Every word a lesson can put on the screen, going through many rounds of its practice.
fn words(lesson: &Lesson) -> anyhow::Result<Vec<String>> {
    let mut words = vec![lesson.title.clone(), lesson.summary.clone(), lesson.stage.clone()];
    words.extend(lesson.source.iter().map(|s| s.title.clone()));
    words.extend(lesson.step.iter().flat_map(|s| [s.title.clone(), s.text.clone()]));
    for check in lesson.step.iter().filter_map(|s| s.check.as_ref()) {
        let question = learn_core::generate::one(check, 1);
        words.extend([question.prompt.clone(), question.why.clone()]);
        words.extend(question.ask.words());
    }
    for level in 0..lesson.practice.level.len().max(1) {
        words.extend(lesson.practice.level.get(level).map(|l| l.name.clone()));
        for seed in 0..50 {
            let mut session = Session::new(&lesson.practice, level, seed);
            ensure!(session.question().is_some(), "the practice asks nothing");
            while let Some(question) = session.question() {
                words.extend([question.prompt.clone(), question.why.clone()]);
                words.extend(question.ask.words());
                let right = question.ask.right();
                session.answer(right);
                session.onward();
            }
        }
    }
    Ok(words)
}

/// A character the app's fonts lack would show as an empty box.
fn drawable(subject: &Packed) -> anyhow::Result<()> {
    let ctx = egui::Context::default();
    // Fonts are only there once something has been run.
    ctx.run_ui(egui::RawInput::default(), |_| {}).textures_delta.clear();
    let font = FontId::proportional(18.0);
    let mut all = vec![("subject".to_owned(), vec![subject.index.title.clone(), subject.index.summary.clone()])];
    for (id, _, lesson) in &subject.lessons {
        all.push((id.clone(), words(lesson)?));
    }
    for (at, words) in all {
        for text in words {
            for c in text.chars().filter(|c| !c.is_control()) {
                ensure!(ctx.fonts_mut(|fonts| fonts.has_glyph(&font, c)), "{at}: {c:?} cannot be drawn, in {text:?}");
            }
        }
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["--all", from, out] => {
            for folder in std::fs::read_dir(from)? {
                let folder = folder?.path();
                if folder.is_dir() {
                    drawable(&pack::read(&folder)?)?;
                }
            }
            pack::all(Path::new(from), Path::new(out))
        }
        [from, out] => {
            let subject = pack::read(Path::new(from))?;
            drawable(&subject)?;
            subject.write(Path::new(out))?;
            println!("{}: {} lessons", subject.index.title, subject.lessons.len());
            Ok(())
        }
        _ => bail!("usage: learn-pack [--all] <from> <out>"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_fixture_can_be_packed_and_drawn() {
        for subject in ["math", "music", "science"] {
            let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures").join(subject);
            drawable(&pack::read(&folder).expect(subject)).expect(subject);
        }
    }
}
