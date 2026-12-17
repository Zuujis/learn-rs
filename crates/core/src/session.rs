//! One round of practice. A missed question comes back once, at the end.

use serde::{Deserialize, Serialize};

use crate::{
    content::Practice,
    generate::{self, Given, Question},
};

/// How many were right at the first try.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Score {
    pub right: u8,
    pub of: u8,
}

impl Score {
    pub fn beats(self, other: Self) -> bool {
        u32::from(self.right) * u32::from(other.of) > u32::from(other.right) * u32::from(self.of)
    }
}

pub struct Session {
    questions: Vec<Question>,
    /// Questions in the round before any came back.
    asked: usize,
    at: usize,
    given: Option<Given>,
    right: usize,
}

impl Session {
    pub fn new(practice: &Practice, level: usize, seed: u32) -> Self {
        let questions = generate::round(practice, level, seed);
        let asked = questions.len();
        Self { questions, asked, at: 0, given: None, right: 0 }
    }

    /// The question to show; `None` once the round is done.
    pub fn question(&self) -> Option<&Question> {
        self.questions.get(self.at)
    }

    /// The answer given to the question shown.
    pub fn given(&self) -> Option<&Given> {
        self.given.as_ref()
    }

    /// The number of the question shown, from 1, and how many there are now.
    pub fn place(&self) -> (usize, usize) {
        (self.at + 1, self.questions.len())
    }

    /// Takes the first answer to the question shown; later ones change nothing.
    pub fn answer(&mut self, given: Given) {
        let Some(question) = self.questions.get(self.at) else { return };
        if self.given.is_some() || !question.ask.takes(&given) {
            return;
        }
        let right = question.ask.is_right(&given);
        self.given = Some(given);
        if self.at < self.asked {
            if right {
                self.right += 1;
            } else {
                let again = question.clone();
                self.questions.push(again);
            }
        }
    }

    /// Moves to the next question once this one is answered.
    pub fn onward(&mut self) {
        if self.given.take().is_some() {
            self.at += 1;
        }
    }

    pub fn score(&self) -> Score {
        let small = |n: usize| u8::try_from(n).unwrap_or(u8::MAX);
        Score { right: small(self.right), of: small(self.asked) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn adding() -> Session {
        let math = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/math");
        let lessons = crate::pack::read(math.as_ref()).expect("lessons").lessons;
        let (_, _, lesson) = lessons.iter().find(|(id, ..)| id == "adding").expect("adding");
        Session::new(&lesson.practice, 0, 7)
    }

    fn wrong(question: &Question) -> Given {
        let generate::Ask::Choose { choices, answer } = &question.ask else { panic!("not a choice") };
        Given::Choice((answer + 1) % choices.len())
    }

    #[test]
    fn a_missed_question_comes_back_once_and_does_not_score() {
        let mut session = adding();
        let first = session.question().expect("a question").clone();
        session.answer(wrong(&first));
        session.answer(first.ask.right());
        assert_eq!(session.given(), Some(&wrong(&first)));
        session.onward();
        let mut last = String::new();
        while let Some(question) = session.question() {
            last = question.prompt.clone();
            // Wrong again when it comes back: it is not asked a third time.
            let given = if session.place().0 == 9 { wrong(question) } else { question.ask.right() };
            session.answer(given);
            session.onward();
        }
        assert_eq!(last, first.prompt);
        assert_eq!(session.place().1, 9);
        assert_eq!(session.score(), Score { right: 7, of: 8 });
    }

    #[test]
    fn nothing_moves_until_answered() {
        let mut session = adding();
        session.onward();
        assert_eq!(session.place(), (1, 8));
    }

    #[test]
    fn a_better_share_beats_a_worse_one() {
        assert!(Score { right: 8, of: 8 }.beats(Score { right: 7, of: 8 }));
        assert!(!Score { right: 4, of: 4 }.beats(Score { right: 8, of: 8 }));
    }
}
