//! Create 2-level factorial design and Create Plackett-Burman design: each useful fraction run for
//! run as the NIST/SEMATECH e-Handbook's design files print it (src/analyses/references/nist/designs/,
//! section 5.3.3.4.7), its resolution and aliases, the blocks, the layout and the worksheet.

use statlab_data::doe_design::{
    DesignColumnNames, FactorLevels, Layout, LayoutProblem, MOST_FACTORIAL_FACTORS, PB_RUNS, TwoLevel, add_design_worksheet, block_choices,
    effect_name, factor_letters, factorial_runs, factorial_splits, general_runs, order, plackett_burman, plackett_burman_runs,
};
use statlab_data::worksheet::{ColumnType, Value, Worksheet, used_column_count};

/// A NIST design file: its factors, runs, stated resolution and design matrix.
struct Nist {
    k: usize,
    runs: usize,
    resolution: usize,
    matrix: Vec<Vec<i8>>,
    text: String,
}

fn nist(name: &str) -> Nist {
    let path = format!("{}/../../src/analyses/references/nist/designs/{name}.txt", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let number = |label: &str| -> usize {
        let line = text.lines().find(|line| line.contains(label)).unwrap();
        line.split('=').nth(1).unwrap().split_whitespace().next().unwrap().parse().unwrap()
    };
    let (k, runs, resolution) = (number("NUMBER OF FACTORS"), number("NUMBER OF OBSERVATIONS"), number("RESOLUTION"));
    let matrix: Vec<Vec<i8>> = text
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>())
        .filter(|cells| cells.len() == k && cells.iter().all(|c| *c == "+1" || *c == "-1"))
        .map(|cells| cells.iter().map(|c| if *c == "+1" { 1 } else { -1 }).collect())
        .collect();
    assert_eq!(matrix.len(), runs, "{name}");
    Nist { k, runs, resolution, matrix, text }
}

const FILES: [&str; 28] = [
    "2to3m1", "2to4m1", "2to5m1", "2to5m2", "2to6m1", "2to6m2", "2to6m3", "2to7m1", "2to7m2", "2to7m3", "2to7m4", "2to8m1", "2to8m2",
    "2to8m3", "2to8m4", "2to9m2", "2to9m3", "2to9m4", "2to9m5", "2to10m3", "2to10m4", "2to10m5", "2to10m6", "2to11m4", "2to11m5",
    "2to11m6", "2to11m7", "2to15m11",
];

#[test]
fn every_useful_fraction_is_the_e_handbooks_design_run_for_run() {
    for name in FILES {
        let reference = nist(name);
        let design = TwoLevel::of(reference.k, reference.runs).unwrap_or_else(|| panic!("{name}"));
        assert_eq!(design.runs(), reference.runs, "{name}");
        assert_eq!(design.resolution(), Some(reference.resolution), "{name}");
        let rows: Vec<Vec<i8>> = (0..design.runs()).map(|i| design.run(i)).collect();
        if name == "2to15m11" {
            // The e-Handbook's saturated 16-run design takes the same 15 columns in another order.
            let mut ours: Vec<Vec<i8>> = (0..15).map(|j| rows.iter().map(|r| r[j]).collect()).collect();
            let mut theirs: Vec<Vec<i8>> = (0..15).map(|j| reference.matrix.iter().map(|r| r[j]).collect()).collect();
            ours.sort();
            theirs.sort();
            assert_eq!(ours, theirs, "{name}");
        } else {
            assert_eq!(rows, reference.matrix, "{name}");
        }
    }
}

#[test]
fn the_defining_relation_of_the_2_8_4_design_is_the_e_handbooks() {
    let reference = nist("2to8m4");
    let design = TwoLevel::of(8, 16).unwrap();
    let letters: Vec<String> = (1..=8).map(|j| j.to_string()).collect();
    let mut ours: Vec<String> = design.words().iter().map(|&w| effect_name(w, &letters)).collect();
    // DEFINING RELATION = I = 2345 = 1346 = … = 12345678, over four lines.
    let start = reference.text.find("DEFINING RELATION").unwrap();
    let block: String = reference.text[start..].lines().take(4).collect::<Vec<_>>().join(" ");
    let mut theirs: Vec<String> =
        block.split(['=', ' ']).filter(|w| !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit())).map(str::to_owned).collect();
    ours.sort();
    theirs.sort();
    assert_eq!(ours, theirs);
    assert_eq!(theirs.len(), 15);
}

#[test]
fn the_alias_chains_of_the_2_7_3_design_are_the_e_handbooks() {
    // Each line "12 + 35 + 67 + HIGHER INTERACTIONS" and "1 + 235 + 267 + 347 + 456 + …".
    let reference = nist("2to7m3");
    let design = TwoLevel::of(7, 16).unwrap();
    let letters: Vec<String> = (1..=7).map(|j| j.to_string()).collect();
    let ours: Vec<Vec<String>> =
        design.alias_chains(2, 3).iter().map(|chain| chain.iter().map(|&e| effect_name(e, &letters)).collect()).collect();
    let mut checked = 0;
    for line in reference.text.lines() {
        let Some(chain) = line.split("HIGHER").next().filter(|_| line.contains("HIGHER INTERACTIONS")) else { continue };
        let effects: Vec<String> = chain
            .split('+')
            .map(|s| s.split_whitespace().last().unwrap_or("").to_owned())
            .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
            .collect();
        let mut theirs = effects.clone();
        theirs.sort();
        let found = ours.iter().any(|chain| {
            let mut mine = chain.clone();
            mine.sort();
            mine == theirs
        });
        assert!(found, "{line}");
        checked += 1;
    }
    assert!(checked >= 28, "{checked}");
    // The main effects' chains lead, then the two-factor interactions', seven and seven.
    assert_eq!(ours.len(), 14);
    assert_eq!(ours[0], ["1", "235", "267", "347", "456"]);
    assert_eq!(ours[7], ["12", "35", "67"]);
}

#[test]
fn offers_the_full_factorial_and_the_catalogued_fractions() {
    assert_eq!(TwoLevel::run_choices(2), [4]);
    assert_eq!(TwoLevel::run_choices(4), [8, 16]);
    assert_eq!(TwoLevel::run_choices(7), [8, 16, 32, 64, 128]);
    assert_eq!(TwoLevel::run_choices(11), [16, 32, 64, 128, 2048]);
    assert_eq!(TwoLevel::run_choices(15), [16, 32768]);
    assert!(TwoLevel::of(16, 16).is_none());
    assert!(TwoLevel::of(5, 4).is_none());
    for k in 2..=MOST_FACTORIAL_FACTORS {
        for runs in TwoLevel::run_choices(k) {
            let design = TwoLevel::of(k, runs).unwrap();
            // Every column balanced and every pair orthogonal.
            let rows: Vec<Vec<i8>> = (0..runs).map(|i| design.run(i)).collect();
            for a in 0..k {
                assert_eq!(rows.iter().map(|r| i32::from(r[a])).sum::<i32>(), 0, "{k} {runs}");
                for b in a + 1..k {
                    assert_eq!(rows.iter().map(|r| i32::from(r[a] * r[b])).sum::<i32>(), 0, "{k} {runs}");
                }
            }
        }
    }
    // 12 to 15 factors in 16 runs are resolution III, and the full factorial has no words.
    assert_eq!(TwoLevel::of(13, 16).unwrap().resolution(), Some(3));
    assert_eq!(TwoLevel::full(5).resolution(), None);
}

#[test]
fn names_the_factors_without_i() {
    assert_eq!(factor_letters(10), ["A", "B", "C", "D", "E", "F", "G", "H", "J", "K"]);
    let many = factor_letters(47);
    assert_eq!(many[24], "Z");
    assert_eq!(many[25], "AA");
    assert_eq!(many[46], "AW");
}

#[test]
fn the_learn_articles_half_fraction_aliases_its_effects_in_pairs() {
    // Factorial design's worked example: 2^(4−1), D = ABC, I = ABCD.
    let design = TwoLevel::of(4, 8).unwrap();
    let letters = factor_letters(4);
    let words: Vec<String> = design.words().iter().map(|&w| effect_name(w, &letters)).collect();
    assert_eq!(words, ["ABCD"]);
    let chains: Vec<String> = design
        .alias_chains(2, 3)
        .iter()
        .map(|chain| chain.iter().map(|&e| effect_name(e, &letters)).collect::<Vec<_>>().join(" + "))
        .collect();
    assert_eq!(chains, ["A + BCD", "B + ACD", "C + ABD", "D + ABC", "AB + CD", "AC + BD", "AD + BC"]);
}

#[test]
fn confounds_blocks_with_the_highest_order_effects_it_can() {
    let letters = factor_letters(5);
    let name = |w: u32| effect_name(w, &letters);
    // A 2^3 in two blocks gives ABC to the blocks; in four, three two-factor interactions.
    let full3 = TwoLevel::full(3);
    assert_eq!(full3.block_generators(1).unwrap().iter().map(|&w| name(w)).collect::<Vec<_>>(), ["ABC"]);
    let four = full3.block_generators(2).unwrap();
    assert_eq!(four.len(), 2);
    assert!(order(four[0]) == 2 && order(four[1]) == 2 && order(four[0] ^ four[1]) == 2);
    // A 2^4 in four blocks: two three-factor interactions and their two-factor product.
    let full4 = TwoLevel::full(4);
    let four = full4.block_generators(2).unwrap();
    let mut orders = vec![order(four[0]), order(four[1]), order(four[0] ^ four[1])];
    orders.sort_unstable();
    assert_eq!(orders, [2, 3, 3]);
    // A resolution III fraction of 8 runs has no effect free of main effects for 8 blocks.
    assert!(TwoLevel::of(5, 8).unwrap().block_generators(3).is_none());
    assert_eq!(factorial_splits(&TwoLevel::of(4, 8).unwrap()), [2, 4]);
    assert_eq!(block_choices(1, &[2, 4]), [1, 2, 4]);
    assert_eq!(block_choices(3, &[2]), [1, 3, 6]);
    // The 2^4-1 design's block effect for two blocks is a two-factor interaction's column.
    let half = TwoLevel::of(4, 8).unwrap();
    let block = half.block_generators(1).unwrap()[0];
    assert_eq!(order(half.lowest_alias(block).unwrap()), 2);
    // D's column, ABC in the base design, estimates D first.
    assert_eq!(name(half.lowest_alias(0b111).unwrap()), "D");
    // Replicates of more than 128 runs are not split.
    assert_eq!(factorial_splits(&TwoLevel::full(7)), [2, 4, 8]);
    assert!(factorial_splits(&TwoLevel::full(8)).is_empty());
}

/// For every catalog design of up to 64 runs split into 2, 4 or 8 blocks, the block effects
/// confound as few two-factor interactions as any choice with the main effects clear, found by
/// trying every set of columns (the gate review found 10 factors in 32 runs confounding 5 where 2
/// would do).
#[test]
fn blocks_confound_the_fewest_two_factor_interactions_possible() {
    for runs in [8usize, 16, 32, 64] {
        for k in 3..=15 {
            let Some(design) = TwoLevel::of(k, runs) else { continue };
            let (mut mains, mut pairs) = (vec![0usize; runs], vec![0usize; runs]);
            for effect in 1u32..1 << k {
                match order(effect) {
                    1 => mains[design.repr(effect) as usize] += 1,
                    2 => pairs[design.repr(effect) as usize] += 1,
                    _ => {}
                }
            }
            let span = |gens: &[u32]| -> Vec<u32> {
                (1u32..1 << gens.len()).map(|s| (0..gens.len()).filter(|g| s >> g & 1 == 1).fold(0, |acc, g| acc ^ gens[g])).collect()
            };
            let confounded = |gens: &[u32]| -> Option<usize> {
                let effects = span(gens);
                (effects.iter().all(|&e| e != 0 && mains[e as usize] == 0)).then(|| effects.iter().map(|&e| pairs[e as usize]).sum())
            };
            let columns: Vec<u32> = (1..runs as u32).collect();
            for m in 1..=3usize {
                let Some(gens) = design.block_generators(m) else { continue };
                let ours = confounded(&gens).expect("main effects clear of the blocks");
                let mut fewest = usize::MAX;
                let c = columns.len();
                for i in 0..c {
                    if m == 1 {
                        fewest = fewest.min(confounded(&[columns[i]]).unwrap_or(usize::MAX));
                        continue;
                    }
                    for j in i + 1..c {
                        if m == 2 {
                            fewest = fewest.min(confounded(&[columns[i], columns[j]]).unwrap_or(usize::MAX));
                            continue;
                        }
                        for l in j + 1..c {
                            fewest = fewest.min(confounded(&[columns[i], columns[j], columns[l]]).unwrap_or(usize::MAX));
                        }
                    }
                }
                assert_eq!(ours, fewest, "{k} factors in {runs} runs, {} blocks", 1 << m);
            }
        }
    }
}

fn layout(replicates: usize, blocks: usize, center_points: usize, randomize: bool) -> Layout {
    Layout { replicates, blocks, center_points, randomize, seed: 20261221 }
}

#[test]
fn lays_out_replicates_blocks_and_center_points_in_standard_order() {
    let design = TwoLevel::full(3);
    // Two blocks confounded with ABC: the runs where ABC is low, then high, each with its center points.
    let runs = factorial_runs(&design, &layout(1, 2, 2, false)).unwrap();
    assert_eq!(runs.len(), 12);
    let blocks: Vec<usize> = runs.iter().map(|r| r.block).collect();
    assert_eq!(blocks, [0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1]);
    for run in &runs {
        let abc: i8 = run.levels.iter().product();
        if run.center {
            assert!(run.levels.iter().all(|&l| l == 0));
        } else {
            assert_eq!(abc, if run.block == 0 { -1 } else { 1 });
        }
    }
    assert_eq!(runs.iter().filter(|r| r.center).count(), 4);
    assert_eq!(runs.iter().map(|r| r.standard).collect::<Vec<_>>(), (0..12).collect::<Vec<_>>());
    // Replicates as blocks, center points in each.
    let runs = factorial_runs(&design, &layout(2, 2, 1, false)).unwrap();
    assert_eq!(runs.len(), 18);
    assert!(runs[8].center);
    assert_eq!(runs[9].block, 1);
    // One block: the center points at the very end.
    let runs = factorial_runs(&design, &layout(2, 1, 3, false)).unwrap();
    assert_eq!(runs.len(), 19);
    assert!(runs[16..].iter().all(|r| r.center) && runs[..16].iter().all(|r| !r.center));
    assert_eq!(runs[8].levels, runs[0].levels);
    // Two replicates, each in two blocks.
    let runs = factorial_runs(&design, &layout(2, 4, 0, false)).unwrap();
    assert_eq!(runs.iter().map(|r| r.block).collect::<Vec<_>>(), [0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3]);
    assert_eq!(factorial_runs(&design, &layout(2, 3, 0, false)), Err(LayoutProblem::Blocks));
    assert_eq!(factorial_runs(&design, &layout(0, 1, 0, false)), Err(LayoutProblem::Replicates));
    assert_eq!(factorial_runs(&design, &layout(1, 1, 51, false)), Err(LayoutProblem::CenterPoints));
    assert_eq!(factorial_runs(&TwoLevel::full(15), &layout(4, 1, 0, false)), Err(LayoutProblem::TooManyRuns));
}

#[test]
fn shuffles_the_runs_within_their_blocks_from_the_seed() {
    let design = TwoLevel::of(5, 16).unwrap();
    let a = factorial_runs(&design, &layout(2, 2, 2, true)).unwrap();
    let b = factorial_runs(&design, &layout(2, 2, 2, true)).unwrap();
    assert_eq!(a, b);
    let standard = factorial_runs(&design, &layout(2, 2, 2, false)).unwrap();
    assert_ne!(a, standard);
    // Same runs, each block kept together and in order.
    let mut sorted = a.clone();
    sorted.sort_by_key(|r| r.standard);
    assert_eq!(sorted, standard);
    assert!(a.windows(2).all(|w| w[0].block <= w[1].block));
}

#[test]
fn every_plackett_burman_design_is_orthogonal_and_balanced() {
    for n in PB_RUNS {
        let rows = plackett_burman(n).unwrap();
        assert_eq!(rows.len(), n);
        assert!(rows.iter().all(|r| r.len() == n - 1), "{n}");
        for a in 0..n - 1 {
            assert_eq!(rows.iter().map(|r| i32::from(r[a])).sum::<i32>(), 0, "{n} {a}");
            for b in a + 1..n - 1 {
                assert_eq!(rows.iter().map(|r| i32::from(r[a] * r[b])).sum::<i32>(), 0, "{n} {a} {b}");
            }
        }
        // The last run has every factor low.
        assert!(rows[n - 1].iter().all(|&v| v == -1), "{n}");
    }
    assert!(plackett_burman(16).is_none());
    // The cyclic designs: each run is the one before it moved one place to the right.
    for n in [12, 20, 24, 36, 44] {
        let rows = plackett_burman(n).unwrap();
        let m = n - 1;
        for i in 1..m {
            assert!((0..m).all(|j| rows[i][(j + 1) % m] == rows[i - 1][j]), "{n} {i}");
        }
    }
    assert_eq!(plackett_burman(12).unwrap()[0], [1, 1, -1, 1, 1, 1, -1, -1, -1, 1, -1]);
    let runs = plackett_burman_runs(12, 7, &layout(1, 1, 0, false)).unwrap();
    assert_eq!(runs.len(), 12);
    assert!(runs.iter().all(|r| r.levels.len() == 7));
    assert_eq!(plackett_burman_runs(12, 12, &layout(1, 1, 0, false)), Err(LayoutProblem::TooManyRuns));
}

#[test]
fn writes_the_design_into_new_columns() {
    let mut worksheet = Worksheet::default();
    worksheet = statlab_data::operations::store_column(
        &worksheet,
        0,
        statlab_data::worksheet::Column { name: "Notes".into(), kind: ColumnType::Text, values: vec![Some(Value::Text("x".into()))] },
    );
    let design = TwoLevel::of(4, 8).unwrap();
    let runs = factorial_runs(&design, &layout(1, 1, 3, false)).unwrap();
    let factors = vec![
        ("Temperature".to_owned(), FactorLevels::Numeric { low: 60.0, high: 80.0 }),
        ("Time".to_owned(), FactorLevels::Numeric { low: 20.0, high: 40.0 }),
        ("Pressure".to_owned(), FactorLevels::Numeric { low: 2.0, high: 4.0 }),
        ("Bead".to_owned(), FactorLevels::Numeric { low: 2.0, high: 3.0 }),
    ];
    let names = DesignColumnNames { standard: "StdOrder", run: "RunOrder", center: "CenterPt", blocks: "Blocks" };
    let sheet = add_design_worksheet(&worksheet, &runs, &factors, &names);
    assert_eq!(used_column_count(&sheet), 9);
    let column = |j: usize| -> Vec<Option<f64>> {
        sheet.columns[j].values.iter().map(|v| if let Some(Value::Number(x)) = v { Some(*x) } else { None }).collect()
    };
    assert_eq!(sheet.columns[1].name, "StdOrder");
    assert_eq!(column(3), [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0].map(Some));
    assert_eq!(column(5)[..3], [Some(60.0), Some(80.0), Some(60.0)]);
    // Bead width D = ABC: low, high, high, low…, and its midpoint at the center.
    assert_eq!(column(8), [2.0, 3.0, 3.0, 2.0, 3.0, 2.0, 2.0, 3.0, 2.5, 2.5, 2.5].map(Some));
    // A text factor writes its two levels.
    let runs = factorial_runs(&TwoLevel::full(2), &layout(1, 1, 0, false)).unwrap();
    let factors = vec![
        ("Supplier".to_owned(), FactorLevels::Text { low: "North".into(), high: "South".into() }),
        ("Speed".to_owned(), FactorLevels::Numeric { low: -1.0, high: 1.0 }),
    ];
    let sheet = add_design_worksheet(&Worksheet::default(), &runs, &factors, &names);
    assert_eq!(sheet.columns[4].kind, ColumnType::Text);
    assert_eq!(sheet.columns[4].values[1], Some(Value::Text("South".into())));
}

#[test]
fn a_general_factorial_runs_every_combination_with_the_last_factor_fastest() {
    let runs = general_runs(&[3, 2], &layout(1, 1, 0, false)).unwrap();
    let levels: Vec<Vec<i8>> = runs.iter().map(|run| run.levels.clone()).collect();
    assert_eq!(levels, [[0, 0], [0, 1], [1, 0], [1, 1], [2, 0], [2, 1]]);
    assert!(runs.iter().all(|run| run.block == 0 && !run.center));
    // Two replicates as two blocks, each shuffled within itself.
    let runs = general_runs(&[2, 3, 4], &layout(2, 2, 0, true)).unwrap();
    assert_eq!(runs.len(), 48);
    for block in 0..2 {
        let mut standard: Vec<usize> = runs.iter().filter(|run| run.block == block).map(|run| run.standard).collect();
        assert!(runs[block * 24..(block + 1) * 24].iter().all(|run| run.block == block));
        standard.sort_unstable();
        assert_eq!(standard, (block * 24..(block + 1) * 24).collect::<Vec<_>>());
    }
    assert_ne!(runs.iter().map(|run| run.standard).collect::<Vec<_>>(), (0..48).collect::<Vec<_>>());
    // The same seed, the same order.
    assert_eq!(runs, general_runs(&[2, 3, 4], &layout(2, 2, 0, true)).unwrap());
}

#[test]
fn a_general_factorial_refuses_what_it_cannot_lay_out() {
    assert_eq!(general_runs(&[3], &layout(1, 1, 0, false)), Err(LayoutProblem::TooManyRuns));
    assert_eq!(general_runs(&[3, 1], &layout(1, 1, 0, false)), Err(LayoutProblem::TooManyRuns));
    assert_eq!(general_runs(&[3, 101], &layout(1, 1, 0, false)), Err(LayoutProblem::TooManyRuns));
    assert_eq!(general_runs(&[3, 2], &layout(1, 1, 1, false)), Err(LayoutProblem::CenterPoints));
    assert_eq!(general_runs(&[3, 2], &layout(2, 4, 0, false)), Err(LayoutProblem::Blocks));
    assert_eq!(general_runs(&[3, 2], &layout(51, 1, 0, false)), Err(LayoutProblem::Replicates));
    // 100⁴ combinations overflow nothing and are too many.
    assert_eq!(general_runs(&[100; 15], &layout(1, 1, 0, false)), Err(LayoutProblem::TooManyRuns));
    assert_eq!(general_runs(&[100, 100, 10], &layout(1, 1, 0, false)).map(|runs| runs.len()), Ok(100_000));
    assert_eq!(general_runs(&[100, 100, 10], &layout(2, 1, 0, false)), Err(LayoutProblem::TooManyRuns));
}

#[test]
fn writes_a_general_factorials_listed_levels() {
    let runs = general_runs(&[3, 2], &layout(1, 1, 0, false)).unwrap();
    let factors = vec![
        ("Temp".to_owned(), FactorLevels::Listed(vec![Value::Number(150.0), Value::Number(175.0), Value::Number(200.0)])),
        ("Supplier".to_owned(), FactorLevels::Listed(vec![Value::Text("North".into()), Value::Text("South".into())])),
    ];
    let names = DesignColumnNames { standard: "StdOrder", run: "RunOrder", center: "PtType", blocks: "Blocks" };
    let sheet = add_design_worksheet(&Worksheet::default(), &runs, &factors, &names);
    assert_eq!(used_column_count(&sheet), 6);
    assert_eq!(sheet.columns[4].kind, ColumnType::Numeric);
    assert_eq!(sheet.columns[5].kind, ColumnType::Text);
    let numbers: Vec<Option<Value>> = [150.0, 150.0, 175.0, 175.0, 200.0, 200.0].map(|x| Some(Value::Number(x))).to_vec();
    assert_eq!(sheet.columns[4].values, numbers);
    let texts: Vec<Option<Value>> = ["North", "South", "North", "South", "North", "South"].map(|x| Some(Value::Text(x.into()))).to_vec();
    assert_eq!(sheet.columns[5].values, texts);
    // Every run is a corner point.
    assert!(sheet.columns[2].values.iter().all(|v| *v == Some(Value::Number(1.0))));
}

#[test]
fn counts_the_terms_a_model_estimates() {
    // A full factorial estimates every effect: a 2³ has 3 main effects, 3 two-factor interactions
    // and 1 three-factor one.
    let full = TwoLevel::full(3);
    assert_eq!([1, 2, 3].map(|order| full.model_terms(order)), [3, 6, 7]);
    assert_eq!(TwoLevel::full(4).model_terms(2), 10);
    // The 2⁷⁻⁴ of resolution III: the 21 two-factor interactions all fall on its 7 columns.
    let saturated = TwoLevel::of(7, 8).unwrap();
    assert_eq!([1, 2, 7].map(|order| saturated.model_terms(order)), [7, 7, 7]);
    // The 2⁵⁻¹ of resolution V (E = ABCD): main effects and two-factor interactions are all
    // clear, 15 terms; its three-factor interactions alias the two-factor ones.
    let half = TwoLevel::of(5, 16).unwrap();
    assert_eq!(half.resolution(), Some(5));
    assert_eq!([1, 2, 3, 5].map(|order| half.model_terms(order)), [5, 15, 15, 15]);
    // The 2⁴⁻¹ of resolution IV (D = ABC): the six two-factor interactions pair off into three
    // columns, 7 terms in its 8 runs; ABCD is the identity and counts for nothing.
    let quarter = TwoLevel::of(4, 8).unwrap();
    assert_eq!([1, 2, 4].map(|order| quarter.model_terms(order)), [4, 7, 7]);
}
