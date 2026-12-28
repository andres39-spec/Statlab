//! Help › Examples: every step of every example, in both languages, through the Show-code Python
//! and the Rust engine, agreeing to 12 significant digits (one-way ANOVA within what SciPy's
//! studentized range loses, as its own referee allows), so the notebooks the examples' Show code
//! gives reproduce the numbers their reports print. The examples use every Stat and Graph
//! command, so this runs every builder's Python at least once.

use std::cmp::Ordering;

use statlab_data::json::{Js, from_serde};
use statlab_report::examples::build::{StepRun, build_example};
use statlab_report::examples::{examples, examples_date};
use statlab_report::i18n::Lang;
use statlab_report::scripts::analyses::{ANALYSES, AnalysisRun};
use statlab_report::scripts::steps::{StepRunOptions, run_analysis_entry};

use super::{Referee, Test, check, differences, rust};
use crate::Result;

pub const TESTS: &[Test] = &[("examples: every step, in both languages", every_step)];

fn every_step(referee: &mut Referee) -> Result<()> {
    let mut failures: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for example in examples() {
        for lang in [Lang::En, Lang::Es] {
            let label = format!("{} ({lang:?})", example.id);
            let natural = |a: &str, b: &str| -> Ordering { statlab_data::collate::natural_compare(a, b) };
            let mut engine = |run: &AnalysisRun| -> std::result::Result<Js, String> {
                if !seen.contains(&run.id) {
                    seen.push(run.id.clone());
                }
                let from_rust = rust(&run.command, &run.input);
                match (referee.python(&run.script.code), &from_rust) {
                    (Ok(Ok(python)), Ok(value)) => {
                        // P11: ARIMA's fits, found by iterating, beside what only its engine reports.
                        let mut found =
                            super::arima::parted(&run.command, &python, value).unwrap_or_else(|| differences(&python, value, 12));
                        if run.command == "stat.anova.one-way" {
                            found = super::anova::scipy_slack(&python, found);
                        }
                        // P9: principal components' eigenvectors move with NumPy's rounding over the gap between eigenvalues.
                        found = super::multivariate_pca_item::slack(&run.command, &python, found);
                        // P11: what cancels to 0 in MANOVA and the multivariate methods.
                        found = super::multi::slack(&run.command, &python, found);
                        // P12: the decision tree.
                        found = super::decision_tree::slack(&run.command, &python, found);
                        // P12: the random forest's shares and averages near 0.
                        found = super::random_forest::slack(&run.command, &python, found);
                        // P11: life data's fits, found by iterating.
                        found = super::life_distribution::slack(&run.command, &run.input, found);
                        // P11: accelerated life testing's and its neighbours' p-values far out in a tail.
                        found = super::life_stress::slack(&run.command, &python, found);
                        // P11: the distributions' fits, found by iteration in double-double and in doubles.
                        found = super::fits::slack(&run.command, value, found);
                        // P11: the Dickey-Fuller test's charts, and its t values near 0.
                        found = super::dickey_fuller::slack(&run.command, found);
                        // P11: the stability study's batches drawn at random, by iterating.
                        found = super::reliability_plans::slack(&run.command, &run.input, found);
                        if let Some(first) = found.first() {
                            failures.push(format!("{label}, {}: {}: Python {} Rust {}", run.id, first.path, first.python, first.rust));
                        }
                    }
                    (Ok(Err(error)), _) => failures.push(format!("{label}, {}: the Python stopped: {error}", run.id)),
                    (Err(error), _) => failures.push(error),
                    (_, Err(error)) => failures.push(format!("{label}, {}: the Rust stopped: {error}", run.id)),
                }
                from_rust.map(|value| from_serde(&value))
            };
            let mut run_step = |step: StepRun| {
                let options = StepRunOptions {
                    worksheet: step.worksheet,
                    regional: step.regional,
                    natural: &natural,
                    now: step.now,
                    author: Some(step.author),
                };
                run_analysis_entry(step.id, step.settings, &options, &mut engine, "")
            };
            build_example(&example, lang, &mut run_step, examples_date()).map_err(|error| format!("{label}: {error}"))?;
        }
    }
    check(failures.is_empty(), || failures.join("; "))?;
    // The examples use every command (as the build checks), so this covers every builder's Python but
    // the report cards', each held on its own seeded sets in assistant.rs.
    let missing: Vec<&str> =
        ANALYSES.iter().map(|(id, _)| *id).filter(|id| !id.starts_with("assistant.") && !seen.iter().any(|seen| seen == id)).collect();
    check(missing.is_empty(), || format!("no example runs {}", missing.join(", ")))
}
