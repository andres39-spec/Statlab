//! The reference files are the scripts' own output: each script in `scripts/references/`, run with
//! the pinned Python packages, must write its JSON file byte for byte as it is in the repository.
//! The control charts' script takes about ten minutes (its d3 by double quadrature) and the
//! analysis of means' several (its studentized tails, integrals over integrals, in four processes),
//! so they are first in the list and run while the other tests do.

use std::process::Stdio;

use super::{Referee, Test};
use crate::Result;

/// Each script and the file it writes, the slowest first. capability.py, numerics.py and
/// qualityTools.py read control-charts.json as it is in the repository, so the order does not matter.
const SCRIPTS: &[(&str, &str)] = &[
    ("controlCharts.py", "src/analyses/references/control-charts.json"),
    ("anomTests.py", "src/analyses/references/anom-tests.json"),
    ("basicTests.py", "src/analyses/references/basic-tests.json"),
    ("equalVariances.py", "src/analyses/references/equal-variances.json"),
    ("factorPlots.py", "src/analyses/references/factor-plots.json"),
    ("tablesTests.py", "src/analyses/references/tables-tests.json"),
    ("nonparametricTests.py", "src/analyses/references/nonparametric-tests.json"),
    ("equivalenceTests.py", "src/analyses/references/equivalence-tests.json"),
    ("powerSampleSize.py", "src/analyses/references/power-sample-size.json"),
    ("designPower.py", "src/analyses/references/design-power.json"),
    ("sampleSize.py", "src/analyses/references/sample-size.json"),
    ("normality.py", "src/analyses/references/normality.json"),
    ("capability.py", "src/analyses/references/capability.json"),
    ("numerics.py", "src/data/references/numerics.json"),
    ("graphStatistics.py", "src/analyses/references/graph-statistics.json"),
    ("probabilityPlot.py", "src/analyses/references/probability-plot.json"),
    ("distributions.py", "src/data/references/distributions.json"),
    ("categoryGraphs.py", "src/analyses/references/category-graphs.json"),
    ("qualityTools.py", "src/analyses/references/quality-tools.json"),
    ("meansTests.py", "src/analyses/references/means-tests.json"),
    ("associationTests.py", "src/analyses/references/association-tests.json"),
    ("anovaTests.py", "src/analyses/references/anova-tests.json"),
    ("gammaAsymptotic.py", "src/data/references/gamma-asymptotic.json"),
    ("resampling.py", "src/analyses/references/resampling.json"),
    ("gageRR.py", "src/analyses/references/gage-rr.json"),
    ("gageAccuracy.py", "src/analyses/references/gage-accuracy.json"),
    ("attributeGage.py", "src/analyses/references/attribute-gage.json"),
    ("attributeAgreement.py", "src/analyses/references/attribute-agreement.json"),
    ("empCrossed.py", "src/analyses/references/emp-crossed.json"),
    ("regression.py", "src/analyses/references/regression.json"),
    ("fitRegression.py", "src/analyses/references/fit-regression.json"),
    ("glmRegression.py", "src/analyses/references/glm-regression.json"),
    ("generalLinearModel.py", "src/analyses/references/general-linear-model.json"),
    ("responseOptimizer.py", "src/analyses/references/response-optimizer.json"),
    ("factorial.py", "src/analyses/references/factorial.json"),
    ("binaryFactorial.py", "src/analyses/references/binary-factorial.json"),
    ("categoryRegression.py", "src/analyses/references/category-regression.json"),
    ("dunnettTests.py", "src/analyses/references/dunnett-tests.json"),
    ("glmDunnett.py", "src/analyses/references/glm-dunnett.json"),
    ("responseSurface.py", "src/analyses/references/response-surface.json"),
    ("mixture.py", "src/analyses/references/mixture.json"),
    ("taguchi.py", "src/analyses/references/taguchi.json"),
    ("surfacePlots.py", "src/analyses/references/surface-plots.json"),
    ("heatmap.py", "src/analyses/references/heatmap.json"),
    ("graphBuilder.py", "src/analyses/references/graph-builder.json"),
    ("correlationMap.py", "src/analyses/references/correlation-map.json"),
    ("tabulated.py", "src/analyses/references/tabulated.json"),
    // P10: the parallel coordinates, binned scatter and wafer plots.
    ("parallelCoordinates.py", "src/analyses/references/parallel-coordinates.json"),
    ("binnedScatterplot.py", "src/analyses/references/binned-scatterplot.json"),
    ("waferPlot.py", "src/analyses/references/wafer-plot.json"),
    ("timeWeighted.py", "src/analyses/references/time-weighted.json"),
    ("specialCharts.py", "src/analyses/references/special-charts.json"),
    ("rareEvents.py", "src/analyses/references/rare-events.json"),
    ("multivariateCharts.py", "src/analyses/references/multivariate-charts.json"),
    ("capabilityMore.py", "src/analyses/references/capability-more.json"),
    ("toleranceSampling.py", "src/analyses/references/tolerance-sampling.json"),
    ("vda5Acceptance.py", "src/analyses/references/vda5-acceptance.json"),
    // P5's dominant-cause tools.
    ("dominantSearch.py", "src/analyses/references/dominant-search.json"),
    ("concentrationChart.py", "src/analyses/references/concentration-chart.json"),
    ("preControl.py", "src/analyses/references/pre-control.json"),
    ("oee.py", "src/analyses/references/oee.json"),
    ("correlogram.py", "src/analyses/references/correlogram.json"),
    // P9: principal components and item analysis.
    ("principalComponents.py", "src/analyses/references/principal-components.json"),
    ("itemAnalysis.py", "src/analyses/references/item-analysis.json"),
    // P11: MANOVA and the multivariate methods.
    ("manova.py", "src/analyses/references/manova.json"),
    ("factorAnalysis.py", "src/analyses/references/factor-analysis.json"),
    ("discriminant.py", "src/analyses/references/discriminant.json"),
    // P12: gradient boosting.
    ("gradientBoosting.py", "src/analyses/references/gradient-boosting.json"),
    // P12: model comparison.
    ("modelComparison.py", "src/analyses/references/model-comparison.json"),
    ("correspondence.py", "src/analyses/references/correspondence.json"),
    // P12: the random forest.
    ("randomForest.py", "src/analyses/references/random-forest.json"),
    ("endCount.py", "src/analyses/references/end-count.json"),
    // P9: cluster observations and cluster variables.
    ("cluster.py", "src/analyses/references/cluster.json"),
    ("multiVari.py", "src/analyses/references/multi-vari.json"),
    ("agreementTolerance.py", "src/analyses/references/agreement-tolerance.json"),
    // P9: trend analysis and decomposition.
    ("trendAnalysis.py", "src/analyses/references/trend-analysis.json"),
    ("decomposition.py", "src/analyses/references/decomposition.json"),
    // P9: moving average, single and double exponential smoothing.
    ("smoothing.py", "src/analyses/references/smoothing.json"),
    // P9: Winters' method.
    ("winters.py", "src/analyses/references/winters.json"),
    // P11: the mixed effects model and the expanded gage R&R.
    ("mixedModel.py", "src/analyses/references/mixed-model.json"),
    ("gageExpanded.py", "src/analyses/references/gage-expanded.json"),
    // P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
    ("arima.py", "src/analyses/references/arima.json"),
    ("dickeyFuller.py", "src/analyses/references/dickey-fuller.json"),
    // P11: Cox regression and repairable systems.
    ("coxRegression.py", "src/analyses/references/cox-regression.json"),
    ("repairableSystems.py", "src/analyses/references/repairable-systems.json"),
    // P11: test plans, warranty analysis and the stability study.
    ("testPlans.py", "src/analyses/references/test-plans.json"),
    ("warranty.py", "src/analyses/references/warranty.json"),
    ("stability.py", "src/analyses/references/stability.json"),
    // P11: distribution identification, Johnson and automated capability.
    ("distributionId.py", "src/analyses/references/distribution-id.json"),
    ("johnson.py", "src/analyses/references/johnson.json"),
    ("capabilityAutomated.py", "src/analyses/references/capability-automated.json"),
    // P11: life data, the fits by distribution and the estimates without one.
    ("lifeData.py", "src/analyses/references/life-data.json"),
    ("lifeTables.py", "src/analyses/references/life-tables.json"),
    ("lifeDistribution.py", "src/analyses/references/life-distribution.json"),
    // P11: accelerated life testing, regression with life data and probit analysis.
    ("acceleratedLife.py", "src/analyses/references/accelerated-life.json"),
    ("lifeRegression.py", "src/analyses/references/life-regression.json"),
    ("probitAnalysis.py", "src/analyses/references/probit-analysis.json"),
    // P10: the Assistant's report cards.
    ("assistant.py", "src/analyses/references/assistant.json"),
    // P11: optimal designs.
    ("optimalDesign.py", "src/analyses/references/optimal-design.json"),
    ("definitiveScreening.py", "src/analyses/references/definitive-screening.json"),
    ("splitPlot.py", "src/analyses/references/split-plot.json"),
    // P11: nonlinear, orthogonal and partial least squares regression.
    ("nonlinearRegression.py", "src/analyses/references/nonlinear-regression.json"),
    ("orthogonalRegression.py", "src/analyses/references/orthogonal-regression.json"),
    ("partialLeastSquares.py", "src/analyses/references/partial-least-squares.json"),
    // P12: the tree grower.
    ("trees.py", "src/analyses/references/trees.json"),
    // P12: the decision tree.
    ("decision_tree.py", "src/analyses/references/decision-tree.json"),
];

fn script(name: &str) -> Result<()> {
    let (script, target) = SCRIPTS.iter().find(|(script, _)| *script == name).ok_or_else(|| format!("No script {name}"))?;
    let root = crate::root();
    let program = std::env::var("STATLAB_PYTHON").unwrap_or_else(|_| "python3".to_owned());
    let output = super::python(&program)
        .arg(root.join("scripts/references").join(script))
        .current_dir(&root)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("{program}: {error}"))?;
    if !output.status.success() {
        let errors = String::from_utf8_lossy(&output.stderr);
        let last: Vec<&str> = errors.lines().rev().take(5).collect();
        return Err(format!("{script} stopped ({}): {}", output.status, last.into_iter().rev().collect::<Vec<_>>().join(" / ")));
    }
    let committed = std::fs::read(root.join(target)).map_err(|error| format!("{target}: {error}"))?;
    if output.stdout == committed {
        return Ok(());
    }
    let made = String::from_utf8_lossy(&output.stdout);
    let kept = String::from_utf8_lossy(&committed);
    let line = made.lines().zip(kept.lines()).position(|(a, b)| a != b).unwrap_or_else(|| made.lines().count().min(kept.lines().count()));
    let shorten = |text: Option<&str>| text.unwrap_or("(end of file)").chars().take(160).collect::<String>();
    Err(format!(
        "{script} no longer writes {target}: line {} is {:?} where the file has {:?} (run it with the pinned packages and commit its output, or find what changed)",
        line + 1,
        shorten(made.lines().nth(line)),
        shorten(kept.lines().nth(line)),
    ))
}

macro_rules! scripts {
    ($($name:literal),*) => {
        pub const TESTS: &[Test] = &[$((concat!("references: ", $name), |_: &mut Referee| script($name))),*];
    };
}

scripts!(
    "controlCharts.py",
    "anomTests.py",
    "basicTests.py",
    "equalVariances.py",
    "factorPlots.py",
    "tablesTests.py",
    "nonparametricTests.py",
    "equivalenceTests.py",
    "powerSampleSize.py",
    "designPower.py",
    "sampleSize.py",
    "normality.py",
    "capability.py",
    "numerics.py",
    "graphStatistics.py",
    "probabilityPlot.py",
    "distributions.py",
    "categoryGraphs.py",
    "qualityTools.py",
    "meansTests.py",
    "associationTests.py",
    "anovaTests.py",
    "gammaAsymptotic.py",
    "resampling.py",
    "gageRR.py",
    "gageAccuracy.py",
    "attributeGage.py",
    "attributeAgreement.py",
    "empCrossed.py",
    "regression.py",
    "fitRegression.py",
    "glmRegression.py",
    "generalLinearModel.py",
    "responseOptimizer.py",
    "factorial.py",
    "binaryFactorial.py",
    "categoryRegression.py",
    "dunnettTests.py",
    "glmDunnett.py",
    "responseSurface.py",
    "surfacePlots.py",
    "heatmap.py",
    "graphBuilder.py",
    "correlationMap.py",
    "tabulated.py",
    "mixture.py",
    "taguchi.py",
    "timeWeighted.py",
    "specialCharts.py",
    "rareEvents.py",
    "multivariateCharts.py",
    "capabilityMore.py",
    "toleranceSampling.py",
    "vda5Acceptance.py",
    "dominantSearch.py",
    "concentrationChart.py",
    "preControl.py",
    "oee.py",
    "correlogram.py",
    // P9: principal components and item analysis.
    "principalComponents.py",
    "itemAnalysis.py",
    // P11: MANOVA and the multivariate methods.
    "manova.py",
    "factorAnalysis.py",
    "gradientBoosting.py",
    "modelComparison.py",
    "discriminant.py",
    "correspondence.py",
    "endCount.py",
    // P12: the random forest.
    "randomForest.py",
    "cluster.py",
    "multiVari.py",
    "agreementTolerance.py",
    // P9: trend analysis and decomposition.
    "trendAnalysis.py",
    "decomposition.py",
    "smoothing.py",
    // P9: Winters' method.
    "winters.py",
    // P11: the mixed effects model and the expanded gage R&R.
    "mixedModel.py",
    "gageExpanded.py",
    "arima.py",
    "dickeyFuller.py",
    // P11: Cox regression and repairable systems.
    "coxRegression.py",
    "repairableSystems.py",
    // P11: test plans, warranty analysis and the stability study.
    "testPlans.py",
    "warranty.py",
    "stability.py",
    // P11: distribution identification, Johnson and automated capability.
    "distributionId.py",
    "johnson.py",
    "capabilityAutomated.py",
    // P11: life data.
    "lifeData.py",
    "lifeTables.py",
    "lifeDistribution.py",
    // P11: accelerated life testing, regression with life data and probit analysis.
    "acceleratedLife.py",
    "lifeRegression.py",
    "probitAnalysis.py",
    // P10: the parallel coordinates, binned scatter and wafer plots.
    "parallelCoordinates.py",
    "binnedScatterplot.py",
    "waferPlot.py",
    // P10: the Assistant's report cards.
    "assistant.py",
    // P11: optimal designs.
    "optimalDesign.py",
    "definitiveScreening.py",
    "splitPlot.py",
    // P11: nonlinear, orthogonal and partial least squares regression.
    "nonlinearRegression.py",
    "orthogonalRegression.py",
    "partialLeastSquares.py",
    // P12: the tree grower.
    "trees.py",
    // P12: the decision tree.
    "decision_tree.py"
);
