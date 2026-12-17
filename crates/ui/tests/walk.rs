//! Goes through the app as a person would, without a window. Nothing is played.

use eframe::egui::{Key, accesskit::Role, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use learn_ui::{LearnApp, Source};
use std::path::{Path, PathBuf};

/// The test subjects, as their authors write them.
fn fixtures() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures"))
}

fn from_source(source: Source) -> Harness<'static, LearnApp> {
    let build = Harness::builder().with_size(vec2(560.0, 640.0));
    build.build_eframe(move |cc| LearnApp::with_source(cc, source))
}

fn from(folder: PathBuf) -> Harness<'static, LearnApp> {
    from_source(Source::Folder(folder))
}

fn app() -> Harness<'static, LearnApp> {
    from(fixtures())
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
    click(&mut app, "Math");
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

/// Clicks the one thing labelled exactly `label`.
fn tap(app: &mut Harness<'_, LearnApp>, label: &str) {
    app.get_by_label(label).scroll_to_me();
    app.run();
    app.get_by_label(label).click();
    app.run();
}

#[test]
fn a_check_in_a_step_takes_a_typed_answer_and_can_be_tried_again() {
    let mut app = app();
    app.state_mut().open("math/adding");
    app.run();
    for (typed, verdict) in [("8", "Not quite. The answer is 7."), ("seven", "Yes. From 5")] {
        app.get_by_role(Role::TextInput).scroll_to_me();
        app.run();
        app.get_by_role(Role::TextInput).focus();
        app.run();
        app.get_by_role(Role::TextInput).type_text(typed);
        app.run();
        tap(&mut app, "Check");
        app.get_by_label_contains(verdict);
        if verdict.starts_with("Not") {
            click(&mut app, "Try it again");
        }
    }
    assert!(app.query_by_label("Try it again").is_none());
}

#[test]
fn things_are_put_in_order_by_tapping_them() {
    let mut app = app();
    app.state_mut().open("science/planets");
    app.run();
    for planet in ["Mercury", "Venus", "Mars"] {
        tap(&mut app, planet);
    }
    tap(&mut app, "Undo");
    for planet in ["Earth", "Mars"] {
        tap(&mut app, planet);
    }
    tap(&mut app, "Check");
    app.get_by_label_contains("Yes. Going outward");
    app.get_by_label("4. Mars");
}

#[test]
fn every_lesson_opens_and_practises() {
    let mut app = app();
    for subject in ["math", "music", "science"] {
        let packed = learn_core::pack::read(&fixtures().join(subject)).expect("the fixtures read");
        for lesson in packed.index.lesson {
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

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("folder");
    for entry in std::fs::read_dir(from).expect("folder") {
        let path = entry.expect("entry").path();
        let into = to.join(path.file_name().expect("name"));
        if path.is_dir() {
            copy(&path, &into);
        } else {
            std::fs::copy(&path, &into).expect("copy");
        }
    }
}

/// A copy of the fixtures with one file changed.
fn changed(name: &str, file: &str, change: impl FnOnce(String) -> String) -> PathBuf {
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    copy(&fixtures(), &out);
    let text = std::fs::read_to_string(out.join(file)).expect("file");
    std::fs::write(out.join(file), change(text)).expect("write");
    out
}

#[test]
fn a_lesson_this_app_cannot_read_is_left_out() {
    // As a lesson made for a newer app would be.
    let mut app =
        from(changed("newer", "math/lessons/adding.toml", |text| format!("needs_a_newer_app = true\n{text}")));
    app.state_mut().open("math/adding");
    app.run();
    assert_eq!(app.state().address(), "math");
    assert!(app.query_by_label_contains("Adding").is_none());
    click(&mut app, "Taking away");
    click(&mut app, "I am ready to practise");
    app.get_by_label("1 of 8");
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
