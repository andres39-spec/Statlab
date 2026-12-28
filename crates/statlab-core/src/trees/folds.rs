//! Which rows judge a model: folds for cross-validation, or a share held out. Both come from one
//! permutation of NumPy's generator, so Show code draws the same.

use crate::numpy_random::NumpyRandom;

/// Deals n rows into `folds` folds, numbered from 0.
///
/// The rows are shuffled (NumPy's `permutation(n)`) and dealt one to each fold in turn. With
/// `classes`, the shuffled rows are first sorted by class, keeping their shuffled order within it, so
/// each fold has nearly the same share of each class. With `groups` (codes from 0), whole groups are
/// dealt instead: the groups are shuffled (`permutation(groups)`) and each goes to the fold with the
/// fewest rows so far, the first of those; `classes` is then ignored.
pub fn deal(n: usize, folds: usize, classes: Option<&[u32]>, groups: Option<&[u32]>, rng: &mut NumpyRandom) -> Vec<u32> {
    let mut fold = vec![0u32; n];
    if let Some(groups) = groups {
        let sizes = group_sizes(groups);
        let mut of_group = vec![0u32; sizes.len()];
        let mut filled = vec![0usize; folds];
        for g in permutation(sizes.len(), rng) {
            let least = (0..folds).min_by_key(|&f| filled[f]).expect("a fold");
            of_group[g] = least as u32;
            filled[least] += sizes[g];
        }
        for (slot, &g) in fold.iter_mut().zip(groups) {
            *slot = of_group[g as usize];
        }
        return fold;
    }
    for (i, row) in shuffled(n, classes, rng).into_iter().enumerate() {
        fold[row] = (i % folds) as u32;
    }
    fold
}

/// Which rows to hold out: `held` of the n, 1 ≤ held < n.
///
/// The rows are shuffled as in [`deal`], sorted by class with `classes`, and every (n/held)-th is
/// held out: the row in place i when ⌊(i + 1)·held/n⌋ > ⌊i·held/n⌋. With `groups`, whole groups in
/// their shuffled order are held out while fewer than `held` rows are, never the last group.
pub fn hold_out(n: usize, held: usize, classes: Option<&[u32]>, groups: Option<&[u32]>, rng: &mut NumpyRandom) -> Vec<bool> {
    let mut out = vec![false; n];
    if let Some(groups) = groups {
        let sizes = group_sizes(groups);
        let mut chosen = vec![false; sizes.len()];
        let mut rows = 0;
        let order = permutation(sizes.len(), rng);
        for &g in &order[..order.len().saturating_sub(1)] {
            if rows >= held {
                break;
            }
            chosen[g] = true;
            rows += sizes[g];
        }
        for (slot, &g) in out.iter_mut().zip(groups) {
            *slot = chosen[g as usize];
        }
        return out;
    }
    for (i, row) in shuffled(n, classes, rng).into_iter().enumerate() {
        out[row] = (i + 1) * held / n > i * held / n;
    }
    out
}

/// NumPy's `permutation(n)`.
pub fn permutation(n: usize, rng: &mut NumpyRandom) -> Vec<usize> {
    let mut order: Vec<usize> = (0..n).collect();
    rng.shuffle(&mut order);
    order
}

fn shuffled(n: usize, classes: Option<&[u32]>, rng: &mut NumpyRandom) -> Vec<usize> {
    let mut order = permutation(n, rng);
    if let Some(classes) = classes {
        order.sort_by_key(|&row| classes[row]);
    }
    order
}

fn group_sizes(groups: &[u32]) -> Vec<usize> {
    let mut sizes = vec![0; groups.iter().max().map_or(0, |&g| g as usize + 1)];
    for &g in groups {
        sizes[g as usize] += 1;
    }
    sizes
}
