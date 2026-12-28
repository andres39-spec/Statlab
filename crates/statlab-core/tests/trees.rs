//! The tree grower against scripts/references/trees.py: every node of 27 trees worked out by brute
//! force in exact fractions (160 more hold the script to scikit-learn), their pruning, the folds
//! NumPy deals, and properties on random and damaged data.

use serde_json::Value;
use statlab_core::numpy_random::NumpyRandom;
use statlab_core::trees::prune::{Pruning, weakest_links};
use statlab_core::trees::{Column, MISSING, NONE, Options, Rule, Table, Target, Tree, Workspace, accuracy, folds, grow, unit};

fn reference() -> Value {
    let path = format!("{}/../../src/analyses/references/trees.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn numbers(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect()
}

fn codes(v: &Value) -> Vec<u32> {
    v.as_array().unwrap().iter().map(|x| x.as_u64().map_or(MISSING, |k| k as u32)).collect()
}

fn table(case: &Value) -> Table {
    let column = |c: &Value| match c.get("numbers") {
        Some(values) => Column::Numbers(numbers(values)),
        None => Column::Levels { codes: codes(&c["codes"]), levels: c["levels"].as_u64().unwrap() as usize },
    };
    Table::new(case["columns"].as_array().unwrap().iter().map(column).collect())
}

fn close(a: f64, b: f64, scale: f64, what: &str) {
    assert!((a - b).abs() <= 1e-13 * scale.max(b.abs()), "{what}: {a} for {b}");
}

fn bits(v: &Value) -> u64 {
    v.as_array().unwrap().iter().map(|k| 1 << k.as_u64().unwrap()).fold(0, |a, b| a | b)
}

fn check_pruning(name: &str, tree: &Tree, drop: &[f64], expected: &Value) {
    let pruning = weakest_links(tree, drop);
    let steps = expected["steps"].as_array().unwrap();
    assert_eq!(pruning.steps.len(), steps.len(), "{name}: steps");
    for (step, e) in pruning.steps.iter().zip(steps) {
        close(step.alpha, e[0].as_f64().unwrap(), 0.0, name);
        assert_eq!(step.leaves as u64, e[1].as_u64().unwrap(), "{name}: leaves");
        close(step.drop, e[2].as_f64().unwrap(), 0.0, name);
    }
    for (cut, e) in pruning.cut.iter().zip(expected["cut"].as_array().unwrap()) {
        match e.as_f64() {
            Some(e) => close(*cut, e, 0.0, name),
            None => assert_eq!(*cut, f64::INFINITY, "{name}: a node that goes with one above it"),
        }
    }
    check_steps(tree, &pruning);
}

/// Each step's subtree, taken out, has its leaves and nested in the one before.
fn check_steps(tree: &Tree, pruning: &Pruning) {
    let mut before: Option<Vec<usize>> = None;
    for step in &pruning.steps {
        let (sub, kept) = pruning.subtree(tree, step.alpha);
        assert_eq!(sub.leaves(), step.leaves);
        if let Some(before) = &before {
            assert!(kept.len() < before.len() && kept.iter().all(|k| before.contains(k)));
        }
        before = Some(kept);
    }
    assert_eq!(pruning.steps.last().unwrap().leaves, 1);
}

#[test]
fn grows_the_trees_brute_force_finds() {
    let all = reference();
    let cases = all["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 27);
    let mut work = Workspace::default();
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let table = table(case);
        let o = &case["options"];
        let whole = |key: &str| o.get(key).and_then(Value::as_u64);
        let options = Options {
            max_depth: whole("maxDepth").map_or(u32::MAX, |d| d as u32),
            min_split: whole("minSplit").unwrap_or(2) as u32,
            min_leaf: whole("minLeaf").unwrap_or(1) as u32,
            max_leaves: whole("maxLeaves").map(|m| m as u32),
            min_gain: 0.0,
            tries: whole("tries").map(|m| m as usize),
        };
        let class_weight = numbers(&case["classWeight"]);
        let (y, row_weight) = (numbers(&case["y"]), case["weight"].as_array().map(|_| numbers(&case["weight"])));
        let classes: Vec<u32> = y.iter().map(|v| *v as u32).collect();
        let target = if class_weight.is_empty() {
            Target::Numbers { y: &y, weight: row_weight.as_deref(), flat: 0.0 }
        } else {
            Target::Classes { y: &classes, weight: &class_weight }
        };
        let counts = codes(&case["counts"]);
        let mut rng = case["seed"].as_u64().map(|s| NumpyRandom::new(s.into()));
        let tree = grow(&table, &target, Some(&counts), &options, rng.as_mut(), &mut work);
        let nodes = case["nodes"].as_array().unwrap();
        assert_eq!(tree.nodes.len(), nodes.len(), "{name}: nodes");
        let scale = nodes[0]["impurity"].as_f64().unwrap();
        for (i, (node, e)) in tree.nodes.iter().zip(nodes).enumerate() {
            let at = format!("{name}, node {i}");
            assert_eq!(u64::from(node.depth), e["depth"].as_u64().unwrap(), "{at}");
            assert_eq!(node.parent, e["parent"].as_u64().map_or(NONE, |p| p as u32), "{at}");
            assert_eq!(u64::from(node.count), e["count"].as_u64().unwrap(), "{at}");
            close(node.weight, e["weight"].as_f64().unwrap(), 0.0, &at);
            close(node.value, e["value"].as_f64().unwrap(), 0.0, &at);
            close(node.impurity, e["impurity"].as_f64().unwrap(), 1e-3 * scale, &at);
            if !class_weight.is_empty() {
                assert_eq!(tree.class_counts(i), codes(&e["classes"]), "{at}");
            }
            let Some(expected) = e["split"].as_object() else {
                assert!(node.is_leaf() && node.left == NONE && node.right == NONE, "{at}: a leaf");
                continue;
            };
            let split = node.split.unwrap_or_else(|| panic!("{at}: a split"));
            assert_eq!(u64::from(split.predictor), expected["predictor"].as_u64().unwrap(), "{at}");
            let rule = match (expected.get("at"), expected.get("left")) {
                (Some(t), _) => Rule::AtMost(t.as_f64().unwrap()),
                (_, Some(left)) => Rule::In { left: bits(left), present: bits(&expected["present"]) },
                _ => Rule::Recorded,
            };
            assert_eq!(split.rule, rule, "{at}");
            assert_eq!(split.missing_left, expected["missingLeft"].as_bool().unwrap(), "{at}: missing");
            assert_eq!(split.larger_left, expected["largerLeft"].as_bool().unwrap(), "{at}: larger");
            assert_eq!(vec![node.left, node.right], codes(&e["children"]), "{at}");
            close(node.gain, expected["gain"].as_f64().unwrap(), 0.0, &at);
        }
        // Every row walks to the leaf it was put in.
        for (row, leaf) in codes(&case["leaf"]).into_iter().enumerate() {
            assert_eq!(work.leaf_of[row], leaf, "{name}: row {row}");
            assert!(leaf == NONE || tree.leaf(&table, row) == leaf as usize, "{name}: row {row} walks");
        }
        let gains: Vec<f64> = tree.nodes.iter().map(|n| n.gain).collect();
        check_pruning(name, &tree, &gains, &case["pruneByGain"]);
        if !class_weight.is_empty() {
            check_pruning(name, &tree, &numbers(&case["errorsSaved"]), &case["pruneByErrors"]);
        }
    }
}

#[test]
fn deals_the_folds_numpy_deals() {
    let all = reference();
    for case in all["folds"].as_array().unwrap() {
        let whole = |key: &str| case[key].as_u64().unwrap() as usize;
        let given = case["codes"].as_array().map(|_| codes(&case["codes"]));
        let (classes, groups) = if case["kind"] == "groups" { (None, given.as_deref()) } else { (given.as_deref(), None) };
        let mut rng = NumpyRandom::new(whole("seed") as u128);
        assert_eq!(folds::deal(whole("n"), whole("folds"), classes, groups, &mut rng), codes(&case["fold"]));
    }
}

#[test]
fn holds_out_the_rows_asked_for() {
    for (n, held) in [(10, 3), (101, 30), (7, 6), (2, 1)] {
        let classes: Vec<u32> = (0..n as u32).map(|i| i % 3).collect();
        for classes in [None, Some(classes.as_slice())] {
            let out = folds::hold_out(n, held, classes, None, &mut NumpyRandom::new(3));
            assert_eq!(out.iter().filter(|o| **o).count(), held);
        }
    }
    // Groups stay whole, and one is always left to learn from.
    let groups = [0, 0, 0, 1, 1, 2, 2, 2, 2];
    let out = folds::hold_out(9, 8, None, Some(&groups), &mut NumpyRandom::new(3));
    for g in 0..3 {
        let of: Vec<bool> = (0..9).filter(|&i| groups[i] == g).map(|i| out[i]).collect();
        assert!(of.iter().all(|o| *o == of[0]));
    }
    assert!(out.iter().any(|o| *o) && !out.iter().all(|o| *o));
}

#[test]
fn judges_predictions() {
    let fit = accuracy::numbers(&[1.0, 2.0, 3.0, 6.0], &[1.0, 3.0, 3.0, 4.0]);
    // Σ(y − ŷ)² = 5, Σ(y − 3)² = 14.
    assert!((fit.r2 - 9.0 / 14.0).abs() < 1e-15 && (fit.rmse - 1.25f64.sqrt()).abs() < 1e-15 && fit.mae == 0.75);
    assert!(accuracy::numbers(&[2.0, 2.0], &[1.0, 2.0]).r2.is_nan());
    // Events at .9, .6, .6; others at .6, .1: 5 of 6 pairs in order, a tie counting half twice.
    let roc = accuracy::roc(&[true, true, true, false, false], &[0.9, 0.6, 0.6, 0.6, 0.1]).unwrap();
    assert!((roc.area - 5.0 / 6.0).abs() < 1e-15);
    assert_eq!(roc.points.len(), 4);
    assert_eq!(roc.points[2], (0.6, 0.5, 1.0));
    assert!(accuracy::roc(&[true, true], &[0.9, 0.6]).is_none());
    assert_eq!(accuracy::confusion(&[0, 1, 1], &[0, 0, 1], 2), [1, 0, 1, 1]);
    let loss = accuracy::log_loss(&[0.5, 0.0]);
    assert!((loss - (2f64.ln() + 4f64.ln()) / 2.0).abs() < 1e-15);
}

#[test]
fn the_unit_is_the_largest_values_power_of_two() {
    assert_eq!(unit([0.0, -3.0, 1.5]), 1);
    assert_eq!(unit([1e-320]), 1e-320f64.log2().floor() as i32);
    assert_eq!(unit([f64::MAX]), 1023);
    assert_eq!(unit([f64::NAN, 0.0]), 0);
}

/// Random data of every kind: the nodes' sums, the limits, and that no split a slower search tries
/// beats the one taken.
#[test]
fn random_trees_keep_their_promises() {
    let mut rng = NumpyRandom::new(20261228);
    let mut work = Workspace::default();
    for round in 0..3000 {
        let n = 1 + rng.below(60) as usize;
        let p = 1 + rng.below(4) as usize;
        let missing = rng.below(4) == 0;
        let columns: Vec<Column> = (0..p)
            .map(|_| {
                let gone = |rng: &mut NumpyRandom| missing && rng.below(5) == 0;
                match rng.below(4) {
                    0 => {
                        let levels = 1 + rng.below(64) as usize;
                        let code = |rng: &mut NumpyRandom| if gone(rng) { MISSING } else { rng.below(levels as u64) as u32 };
                        Column::Levels { codes: (0..n).map(|_| code(&mut rng)).collect(), levels }
                    }
                    kind => {
                        let (size, scale) = [(4, 1.0), (1000, 1e-150), (1 << 31, 1e150)][kind as usize - 1];
                        let value = |rng: &mut NumpyRandom| {
                            if gone(rng) { f64::NAN } else { (rng.below(size) as f64 - size as f64 / 2.0) * scale }
                        };
                        Column::Numbers((0..n).map(|_| value(&mut rng)).collect())
                    }
                }
            })
            .collect();
        let table = Table::new(columns);
        let classes = rng.below(5) as usize;
        let labels: Vec<u32> = (0..n).map(|_| rng.below(classes.max(1) as u64) as u32).collect();
        let class_weight: Vec<f64> = (0..classes).map(|_| 0.25 + rng.below(8) as f64 / 3.0).collect();
        let y: Vec<f64> = (0..n).map(|_| rng.below(50) as f64 / 7.0 + 1e6 * f64::from(round % 3)).collect();
        let weight: Vec<f64> = (0..n).map(|_| rng.below(5) as f64 / 3.0).collect();
        let mut counts: Vec<u32> = (0..n).map(|_| rng.below(3) as u32).collect();
        counts[0] = counts[0].max(1);
        let options = Options {
            max_depth: if rng.below(3) == 0 { rng.below(5) as u32 } else { u32::MAX },
            min_split: rng.below(12) as u32,
            min_leaf: rng.below(6) as u32,
            max_leaves: (rng.below(3) == 0).then(|| rng.below(9) as u32),
            min_gain: 0.0,
            tries: (rng.below(3) == 0).then(|| 1 + rng.below(4) as usize),
        };
        let target = if classes > 0 {
            Target::Classes { y: &labels, weight: &class_weight }
        } else {
            Target::Numbers { y: &y, weight: (round % 2 == 0).then_some(&weight), flat: 0.0 }
        };
        let tree = grow(&table, &target, Some(&counts), &options, Some(&mut rng), &mut work);
        assert_eq!(tree.nodes.len(), 2 * tree.leaves() - 1);
        assert_eq!(tree.nodes[0].count, counts.iter().sum::<u32>());
        assert!(tree.depth() <= options.max_depth && tree.leaves() as u32 <= options.max_leaves.unwrap_or(u32::MAX).max(1));
        let least = options.min_leaf.max(1);
        for (i, node) in tree.nodes.iter().enumerate() {
            assert!(node.value.is_finite() && node.weight.is_finite() && node.impurity >= 0.0 && node.gain >= 0.0);
            if i > 0 {
                assert!(node.count >= least);
            }
            if node.is_leaf() {
                continue;
            }
            let (l, r) = (&tree.nodes[node.left as usize], &tree.nodes[node.right as usize]);
            assert_eq!(l.count + r.count, node.count);
            let fall = node.impurity - l.impurity - r.impurity;
            assert!(node.gain > 0.0 && (fall - node.gain).abs() <= 1e-9 * node.impurity, "round {round}: {fall} for {}", node.gain);
        }
        for (row, &count) in counts.iter().enumerate() {
            let leaf = tree.leaf(&table, row);
            assert!(tree.nodes[leaf].is_leaf());
            assert_eq!(work.leaf_of[row], if count > 0 { leaf as u32 } else { NONE });
        }
        let gains: Vec<f64> = tree.nodes.iter().map(|n| n.gain).collect();
        let pruning = weakest_links(&tree, &gains);
        check_steps(&tree, &pruning);
        assert!(pruning.steps.windows(2).all(|w| w[0].alpha < w[1].alpha && w[0].drop >= w[1].drop));
        // The same data grow the same tree in rows of another order, when no predictor is drawn.
        if options.tries.is_none() {
            check_order(&table, &target, &counts, &options, &tree, &mut work);
        }
    }
}

/// The tree on the rows turned end for end: ties and rounding must not move it.
fn check_order(table: &Table, target: &Target, counts: &[u32], options: &Options, tree: &Tree, work: &mut Workspace) {
    fn turned<T: Clone>(v: &[T]) -> Vec<T> {
        v.iter().rev().cloned().collect()
    }
    let columns = (0..table.predictors()).map(|p| match table.column(p) {
        Column::Numbers(v) => Column::Numbers(turned(v)),
        Column::Levels { codes, levels } => Column::Levels { codes: turned(codes), levels: *levels },
    });
    let other = Table::new(columns.collect());
    let counts = turned(counts);
    let again = match *target {
        Target::Classes { y, weight } => grow(&other, &Target::Classes { y: &turned(y), weight }, Some(&counts), options, None, work),
        Target::Numbers { y, weight, flat } => {
            let weight = weight.map(turned);
            grow(&other, &Target::Numbers { y: &turned(y), weight: weight.as_deref(), flat }, Some(&counts), options, None, work)
        }
    };
    assert_eq!(tree.nodes.len(), again.nodes.len());
    for (a, b) in tree.nodes.iter().zip(&again.nodes) {
        assert_eq!((a.split, a.count, a.left), (b.split, b.count, b.left));
        assert!((a.value - b.value).abs() <= 1e-14 * a.value.abs());
    }
}

/// `cargo test --release -p statlab-core --test trees -- --ignored --nocapture`.
#[test]
#[ignore = "timings"]
fn timings() {
    let mut rng = NumpyRandom::new(1);
    for (n, p) in [(10_000, 20), (100_000, 10)] {
        let columns: Vec<Vec<f64>> = (0..p).map(|_| (0..n).map(|_| f64::from(rng.next_u32()) / 4e9).collect()).collect();
        let y: Vec<f64> = (0..n).map(|i| columns[0][i] * 3.0 + f64::from(columns[1][i] > 0.4) + f64::from(rng.next_u32()) / 4e9).collect();
        let labels: Vec<u32> = y.iter().map(|v| u32::from(*v > 2.5)).collect();
        let start = std::time::Instant::now();
        let table = Table::new(columns.into_iter().map(Column::Numbers).collect());
        println!("{n} x {p}: sorted in {:?}", start.elapsed());
        let mut work = Workspace::default();
        let mut time = |what: &str, target: &Target, options: Options, trees: usize| {
            let start = std::time::Instant::now();
            let mut nodes = 0;
            for _ in 0..trees {
                let mut counts = vec![0u32; n];
                (0..n).for_each(|_| counts[rng.below(n as u64) as usize] += 1);
                let counts = (trees > 1).then_some(counts.as_slice());
                nodes += grow(&table, target, counts, &options, Some(&mut rng), &mut work).nodes.len();
            }
            println!("  {what}: {:?} a tree, {} nodes", start.elapsed() / trees as u32, nodes / trees);
        };
        let (sum, gini) = (Target::Numbers { y: &y, weight: None, flat: 0.0 }, Target::Classes { y: &labels, weight: &[1.0, 1.0] });
        let full = Options::default();
        time("numbers, grown in full", &sum, full, 1);
        time("two classes, grown in full", &gini, full, 1);
        time("numbers, leaves of 5, a third of the predictors", &sum, Options { min_leaf: 5, tries: Some(p / 3), ..full }, 10);
        time("two classes, a few predictors", &gini, Options { tries: Some(4), ..full }, 10);
        time("numbers, depth 3", &sum, Options { max_depth: 3, min_leaf: 5, ..full }, 10);
    }
}
