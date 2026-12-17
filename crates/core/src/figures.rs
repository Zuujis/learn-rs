//! The pictures a lesson can ask for by name, such as `sum:3+4`, `note:2`, `clock:3:15` or `planets`. A picture is either plain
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
    /// A box from its top left corner, filled if `fill` is given.
    Rect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        fill: Option<Colour>,
        colour: Colour,
        line: f32,
    },
    /// Words starting at `x`, or centred on it, and centred on `y`.
    Text {
        x: f32,
        y: f32,
        text: String,
        centred: bool,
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
/// `clock:H:MM`, `fraction:N/D` (a bar in D parts with N shaded), `numberline:A..B` with an optional `@M` to mark M,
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
        "clock" => {
            let (hour, minute) = rest.split_once(':').context("expected H:MM")?;
            let (hour, minute): (u8, u8) = (hour.parse()?, minute.parse()?);
            ensure!((1..=12).contains(&hour) && minute < 60, "the hour is 1 to 12 and the minutes 0 to 59");
            silent(clock(hour, minute), format!("A clock showing {hour}:{minute:02}"))
        }
        "fraction" => {
            let (parts, of) = pair(rest, '/')?;
            ensure!((1..=12).contains(&of) && parts <= of, "1 to 12 parts, no more shaded than there are");
            silent(fraction(parts, of), format!("A bar cut into {of} equal parts with {parts} shaded"))
        }
        "numberline" => {
            let (span, mark) = rest.split_once('@').map_or((rest, None), |(s, m)| (s, Some(m)));
            let (from, to) = span.split_once("..").context("expected A..B")?;
            let (from, to): (i16, i16) = (from.parse()?, to.parse()?);
            ensure!(from < to && to - from <= 20 && from >= -1000 && to <= 1000, "1 to 20 steps, within ±1000");
            let mark: Option<i16> = mark.map(str::parse).transpose()?;
            ensure!(mark.is_none_or(|m| (from..=to).contains(&m)), "the mark is off the line");
            let label = match mark {
                Some(m) => format!("A number line from {from} to {to} with {m} marked"),
                None => format!("A number line from {from} to {to}"),
            };
            silent(number_line(from, to, mark), label)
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

fn words(x: f32, y: f32, text: String) -> Shape {
    Shape::Text { x, y, text, centred: true }
}

/// A clock face with its hour and minute hands.
fn clock(hour: u8, minute: u8) -> Drawing {
    const MIDDLE: f32 = 110.0;
    const RADIUS: f32 = 100.0;
    // Clockwise from twelve, `turn` of a whole turn, `length` from the middle.
    let at = |turn: f32, length: f32| {
        let angle = turn * std::f32::consts::TAU;
        (MIDDLE + angle.sin() * length, MIDDLE - angle.cos() * length)
    };
    let mut shapes = vec![
        Shape::Dot { x: MIDDLE, y: MIDDLE, radius: RADIUS, colour: [0xfa, 0xfa, 0xf5] },
        Shape::Ellipse { x: MIDDLE, y: MIDDLE, across: RADIUS, down: RADIUS, colour: INK, width: 4.0 },
    ];
    for tick in 0..60u8 {
        let long = tick % 5 == 0;
        let inner = if long { RADIUS - 12.0 } else { RADIUS - 6.0 };
        let turn = f32::from(tick) / 60.0;
        let width = if long { 3.0 } else { 1.5 };
        shapes.push(Shape::Line { from: at(turn, inner), to: at(turn, RADIUS - 2.0), colour: INK, width });
    }
    for number in 1..=12u8 {
        let (x, y) = at(f32::from(number) / 12.0, RADIUS - 28.0);
        shapes.push(words(x, y, number.to_string()));
    }
    let minutes = f32::from(minute) / 60.0;
    let hours = (f32::from(hour % 12) + minutes) / 12.0;
    shapes.push(Shape::Line { from: (MIDDLE, MIDDLE), to: at(hours, RADIUS * 0.5), colour: FIRST, width: 7.0 });
    shapes.push(Shape::Line { from: (MIDDLE, MIDDLE), to: at(minutes, RADIUS * 0.8), colour: SECOND, width: 4.0 });
    shapes.push(Shape::Dot { x: MIDDLE, y: MIDDLE, radius: 6.0, colour: INK });
    Drawing { width: MIDDLE * 2.0, height: MIDDLE * 2.0, shapes }
}

/// A bar in `of` equal parts, the first `parts` of them shaded.
fn fraction(parts: u16, of: u16) -> Drawing {
    const WIDTH: f32 = 300.0;
    let each = WIDTH / f32::from(of);
    let mut shapes: Vec<Shape> = (0..of)
        .map(|i| Shape::Rect {
            x: 4.0 + f32::from(i) * each,
            y: 4.0,
            width: each,
            height: 50.0,
            fill: (i < parts).then_some(FIRST),
            colour: INK,
            line: 2.5,
        })
        .collect();
    shapes.push(words(4.0 + WIDTH / 2.0, 76.0, format!("{parts} of {of} equal parts")));
    Drawing { width: WIDTH + 8.0, height: 92.0, shapes }
}

/// The whole numbers from `from` to `to` on a line, with `mark` ringed.
fn number_line(from: i16, to: i16, mark: Option<i16>) -> Drawing {
    const WIDTH: f32 = 340.0;
    const Y: f32 = 24.0;
    let step = WIDTH / f32::from(to - from);
    let x = |n: i16| 14.0 + f32::from(n - from) * step;
    let mut shapes = vec![Shape::Line { from: (x(from) - 8.0, Y), to: (x(to) + 8.0, Y), colour: INK, width: 3.0 }];
    if let Some(m) = mark {
        shapes.push(Shape::Dot { x: x(m), y: Y, radius: 9.0, colour: SECOND });
    }
    for n in from..=to {
        shapes.push(Shape::Line { from: (x(n), Y - 9.0), to: (x(n), Y + 9.0), colour: INK, width: 2.0 });
        // Every number when they fit; otherwise every other one, and both ends.
        if to - from <= 12 || (n - from) % 2 == 0 || n == to {
            shapes.push(words(x(n), Y + 26.0, n.to_string()));
        }
    }
    Drawing { width: WIDTH + 28.0, height: Y + 42.0, shapes }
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
        Shape::Text { x: 60.0, y: 22.0, text: "The Sun".to_owned(), centred: false },
    ];
    let mut y = 70.0;
    for (i, (name, radius, colour)) in PLANETS.into_iter().enumerate() {
        shapes.push(Shape::Dot { x: 30.0, y, radius, colour });
        if name == "Saturn" {
            shapes.push(Shape::Ellipse { x: 30.0, y, across: 29.0, down: 7.0, colour: [0x7c, 0x64, 0x25], width: 3.0 });
        }
        shapes.push(Shape::Text { x: 70.0, y, text: format!("{}. {name}", i + 1), centred: false });
        y += 46.0;
    }
    Drawing { width: 240.0, height: y - 14.0, shapes }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_figures_draw_and_strange_ones_are_refused() {
        for spec in
            ["clock:3:15", "clock:12:00", "fraction:3/4", "fraction:0/1", "numberline:0..10@7", "numberline:-5..5"]
        {
            assert!(figure(spec).is_ok(), "{spec}");
        }
        for spec in ["clock:13:00", "clock:0:30", "clock:3:60", "fraction:5/4", "fraction:1/0", "numberline:5..5"] {
            assert!(figure(spec).is_err(), "{spec}");
        }
        for spec in ["numberline:0..30", "numberline:0..10@11", "numberline:-2000..-1990", "clock:3"] {
            assert!(figure(spec).is_err(), "{spec}");
        }
    }

    #[test]
    fn the_hands_point_where_a_clock_would() {
        let Picture::Drawing(drawing) = figure("clock:3:00").expect("clock").picture else { panic!("not shapes") };
        let hands: Vec<(f32, f32)> = drawing
            .shapes
            .iter()
            .filter_map(|s| match s {
                Shape::Line { to, width, .. } if *width >= 4.0 => Some(*to),
                _ => None,
            })
            .collect();
        // The hour hand points right, at three; the minute hand straight up, at twelve.
        assert!(hands[0].0 > 150.0 && (hands[0].1 - 110.0).abs() < 0.5, "{hands:?}");
        assert!((hands[1].0 - 110.0).abs() < 0.5 && hands[1].1 < 40.0, "{hands:?}");
    }
}
