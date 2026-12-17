//! Sums, take-aways and times tables. Every answer is computed.

use super::{Ask, Kind, Question, ROUND, Random};
use crate::{
    content::Level,
    figures::{self, Drawing, Picture},
};

/// Pictures of counters help up to this many; past it they are only noise.
const DRAWN: u16 = 20;

fn question(random: &mut Random, prompt: String, right: u16, why: String, figure: Option<Drawing>) -> Question {
    // Near misses a learner would plausibly make.
    let mut near: Vec<u16> =
        [-10, -2, -1, 1, 2, 10].into_iter().filter_map(|d: i32| u16::try_from(i32::from(right) + d).ok()).collect();
    random.shuffle(&mut near);
    near.truncate(3);
    near.push(right);
    near.sort_unstable();
    let answer = near.iter().position(|n| *n == right).unwrap_or_default();
    let choices = near.into_iter().map(|n| n.to_string()).collect();
    Question { prompt, figure: figure.map(Picture::Drawing), ask: Ask::Choose { choices, answer }, why, sound: None }
}

/// A number from 1 to `top`.
fn up_to(random: &mut Random, top: u16) -> u16 {
    1 + random.below(usize::from(top)) as u16
}

pub(super) fn round(kind: Kind, level: &Level, random: &mut Random) -> Vec<Question> {
    let max = level.max.unwrap_or(10);
    let mut seen: Vec<(u16, u16)> = Vec::new();
    let mut out = Vec::new();
    // Bounded, so a tiny level that runs out of different sums still ends.
    for _ in 0..ROUND * 100 {
        if out.len() == ROUND {
            break;
        }
        let pair = match kind {
            Kind::Multiply => {
                let table = level.tables.get(random.below(level.tables.len())).copied().unwrap_or(1);
                (table, up_to(random, 10))
            }
            Kind::Subtract => {
                let a = 1 + up_to(random, max - 1);
                (a, up_to(random, a))
            }
            _ => {
                let total = 1 + up_to(random, max - 1);
                let a = up_to(random, total - 1);
                (a, total - a)
            }
        };
        if seen.contains(&pair) {
            continue;
        }
        seen.push(pair);
        let (a, b) = pair;
        out.push(match kind {
            Kind::Multiply => {
                let right = a * b;
                let why = format!("{a} × {b} means {a} groups of {b}, which makes {right}.");
                let figure = (a * b <= 60).then(|| figures::array(a, b));
                question(random, format!("What is {a} × {b}?"), right, why, figure)
            }
            Kind::Subtract => {
                let right = a - b;
                let why = format!("{a} − {b} = {right}. Check it by adding back: {right} + {b} = {a}.");
                let figure = (a <= DRAWN).then(|| figures::take_away(a, b));
                question(random, format!("What is {a} − {b}?"), right, why, figure)
            }
            _ => {
                let right = a + b;
                let why = format!("{a} + {b} = {right}.");
                let figure = (right <= DRAWN).then(|| figures::sum(a, b));
                question(random, format!("What is {a} + {b}?"), right, why, figure)
            }
        });
    }
    out
}
