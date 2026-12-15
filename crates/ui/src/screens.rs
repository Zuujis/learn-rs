//! What is on each page.

use eframe::egui::{self, Align, Button, Key, Layout, Modifiers, RichText, ScrollArea, text::LayoutJob};
use learn_core::{figures, session::Score};

use crate::{LearnApp, Load, Page, Tab, picture};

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

    /// Enter moves on once a question is answered, and the number keys choose.
    fn keys(&mut self, ui: &mut egui::Ui) {
        let Page::Lesson { tab: Tab::Practise, .. } = self.page else { return };
        let Some(session) = &mut self.session else { return };
        if session.chosen().is_some() {
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                session.onward();
                self.player.stop();
            }
            return;
        }
        let choices = session.question().map_or(0, |q| q.choices.len());
        let keys = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6];
        let pressed = keys.iter().take(choices).position(|key| ui.input(|i| i.key_pressed(*key)));
        if let Some(choice) = pressed {
            session.answer(choice);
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
        let (folder, id) = (shelf.id.clone(), entry.id.clone());
        ui.heading(&entry.title);
        match self.library.lesson(&folder, &id) {
            Some(Load::Ready(_)) => match tab {
                Tab::Learn => self.learn(ui, subject, lesson, &mut to),
                Tab::Practise => self.practise(ui, subject, lesson, &mut to),
            },
            Some(Load::Failed(why)) => {
                if failed(ui, "This lesson could not be opened.", why) {
                    self.library.forget_lesson(&folder, &id);
                    self.library.want_lesson(&folder, &id);
                }
            }
            _ => waiting(ui, "Getting this lesson…"),
        }
        if let Some(page) = to {
            self.go(page);
        }
    }

    fn learn(&mut self, ui: &mut egui::Ui, subject: usize, lesson: usize, to: &mut Option<Page>) {
        // Not through `self.lesson`, which would borrow the player and the pictures too.
        let shelf = &self.library.shelves()[subject];
        let Some(Load::Ready(shown)) = self.library.lesson(&shelf.id, &shelf.index.lesson[lesson].id) else { return };
        for step in &shown.step {
            ui.add_space(8.0);
            ui.label(RichText::new(&step.title).size(22.0).strong());
            ui.label(&step.text);
            // The catalog drew every figure once when it loaded, so this does not fail.
            let Some(figure) = step.figure.as_deref().and_then(|spec| figures::figure(spec).ok()) else { continue };
            picture::show(ui, &mut self.pictures, &figure.picture, &figure.label, 440.0);
            if let Some(sound) = &figure.sound
                && ui.button("Hear it").clicked()
            {
                self.player.play(sound);
            }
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
        let chosen = session.chosen();
        let mut answer = None;
        // Short answers go four to a row, so the verdict under them stays in view in a small window.
        let short = question.choices.iter().all(|choice| choice.chars().count() <= 7);
        let columns: u8 = if short && ui.available_width() >= 440.0 { 4 } else { 2 };
        let gap = ui.spacing().item_spacing.x;
        let cell = (ui.available_width() - gap * f32::from(columns - 1)) / f32::from(columns);
        let grid = egui::Grid::new("choices").num_columns(columns.into()).min_col_width(cell).max_col_width(cell);
        grid.show(ui, |ui| {
            for (i, choice) in question.choices.iter().enumerate() {
                // Once answered, the right one and a wrong choice say so in words, so colour is not needed.
                let text = match chosen {
                    Some(_) if i == question.answer => format!("{choice}  (right)"),
                    Some(picked) if picked == i => format!("{choice}  (wrong)"),
                    _ => choice.clone(),
                };
                let button = Button::new(text).wrap().selected(chosen.is_some() && i == question.answer);
                if ui.add_sized([cell, 48.0], button).clicked() {
                    answer = Some(i);
                }
                if (i + 1) % usize::from(columns) == 0 {
                    ui.end_row();
                }
            }
        });
        let verdict = chosen.map(|picked| {
            let word = if picked == question.answer { "Yes." } else { "Not quite." };
            format!("{word} {}", question.why)
        });
        if let Some(verdict) = &verdict {
            ui.label(RichText::new(verdict).strong());
        }
        let (number, of) = session.place();
        let sound = question.sound.clone();
        let mut onward = false;
        ui.horizontal_wrapped(|ui| {
            if let Some(sound) = &sound
                && ui.button("Hear it").clicked()
            {
                self.player.play(sound);
            }
            if chosen.is_some() && ui.button(if number < of { "Next" } else { "Finish" }).clicked() {
                onward = true;
            }
            ui.label(format!("{number} of {of}"));
        });
        if let Some(choice) = answer {
            session.answer(choice);
            // Drawn again at once, with the verdict.
            ui.ctx().request_repaint();
        }
        if onward {
            session.onward();
            self.player.stop();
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
