//! How the pages look: a colour and a sign for each subject, and the cards, banners and boxes drawn with them.

use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Galley, Rect, Response, Role, Sense, Stroke, StrokeKind,
    WidgetInfo, pos2, vec2,
};

/// A subject's colour, and the sign drawn in its circle.
#[derive(Clone, Copy)]
pub(crate) struct Look {
    pub colour: Color32,
    pub sign: &'static str,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// For subjects this program does not know yet, in turn.
const OTHERS: [Color32; 4] =
    [rgb(0x0d, 0x94, 0x88), rgb(0xc0, 0x26, 0xd3), rgb(0x65, 0xa3, 0x0d), rgb(0xea, 0x58, 0x0c)];

/// The look of the subject `id`, which is at `place` on the first page.
pub(crate) fn subject(id: &str, place: usize) -> Look {
    let (colour, sign) = match id {
        "math" => (rgb(0xea, 0x58, 0x0c), "123"),
        "music" => (rgb(0x7c, 0x3a, 0xed), NOTE),
        "science" => (rgb(0x05, 0x96, 0x69), FLASK),
        "geography" => (rgb(0x25, 0x63, 0xeb), GLOBE),
        "english" => (rgb(0xdb, 0x27, 0x77), "Aa"),
        "computing" => (rgb(0x08, 0x91, 0xb2), "</>"),
        _ => (OTHERS[place % OTHERS.len()], ""),
    };
    Look { colour, sign }
}

pub(crate) const GOOD: Color32 = rgb(0x16, 0xa3, 0x4a);
pub(crate) const NEARLY: Color32 = rgb(0xd9, 0x77, 0x06);

fn soft(ui: &egui::Ui) -> Color32 {
    ui.visuals().text_color().gamma_multiply(0.72)
}

fn line(ui: &egui::Ui) -> Color32 {
    ui.visuals().widgets.noninteractive.bg_stroke.color
}

/// Signs drawn as shapes rather than letters, since the app's font has no such symbols.
pub(crate) const NOTE: &str = "note";
pub(crate) const FLASK: &str = "flask";
pub(crate) const GLOBE: &str = "globe";
pub(crate) const TICK: &str = "tick";

/// A circle in `colour` with `sign` in it: one of the drawn signs above, or a few letters.
fn badge(painter: &egui::Painter, centre: egui::Pos2, radius: f32, colour: Color32, sign: &str) {
    painter.circle_filled(centre, radius, colour);
    let white = Color32::WHITE;
    let at = |x: f32, y: f32| centre + vec2(x, y) * radius;
    let thin = Stroke::new(radius * 0.09, white);
    match sign {
        NOTE => {
            let head = egui::Shape::ellipse_filled(at(-0.18, 0.32), vec2(0.24, 0.18) * radius, white);
            painter.add(head);
            let stem = Stroke::new(radius * 0.1, white);
            painter.line_segment([at(0.04, 0.3), at(0.04, -0.5)], stem);
            painter.line_segment([at(0.04, -0.5), at(0.36, -0.2)], stem);
        }
        FLASK => {
            let neck = Rect::from_min_max(at(-0.13, -0.55), at(0.13, -0.1));
            painter.rect_filled(neck, CornerRadius::same(1), white);
            let body = vec![at(-0.13, -0.12), at(0.13, -0.12), at(0.46, 0.48), at(-0.46, 0.48)];
            painter.add(egui::Shape::convex_polygon(body, white, Stroke::NONE));
            painter.line_segment([at(-0.22, -0.55), at(0.22, -0.55)], Stroke::new(radius * 0.1, white));
        }
        GLOBE => {
            painter.circle_stroke(centre, radius * 0.56, thin);
            painter.add(egui::Shape::ellipse_stroke(centre, vec2(0.24, 0.56) * radius, thin));
            painter.line_segment([at(-0.56, 0.0), at(0.56, 0.0)], thin);
            painter.line_segment([at(-0.47, -0.28), at(0.47, -0.28)], thin);
            painter.line_segment([at(-0.47, 0.28), at(0.47, 0.28)], thin);
        }
        TICK => {
            let stroke = Stroke::new(radius * 0.16, white);
            painter.line_segment([at(-0.36, 0.02), at(-0.1, 0.3)], stroke);
            painter.line_segment([at(-0.1, 0.3), at(0.4, -0.3)], stroke);
        }
        _ => {
            let size = match sign.chars().count() {
                0..=1 => radius * 1.05,
                2 => radius * 0.8,
                _ => radius * 0.62,
            };
            painter.text(centre, Align2::CENTER_CENTER, sign, FontId::proportional(size), white);
        }
    }
}

/// A card to press: a subject on the first page (`tall`, with a coloured band on top) or a lesson.
pub(crate) struct Card<'a> {
    pub colour: Color32,
    pub sign: &'a str,
    pub over: &'a str,
    pub title: &'a str,
    pub under: &'a str,
    pub foot: &'a str,
    /// How much of the bar at the bottom is filled; no bar when `None`.
    pub filled: Option<f32>,
    pub tall: bool,
}

const PAD: f32 = 16.0;
const GAP: f32 = 6.0;
const BADGE: f32 = 46.0;
const BAND: f32 = 78.0;
const BAR: f32 = 6.0;

impl Card<'_> {
    fn galleys(&self, ui: &egui::Ui, width: f32) -> Vec<Arc<Galley>> {
        let words = if self.tall { width - 2.0 * PAD } else { width - 3.0 * PAD - BADGE };
        let ink = ui.visuals().text_color();
        let parts = [
            (self.over, 14.0, self.colour.lerp_to_gamma(ink, 0.25)),
            (self.title, 22.0, ink),
            (self.under, 16.0, soft(ui)),
            (self.foot, 14.0, soft(ui)),
        ];
        parts
            .into_iter()
            .filter(|(text, ..)| !text.is_empty())
            .map(|(text, size, colour)| {
                ui.painter().layout(text.to_owned(), FontId::proportional(size), colour, words.max(40.0))
            })
            .collect()
    }

    fn words_height(&self, galleys: &[Arc<Galley>]) -> f32 {
        let text: f32 = galleys.iter().map(|g| g.size().y + GAP).sum();
        let bar = if self.filled.is_some() { BAR + GAP } else { 0.0 };
        text + bar - GAP
    }

    /// How tall the card needs to be at `width`.
    pub(crate) fn height(&self, ui: &egui::Ui, width: f32) -> f32 {
        let words = self.words_height(&self.galleys(ui, width));
        if self.tall { BAND + PAD + words + PAD } else { (PAD + words + PAD).max(PAD + BADGE + PAD) }
    }

    pub(crate) fn show(&self, ui: &mut egui::Ui, width: f32, height: f32) -> Response {
        let galleys = self.galleys(ui, width);
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        let enabled = ui.is_enabled();
        let label = [self.over, self.title, self.under, self.foot].into_iter().filter(|t| !t.is_empty());
        let label = label.collect::<Vec<_>>().join("\n");
        response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &label));
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let lit = ui.ctx().animate_bool(response.id, response.hovered() || response.has_focus());
        let painter = ui.painter();
        let radius = CornerRadius::same(16);
        painter.rect_filled(rect, radius, ui.visuals().window_fill);
        let mut at = if self.tall {
            let band = Rect::from_min_size(rect.min, vec2(width, BAND));
            let top = CornerRadius { nw: 16, ne: 16, sw: 0, se: 0 };
            painter.rect_filled(band, top, self.colour.gamma_multiply(0.24 + 0.1 * lit));
            badge(painter, pos2(band.left() + PAD + BADGE / 2.0, band.center().y), BADGE / 2.0, self.colour, self.sign);
            pos2(rect.left() + PAD, band.bottom() + PAD)
        } else {
            let centre = pos2(rect.left() + PAD + BADGE / 2.0, rect.top() + PAD + BADGE / 2.0);
            badge(painter, centre, BADGE / 2.0, self.colour, self.sign);
            pos2(rect.left() + 2.0 * PAD + BADGE, rect.top() + PAD)
        };
        let ink = ui.visuals().text_color();
        for galley in galleys {
            let tall = galley.size().y;
            painter.galley(at, galley, ink);
            at.y += tall + GAP;
        }
        if let Some(filled) = self.filled {
            let track = Rect::from_min_max(at, pos2((rect.right() - PAD).max(at.x + 1.0), at.y + BAR));
            painter.rect_filled(track, CornerRadius::same(3), line(ui));
            let done = Rect::from_min_size(track.min, vec2(track.width() * filled.clamp(0.0, 1.0), BAR));
            painter.rect_filled(done, CornerRadius::same(3), self.colour);
        }
        let stroke = Stroke::new(1.5 + lit, line(ui).lerp_to_gamma(self.colour, lit));
        painter.rect_stroke(rect, radius, stroke, StrokeKind::Inside);
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}

/// Lays `cards` out in as many columns of at least `least` points as fit, up to `most`, every card in a row as tall
/// as the tallest. Returns which was pressed.
pub(crate) fn grid(ui: &mut egui::Ui, cards: &[Card<'_>], least: f32, most: usize) -> Option<usize> {
    let gap = 14.0;
    let full = ui.available_width();
    let fit = ((full + gap) / (least + gap)).floor().max(1.0) as usize;
    let columns = fit.min(most).max(1);
    let width = (full - gap * (columns - 1) as f32) / columns as f32;
    let mut pressed = None;
    for (row, chunk) in cards.chunks(columns).enumerate() {
        let height = chunk.iter().map(|card| card.height(ui, width)).fold(0.0, f32::max);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (i, card) in chunk.iter().enumerate() {
                if card.show(ui, width, height).clicked() {
                    pressed = Some(row * columns + i);
                }
            }
        });
        ui.add_space(gap - ui.spacing().item_spacing.y);
    }
    pressed
}

/// A wide coloured band across the top of a subject's page.
pub(crate) fn banner(ui: &mut egui::Ui, look: Look, title: &str, summary: &str, foot: &str) {
    let width = ui.available_width();
    let small = width < 480.0;
    let badge_radius = if small { 26.0 } else { 36.0 };
    let words = width - 3.0 * PAD - 2.0 * badge_radius - PAD;
    let white = Color32::WHITE;
    let painter = ui.painter();
    let layout = |text: &str, size: f32, colour: Color32| {
        painter.layout(text.to_owned(), FontId::proportional(size), colour, words.max(60.0))
    };
    let title = layout(title, if small { 28.0 } else { 34.0 }, white);
    let summary = layout(summary, 18.0, white.gamma_multiply(0.9));
    let foot = layout(foot, 15.0, white.gamma_multiply(0.85));
    let text = title.size().y + summary.size().y + foot.size().y + 2.0 * GAP;
    let height = (text + 2.0 * PAD + 8.0).max(2.0 * badge_radius + 2.0 * PAD + 8.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(20), look.colour);
    let centre = pos2(rect.left() + 1.5 * PAD + badge_radius, rect.center().y);
    painter.circle_filled(centre, badge_radius + 3.0, white.gamma_multiply(0.25));
    badge(painter, centre, badge_radius, look.colour.lerp_to_gamma(Color32::BLACK, 0.2), look.sign);
    let mut at = pos2(centre.x + badge_radius + 1.5 * PAD, rect.center().y - text / 2.0);
    for galley in [title, summary, foot] {
        let tall = galley.size().y;
        painter.galley(at, galley, white);
        at.y += tall + GAP;
    }
}

/// A box round a worked example, a fact, a question or the end of a round, with a stripe of `colour` on its left.
pub(crate) fn panel(ui: &mut egui::Ui, colour: Color32, inside: impl FnOnce(&mut egui::Ui)) {
    let frame = egui::Frame::new()
        .fill(ui.visuals().window_fill)
        .stroke(Stroke::new(1.0, line(ui)))
        .corner_radius(14)
        .inner_margin(egui::Margin { left: 22, right: 16, top: 14, bottom: 14 });
    let shown = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        inside(ui);
    });
    let rect = shown.response.rect;
    let stripe = Rect::from_min_max(rect.min + vec2(1.0, 10.0), pos2(rect.left() + 6.0, rect.bottom() - 10.0));
    ui.painter().rect_filled(stripe, CornerRadius::same(3), colour);
}

/// A small coloured word over a box, such as "Worked example".
pub(crate) fn tag(ui: &mut egui::Ui, colour: Color32, words: &str) {
    let ink = colour.lerp_to_gamma(ui.visuals().text_color(), 0.2);
    ui.label(egui::RichText::new(words.to_uppercase()).size(13.0).color(ink).strong());
}

/// What the learner is told once they answer: in green when right, in amber when not, in words either way.
pub(crate) fn verdict(ui: &mut egui::Ui, right: bool, words: &str) {
    let colour = if right { GOOD } else { NEARLY };
    egui::Frame::new()
        .fill(colour.gamma_multiply(0.16))
        .stroke(Stroke::new(1.5, colour))
        .corner_radius(12)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(words).size(19.0).strong());
        });
}

/// How far through a round: a dot for each question, the ones done filled in.
pub(crate) fn dots(ui: &mut egui::Ui, colour: Color32, done: usize, of: usize) {
    let width = ui.available_width();
    let height = 10.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let gap = 6.0;
    let piece = ((width - gap * (of.saturating_sub(1)) as f32) / of.max(1) as f32).max(4.0);
    for i in 0..of {
        let left = rect.left() + i as f32 * (piece + gap);
        let bit = Rect::from_min_size(pos2(left, rect.top()), vec2(piece, height));
        let fill = if i < done { colour } else { line(ui) };
        ui.painter().rect_filled(bit, CornerRadius::same(5), fill);
    }
}

/// The name of the app, drawn as a small mark and words.
pub(crate) fn mark(ui: &mut egui::Ui, accent: Color32) -> Response {
    let size = vec2(30.0, 30.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(9), accent);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, "Z", FontId::proportional(20.0), Color32::WHITE);
    let words = egui::RichText::new("Zuujis Learn").size(20.0).strong();
    ui.add(egui::Label::new(words).sense(Sense::click())).on_hover_cursor(CursorIcon::PointingHand)
}
