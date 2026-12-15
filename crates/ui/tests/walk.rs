//! Goes through the app as a person would, without a window. Nothing is played.

use eframe::egui::{Key, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use learn_ui::{LearnApp, Source};
use std::{path::PathBuf, sync::OnceLock};

/// The fixtures, laid out as the published lessons are.
fn published() -> PathBuf {
    static OUT: OnceLock<PathBuf> = OnceLock::new();
    OUT.get_or_init(|| {
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("published-{}", std::process::id()));
        let fixtures = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures");
        learn_core::pack::all(fixtures.as_ref(), &out).expect("the fixtures pack");
        out
    })
    .clone()
}

fn from_source(source: Source) -> Harness<'static, LearnApp> {
    let build = Harness::builder().with_size(vec2(560.0, 640.0));
    build.build_eframe(move |cc| LearnApp::with_source(cc, source))
}

fn from(folder: PathBuf) -> Harness<'static, LearnApp> {
    from_source(Source::Folder(folder))
}

fn app() -> Harness<'static, LearnApp> {
    from(published())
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
    for subject in ["math", "music", "science"] {
        let index = std::fs::read(published().join(subject).join("index.toml")).expect("index");
        for lesson in learn_core::content::parse_index(&index).expect("index").lesson {
            let address = format!("{subject}/{}", lesson.id);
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

#[test]
fn with_nothing_to_download_it_says_so_and_offers_to_try_again() {
    let app = from(PathBuf::from("/nowhere"));
    app.get_by_label_contains("could not all be downloaded");
    app.get_by_label_contains("Try again");
}

/// A copy of the published fixtures with one file changed.
fn changed(name: &str, file: &str, change: impl FnOnce(String) -> String) -> PathBuf {
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    learn_core::pack::all(concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures").as_ref(), &out).expect("packs");
    let text = std::fs::read_to_string(out.join(file)).expect("file");
    std::fs::write(out.join(file), change(text)).expect("write");
    out
}

#[test]
fn a_lesson_that_is_not_the_one_listed_is_not_shown() {
    let mut app = from(changed("tampered", "math/adding.toml", |text| text + "\n# changed\n"));
    app.state_mut().open("math/adding");
    app.run();
    app.get_by_label_contains("This lesson could not be opened.");
    assert!(app.query_by_label_contains("I am ready to practise").is_none());
}

#[test]
fn a_lesson_newer_than_the_app_asks_for_an_update() {
    let mut app = from(changed("newer", "math/index.toml", |text| text.replace("format = 1", "format = 2")));
    app.state_mut().open("math/adding");
    app.run();
    app.get_by_label_contains("Please update the app");
}

/// Downloads the published lessons over the network: `cargo test -p learn-ui -- --ignored`.
#[test]
#[ignore = "needs the network"]
fn the_published_lessons_can_be_downloaded_and_opened() {
    let mut app = from_source(Source::published());
    app.state_mut().open("math/adding");
    for _ in 0..600 {
        app.step();
        if app.query_by_label_contains("I am ready to practise").is_some() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    panic!("the lesson did not arrive");
}
