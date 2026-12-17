//! Zuujis Learn's screens. The same app runs on a computer and in a web page: subjects, lessons that show and play a
//! thing before asking about it, and rounds of practice. Each subject is downloaded with all its lessons. Nothing needs an
//! account and nothing about the learner is sent: scores stay on the device.

mod answer;
mod library;
mod look;
mod picture;
mod screens;
mod sound;

use std::collections::BTreeMap;

use eframe::egui::{self, Color32, FontFamily::Proportional, FontId, TextStyle, Theme};
use learn_core::{
    content::Lesson,
    generate::{Given, Question},
    session::{Score, Session},
};
pub use library::Source;
use library::{Library, Shelf};

/// Where the best scores are kept, on this device only.
const BEST: &str = "best";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Learn,
    Practise,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Home,
    Subject(usize),
    Lesson { subject: usize, lesson: usize, tab: Tab },
}

pub struct LearnApp {
    library: Library,
    page: Page,
    /// An address asked for before the subjects had arrived.
    wanted: Option<String>,
    /// The round being practised, and whether its score has been kept.
    session: Option<Session>,
    /// What has been typed or tapped for the question being practised.
    draft: answer::Draft,
    /// The checks inside the steps of the lesson shown, by step, once one is looked at.
    checks: BTreeMap<usize, Check>,
    kept: bool,
    level: usize,
    /// The best round of each lesson, by `subject/lesson`.
    best: BTreeMap<String, Score>,
    player: sound::Player,
    pictures: picture::Pictures,
    /// Set when the page changes, so the new one starts at its top.
    to_top: bool,
}

/// A question inside a step, and how it was answered.
struct Check {
    question: Question,
    given: Option<Given>,
    draft: answer::Draft,
}

fn seed() -> u32 {
    let now = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).unwrap_or_default();
    now.subsec_nanos() ^ now.as_secs() as u32
}

/// Instrument Sans for words, in a bold cut for titles, with egui's own fonts behind it for anything it lacks.
fn fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let regular = egui::FontData::from_static(include_bytes!("../fonts/InstrumentSans-Regular.ttf"));
    let bold = egui::FontData::from_static(include_bytes!("../fonts/InstrumentSans-Bold.ttf"));
    fonts.font_data.insert("instrument".to_owned(), std::sync::Arc::new(regular));
    fonts.font_data.insert("instrument-bold".to_owned(), std::sync::Arc::new(bold));
    let behind = fonts.families.get(&Proportional).cloned().unwrap_or_default();
    let mut words = vec!["instrument".to_owned()];
    words.extend(behind.iter().cloned());
    let mut titles = vec!["instrument-bold".to_owned()];
    titles.extend(behind);
    fonts.families.insert(Proportional, words);
    fonts.families.insert(look::bold_family(), titles);
    ctx.set_fonts(fonts);
}

/// Larger words and buttons than usual, in the light and the dark theme.
fn style(ctx: &egui::Context) {
    fonts(ctx);
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Heading, FontId::new(28.0, look::bold_family())),
            (TextStyle::Body, FontId::new(18.0, Proportional)),
            (TextStyle::Button, FontId::new(18.0, Proportional)),
            (TextStyle::Small, FontId::new(14.0, Proportional)),
            (TextStyle::Monospace, FontId::monospace(16.0)),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(8.0, 10.0);
        style.spacing.button_padding = egui::vec2(14.0, 10.0);
        style.spacing.interact_size.y = 44.0;
    });
    let rgb = Color32::from_rgb;
    for (theme, page, card, ink, line, accent) in [
        (
            Theme::Light,
            rgb(0xf4, 0xf5, 0xfb),
            Color32::WHITE,
            rgb(0x15, 0x18, 0x2e),
            rgb(0xdf, 0xe2, 0xef),
            rgb(0x6d, 0x28, 0xd9),
        ),
        (
            Theme::Dark,
            rgb(0x0c, 0x0f, 0x1d),
            rgb(0x17, 0x1b, 0x30),
            rgb(0xf1, 0xf2, 0xfb),
            rgb(0x2a, 0x30, 0x52),
            rgb(0xa7, 0x8b, 0xfa),
        ),
    ] {
        ctx.style_mut_of(theme, |style| {
            let visuals = &mut style.visuals;
            visuals.panel_fill = page;
            visuals.window_fill = card;
            visuals.override_text_color = Some(ink);
            visuals.hyperlink_color = accent;
            visuals.selection.bg_fill = accent.gamma_multiply(0.35);
            visuals.selection.stroke.color = accent;
            for widget in [&mut visuals.widgets.inactive, &mut visuals.widgets.hovered, &mut visuals.widgets.active] {
                widget.weak_bg_fill = card;
                widget.bg_stroke = egui::Stroke::new(1.5, line);
            }
            visuals.widgets.hovered.bg_stroke.color = accent;
            visuals.widgets.active.bg_stroke.color = accent;
            visuals.widgets.noninteractive.bg_stroke.color = line;
        });
    }
}

impl LearnApp {
    /// The app with the published lessons.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::with_source(cc, Source::published())
    }

    pub fn with_source(cc: &eframe::CreationContext<'_>, source: Source) -> Self {
        style(&cc.egui_ctx);
        let library = Library::new(source, cc.egui_ctx.clone());
        let best = cc.storage.and_then(|storage| eframe::get_value(storage, BEST)).unwrap_or_default();
        Self {
            library,
            page: Page::Home,
            wanted: None,
            session: None,
            draft: answer::Draft::default(),
            checks: BTreeMap::new(),
            kept: false,
            level: 0,
            best,
            player: sound::Player::new(),
            pictures: picture::Pictures::default(),
            to_top: false,
        }
    }

    fn subject(&self, subject: usize) -> &Shelf {
        &self.library.shelves()[subject]
    }

    fn lesson(&self, subject: usize, lesson: usize) -> Option<&Lesson> {
        self.subject(subject).lessons.get(lesson)
    }

    /// Takes in whatever has been downloaded, and goes where an earlier address asked.
    fn receive(&mut self) {
        self.library.receive();
        if self.library.ready()
            && let Some(address) = self.wanted.take()
        {
            self.open(&address);
        }
    }

    fn go(&mut self, page: Page) {
        let same_lesson = matches!(
            (self.page, page),
            (Page::Lesson { subject: a, lesson: b, .. }, Page::Lesson { subject: c, lesson: d, .. }) if a == c && b == d
        );
        if !same_lesson {
            self.session = None;
            self.checks.clear();
            self.level = 0;
        }
        self.player.stop();
        self.page = page;
        self.to_top = true;
    }

    /// Moves on from an answered question.
    fn onward(&mut self) {
        if let Some(session) = &mut self.session {
            session.onward();
        }
        self.draft = answer::Draft::default();
        self.player.stop();
    }

    fn start_round(&mut self) {
        let Page::Lesson { subject, lesson, .. } = self.page else { return };
        let Some(shown) = self.lesson(subject, lesson) else { return };
        self.session = Some(Session::new(&shown.practice, self.level, seed()));
        self.draft = answer::Draft::default();
        self.kept = false;
        self.to_top = true;
    }

    /// Where the app is, as `""`, `"subject"` or `"subject/lesson"`, for a web page's address.
    pub fn address(&self) -> String {
        if let Some(wanted) = &self.wanted {
            return wanted.clone();
        }
        match self.page {
            Page::Home => String::new(),
            Page::Subject(s) => self.subject(s).id.clone(),
            Page::Lesson { subject, lesson, .. } => {
                let shelf = self.subject(subject);
                format!("{}/{}", shelf.id, shelf.index.lesson[lesson].id)
            }
        }
    }

    /// Goes to an [`address`](Self::address). One that names nothing goes to the nearest page that exists.
    pub fn open(&mut self, address: &str) {
        self.library.receive();
        if !self.library.ready() {
            self.wanted = Some(address.to_owned());
            return;
        }
        self.wanted = None;
        let mut parts = address.split('/');
        let shelves = self.library.shelves();
        let subject = parts.next().and_then(|id| shelves.iter().position(|s| s.id == id));
        let lesson =
            parts.next().zip(subject).and_then(|(id, s)| shelves[s].index.lesson.iter().position(|l| l.id == id));
        let page = match (subject, lesson) {
            (Some(subject), Some(lesson)) => Page::Lesson { subject, lesson, tab: Tab::Learn },
            (Some(subject), None) => Page::Subject(subject),
            _ => Page::Home,
        };
        if self.address() != address {
            self.go(page);
        }
    }
}

impl eframe::App for LearnApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, BEST, &self.best);
    }
}
