//! Optimal designs (P11), held to the largest |X′X| that trying every design finds
//! (`scripts/references/optimalDesign.py`), to the Learn article's cure window, to the published
//! largest determinants of matrices of −1 and +1 (Hadamard's problem: Barba 1933, Ehlich 1964,
//! Wojtas 1964), and to the theorem that an orthogonal 2-level design is D-optimal for its main
//! effects (Plackett and Burman 1946).

use std::collections::HashSet;

use statlab_data::doe_design::{TwoLevel, plackett_burman};
use statlab_data::doe_optimal::{
    Candidates, Coding, Criterion, MOST_LISTED, OptimalColumnNames, OptimalDesign, OptimalLevels, OptimalModel, OptimalProblem,
    PlanProblem, RowsAre, add_optimal_worksheet, design_metrics, grid_candidates, grid_worksheet, model_terms, optimal_runs,
    plan_from_rows, plan_new, read_levels, read_terms, select_optimal, term_name, valid_term,
};
use statlab_data::regional::Decimal;
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};

fn references() -> serde_json::Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/optimal-design.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn points(value: &serde_json::Value) -> Vec<Vec<f64>> {
    serde_json::from_value(value.clone()).unwrap()
}

fn design_of(case: &serde_json::Value) -> OptimalDesign {
    OptimalDesign {
        factors: case["factors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|levels| levels.as_u64().map_or(Coding::Numeric, |levels| Coding::Category(levels as usize)))
            .collect(),
        mixture: case["mixture"].as_bool().unwrap(),
        terms: serde_json::from_value(case["terms"].clone()).unwrap(),
        block: case["block"].as_bool().unwrap(),
        candidates: Candidates::Listed(points(&case["candidates"])),
        kept: points(&case["kept"]),
        runs: case["runs"].as_u64().unwrap() as usize,
        criterion: Criterion::D,
        starts: 20,
        seed: 7,
    }
}

fn near(value: f64, expected: f64, within: f64) -> bool {
    (value - expected).abs() <= within * expected.abs()
}

fn grid(levels: &[usize]) -> Candidates {
    let line = |n: usize| (0..n).map(|i| if n == 1 { 0.0 } else { (2.0 * i as f64 - (n - 1) as f64) / (n - 1) as f64 }).collect();
    Candidates::Grid { levels: levels.iter().map(|&n| line(n)).collect(), allowed: None }
}

fn plain(factors: usize, model: OptimalModel, candidates: Candidates, runs: usize) -> OptimalDesign {
    let factors = vec![Coding::Numeric; factors];
    let terms = model_terms(model, &factors, false);
    OptimalDesign {
        factors,
        mixture: false,
        terms,
        block: false,
        candidates,
        kept: Vec::new(),
        runs,
        criterion: Criterion::D,
        starts: 20,
        seed: 1,
    }
}

#[test]
fn the_search_finds_the_best_of_every_design() {
    let mut searched = 0;
    for case in references()["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let design = design_of(case);
        let chosen: Vec<usize> = serde_json::from_value(case["design"].clone()).unwrap();
        // The criteria of the design the script gives.
        let metrics = design_metrics(&design, &chosen).unwrap();
        let expected = &case["criteria"];
        for (key, value) in [
            ("determinant", metrics.determinant),
            ("dEfficiency", metrics.d_efficiency),
            ("trace", metrics.trace),
            ("aEfficiency", metrics.a_efficiency),
            ("gEfficiency", metrics.g_efficiency),
            ("prediction", metrics.prediction),
            ("averageLeverage", metrics.average_leverage),
            ("largestLeverage", metrics.largest_leverage),
            ("condition", metrics.condition),
        ] {
            let expected = expected[key].as_f64().unwrap();
            assert!(near(value, expected, 1e-12), "{name}: {key} {value} against {expected}");
        }
        assert_eq!(metrics.runs as u64, expected["runs"].as_u64().unwrap(), "{name}");
        assert_eq!(metrics.coefficients as u64, expected["coefficients"].as_u64().unwrap(), "{name}");
        assert_eq!(metrics.distinct as u64, expected["distinct"].as_u64().unwrap(), "{name}");
        // The search's own design reaches the largest determinant.
        if let Some(best) = case.get("best").and_then(serde_json::Value::as_f64) {
            for seed in 0..5 {
                let found = select_optimal(&OptimalDesign { seed, ..design.clone() }).unwrap();
                let determinant = found.metrics.unwrap().determinant;
                assert!(near(determinant, best, 1e-12), "{name}, seed {seed}: {determinant} against {best}");
                assert_eq!(found.starts, 20);
                assert!(found.reached >= 1);
            }
            searched += 1;
        }
        if let Some(spread) = case.get("spread") {
            let spread: Vec<usize> = serde_json::from_value(spread.clone()).unwrap();
            let found = select_optimal(&OptimalDesign { criterion: Criterion::Distance, ..design }).unwrap();
            assert_eq!(found.chosen, spread, "{name}: spread out");
        }
    }
    assert!(searched > 40);
}

#[test]
fn the_cure_window_of_the_learn_article() {
    let cases = references();
    let case = |name: &str| {
        let name = format!("the cure window, {name}");
        cases["cases"].as_array().unwrap().iter().find(|case| case["name"] == name.as_str()).unwrap().clone()
    };
    let design = OptimalDesign { starts: 100, ..design_of(&case("D-optimal")) };
    let Candidates::Listed(window) = &design.candidates else { panic!() };
    assert_eq!(window.len(), 61);
    let found = select_optimal(&design).unwrap();
    let best = found.metrics.clone().unwrap();
    assert!(near(best.determinant, 640.0, 1e-13));
    assert_eq!((best.runs, best.coefficients, best.distinct), (10, 6, 7));
    // Six vertices and the center, three of the seven run twice.
    let vertices: HashSet<usize> = serde_json::from_value::<Vec<usize>>(case("D-optimal")["design"].clone()).unwrap().into_iter().collect();
    assert_eq!(found.chosen.iter().copied().collect::<HashSet<_>>(), vertices);
    // Its two rivals, det 384 and 0.12, and their efficiencies relative to it, 0.92 and 0.24.
    for (name, determinant, efficiency) in [("vertices and four centers", 384.0, 0.92), ("shrunken grid", 0.123046875, 0.24)] {
        let case = case(name);
        let metrics = design_metrics(&design, &serde_json::from_value::<Vec<usize>>(case["design"].clone()).unwrap()).unwrap();
        assert!(near(metrics.determinant, determinant, 1e-13));
        let relative = (metrics.determinant / best.determinant).powf(1.0 / 6.0);
        assert_eq!((relative * 100.0).round() / 100.0, efficiency);
    }
    // The same window typed as two factors with their levels and the condition.
    let plan = plan_new(
        vec![("Temperature".to_owned(), levels("160:200/5")), ("Time".to_owned(), levels("10:30/2.5"))],
        "Temperature + 2 * Time >= 200 AND Temperature + 2 * Time <= 240",
    )
    .unwrap();
    assert_eq!((plan.count(), plan.candidates.len()), (61, 81));
    let typed = select_optimal(&OptimalDesign { candidates: plan.candidates.clone(), ..design }).unwrap();
    assert!(near(typed.metrics.unwrap().determinant, 640.0, 1e-13));
    let settings: HashSet<(u64, u64)> = plan
        .runs(&typed.chosen, true, 5)
        .iter()
        .map(|run| match run.cells[..] {
            [Some(Value::Number(temperature)), Some(Value::Number(time))] => (temperature as u64, time as u64),
            _ => panic!(),
        })
        .collect();
    assert_eq!(settings, HashSet::from([(160, 20), (160, 30), (180, 10), (180, 20), (180, 30), (200, 10), (200, 20)]));
}

#[test]
fn saturated_designs_reach_the_largest_determinants_of_signs() {
    // n: the largest determinant of an n × n matrix of −1 and +1.
    for (n, most) in [(3usize, 4.0f64), (4, 16.0), (5, 48.0), (6, 160.0), (7, 576.0), (8, 4096.0), (9, 14336.0), (10, 73728.0)] {
        let design = OptimalDesign { starts: 100, ..plain(n - 1, OptimalModel::Linear, grid(&vec![2; n - 1]), n) };
        let found = select_optimal(&design).unwrap();
        let determinant = found.metrics.unwrap().determinant;
        assert!(near(determinant, most * most, 1e-12), "{n} runs: {determinant} against {}", most * most);
    }
}

#[test]
fn orthogonal_designs_are_fully_efficient_and_the_search_finds_one_as_good() {
    let coded = |runs: Vec<Vec<i8>>| -> Vec<Vec<f64>> { runs.into_iter().map(|run| run.into_iter().map(f64::from).collect()).collect() };
    for (k, runs) in [(3, 8), (4, 8), (5, 8), (7, 8), (6, 16)] {
        let two_level = TwoLevel::of(k, runs).unwrap();
        let points = coded((0..runs).map(|i| two_level.run(i)).collect());
        let design = plain(k, OptimalModel::Linear, Candidates::Listed(points), runs);
        let metrics = design_metrics(&design, &(0..runs).collect::<Vec<_>>()).unwrap();
        for value in [metrics.d_efficiency, metrics.a_efficiency, metrics.g_efficiency, metrics.condition] {
            assert!(near(value, 1.0, 1e-13), "2^{k} in {runs}: {value}");
        }
        let found = select_optimal(&OptimalDesign { candidates: grid(&vec![2; k]), ..design }).unwrap();
        assert!(near(found.metrics.unwrap().d_efficiency, 1.0, 1e-12), "2^{k} in {runs}");
    }
    let points = coded(plackett_burman(12).unwrap());
    let design = plain(11, OptimalModel::Linear, Candidates::Listed(points), 12);
    let metrics = design_metrics(&design, &(0..12).collect::<Vec<_>>()).unwrap();
    assert!(near(metrics.determinant, 12f64.powi(12), 1e-13) && near(metrics.d_efficiency, 1.0, 1e-13));
    // A 2 × 3 × 3 factorial with two categories: balanced and orthogonal, so 100% too.
    let factors = vec![Coding::Numeric, Coding::Category(3), Coding::Category(3)];
    let design = OptimalDesign {
        terms: model_terms(OptimalModel::Interactions, &factors, false),
        factors,
        candidates: Candidates::Grid { levels: vec![vec![-1.0, 1.0], vec![0.0, 1.0, 2.0], vec![0.0, 1.0, 2.0]], allowed: None },
        ..plain(3, OptimalModel::Linear, grid(&[2]), 18)
    };
    let found = select_optimal(&design).unwrap();
    let metrics = found.metrics.unwrap();
    assert_eq!((metrics.coefficients, metrics.distinct), (14, 18));
    assert!(near(metrics.d_efficiency, 1.0, 1e-12) && near(metrics.condition, 1.0, 1e-9));
}

#[test]
fn the_efficiency_no_design_can_pass() {
    // |M*|^(1/p) ≤ |M|^(1/p) / G for every design from the same candidates, whatever its size.
    let designs: Vec<_> = (6..=14).map(|runs| select_optimal(&plain(2, OptimalModel::Quadratic, grid(&[3, 3]), runs)).unwrap()).collect();
    for a in &designs {
        for b in &designs {
            let (a, b) = (a.metrics.as_ref().unwrap(), b.metrics.as_ref().unwrap());
            assert!(b.d_efficiency <= a.d_efficiency / a.g_efficiency * (1.0 + 1e-12));
        }
    }
}

#[test]
fn a_fine_grid_goes_factor_by_factor() {
    // 3^8 = 6,561 points, past those listed; the full quadratic model of 8 factors has 45
    // coefficients. Its efficiency is near the best of whole-run exchanges on a sample of it.
    let design = OptimalDesign { starts: 3, ..plain(8, OptimalModel::Quadratic, grid(&[3; 8]), 55) };
    assert!(design.candidates.len() > MOST_LISTED);
    let found = select_optimal(&design).unwrap();
    let metrics = found.metrics.unwrap();
    assert_eq!((metrics.runs, metrics.coefficients), (55, 45));
    assert!(metrics.d_efficiency > 0.40, "{}", metrics.d_efficiency);
    // On main effects at two of three levels, the orthogonal 12-run design is found or nearly so.
    let main = OptimalDesign { starts: 20, ..plain(8, OptimalModel::Linear, grid(&[3; 8]), 12) };
    let efficiency = select_optimal(&main).unwrap().metrics.unwrap().d_efficiency;
    assert!(efficiency > 0.96, "{efficiency}");
    // With a condition, no forbidden point is chosen.
    let whole = grid(&[3; 8]);
    let allowed: Vec<bool> = (0..whole.len()).map(|i| whole.point(i).iter().sum::<f64>() <= 2.0).collect();
    let Candidates::Grid { levels, .. } = whole else { panic!() };
    let candidates = Candidates::Grid { levels, allowed: Some(allowed.clone()) };
    let found = select_optimal(&OptimalDesign { candidates, ..main }).unwrap();
    assert!(found.chosen.iter().all(|&i| allowed[i]));
}

#[test]
fn the_largest_searches_stay_within_their_time() {
    // 3^10 = 59,049 points and the full quadratic of 10 factors, 66 coefficients in 80 runs.
    let design = OptimalDesign { starts: 1000, ..plain(10, OptimalModel::Quadratic, grid(&[3; 10]), 80) };
    let start = std::time::Instant::now();
    let found = select_optimal(&design).unwrap();
    assert!(found.starts < 1000);
    let coordinate = start.elapsed();
    let rows: Vec<Vec<f64>> = {
        let grid = grid(&[3; 9]);
        (0..10_000).map(|i| grid.point(i * 19_683 / 10_000)).collect()
    };
    let start = std::time::Instant::now();
    let listed = OptimalDesign { starts: 1000, ..plain(9, OptimalModel::Quadratic, Candidates::Listed(rows), 500) };
    select_optimal(&listed).unwrap();
    eprintln!("coordinate exchange {coordinate:?}, whole runs {:?}", start.elapsed());
}

#[test]
fn what_cannot_be_chosen_is_said() {
    let square = plain(2, OptimalModel::Quadratic, grid(&[3, 3]), 8);
    assert_eq!(select_optimal(&OptimalDesign { runs: 5, ..square.clone() }), Err(OptimalProblem::TooFewRuns(6)));
    // Two levels cannot give a square, nor rows on a line a product.
    let two = OptimalDesign { candidates: grid(&[2, 3]), ..square.clone() };
    assert_eq!(select_optimal(&two), Err(OptimalProblem::Aliased(Some(vec![0, 0]))));
    let line = Candidates::Listed((0..9).map(|i| vec![f64::from(i) / 4.0 - 1.0; 2]).collect());
    let linear = OptimalDesign { candidates: line, terms: vec![vec![0], vec![1]], ..square.clone() };
    assert_eq!(select_optimal(&linear), Err(OptimalProblem::Aliased(Some(vec![1]))));
    let none = Candidates::Grid { levels: vec![vec![-1.0, 1.0]; 2], allowed: Some(vec![false; 4]) };
    assert_eq!(select_optimal(&OptimalDesign { candidates: none, ..square.clone() }), Err(OptimalProblem::NoCandidates));
    assert_eq!(select_optimal(&OptimalDesign { runs: 0, ..square.clone() }), Err(OptimalProblem::Runs));
    assert_eq!(select_optimal(&OptimalDesign { terms: vec![vec![0], vec![0]], ..square.clone() }), Err(OptimalProblem::Terms));
    assert_eq!(select_optimal(&OptimalDesign { candidates: grid(&[300, 300]), ..square.clone() }), Err(OptimalProblem::TooManyCandidates));
    let spread = OptimalDesign { criterion: Criterion::Distance, runs: 10, ..square.clone() };
    assert_eq!(select_optimal(&spread), Err(OptimalProblem::TooFewPoints(9)));
    // Runs kept that already fix the main effects and the product need three more for the squares.
    let corners: Vec<Vec<f64>> = vec![vec![-1.0, -1.0], vec![-1.0, 1.0], vec![1.0, -1.0], vec![1.0, 1.0]];
    let augmented = OptimalDesign { kept: corners, runs: 1, ..square };
    assert_eq!(select_optimal(&augmented), Err(OptimalProblem::TooFewRuns(2)));
    assert!(select_optimal(&OptimalDesign { runs: 2, ..augmented }).is_ok());
    let factors = [Coding::Numeric, Coding::Category(3)];
    assert!(valid_term(&[0, 0, 1], &factors) && !valid_term(&[1, 1], &factors) && !valid_term(&[1, 0], &factors));
}

fn levels(text: &str) -> OptimalLevels {
    read_levels(text, Decimal::Point, false).unwrap()
}

fn numbers(values: &[f64]) -> Vec<Option<Value>> {
    values.iter().map(|&x| Some(Value::Number(x))).collect()
}

fn text(values: &[&str]) -> Vec<Option<Value>> {
    values.iter().map(|&x| (!x.is_empty()).then(|| Value::Text(x.to_owned()))).collect()
}

fn column(name: &str, values: Vec<Option<Value>>) -> Column {
    let kind = if values.iter().any(|value| matches!(value, Some(Value::Text(_)))) { ColumnType::Text } else { ColumnType::Numeric };
    Column { name: name.to_owned(), kind, values }
}

#[test]
fn levels_and_terms_are_read_as_typed() {
    let OptimalLevels::Numeric { low, high, levels: listed } = levels("0.1:0.5/0.1; 0.75") else { panic!() };
    assert_eq!((low, high, listed), (0.1, 0.75, vec![0.1, 0.2, 0.3, 0.4, 0.5, 0.75]));
    assert_eq!(levels("20; 10").grid(), [1.0, -1.0]);
    assert_eq!(read_levels("1,5; 2,5", Decimal::Comma, false).unwrap().grid(), [-1.0, 1.0]);
    assert!(matches!(read_levels("1; 2; 3", Decimal::Point, true), Some(OptimalLevels::Category(levels)) if levels.len() == 3));
    assert!(matches!(levels("Acme; Borealis"), OptimalLevels::Category(levels) if levels.len() == 2));
    for bad in ["", "5", "5; 5", "A; A", "1:2/0", "1:2/-1", "0:1/0.0001", "1e308; -1e308"] {
        assert_eq!(read_levels(bad, Decimal::Point, false), None, "{bad}");
    }
    let names = ["Temperature", "Time", "Supplier"].map(str::to_owned);
    let factors = [Coding::Numeric, Coding::Numeric, Coding::Category(3)];
    let terms = read_terms("b; Temperature; A*B; a*a; C ; Time*Supplier; B * A", &names, &factors).unwrap();
    assert_eq!(terms, [vec![0], vec![1], vec![2], vec![0, 0], vec![0, 1], vec![1, 2]]);
    assert_eq!(term_name(&terms[4], &names), "Temperature*Time");
    assert_eq!(read_terms("A; C*C", &names, &factors), Err("C*C".to_owned()));
    assert_eq!(read_terms("A; D", &names, &factors), Err("D".to_owned()));
    assert_eq!(read_terms("A*A*A*A", &names, &factors), Err("A*A*A*A".to_owned()));
}

#[test]
fn a_condition_is_a_formula_of_the_factors() {
    let factors = [("Flow".to_owned(), levels("1; 2; 3")), ("Gas mix".to_owned(), levels("Ar; CO2"))];
    let condition = r#"NOT (Flow = 3 AND 'Gas mix' = "CO2")"#;
    let Ok(Candidates::Grid { allowed: Some(allowed), .. }) = grid_candidates(&factors, condition) else { panic!() };
    assert_eq!(allowed, [true, true, true, true, true, false]);
    assert_eq!(grid_candidates(&factors, "Flow > 9"), Err(PlanProblem::None));
    assert!(matches!(grid_candidates(&factors, "Flow >"), Err(PlanProblem::Condition(_))));
    assert_eq!(grid_candidates(&factors, "'Gas mix'"), Err(PlanProblem::NoTest));
    let wide: Vec<_> = (0..4).map(|j| (format!("X{j}"), levels("1:100/1"))).collect();
    assert_eq!(grid_candidates(&wide, ""), Err(PlanProblem::TooMany(100_000_000)));
}

#[test]
fn a_factorial_is_augmented_for_its_squares() {
    let worksheet = Worksheet {
        columns: vec![
            column("Current", numbers(&[8.0, 8.0, 10.0, 10.0, 9.0, 9.0])),
            column("Time", numbers(&[10.0, 16.0, 10.0, 16.0, 13.0, 13.0])),
            column("Strength", numbers(&[5.3, 5.5, 6.1, 7.2, 6.4, 6.5])),
        ],
    };
    let plan = plan_from_rows(&worksheet, &[0, 1], &[], RowsAre::Done { levels: 3 }, "").unwrap();
    assert_eq!((plan.kept.len(), plan.count()), (6, 9));
    let factors = plan.codings();
    let design = OptimalDesign {
        terms: model_terms(OptimalModel::Quadratic, &factors, false),
        factors,
        mixture: false,
        block: true,
        candidates: plan.candidates.clone(),
        kept: plan.kept.clone(),
        runs: 4,
        criterion: Criterion::D,
        starts: 10,
        seed: 2,
    };
    let found = select_optimal(&design).unwrap();
    // The four axial points, the best the script finds among every choice.
    assert!(near(found.metrics.unwrap().determinant, 73728.0, 1e-13));
    let runs = plan.runs(&found.chosen, true, 2);
    assert_eq!(runs.len(), 10);
    assert!(runs[..6].iter().all(|run| run.kept) && runs[6..].iter().all(|run| !run.kept));
    let mut added: Vec<_> = runs[6..].iter().map(|run| format!("{:?}", run.cells)).collect();
    added.sort();
    let mut axial: Vec<_> =
        [[8.0, 13.0], [9.0, 10.0], [9.0, 16.0], [10.0, 13.0]].iter().map(|cells| format!("{:?}", numbers(cells))).collect();
    axial.sort();
    assert_eq!(added, axial);
}

#[test]
fn rows_are_chosen_as_they_are_with_those_kept() {
    let worksheet = Worksheet {
        columns: vec![
            column("Oven", numbers(&[1.0, 1.0, 2.0, 2.0, 3.0, 3.0])),
            column("Resin", text(&["A", "B", "A", "B", "A", ""])),
            column("Done", numbers(&[1.0, 0.0, 0.0, 0.0, 0.0, 0.0])),
        ],
    };
    let rows = RowsAre::Candidates { kept: Some(2), mixture: false };
    let plan = plan_from_rows(&worksheet, &[0, 1], &[0], rows, "").unwrap();
    assert_eq!(plan.codings(), [Coding::Category(3), Coding::Category(2)]);
    assert_eq!((plan.count(), plan.kept.len()), (5, 1));
    let design = OptimalDesign {
        terms: vec![vec![0], vec![1]],
        factors: plan.codings(),
        mixture: false,
        block: false,
        candidates: plan.candidates.clone(),
        kept: plan.kept.clone(),
        runs: 4,
        criterion: Criterion::D,
        starts: 5,
        seed: 0,
    };
    let found = select_optimal(&design).unwrap();
    assert_eq!(found.chosen, [1, 2, 3, 4]);
    assert_eq!(plan.times(&found.chosen), Some(numbers(&[1.0; 5])));
    let runs = plan.runs(&found.chosen, false, 0);
    let names = OptimalColumnNames { standard: "Std", run: "Run", blocks: "Blocks", chosen: "Chosen" };
    let written = add_optimal_worksheet(&worksheet, &runs, &plan.columns(), plan.times(&found.chosen), &names);
    let made: Vec<&str> = written.columns.iter().map(|column| column.name.as_str()).collect();
    assert_eq!(made, ["Oven", "Resin", "Done", "Chosen", "Std", "Run", "Blocks", "Oven_2", "Resin_2"]);
    assert_eq!(written.columns[7].values, numbers(&[1.0, 1.0, 2.0, 2.0, 3.0]));
    let bad = Worksheet { columns: vec![worksheet.columns[0].clone(), worksheet.columns[1].clone(), column("Done", numbers(&[0.5]))] };
    assert_eq!(plan_from_rows(&bad, &[0, 1], &[], rows, ""), Err(PlanProblem::Count(1)));
    assert_eq!(plan_from_rows(&bad, &[2, 1], &[], rows, ""), Err(PlanProblem::Levels(1)));
    // A mixture's amounts are taken as shares of each row's total.
    let blends = Worksheet { columns: vec![column("A", numbers(&[2.0, 0.0, 1.0])), column("B", numbers(&[0.0, 4.0, 1.0]))] };
    let plan = plan_from_rows(&blends, &[0, 1], &[], RowsAre::Candidates { kept: None, mixture: true }, "").unwrap();
    assert_eq!(plan.candidates, Candidates::Listed(vec![vec![1.0, 0.0], vec![0.0, 1.0], vec![0.5, 0.5]]));
}

#[test]
fn the_design_is_written_beside_the_data() {
    let factors = [("Temperature".to_owned(), levels("0.1:0.5/0.1")), ("Supplier".to_owned(), levels("A; B"))];
    let sheet = grid_worksheet(&factors);
    let first: Vec<_> = sheet.columns[0].values.iter().step_by(2).cloned().collect();
    assert_eq!(first, numbers(&[0.1, 0.2, 0.3, 0.4, 0.5]));
    assert_eq!(sheet.columns[1].values[1], Some(Value::Text("B".to_owned())));
    let cell = |x: f64, supplier: &str| vec![Some(Value::Number(x)), Some(Value::Text(supplier.to_owned()))];
    let runs = optimal_runs(vec![cell(0.1, "A")], vec![cell(0.1, "B"), cell(0.3, "A"), cell(0.5, "B")], true, 3);
    assert!(runs[0].kept && runs[0].standard == 0);
    let mut order: Vec<usize> = runs.iter().map(|run| run.standard).collect();
    order.sort_unstable();
    assert_eq!(order, [0, 1, 2, 3]);
    let names = OptimalColumnNames { standard: "Std", run: "Run", blocks: "Blocks", chosen: "Chosen" };
    let kinds = [("Temperature".to_owned(), ColumnType::Numeric), ("Supplier".to_owned(), ColumnType::Text)];
    let written = add_optimal_worksheet(&Worksheet::default(), &runs, &kinds, None, &names);
    assert_eq!(
        written.columns.iter().map(|column| column.name.as_str()).collect::<Vec<_>>(),
        ["Std", "Run", "Blocks", "Temperature", "Supplier"]
    );
    assert_eq!(written.columns[2].values, numbers(&[1.0, 2.0, 2.0, 2.0]));
}
