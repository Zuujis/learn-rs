//! The ways to answer a question: buttons to choose from, a box to type in, or things to tap in order. Practice
//! and the checks inside a lesson's steps both use them.

use std::{fmt::Debug, hash::Hash};

use eframe::egui::{self, Button, Key, RichText, TextEdit};
use learn_core::generate::{Ask, Given, Question};

/// What has been typed or tapped so far, before it is checked.
#[derive(Default)]
pub(crate) struct Draft {
    text: String,
    order: Vec<usize>,
}

const TALL: f32 = 48.0;

/// Draws the ways to answer `question`, and returns an answer once one is given. `id` tells apart questions
/// shown on the same page.
pub(crate) fn answers(
    ui: &mut egui::Ui,
    question: &Question,
    given: Option<&Given>,
    draft: &mut Draft,
    id: impl Hash + Debug,
) -> Option<Given> {
    match &question.ask {
        Ask::Choose { choices, answer } => choose(ui, choices, *answer, given, id),
        Ask::Type { .. } => typed(ui, given, draft),
        Ask::Order { items, .. } => order(ui, items, given, draft),
    }
}

fn choose(
    ui: &mut egui::Ui,
    choices: &[String],
    answer: usize,
    given: Option<&Given>,
    id: impl Hash + Debug,
) -> Option<Given> {
    let chosen = match given {
        Some(Given::Choice(i)) => Some(*i),
        _ => None,
    };
    let mut out = None;
    // Short answers go four to a row, so the verdict under them stays in view in a small window.
    let short = choices.iter().all(|choice| choice.chars().count() <= 7);
    let columns: u8 = if short && ui.available_width() >= 440.0 { 4 } else { 2 };
    let gap = ui.spacing().item_spacing.x;
    let cell = (ui.available_width() - gap * f32::from(columns - 1)) / f32::from(columns);
    let grid = egui::Grid::new(("choices", id)).num_columns(columns.into()).min_col_width(cell).max_col_width(cell);
    grid.show(ui, |ui| {
        for (i, choice) in choices.iter().enumerate() {
            // Once answered, the right one and a wrong choice say so in words as well as in colour.
            let (text, colour) = match chosen {
                Some(_) if i == answer => (format!("{choice}  (right)"), Some(crate::look::GOOD)),
                Some(picked) if picked == i => (format!("{choice}  (wrong)"), Some(crate::look::NEARLY)),
                _ => (choice.clone(), None),
            };
            let mut button = Button::new(text).wrap().selected(chosen.is_some() && i == answer);
            if let Some(colour) = colour {
                button = button.fill(colour.gamma_multiply(0.3)).stroke(egui::Stroke::new(2.0, colour));
            }
            if ui.add_sized([cell, TALL], button).clicked() && chosen.is_none() {
                out = Some(Given::Choice(i));
            }
            if (i + 1) % usize::from(columns) == 0 {
                ui.end_row();
            }
        }
    });
    out
}

fn typed(ui: &mut egui::Ui, given: Option<&Given>, draft: &mut Draft) -> Option<Given> {
    if let Some(Given::Text(text)) = given {
        ui.label(RichText::new(format!("You wrote: {text}")).size(20.0));
        return None;
    }
    let mut out = None;
    ui.horizontal(|ui| {
        let width = (ui.available_width() - 110.0).max(120.0);
        let edit = TextEdit::singleline(&mut draft.text)
            .hint_text("Type your answer")
            .char_limit(200)
            .font(egui::FontId::proportional(22.0))
            .min_size(egui::vec2(width, TALL))
            .desired_width(width);
        let typing = ui.add(edit);
        let enter = typing.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let check = ui.add_sized([96.0, TALL], Button::new("Check")).clicked();
        if (check || enter) && !draft.text.trim().is_empty() {
            out = Some(Given::Text(draft.text.clone()));
        }
    });
    out
}

fn order(ui: &mut egui::Ui, items: &[String], given: Option<&Given>, draft: &mut Draft) -> Option<Given> {
    let picked = match given {
        Some(Given::Order(picked)) => picked.as_slice(),
        _ => draft.order.as_slice(),
    };
    if !picked.is_empty() {
        ui.label(if given.is_some() { "Your order:" } else { "So far:" });
        for (n, i) in picked.iter().enumerate() {
            let item = items.get(*i).map_or("", String::as_str);
            ui.label(RichText::new(format!("{}. {item}", n + 1)).size(20.0));
        }
    }
    if given.is_some() {
        return None;
    }
    ui.label(if picked.is_empty() { "Tap them in order, the first one first." } else { "Tap the next one." });
    let mut tapped = None;
    ui.horizontal_wrapped(|ui| {
        for (i, item) in items.iter().enumerate() {
            if !draft.order.contains(&i) && ui.add(Button::new(item).min_size(egui::vec2(0.0, TALL))).clicked() {
                tapped = Some(i);
            }
        }
    });
    if let Some(i) = tapped {
        draft.order.push(i);
    }
    let mut out = None;
    ui.horizontal(|ui| {
        if !draft.order.is_empty() && ui.add(Button::new("Undo").min_size(egui::vec2(96.0, TALL))).clicked() {
            draft.order.pop();
        }
        let done = draft.order.len() == items.len();
        if done && ui.add(Button::new("Check").min_size(egui::vec2(96.0, TALL))).clicked() {
            out = Some(Given::Order(draft.order.clone()));
        }
    });
    out
}

/// What to say once it is answered.
pub(crate) fn verdict(question: &Question, given: &Given) -> String {
    let why = &question.why;
    if question.ask.is_right(given) {
        return format!("Yes. {why}");
    }
    match &question.ask {
        Ask::Choose { .. } => format!("Not quite. {why}"),
        Ask::Type { answer, .. } => format!("Not quite. The answer is {answer}. {why}"),
        Ask::Order { right, .. } => format!("Not quite. The right order is {}. {why}", right.join(", ")),
    }
}
