//! Definitive screening designs: the conference matrices and the properties Jones and Nachtsheim
//! (Journal of Quality Technology 43, 2011) and Xiao, Lin and Bai (44, 2012) prove of them, checked
//! on every design the dialog can make.

use statlab_data::doe_definitive::{
    CONFERENCE_ORDERS, DEFINITIVE_FACTORS, Definitive, DefinitiveProblem, LEAST_NUMERIC, MOST_FAKE_PAIRS, block_choices, conference_matrix,
    definitive_runs,
};
use statlab_data::doe_design::DesignRun;

fn design(numeric: Vec<bool>) -> Definitive {
    Definitive { numeric, fake_pairs: 0, blocks: 1, centers: 1, randomize: false, seed: 1 }
}

/// Σ over the runs of the product of these factors' levels.
fn moment(runs: &[DesignRun], factors: &[usize]) -> i64 {
    runs.iter().map(|run| factors.iter().map(|&j| i64::from(run.levels[j])).product::<i64>()).sum()
}

/// |A| by Bareiss's elimination, exact in integers.
fn determinant(mut a: Vec<Vec<i128>>) -> i128 {
    let n = a.len();
    let (mut sign, mut last) = (1, 1);
    for k in 0..n.saturating_sub(1) {
        if a[k][k] == 0 {
            let Some(other) = (k + 1..n).find(|&i| a[i][k] != 0) else { return 0 };
            a.swap(k, other);
            sign = -sign;
        }
        for i in k + 1..n {
            for j in k + 1..n {
                a[i][j] = (a[i][j] * a[k][k] - a[i][k] * a[k][j]) / last;
            }
        }
        last = a[k][k];
    }
    sign * a[n - 1][n - 1]
}

#[test]
fn every_conference_matrix_has_orthogonal_columns_and_rows() {
    for m in CONFERENCE_ORDERS {
        let c = conference_matrix(m).unwrap();
        assert_eq!((c.len(), c[0].len()), (m, m));
        for i in 0..m {
            for j in 0..m {
                assert_eq!(c[i][j] == 0, i == j, "order {m}, ({i}, {j})");
                assert!(c[i][j].abs() <= 1);
                let (rows, columns): (i32, i32) = (0..m)
                    .map(|h| (i32::from(c[i][h]) * i32::from(c[j][h]), i32::from(c[h][i]) * i32::from(c[h][j])))
                    .fold((0, 0), |sum, x| (sum.0 + x.0, sum.1 + x.1));
                let expected = if i == j { m as i32 - 1 } else { 0 };
                assert_eq!((rows, columns), (expected, expected), "order {m}, ({i}, {j})");
            }
        }
        // A conference matrix has |det C| = (m − 1)^(m/2).
        if m <= 14 {
            let c: Vec<Vec<i128>> = c.iter().map(|row| row.iter().map(|&v| i128::from(v)).collect()).collect();
            assert_eq!(determinant(c).abs(), (m as i128 - 1).pow(m as u32 / 2), "order {m}");
        }
    }
    // There is none of order 22, and none here of order 2 or an odd one.
    assert!([0, 1, 2, 5, 22, 32].into_iter().all(|m| conference_matrix(m).is_none()));
}

#[test]
fn numeric_factors_have_orthogonal_main_effects_clear_of_everything_of_second_order() {
    for k in DEFINITIVE_FACTORS {
        for fake_pairs in 0..=MOST_FAKE_PAIRS {
            let design = Definitive { fake_pairs, ..design(vec![true; k]) };
            let runs = definitive_runs(&design).unwrap();
            let m = design.order();
            assert!(m >= k + 2 * fake_pairs && m.is_multiple_of(2));
            assert_eq!(runs.len(), 2 * m + 1, "one run more than twice the factors, the fake ones among them");
            assert_eq!(design.left(), 2 * m - k);
            for a in 0..k {
                // Each factor at its middle three times, once in its own pair and once at the center.
                assert_eq!(runs.iter().filter(|run| run.levels[a] == 0).count(), 3);
                assert_eq!(moment(&runs, &[a]), 0);
                for b in 0..k {
                    assert_eq!(moment(&runs, &[a, b]), if a == b { 2 * (m as i64 - 1) } else { 0 });
                    // No main effect is mixed up with a two-factor interaction or a square.
                    for c in b..k {
                        assert_eq!(moment(&runs, &[a, b, c]), 0);
                    }
                }
            }
            // The squares are correlated alike, 1/3 − 1/(m − 1) once centered (Jones and Nachtsheim,
            // 2011): with n = 2m + 1 runs, Σx²ⱼ = 2(m − 1) and Σx²ⱼx²ₖ = 2(m − 2).
            let (n, single, joint) = (runs.len() as f64, 2.0 * (m as f64 - 1.0), 2.0 * (m as f64 - 2.0));
            let correlation = (joint - single * single / n) / (single - single * single / n);
            assert!((correlation - (1.0 / 3.0 - 1.0 / (m as f64 - 1.0))).abs() < 1e-12);
            assert_eq!(moment(&runs, &[0, 0, 1, 1]) as f64, joint);
        }
    }
}

#[test]
fn six_factors_take_thirteen_runs_that_fit_every_square_and_any_two_factors_interaction() {
    let runs = definitive_runs(&design(vec![true; 6])).unwrap();
    assert_eq!(runs.len(), 13);
    let square = |run: &DesignRun, j: usize| i128::from(run.levels[j] * run.levels[j]);
    // The constant and the six squares (the main effects are orthogonal to all of them).
    let columns = |run: &DesignRun| -> Vec<i128> { std::iter::once(1).chain((0..6).map(|j| square(run, j))).collect() };
    let information = |columns: &dyn Fn(&DesignRun) -> Vec<i128>| -> i128 {
        let rows: Vec<Vec<i128>> = runs.iter().map(columns).collect();
        let p = rows[0].len();
        determinant((0..p).map(|a| (0..p).map(|b| rows.iter().map(|row| row[a] * row[b]).sum()).collect()).collect())
    };
    assert!(information(&columns) > 0);
    // The full quadratic model of any two factors, and of any three from 6 factors on.
    for a in 0..6 {
        for b in a + 1..6 {
            for c in b + 1..6 {
                let full = |run: &DesignRun| -> Vec<i128> {
                    let [x, y, z] = [a, b, c].map(|j| i128::from(run.levels[j]));
                    vec![1, x, y, z, x * y, x * z, y * z, x * x, y * y, z * z]
                };
                assert!(information(&full) > 0, "factors {a}, {b} and {c}");
            }
        }
    }
}

#[test]
fn the_learn_articles_design_is_six_factors_with_a_pair_of_fake_ones() {
    let file = include_str!("../../../src/analyses/references/definitive-screening.json");
    let reference: serde_json::Value = serde_json::from_str(file).unwrap();
    let factors: Vec<Vec<i8>> = serde_json::from_value(reference["cases"][0]["input"]["factors"].clone()).unwrap();
    let runs = definitive_runs(&Definitive { fake_pairs: 1, ..design(vec![true; 6]) }).unwrap();
    assert_eq!(runs.len(), 17);
    for (j, own) in factors.iter().enumerate() {
        assert_eq!(runs.iter().map(|run| run.levels[j]).collect::<Vec<_>>(), *own, "factor {j}");
    }
}

#[test]
fn from_six_factors_on_any_three_take_a_full_quadratic_model() {
    for k in [6, 8, 10, 12] {
        let runs = definitive_runs(&design(vec![true; k])).unwrap();
        for a in 0..k {
            for b in a + 1..k {
                for c in b + 1..k {
                    let terms: [&[usize]; 10] = [&[], &[a], &[b], &[c], &[a, a], &[b, b], &[c, c], &[a, b], &[a, c], &[b, c]];
                    let gram = terms.map(|s| terms.map(|t| i128::from(moment(&runs, &[s, t].concat()))).to_vec()).to_vec();
                    assert_ne!(determinant(gram), 0, "{k} factors: {a}, {b} and {c}");
                }
            }
        }
    }
}

#[test]
fn blocks_of_mirrored_pairs_are_clear_of_the_main_effects() {
    for k in [3, 6, 7, 12, 15] {
        let one = design(vec![true; k]);
        for blocks in block_choices(one.order()) {
            for centers in 1..=3 {
                let runs = definitive_runs(&Definitive { blocks, centers, randomize: true, seed: 7, ..one.clone() }).unwrap();
                assert_eq!(runs.len(), 2 * one.order() + blocks * centers);
                for block in 0..blocks {
                    let own: Vec<DesignRun> = runs.iter().filter(|run| run.block == block).cloned().collect();
                    assert_eq!(own.iter().filter(|run| run.center).count(), centers);
                    assert!(own.len() >= 4 + centers);
                    assert!((0..k).all(|j| moment(&own, &[j]) == 0), "{k} factors, block {block}");
                }
                assert!(runs.windows(2).all(|pair| pair[0].block <= pair[1].block));
            }
        }
    }
}

#[test]
fn factors_of_two_levels_take_the_best_signs_and_stay_clear_of_interactions() {
    for (k, categories) in [(4, vec![3]), (6, vec![1]), (6, vec![0, 5]), (7, vec![1, 2, 6]), (8, vec![0, 1, 2, 3]), (10, vec![2, 4, 6, 8])]
    {
        for centers in [1, 2] {
            let numeric: Vec<bool> = (0..k).map(|j| !categories.contains(&j)).collect();
            let plan = Definitive { centers, ..design(numeric) };
            let runs = definitive_runs(&plan).unwrap();
            let m = plan.order();
            assert_eq!(runs.len(), 2 * m + 2 * centers);
            for &j in &categories {
                assert!(runs.iter().all(|run| run.levels[j] != 0));
            }
            for a in 0..k {
                assert_eq!(moment(&runs, &[a]), 0);
                for b in 0..k {
                    for c in b..k {
                        assert_eq!(moment(&runs, &[a, b, c]), 0, "the mirrored pairs cancel every odd product");
                    }
                    // Numeric factors stay orthogonal to each other.
                    if a != b && !categories.contains(&a) && !categories.contains(&b) {
                        assert_eq!(moment(&runs, &[a, b]), 0);
                    }
                }
            }
            // No choice of signs gives a larger determinant for the main effects.
            let conference = conference_matrix(m).unwrap();
            let largest = (0u32..1 << (2 * categories.len()))
                .map(|bits| {
                    let sign = |i: usize| if bits >> i & 1 == 1 { -1 } else { 1 };
                    let place = |j: usize| categories.iter().position(|&c| c == j);
                    let level = |row: usize, j: usize| match (conference[row][j], place(j)) {
                        (0, Some(i)) => sign(i),
                        (x, _) => i128::from(x),
                    };
                    let center = |j: usize| place(j).map_or(0, |i| sign(categories.len() + i));
                    let entry = |a: usize, b: usize| {
                        2 * (0..m).map(|row| level(row, a) * level(row, b)).sum::<i128>() + 2 * centers as i128 * center(a) * center(b)
                    };
                    determinant((0..k).map(|a| (0..k).map(|b| entry(a, b)).collect()).collect())
                })
                .max()
                .unwrap();
            let own = determinant((0..k).map(|a| (0..k).map(|b| i128::from(moment(&runs, &[a, b]))).collect()).collect());
            assert_eq!(own, largest, "{k} factors, {categories:?}");
        }
    }
}

#[test]
fn the_order_is_shuffled_within_blocks_by_the_seed() {
    let plan = Definitive { blocks: 2, ..design(vec![true; 8]) };
    let standard = definitive_runs(&plan).unwrap();
    assert!(standard.iter().enumerate().all(|(i, run)| run.standard == i));
    let shuffled = definitive_runs(&Definitive { randomize: true, seed: 3, ..plan.clone() }).unwrap();
    assert_ne!(standard, shuffled);
    assert_eq!(shuffled, definitive_runs(&Definitive { randomize: true, seed: 3, ..plan.clone() }).unwrap());
    let mut sorted = shuffled.clone();
    sorted.sort_by_key(|run| run.standard);
    assert_eq!(sorted, standard);
}

#[test]
fn refuses_what_it_cannot_make() {
    let six = design(vec![true; 6]);
    let problem = |plan: Definitive| definitive_runs(&plan).unwrap_err();
    assert_eq!(problem(design(vec![true; 2])), DefinitiveProblem::Factors);
    assert_eq!(problem(design(vec![true; 25])), DefinitiveProblem::Factors);
    assert_eq!(problem(design([vec![true; LEAST_NUMERIC - 1], vec![false; 3]].concat())), DefinitiveProblem::Numeric);
    assert_eq!(problem(Definitive { fake_pairs: 4, ..six.clone() }), DefinitiveProblem::FakePairs);
    assert_eq!(problem(Definitive { blocks: 4, ..six.clone() }), DefinitiveProblem::Blocks);
    assert_eq!(problem(Definitive { blocks: 0, ..six.clone() }), DefinitiveProblem::Blocks);
    assert_eq!(problem(Definitive { centers: 0, ..six.clone() }), DefinitiveProblem::Centers);
    assert_eq!(problem(Definitive { centers: 51, ..six }), DefinitiveProblem::Centers);
}
