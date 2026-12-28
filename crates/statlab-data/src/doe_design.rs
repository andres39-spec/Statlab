//! Stat › DOE › Factorial design › Create 2-level factorial design and Create Plackett-Burman design
//! (P7a): the run sheet of a designed experiment, written into new columns of the worksheet.
//!
//! A 2-level factorial design in k factors is a base design, the full factorial of its first b
//! factors in standard (Yates) order, the first factor changing fastest, and the other k − b
//! factors set by generators, each the product of some of the base factors' columns. The
//! generators are those of Box, Hunter and Hunter's table of useful fractions as the NIST/SEMATECH
//! e-Handbook of Statistical Methods catalogues them (section 5.3.3.4.7, its Dataplot design files
//! `2TOkMp.DAT`, which the tests read and match run for run); with 12 to 15 factors in 16 runs,
//! the 11-factor design's generators and then AD, BC, BD and CD, so that 15 factors take every
//! column of the 16-run base design, as the e-Handbook's `2TO15M11.DAT` does.
//!
//! The defining relation is every product of the generators' words (a generator's word is its
//! factor with its base factors); the resolution, its shortest word's length; an effect's aliases,
//! its product with each word. Blocks beyond one per replicate confound effects of the base design
//! with the blocks: the generators chosen, among every set of 1 to 3 base effects, so that no block
//! effect is aliased with a main effect and the block effects' shortest aliases are as long as can
//! be (compared from the shortest up), highest-order words first on ties.
//!
//! A Plackett-Burman design of N runs (12, 20, 24, 28, 36, 40, 44 or 48) for up to N − 1 factors:
//! for 12, 20, 24, 36 and 44 runs Plackett and Burman's (1946) first row, each next row that row
//! moved one place to the right, and a last row of every factor low; for 28 runs Paley's second
//! construction from the quadratic residues of 13; for 40 and 48 runs the 20- and 24-run designs
//! doubled, [H H; H −H]. Every pair of columns is orthogonal and every column balanced.
//!
//! The runs are ordered by replicate, by block within it, the corner runs in standard order and the
//! center points after them; the run order shuffles the runs within each block (Fisher and Yates's
//! shuffle on StatLab's seeded generator), or keeps the standard order.

use statlab_core::random::{Random, create_random};

use crate::operations::store_column;
use crate::worksheet::{Column, ColumnType, Value, Worksheet, used_column_count};

/// The most factors of a 2-level factorial design.
pub const MOST_FACTORIAL_FACTORS: usize = 15;
/// The most factors of a Plackett-Burman design.
pub const MOST_PB_FACTORS: usize = 47;
/// The most runs one design may write, replicates and center points included.
pub const MOST_DESIGN_RUNS: usize = 100_000;
/// The most replicates and center points per block.
pub const MOST_REPLICATES: usize = 50;
pub const MOST_CENTER_POINTS: usize = 50;
/// The most factors of a general full factorial design, and the most levels each may have.
pub const MOST_GENERAL_FACTORS: usize = 15;
pub const MOST_GENERAL_LEVELS: usize = 100;
/// The run counts of the Plackett-Burman designs.
pub const PB_RUNS: [usize; 8] = [12, 20, 24, 28, 36, 40, 44, 48];
/// The most runs a replicate can have and still be split into blocks: the search for the block
/// effects tries every set of up to three of its columns.
pub const MOST_BLOCKED_RUNS: usize = 128;

/// The useful fractions: the number of factors, of base factors, and each generated factor's base
/// factors (numbered from 1), as the e-Handbook's design files define them.
const FRACTIONS: &[(usize, usize, &[&str])] = &[
    (3, 2, &["12"]),
    (4, 3, &["123"]),
    (5, 4, &["1234"]),
    (5, 3, &["12", "13"]),
    (6, 5, &["12345"]),
    (6, 4, &["123", "234"]),
    (6, 3, &["12", "13", "23"]),
    (7, 6, &["123456"]),
    (7, 5, &["1234", "1245"]),
    (7, 4, &["123", "234", "134"]),
    (7, 3, &["12", "13", "23", "123"]),
    (8, 7, &["1234567"]),
    (8, 6, &["1234", "1256"]),
    (8, 5, &["123", "124", "2345"]),
    (8, 4, &["234", "134", "123", "124"]),
    (9, 7, &["13467", "23567"]),
    (9, 6, &["1234", "1356", "3456"]),
    (9, 5, &["2345", "1345", "1245", "1235"]),
    (9, 4, &["123", "234", "134", "124", "1234"]),
    (10, 7, &["1237", "2345", "1346"]),
    (10, 6, &["2346", "1346", "1245", "1235"]),
    (10, 5, &["1234", "1235", "1245", "1345", "2345"]),
    (10, 4, &["123", "234", "134", "124", "1234", "12"]),
    (11, 7, &["1237", "2345", "1346", "1234567"]),
    (11, 6, &["345", "1234", "126", "2456", "1456"]),
    (11, 5, &["123", "234", "345", "134", "145", "245"]),
    (11, 4, &["123", "234", "134", "124", "1234", "12", "13"]),
    (12, 4, &["123", "234", "134", "124", "1234", "12", "13", "14"]),
    (13, 4, &["123", "234", "134", "124", "1234", "12", "13", "14", "23"]),
    (14, 4, &["123", "234", "134", "124", "1234", "12", "13", "14", "23", "24"]),
    (15, 4, &["123", "234", "134", "124", "1234", "12", "13", "14", "23", "24", "34"]),
];

/// The letters that name factors: A to Z without I, which stands for the identity.
const LETTERS: &[u8] = b"ABCDEFGHJKLMNOPQRSTUVWXYZ";

/// The factors' default names: A, B, … Z (no I), then AA, AB and on.
pub fn factor_letters(k: usize) -> Vec<String> {
    let n = LETTERS.len();
    (0..k)
        .map(|index| {
            if index < n {
                (LETTERS[index] as char).to_string()
            } else {
                let i = index - n;
                format!("{}{}", LETTERS[(i / n) % n] as char, LETTERS[i % n] as char)
            }
        })
        .collect()
}

/// An effect: a set of factors, bit j the factor j.
pub type Effect = u32;

/// The order of an effect, its number of factors.
pub fn order(effect: Effect) -> usize {
    effect.count_ones() as usize
}

/// The factors of an effect, in order.
pub fn factors_of(effect: Effect) -> Vec<usize> {
    (0..32).filter(|j| effect >> j & 1 == 1).collect()
}

/// Effects in their natural order: by order, then by their factors' letters.
pub fn effect_order(a: &Effect, b: &Effect) -> std::cmp::Ordering {
    order(*a).cmp(&order(*b)).then_with(|| factors_of(*a).cmp(&factors_of(*b)))
}

/// An effect's name from the factors' letters: A, AB, ABC; with factors past Z, joined by ×.
pub fn effect_name(effect: Effect, letters: &[String]) -> String {
    let parts: Vec<&str> = factors_of(effect).iter().map(|&j| letters.get(j).map_or("?", String::as_str)).collect();
    if parts.iter().all(|p| p.len() == 1) { parts.concat() } else { parts.join("×") }
}

/// A 2-level factorial design: k factors, the first `base` of them a full factorial and each other
/// one the product of the base factors its generator names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwoLevel {
    pub k: usize,
    pub base: usize,
    /// Each generated factor's base factors.
    pub generators: Vec<Effect>,
}

impl TwoLevel {
    /// The full factorial in k factors.
    pub fn full(k: usize) -> Self {
        TwoLevel { k, base: k, generators: Vec::new() }
    }

    /// The design of k factors in this many runs: the full factorial, or a useful fraction.
    pub fn of(k: usize, runs: usize) -> Option<Self> {
        if !(2..=MOST_FACTORIAL_FACTORS).contains(&k) || !runs.is_power_of_two() {
            return None;
        }
        let base = runs.trailing_zeros() as usize;
        if base == k {
            return Some(Self::full(k));
        }
        let (_, _, gens) = FRACTIONS.iter().find(|(kk, b, _)| *kk == k && *b == base)?;
        let generators = gens.iter().map(|word| word.bytes().fold(0, |mask, digit| mask | 1 << (digit - b'1'))).collect();
        Some(TwoLevel { k, base, generators })
    }

    /// The run counts available for k factors, fewest first.
    pub fn run_choices(k: usize) -> Vec<usize> {
        let mut runs: Vec<usize> = FRACTIONS.iter().filter(|(kk, _, _)| *kk == k).map(|(_, b, _)| 1 << b).collect();
        if (2..=MOST_FACTORIAL_FACTORS).contains(&k) {
            runs.push(1 << k);
        }
        runs.sort_unstable();
        runs
    }

    pub fn runs(&self) -> usize {
        1 << self.base
    }

    /// The fraction's exponent p: the design is 2^(k − p).
    pub fn p(&self) -> usize {
        self.k - self.base
    }

    /// The base design's column of an effect: the base factors whose product it is.
    pub fn repr(&self, effect: Effect) -> Effect {
        factors_of(effect).iter().fold(0, |acc, &j| acc ^ if j < self.base { 1 << j } else { self.generators[j - self.base] })
    }

    /// The level (−1 or +1) of run i (in standard order) for the base effect `base_effect`.
    pub fn sign(i: usize, base_effect: Effect) -> i8 {
        if (i as u32 & base_effect).count_ones() % 2 == order(base_effect) as u32 % 2 { 1 } else { -1 }
    }

    /// Each factor's level in run i of the standard order.
    pub fn run(&self, i: usize) -> Vec<i8> {
        (0..self.k).map(|j| Self::sign(i, self.repr(1 << j))).collect()
    }

    /// The terms a model of every effect up to this order estimates: the distinct columns of the
    /// base design those effects fall on, an effect aliased with others counted once and one aliased
    /// with the identity (a word of the defining relation) not at all. A full factorial's is the
    /// number of its effects up to the order; Stat › Power and Sample Size takes it as the model.
    pub fn model_terms(&self, order: usize) -> usize {
        let mut columns: Vec<Effect> = (1u32..1 << self.k)
            .filter(|&effect| self::order(effect) <= order)
            .map(|effect| self.repr(effect))
            .filter(|&column| column != 0)
            .collect();
        columns.sort_unstable();
        columns.dedup();
        columns.len()
    }

    /// The defining relation's words (without I), in their natural order.
    pub fn words(&self) -> Vec<Effect> {
        let p = self.p();
        let mut words: Vec<Effect> = (1u32..1 << p)
            .map(|subset| (0..p).filter(|g| subset >> g & 1 == 1).fold(0, |acc, g| acc ^ (self.generators[g] | 1 << (self.base + g))))
            .collect();
        words.sort_by(effect_order);
        words
    }

    /// The resolution, the shortest word's length (none for a full factorial).
    pub fn resolution(&self) -> Option<usize> {
        self.words().iter().map(|&w| order(w)).min()
    }

    /// Each base effect's shortest alias's order (index: the base effect), from every effect of
    /// the k factors.
    fn shortest_aliases(&self) -> Vec<usize> {
        let mut shortest = vec![usize::MAX; self.runs()];
        for effect in 1u32..1 << self.k {
            let r = self.repr(effect) as usize;
            shortest[r] = shortest[r].min(order(effect));
        }
        shortest
    }

    /// The alias chains of the effects up to `up_to` factors: each chain the effects that share a
    /// column of the base design, those up to `up_to` factors in their natural order, the chains
    /// in the order of their first effects; a chain is listed when its first effect has at most
    /// `lead` factors.
    pub fn alias_chains(&self, lead: usize, up_to: usize) -> Vec<Vec<Effect>> {
        let mut chains: Vec<Vec<Effect>> = vec![Vec::new(); self.runs()];
        if self.k <= 20 {
            for effect in 1u32..1 << self.k {
                if order(effect) <= up_to {
                    chains[self.repr(effect) as usize].push(effect);
                }
            }
        }
        let mut chains: Vec<Vec<Effect>> = chains
            .into_iter()
            .skip(1)
            .filter_map(|mut chain| {
                chain.sort_by(effect_order);
                chain.first().is_some_and(|&first| order(first) <= lead).then_some(chain)
            })
            .collect();
        chains.sort_by(|a, b| effect_order(&a[0], &b[0]));
        chains
    }

    /// The effect of the k factors that a column of the base design estimates first: its alias of
    /// fewest factors, the first in the natural order among those.
    pub fn lowest_alias(&self, base_effect: Effect) -> Option<Effect> {
        (1u32..1 << self.k).filter(|&effect| self.repr(effect) == base_effect).min_by(effect_order)
    }

    /// The base effects that split each replicate into 2^m blocks (1 ≤ m ≤ 3): none when some
    /// block effect would be aliased with a main effect or there are too few runs.
    pub fn block_generators(&self, m: usize) -> Option<Vec<Effect>> {
        if m == 0 {
            return Some(Vec::new());
        }
        if !(1..=3).contains(&m) || m >= self.base || self.runs() > MOST_BLOCKED_RUNS {
            return None;
        }
        let shortest = self.shortest_aliases();
        // How many effects of each order share each column: the choice that confounds the fewest
        // two-factor interactions with the blocks wins, then the fewest three-factor ones, and so
        // on; then the one whose shortest aliases are longest.
        let mut counts = vec![vec![0usize; self.k + 1]; self.runs()];
        for effect in 1u32..1 << self.k {
            counts[self.repr(effect) as usize][order(effect)] += 1;
        }
        let candidates: Vec<Effect> = (1u32..self.runs() as u32).rev().filter(|&e| shortest[e as usize] >= 2).collect();
        // The best so far: its counts of confounded effects by order, its sorted shortest aliases
        // and its generators.
        type Choice = (Vec<usize>, Vec<usize>, Vec<Effect>);
        let mut best: Option<Choice> = None;
        let mut consider = |gens: &[Effect]| {
            let mut orders = Vec::with_capacity((1 << m) - 1);
            let mut confounded = vec![0usize; self.k + 1];
            for subset in 1u32..1 << m {
                let e = (0..m).filter(|g| subset >> g & 1 == 1).fold(0, |acc, g| acc ^ gens[g]);
                let o = if e == 0 { 0 } else { shortest[e as usize] };
                if o < 2 {
                    return;
                }
                orders.push(o);
                confounded.iter_mut().zip(&counts[e as usize]).for_each(|(total, &c)| *total += c);
            }
            orders.sort_unstable();
            let better = best.as_ref().is_none_or(|(fewest, b, _)| confounded < *fewest || (confounded == *fewest && orders > *b));
            if better {
                best = Some((confounded, orders, gens.to_vec()));
            }
        };
        let c = candidates.len();
        match m {
            1 => candidates.iter().for_each(|&a| consider(&[a])),
            2 => {
                for i in 0..c {
                    for j in i + 1..c {
                        consider(&[candidates[i], candidates[j]]);
                    }
                }
            }
            _ => {
                for i in 0..c {
                    for j in i + 1..c {
                        for l in j + 1..c {
                            consider(&[candidates[i], candidates[j], candidates[l]]);
                        }
                    }
                }
            }
        }
        best.map(|(_, _, gens)| gens)
    }
}

/// The Plackett-Burman design of `runs` runs: its N − 1 columns, each run's levels.
pub fn plackett_burman(runs: usize) -> Option<Vec<Vec<i8>>> {
    let cyclic = |first: &str| -> Vec<Vec<i8>> {
        let g: Vec<i8> = first.bytes().map(|c| if c == b'+' { 1 } else { -1 }).collect();
        let m = g.len();
        let mut rows: Vec<Vec<i8>> = (0..m).map(|i| (0..m).map(|j| g[(j + m - i) % m]).collect()).collect();
        rows.push(vec![-1; m]);
        rows
    };
    let doubled = |h: Vec<Vec<i8>>| -> Vec<Vec<i8>> {
        // H with its constant column: [1 | design]; [H H; H −H] without the first column.
        let full: Vec<Vec<i8>> = h.iter().map(|row| std::iter::once(1).chain(row.iter().copied()).collect()).collect();
        let mut rows = Vec::with_capacity(2 * full.len());
        for sign in [1i8, -1] {
            for row in &full {
                rows.push(row.iter().copied().chain(row.iter().map(|&v| sign * v)).skip(1).collect());
            }
        }
        low_last(rows)
    };
    match runs {
        12 => Some(cyclic("++-+++---+-")),
        20 => Some(cyclic("++--++++-+-+----++-")),
        24 => Some(cyclic("+++++-+-++--++--+-+----")),
        28 => Some(paley_two(13)),
        36 => Some(cyclic("-+-+++---+++++-+++--+----+-+-++--+-")),
        40 => Some(doubled(cyclic("++--++++-+-+----++-"))),
        44 => Some(cyclic("++--+-+--+++-+++++---+-+++-----+---++-+-++-")),
        48 => Some(doubled(cyclic("+++++-+-++--++--+-+----"))),
        _ => None,
    }
}

/// Paley's second construction of a Hadamard matrix of order 2(q + 1) from the quadratic residues of
/// a prime q ≡ 1 (mod 4), normalized so its first column is all +1, without that column, and its
/// rows ordered so the last one has every factor low.
fn paley_two(q: usize) -> Vec<Vec<i8>> {
    let residue: Vec<bool> = {
        let mut r = vec![false; q];
        for x in 1..q {
            r[x * x % q] = true;
        }
        r
    };
    let chi = |a: usize| -> i8 {
        if a.is_multiple_of(q) {
            0
        } else if residue[a % q] {
            1
        } else {
            -1
        }
    };
    // The symmetric conference matrix of order q + 1.
    let s = q + 1;
    let conference = |i: usize, j: usize| -> i8 {
        match (i, j) {
            (0, 0) => 0,
            (0, _) | (_, 0) => 1,
            _ => chi(i + q - j),
        }
    };
    let n = 2 * s;
    let mut h = vec![vec![0i8; n]; n];
    for i in 0..s {
        for j in 0..s {
            let c = conference(i, j);
            let block: [[i8; 2]; 2] = if i == j { [[1, -1], [-1, -1]] } else { [[c, c], [c, -c]] };
            for a in 0..2 {
                for b in 0..2 {
                    h[2 * i + a][2 * j + b] = block[a][b];
                }
            }
        }
    }
    // Normalize the first column to +1 and drop it.
    low_last(h.iter().map(|row| row.iter().skip(1).map(|&v| v * row[0]).collect()).collect())
}

/// The design with each column flipped so its first run has every factor low, that run moved last.
fn low_last(mut rows: Vec<Vec<i8>>) -> Vec<Vec<i8>> {
    let first = rows[0].clone();
    for row in &mut rows {
        for (v, &f) in row.iter_mut().zip(&first) {
            *v *= -f;
        }
    }
    let low = rows.remove(0);
    rows.push(low);
    rows
}

/// One run of a design: its place in the standard order (from 0), its block (from 0), whether it is
/// a center point, and each factor's coded level (−1, 0 or +1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesignRun {
    pub standard: usize,
    pub block: usize,
    pub center: bool,
    pub levels: Vec<i8>,
}

/// How a design is laid out: replicates of its corner runs, blocks in all, center points per
/// block, and whether the runs are shuffled within their blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub replicates: usize,
    pub blocks: usize,
    pub center_points: usize,
    pub randomize: bool,
    pub seed: u32,
}

/// Why a layout cannot be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutProblem {
    Replicates,
    CenterPoints,
    Blocks,
    TooManyRuns,
}

/// The block counts a design allows with this many replicates: 1, one block per replicate, and
/// each replicate split in 2, 4 or 8 where the base design can confound them (factorial designs
/// only; `generators` gives the blocks each replicate can be split in).
pub fn block_choices(replicates: usize, splits: &[usize]) -> Vec<usize> {
    let mut choices = vec![1];
    if replicates > 1 {
        choices.push(replicates);
    }
    for &split in splits {
        let b = replicates * split;
        if !choices.contains(&b) {
            choices.push(b);
        }
    }
    choices.sort_unstable();
    choices
}

/// The ways a 2-level design's replicate can be split into blocks: 2, 4 and 8 where it can.
pub fn factorial_splits(design: &TwoLevel) -> Vec<usize> {
    (1..=3).filter(|&m| design.block_generators(m).is_some()).map(|m| 1 << m).collect()
}

pub(crate) fn shuffle<T>(items: &mut [T], random: &mut impl Random) {
    for i in (1..items.len()).rev() {
        let j = ((random.next() * (i + 1) as f64).floor() as usize).min(i);
        items.swap(i, j);
    }
}

/// The runs of a design whose corner runs are `corners` (each run's coded levels, in standard
/// order) with each corner run's block within a replicate (`split` blocks), laid out as asked.
fn lay_out(corners: &[Vec<i8>], block_of: &dyn Fn(usize) -> usize, split: usize, layout: &Layout) -> Result<Vec<DesignRun>, LayoutProblem> {
    let Layout { replicates, blocks, center_points, randomize, seed } = *layout;
    if !(1..=MOST_REPLICATES).contains(&replicates) {
        return Err(LayoutProblem::Replicates);
    }
    if center_points > MOST_CENTER_POINTS {
        return Err(LayoutProblem::CenterPoints);
    }
    let k = corners.first().map_or(0, Vec::len);
    // The blocks per replicate, and whether the replicates are blocks of their own.
    let per_replicate = if blocks == 1 {
        1
    } else if blocks.is_multiple_of(replicates) && (blocks / replicates == 1 || blocks / replicates == split) {
        blocks / replicates
    } else {
        return Err(LayoutProblem::Blocks);
    };
    let total = replicates.checked_mul(corners.len()).and_then(|c| c.checked_add(blocks.checked_mul(center_points)?));
    if total.is_none_or(|t| t > MOST_DESIGN_RUNS) {
        return Err(LayoutProblem::TooManyRuns);
    }
    let mut runs: Vec<DesignRun> = Vec::new();
    for replicate in 0..replicates {
        for within in 0..per_replicate {
            let block = if blocks == 1 { 0 } else { replicate * per_replicate + within };
            for (i, levels) in corners.iter().enumerate() {
                if per_replicate == 1 || block_of(i) == within {
                    runs.push(DesignRun { standard: 0, block, center: false, levels: levels.clone() });
                }
            }
            if blocks > 1 || (replicate + 1 == replicates && within + 1 == per_replicate) {
                for _ in 0..center_points {
                    runs.push(DesignRun { standard: 0, block, center: true, levels: vec![0; k] });
                }
            }
        }
    }
    for (i, run) in runs.iter_mut().enumerate() {
        run.standard = i;
    }
    if randomize {
        let mut random = create_random(seed);
        let mut start = 0;
        while start < runs.len() {
            let block = runs[start].block;
            let end = runs[start..].iter().position(|run| run.block != block).map_or(runs.len(), |p| start + p);
            shuffle(&mut runs[start..end], &mut random);
            start = end;
        }
    }
    Ok(runs)
}

/// The runs of a 2-level factorial design laid out as asked.
pub fn factorial_runs(design: &TwoLevel, layout: &Layout) -> Result<Vec<DesignRun>, LayoutProblem> {
    let corners: Vec<Vec<i8>> = (0..design.runs()).map(|i| design.run(i)).collect();
    let split = if layout.blocks > 1 && layout.blocks.is_multiple_of(layout.replicates) { layout.blocks / layout.replicates } else { 1 };
    let generators = if split > 1 && layout.blocks != layout.replicates {
        let m = split.trailing_zeros() as usize;
        if !split.is_power_of_two() {
            return Err(LayoutProblem::Blocks);
        }
        design.block_generators(m).ok_or(LayoutProblem::Blocks)?
    } else {
        Vec::new()
    };
    let block_of = |i: usize| -> usize {
        generators.iter().enumerate().fold(0, |acc, (g, &word)| acc | usize::from(TwoLevel::sign(i, word) == 1) << g)
    };
    let split = if generators.is_empty() { 1 } else { 1 << generators.len() };
    lay_out(&corners, &block_of, split, layout)
}

/// The runs of a Plackett-Burman design of `runs` runs for k factors laid out as asked.
pub fn plackett_burman_runs(runs: usize, k: usize, layout: &Layout) -> Result<Vec<DesignRun>, LayoutProblem> {
    let design = plackett_burman(runs).ok_or(LayoutProblem::TooManyRuns)?;
    if !(2..runs).contains(&k) {
        return Err(LayoutProblem::TooManyRuns);
    }
    let corners: Vec<Vec<i8>> = design.iter().map(|row| row[..k].to_vec()).collect();
    lay_out(&corners, &|_| 0, 1, layout)
}

/// The runs of a general full factorial design whose factors have `levels` levels each, laid out
/// as asked: every combination of the levels, in the standard order the first factor changing
/// slowest and the last fastest, each run's `levels` the index of each factor's level (from 0).
/// Its blocks are one, or one per replicate; it has no center points.
pub fn general_runs(levels: &[usize], layout: &Layout) -> Result<Vec<DesignRun>, LayoutProblem> {
    if !(2..=MOST_GENERAL_FACTORS).contains(&levels.len()) || levels.iter().any(|n| !(2..=MOST_GENERAL_LEVELS).contains(n)) {
        return Err(LayoutProblem::TooManyRuns);
    }
    if layout.center_points > 0 {
        return Err(LayoutProblem::CenterPoints);
    }
    if layout.blocks != 1 && layout.blocks != layout.replicates {
        return Err(LayoutProblem::Blocks);
    }
    let combinations = levels.iter().try_fold(1usize, |product, &n| product.checked_mul(n).filter(|&p| p <= MOST_DESIGN_RUNS));
    let Some(combinations) = combinations else { return Err(LayoutProblem::TooManyRuns) };
    let corners: Vec<Vec<i8>> = (0..combinations)
        .map(|mut i| {
            let mut run = vec![0i8; levels.len()];
            for (j, &n) in levels.iter().enumerate().rev() {
                run[j] = (i % n) as i8;
                i /= n;
            }
            run
        })
        .collect();
    lay_out(&corners, &|_| 0, 1, layout)
}

/// A factor's levels: two numbers (its center the midpoint) or two texts (no center), for a
/// 2-level design whose runs are coded −1, 0 and +1; or a list of levels, numbers or texts, for a
/// general factorial design whose runs give each level's index (all numbers, or all texts).
#[derive(Clone, Debug, PartialEq)]
pub enum FactorLevels {
    Numeric { low: f64, high: f64 },
    Text { low: String, high: String },
    Listed(Vec<Value>),
}

impl FactorLevels {
    pub(crate) fn value(&self, coded: i8) -> Option<Value> {
        match self {
            FactorLevels::Numeric { low, high } => Some(Value::Number(match coded {
                -1 => *low,
                1 => *high,
                _ => low + (high - low) / 2.0,
            })),
            FactorLevels::Text { low, high } => match coded {
                -1 => Some(Value::Text(low.clone())),
                1 => Some(Value::Text(high.clone())),
                _ => None,
            },
            FactorLevels::Listed(values) => usize::try_from(coded).ok().and_then(|i| values.get(i)).cloned(),
        }
    }

    /// Whether the factor's levels are text.
    pub fn is_text(&self) -> bool {
        match self {
            FactorLevels::Numeric { .. } => false,
            FactorLevels::Text { .. } => true,
            FactorLevels::Listed(values) => values.iter().any(|value| matches!(value, Value::Text(_))),
        }
    }
}

/// The names of the design's own columns.
pub struct DesignColumnNames<'a> {
    pub standard: &'a str,
    pub run: &'a str,
    pub center: &'a str,
    pub blocks: &'a str,
}

/// The worksheet with the design in new columns after its last used one: the standard order and
/// the run order (from 1), the point type (1 a corner run, 0 a center point), the block (from 1),
/// and each factor in its own units, named as given.
pub fn add_design_worksheet(
    worksheet: &Worksheet,
    runs: &[DesignRun],
    factors: &[(String, FactorLevels)],
    names: &DesignColumnNames,
) -> Worksheet {
    let number = |value: usize| Some(Value::Number(value as f64));
    let numeric = |name: &str, values: Vec<Option<Value>>| Column { name: name.to_owned(), kind: ColumnType::Numeric, values };
    let mut columns = vec![
        numeric(names.standard, runs.iter().map(|run| number(run.standard + 1)).collect()),
        numeric(names.run, (1..=runs.len()).map(number).collect()),
        numeric(names.center, runs.iter().map(|run| number(usize::from(!run.center))).collect()),
        numeric(names.blocks, runs.iter().map(|run| number(run.block + 1)).collect()),
    ];
    for (j, (name, levels)) in factors.iter().enumerate() {
        let kind = if levels.is_text() { ColumnType::Text } else { ColumnType::Numeric };
        let values = runs.iter().map(|run| levels.value(run.levels.get(j).copied().unwrap_or(0))).collect();
        columns.push(Column { name: name.clone(), kind, values });
    }
    let at = used_column_count(worksheet);
    columns.into_iter().enumerate().fold(worksheet.clone(), |sheet, (j, column)| store_column(&sheet, at + j, column))
}
