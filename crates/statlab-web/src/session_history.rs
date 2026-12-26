//! What was run in this project's session, in order, for File › Command history: each command with
//! what it did and, when a recipe can hold it, its step; and each change made by hand. Undo and Redo
//! mark the changes they take back and bring again, so a script leaves out what was undone.

use statlab_data::json::Js;

/// The most commands and changes kept; the oldest go first.
const MAX_KEPT: usize = 2000;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Done {
    /// The menu command, or none for a change made by hand in the worksheet.
    pub command: Option<String>,
    /// What it did, in English and Spanish.
    pub said: [String; 2],
    /// It as a recipe's step, when a recipe can hold it.
    pub step: Option<Js>,
    /// Whether it changed the worksheet, as one undo step.
    pub changes: bool,
    pub undone: Undone,
    /// The Output entry an analysis's result is in.
    pub entry: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Undone {
    No,
    /// Undone, and Redo can still bring it back.
    Yes,
    /// Undone, and changed over since.
    ForGood,
    /// An analysis whose result was given other settings since.
    Replaced,
}

/// One line of the history: a command, or the changes made by hand one after another.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Line {
    /// The command at this place in the history.
    Command(usize),
    ByHand(usize),
}

#[derive(Clone, Debug, Default)]
pub(crate) struct SessionHistory {
    done: Vec<Done>,
}

impl SessionHistory {
    pub fn push(&mut self, done: Done) {
        if done.changes {
            for each in &mut self.done {
                if each.undone == Undone::Yes {
                    each.undone = Undone::ForGood;
                }
            }
        }
        if done.entry.is_some() {
            for each in self.done.iter_mut().filter(|each| each.entry == done.entry && each.undone == Undone::No) {
                each.undone = Undone::Replaced;
            }
        }
        self.done.push(done);
        if self.done.len() > MAX_KEPT {
            self.done.remove(0);
        }
    }

    pub fn undo(&mut self) {
        if let Some(done) = self.done.iter_mut().rev().find(|done| done.changes && done.undone == Undone::No) {
            done.undone = Undone::Yes;
        }
    }

    pub fn redo(&mut self) {
        if let Some(done) = self.done.iter_mut().find(|done| done.undone == Undone::Yes) {
            done.undone = Undone::No;
        }
    }

    /// An edited result was put back as it was: its last settings no longer stand, the ones before do.
    pub fn put_back(&mut self, entry: &str) {
        let mut same = self.done.iter_mut().rev().filter(|done| done.entry.as_deref() == Some(entry));
        if let Some(last) = same.next() {
            last.undone = Undone::ForGood;
        }
        if let Some(before) = same.find(|done| done.undone == Undone::Replaced) {
            before.undone = Undone::No;
        }
    }

    pub fn clear(&mut self) {
        self.done.clear();
    }

    pub fn get(&self, index: usize) -> Option<&Done> {
        self.done.get(index)
    }

    /// The history as the dialog lists it: changes made by hand that were undone are left out.
    pub fn lines(&self) -> Vec<Line> {
        let mut lines: Vec<Line> = Vec::new();
        for (index, done) in self.done.iter().enumerate() {
            match (&done.command, lines.last_mut()) {
                (Some(_), _) => lines.push(Line::Command(index)),
                (None, _) if done.undone != Undone::No => {}
                (None, Some(Line::ByHand(count))) => *count += 1,
                (None, _) => lines.push(Line::ByHand(1)),
            }
        }
        lines
    }

    /// The commands a script takes unless told otherwise: those a recipe can hold and that stand.
    pub fn usual(&self) -> Vec<usize> {
        (0..self.done.len()).filter(|&index| self.done[index].step.is_some() && self.done[index].undone == Undone::No).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn done(command: Option<&str>, step: bool, changes: bool) -> Done {
        Done {
            command: command.map(str::to_owned),
            said: [String::new(), String::new()],
            step: step.then_some(Js::Null),
            changes,
            undone: Undone::No,
            entry: None,
        }
    }

    fn undone(history: &SessionHistory) -> Vec<Undone> {
        history.done.iter().map(|done| done.undone).collect()
    }

    #[test]
    fn undo_and_redo_mark_changes_and_pass_over_analyses() {
        let mut history = SessionHistory::default();
        history.undo();
        history.push(done(Some("data.sort"), true, true));
        history.push(done(Some("data.subset"), true, true));
        history.push(done(Some("graph.histogram"), true, false));
        history.undo();
        history.undo();
        assert_eq!(undone(&history), [Undone::Yes, Undone::Yes, Undone::No]);
        assert_eq!(history.usual(), [2]);
        history.redo();
        assert_eq!(history.usual(), [0, 2]);
        // A new change makes what is still undone gone for good; an analysis does not.
        history.push(done(Some("graph.boxplot"), true, false));
        assert_eq!(history.get(1).unwrap().undone, Undone::Yes);
        history.push(done(Some("calc.calculator"), true, true));
        assert_eq!(history.get(1).unwrap().undone, Undone::ForGood);
        history.redo();
        assert_eq!(history.usual(), [0, 2, 3, 4]);
    }

    #[test]
    fn an_edited_result_takes_the_place_of_its_earlier_settings() {
        let mut history = SessionHistory::default();
        let result = |entry: &str| Done { entry: Some(entry.to_owned()), ..done(Some("graph.histogram"), true, false) };
        for entry in ["a", "b", "a", "a"] {
            history.push(result(entry));
        }
        assert_eq!(undone(&history), [Undone::Replaced, Undone::No, Undone::Replaced, Undone::No]);
        history.put_back("a");
        assert_eq!(undone(&history), [Undone::Replaced, Undone::No, Undone::No, Undone::ForGood]);
        assert_eq!(history.usual(), [1, 2]);
        // Redo is for the worksheet.
        history.redo();
        assert_eq!(history.usual(), [1, 2]);
        history.put_back("gone");
        assert_eq!(history.usual(), [1, 2]);
    }

    #[test]
    fn groups_changes_made_by_hand() {
        let mut history = SessionHistory::default();
        for _ in 0..3 {
            history.push(done(None, false, true));
        }
        history.push(done(Some("data.insert-rows"), false, true));
        history.push(done(None, false, true));
        history.undo();
        assert_eq!(history.lines(), [Line::ByHand(3), Line::Command(3)]);
        assert!(history.usual().is_empty());
    }

    #[test]
    fn keeps_no_more_than_its_most() {
        let mut history = SessionHistory::default();
        for _ in 0..MAX_KEPT + 5 {
            history.push(done(None, false, true));
        }
        assert_eq!(history.lines(), [Line::ByHand(MAX_KEPT)]);
        history.clear();
        assert!(history.lines().is_empty());
    }
}
