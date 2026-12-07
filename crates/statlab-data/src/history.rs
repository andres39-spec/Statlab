//! Undo and redo over worksheets, or any other value (v1's `history.ts`).

pub const HISTORY_LIMIT: usize = 100;

/// The states before the present, the present and the states undone.
#[derive(Clone, Debug, PartialEq)]
pub struct History<T> {
    pub past: Vec<T>,
    pub present: T,
    pub future: Vec<T>,
}

impl<T: PartialEq> History<T> {
    pub fn new(present: T) -> Self {
        Self { past: vec![], present, future: vec![] }
    }

    /// Record a new state. A state equal to the present adds no undo step (v1 compares identity,
    /// which its operations keep when nothing changes).
    pub fn push(self, next: T) -> Self {
        if next == self.present {
            return self;
        }
        let mut past = self.past;
        past.push(self.present);
        if past.len() > HISTORY_LIMIT {
            past.drain(..past.len() - HISTORY_LIMIT);
        }
        Self { past, present: next, future: vec![] }
    }

    pub fn undo(self) -> Self {
        let mut past = self.past;
        let Some(present) = past.pop() else {
            return Self { past, ..self };
        };
        let mut future = vec![self.present];
        future.extend(self.future);
        Self { past, present, future }
    }

    pub fn redo(self) -> Self {
        if self.future.is_empty() {
            return self;
        }
        let mut future = self.future.into_iter();
        let present = future.next().expect("a state to redo");
        let mut past = self.past;
        past.push(self.present);
        Self { past, present, future: future.collect() }
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
}
