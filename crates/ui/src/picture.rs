//! Draws a lesson's pictures on white paper: simple shapes directly, music notation from its SVG.

use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Rect, Role, Sense, Shape as Paint, Stroke, StrokeKind, TextureHandle,
    TextureOptions, WidgetInfo, pos2, vec2,
};
use learn_core::figures::{Colour, Drawing, Picture, Shape};
use resvg::{tiny_skia, usvg};

/// The white margin round a picture.
const MARGIN: f32 = 10.0;
/// Pictures kept as textures before they are all dropped and made again as needed.
const KEPT: usize = 64;

/// Notation already drawn, by what it holds and how wide it was drawn.
#[derive(Default)]
pub(crate) struct Pictures {
    kept: HashMap<(u64, u32), TextureHandle>,
}

fn colour([r, g, b]: Colour) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// White paper for a picture `size` big, centred, and the place to draw on it.
fn paper(ui: &mut egui::Ui, size: egui::Vec2, label: &str) -> Rect {
    let width = ui.available_width();
    let (outer, response) = ui.allocate_exact_size(vec2(width, size.y + MARGIN * 2.0), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, label));
    let sheet = Rect::from_center_size(outer.center(), size + vec2(MARGIN, MARGIN) * 2.0);
    ui.painter().rect_filled(sheet, CornerRadius::same(10), Color32::WHITE);
    sheet.shrink(MARGIN)
}

/// How much to scale a picture so it fits the width there is and is no taller than `tallest`.
fn scale(ui: &egui::Ui, width: f32, height: f32, tallest: f32) -> f32 {
    ((ui.available_width() - MARGIN * 2.0) / width).min(tallest / height).clamp(0.1, 1.4)
}

fn draw(ui: &mut egui::Ui, drawing: &Drawing, label: &str, tallest: f32) {
    let k = scale(ui, drawing.width, drawing.height, tallest);
    let at = paper(ui, vec2(drawing.width, drawing.height) * k, label).min;
    let place = |x: f32, y: f32| pos2(at.x + x * k, at.y + y * k);
    let painter = ui.painter();
    for shape in &drawing.shapes {
        match shape {
            Shape::Dot { x, y, radius, colour: c } => {
                painter.circle_filled(place(*x, *y), radius * k, colour(*c));
            }
            Shape::Ellipse { x, y, across, down, colour: c, width } => {
                let stroke = Stroke::new(width * k, colour(*c));
                painter.add(Paint::ellipse_stroke(place(*x, *y), vec2(*across, *down) * k, stroke));
            }
            Shape::Line { from, to, colour: c, width } => {
                let stroke = Stroke::new(width * k, colour(*c));
                painter.line_segment([place(from.0, from.1), place(to.0, to.1)], stroke);
            }
            Shape::Rect { x, y, width, height, fill, colour: c, line } => {
                let rect = Rect::from_min_size(place(*x, *y), vec2(*width, *height) * k);
                if let Some(fill) = fill {
                    painter.rect_filled(rect, CornerRadius::ZERO, colour(*fill));
                }
                painter.rect_stroke(rect, CornerRadius::ZERO, Stroke::new(line * k, colour(*c)), StrokeKind::Middle);
            }
            Shape::Text { x, y, text, centred } => {
                let font = FontId::proportional(17.0 * k);
                let align = if *centred { Align2::CENTER_CENTER } else { Align2::LEFT_CENTER };
                painter.text(place(*x, *y), align, text, font, Color32::from_rgb(0x11, 0x11, 0x11));
            }
        }
    }
}

fn parse(svg: &str) -> Option<usvg::Tree> {
    usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default())
        .map_err(|e| log::warn!("notation: {e}"))
        .ok()
}

/// The notation as pixels, `width` pixels wide.
fn raster(tree: &usvg::Tree, width: u32) -> Option<egui::ColorImage> {
    let k = width as f32 / tree.size().width();
    let height = (tree.size().height() * k).ceil() as u32;
    let mut pixels = tiny_skia::Pixmap::new(width, height.max(1))?;
    resvg::render(tree, tiny_skia::Transform::from_scale(k, k), &mut pixels.as_mut());
    let size = [pixels.width() as usize, pixels.height() as usize];
    Some(egui::ColorImage::from_rgba_premultiplied(size, pixels.data()))
}

fn notation(ui: &mut egui::Ui, pictures: &mut Pictures, svg: &str, label: &str, tallest: f32) {
    let Some(tree) = parse(svg) else {
        ui.label(label);
        return;
    };
    let natural = vec2(tree.size().width(), tree.size().height());
    let size = natural * scale(ui, natural.x, natural.y, tallest);
    let at = paper(ui, size, label);
    let width = (size.x * ui.ctx().pixels_per_point()).round().clamp(1.0, 2048.0) as u32;
    let mut hasher = DefaultHasher::new();
    svg.hash(&mut hasher);
    let key = (hasher.finish(), width);
    if !pictures.kept.contains_key(&key) {
        let Some(image) = raster(&tree, width) else { return };
        if pictures.kept.len() >= KEPT {
            pictures.kept.clear();
        }
        let texture = ui.ctx().load_texture("notation", image, TextureOptions::LINEAR);
        pictures.kept.insert(key, texture);
    }
    if let Some(texture) = pictures.kept.get(&key) {
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ui.painter().image(texture.id(), at, whole, Color32::WHITE);
    }
}

pub(crate) fn show(ui: &mut egui::Ui, pictures: &mut Pictures, picture: &Picture, label: &str, tallest: f32) {
    match picture {
        Picture::Drawing(drawing) => draw(ui, drawing, label, tallest),
        Picture::Staff(svg) => notation(ui, pictures, svg, label, tallest),
    }
}

#[cfg(test)]
mod tests {
    use learn_core::figures;

    use super::*;

    #[test]
    fn notation_turns_into_ink_with_the_asked_note_in_colour() {
        let Picture::Staff(svg) = figures::figure("note:4").expect("figure").picture else { panic!("not notation") };
        let svg = learn_core::staff::colour_note(&svg, 0);
        let image = raster(&parse(&svg).expect("svg"), 600).expect("pixels");
        assert_eq!(image.width(), 600);
        let black = image.pixels().iter().filter(|p| p.a() == 255 && p.r() < 40 && p.g() < 40).count();
        let orange = image.pixels().iter().filter(|p| p.a() == 255 && p.r() > 150 && p.b() < 40).count();
        assert!(black > 500, "staff and clef: {black}");
        assert!(orange > 50, "the note: {orange}");
    }
}
