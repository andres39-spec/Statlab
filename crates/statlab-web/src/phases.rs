//! The project workspace's phases (P4): which phase becomes current once one passes its tollgate,
//! and which phase the stepper's keys move to. Pure, so native tests hold them.

/// Once phase `passed` passes, the phase that becomes current: the first phase after it that has
/// not passed, else the first before it that has not, else `passed` itself (every phase is done).
/// `done[i]` says whether phase `i` has passed; `passed` counts as done.
pub(crate) fn next_current(done: &[bool], passed: usize) -> usize {
    let open = |&index: &usize| index != passed && !done[index];
    (passed + 1..done.len()).find(open).or_else(|| (0..passed).find(open)).unwrap_or(passed)
}

/// The phase a key moves the stepper to from phase `at` of `count`: the arrows wrap round, Home
/// and End go to the ends; `None` for any other key.
pub(crate) fn step_key(key: &str, at: usize, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    match key {
        "ArrowRight" | "ArrowDown" => Some((at + 1) % count),
        "ArrowLeft" | "ArrowUp" => Some((at + count - 1) % count),
        "Home" => Some(0),
        "End" => Some(count - 1),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_open_phase_after_the_one_passed_becomes_current() {
        // DMAIC: Define passes, Measure is next.
        assert_eq!(next_current(&[false; 5], 0), 1);
        // Measure was passed before Define: Define passing skips to Analyze.
        assert_eq!(next_current(&[false, true, false, false, false], 0), 2);
        // Control passes last but Measure was reopened: back to Measure.
        assert_eq!(next_current(&[true, false, true, true, false], 4), 1);
        // Every other phase passed: the last stays current.
        assert_eq!(next_current(&[true, true, true, true, false], 4), 4);
        // A one-phase roadmap.
        assert_eq!(next_current(&[false], 0), 0);
    }

    #[test]
    fn the_stepper_keys_wrap_round_and_jump_to_the_ends() {
        assert_eq!(step_key("ArrowRight", 4, 5), Some(0));
        assert_eq!(step_key("ArrowLeft", 0, 5), Some(4));
        assert_eq!(step_key("ArrowDown", 1, 5), Some(2));
        assert_eq!(step_key("ArrowUp", 1, 5), Some(0));
        assert_eq!(step_key("Home", 3, 5), Some(0));
        assert_eq!(step_key("End", 1, 5), Some(4));
        assert_eq!(step_key("Enter", 1, 5), None);
        assert_eq!(step_key("Home", 0, 0), None);
    }
}
