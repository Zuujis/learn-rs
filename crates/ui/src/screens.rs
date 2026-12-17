//! What is on each page.

use eframe::egui::{self, Button, Color32, Frame, Key, Modifiers, RichText, ScrollArea};
use learn_core::{
    content::StepKind,
    figures, generate,
    generate::{Ask, Given},
    session::Score,
};

use crate::{Check, LearnApp, Page, Tab, answer, look, picture};

/// The widest the page gets, so lines stay easy to read on a big screen.
const PAGE: f32 = 1100.0;
/// From this width a lesson has its list of lessons beside it.
const RAIL_FROM: f32 = 980.0;
const RAIL: f32 = 250.0;
/// From this width a step's picture sits beside its words.
const BESIDE_FROM: f32 = 640.0;
/// The tallest a question's picture is drawn, so its answers stay in sight below it.
const QUESTION_PICTURE: f32 = 190.0;

fn wide(ui: &mut egui::Ui, text: &str) -> bool {
    ui.add(Button::new(text).wrap().min_size(egui::vec2(ui.available_width(), 48.0))).clicked()
}

/// The main thing to press on a page, filled with `colour`.
fn primary(ui: &mut egui::Ui, colour: Color32, text: &str) -> bool {
    let words = look::heavy(text, 19.0).color(Color32::WHITE);
    let button = Button::new(words).wrap().fill(colour).corner_radius(12);
    ui.add(button.min_size(egui::vec2(ui.available_width(), 52.0))).clicked()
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
        self.bar(ui);
        let to_top = std::mem::take(&mut self.to_top);
        egui::CentralPanel::default().show(ui, |ui| {
            let mut scroll = ScrollArea::vertical().auto_shrink(false);
            if to_top {
                scroll = scroll.vertical_scroll_offset(0.0);
            }
            scroll.show(ui, |ui| {
                let full = ui.available_width();
                let edge = if full < 700.0 { 6.0 } else { 24.0 };
                let width = (full - 2.0 * edge).min(PAGE);
                let margin = ((full - width) / 2.0).max(0.0);
                ui.add_space(8.0);
                ui.horizontal_top(|ui| {
                    ui.add_space(margin);
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        match self.page {
                            Page::Home => self.home(ui),
                            Page::Subject(subject) => self.subject_page(ui, subject),
                            Page::Lesson { subject, lesson, tab } => self.lesson_page(ui, subject, lesson, tab),
                        }
                        ui.add_space(32.0);
                    });
                });
            });
        });
    }

    /// The bar along the top: the name of the app, and the way back from where you are.
    fn bar(&mut self, ui: &mut egui::Ui) {
        let mut to = None;
        let frame = Frame::new().fill(ui.visuals().window_fill).inner_margin(egui::Margin::symmetric(16, 10));
        egui::Panel::top("bar").frame(frame).show(ui, |ui| {
            ui.horizontal(|ui| {
                if look::mark(ui).clicked() {
                    to = Some(Page::Home);
                }
                let subject = match self.page {
                    Page::Home => return,
                    Page::Subject(subject) | Page::Lesson { subject, .. } => subject,
                };
                ui.add_space(12.0);
                let back = |ui: &mut egui::Ui, text: &str| {
                    let shown = ui.add(Button::new(RichText::new(text).size(16.0)).frame(false));
                    shown.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                };
                if back(ui, "All subjects") {
                    to = Some(Page::Home);
                }
                ui.label(RichText::new("›").size(16.0).weak());
                let title = self.subject(subject).index.title.clone();
                if matches!(self.page, Page::Lesson { .. }) {
                    if back(ui, &title) {
                        to = Some(Page::Subject(subject));
                    }
                } else {
                    ui.label(look::heavy(title, 16.0));
                }
            });
        });
        if let Some(page) = to {
            self.go(page);
        }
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
        let mut to = None;
        let mut again = false;
        let shelves = self.library.shelves();
        let feet: Vec<(String, Option<f32>)> = shelves
            .iter()
            .map(|shelf| {
                let count = shelf.index.lesson.len();
                let done =
                    shelf.index.lesson.iter().filter(|l| self.best.contains_key(&format!("{}/{}", shelf.id, l.id)));
                let done = done.count();
                let lessons = if count == 1 { "lesson" } else { "lessons" };
                let foot = if done == 0 {
                    format!("{count} {lessons}")
                } else {
                    format!("{count} {lessons} · {done} practised")
                };
                let filled = (count > 0).then(|| done as f32 / count as f32);
                (foot, filled)
            })
            .collect();
        let looks: Vec<look::Look> = shelves.iter().enumerate().map(|(i, s)| look::subject(&s.id, i)).collect();
        let lessons: usize = shelves.iter().map(|shelf| shelf.index.lesson.len()).sum();
        let count = if shelves.is_empty() {
            "Free, no account needed".to_owned()
        } else {
            format!("{} subjects · {lessons} lessons · free, no account", shelves.len())
        };
        ui.add_space(6.0);
        look::banner(
            ui,
            look::APP,
            "Zuujis Learn",
            "What do you want to learn?",
            "For any age. Start from the beginning and take as long as you like.",
            &count,
            &looks,
        );
        ui.add_space(26.0);
        let cards: Vec<look::Card<'_>> = shelves
            .iter()
            .zip(&feet)
            .zip(&looks)
            .map(|((shelf, (foot, filled)), shown)| look::Card {
                colour: shown.colour,
                glow: shown.glow,
                sign: shown.sign,
                over: "",
                title: &shelf.index.title,
                under: &shelf.index.summary,
                foot,
                filled: *filled,
                tall: true,
            })
            .collect();
        if let Some(i) = look::grid(ui, &cards, 250.0, 3) {
            to = Some(Page::Subject(i));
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
        let shown = self.subject(subject);
        let colour = look::subject(&shown.id, subject);
        let count = shown.index.lesson.len();
        let lessons = if count == 1 { "lesson" } else { "lessons" };
        let foot = format!("{count} {lessons}");
        ui.add_space(6.0);
        look::banner(ui, colour, "Subject", &shown.index.title, &shown.index.summary, &foot, &[]);
        ui.add_space(26.0);
        let bests: Vec<Option<Score>> = shown
            .index
            .lesson
            .iter()
            .map(|lesson| self.best.get(&format!("{}/{}", shown.id, lesson.id)).copied())
            .collect();
        let signs: Vec<String> = bests
            .iter()
            .enumerate()
            .map(|(i, best)| if best.is_some() { look::TICK.to_owned() } else { (i + 1).to_string() })
            .collect();
        let feet: Vec<String> = bests
            .iter()
            .map(|best| best.map(|Score { right, of }| format!("Your best: {right} of {of}")).unwrap_or_default())
            .collect();
        let cards: Vec<look::Card<'_>> = shown
            .index
            .lesson
            .iter()
            .enumerate()
            .map(|(i, lesson)| look::Card {
                colour: if bests[i].is_some() { look::GOOD } else { colour.colour },
                glow: if bests[i].is_some() { look::GOOD_GLOW } else { colour.glow },
                sign: &signs[i],
                over: &lesson.stage,
                title: &lesson.title,
                under: &lesson.summary,
                foot: &feet[i],
                filled: None,
                tall: false,
            })
            .collect();
        let pressed = look::grid(ui, &cards, 330.0, 2);
        if let Some(lesson) = pressed {
            self.go(Page::Lesson { subject, lesson, tab: Tab::Learn });
        }
    }

    fn lesson_page(&mut self, ui: &mut egui::Ui, subject: usize, lesson: usize, tab: Tab) {
        let mut to = None;
        if ui.available_width() >= RAIL_FROM {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(RAIL);
                    self.rail(ui, subject, lesson, &mut to);
                });
                ui.add_space(28.0);
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    self.lesson_main(ui, subject, lesson, tab, &mut to);
                });
            });
        } else {
            self.lesson_main(ui, subject, lesson, tab, &mut to);
        }
        if let Some(page) = to {
            self.go(page);
        }
    }

    /// The subject's lessons down the side of a wide window, this one marked.
    fn rail(&self, ui: &mut egui::Ui, subject: usize, here: usize, to: &mut Option<Page>) {
        let shelf = self.subject(subject);
        let colour = look::subject(&shelf.id, subject).colour;
        look::tag(ui, colour, &shelf.index.title);
        ui.add_space(4.0);
        for (i, entry) in shelf.index.lesson.iter().enumerate() {
            let done = self.best.contains_key(&format!("{}/{}", shelf.id, entry.id));
            let mark = if done { "  (done)" } else { "" };
            let text = RichText::new(format!("{}. {}{mark}", i + 1, entry.title)).size(16.0);
            let mut button = Button::new(text).wrap().min_size(egui::vec2(RAIL, 40.0)).corner_radius(10);
            if i == here {
                button = button.fill(colour.gamma_multiply(0.25)).stroke(egui::Stroke::new(1.5, colour));
            } else {
                button = button.frame(false);
            }
            if ui.add(button).clicked() && i != here {
                *to = Some(Page::Lesson { subject, lesson: i, tab: Tab::Learn });
            }
        }
    }

    fn lesson_main(&mut self, ui: &mut egui::Ui, subject: usize, lesson: usize, tab: Tab, to: &mut Option<Page>) {
        let shelf = self.subject(subject);
        let shown = look::subject(&shelf.id, subject);
        let colour = shown.colour;
        let entry = &shelf.index.lesson[lesson];
        let over = format!("Lesson {} of {} · {}", lesson + 1, shelf.index.lesson.len(), entry.stage);
        look::header(ui, shown, &over, &entry.title);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for (label, other) in [("Learn", Tab::Learn), ("Practise", Tab::Practise)] {
                let chosen = tab == other;
                let mut words = RichText::new(label).size(18.0);
                if chosen {
                    words = look::heavy(label, 18.0).color(Color32::WHITE);
                }
                let mut button =
                    Button::new(words).selected(chosen).min_size(egui::vec2(120.0, 40.0)).corner_radius(20);
                if chosen {
                    button = button.fill(colour);
                }
                if ui.add(button).clicked() {
                    *to = Some(Page::Lesson { subject, lesson, tab: other });
                }
            }
        });
        ui.add_space(10.0);
        match tab {
            Tab::Learn => self.learn(ui, subject, lesson, colour, to),
            Tab::Practise => self.practise(ui, subject, lesson, colour, to),
        }
    }

    fn learn(&mut self, ui: &mut egui::Ui, subject: usize, lesson: usize, colour: Color32, to: &mut Option<Page>) {
        // Not through `self.lesson`, which would borrow the player and the pictures too.
        let Some(shown) = self.library.shelves()[subject].lessons.get(lesson) else { return };
        for (i, step) in shown.step.iter().enumerate() {
            let (over, stripe) = match step.kind {
                StepKind::Explain => (None, colour),
                StepKind::Example => (Some("Worked example"), colour),
                StepKind::Fact => (Some("Did you know?"), look::NEARLY),
            };
            // The catalog drew every figure once when it loaded, so this does not fail.
            let figure = step.figure.as_deref().and_then(|spec| figures::figure(spec).ok());
            look::panel(ui, stripe, |ui| {
                let words = |ui: &mut egui::Ui| {
                    if let Some(over) = over {
                        look::tag(ui, stripe, over);
                    }
                    ui.label(look::heavy(&step.title, 22.0));
                    ui.label(&step.text);
                };
                let Some(figure) = &figure else {
                    words(ui);
                    return;
                };
                let mut drawn = |ui: &mut egui::Ui| {
                    picture::show(ui, &mut self.pictures, &figure.picture, &figure.label, 440.0);
                    if let Some(sound) = &figure.sound
                        && ui.button("Hear it").clicked()
                    {
                        self.player.play(sound);
                    }
                };
                if ui.available_width() >= BESIDE_FROM {
                    ui.columns(2, |columns| {
                        words(&mut columns[0]);
                        drawn(&mut columns[1]);
                    });
                } else {
                    words(ui);
                    drawn(ui);
                }
            });
            ui.add_space(10.0);
            let Some(written) = &step.check else { continue };
            let check = self.checks.entry(i).or_insert_with(|| Check {
                question: generate::one(written, u32::try_from(i).unwrap_or_default() + 1),
                given: None,
                draft: answer::Draft::default(),
            });
            look::panel(ui, look::GOOD, |ui| {
                look::tag(ui, look::GOOD, "Try it");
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
                let given = answer::answers(ui, question, check.given.as_ref(), &mut check.draft);
                if let Some(given) = given
                    && question.ask.takes(&given)
                {
                    check.given = Some(given);
                    ui.ctx().request_repaint();
                }
                if let Some(given) = &check.given {
                    look::verdict(ui, question.ask.is_right(given), &answer::verdict(question, given));
                    if !question.ask.is_right(given) && ui.button("Try it again").clicked() {
                        check.given = None;
                        check.draft = answer::Draft::default();
                    }
                }
            });
            ui.add_space(10.0);
        }
        ui.add_space(6.0);
        if primary(ui, colour, "I am ready to practise") {
            *to = Some(Page::Lesson { subject, lesson, tab: Tab::Practise });
        }
        ui.add_space(6.0);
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

    fn practise(&mut self, ui: &mut egui::Ui, subject: usize, lesson: usize, colour: Color32, to: &mut Option<Page>) {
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
            self.round_done(ui, subject, lesson, colour, to);
            return;
        };
        let given = session.given();
        let (number, of) = session.place();
        ui.horizontal(|ui| {
            ui.label(look::heavy(format!("{number} of {of}"), 18.0));
            ui.add_space(8.0);
            let done = number - usize::from(given.is_none());
            look::dots(ui, colour, done, of);
        });
        ui.add_space(4.0);
        let mut answer = None;
        let sound = question.sound.clone();
        let mut onward = false;
        look::panel(ui, colour, |ui| {
            ui.label(look::heavy(&question.prompt, 23.0));
            if let Some(shown) = &question.figure {
                picture::show(ui, &mut self.pictures, shown, "The picture for this question", QUESTION_PICTURE);
            }
            answer = answer::answers(ui, question, given, &mut self.draft);
            if let Some(given) = given {
                look::verdict(ui, question.ask.is_right(given), &answer::verdict(question, given));
            }
            ui.horizontal_wrapped(|ui| {
                if let Some(sound) = &sound
                    && ui.add(Button::new("Hear it").min_size(egui::vec2(96.0, 40.0))).clicked()
                {
                    self.player.play(sound);
                }
                if given.is_some() {
                    let words = look::heavy(if number < of { "Next" } else { "Finish" }, 18.0).color(Color32::WHITE);
                    let next = Button::new(words).fill(colour).min_size(egui::vec2(120.0, 40.0)).corner_radius(10);
                    if ui.add(next).clicked() {
                        onward = true;
                    }
                }
            });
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

    fn round_done(&mut self, ui: &mut egui::Ui, subject: usize, lesson: usize, colour: Color32, to: &mut Option<Page>) {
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
        let next = self.subject(subject).index.lesson.get(lesson + 1).map(|next| next.title.clone());
        let mut again = false;
        look::panel(ui, look::GOOD, |ui| {
            look::tag(ui, look::GOOD, "Well done");
            ui.label(look::heavy("Round done", 30.0));
            ui.label(RichText::new(format!("You got {} of {} the first time.", score.right, score.of)).size(20.0));
            ui.add_space(6.0);
            look::dots(ui, look::GOOD, usize::from(score.right), usize::from(score.of));
            ui.add_space(10.0);
            if let Some(next) = &next
                && primary(ui, colour, &format!("Next lesson: {next}"))
            {
                *to = Some(Page::Lesson { subject, lesson: lesson + 1, tab: Tab::Learn });
            }
            again = wide(ui, "Practise again");
        });
        if again {
            self.start_round();
        }
    }
}
