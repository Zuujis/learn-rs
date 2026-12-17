//! How the pages look: a colour and a sign for each subject, and the cards, banners and boxes drawn with them.

use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Galley, Pos2, Rect, Response, Role, Sense,
    Stroke, StrokeKind, WidgetInfo, epaint::Shadow, pos2, vec2,
};

/// A subject's colours, from the first to the second across its tiles, and the sign drawn on them.
#[derive(Clone, Copy)]
pub(crate) struct Look {
    pub colour: Color32,
    pub glow: Color32,
    pub sign: &'static str,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// For subjects this program does not know yet, in turn.
const OTHERS: [(Color32, Color32); 4] = [
    (rgb(0x0d, 0x94, 0x88), rgb(0x25, 0x63, 0xeb)),
    (rgb(0xc0, 0x26, 0xd3), rgb(0x7c, 0x3a, 0xed)),
    (rgb(0x65, 0xa3, 0x0d), rgb(0x0d, 0x94, 0x88)),
    (rgb(0xea, 0x58, 0x0c), rgb(0xdb, 0x27, 0x77)),
];

/// The look of the subject `id`, which is at `place` on the first page.
pub(crate) fn subject(id: &str, place: usize) -> Look {
    let ((colour, glow), sign) = match id {
        "math" => ((rgb(0xf9, 0x73, 0x16), rgb(0xe1, 0x1d, 0x48)), "123"),
        "music" => ((rgb(0x7c, 0x3a, 0xed), rgb(0xc0, 0x26, 0xd3)), NOTE),
        "science" => ((rgb(0x16, 0xa3, 0x4a), rgb(0x08, 0x91, 0xb2)), FLASK),
        "geography" => ((rgb(0x25, 0x63, 0xeb), rgb(0x06, 0xb6, 0xd4)), GLOBE),
        "english" => ((rgb(0xdb, 0x27, 0x77), rgb(0x93, 0x33, 0xea)), "Aa"),
        "computing" => ((rgb(0x08, 0x91, 0xb2), rgb(0x4f, 0x46, 0xe5)), "</>"),
        _ => (OTHERS[place % OTHERS.len()], ""),
    };
    Look { colour, glow, sign }
}

/// The colours of the app itself, on the first page and its mark.
pub(crate) const APP: Look = Look { colour: rgb(0x6d, 0x28, 0xd9), glow: rgb(0xdb, 0x27, 0x77), sign: "Z" };

/// The family of the bold cut of the app's font.
pub(crate) fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

/// Words in the bold cut at `size`.
pub(crate) fn heavy(text: impl Into<String>, size: f32) -> egui::RichText {
    egui::RichText::new(text).size(size).family(bold_family())
}

fn bold(size: f32) -> FontId {
    FontId::new(size, bold_family())
}

pub(crate) const GOOD: Color32 = rgb(0x16, 0xa3, 0x4a);
/// Where a finished lesson's colours run to from `GOOD`.
pub(crate) const GOOD_GLOW: Color32 = rgb(0x0d, 0x94, 0x88);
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

/// `sign` drawn in `ink` to fill a circle of `radius` round `centre`: one of the drawn signs above, or a few letters.
fn sign(painter: &egui::Painter, centre: Pos2, radius: f32, ink: Color32, sign: &str) {
    let at = |x: f32, y: f32| centre + vec2(x, y) * radius;
    let thin = Stroke::new(radius * 0.09, ink);
    match sign {
        NOTE => {
            let head = egui::Shape::ellipse_filled(at(-0.18, 0.32), vec2(0.24, 0.18) * radius, ink);
            painter.add(head);
            let stem = Stroke::new(radius * 0.1, ink);
            painter.line_segment([at(0.04, 0.3), at(0.04, -0.5)], stem);
            painter.line_segment([at(0.04, -0.5), at(0.36, -0.2)], stem);
        }
        FLASK => {
            let neck = Rect::from_min_max(at(-0.13, -0.55), at(0.13, -0.1));
            painter.rect_filled(neck, CornerRadius::same(1), ink);
            let body = vec![at(-0.13, -0.12), at(0.13, -0.12), at(0.46, 0.48), at(-0.46, 0.48)];
            painter.add(egui::Shape::convex_polygon(body, ink, Stroke::NONE));
            painter.line_segment([at(-0.22, -0.55), at(0.22, -0.55)], Stroke::new(radius * 0.1, ink));
        }
        GLOBE => {
            painter.circle_stroke(centre, radius * 0.56, thin);
            painter.add(egui::Shape::ellipse_stroke(centre, vec2(0.24, 0.56) * radius, thin));
            painter.line_segment([at(-0.56, 0.0), at(0.56, 0.0)], thin);
            painter.line_segment([at(-0.47, -0.28), at(0.47, -0.28)], thin);
            painter.line_segment([at(-0.47, 0.28), at(0.47, 0.28)], thin);
        }
        TICK => {
            let stroke = Stroke::new(radius * 0.16, ink);
            painter.line_segment([at(-0.36, 0.02), at(-0.1, 0.3)], stroke);
            painter.line_segment([at(-0.1, 0.3), at(0.4, -0.3)], stroke);
        }
        _ => {
            let size = match sign.chars().count() {
                0..=1 => radius * 1.1,
                2 => radius * 0.86,
                _ => radius * 0.66,
            };
            painter.text(centre, Align2::CENTER_CENTER, sign, bold(size), ink);
        }
    }
}

/// Fills `rect`, rounded by `radius`, with colour running from `from` at the top left to `to` at the bottom right.
pub(crate) fn sheen(painter: &egui::Painter, rect: Rect, radius: f32, from: Color32, to: Color32) {
    painter.rect_filled(rect, CornerRadius::same(radius as u8), from.lerp_to_gamma(to, 0.5));
    let inner = rect.shrink(0.7);
    let round = (radius - 0.7).max(0.0).min(inner.width() / 2.0).min(inner.height() / 2.0);
    let steps = (inner.width() / 3.0).ceil().max(2.0) as u32;
    let mut mesh = egui::Mesh::default();
    for i in 0..=steps {
        let x = inner.left() + inner.width() * i as f32 / steps as f32;
        let from_left = inner.left() + round - x;
        let from_right = x - (inner.right() - round);
        let into = from_left.max(from_right).max(0.0);
        let dip = round - (round * round - into * into).max(0.0).sqrt();
        let along = (x - inner.left()) / inner.width();
        for y in [inner.top() + dip, inner.bottom() - dip] {
            let down = (y - inner.top()) / inner.height();
            let mix = (along * 0.7 + down * 0.3).clamp(0.0, 1.0);
            mesh.colored_vertex(pos2(x, y), from.lerp_to_gamma(to, mix));
        }
        if i > 0 {
            let a = 2 * i - 2;
            mesh.add_triangle(a, a + 1, a + 2);
            mesh.add_triangle(a + 1, a + 3, a + 2);
        }
    }
    painter.add(mesh);
}

/// A soft shadow under `rect`, tinted with `colour`.
fn shade(painter: &egui::Painter, rect: Rect, radius: u8, colour: Color32, strength: f32) {
    let shadow = Shadow { offset: [0, 10], blur: 30, spread: 0, color: colour.gamma_multiply(strength) };
    painter.add(shadow.as_shape(rect, CornerRadius::same(radius)));
}

/// A rounded label of `words` in `ink` on `fill`, with its left at `at`; returns its width.
fn pill(painter: &egui::Painter, at: Pos2, words: &str, ink: Color32, fill: Color32) -> f32 {
    let galley = painter.layout_no_wrap(words.to_owned(), bold(14.0), ink);
    let size = vec2(galley.size().x + 24.0, PILL);
    let rect = Rect::from_min_size(at, size);
    painter.rect_filled(rect, CornerRadius::same(15), fill);
    let text = pos2(rect.left() + 12.0, rect.center().y - galley.size().y / 2.0);
    painter.galley(text, galley, ink);
    size.x
}

/// A ">" in a circle, to say a tile leads somewhere.
fn onward(painter: &egui::Painter, centre: Pos2, radius: f32, fill: Color32, ink: Color32) {
    painter.circle_filled(centre, radius, fill);
    let at = |x: f32, y: f32| centre + vec2(x, y) * radius;
    let stroke = Stroke::new(radius * 0.16, ink);
    painter.line_segment([at(-0.16, -0.34), at(0.2, 0.0)], stroke);
    painter.line_segment([at(0.2, 0.0), at(-0.16, 0.34)], stroke);
}

/// A card to press: a subject on the first page (`tall`, all in its colours) or a lesson.
pub(crate) struct Card<'a> {
    pub colour: Color32,
    pub glow: Color32,
    pub sign: &'a str,
    pub over: &'a str,
    pub title: &'a str,
    pub under: &'a str,
    pub foot: &'a str,
    /// How much of the bar at the bottom is filled; no bar when `None` or nothing is done.
    pub filled: Option<f32>,
    pub tall: bool,
}

const PAD: f32 = 20.0;
const GAP: f32 = 6.0;
const CHIP: f32 = 56.0;
const BADGE: f32 = 54.0;
const PILL: f32 = 30.0;
const ARROW: f32 = 34.0;

impl Card<'_> {
    fn words_width(&self, width: f32) -> f32 {
        let width = if self.tall { width - 2.0 * PAD } else { width - 3.0 * PAD - BADGE - ARROW };
        width.max(40.0)
    }

    fn galleys(&self, ui: &egui::Ui, width: f32) -> Vec<Arc<Galley>> {
        let words = self.words_width(width);
        let painter = ui.painter();
        let (ink, gentle) = if self.tall {
            (Color32::WHITE, Color32::WHITE.gamma_multiply(0.9))
        } else {
            (ui.visuals().text_color(), soft(ui))
        };
        let over = self.colour.lerp_to_gamma(ui.visuals().text_color(), 0.15);
        let parts = [
            (self.over.to_uppercase(), bold(13.0), over),
            (self.title.to_owned(), bold(if self.tall { 27.0 } else { 21.0 }), ink),
            (self.under.to_owned(), FontId::proportional(if self.tall { 17.0 } else { 16.0 }), gentle),
        ];
        parts
            .into_iter()
            .filter(|(text, ..)| !text.is_empty())
            .map(|(text, font, colour)| painter.layout(text, font, colour, words))
            .collect()
    }

    fn words_height(galleys: &[Arc<Galley>]) -> f32 {
        galleys.iter().map(|g| g.size().y + GAP).sum::<f32>() - GAP
    }

    /// How tall the card needs to be at `width`.
    pub(crate) fn height(&self, ui: &egui::Ui, width: f32) -> f32 {
        let words = Self::words_height(&self.galleys(ui, width));
        if self.tall {
            PAD + CHIP + 16.0 + words + 18.0 + PILL + PAD
        } else {
            let foot = if self.foot.is_empty() { 0.0 } else { 10.0 + PILL };
            (PAD + words + foot + PAD).max(PAD + BADGE + PAD)
        }
    }

    pub(crate) fn show(&self, ui: &mut egui::Ui, width: f32, height: f32) -> Response {
        let galleys = self.galleys(ui, width);
        let (space, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        let enabled = ui.is_enabled();
        let label = [self.over, self.title, self.under, self.foot].into_iter().filter(|t| !t.is_empty());
        let label = label.collect::<Vec<_>>().join("\n");
        response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &label));
        if !ui.is_rect_visible(space) {
            return response;
        }
        let lit = ui.ctx().animate_bool(response.id, response.hovered() || response.has_focus());
        if self.tall {
            self.paint_tall(ui, space, galleys, lit);
        } else {
            self.paint_row(ui, space, galleys, lit);
        }
        response.on_hover_cursor(CursorIcon::PointingHand)
    }

    fn paint_tall(&self, ui: &egui::Ui, space: Rect, galleys: Vec<Arc<Galley>>, lit: f32) {
        let rect = space.translate(vec2(0.0, -4.0 * lit));
        let painter = ui.painter();
        shade(painter, rect, 24, self.glow, 0.3 + 0.3 * lit);
        sheen(painter, rect, 24.0, self.colour, self.glow);
        let white = Color32::WHITE;
        let art = painter.with_clip_rect(rect);
        let big = pos2(rect.right() - 64.0, rect.top() + 62.0);
        art.circle_stroke(big, 70.0, Stroke::new(12.0, white.gamma_multiply(0.08)));
        sign(&art, big, 46.0, white.gamma_multiply(0.2), self.sign);
        let chip = pos2(rect.left() + PAD + CHIP / 2.0, rect.top() + PAD + CHIP / 2.0);
        painter.circle_filled(chip, CHIP / 2.0, white.gamma_multiply(0.22 + 0.08 * lit));
        sign(painter, chip, CHIP / 2.0, white, self.sign);
        let mut at = pos2(rect.left() + PAD, rect.top() + PAD + CHIP + 16.0);
        for galley in galleys {
            let tall = galley.size().y;
            painter.galley(at, galley, white);
            at.y += tall + GAP;
        }
        let foot = pos2(rect.left() + PAD, rect.bottom() - PAD - PILL);
        let used = pill(painter, foot, self.foot, white, Color32::from_black_alpha(45));
        if let Some(filled) = self.filled.filter(|f| *f > 0.0) {
            let left = foot.x + used + 12.0;
            let right = (left + 110.0).min(rect.right() - PAD - ARROW - 12.0);
            if right > left + 20.0 {
                let track = Rect::from_min_max(pos2(left, foot.y + 12.0), pos2(right, foot.y + 18.0));
                painter.rect_filled(track, CornerRadius::same(3), white.gamma_multiply(0.3));
                let done = Rect::from_min_size(track.min, vec2(track.width() * filled.min(1.0), track.height()));
                painter.rect_filled(done, CornerRadius::same(3), white);
            }
        }
        let arrow = pos2(rect.right() - PAD - ARROW / 2.0 + 3.0 * lit, foot.y + PILL / 2.0);
        onward(painter, arrow, ARROW / 2.0, white.gamma_multiply(0.85 + 0.15 * lit), self.colour);
    }

    fn paint_row(&self, ui: &egui::Ui, space: Rect, galleys: Vec<Arc<Galley>>, lit: f32) {
        let rect = space.translate(vec2(0.0, -2.0 * lit));
        let painter = ui.painter();
        let dark = ui.visuals().dark_mode;
        shade(painter, rect, 18, if dark { Color32::BLACK } else { self.colour }, 0.12 + 0.2 * lit);
        painter.rect_filled(rect, CornerRadius::same(18), ui.visuals().window_fill);
        let stroke = Stroke::new(1.0 + lit, line(ui).lerp_to_gamma(self.colour, lit));
        painter.rect_stroke(rect, CornerRadius::same(18), stroke, StrokeKind::Inside);
        let square = Rect::from_min_size(pos2(rect.left() + PAD, rect.top() + PAD), vec2(BADGE, BADGE));
        sheen(painter, square, 16.0, self.colour, self.glow);
        sign(painter, square.center(), BADGE / 2.0, Color32::WHITE, self.sign);
        let mut at = pos2(square.right() + PAD, rect.top() + PAD);
        let ink = ui.visuals().text_color();
        for galley in galleys {
            let tall = galley.size().y;
            painter.galley(at, galley, ink);
            at.y += tall + GAP;
        }
        if !self.foot.is_empty() {
            let good = GOOD.lerp_to_gamma(ink, if dark { 0.35 } else { 0.1 });
            pill(painter, pos2(at.x, at.y - GAP + 10.0), self.foot, good, GOOD.gamma_multiply(0.18));
        }
        let arrow = pos2(rect.right() - PAD - ARROW / 2.0 + 3.0 * lit, rect.center().y);
        let fill = line(ui).lerp_to_gamma(self.colour, lit);
        let mark = if lit > 0.5 { Color32::WHITE } else { ink };
        onward(painter, arrow, ARROW / 2.0, fill, mark);
    }
}

/// Lays `cards` out in as many columns of at least `least` points as fit, up to `most`, every card in a row as tall
/// as the tallest. Returns which was pressed.
pub(crate) fn grid(ui: &mut egui::Ui, cards: &[Card<'_>], least: f32, most: usize) -> Option<usize> {
    let gap = 18.0;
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

/// A big band in `look`'s colours across the top of a page: small words over a title, more words, and a label,
/// with `signs` floating on the right when there is room.
pub(crate) fn banner(
    ui: &mut egui::Ui,
    look: Look,
    over: &str,
    title: &str,
    summary: &str,
    foot: &str,
    signs: &[Look],
) {
    let width = ui.available_width();
    let small = width < 640.0;
    let inset = if small { 22.0 } else { 40.0 };
    let art = if small { 0.0 } else { (width * 0.34).min(340.0) };
    let words = (width - 2.0 * inset - art).max(80.0);
    let white = Color32::WHITE;
    let painter = ui.painter();
    let layout = |text: &str, font: FontId, colour: Color32| painter.layout(text.to_owned(), font, colour, words);
    let over = layout(&over.to_uppercase(), bold(14.0), white.gamma_multiply(0.85));
    let title = layout(title, bold(if small { 32.0 } else { 46.0 }), white);
    let summary = layout(summary, FontId::proportional(if small { 17.0 } else { 19.0 }), white.gamma_multiply(0.92));
    let text = over.size().y + 6.0 + title.size().y + 10.0 + summary.size().y + 20.0 + PILL;
    let height = (text + 2.0 * inset).max(if small { 0.0 } else { 250.0 });
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let painter = ui.painter();
    shade(painter, rect, 28, look.glow, 0.35);
    sheen(painter, rect, 28.0, look.colour, look.glow);
    let clip = painter.with_clip_rect(rect.shrink(2.0));
    let ring = pos2(rect.right() - art * 0.45, rect.center().y);
    clip.circle_stroke(ring, height * 0.42, Stroke::new(18.0, white.gamma_multiply(0.07)));
    clip.circle_stroke(ring, height * 0.22, Stroke::new(10.0, white.gamma_multiply(0.06)));
    if !small {
        if signs.is_empty() {
            clip.circle_filled(ring, 58.0, white.gamma_multiply(0.18));
            sign(&clip, ring, 58.0, white, look.sign);
        }
        // Where the floating signs sit, as parts of the art's width and the band's height, and their sizes.
        let spots = [
            (0.5, 0.5, 44.0),
            (0.16, 0.26, 30.0),
            (0.84, 0.22, 26.0),
            (0.12, 0.76, 26.0),
            (0.86, 0.74, 32.0),
            (0.5, 0.13, 22.0),
        ];
        let left = rect.right() - art - 10.0;
        for (shown, (x, y, radius)) in signs.iter().zip(spots.iter().cycle()) {
            let centre = pos2(left + art * x, rect.top() + height * y);
            clip.circle_filled(centre, radius + 4.0, white.gamma_multiply(0.25));
            sheen(&clip, Rect::from_center_size(centre, vec2(2.0, 2.0) * *radius), *radius, shown.colour, shown.glow);
            sign(&clip, centre, *radius, white, shown.sign);
        }
    }
    let mut at = pos2(rect.left() + inset, rect.center().y - text / 2.0);
    for (galley, after) in [(over, 6.0), (title, 10.0), (summary, 20.0)] {
        let tall = galley.size().y;
        painter.galley(at, galley, white);
        at.y += tall + after;
    }
    if !foot.is_empty() {
        pill(painter, at, foot, white, Color32::from_black_alpha(50));
    }
}

/// A lesson's title on a band in `look`'s colours, with small words over it.
pub(crate) fn header(ui: &mut egui::Ui, look: Look, over: &str, title: &str) {
    let width = ui.available_width();
    let small = width < 640.0;
    let inset = if small { 18.0 } else { 26.0 };
    let chip = if small { 0.0 } else { 30.0 };
    let words = (width - 2.0 * inset - 2.0 * chip - inset).max(80.0);
    let white = Color32::WHITE;
    let painter = ui.painter();
    let over = painter.layout(over.to_uppercase(), bold(13.0), white.gamma_multiply(0.88), words);
    let title = painter.layout(title.to_owned(), bold(if small { 28.0 } else { 34.0 }), white, words);
    let text = over.size().y + 4.0 + title.size().y;
    let height = text + 2.0 * (inset - 4.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let painter = ui.painter();
    shade(painter, rect, 22, look.glow, 0.25);
    sheen(painter, rect, 22.0, look.colour, look.glow);
    if !small {
        let clip = painter.with_clip_rect(rect.shrink(2.0));
        let centre = pos2(rect.right() - inset - chip, rect.center().y);
        clip.circle_stroke(centre, chip + 22.0, Stroke::new(12.0, white.gamma_multiply(0.08)));
        clip.circle_filled(centre, chip, white.gamma_multiply(0.22));
        sign(&clip, centre, chip, white, look.sign);
    }
    let mut at = pos2(rect.left() + inset, rect.center().y - text / 2.0);
    let tall = over.size().y;
    painter.galley(at, over, white);
    at.y += tall + 4.0;
    painter.galley(at, title, white);
}

/// A box round a worked example, a fact, a question or the end of a round, with a stripe of `colour` on its left.
pub(crate) fn panel(ui: &mut egui::Ui, colour: Color32, inside: impl FnOnce(&mut egui::Ui)) {
    let frame = egui::Frame::new()
        .fill(ui.visuals().window_fill)
        .stroke(Stroke::new(1.0, line(ui)))
        .corner_radius(18)
        .shadow(Shadow { offset: [0, 6], blur: 22, spread: 0, color: Color32::from_black_alpha(28) })
        .inner_margin(egui::Margin { left: 26, right: 20, top: 18, bottom: 18 });
    let shown = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        inside(ui);
    });
    let rect = shown.response.rect;
    let stripe = Rect::from_min_max(rect.min + vec2(1.0, 14.0), pos2(rect.left() + 7.0, rect.bottom() - 14.0));
    ui.painter().rect_filled(stripe, CornerRadius::same(3), colour);
}

/// A small coloured word over a box, such as "Worked example".
pub(crate) fn tag(ui: &mut egui::Ui, colour: Color32, words: &str) {
    let ink = colour.lerp_to_gamma(ui.visuals().text_color(), 0.2);
    ui.label(heavy(words.to_uppercase(), 13.0).color(ink));
}

/// What the learner is told once they answer: in green when right, in amber when not, in words either way.
pub(crate) fn verdict(ui: &mut egui::Ui, right: bool, words: &str) {
    let colour = if right { GOOD } else { NEARLY };
    egui::Frame::new()
        .fill(colour.gamma_multiply(0.16))
        .stroke(Stroke::new(1.5, colour))
        .corner_radius(14)
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(heavy(words, 19.0));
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
pub(crate) fn mark(ui: &mut egui::Ui) -> Response {
    let (rect, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
    sheen(ui.painter(), rect, 10.0, APP.colour, APP.glow);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, "Z", bold(21.0), Color32::WHITE);
    let words = heavy("Zuujis Learn", 21.0);
    ui.add(egui::Label::new(words).sense(Sense::click())).on_hover_cursor(CursorIcon::PointingHand)
}
