//! Goes through the app as a person would, without a window. Nothing is played.

use eframe::egui::{FontId, Key, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use learn_core::session::Session;
use learn_ui::LearnApp;

fn app() -> Harness<'static, LearnApp> {
    Harness::builder().with_size(vec2(560.0, 640.0)).build_eframe(|cc| LearnApp::new(cc))
}

fn click(app: &mut Harness<'_, LearnApp>, label: &str) {
    // A button below the bottom of the window has to be scrolled to first.
    app.get_by_label_contains(label).scroll_to_me();
    app.run();
    app.get_by_label_contains(label).click();
    app.run();
}

#[test]
fn from_the_first_page_to_an_answer() {
    let mut app = app();
    assert_eq!(app.state().address(), "");
    click(&mut app, "Maths");
    assert_eq!(app.state().address(), "math");
    click(&mut app, "Adding");
    assert_eq!(app.state().address(), "math/adding");
    click(&mut app, "Practise");
    app.get_by_label("1 of 8");
    // The number keys answer and Enter moves on.
    app.key_press(Key::Num1);
    app.run();
    let yes = app.query_by_label_contains("Yes.").is_some();
    let no = app.query_by_label_contains("Not quite.").is_some();
    assert!(yes != no, "one verdict");
    app.get_by_label("Next").rect();
    app.key_press(Key::Enter);
    app.run();
    let of = if yes { 8 } else { 9 };
    app.get_by_label(&format!("2 of {of}"));
}

#[test]
fn every_lesson_opens_and_practises() {
    let mut app = app();
    let lessons = learn_core::content::Catalog::load().expect("lessons");
    for subject in &lessons.subjects {
        for lesson in &subject.lessons {
            let address = format!("{}/{}", subject.id, lesson.id);
            app.state_mut().open(&address);
            app.run();
            assert_eq!(app.state().address(), address);
            click(&mut app, "I am ready to practise");
            app.get_by_label("1 of 8");
        }
    }
}

#[test]
fn an_address_that_names_nothing_goes_to_the_nearest_page() {
    let mut app = app();
    for (asked, shown) in [("math/nothing", "math"), ("nothing", ""), ("music/treble-notes", "music/treble-notes")] {
        app.state_mut().open(asked);
        assert_eq!(app.state().address(), shown);
    }
}

/// A character the app's fonts lack would show as an empty box.
#[test]
fn every_word_of_every_lesson_can_be_drawn() {
    let app = app();
    let mut words = Vec::new();
    for subject in &learn_core::content::Catalog::load().expect("lessons").subjects {
        words.extend([subject.title.clone(), subject.summary.clone()]);
        for lesson in &subject.lessons {
            words.extend([lesson.title.clone(), lesson.summary.clone(), lesson.stage.clone()]);
            words.extend(lesson.source.iter().map(|s| s.title.clone()));
            words.extend(lesson.step.iter().flat_map(|s| [s.title.clone(), s.text.clone()]));
            for level in 0..lesson.practice.level.len().max(1) {
                words.extend(lesson.practice.level.get(level).map(|l| l.name.clone()));
                for seed in 0..50 {
                    let mut session = Session::new(&lesson.practice, level, seed);
                    while let Some(question) = session.question() {
                        words.extend([question.prompt.clone(), question.why.clone()]);
                        words.extend(question.choices.clone());
                        let right = question.answer;
                        session.answer(right);
                        session.onward();
                    }
                }
            }
            words.extend(
                lesson.practice.question.iter().flat_map(|q| {
                    [q.prompt.clone(), q.answer.clone(), q.why.clone()].into_iter().chain(q.wrong.clone())
                }),
            );
        }
    }
    let font = FontId::proportional(18.0);
    for text in words {
        for c in text.chars().filter(|c| !c.is_control()) {
            assert!(app.ctx.fonts_mut(|fonts| fonts.has_glyph(&font, c)), "{c:?} in {text:?}");
        }
    }
}
