//! What is on each page.

use eframe::egui::{self, Align, Button, Frame, Key, Layout, Modifiers, RichText, ScrollArea, text::LayoutJob};
use learn_core::{
    content::StepKind,
    figures, generate,
    generate::{Ask, Given},
    session::Score,
};

use crate::{Check, LearnApp, Page, Tab, answer, picture};

/// The widest the column of words gets, so lines stay easy to read.
const COLUMN: f32 = 560.0;
/// The tallest a question's picture is drawn, so its answers stay in sight below it.
const QUESTION_PICTURE: f32 = 190.0;

/// A wide button with a title and a line about it.
fn card(ui: &mut egui::Ui, over: &str, title: &str, under: &str) -> bool {
    let style = ui.style();
    let ink = style.visuals.text_color();
    let soft = ink.gamma_multiply(0.75);
    let body = egui::TextStyle::Body.resolve(style);
    let small = egui::TextStyle::Small.resolve(style);
    let mut job = LayoutJob::default();
    let format = |font: egui::FontId, color| egui::TextFormat { font_id: font, color, ..Default::default() };
    if !over.is_empty() {
        job.append(&format!("{over}\n"), 0.0, format(small.clone(), soft));
    }
    job.append(title, 0.0, format(egui::FontId::proportional(22.0), ink));
    job.append(&format!("\n{under}"), 0.0, format(body, soft));
    let button = Button::new(job).wrap().min_size(egui::vec2(ui.available_width(), 64.0));
    ui.with_layout(Layout::top_down(Align::LEFT), |ui| ui.add(button).clicked()).inner
}

fn wide(ui: &mut egui::Ui, text: &str) -> bool {
    ui.add(Button::new(text).wrap().min_size(egui::vec2(ui.available_width(), 48.0))).clicked()
}

/// A shaded box round a worked example, a fact or a check; plain when `shaded` is false.
fn boxed(ui: &mut egui::Ui, shaded: bool, inside: impl FnOnce(&mut egui::Ui)) {
    if !shaded {
        inside(ui);
        return;
    }
    let frame = Frame::new()
        .fill(ui.visuals().faint_bg_color)
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .corner_radius(10)
        .inner_margin(12);
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        inside(ui);
    });
}

fn waiting(ui: &mut egui::Ui, words: &str) {
    ui.horizontal(|ui| {
        ui.spinner();
        ui.label(words);
    });
}

/// Says what went wrong, and whether "Try again" was pressed.
fn failed(ui: &mut egui::Ui, words: &str, why: &str) -> bool {
    ui.label(words);
    ui.small(why);
    wide(ui, "Try again")
}

impl LearnApp {
    pub(crate) fn show(&mut self, ui: &mut egui::Ui) {
        self.receive();
        self.keys(ui);
        let to_top = std::mem::take(&mut self.to_top);
        egui::CentralPanel::default().show(ui, |ui| {
            let mut scroll = ScrollArea::vertical().auto_shrink(false);
            if to_top {
                scroll = scroll.vertical_scroll_offset(0.0);
            }
            scroll.show(ui, |ui| {
                let width = (ui.available_width() - 12.0).min(COLUMN);
                let margin = ((ui.available_width() - width) / 2.0).max(0.0);
                ui.horizontal_top(|ui| {
                    ui.add_space(margin);
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        match self.page {
                            Page::Home => self.home(ui),
                            Page::Subject(subject) => self.subject_page(ui, subject),
                            Page::Lesson { subject, lesson, tab } => self.lesson_page(ui, subject, lesson, tab),
                        }
                        ui.add_space(24.0);
                    });
                });
            });
        });
    }

    /// Enter moves on once a question is answered, and the number keys choose when there are choices.
    fn keys(&mut self, ui: &mut egui::Ui) {
        let Page::Lesson { tab: Tab::Practise, .. } = self.page else { return };
        let Some(session) = &mut self.session else { return };
        if session.given().is_some() {
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                self.onward();
            }
            return;
        }
        let choices = match session.question().map(|q| &q.ask) {
            Some(Ask::Choose { choices, .. }) => choices.len(),
            _ => 0,
        };
        let keys = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6];
        let pressed = keys.iter().take(choices).position(|key| ui.input(|i| i.key_pressed(*key)));
        if let Some(choice) = pressed {
            session.answer(Given::Choice(choice));
        }
    }

    fn home(&mut self, ui: &mut egui::Ui) {
        ui.heading("What do you want to learn?");
        ui.label("For any age. Start from the beginning, take as long as you like. No account needed.");
        let mut to = None;
        let mut again = false;
        for (i, shelf) in self.library.shelves().iter().enumerate() {
            let count = shelf.index.lesson.len();
            let lessons = if count == 1 { "lesson" } else { "lessons" };
            if card(ui, &format!("{count} {lessons}"), &shelf.index.title, &shelf.index.summary) {
                to = Some(Page::Subject(i));
            }
        }
        if !self.library.ready() {
            waiting(ui, "Getting the lessons…");
        } else if let Some(why) = self.library.trouble() {
            again = failed(ui, "The lessons could not all be downloaded. Check that you are online.", why);
        }
        if again {
            self.library.again();
        }
        if let Some(page) = to {
            self.go(page);
        }
    }

    fn subject_page(&mut self, ui: &mut egui::Ui, subject: usize) {
        let mut to = None;
        if ui.button("Back to all subjects").clicked() {
            to = Some(Page::Home);
        }
        let shown = self.subject(subject);
        ui.heading(&shown.index.title);
        ui.label(&shown.index.summary);
        for (i, lesson) in shown.index.lesson.iter().enumerate() {
            let best = self.best.get(&format!("{}/{}", shown.id, lesson.id));
            let under = match best {
                Some(Score { right, of }) => format!("{}\nYour best: {right} of {of}", lesson.summary),
                None => lesson.summary.clone(),
            };
            if card(ui, &lesson.stage, &lesson.title, &under) {
                to = Some(Page::Lesson { subject, lesson: i, tab: Tab::Learn });
            }
        }
        if let Some(page) = to {
            self.go(page);
        }
    }

    fn lesson_page(&mut self, ui: &mut egui::Ui, subject: usize, lesson: usize, tab: Tab) {
        let mut to = None;
        ui.horizontal_wrapped(|ui| {
            if ui.button(format!("Back to {}", self.subject(subject).index.title)).clicked() {
                to = Some(Page::Subject(subject));
            }
            for (label, other) in [("Learn", Tab::Learn), ("Practise", Tab::Practise)] {
                if ui.add(Button::new(label).selected(tab == other)).clicked() {
                    to = Some(Page::Lesson { subject, lesson, tab: other });
                }
            }
        });
        let shelf = self.subject(subject);
        let entry = &shelf.index.lesson[lesson];
        ui.heading(&entry.title);
        match tab {
            Tab::Learn => self.learn(ui, subject, lesson, &mut to),
            Tab::Practise => self.practise(ui, subject, lesson, &mut to),
        }
        if let Some(page) = to {
            self.go(page);
        }
    }

    fn learn(&mut self, ui: &mut egui::Ui, subject: usize, lesson: usize, to: &mut Option<Page>) {
        // Not through `self.lesson`, which would borrow the player and the pictures too.
        let Some(shown) = self.library.shelves()[subject].lessons.get(lesson) else { return };
        for (i, step) in shown.step.iter().enumerate() {
            ui.add_space(8.0);
            let over = match step.kind {
                StepKind::Explain => None,
                StepKind::Example => Some("Worked example"),
                StepKind::Fact => Some("Did you know?"),
            };
            boxed(ui, over.is_some(), |ui| {
                if let Some(over) = over {
                    ui.label(RichText::new(over).small().strong());
                }
                ui.label(RichText::new(&step.title).size(22.0).strong());
                ui.label(&step.text);
                // The catalog drew every figure once when it loaded, so this does not fail.
                if let Some(figure) = step.figure.as_deref().and_then(|spec| figures::figure(spec).ok()) {
                    picture::show(ui, &mut self.pictures, &figure.picture, &figure.label, 440.0);
                    if let Some(sound) = &figure.sound
                        && ui.button("Hear it").clicked()
                    {
                        self.player.play(sound);
                    }
                }
            });
            let Some(written) = &step.check else { continue };
            let check = self.checks.entry(i).or_insert_with(|| Check {
                question: generate::one(written, u32::try_from(i).unwrap_or_default() + 1),
                given: None,
                draft: answer::Draft::default(),
            });
            ui.add_space(6.0);
            boxed(ui, true, |ui| {
                ui.label(RichText::new("Try it").small().strong());
                let question = &check.question;
                ui.label(RichText::new(&question.prompt).size(20.0));
                if let Some(shown) = &question.figure {
                    picture::show(ui, &mut self.pictures, shown, "The picture for this question", QUESTION_PICTURE);
                }
                if let Some(sound) = &question.sound
                    && ui.button("Hear it").clicked()
                {
                    self.player.play(sound);
                }
                let given = answer::answers(ui, question, check.given.as_ref(), &mut check.draft, ("check", i));
                if let Some(given) = given
                    && question.ask.takes(&given)
                {
                    check.given = Some(given);
                    ui.ctx().request_repaint();
                }
                if let Some(given) = &check.given {
                    ui.label(RichText::new(answer::verdict(question, given)).strong());
                    if !question.ask.is_right(given) && ui.button("Try it again").clicked() {
                        check.given = None;
                        check.draft = answer::Draft::default();
                    }
                }
            });
        }
        ui.add_space(8.0);
        if wide(ui, "I am ready to practise") {
            *to = Some(Page::Lesson { subject, lesson, tab: Tab::Practise });
        }
        if shown.source.is_empty() {
            ui.small(format!("Answers are worked out by the program. Checked {}.", shown.checked));
        } else {
            ui.collapsing(format!("Where this comes from (checked {})", shown.checked), |ui| {
                for source in &shown.source {
                    ui.hyperlink_to(&source.title, &source.url);
                }
            });
        }
    }

    fn practise(&mut self, ui: &mut egui::Ui, subject: usize, lesson: usize, to: &mut Option<Page>) {
        if self.session.is_none() {
            self.start_round();
        }
        let Some(shown) = self.lesson(subject, lesson) else { return };
        let levels = &shown.practice.level;
        if levels.len() > 1 {
            let mut chosen = None;
            ui.horizontal_wrapped(|ui| {
                for (i, level) in levels.iter().enumerate() {
                    if ui.add(Button::new(&level.name).selected(i == self.level)).clicked() && i != self.level {
                        chosen = Some(i);
                    }
                }
            });
            if let Some(level) = chosen {
                self.level = level;
                self.player.stop();
                self.start_round();
            }
        }
        let Some(session) = &mut self.session else { return };
        let Some(question) = session.question() else {
            self.round_done(ui, subject, lesson, to);
            return;
        };
        ui.label(RichText::new(&question.prompt).size(22.0));
        if let Some(shown) = &question.figure {
            picture::show(ui, &mut self.pictures, shown, "The picture for this question", QUESTION_PICTURE);
        }
        let given = session.given();
        let answer = answer::answers(ui, question, given, &mut self.draft, "practise");
        if let Some(given) = given {
            ui.label(RichText::new(answer::verdict(question, given)).strong());
        }
        let answered = given.is_some();
        let (number, of) = session.place();
        let sound = question.sound.clone();
        let mut onward = false;
        ui.horizontal_wrapped(|ui| {
            if let Some(sound) = &sound
                && ui.button("Hear it").clicked()
            {
                self.player.play(sound);
            }
            if answered && ui.button(if number < of { "Next" } else { "Finish" }).clicked() {
                onward = true;
            }
            ui.label(format!("{number} of {of}"));
        });
        if let Some(given) = answer {
            session.answer(given);
            // Drawn again at once, with the verdict.
            ui.ctx().request_repaint();
        }
        if onward {
            self.onward();
            ui.ctx().request_repaint();
        }
    }

    fn round_done(&mut self, ui: &mut egui::Ui, subject: usize, lesson: usize, to: &mut Option<Page>) {
        let Some(session) = &self.session else { return };
        let score = session.score();
        if !self.kept {
            self.kept = true;
            let shelf = &self.library.shelves()[subject];
            let key = format!("{}/{}", shelf.id, shelf.index.lesson[lesson].id);
            let best = self.best.entry(key).or_insert(score);
            if score.beats(*best) {
                *best = score;
            }
        }
        ui.label(RichText::new("Round done").size(22.0).strong());
        ui.label(format!("You got {} of {} the first time.", score.right, score.of));
        if wide(ui, "Practise again") {
            self.start_round();
        }
        if let Some(next) = self.subject(subject).index.lesson.get(lesson + 1)
            && wide(ui, &format!("Next lesson: {}", next.title))
        {
            *to = Some(Page::Lesson { subject, lesson: lesson + 1, tab: Tab::Learn });
        }
    }
}
