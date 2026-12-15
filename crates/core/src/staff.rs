//! Music notation, drawn as SVG by the acorde engraver.

use acorde_core::{Duration, Note, Pitch, Score, Step};
use acorde_render_svg::{SvgRenderOptions, render_svg};

/// Middle C and the A above the staff, as steps of C major from C0.
pub const LOWEST: i8 = 28;
pub const HIGHEST: i8 = 40;
/// B on the middle line, where rhythm examples sit.
const RHYTHM: i8 = 34;

const STEPS: [Step; 7] = [Step::C, Step::D, Step::E, Step::F, Step::G, Step::A, Step::B];
pub const LETTERS: [&str; 7] = ["C", "D", "E", "F", "G", "A", "B"];
const SEMITONES: [u8; 7] = [0, 2, 4, 5, 7, 9, 11];

fn step(pitch: i8) -> usize {
    pitch.rem_euclid(7) as usize
}

pub fn letter(pitch: i8) -> &'static str {
    LETTERS[step(pitch)]
}

pub fn midi(pitch: i8) -> u8 {
    (pitch.div_euclid(7) as u8 + 1) * 12 + SEMITONES[step(pitch)]
}

/// Where a note from middle C to high A sits on the treble staff, in words.
pub fn place(pitch: i8) -> &'static str {
    const PLACES: [&str; 13] = [
        "on the short ledger line below the staff",
        "just below the bottom line",
        "on the first line, the bottom one",
        "in the first space",
        "on the second line",
        "in the second space",
        "on the third line, the middle one",
        "in the third space",
        "on the fourth line",
        "in the fourth space",
        "on the fifth line, the top one",
        "just above the top line",
        "on the short ledger line above the staff",
    ];
    PLACES[(pitch.clamp(LOWEST, HIGHEST) - LOWEST) as usize]
}

fn note(pitch: i8, duration: Duration) -> Note {
    Note::new(Pitch::new(STEPS[step(pitch)].clone(), pitch.div_euclid(7)), duration)
}

fn duration(len: u8) -> Duration {
    match len {
        1 => Duration::Eighth,
        2 => Duration::Quarter,
        4 => Duration::Half,
        _ => Duration::Whole,
    }
}

fn length_or_rest(len: u8, rest: bool) -> Note {
    if rest { Note::rest(duration(len)) } else { note(RHYTHM, duration(len)) }
}

/// One bar on a treble staff. The fixed staff cannot fail to draw; an empty string would be caught by the tests.
fn draw(notes: Vec<Note>, width: f32) -> String {
    let mut score = Score::new("", 96, 4, 4, 0, 1);
    score.metadata.title = String::new();
    score.parts[0].staves[0].measures[0].voices[0] = notes;
    let options = SvgRenderOptions { width, measures_per_system: 1, staff_size: 13.0, interactive: true };
    render_svg(&score, &options).unwrap_or_default()
}

/// The colour of the note a question asks about.
const ASKED: &str = "#b45309";

/// The drawing with note or rest `index` of its bar in another colour. Every note and rest is in a group of its own.
pub fn colour_note(svg: &str, index: usize) -> String {
    let address = format!("data-note-addr=\"0:0:0:0:{index}\"");
    let Some(start) = svg.find(&address).and_then(|at| svg[..at].rfind("<g ")) else { return svg.to_owned() };
    // To the end of that group, past any groups inside it.
    let mut depth = 0;
    let mut end = svg.len();
    for (i, _) in svg[start..].match_indices('<') {
        let tag = &svg[start + i..];
        if tag.starts_with("</g>") {
            depth -= 1;
            if depth == 0 {
                end = start + i;
                break;
            }
        } else if tag.starts_with("<g ") || tag.starts_with("<g>") {
            depth += 1;
        }
    }
    let coloured = svg[start..end].replace("\"black\"", &format!("\"{ASKED}\""));
    format!("{}{coloured}{}", &svg[..start], &svg[end..])
}

/// A whole note at a pitch.
pub fn one_note(pitch: i8) -> String {
    draw(vec![note(pitch.clamp(LOWEST, HIGHEST), Duration::Whole)], 420.0)
}

/// One note or rest of a length in eighths.
pub fn value(len: u8, rest: bool) -> String {
    draw(vec![length_or_rest(len, rest)], 420.0)
}

pub fn bar(events: &[(u8, bool)]) -> String {
    draw(events.iter().map(|&(len, rest)| length_or_rest(len, rest)).collect(), 640.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The value of `name` on every element of the drawing that has the given class.
    fn drawn(svg: &str, class: &str, name: &str) -> Vec<f32> {
        let class = format!("class=\"{class}\"");
        let name = format!(" {name}=\"");
        svg.split('<')
            .filter(|element| element.contains(&class))
            .filter_map(|element| element.split_once(&name)?.1.split_once('"')?.0.parse().ok())
            .collect()
    }

    /// The picture itself must teach the right thing: each note is measured against the staff lines around it.
    #[test]
    fn every_note_is_drawn_where_the_words_say() {
        for pitch in LOWEST..=HIGHEST {
            let svg = one_note(pitch);
            let mut lines = drawn(&svg, "acorde-staff-line", "y1");
            lines.sort_by(f32::total_cmp);
            assert_eq!(lines.len(), 5, "{svg}");
            let bottom = lines[4];
            let half = (bottom - lines[0]) / 8.0;
            // Positions count lines and spaces up from the bottom line, which in treble clef is E above middle C.
            let position = |y: f32| ((bottom - y) / half * 10.0).round() / 10.0;
            let heads: Vec<f32> = drawn(&svg, "acorde-notehead", "cy").into_iter().map(position).collect();
            assert_eq!(heads, vec![f32::from(pitch - 30)], "note {pitch}");
            let ledgers: Vec<f32> = drawn(&svg, "acorde-ledger", "y1").into_iter().map(position).collect();
            let expected: Vec<f32> = match pitch {
                LOWEST => vec![-2.0],
                HIGHEST => vec![10.0],
                _ => Vec::new(),
            };
            assert_eq!(ledgers, expected, "note {pitch}");
        }
    }

    #[test]
    fn only_the_asked_note_is_coloured() {
        let plain = bar(&[(2, false), (2, true), (4, false)]);
        for index in 0..3 {
            let svg = colour_note(&plain, index);
            let changed = svg.matches(ASKED).count();
            assert!(changed > 0, "note {index}: {svg}");
            assert_eq!(svg.replace(ASKED, "black"), plain);
            let group = svg.split("data-note-addr=").nth(index + 1).expect("group");
            assert_eq!(group.matches(ASKED).count(), changed, "note {index}");
        }
    }

    /// The screen rasterizes these without fonts, so a word in one would vanish.
    #[test]
    fn drawings_hold_no_text() {
        for svg in
            [one_note(LOWEST), value(8, true), value(1, false), bar(&[(1, false), (1, true), (2, false), (4, true)])]
        {
            assert!(!svg.contains("<text"), "{svg}");
        }
    }

    #[test]
    #[ignore = "prints drawings to read by hand"]
    fn show() {
        println!("WHOLEREST {}", value(8, true));
        println!("HALFREST {}", value(4, true));
        println!("BAR {}", bar(&[(1, false), (1, false), (2, true), (4, false)]));
    }
}
