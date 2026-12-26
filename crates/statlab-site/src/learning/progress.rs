//! A learner's progress: what they have read and how far each quiz, exercise and final check got.
//! It is kept in the browser only, under one key, as JSON:
//! `{"version":1,"marks":{"read/what-is-spc":true,"quiz/what-is-spc":[3,4]}}`. Anything in it that
//! can't be read is left out, so damaged storage costs at most the marks it damaged.

use statlab_data::json::{self, Js};

/// Where the browser keeps it (localStorage).
pub const PROGRESS_KEY: &str = "statlab.learn";

/// More marks than this are not a learner's: every article, quiz and exercise together have fewer.
const MAX_MARKS: usize = 5_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// Ticked by the learner: an article read, an example gone through.
    Done,
    /// The most right answers reached so far, of how many.
    Score(u32, u32),
}

impl Mark {
    pub fn is_done(self) -> bool {
        match self {
            Mark::Done => true,
            Mark::Score(right, of) => right >= of,
        }
    }
}

/// The marks, by step: `read/<article>`, `quiz/<article>`, `practice/<exercise>`,
/// `example/<example>` and `final/<path>`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    marks: Vec<(String, Mark)>,
}

/// A step's key: a kind and an id of lowercase letters, digits and hyphens.
fn is_key(key: &str) -> bool {
    let Some((kind, id)) = key.split_once('/') else { return false };
    matches!(kind, "read" | "quiz" | "practice" | "example" | "final")
        && !id.is_empty()
        && id.len() <= 100
        && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

impl Progress {
    /// What the browser held, whatever it held.
    pub fn read(text: &str) -> Progress {
        let mut progress = Progress::default();
        let Ok(data) = json::parse(text) else { return progress };
        let Some(Js::Object(marks)) = data.get("marks") else { return progress };
        for (key, value) in marks.iter().take(MAX_MARKS) {
            if !is_key(key) {
                continue;
            }
            let count = |value: Option<&Js>| -> Option<u32> {
                json::number(value).filter(|n| n.fract() == 0.0 && (0.0..=1_000.0).contains(n)).map(|n| n as u32)
            };
            let mark = match value {
                Js::Bool(true) => Some(Mark::Done),
                Js::Array(items) if items.len() == 2 => match (count(items.first()), count(items.get(1))) {
                    (Some(right), Some(of)) if of > 0 && right <= of => Some(Mark::Score(right, of)),
                    _ => None,
                },
                _ => None,
            };
            if let Some(mark) = mark {
                progress.put(key, Some(mark));
            }
        }
        progress
    }

    pub fn write(&self) -> String {
        let marks = self
            .marks
            .iter()
            .map(|(key, mark)| {
                let value = match mark {
                    Mark::Done => Js::Bool(true),
                    Mark::Score(right, of) => Js::Array(vec![Js::Number(f64::from(*right)), Js::Number(f64::from(*of))]),
                };
                (key.clone(), value)
            })
            .collect();
        json::stringify(&Js::Object(vec![("version".to_owned(), Js::Number(1.0)), ("marks".to_owned(), Js::Object(marks))]))
    }

    pub fn get(&self, key: &str) -> Option<Mark> {
        self.marks.iter().find(|(known, _)| known == key).map(|(_, mark)| *mark)
    }

    pub fn is_done(&self, key: &str) -> bool {
        self.get(key).is_some_and(Mark::is_done)
    }

    /// Set a step's mark, or take it off.
    pub fn put(&mut self, key: &str, mark: Option<Mark>) {
        let at = self.marks.iter().position(|(known, _)| known == key);
        match (at, mark) {
            (Some(at), Some(mark)) => self.marks[at].1 = mark,
            (Some(at), None) => _ = self.marks.remove(at),
            (None, Some(mark)) => self.marks.push((key.to_owned(), mark)),
            (None, None) => {}
        }
    }

    /// Keep a score if it is better than the one kept. A quiz whose questions changed in number
    /// starts again.
    pub fn score(&mut self, key: &str, right: u32, of: u32) {
        let better = match self.get(key) {
            Some(Mark::Score(best, before)) if before == of => right > best,
            _ => true,
        };
        if better {
            self.put(key, Some(Mark::Score(right, of)));
        }
        // An article whose quiz is all right has been read.
        if right >= of
            && let Some(id) = key.strip_prefix("quiz/")
        {
            self.put(&format!("read/{id}"), Some(Mark::Done));
        }
    }

    /// How many of these steps are done.
    pub fn count(&self, steps: &[&str]) -> usize {
        steps.iter().filter(|step| self.is_done(step)).count()
    }

    /// Take these steps' marks off (a path starting over).
    pub fn erase(&mut self, steps: &[&str]) {
        self.marks.retain(|(key, _)| !steps.contains(&key.as_str()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_marks_through_a_visit() {
        let mut progress = Progress::default();
        progress.put("read/what-is-spc", Some(Mark::Done));
        progress.score("quiz/boxplot", 2, 4);
        progress.score("quiz/boxplot", 1, 4);
        assert_eq!(progress.get("quiz/boxplot"), Some(Mark::Score(2, 4)));
        let text = progress.write();
        assert_eq!(text, r#"{"version":1,"marks":{"read/what-is-spc":true,"quiz/boxplot":[2,4]}}"#);
        assert_eq!(Progress::read(&text), progress);
        assert_eq!(progress.count(&["read/what-is-spc", "quiz/boxplot", "read/boxplot"]), 1);
        // All right: done, and the article counts as read.
        progress.score("quiz/boxplot", 4, 4);
        assert_eq!(progress.count(&["read/what-is-spc", "quiz/boxplot", "read/boxplot"]), 3);
        // A quiz that gained a question starts again.
        progress.score("quiz/boxplot", 1, 5);
        assert!(!progress.is_done("quiz/boxplot"));
        progress.erase(&["quiz/boxplot", "read/boxplot"]);
        assert_eq!(progress.write(), r#"{"version":1,"marks":{"read/what-is-spc":true}}"#);
    }

    #[test]
    fn reads_what_it_can_of_damaged_storage() {
        for text in ["", "null", "{", "[1,2]", r#"{"marks":3}"#, r#"{"marks":[true]}"#, "\u{0}"] {
            assert_eq!(Progress::read(text), Progress::default(), "{text}");
        }
        let text = r#"{"version":9,"marks":{"read/a":true,"read/b":false,"quiz/c":[5,4],"quiz/d":[1.5,4],"quiz/e":[1,0],"quiz/f":[1],"nope/g":true,"read/<b>":true,"read/":true,"quiz/h":[1,"4"],"quiz/i":[2,4]}}"#;
        let progress = Progress::read(text);
        assert_eq!(progress.write(), r#"{"version":1,"marks":{"read/a":true,"quiz/i":[2,4]}}"#);
    }
}
