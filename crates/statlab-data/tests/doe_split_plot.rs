//! Two-level split-plot designs: the whole plots, what is judged by their error, and the order.

use statlab_data::doe_design::{FactorLevels, TwoLevel, effect_name, factor_letters};
use statlab_data::doe_split_plot::{
    HARD_FACTORS, MOST_SPLIT_PLOT_FACTORS, SplitPlot, SplitPlotColumnNames, SplitPlotProblem, SplitPlotRun, add_split_plot_worksheet,
    split_plot_run_choices, split_plot_runs,
};
use statlab_data::worksheet::{ColumnType, Value, Worksheet};

fn plan(k: usize, runs: usize, hard: usize) -> SplitPlot {
    SplitPlot { design: TwoLevel::of(k, runs).unwrap(), hard, plots: 1, subplots: 1, blocked: false, randomize: false, seed: 1 }
}

fn effect(run: &SplitPlotRun, factors: u32) -> i32 {
    run.levels.iter().enumerate().filter(|(j, _)| factors >> j & 1 == 1).map(|(_, &level)| i32::from(level)).product()
}

#[test]
fn hard_factors_stay_and_easy_ones_balance_within_every_whole_plot() {
    for k in 2..=8 {
        for hard in HARD_FACTORS.filter(|&hard| hard < k) {
            for runs in split_plot_run_choices(k, hard) {
                for (plots, subplots, blocked) in [(1, 1, false), (2, 1, true), (3, 2, false)] {
                    let plan = SplitPlot { plots, subplots, blocked, randomize: true, seed: 5, ..plan(k, runs, hard) };
                    let made = split_plot_runs(&plan).unwrap();
                    assert_eq!(made.len(), runs * plots * subplots);
                    assert_eq!(made.len(), plan.whole_plots() * plan.plot_runs());
                    let confounded = plan.confounded(k);
                    // Each whole plot's runs are done together, its hard factors never changing.
                    for plot in made.chunks(plan.plot_runs()) {
                        assert!(plot.iter().all(|run| (run.plot, run.block) == (plot[0].plot, plot[0].block)));
                        for factors in 1u32..1 << k {
                            let total: i32 = plot.iter().map(|run| effect(run, factors)).sum();
                            let stays = total.unsigned_abs() as usize == plot.len();
                            assert!(stays || total == 0, "every effect stays the same or balances within a whole plot");
                            let word = plan.design.repr(factors) == 0;
                            let only_hard = factors >> hard == 0;
                            assert_eq!(stays, only_hard || word || confounded.contains(&factors), "{k} factors in {runs}, {factors:b}");
                        }
                    }
                    assert!((hard..k).all(|j| !confounded.contains(&(1 << j))), "no easy factor is confounded with the whole plots");
                    let blocks: Vec<usize> = made.iter().map(|run| run.block).collect();
                    assert_eq!(blocks.iter().max(), Some(&(if blocked { plots - 1 } else { 0 })));
                    assert!(blocks.windows(2).all(|pair| pair[0] <= pair[1]));
                }
            }
        }
    }
}

#[test]
fn a_half_fraction_says_which_interactions_the_whole_plots_hide() {
    let letters = factor_letters(4);
    let names = |plan: &SplitPlot, up_to| plan.confounded(up_to).iter().map(|&e| effect_name(e, &letters)).collect::<Vec<_>>();
    // D = ABC: with A and B hard to change, CD = AB stays the same within a whole plot.
    assert_eq!(names(&plan(4, 8, 2), 2), ["CD"]);
    assert_eq!(names(&plan(4, 8, 1), 2), Vec::<String>::new());
    assert_eq!(names(&plan(4, 8, 1), 3), ["BCD"]);
    assert_eq!(names(&plan(4, 16, 2), 4), Vec::<String>::new());
    // With A, B and C hard, D = ABC never changes in a whole plot, so only the full factorial splits.
    assert_eq!(split_plot_run_choices(4, 3), [16]);
    assert_eq!(split_plot_runs(&plan(4, 8, 3)).unwrap_err(), SplitPlotProblem::Fraction);
}

#[test]
fn the_whole_plots_are_shuffled_and_then_their_runs() {
    let standard = plan(3, 8, 1);
    let made = split_plot_runs(&SplitPlot { plots: 3, blocked: true, ..standard.clone() }).unwrap();
    // In standard order: the hard factor low, then high, in each repetition.
    assert_eq!(made.iter().map(|run| run.levels[0]).collect::<Vec<_>>(), [[-1; 4], [1; 4]].concat().repeat(3));
    assert_eq!(made[..4].iter().map(|run| run.levels[1..].to_vec()).collect::<Vec<_>>(), [[-1, -1], [1, -1], [-1, 1], [1, 1]]);
    assert!(made.iter().enumerate().all(|(i, run)| run.standard == i && run.plot == i / 4));
    let mut orders = std::collections::HashSet::new();
    let mut first = [0; 2];
    for seed in 1..=60 {
        let made = split_plot_runs(&SplitPlot { plots: 3, blocked: true, randomize: true, seed, ..standard.clone() }).unwrap();
        orders.insert(made.iter().map(|run| run.standard).collect::<Vec<_>>());
        first[usize::from(made[0].levels[0] == 1)] += 1;
        let mut sorted = made.clone();
        sorted.sort_by_key(|run| run.standard);
        assert!(sorted.iter().enumerate().all(|(i, run)| run.standard == i));
    }
    assert_eq!(orders.len(), 60);
    assert!(first[0] > 15 && first[1] > 15, "{first:?}");
}

#[test]
fn refuses_what_it_cannot_make() {
    let problem = |plan: SplitPlot| split_plot_runs(&plan).unwrap_err();
    assert_eq!(problem(plan(2, 4, 0)), SplitPlotProblem::Factors);
    assert_eq!(problem(plan(3, 8, 3)), SplitPlotProblem::Factors);
    assert_eq!(problem(plan(MOST_SPLIT_PLOT_FACTORS + 1, 16, 1)), SplitPlotProblem::Factors);
    assert_eq!(problem(SplitPlot { plots: 0, ..plan(3, 8, 1) }), SplitPlotProblem::Replicates);
    assert_eq!(problem(SplitPlot { subplots: 51, ..plan(3, 8, 1) }), SplitPlotProblem::Replicates);
    assert_eq!(problem(SplitPlot { plots: 50, subplots: 50, ..plan(7, 128, 1) }), SplitPlotProblem::TooManyRuns);
}

#[test]
fn writes_the_design_into_new_columns() {
    let runs = split_plot_runs(&SplitPlot { plots: 2, ..plan(2, 4, 1) }).unwrap();
    let factors = [
        ("Oven".to_owned(), FactorLevels::Numeric { low: 180.0, high: 220.0 }),
        ("Coating".to_owned(), FactorLevels::Text { low: "Old".to_owned(), high: "New".to_owned() }),
    ];
    let names = SplitPlotColumnNames { standard: "Std order", run: "Run order", blocks: "Blocks", plots: "Whole plots" };
    let sheet = add_split_plot_worksheet(&Worksheet { columns: Vec::new() }, &runs, &factors, &names);
    let numbers = |j: usize| -> Vec<f64> {
        sheet.columns[j].values.iter().map(|value| if let Some(Value::Number(x)) = value { *x } else { f64::NAN }).collect()
    };
    assert_eq!(
        sheet.columns.iter().map(|column| column.name.as_str()).collect::<Vec<_>>(),
        ["Std order", "Run order", "Blocks", "Whole plots", "Oven", "Coating"]
    );
    assert_eq!(numbers(3), [1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 4.0, 4.0]);
    assert_eq!(numbers(4), [180.0, 180.0, 220.0, 220.0, 180.0, 180.0, 220.0, 220.0]);
    assert_eq!(sheet.columns[5].kind, ColumnType::Text);
    assert_eq!(sheet.columns[5].values[1], Some(Value::Text("New".to_owned())));
}
