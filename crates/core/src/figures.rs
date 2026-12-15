//! The pictures a lesson can ask for by name, such as `sum:3+4`, `note:2` or `planets`. A picture is either plain
//! shapes, which the screen draws itself, or music notation as SVG.

use anyhow::{Context, bail, ensure};

use crate::{
    generate::{Sound, Tone, value_name, value_sound},
    staff,
};

/// Red, green and blue.
pub type Colour = [u8; 3];

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Dot {
        x: f32,
        y: f32,
        radius: f32,
        colour: Colour,
    },
    Ellipse {
        x: f32,
        y: f32,
        across: f32,
        down: f32,
        colour: Colour,
        width: f32,
    },
    Line {
        from: (f32, f32),
        to: (f32, f32),
        colour: Colour,
        width: f32,
    },
    /// Words starting at `x`, centred on `y`.
    Text {
        x: f32,
        y: f32,
        text: String,
    },
}

/// Shapes on a sheet `width` by `height`, drawn on white.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    pub width: f32,
    pub height: f32,
    pub shapes: Vec<Shape>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Picture {
    Drawing(Drawing),
    /// Music notation as SVG, made here; never anyone's own text.
    Staff(String),
}

pub struct Figure {
    pub picture: Picture,
    /// What the picture shows, for someone who cannot see it.
    pub label: String,
    pub sound: Option<Sound>,
}

fn silent(drawing: Drawing, label: String) -> Figure {
    Figure { picture: Picture::Drawing(drawing), label, sound: None }
}

fn pair(text: &str, by: char) -> anyhow::Result<(u16, u16)> {
    let (a, b) = text.split_once(by).with_context(|| format!("expected two numbers around {by:?}"))?;
    Ok((a.parse()?, b.parse()?))
}

/// `treble:PITCH` (28 is middle C), `note:LEN` and `rest:LEN` (in eighths), `sum:A+B`, `take:A-B`, `array:AxB`,
/// `planets`.
pub fn figure(spec: &str) -> anyhow::Result<Figure> {
    let (kind, rest) = spec.split_once(':').unwrap_or((spec, ""));
    Ok(match kind {
        "treble" => {
            let pitch: i8 = rest.parse()?;
            ensure!((staff::LOWEST..=staff::HIGHEST).contains(&pitch), "pitch out of range");
            let label = format!("{}, {}", staff::letter(pitch), staff::place(pitch));
            let tones = vec![Tone { midi: Some(staff::midi(pitch)), beats: 2.0 }];
            let picture = Picture::Staff(staff::one_note(pitch));
            Figure { picture, label, sound: Some(Sound { bpm: 84, clicks: false, tones }) }
        }
        "note" | "rest" => {
            let len: u8 = rest.parse()?;
            ensure!([1, 2, 4, 8].contains(&len), "length must be 1, 2, 4 or 8");
            let is_rest = kind == "rest";
            let picture = Picture::Staff(staff::value(len, is_rest));
            Figure { picture, label: value_name(len, is_rest), sound: Some(value_sound(len, is_rest)) }
        }
        "sum" => {
            let (a, b) = pair(rest, '+')?;
            ensure!(a <= 30 && b <= 30 && a + b <= 30, "too many to draw");
            silent(sum(a, b), format!("{a} counters and {b} more"))
        }
        "take" => {
            let (a, b) = pair(rest, '-')?;
            ensure!(b <= a && a <= 30, "cannot draw that");
            silent(take_away(a, b), format!("{a} counters with {b} crossed out"))
        }
        "array" => {
            let (a, b) = pair(rest, 'x')?;
            ensure!(a <= 12 && b <= 12, "too many to draw");
            silent(array(a, b), format!("{a} rows of {b}"))
        }
        "planets" => silent(
            planets(),
            "The Sun, then Mercury, Venus, Earth, Mars, Jupiter, Saturn, Uranus and Neptune".to_owned(),
        ),
        _ => bail!("unknown figure"),
    })
}

/// Colours readable on white.
const FIRST: Colour = [0x0f, 0x76, 0x6e];
const SECOND: Colour = [0xb4, 0x53, 0x09];
const CROSSED: Colour = [0xc7, 0xc7, 0xc7];
const INK: Colour = [0x11, 0x11, 0x11];
const STEP: f32 = 30.0;

fn dot(x: f32, y: f32, colour: Colour) -> Shape {
    Shape::Dot { x, y, radius: 11.0, colour }
}

fn line(from: (f32, f32), to: (f32, f32)) -> Shape {
    Shape::Line { from, to, colour: INK, width: 3.0 }
}

/// Where counter `i` goes when they are set out in fives and tens.
fn spot(i: u16) -> (f32, f32) {
    let column = i % 10;
    let gap = if column >= 5 { 14.0 } else { 0.0 };
    (16.0 + f32::from(column) * STEP + gap, 16.0 + f32::from(i / 10) * STEP)
}

fn counters(total: u16, mark: impl Fn(u16, f32, f32) -> Vec<Shape>) -> Drawing {
    let shapes = (0..total)
        .flat_map(|i| {
            let (x, y) = spot(i);
            mark(i, x, y)
        })
        .collect();
    let height = f32::from(total.div_ceil(10).max(1)) * STEP + 2.0;
    Drawing { width: 316.0, height, shapes }
}

/// `a` counters of one colour, then `b` of another.
pub fn sum(a: u16, b: u16) -> Drawing {
    counters(a + b, |i, x, y| vec![dot(x, y, if i < a { FIRST } else { SECOND })])
}

/// `a` counters with the last `b` crossed out.
pub fn take_away(a: u16, b: u16) -> Drawing {
    counters(a, |i, x, y| {
        if i < a - b {
            return vec![dot(x, y, FIRST)];
        }
        let (left, right, top, bottom) = (x - 12.0, x + 12.0, y - 12.0, y + 12.0);
        vec![dot(x, y, CROSSED), line((left, top), (right, bottom)), line((right, top), (left, bottom))]
    })
}

/// `rows` rows of `columns` counters.
pub fn array(rows: u16, columns: u16) -> Drawing {
    let shapes = (0..rows)
        .flat_map(|row| (0..columns).map(move |column| (row, column)))
        .map(|(row, column)| {
            let colour = if row % 2 == 0 { FIRST } else { SECOND };
            dot(16.0 + f32::from(column) * STEP, 16.0 + f32::from(row) * STEP, colour)
        })
        .collect();
    Drawing { width: f32::from(columns) * STEP + 2.0, height: f32::from(rows) * STEP + 2.0, shapes }
}

/// The planets in order. The sizes are not to scale, and the lesson says so.
fn planets() -> Drawing {
    const PLANETS: [(&str, f32, Colour); 8] = [
        ("Mercury", 6.0, [0x8d, 0x8a, 0x86]),
        ("Venus", 9.0, [0xc9, 0x96, 0x3f]),
        ("Earth", 10.0, [0x25, 0x63, 0xeb]),
        ("Mars", 8.0, [0xb4, 0x44, 0x1f]),
        ("Jupiter", 26.0, [0xb0, 0x7d, 0x4f]),
        ("Saturn", 22.0, [0xc8, 0xa2, 0x4a]),
        ("Uranus", 16.0, [0x2f, 0x9f, 0xb0]),
        ("Neptune", 15.0, [0x36, 0x55, 0xb3]),
    ];
    let mut shapes = vec![
        Shape::Dot { x: 30.0, y: 22.0, radius: 20.0, colour: [0xf5, 0x9e, 0x0b] },
        Shape::Text { x: 60.0, y: 22.0, text: "The Sun".to_owned() },
    ];
    let mut y = 70.0;
    for (i, (name, radius, colour)) in PLANETS.into_iter().enumerate() {
        shapes.push(Shape::Dot { x: 30.0, y, radius, colour });
        if name == "Saturn" {
            shapes.push(Shape::Ellipse { x: 30.0, y, across: 29.0, down: 7.0, colour: [0x7c, 0x64, 0x25], width: 3.0 });
        }
        shapes.push(Shape::Text { x: 70.0, y, text: format!("{}. {name}", i + 1) });
        y += 46.0;
    }
    Drawing { width: 240.0, height: y - 14.0, shapes }
}
