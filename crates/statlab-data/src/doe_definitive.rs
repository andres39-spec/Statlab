//! Definitive screening designs (Jones and Nachtsheim, 2011): Stat › DOE › Screening design ›
//! Create definitive screening design.
//!
//! - A conference matrix C of order m has 0 on its diagonal, ±1 elsewhere and C′C = (m − 1)I. The
//!   design is C, its mirror image −C and a run at the center: 2m + 1 runs for m factors of three
//!   levels (Xiao, Lin and Bai, 2012). Its columns are orthogonal, and since each run has its
//!   mirror image, no main effect is mixed up with any two-factor interaction or square.
//! - C is Paley's, from the squares of the field of q = m − 1 elements, or, for m = 16, a skew
//!   one doubled. There is none of order 22, since 21 is not a sum of two squares.
//! - Fewer factors than m leave columns out: these "fake factors" keep the design's properties and
//!   give the error degrees of freedom of its own. An odd number of factors always has one.
//! - A factor of two levels has its zeros set to ±1, opposite in each mirrored pair, and the runs
//!   at the center come in mirrored pairs too, as Jones and Nachtsheim (2013) augment the design;
//!   the signs are those with the largest determinant for the main effects.
//! - Blocks are made of whole mirrored pairs with runs at the center of their own (Jones and
//!   Nachtsheim, 2016), which keeps them clear of the main effects.

use statlab_core::random::{Random, create_random};

use crate::doe_design::{DesignRun, MOST_CENTER_POINTS, shuffle};

/// The factors a definitive screening design may have.
pub const DEFINITIVE_FACTORS: std::ops::RangeInclusive<usize> = 3..=24;

/// The orders with a conference matrix here.
pub const CONFERENCE_ORDERS: [usize; 13] = [4, 6, 8, 10, 12, 14, 16, 18, 20, 24, 26, 28, 30];

/// The most pairs of fake factors a design may be given.
pub const MOST_FAKE_PAIRS: usize = 3;

/// The least factors of three levels: with fewer, a two-level design does as much in fewer runs.
pub const LEAST_NUMERIC: usize = 3;

/// The field of q = p^e elements: each element the base-p digits of its number, the coefficients
/// of a polynomial in x, and x^e as a polynomial of lower degree.
fn field(q: usize) -> Option<(usize, usize, &'static [usize])> {
    match q {
        3 | 5 | 7 | 11 | 13 | 17 | 19 | 23 | 29 => Some((q, 1, &[])),
        // x² = 2 has no root modulo 3 or 5, nor x³ = x + 2 modulo 3.
        9 => Some((3, 2, &[2, 0])),
        25 => Some((5, 2, &[2, 0])),
        27 => Some((3, 3, &[2, 1, 0])),
        _ => None,
    }
}

/// χ(a − b) for every two elements of the field: 1 for a square, −1 for no square, 0 for none.
fn quadratic_characters(q: usize) -> Option<Vec<Vec<i8>>> {
    let (p, e, power) = field(q)?;
    let digits = |mut a: usize| -> Vec<usize> {
        (0..e)
            .map(|_| {
                let digit = a % p;
                a /= p;
                digit
            })
            .collect()
    };
    let number = |digits: &[usize]| digits.iter().rev().fold(0, |sum, digit| sum * p + digit);
    let times = |a: &[usize], b: &[usize]| -> Vec<usize> {
        let mut product = vec![0; 2 * e - 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                product[i + j] = (product[i + j] + x * y) % p;
            }
        }
        for degree in (e..2 * e - 1).rev() {
            let lead = product[degree];
            for (i, c) in power.iter().enumerate() {
                product[degree - e + i] = (product[degree - e + i] + lead * c) % p;
            }
        }
        product.truncate(e);
        product
    };
    let mut character = vec![-1i8; q];
    character[0] = 0;
    for a in 1..q {
        let a = digits(a);
        character[number(&times(&a, &a))] = 1;
    }
    let less = |a: usize, b: usize| -> usize {
        let (a, b) = (digits(a), digits(b));
        number(&a.iter().zip(&b).map(|(x, y)| (x + p - y) % p).collect::<Vec<_>>())
    };
    Some((0..q).map(|a| (0..q).map(|b| character[less(a, b)]).collect()).collect())
}

/// A conference matrix of order m: Paley's from the field of m − 1 elements, symmetric when
/// m − 1 leaves 1 on division by 4 and skew when it leaves 3; or a skew one S of order m/2
/// doubled, [[S, S + I], [S − I, −S]].
pub fn conference_matrix(m: usize) -> Option<Vec<Vec<i8>>> {
    if m == 16 {
        let half = conference_matrix(8)?;
        let one = |i: usize, j: usize| i8::from(i == j);
        return Some(
            (0..16)
                .map(|i| {
                    (0..16)
                        .map(|j| {
                            let (a, b) = (i % 8, j % 8);
                            match (i < 8, j < 8) {
                                (true, true) => half[a][b],
                                (true, false) => half[a][b] + one(a, b),
                                (false, true) => half[a][b] - one(a, b),
                                (false, false) => -half[a][b],
                            }
                        })
                        .collect()
                })
                .collect(),
        );
    }
    let q = m.checked_sub(1)?;
    let characters = quadratic_characters(q)?;
    let edge = if q % 4 == 1 { 1 } else { -1 };
    Some(
        (0..m)
            .map(|i| {
                (0..m)
                    .map(|j| match (i, j) {
                        (0, 0) => 0,
                        (0, _) => 1,
                        (_, 0) => edge,
                        _ => characters[i - 1][j - 1],
                    })
                    .collect()
            })
            .collect(),
    )
}

/// What is asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definitive {
    /// Each factor: `true` for a number, run at three levels, `false` for one of two levels.
    pub numeric: Vec<bool>,
    /// Pairs of fake factors beyond the least the design needs, four more runs each.
    pub fake_pairs: usize,
    pub blocks: usize,
    /// The runs at the center of each block, or, with a factor of two levels, the pairs of them.
    pub centers: usize,
    pub randomize: bool,
    pub seed: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefinitiveProblem {
    Factors,
    /// Fewer numeric factors than `LEAST_NUMERIC`.
    Numeric,
    FakePairs,
    Blocks,
    Centers,
}

impl Definitive {
    /// The conference matrix's order: the least there is for the factors and the fake pairs.
    pub fn order(&self) -> usize {
        let wanted = self.numeric.len() + 2 * self.fake_pairs;
        CONFERENCE_ORDERS.into_iter().find(|&m| m >= wanted).unwrap_or(0)
    }

    fn has_categories(&self) -> bool {
        self.numeric.contains(&false)
    }

    /// The runs at the center in each block.
    pub fn block_centers(&self) -> usize {
        self.centers * if self.has_categories() { 2 } else { 1 }
    }

    /// The runs in all.
    pub fn runs(&self) -> usize {
        2 * self.order() + self.blocks * self.block_centers()
    }

    /// The error's degrees of freedom once the constant, the blocks and every main effect are
    /// fitted.
    pub fn left(&self) -> usize {
        self.runs().saturating_sub(self.blocks + self.numeric.len())
    }

    pub fn check(&self) -> Result<(), DefinitiveProblem> {
        if !DEFINITIVE_FACTORS.contains(&self.numeric.len()) {
            return Err(DefinitiveProblem::Factors);
        }
        if self.numeric.iter().filter(|numeric| **numeric).count() < LEAST_NUMERIC {
            return Err(DefinitiveProblem::Numeric);
        }
        if self.fake_pairs > MOST_FAKE_PAIRS || self.order() == 0 {
            return Err(DefinitiveProblem::FakePairs);
        }
        if !block_choices(self.order()).contains(&self.blocks) {
            return Err(DefinitiveProblem::Blocks);
        }
        if !(1..=MOST_CENTER_POINTS).contains(&self.centers) {
            return Err(DefinitiveProblem::Centers);
        }
        Ok(())
    }
}

/// The blocks a design of this order may have: at least two mirrored pairs in each.
pub fn block_choices(order: usize) -> Vec<usize> {
    (1..=(order / 2).min(8)).collect()
}

/// ln |M| of a symmetric matrix, by Cholesky's factor (−∞ when it is not positive definite).
fn log_determinant(mut m: Vec<Vec<f64>>) -> f64 {
    let k = m.len();
    let mut total = 0.0;
    for j in 0..k {
        let pivot = m[j][j] - (0..j).map(|h| m[j][h] * m[j][h]).sum::<f64>();
        if pivot <= 1e-9 {
            return f64::NEG_INFINITY;
        }
        total += pivot.ln();
        let root = pivot.sqrt();
        for i in j + 1..k {
            m[i][j] = (m[i][j] - (0..j).map(|h| m[i][h] * m[j][h]).sum::<f64>()) / root;
        }
        m[j][j] = root;
    }
    total
}

/// The signs a design's two-level factors take: in the pair where each one's column of C is 0, and
/// in the pair of runs at the center.
struct Signs {
    pair: Vec<i8>,
    center: Vec<i8>,
}

/// The design's half: each row of C for the factors, with the signs in the zeros of those of two
/// levels.
fn half(design: &Definitive, conference: &[Vec<i8>], signs: &Signs) -> Vec<Vec<i8>> {
    let fill = |j: usize, value: i8| if value == 0 && !design.numeric[j] { signs.pair[j] } else { value };
    conference.iter().map(|row| (0..design.numeric.len()).map(|j| fill(j, row[j])).collect()).collect()
}

/// ln |D′D| of the main effects: every row counts twice, for its mirror image.
fn worth(design: &Definitive, conference: &[Vec<i8>], signs: &Signs) -> f64 {
    let k = design.numeric.len();
    let rows = half(design, conference, signs);
    let pairs = (design.blocks * design.centers) as f64;
    let center = |j: usize| if design.numeric[j] { 0.0 } else { f64::from(signs.center[j]) };
    let entry =
        |a: usize, b: usize| 2.0 * rows.iter().map(|row| f64::from(row[a] * row[b])).sum::<f64>() + 2.0 * pairs * center(a) * center(b);
    log_determinant((0..k).map(|a| (0..k).map(|b| entry(a, b)).collect()).collect())
}

/// The signs with the largest determinant that turning them over one at a time reaches from several
/// starts.
fn best_signs(design: &Definitive, conference: &[Vec<i8>]) -> Signs {
    let k = design.numeric.len();
    let mut best = Signs { pair: vec![1; k], center: vec![1; k] };
    if !design.has_categories() {
        return best;
    }
    let two: Vec<usize> = (0..k).filter(|&j| !design.numeric[j]).collect();
    let mut most = f64::NEG_INFINITY;
    let mut random = create_random(1);
    for start in 0..12 {
        let mut signs = Signs { pair: vec![1; k], center: vec![1; k] };
        if start > 0 {
            for &j in &two {
                signs.pair[j] = if random.next() < 0.5 { -1 } else { 1 };
                signs.center[j] = if random.next() < 0.5 { -1 } else { 1 };
            }
        }
        let mut now = worth(design, conference, &signs);
        for _ in 0..20 {
            let before = now;
            for &j in &two {
                for turn in 0..2 {
                    let sign = if turn == 0 { &mut signs.pair[j] } else { &mut signs.center[j] };
                    *sign = -*sign;
                    let turned = worth(design, conference, &signs);
                    if turned > now + 1e-9 {
                        now = turned;
                    } else {
                        let sign = if turn == 0 { &mut signs.pair[j] } else { &mut signs.center[j] };
                        *sign = -*sign;
                    }
                }
            }
            if now <= before + 1e-9 {
                break;
            }
        }
        if now > most + 1e-9 {
            most = now;
            best = signs;
        }
    }
    best
}

/// The design's runs, in blocks: each block's mirrored pairs, a run and then its mirror image, and
/// its runs at the center; the runs shuffled within each block when asked.
pub fn definitive_runs(design: &Definitive) -> Result<Vec<DesignRun>, DefinitiveProblem> {
    design.check()?;
    let m = design.order();
    let conference = conference_matrix(m).ok_or(DefinitiveProblem::FakePairs)?;
    let signs = best_signs(design, &conference);
    let rows = half(design, &conference, &signs);
    let mirrored = |levels: &[i8]| levels.iter().map(|level| -level).collect::<Vec<i8>>();
    let center: Vec<i8> = design.numeric.iter().zip(&signs.center).map(|(numeric, sign)| if *numeric { 0 } else { *sign }).collect();
    let mut runs: Vec<DesignRun> = Vec::with_capacity(design.runs());
    let mut add = |block: usize, center: bool, levels: Vec<i8>| {
        let standard = runs.len();
        runs.push(DesignRun { standard, block, center, levels });
    };
    for block in 0..design.blocks {
        // The first blocks take the pairs left over.
        let from = |block: usize| block * (m / design.blocks) + block.min(m % design.blocks);
        for row in &rows[from(block)..from(block + 1)] {
            add(block, false, row.clone());
            add(block, false, mirrored(row));
        }
        for _ in 0..design.centers {
            add(block, true, center.clone());
            if design.has_categories() {
                add(block, true, mirrored(&center));
            }
        }
    }
    if design.randomize {
        let mut random = create_random(design.seed);
        runs.chunk_by_mut(|a, b| a.block == b.block).for_each(|block| shuffle(block, &mut random));
    }
    Ok(runs)
}
