//! The command layer, as v1's `src/analyses/commands.test.ts` checked it: every analysis keeps its
//! settings with columns by name and runs them again on the worksheet as it is now, finding its
//! columns wherever they moved; settings out of shape or against a dialog's rules are refused; and
//! a result's data fingerprint changes with its data alone.

use serde_json::{Value as Json, json};
use statlab_data::json::{self as js, Js, from_serde, to_serde};
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::settings::{Reading, read_settings};
use statlab_data::shape::{Problem, ProblemKind, Shape, columns, list, literal, nullable, num, num_from};
use statlab_data::source::{data_fingerprint, find_column, read_source};
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};
use statlab_report::scripts::analyses::{ANALYSES, AnalysisRun, Rerun, analysis_run, rerun};

fn natural(a: &str, b: &str) -> std::cmp::Ordering {
    a.cmp(b)
}

fn numbers(values: &[f64]) -> Vec<Option<Value>> {
    values.iter().map(|&x| Some(Value::Number(x))).collect()
}

fn words(values: &[&str]) -> Vec<Option<Value>> {
    values.iter().map(|&x| Some(Value::Text(x.into()))).collect()
}

fn column(name: &str, kind: ColumnType, values: Vec<Option<Value>>) -> Column {
    Column { name: name.into(), kind, values }
}

fn sheet() -> Worksheet {
    const JANUARY: f64 = 1_767_225_600_000.0; // 1 January 2026, UTC
    let days = (0..10).map(|d| Some(Value::Number(JANUARY + f64::from(d) * 86_400_000.0))).collect();
    Worksheet {
        columns: vec![
            column("Strength", ColumnType::Numeric, numbers(&[10.2, 10.8, 9.9, 11.1, 10.5, 10.0, 10.9, 11.3, 10.4, 10.6])),
            column("Temp", ColumnType::Numeric, numbers(&[180.0, 182.0, 179.0, 185.0, 181.0, 178.0, 184.0, 186.0, 180.0, 183.0])),
            column("Mold", ColumnType::Text, words(&["A", "B", "A", "B", "A", "B", "A", "B", "A", "B"])),
            column("Size", ColumnType::Numeric, numbers(&[5.0; 10])),
            column("Day", ColumnType::Date, days),
            column(
                "Defect",
                ColumnType::Text,
                words(&["Scratch", "Dent", "Scratch", "Crack", "Scratch", "Dent", "Chip", "Scratch", "Dent", "Crack"]),
            ),
            column("Count", ColumnType::Numeric, numbers(&[1.0, 2.0, 0.0, 1.0, 3.0, 1.0, 0.0, 2.0, 1.0, 1.0])),
        ],
    }
}

/// The sheet with a new column in front and its columns in another order.
fn moved() -> Worksheet {
    let mut columns = vec![column("Notes", ColumnType::Text, words(&["x"]))];
    columns.extend(sheet().columns.into_iter().rev());
    Worksheet { columns }
}

fn chart(columns: Json, subgroup: Json) -> Json {
    json!({ "columns": columns, "layout": "column", "subgroup": subgroup, "stage": -1, "tests": [1, 2], "sigma": "rbar", "historical": { "mean": [], "sigma": [] } })
}

fn number(value: f64) -> Json {
    json!({ "kind": "number", "value": value })
}

fn capability() -> Json {
    json!({
        "layout": "column", "columns": [0], "subgroup": number(2.0), "lsl": 9, "usl": 12, "target": null,
        "subgroupMethod": "pooled", "individualMethod": "average-mr", "unbiased": true, "historical": { "mean": null, "sigma": null },
        "tolerance": 6, "confidence": { "level": 0.95, "sides": "two" }, "zValues": false, "tests": [1],
    })
}

fn merged(mut base: Json, change: Json) -> Json {
    for (key, value) in change.as_object().unwrap() {
        base[key] = value.clone();
    }
    base
}

/// Settings for every command, as its dialog could fill them in on the sheet above.
fn sample(id: &str) -> Json {
    let by_column = json!({ "kind": "column", "column": 2 });
    let sizes = json!({ "kind": "column", "column": 3 });
    match id {
        "stat.basic.descriptive" => json!({ "columns": [0, 1] }),
        "stat.basic.graphical-summary" => json!({ "columns": [0], "confidence": 0.95 }),
        "stat.basic.normality" => json!({ "column": 0, "test": "ad" }),
        "stat.basic.one-z" => {
            json!({ "columns": [0, 1], "summary": null, "sigma": 0.5, "hypothesized": 10, "alternative": "not-equal", "level": 0.95 })
        }
        "stat.basic.one-t" => json!({ "columns": [0], "summary": null, "hypothesized": null, "alternative": "greater", "level": 0.9 }),
        "stat.basic.two-t" => {
            json!({ "first": 0, "second": 1, "samples": -1, "groups": -1, "summary": null, "hypothesized": 0, "alternative": "less", "level": 0.95, "pooled": true })
        }
        "stat.basic.paired-t" => {
            json!({ "first": 0, "second": 6, "summary": null, "hypothesized": 0, "alternative": "not-equal", "level": 0.95 })
        }
        "stat.basic.one-proportion" => {
            json!({ "columns": [2], "summary": null, "event": "B", "hypothesized": 0.5, "alternative": "not-equal", "level": 0.95, "method": "exact" })
        }
        "stat.basic.two-proportions" => {
            json!({ "first": 2, "second": 5, "summary": null, "event": null, "hypothesized": 0, "alternative": "less", "level": 0.95, "pooled": true })
        }
        "stat.basic.one-poisson" => {
            json!({ "columns": [6], "summary": null, "length": 1, "hypothesized": 1, "alternative": "greater", "level": 0.9, "method": "exact" })
        }
        "stat.basic.two-poisson" => {
            json!({ "first": 6, "second": 3, "summary": null, "length": 2, "hypothesized": 0, "alternative": "not-equal", "level": 0.95, "pooled": false })
        }
        "stat.basic.one-variance" => {
            json!({ "columns": [0, 1], "summary": null, "hypothesized": 1, "alternative": "not-equal", "level": 0.95 })
        }
        "stat.basic.two-variances" => {
            json!({ "first": 0, "second": 1, "summary": null, "hypothesized": 1, "alternative": "not-equal", "level": 0.95, "normal": false })
        }
        "stat.basic.correlation" => json!({ "columns": [0, 1, 6], "method": "spearman", "level": 0.9 }),
        "stat.basic.covariance" => json!({ "columns": [0, 1] }),
        "stat.basic.outlier" => json!({ "columns": [0, 1], "method": "grubbs", "alternative": "largest", "level": 0.95 }),
        "stat.basic.poisson-fit" => json!({ "column": 6, "frequencies": -1, "historical": null }),
        "stat.anova.one-way" => {
            json!({ "columns": [0], "factor": 2, "equalVariances": true, "level": 0.95, "comparisons": ["tukey", "fisher"] })
        }
        "stat.anova.means" => json!({ "column": 0, "distribution": "normal", "factor": 2, "factor2": -1, "size": null, "alpha": 0.05 }),
        "stat.anova.equal-variances" => json!({ "columns": [0], "factor": 2, "level": 0.95, "normal": false }),
        "stat.quality.gage.crossed" => json!({
            "part": 2, "operator": -1, "column": 0, "method": "anova", "alpha": 0.05, "multiplier": 5.15, "lower": 9, "upper": 12, "tolerance": null, "historical": 0.6,
        }),
        "stat.quality.gage.nested" => json!({
            "part": 6, "operator": 2, "column": 0, "multiplier": 6, "lower": null, "upper": null, "tolerance": 4, "historical": null,
        }),
        "stat.quality.gage.run-chart" => json!({ "part": 6, "operator": 2, "column": 0 }),
        "stat.regression.fitted-line" => json!({
            "response": 0, "predictor": 1, "model": "linear", "level": 0.9, "predict": [181], "showCi": true, "showPi": false, "residuals": true,
        }),
        "stat.regression.fit" => json!({
            "response": 0, "continuous": [1], "categorical": [2], "model": "interactions", "weights": -1, "residuals": true,
            "selection": "stepwise", "alphaEnter": null, "alphaRemove": null, "hierarchical": true,
            "predict": true, "level": 0.9,
        }),
        "stat.anova.glm" => json!({
            "response": 0, "factors": [2], "covariates": [1], "model": "full", "means": true, "comparisons": true,
            "level": 0.9, "residuals": true, "predict": true, "controlFactor": 2, "control": null, "alternative": "greater",
        }),
        // P11: the multivariate methods and MANOVA.
        "stat.multivariate.correspondence" => json!({
            "data": "raw", "rowVariable": 5, "columnVariable": 2, "frequencies": 6, "counts": [], "variables": [], "extraVariables": [],
            "extraRows": "Dent", "extraColumns": "", "components": 2, "map": "rows", "tables": true,
        }),
        // P12: the decision tree.
        "stat.predictive.decision-tree" => json!({
            "response": 2, "classes": false, "continuous": [0, 1], "categorical": [5], "prior": "equal", "priors": null, "maxDepth": null,
            "minSplit": 4, "minLeaf": 1, "validation": "folds", "folds": 3, "share": 0.3, "groups": -1, "seed": 1, "size": "one-se",
            "leaves": null,
        }),
        "stat.multivariate.discriminant" => json!({
            "groups": 2, "predictors": [0, 1], "method": "linear", "prior": "equal", "priors": null, "cross": true, "every": false,
            "summary": false,
        }),
        // P12: the random forest.
        "stat.predictive.random-forest" => json!({
            "response": 0, "classes": false, "event": null, "continuous": [1], "categorical": [2], "groups": -1, "trees": 20,
            "tries": null, "minLeaf": 2, "prior": "data", "validation": "folds", "folds": 3, "share": 0.3, "seed": 5,
        }),
        "stat.multivariate.factor" => json!({
            "columns": [0, 1, 6], "source": "data", "n": null, "matrix": "correlation", "method": "principal", "factors": 2,
            "rotation": "varimax", "gamma": null, "normalize": true, "sort": false, "residuals": false, "scores": false,
        }),
        // P12: gradient boosting.
        "stat.predictive.gradient-boosting" => json!({
            "response": 0, "classes": false, "event": null, "continuous": [1], "categorical": [2], "groups": -1, "trees": 20, "rate": 0.2,
            "limit": "leaves", "size": 4, "minLeaf": 1, "sample": 0.8, "tries": 1, "choose": false, "validation": "folds", "folds": 3,
            "share": 0.3, "prior": "data", "seed": 7,
        }),
        // P12: model comparison.
        "stat.predictive.model-comparison" => json!({
            "response": 0, "classes": false, "event": null, "continuous": [1], "categorical": [2], "groups": -1,
            "candidates": ["linear", "tree"], "measure": "loss", "folds": 3, "alpha": 0.05, "seed": 7,
        }),
        "stat.anova.manova" => json!({
            "responses": [0, 1], "factors": [2], "covariates": [], "model": "full", "means": true, "anovas": true, "matrices": true,
        }),
        "stat.regression.optimizer" => json!({
            "responses": [{ "response": 0, "goal": "target", "lower": 10, "target": 10.5, "upper": 11, "weight": 1, "importance": 2 }],
            "continuous": [1], "categorical": [2], "model": "linear", "level": 0.95,
        }),
        // P11: nonlinear, orthogonal and partial least squares regression.
        "stat.regression.nonlinear" => json!({
            "response": 0, "predictors": [1], "curve": "own", "formula": "a + b*x",
            "parameters": [{ "name": "a", "start": 1, "lower": null, "upper": null, "locked": false }], "method": "gauss-newton",
            "predict": [181], "predictRows": true, "level": 0.9, "showCi": true, "showPi": false, "residuals": true,
        }),
        "stat.regression.pls" => json!({
            "responses": [0], "continuous": [1, 6], "categorical": [3], "components": 3, "validation": "runs", "size": 4, "groups": -1,
            "predict": true, "level": 0.95, "listed": true, "residuals": true,
        }),
        "stat.regression.orthogonal" => json!({
            "response": [0], "predictor": [1], "ratio": 2, "compare": true, "at": [180], "level": 0.95, "leastSquares": true, "residuals": true,
        }),
        "stat.regression.best-subsets" => json!({ "response": 0, "free": [1, 6], "always": [], "best": 2 }),
        "stat.doe.factorial.analyze" => {
            json!({ "response": 0, "factors": [2], "blocks": -1, "order": 2, "curvature": true, "alpha": 0.05, "residuals": true })
        }
        "stat.control-charts.attributes.laney-p" => json!({
            "columns": [6], "subgroup": { "kind": "column", "column": 3 }, "tests": [1, 2], "mean": null, "sigma": null,
        }),
        "stat.control-charts.attributes.laney-u" => json!({
            "columns": [6], "subgroup": { "kind": "number", "value": 4 }, "tests": [1], "mean": null, "sigma": null,
        }),
        "stat.control-charts.individuals.z-mr" => json!({
            "columns": [0], "part": 2, "means": -1, "sigmas": -1, "sigmaBy": "constant", "tests": [1, 2],
        }),
        "stat.control-charts.subgroups.i-mr-r-s" => json!({
            "columns": [0], "layout": "column", "subgroup": { "kind": "number", "value": 2 }, "sigmaMethod": "rbar", "within": "r",
            "tests": [1],
        }),
        "stat.control-charts.rare-events.g" => json!({
            "columns": [6], "baseline": null, "distribution": "weibull", "p": null, "scale": null, "shape": null, "k": 3, "tests": [1, 2], "run": 9,
        }),
        "stat.control-charts.rare-events.t" => json!({
            "columns": [0], "baseline": 6, "distribution": "weibull", "p": null, "scale": null, "shape": null, "k": 3, "tests": [1, 2], "run": 7,
        }),
        "stat.quality.capability.nonnormal" => json!({ "columns": [0], "lsl": 9, "usl": 12, "distribution": "lognormal" }),
        "stat.quality.capability.nonparametric" => json!({ "columns": [0], "lsl": 9, "usl": 12, "confidence": 0.95 }),
        "stat.quality.box-cox" => json!({ "columns": [0], "lsl": null, "usl": null, "lambdaChoice": "rounded", "lambda": null }),
        "stat.quality.tolerance-intervals" => {
            json!({ "columns": [0], "summary": null, "coverage": 0.95, "confidence": 0.95, "interval": "two-sided" })
        }
        "stat.quality.multi-vari" => json!({ "response": 0, "factors": [2], "center": "mean" }),
        "stat.quality.variability" => json!({ "response": 0, "factors": [2], "model": "nested", "sdChart": true }),
        "stat.dominant-cause.measurement-agreement" => json!({ "first": 0, "second": 6, "band": "range", "level": 0.95, "guide": 6 }),
        "stat.dominant-cause.tolerance-parallelogram" => {
            json!({ "x": 1, "y": 0, "lsl": 9, "usl": 12, "band": "sigma", "k": 3, "level": 0.95 })
        }
        "stat.quality.gage.vda-5" => json!({
            "components": [{ "name": "Calibration", "stage": "ms", "kind": "expanded", "value": 0.02, "k": 2 }],
            "readings": 0, "reference": 10, "lsl": 9, "usl": 12, "tolerance": null, "k": 2,
            "qMsLimit": 0.15, "qMpLimit": 0.3, "resolutionLimit": 0.05,
        }),
        // P5's dominant-cause tools.
        "stat.dominant-cause.components-search" | "stat.dominant-cause.variables-search" => {
            json!({ "stage": 3, "name": 2, "best": 0, "worst": 1 })
        }
        "stat.dominant-cause.concentration" => json!({
            "layout": "zones", "zones": 5, "x": -1, "y": -1, "counts": 6, "areas": -1, "columns": 4, "rows": 3,
            "xFrom": null, "xTo": null, "yFrom": null, "yTo": null, "seed": 1, "simulations": 10000,
        }),
        "stat.dominant-cause.end-count" => json!({ "first": 0, "second": 1, "samples": -1, "groups": -1 }),
        "stat.dominant-cause.b-vs-c" => json!({ "better": 0, "current": 1, "direction": "higher" }),
        "stat.dominant-cause.paired-comparisons" | "stat.dominant-cause.product-process-search" => {
            json!({ "columns": [0, 1], "status": 2, "good": "A" })
        }
        "stat.control-charts.acceptance" => json!({
            "columns": [0], "layout": "column", "subgroup": { "kind": "number", "value": 5 }, "lsl": 9, "usl": 12,
            "sigma": null, "sigmaMethod": "pooled", "p1": 0.001, "alpha": 0.05, "p2": null, "beta": 0.1,
        }),
        "stat.dominant-cause.pre-control" => json!({ "column": 0, "lsl": 9.5, "usl": 11.5, "target": null }),
        // P9: trend analysis and decomposition.
        "stat.time-series.trend" => json!({ "column": 0, "model": "linear", "forecasts": 3, "origin": null }),
        "stat.time-series.decomposition" => json!({
            "column": 0, "length": 4, "model": "multiplicative", "components": "trend", "first": 1, "forecasts": 4, "origin": null,
        }),
        // P9: cluster observations and cluster variables.
        "stat.multivariate.cluster-observations" => json!({
            "columns": [0, 1, 6], "labels": 2, "standardize": true, "distance": "euclidean", "linkage": "average",
            "partition": "clusters", "clusters": 3, "similarity": null,
        }),
        "stat.multivariate.cluster-variables" => json!({
            "columns": [0, 1, 6], "distance": "correlation", "linkage": "average", "partition": "clusters", "clusters": 2, "similarity": null,
        }),
        // P9: the correlograms.
        "stat.time-series.autocorrelation" | "stat.time-series.partial-autocorrelation" => {
            json!({ "column": 0, "lags": null, "difference": 0 })
        }
        "stat.time-series.cross-correlation" => json!({ "x": 0, "y": 1, "lags": 3, "difference": 0 }),
        // P9: principal components and item analysis.
        "stat.multivariate.principal-components" => {
            json!({ "columns": [0, 1, 6], "matrix": "correlation", "components": null, "scores": false })
        }
        "stat.multivariate.item" => json!({ "columns": [0, 1, 6], "standardize": false }),
        "stat.time-series.moving-average" => json!({ "column": 0, "length": 3, "centered": false, "forecasts": 2, "origin": null }),
        "stat.time-series.single-exponential" => json!({ "column": 0, "optimal": true, "alpha": 0.2, "forecasts": 2, "origin": null }),
        "stat.time-series.double-exponential" => {
            json!({ "column": 0, "optimal": false, "alpha": 0.3, "gamma": 0.1, "forecasts": 3, "origin": 8 })
        }
        // P10: a report card holds the analysis it checks.
        id if id.starts_with("assistant.") => {
            let command = match id {
                "assistant.msa" => "stat.quality.gage.type-1",
                "assistant.capability" => "stat.quality.capability.normal",
                "assistant.graphs" => "graph.histogram",
                "assistant.tests" => "stat.basic.one-t",
                "assistant.regression" => "stat.regression.fitted-line",
                "assistant.doe" => "stat.doe.factorial.analyze",
                _ => "stat.control-charts.individuals.i-mr",
            };
            // A card checks one column at a time.
            let mut checked = sample(command);
            if let Some(columns) = checked.get_mut("columns").and_then(Json::as_array_mut) {
                columns.truncate(1);
            }
            let mut card = json!({ "analysis": { "command": command, "settings": checked } });
            if matches!(id, "assistant.tests" | "assistant.doe") {
                card["difference"] = json!(0.5);
            }
            if matches!(id, "assistant.tests" | "assistant.regression" | "assistant.capability") {
                card["inOrder"] = json!(true);
            }
            card
        }
        "stat.quality.gage.expanded" => json!({
            "part": 6, "operator": 2, "factors": [5], "column": 0, "fixed": [5], "process": [], "nested": [], "model": "main", "terms": [],
            "alpha": 0.05, "multiplier": 6, "lower": 9, "upper": 12, "tolerance": null, "historical": null,
        }),
        "stat.anova.mixed" => json!({
            "response": 0, "fixed": [], "random": [2], "covariates": [1], "nested": [], "model": "main", "terms": [],
            "method": "reml", "test": "kenwardRoger", "means": true, "comparisons": true, "residuals": true, "predict": false, "level": 0.95,
        }),
        "stat.time-series.arima" => json!({
            "column": 0, "ar": 1, "difference": 0, "ma": 1, "seasonalAr": 0, "seasonalDifference": 0, "seasonalMa": 0, "period": 1,
            "constant": true, "method": "likelihood", "start": null, "forecasts": 3, "origin": null, "confidence": 0.95, "residuals": true,
        }),
        "stat.time-series.best-arima" => json!({
            "column": 0, "difference": 0, "seasonalDifference": 0, "period": 1, "mostAr": 1, "mostMa": 1, "mostSeasonalAr": 0,
            "mostSeasonalMa": 0, "mostTerms": 2, "constant": "both", "criterion": "aicc", "forecasts": 3, "origin": null,
            "confidence": 0.95, "residuals": true,
        }),
        "stat.time-series.dickey-fuller" => json!({
            "column": 0, "terms": "constant", "choice": "aic", "lags": null, "difference": 0, "alpha": 0.05,
        }),
        "stat.reliability.distribution" => json!({
            "time": 0, "end": -1, "status": -1, "censored": null, "stopTime": 11, "stopFailures": null, "frequencies": -1,
            "group": -1, "mode": -1, "analysis": "fit", "distribution": "weibull", "distributions": ["weibull", "lognormal"], "method": "ml",
            "assumed": null, "positions": "median", "estimate": "kaplan-meier", "cuts": [], "percents": [1, 10, 50],
            "times": [10], "confidence": 0.95,
        }),
        // P11: accelerated life testing, regression with life data and probit analysis.
        "stat.reliability.accelerated-life" => json!({
            "times": 0, "ends": -1, "status": -1, "failed": null, "frequency": -1, "family": "weibull",
            "stress": 1, "relation": "power", "stress2": -1, "relation2": "linear", "interaction": false, "design": [1], "design2": [],
            "given": null, "percents": [10, 50], "survivalAt": [9], "level": 0.95, "residuals": true,
        }),
        "stat.reliability.life-regression" => json!({
            "times": 0, "ends": -1, "status": -1, "failed": null, "frequency": -1, "family": "lognormal",
            "continuous": [1], "categorical": [2], "model": "linear", "predict": true,
            "given": null, "percents": [10], "survivalAt": [], "level": 0.9, "residuals": false,
        }),
        "stat.reliability.probit" => json!({
            "response": 6, "trials": 3, "event": null, "stress": 1, "group": 2, "family": "normal", "natural": 0, "estimateNatural": false,
            "percents": [10, 50], "stresses": [11], "level": 0.95,
        }),
        // P11: test plans, warranty analysis and the stability study.
        "stat.reliability.test-plans" => json!({
            "plan": "demonstration", "family": "weibull", "shape": 2, "level": 90, "sizes": [], "goal": "reliability", "value": 1000, "at": 95,
            "failures": [0, 1], "times": [1000, 1500], "target": "percentile", "targetAt": null, "planning": "parameters", "scale": null,
            "known": false, "points": [], "censor": "none", "stops": [], "precisions": [], "bound": "lower", "sides": "two",
            "relation": "arrhenius", "design": null, "stresses": [], "slope": null, "allocation": "optimal", "weights": [],
        }),
        "stat.reliability.stability" => json!({
            "response": 0, "time": 1, "batch": -1, "batches": "fixed", "lower": 0.5, "upper": null, "change": "either", "percent": null,
            "level": 95, "alpha": 0.25, "unit": "month", "residuals": true,
        }),
        "stat.reliability.warranty" => json!({
            "layout": "triangle", "cells": "age", "shipments": 6, "returns": [0, 1], "start": -1, "end": -1, "frequency": -1,
            "family": "weibull", "given": false, "shape": null, "scale": null, "warranty": 12, "ages": [24], "periods": 3,
            "production": [100], "cost": null, "level": 95, "unit": "month",
        }),
        "stat.time-series.winters" => json!({
            "column": 0, "length": 2, "model": "multiplicative", "level": 0.2, "trend": 0.2, "seasonal": 0.2, "optimize": false,
            "forecasts": 4, "origin": null, "confidence": 0.95,
        }),
        // P11: distribution identification, the Johnson transformation and automated capability.
        "stat.quality.distribution-id" => json!({
            "columns": [0], "families": ["normal", "lognormal", "weibull", "gamma3", "johnson"], "percents": [0.135, 50, 99.865],
            "confidence": 0.95, "lambda": "rounded", "criterion": 0.1,
        }),
        "stat.quality.johnson" => json!({ "columns": [0], "criterion": 0.1, "store": true }),
        "stat.quality.capability.automated" => json!({
            "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": 1 }, "lsl": 9, "usl": 12, "alpha": 0.05, "confidence": 0.95,
        }),
        "stat.quality.oee" => json!({
            "entry": "columns", "labels": 2, "planned": 1, "downtime": 6, "breakdowns": -1, "setups": -1, "smallStops": -1,
            "cycle": 3, "cycleValue": null, "total": 1, "good": 0, "startupRejects": -1,
            "numbers": { "planned": null, "downtime": null, "breakdowns": null, "setups": null, "smallStops": null, "total": null, "good": null, "startupRejects": null },
            "timeUnit": "minutes", "cycleUnit": "seconds",
        }),
        "stat.quality.acceptance-sampling" => json!({
            "kind": "attributes", "mode": "create", "distribution": "binomial", "sigma": "unknown", "aql": 0.01, "rql": 0.05,
            "alpha": 0.05, "beta": 0.1, "lot": 2000, "sizes": [], "acceptance": [],
        }),
        "stat.quality.capability.between-within" => json!({
            "columns": [0], "layout": "column", "subgroup": { "kind": "number", "value": 5 }, "lsl": 9, "usl": 12, "method": "pooled", "unbiased": true,
        }),
        "stat.quality.capability.batch" => json!({
            "columns": [0], "layout": "column", "subgroup": { "kind": "column", "column": 2 }, "lsl": 9, "usl": 12,
        }),
        "stat.quality.capability.binomial" => json!({ "columns": [6], "size": { "kind": "column", "column": 3 }, "confidence": 0.95 }),
        "stat.quality.capability.poisson" => json!({
            "columns": [6], "size": { "kind": "number", "value": 5 }, "confidence": 0.95, "opportunities": 4,
        }),
        "stat.control-charts.multivariate.t-squared" => json!({
            "columns": [0, 1], "size": 1, "baseline": null, "mean": null, "covariance": null, "estimatedFrom": null, "alpha": 0.00135,
        }),
        "stat.control-charts.multivariate.generalized-variance" => json!({
            "columns": [0, 1], "size": 5, "baseline": null, "mean": null, "covariance": null, "determinant": null, "k": 3,
        }),
        "stat.control-charts.multivariate.mewma" => json!({
            "columns": [0, 1], "size": 1, "baseline": null, "mean": null, "covariance": null, "lambda": 0.1, "h": 10, "arl": 200,
        }),
        "stat.control-charts.subgroups.zone" => json!({
            "columns": [0], "layout": "column", "subgroup": { "kind": "number", "value": 2 }, "sigmaMethod": "pooled", "mean": null,
            "sigma": null, "weights": [0, 2, 4, 8], "reset": true,
        }),
        "stat.control-charts.time-weighted.moving-average" => json!({
            "columns": [0], "layout": "column", "subgroup": { "kind": "number", "value": 1 }, "target": null, "sigma": null,
            "sigmaMethod": "pooled", "span": 3, "width": 3,
        }),
        "stat.control-charts.time-weighted.ewma" => json!({
            "columns": [0], "layout": "column", "subgroup": { "kind": "number", "value": 2 }, "target": 10.5, "sigma": null,
            "sigmaMethod": "sbar", "lambda": 0.2, "width": 2.7,
        }),
        "stat.control-charts.time-weighted.cusum" => json!({
            "columns": [0], "layout": "column", "subgroup": { "kind": "number", "value": 1 }, "target": 10.5, "sigma": 0.5,
            "sigmaMethod": "pooled", "k": 0.5, "h": 4,
        }),
        "stat.doe.factorial.binary" => json!({
            "response": 6, "trials": 3, "event": null, "factors": [2], "levels": null, "blocks": -1, "order": 1, "curvature": true,
            "link": "logit", "alpha": 0.05, "residuals": true,
        }),
        "stat.doe.response-surface.analyze" => {
            json!({ "response": 0, "factors": [1, 6], "blocks": -1, "model": "full", "alpha": 0.05, "residuals": true })
        }
        // P11: screening and split-plot designs.
        "stat.doe.screening.analyze" => json!({
            "response": 0, "factors": [1, 2], "levels": [[178, 186], null], "blocks": -1, "terms": "interactions",
            "selection": "forwardAicc", "alphaEnter": null, "alphaRemove": null, "hierarchical": true, "alpha": 0.05, "residuals": true,
        }),
        "stat.doe.factorial.analyze-split-plot" => json!({
            "response": 0, "hard": [2], "easy": [5], "plots": 6, "blocks": -1, "order": 2, "alpha": 0.05, "residuals": true,
        }),
        "stat.doe.taguchi.analyze" => json!({ "responses": [0, 6], "factors": [2], "signal": "nominal", "alpha": 0.05 }),
        "stat.doe.mixture.analyze" => json!({
            "response": 0, "components": [1, 6], "blocks": -1, "model": "quadratic", "pseudo": false, "alpha": 0.05, "trace": true, "residuals": true,
        }),
        // P11: repairable systems, the two molds, each watched until its last repair.
        "stat.reliability.repairable" => json!({
            "time": 0, "status": -1, "ended": null, "system": 2, "group": 3, "cost": 1, "model": "power-law", "method": "conditional",
            "level": 0.9, "at": [10.0], "ahead": 5.0,
        }),
        // P11: Cox regression, each row failing or running by its mold.
        "stat.reliability.cox" => json!({
            "time": 0, "start": 6, "status": 2, "censored": "B", "continuous": [1], "categorical": [], "model": "linear", "strata": [3],
            "cluster": 5, "ties": "efron", "level": 0.95, "transform": "log", "times": [10.0], "residuals": true, "predict": true,
        }),
        "stat.regression.binary-logistic" => json!({
            "response": 2, "trials": -1, "event": "B", "continuous": [1], "categorical": [], "model": "linear", "link": "logit", "level": 0.95, "residuals": true, "predict": true,
        }),
        "stat.regression.ordinal-logistic" => json!({
            "response": 5, "frequencies": 6, "order": ["Scratch", "Dent", "Chip", "Crack"], "continuous": [1], "categorical": [2],
            "model": "linear", "link": "normit", "level": 0.95, "predict": true,
        }),
        "stat.regression.nominal-logistic" => json!({
            "response": 5, "frequencies": -1, "reference": "Dent", "continuous": [1], "categorical": [], "model": "quadratic", "level": 0.9, "predict": false,
        }),
        "stat.regression.poisson" => json!({
            "response": 6, "exposure": 3, "continuous": [1], "categorical": [], "model": "linear", "level": 0.95, "residuals": true, "predict": true,
        }),
        "stat.quality.gage.emp" => {
            json!({ "part": 6, "operator": 2, "column": 0, "method": "xbarR", "alpha": 0.1, "decision": 0.01, "increment": 0.1 })
        }
        "stat.quality.gage.linearity-bias" => json!({ "reference": 6, "column": 0, "variation": 12, "method": "range" }),
        "stat.quality.gage.attribute" => json!({
            "part": 1, "reference": 0, "column": 6, "data": "summarized", "trials": 3, "accept": "", "side": "upper", "limit": 10.5, "method": "regression",
        }),
        "stat.quality.attribute-agreement" => {
            json!({ "rating": 5, "sample": 3, "appraiser": 2, "standard": -1, "ordered": false, "level": 0.95 })
        }
        "stat.quality.gage.type-1" => json!({
            "column": 0, "reference": 10.5, "lower": null, "upper": null, "tolerance": 4, "percent": 20, "multiplier": 6, "resolution": 0.1,
        }),
        "stat.anova.main-effects" => json!({ "columns": [0, 1], "factors": [2, 5] }),
        "stat.anova.interaction" => json!({ "columns": [0], "factors": [2, 5], "full": true }),
        "stat.tables.tally" => json!({ "columns": [2, 5], "percents": true, "cumulative": true }),
        "stat.tables.cross-tabulation" => json!({
            "rowVariable": 5, "columnVariable": 2, "frequencies": 6, "percents": "row", "expected": true, "contributions": true, "residuals": true,
        }),
        "stat.tables.chi-square-fit" => json!({ "column": 6, "summarized": true, "names": 5, "test": "historical", "proportions": 3 }),
        "stat.tables.tabulated" => json!({
            "rowVariable": 5, "columnVariable": 2, "layerVariable": -1, "columns": [0, 1],
            "statistics": ["count", "mean", "stdev", "median", "rowPercent"],
        }),
        "graph.advanced.heatmap" => json!({
            "rowVariable": 5, "columnVariable": 2, "value": 0, "statistic": "mean", "rowOrder": "cluster", "columnOrder": "mean",
            "scale": "diverging", "center": 10.5, "low": null, "high": 11, "show": true,
        }),
        "graph.builder" => json!({
            "type": "individual", "ys": [0, 1], "x": 2, "color": -1, "panel": 5, "size": -1, "statistic": "mean", "overlay": false,
            "connect": true, "means": true, "fit": false, "shared": true, "title": "By mold",
            "filter": { "column": 6, "levels": ["0", "1", "2"], "low": null, "high": null },
        }),
        "graph.advanced.correlogram" => {
            json!({ "columns": [0, 1, 6], "method": "spearman", "level": 0.9, "order": "cluster", "shape": "square" })
        }
        "stat.nonparametrics.sign" => json!({ "columns": [0, 1], "hypothesized": 10, "alternative": "greater", "level": 0.9 }),
        "stat.nonparametrics.wilcoxon" => json!({ "columns": [0], "hypothesized": null, "alternative": "not-equal", "level": 0.95 }),
        "stat.nonparametrics.mann-whitney" => {
            json!({ "first": 0, "second": 1, "hypothesized": -170, "alternative": "less", "level": 0.95 })
        }
        "stat.nonparametrics.kruskal-wallis" | "stat.nonparametrics.mood-median" => json!({ "column": 0, "factor": 5 }),
        "stat.nonparametrics.friedman" => json!({ "column": 0, "treatment": 2, "block": 5 }),
        "stat.nonparametrics.runs" => json!({ "columns": [0, 1], "above": 10.5 }),
        "stat.equivalence.one-sample" => json!({
            "column": 0, "summary": null, "target": 10, "multiply": true, "hypothesis": "between", "lower": -0.05, "upper": 0.05, "level": 0.95,
        }),
        "stat.equivalence.two-sample" => json!({
            "test": 0, "reference": 1, "summary": null, "form": "ratio", "pooled": false, "hypothesis": "greater", "lower": 0.05, "upper": null, "level": 0.9,
        }),
        "stat.equivalence.paired" => {
            json!({ "test": 0, "reference": 6, "form": "difference", "hypothesis": "less", "lower": null, "upper": 1, "level": 0.95 })
        }
        "stat.equivalence.crossover" => json!({
            "column": 0, "subject": 5, "period": 6, "treatment": 2, "testLevel": "B", "form": "log", "hypothesis": "between", "lower": 0.8, "upper": 1.25, "level": 0.9,
        }),
        "stat.power.one-z" | "stat.power.one-t" | "stat.power.paired-t" => {
            json!({ "sizes": [10, 20], "differences": [0.5, 1], "powers": [], "sigma": 1.2, "alternative": "not-equal", "alpha": 0.05 })
        }
        "stat.power.two-t" => {
            json!({ "sizes": [], "differences": [1], "powers": [0.8, 0.9], "sigma": 2, "alternative": "greater", "alpha": 0.05 })
        }
        "stat.power.one-proportion" => {
            json!({ "sizes": [50], "proportions": [], "powers": [0.8], "hypothesized": 0.3, "alternative": "not-equal", "alpha": 0.05 })
        }
        "stat.power.two-proportions" => {
            json!({ "sizes": [], "proportions": [0.15], "powers": [0.8], "baseline": 0.1, "alternative": "greater", "alpha": 0.05 })
        }
        "stat.power.one-variance" => {
            json!({ "sizes": [20], "ratios": [1.5, 2], "powers": [], "scale": "stdev", "alternative": "greater", "alpha": 0.05 })
        }
        "stat.power.two-variances" => json!({
            "sizes": [], "ratios": [2], "powers": [0.9], "scale": "variance", "method": "levene", "alternative": "not-equal", "alpha": 0.1,
        }),
        "stat.power.one-way" => json!({ "sizes": [5, 10], "differences": [2], "powers": [], "levels": 4, "sigma": 1.5, "alpha": 0.05 }),
        "stat.power.estimation" => json!({
            "parameter": "proportion", "planning": 0.1, "known": false, "length": 1, "margins": [0.03, 0.05], "sizes": [], "interval": "two-sided", "level": 95,
        }),
        "stat.power.factorial" => json!({
            "factors": 3, "corners": 8, "order": 2, "replicates": [2, 3], "effects": [1.5], "powers": [],
            "centers": 2, "blocks": false, "curvature": true, "sigma": 2, "alpha": 0.05,
        }),
        "stat.power.plackett-burman" => json!({
            "factors": 7, "corners": 12, "replicates": [], "effects": [2, 3], "powers": [0.8],
            "centers": 0, "blocks": true, "curvature": true, "sigma": 1, "alpha": 0.05,
        }),
        "stat.power.tolerance-intervals" => json!({
            "coverage": 95, "targets": [], "sizes": [100, 1000], "interval": "one-sided", "level": 95, "probability": 0.05,
        }),
        "stat.resampling.bootstrap-one" => json!({
            "columns": [0, 1], "statistic": "median", "resamples": 500, "seed": 7, "interval": "two-sided", "level": 0.9,
        }),
        "stat.resampling.bootstrap-two" => json!({
            "first": 0, "second": 1, "statistic": "mean", "resamples": 500, "seed": 7, "interval": "lower", "level": 0.95,
        }),
        "stat.resampling.randomization" => json!({
            "first": 0, "second": 1, "statistic": "median", "alternative": "greater", "method": "sampled", "resamples": 500, "seed": 7,
        }),
        "graph.histogram" => json!({ "columns": [0], "fit": true }),
        "graph.boxplot" => json!({ "columns": [0], "group": 2, "showMean": true }),
        "graph.individual-value" => json!({ "columns": [0, 1], "group": -1, "showMean": false }),
        "graph.time-series" => json!({ "columns": [0, 1], "stamp": 4, "overlay": false }),
        "graph.probability" => json!({ "columns": [0], "distribution": "weibull", "level": 95 }),
        "graph.distribution" => {
            json!({ "distributions": [{ "id": "normal", "values": [0, 1] }], "shade": { "by": "x", "area": "right", "values": [1.5] } })
        }
        "graph.dotplot" => json!({ "columns": [0], "group": 2 }),
        "graph.interval" => json!({ "columns": [0], "group": 2, "bars": "ci", "level": 95, "pooled": true, "showData": true }),
        "graph.scatterplot" => json!({ "ys": [0], "x": 1, "group": 2, "line": "linear" }),
        "graph.matrix" => json!({ "columns": [0, 1, 6], "group": -1, "layout": "lower", "line": true }),
        "graph.bubble" => json!({ "y": 0, "x": 1, "size": 6, "group": 2, "label": 5 }),
        "graph.bar" => {
            json!({ "bars": "function", "ys": [0], "stat": "mean", "categories": [2, 5], "layout": "cluster", "percent": "none", "order": "alphabetical", "labels": true })
        }
        "graph.advanced.parallel" => json!({ "columns": [0, 1, 6], "scale": "range", "flipped": [1], "group": 2, "top": "A" }),
        "graph.advanced.binned-scatterplot" => json!({
            "y": 0, "x": 1, "shape": "hexagons", "rule": "count", "xBins": 4, "yBins": 5, "xWidth": null, "yWidth": null,
            "xStart": null, "yStart": null, "means": true, "scale": "log",
        }),
        "graph.advanced.wafer" => json!({
            "x": 0, "y": 6, "measure": "value", "value": 1, "pass": null, "wafer": 2, "layout": "each", "diameter": 100, "notch": "top",
            "exclusion": 3, "rings": 4, "scale": "diverging", "target": 181, "smooth": true,
        }),
        "graph.3d.contour" | "graph.3d.surface" | "graph.3d.wireframe" => json!({ "z": 0, "y": 1, "x": 6, "mesh": 12, "levels": 4 }),
        "graph.pie" => {
            json!({ "pies": "table", "columns": [6], "categories": 5, "by": 2, "order": "decreasing", "combine": 5, "labels": "both" })
        }
        "stat.control-charts.subgroups.xbar-r" => chart(json!([0]), number(2.0)),
        "stat.control-charts.subgroups.xbar-s" => chart(json!([0]), number(5.0)),
        "stat.control-charts.subgroups.xbar" => chart(json!([0]), by_column),
        "stat.control-charts.subgroups.r" | "stat.control-charts.subgroups.s" => chart(json!([0]), number(2.0)),
        "stat.control-charts.individuals.i-mr" => merged(chart(json!([0, 1]), number(1.0)), json!({ "stage": 2 })),
        "stat.control-charts.individuals.i" | "stat.control-charts.individuals.mr" => chart(json!([0]), number(1.0)),
        "stat.control-charts.attributes.p" => merged(chart(json!([6]), sizes), json!({ "historical": { "mean": [0.2], "sigma": [] } })),
        "stat.control-charts.attributes.np" => chart(json!([6]), number(5.0)),
        "stat.control-charts.attributes.c" => chart(json!([6]), number(1.0)),
        "stat.control-charts.attributes.u" => chart(json!([6]), sizes),
        "stat.quality.run-chart" => json!({ "layout": "column", "columns": [0], "subgroup": number(1.0), "plot": "mean" }),
        "stat.quality.pareto" => json!({ "defects": 5, "frequencies": 6, "by": -1, "combine": 95 }),
        "stat.quality.cause-effect" => {
            json!({ "effect": "Cracks", "branches": [{ "label": "", "column": 5 }, { "label": "Machine", "column": -1 }], "dropEmpty": false })
        }
        "stat.quality.chunky-data" => json!({ "layout": "rows", "columns": [0, 1], "subgroup": number(1.0), "increment": null }),
        "stat.quality.capability.normal" => capability(),
        "stat.quality.capability.summary" => merged(capability(), json!({ "confidence": null, "tests": [1, 2, 5] })),
        _ => panic!("no sample for {id}"),
    }
}

fn first_run(id: &str, worksheet: &Worksheet) -> AnalysisRun {
    analysis_run(id, worksheet, &sample(id), DEFAULT_REGIONAL, &natural).unwrap()
}

fn saved_settings(run: &AnalysisRun) -> Json {
    to_serde(run.source.get("settings").unwrap())
}

fn rerun_with(id: &str, settings: &Json, worksheet: &Worksheet) -> Rerun {
    rerun(id, &from_serde(settings), worksheet, DEFAULT_REGIONAL, &natural).unwrap()
}

/// What a rerun gives, as v1's tests compared it.
#[derive(Debug, PartialEq)]
enum Outcome {
    Run,
    Missing(Vec<String>),
    Invalid,
}

fn outcome(rerun: Rerun) -> Outcome {
    match rerun {
        Rerun::Run(_) => Outcome::Run,
        Rerun::Missing(missing) => Outcome::Missing(missing),
        Rerun::Invalid => Outcome::Invalid,
    }
}

/// The sample's saved settings with these fields changed, run again on the sheet.
fn changed(id: &str, change: Json) -> Outcome {
    let sheet = sheet();
    let settings = merged(saved_settings(&first_run(id, &sheet)), change);
    outcome(rerun_with(id, &settings, &sheet))
}

#[test]
fn keep_their_settings_by_column_name_and_run_them_again_wherever_the_columns_moved() {
    assert_eq!(ANALYSES.len(), 202);
    let (sheet, moved) = (sheet(), moved());
    for (id, _) in ANALYSES {
        let first = first_run(id, &sheet);
        assert!(
            first.file_name.ends_with(".py")
                && first.file_name[..first.file_name.len() - 3].bytes().all(|b| b.is_ascii_lowercase() || b == b'_'),
            "{id}"
        );
        // The settings name their columns; none is written as a position.
        let written = js::stringify(first.source.get("settings").unwrap());
        for reference in js::array(first.source.get("columns")).unwrap() {
            assert!(written.contains(&js::stringify(reference)), "{id}: {written}");
        }
        assert_eq!(read_source(Some(&js::parse(&js::stringify(&first.source)).unwrap())).as_ref(), Some(&first.source), "{id}");
        // Unchanged data: the same script. Columns moved: still the same script, found by name.
        let settings = saved_settings(&first);
        let Rerun::Run(same) = rerun_with(id, &settings, &sheet) else { panic!("{id} did not run again") };
        assert_eq!(same.script.code, first.script.code, "{id}");
        let Rerun::Run(there) = rerun_with(id, &settings, &moved) else { panic!("{id} did not run on the moved columns") };
        assert_eq!(there.script.code, first.script.code, "{id}");
        assert_eq!(there.source, first.source, "{id}");
    }
}

#[test]
fn names_the_columns_a_result_needs_that_the_worksheet_no_longer_has() {
    let sheet = sheet();
    let run = first_run("graph.scatterplot", &sheet);
    assert_eq!(to_serde(run.source.get("columns").unwrap()), json!(["Strength", "Temp", "Mold"]));
    let mut renamed = sheet.clone();
    renamed.columns[1].name = "Temperature".into();
    renamed.columns[2].name = String::new();
    assert_eq!(
        outcome(rerun_with("graph.scatterplot", &saved_settings(&run), &renamed)),
        Outcome::Missing(vec!["Temp".into(), "Mold".into()])
    );
}

#[test]
fn splits_a_two_sample_t_stacked_in_one_column_by_its_two_groups() {
    let sheet = sheet();
    // Settings saved before the stacked layout, without its fields, still run.
    let old = json!({ "first": "Strength", "second": "Temp", "summary": null, "hypothesized": 0, "alternative": "less", "level": 95, "pooled": true });
    assert_eq!(outcome(rerun_with("stat.basic.two-t", &old, &sheet)), Outcome::Run);
    let stacked = json!({
        "first": null, "second": null, "samples": "Strength", "groups": "Mold", "summary": null,
        "hypothesized": 0, "alternative": "not-equal", "level": 95, "pooled": false,
    });
    let Rerun::Run(run) = rerun_with("stat.basic.two-t", &stacked, &sheet) else { panic!("no run") };
    assert_eq!(run.input["first"], json!({ "values": [10.2, 9.9, 10.5, 10.9, 10.4] }));
    assert_eq!(run.input["second"], json!({ "values": [10.8, 11.1, 10.0, 11.3, 10.6] }));
    assert_eq!(run.meta["names"], json!(["A", "B"]));
    assert_eq!((run.meta["response"].clone(), run.meta["groups"].clone()), (json!("Strength"), json!("Mold")));
    assert!(run.script.code.contains("# Strength, split by the groups in Mold."));
    assert_eq!(to_serde(run.source.get("columns").unwrap()), json!(["Strength", "Mold"]));
    // Three groups are one too many.
    let mut three = sheet.clone();
    three.columns[2].values[0] = Some(statlab_data::worksheet::Value::Text("C".into()));
    let error = statlab_report::scripts::analyses::rerun("stat.basic.two-t", &from_serde(&stacked), &three, DEFAULT_REGIONAL, &natural);
    let Err(message) = error else { panic!("three groups ran") };
    assert!(message.contains("exactly 2 groups; Mold has 3"), "{message}");
}

#[test]
fn refuses_settings_that_are_not_of_the_commands_shape_whatever_the_file_says() {
    let sheet = sheet();
    let histogram = |settings: Json| outcome(rerun_with("graph.histogram", &settings, &sheet));
    assert_eq!(histogram(json!({ "columns": ["Strength"], "fit": "yes" })), Outcome::Invalid);
    assert_eq!(histogram(json!({ "columns": [], "fit": true })), Outcome::Invalid);
    assert_eq!(histogram(json!({ "columns": ["Strength"], "fit": true, "extra": 1 })), Outcome::Invalid);
    assert_eq!(histogram(json!({ "columns": ["Strength"] })), Outcome::Invalid);
    assert_eq!(histogram(json!({ "columns": ["Strength"], "fit": true })), Outcome::Run);
    // A number field cannot smuggle text into the Python.
    assert_eq!(changed("graph.interval", json!({ "level": "95); import os #" })), Outcome::Invalid);
    // Checks beyond the shape: a normal distribution needs σ > 0.
    assert_eq!(
        outcome(rerun_with(
            "graph.distribution",
            &json!({ "distributions": [{ "id": "normal", "values": [0, -1] }], "shade": null }),
            &sheet
        )),
        Outcome::Invalid
    );
    // A power calculation takes values for exactly two of its three lists, and proportions within (0, 1).
    assert_eq!(changed("stat.power.one-t", json!({ "powers": [0.8] })), Outcome::Invalid);
    assert_eq!(changed("stat.power.one-t", json!({ "sizes": [], "powers": [0.8] })), Outcome::Run);
    assert_eq!(changed("stat.power.one-t", json!({ "sizes": [1] })), Outcome::Invalid);
    assert_eq!(changed("stat.power.one-proportion", json!({ "hypothesized": 1 })), Outcome::Invalid);
    assert_eq!(changed("stat.power.one-way", json!({ "differences": [-1] })), Outcome::Invalid);
    // A designed experiment's planned levels: one entry for each factor, each low below high, or none.
    assert_eq!(changed("stat.doe.factorial.analyze", json!({ "levels": [[1, 2], [3, 4]] })), Outcome::Invalid);
    assert_eq!(changed("stat.doe.factorial.analyze", json!({ "levels": [[2, 1]] })), Outcome::Invalid);
    assert_eq!(changed("stat.doe.factorial.analyze", json!({ "levels": [[1]] })), Outcome::Invalid);
    assert_eq!(changed("stat.doe.factorial.analyze", json!({ "levels": [null] })), Outcome::Run);
    assert_eq!(changed("stat.doe.factorial.analyze", json!({ "levels": null })), Outcome::Run);
    assert_eq!(changed("stat.doe.response-surface.analyze", json!({ "levels": [[178, 186], null] })), Outcome::Run);
    assert_eq!(changed("stat.doe.response-surface.analyze", json!({ "levels": [[178, 186]] })), Outcome::Invalid);
    // A design's power takes a design that exists: a factorial's run count among its fractions, a
    // Plackett-Burman's runs more than its factors.
    assert_eq!(changed("stat.power.factorial", json!({ "corners": 6 })), Outcome::Invalid);
    assert_eq!(changed("stat.power.factorial", json!({ "corners": 4 })), Outcome::Run);
    assert_eq!(changed("stat.power.factorial", json!({ "order": 4 })), Outcome::Invalid);
    assert_eq!(changed("stat.power.plackett-burman", json!({ "factors": 12 })), Outcome::Invalid);
    assert_eq!(changed("stat.power.plackett-burman", json!({ "corners": 16 })), Outcome::Invalid);
    assert_eq!(changed("stat.power.plackett-burman", json!({ "effects": [0] })), Outcome::Invalid);
    assert_eq!(changed("stat.power.estimation", json!({ "sizes": [10] })), Outcome::Invalid);
    // A test plan: sizes or times, a shape, and what its kind needs.
    assert_eq!(changed("stat.reliability.test-plans", json!({ "sizes": [10] })), Outcome::Invalid);
    assert_eq!(changed("stat.reliability.test-plans", json!({ "sizes": [10], "times": [] })), Outcome::Run);
    assert_eq!(changed("stat.reliability.test-plans", json!({ "shape": null })), Outcome::Invalid);
    assert_eq!(changed("stat.reliability.test-plans", json!({ "times": [-1] })), Outcome::Invalid);
    assert_eq!(changed("stat.reliability.test-plans", json!({ "plan": "estimation" })), Outcome::Invalid);
    assert_eq!(changed("stat.reliability.stability", json!({ "lower": null })), Outcome::Invalid);
    assert_eq!(changed("stat.reliability.stability", json!({ "lower": 2, "upper": 1 })), Outcome::Invalid);
    assert_eq!(changed("stat.reliability.stability", json!({ "batches": "random", "percent": 95 })), Outcome::Invalid);
    assert_eq!(changed("stat.reliability.stability", json!({ "percent": 95, "upper": 200 })), Outcome::Run);
    assert_eq!(changed("stat.reliability.warranty", json!({ "returns": [] })), Outcome::Invalid);
    assert_eq!(changed("stat.reliability.warranty", json!({ "layout": "intervals" })), Outcome::Invalid);
    assert_eq!(changed("stat.reliability.warranty", json!({ "given": true, "scale": 100 })), Outcome::Invalid);
    assert_eq!(changed("stat.reliability.warranty", json!({ "given": true, "scale": 100, "family": "exponential" })), Outcome::Run);
    assert_eq!(changed("stat.power.estimation", json!({ "planning": 1.5 })), Outcome::Invalid);
    assert_eq!(changed("stat.power.estimation", json!({ "parameter": "rate", "planning": 1.5 })), Outcome::Run);
    assert_eq!(changed("stat.power.tolerance-intervals", json!({ "targets": [94], "sizes": [] })), Outcome::Invalid);
    assert_eq!(changed("stat.power.tolerance-intervals", json!({ "probability": 0.96 })), Outcome::Invalid);
    assert_eq!(changed("stat.resampling.bootstrap-one", json!({ "statistic": "range" })), Outcome::Invalid);
    assert_eq!(changed("stat.resampling.bootstrap-one", json!({ "resamples": 0 })), Outcome::Invalid);
    assert_eq!(changed("stat.resampling.bootstrap-one", json!({ "level": 0.4 })), Outcome::Invalid);
    assert_eq!(changed("stat.resampling.bootstrap-two", json!({ "statistic": "stdev" })), Outcome::Invalid);
    assert_eq!(changed("stat.resampling.bootstrap-two", json!({ "second": 0 })), Outcome::Invalid);
    assert_eq!(changed("stat.resampling.randomization", json!({ "seed": 1.5 })), Outcome::Invalid);
    assert_eq!(changed("stat.resampling.randomization", json!({ "method": "auto" })), Outcome::Run);
    // A bar chart: percents only of values that add up, and counts need a category.
    assert_eq!(changed("graph.bar", json!({ "percent": "total" })), Outcome::Invalid);
    assert_eq!(changed("graph.bar", json!({ "percent": "total", "stat": "sum" })), Outcome::Run);
    assert_eq!(changed("graph.bar", json!({ "bars": "counts" })), Outcome::Invalid);
    assert_eq!(changed("graph.bar", json!({ "bars": "counts", "ys": [] })), Outcome::Run);
    assert_eq!(changed("graph.bar", json!({ "ys": ["Strength", "Temp"] })), Outcome::Invalid);
    assert_eq!(changed("graph.bar", json!({ "percent": "category", "stat": "count", "categories": ["Mold"] })), Outcome::Invalid);
    // A pie of a table needs its column of labels.
    assert_eq!(changed("graph.pie", json!({ "categories": null })), Outcome::Invalid);
}

#[test]
fn refuses_what_the_dialogs_would_not_let_through_since_a_recipe_can_say_anything() {
    use Outcome::{Invalid, Run};
    let cases = [
        // Subgroup charts: subgroups of at least 2 values, and one subgroup per row needs 2 columns or more.
        ("stat.control-charts.subgroups.xbar-r", json!({ "subgroup": number(1.0) }), Invalid),
        ("stat.control-charts.subgroups.xbar-r", json!({ "subgroup": number(2.5) }), Invalid),
        ("stat.control-charts.subgroups.xbar-r", json!({ "layout": "rows" }), Invalid),
        ("stat.control-charts.subgroups.xbar-r", json!({ "layout": "rows", "columns": ["Strength", "Temp"] }), Run),
        // Other charts take their values one per row.
        ("stat.control-charts.individuals.i-mr", json!({ "layout": "rows" }), Invalid),
        // P and NP charts count whole items; a U chart's sizes may be any positive amount.
        ("stat.control-charts.attributes.np", json!({ "subgroup": number(0.0) }), Invalid),
        ("stat.control-charts.attributes.np", json!({ "subgroup": number(4.5) }), Invalid),
        ("stat.control-charts.attributes.u", json!({ "subgroup": number(4.5) }), Run),
        ("stat.control-charts.attributes.u", json!({ "subgroup": number(0.0) }), Invalid),
        // Known values: a proportion between 0 and 1, positive counts and standard deviations.
        ("stat.control-charts.attributes.p", json!({ "historical": { "mean": [1.2], "sigma": [] } }), Invalid),
        ("stat.control-charts.attributes.c", json!({ "historical": { "mean": [0], "sigma": [] } }), Invalid),
        ("stat.control-charts.subgroups.xbar-r", json!({ "historical": { "mean": [-3], "sigma": [0] } }), Invalid),
        ("stat.control-charts.subgroups.xbar-r", json!({ "historical": { "mean": [-3, null], "sigma": [null] } }), Run),
        // Capability: a specification limit or two in order, one column (or 2 or more as rows), whole subgroup sizes.
        ("stat.quality.capability.normal", json!({ "lsl": null, "usl": null }), Invalid),
        ("stat.quality.capability.normal", json!({ "lsl": 12, "usl": 9 }), Invalid),
        ("stat.quality.capability.normal", json!({ "lsl": null }), Run),
        ("stat.quality.capability.normal", json!({ "columns": ["Strength", "Temp"] }), Invalid),
        ("stat.quality.capability.normal", json!({ "layout": "rows", "columns": ["Strength", "Temp"] }), Run),
        ("stat.quality.capability.normal", json!({ "subgroup": number(1.5) }), Invalid),
        ("stat.quality.capability.normal", json!({ "historical": { "mean": null, "sigma": 0 } }), Invalid),
        ("stat.quality.capability.normal", json!({ "confidence": { "level": 30, "sides": "two" } }), Invalid),
        // Run chart and chunky-data check: whole subgroup sizes; rows need 2 columns or more.
        ("stat.quality.run-chart", json!({ "subgroup": number(0.5) }), Invalid),
        ("stat.quality.chunky-data", json!({ "columns": ["Strength"] }), Invalid),
        // Percents strictly between 0 and 100 for Other.
        ("stat.quality.pareto", json!({ "combine": 100 }), Invalid),
        ("stat.quality.pareto", json!({ "combine": null }), Run),
        ("graph.pie", json!({ "combine": 100 }), Invalid),
        // Confidence levels from 50% to 99.9%, as the dialogs take them.
        ("graph.interval", json!({ "level": 30 }), Invalid),
        ("graph.interval", json!({ "level": 30, "bars": "se" }), Run),
        ("graph.probability", json!({ "level": 30 }), Invalid),
        // A cause-and-effect diagram needs something to draw.
        ("stat.quality.cause-effect", json!({ "effect": " ", "branches": [{ "label": " ", "column": null }] }), Invalid),
        // Tests of means: their data from columns or from a summary, never both or neither; a
        // known σ and standard deviations above 0; two different columns.
        ("stat.basic.one-z", json!({ "sigma": 0 }), Invalid),
        ("stat.basic.one-z", json!({ "columns": [] }), Invalid),
        ("stat.basic.one-z", json!({ "columns": [], "summary": { "n": 1, "mean": 3 } }), Run),
        ("stat.basic.one-z", json!({ "summary": { "n": 1, "mean": 3 } }), Invalid),
        ("stat.basic.one-t", json!({ "columns": [], "summary": { "n": 1, "mean": 3, "stdev": 1 } }), Invalid),
        ("stat.basic.one-t", json!({ "columns": [], "summary": { "n": 5, "mean": 3, "stdev": 0 } }), Invalid),
        ("stat.basic.one-t", json!({ "columns": [], "summary": { "n": 5, "mean": 3, "stdev": 1 } }), Run),
        ("stat.basic.one-t", json!({ "level": 100 }), Invalid),
        ("stat.basic.two-t", json!({ "second": "Strength" }), Invalid),
        ("stat.basic.two-t", json!({ "second": null }), Invalid),
        // Both samples in one column, split by a column of groups, in place of the two columns.
        ("stat.basic.two-t", json!({ "first": null, "second": null, "samples": "Strength", "groups": "Mold" }), Run),
        ("stat.basic.two-t", json!({ "samples": "Strength", "groups": "Mold" }), Invalid),
        ("stat.basic.two-t", json!({ "first": null, "second": null, "samples": "Strength", "groups": "Strength" }), Invalid),
        ("stat.basic.two-t", json!({ "first": null, "second": null, "samples": "Strength", "groups": null }), Invalid),
        (
            "stat.basic.two-t",
            json!({ "first": null, "second": null, "summary": { "first": { "n": 5, "mean": 3, "stdev": 1 }, "second": { "n": 8, "mean": 4, "stdev": 2 } } }),
            Run,
        ),
        (
            "stat.basic.two-t",
            json!({ "summary": { "first": { "n": 5, "mean": 3, "stdev": 1 }, "second": { "n": 8, "mean": 4, "stdev": 2 } } }),
            Invalid,
        ),
        ("stat.basic.paired-t", json!({ "first": null, "second": null, "summary": { "n": 5, "mean": 0.3, "stdev": 1 } }), Run),
        ("stat.basic.paired-t", json!({ "first": null, "second": null, "summary": { "n": 5, "mean": 0.3, "stdev": -1 } }), Invalid),
        // Proportions, rates and variances: counts that fit, hypothesized values the test can
        // take, and the pooled estimates only for a difference of 0.
        ("stat.basic.one-proportion", json!({ "columns": [], "summary": { "events": 5, "trials": 4 } }), Invalid),
        ("stat.basic.one-proportion", json!({ "columns": [], "summary": { "events": 4, "trials": 4 } }), Run),
        ("stat.basic.one-proportion", json!({ "hypothesized": 1 }), Invalid),
        ("stat.basic.one-proportion", json!({ "hypothesized": null }), Run),
        ("stat.basic.one-proportion", json!({ "method": "blaker" }), Invalid),
        ("stat.basic.two-proportions", json!({ "hypothesized": 0.1 }), Invalid),
        ("stat.basic.two-proportions", json!({ "hypothesized": 0.1, "pooled": false }), Run),
        ("stat.basic.two-proportions", json!({ "second": "Mold" }), Invalid),
        ("stat.basic.one-poisson", json!({ "length": 0 }), Invalid),
        ("stat.basic.one-poisson", json!({ "hypothesized": 0 }), Invalid),
        ("stat.basic.one-poisson", json!({ "columns": [], "summary": { "total": 3, "n": 0 } }), Invalid),
        ("stat.basic.two-poisson", json!({ "hypothesized": -1, "pooled": true }), Invalid),
        (
            "stat.basic.two-poisson",
            json!({ "first": null, "second": null, "summary": { "first": { "total": 3, "n": 2 }, "second": { "total": 9, "n": 4 } } }),
            Run,
        ),
        ("stat.basic.one-variance", json!({ "hypothesized": 0 }), Invalid),
        ("stat.basic.one-variance", json!({ "columns": [], "summary": { "n": 1, "stdev": 2 } }), Invalid),
        ("stat.basic.one-variance", json!({ "columns": [], "summary": { "n": 2, "stdev": 2 } }), Run),
        ("stat.basic.two-variances", json!({ "hypothesized": -1 }), Invalid),
        // Nonparametric tests: two different columns, a response apart from its factor and block.
        ("stat.nonparametrics.mann-whitney", json!({ "second": "Strength" }), Invalid),
        ("stat.nonparametrics.kruskal-wallis", json!({ "factor": "Strength" }), Invalid),
        ("stat.nonparametrics.friedman", json!({ "block": "Mold" }), Invalid),
        ("stat.nonparametrics.friedman", json!({ "block": "Strength" }), Invalid),
        ("stat.nonparametrics.sign", json!({ "level": 100 }), Invalid),
        ("stat.nonparametrics.runs", json!({ "above": null }), Run),
        (
            "stat.basic.two-variances",
            json!({ "first": null, "second": null, "summary": { "first": { "n": 5, "stdev": 1 }, "second": { "n": 8, "stdev": 0 } } }),
            Invalid,
        ),
    ];
    for (id, change, expected) in cases {
        assert_eq!(changed(id, change.clone()), expected, "{id} with {change}");
    }
}

#[test]
fn says_everything_that_is_wrong_with_settings_for_a_recipe_to_show() {
    let sheet = sheet();
    let read = |id: &str, settings: Json| read_settings(id, &from_serde(&settings), &sheet);
    assert_eq!(
        read("graph.histogram", json!({ "columns": ["Strenght", "Temp", "Gone"], "fit": "yes", "colour": 1 })),
        Reading::Wrong {
            missing: vec!["Strenght".into(), "Gone".into()],
            problems: vec![
                Problem { path: "colour".into(), kind: ProblemKind::Unknown, expected: None },
                Problem { path: "fit".into(), kind: ProblemKind::Expected, expected: Some("true | false".into()) },
            ],
            invalid: false,
        }
    );
    assert_eq!(
        read("stat.quality.pareto", json!({ "defects": "Defect", "frequencies": null, "by": null, "combine": 100 })),
        Reading::Wrong { missing: vec![], problems: vec![], invalid: true }
    );
    let Reading::Settings(settings) = read("graph.histogram", json!({ "columns": ["strength"], "fit": true })) else { panic!() };
    assert_eq!(to_serde(&settings), json!({ "columns": [0], "fit": true }));
}

#[test]
fn writes_columns_without_a_name_as_c1_c2_as_results_show_them() {
    let unnamed = Worksheet {
        columns: vec![
            column("", ColumnType::Numeric, numbers(&[1.0, 2.0, 3.0])),
            column("C1", ColumnType::Numeric, numbers(&[4.0, 5.0, 6.0])),
        ],
    };
    let run = analysis_run("stat.basic.descriptive", &unnamed, &json!({ "columns": [0, 1] }), DEFAULT_REGIONAL, &natural).unwrap();
    let refs: Vec<String> = js::array(run.source.get("columns")).unwrap().iter().map(|r| js::text(Some(r)).unwrap().to_owned()).collect();
    // The unnamed C1 cannot take the name another column has.
    assert_eq!(refs[1], "C1");
    assert_ne!(refs[0], "C1");
    assert_eq!(find_column(&unnamed, &refs[0]), Some(0));
    assert_eq!(find_column(&unnamed, "c1"), Some(1));
    let lone = Worksheet { columns: vec![column("", ColumnType::Numeric, numbers(&[1.0]))] };
    assert_eq!(find_column(&lone, "C1"), Some(0));
}

fn refs() -> Vec<String> {
    vec!["Strength".into(), "Mold".into()]
}

fn with_column(index: usize, update: impl FnOnce(&mut Column)) -> Worksheet {
    let mut sheet = sheet();
    update(&mut sheet.columns[index]);
    sheet
}

#[test]
fn data_fingerprints_change_with_any_value_type_or_trailing_missing_value_of_the_columns_used() {
    let base = data_fingerprint(&sheet(), &refs()).unwrap();
    assert!(base.len() == 16 && base.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()), "{base}");
    let changes: [Worksheet; 4] = [
        with_column(0, |c| c.values[3] = Some(Value::Number(11.10000001))),
        with_column(0, |c| c.values.push(None)),
        with_column(2, |c| {
            c.kind = ColumnType::Numeric;
            c.values.iter_mut().for_each(|v| *v = None);
        }),
        with_column(2, |c| {
            for v in &mut c.values {
                *v = Some(Value::Text(if *v == Some(Value::Text("A".into())) { "B" } else { "A" }.into()));
            }
        }),
    ];
    for (i, sheet) in changes.iter().enumerate() {
        assert_ne!(data_fingerprint(sheet, &refs()).unwrap(), base, "change {i}");
    }
}

#[test]
fn data_fingerprints_stay_put_when_other_columns_change_or_the_columns_move() {
    let base = data_fingerprint(&sheet(), &refs());
    assert_eq!(data_fingerprint(&with_column(1, |c| c.values.clear()), &refs()), base);
    assert_eq!(data_fingerprint(&moved(), &refs()), base);
    assert_eq!(data_fingerprint(&sheet(), &["Strength".into(), "Gone".into()]), Err(vec!["Gone".to_owned()]));
}

#[test]
fn data_fingerprints_are_checked_when_read_back_from_a_file() {
    let source = json!({ "settings": { "columns": ["Strength"] }, "columns": ["Strength"], "data": "0123456789abcdef" });
    let read = |value: &Json| read_source(Some(&from_serde(value))).map(|source| to_serde(&source));
    assert_eq!(read(&source), Some(source.clone()));
    assert_eq!(read(&merged(source.clone(), json!({ "data": "xyz" }))), None);
    assert_eq!(read(&merged(source.clone(), json!({ "columns": [3] }))), None);
    // JSON has no Infinity; a project file's reader makes 1e999 one.
    let infinite = Js::Object(vec![("level".into(), Js::Number(f64::INFINITY))]);
    let mut with_infinity = from_serde(&source);
    if let Js::Object(entries) = &mut with_infinity {
        entries[0].1 = infinite;
    }
    assert_eq!(read_source(Some(&with_infinity)), None);
    let mut deep = json!(1);
    for _ in 0..20 {
        deep = json!([deep]);
    }
    assert_eq!(read(&merged(source, json!({ "settings": deep }))), None);
}

#[test]
fn shapes_read_back_what_they_write() {
    let names = ["A", "B"];
    let shape = Shape::Obj(vec![
        ("x", Shape::Column),
        ("ys", columns(1, 1000)),
        ("g", Shape::OptionalColumn),
        ("level", Shape::Percent { min: 50.0, max: 99.9 }),
        (
            "k",
            Shape::Tagged {
                key: "kind",
                variants: vec![
                    ("n", Shape::Obj(vec![("kind", literal("n")), ("n", num())])),
                    ("c", Shape::Obj(vec![("kind", literal("c")), ("c", Shape::Column)])),
                ],
            },
        ),
        ("m", nullable(num_from(0.0, f64::INFINITY))),
    ]);
    let value = from_serde(&json!({ "x": 1, "ys": [0, 1], "g": -1, "level": 0.95, "k": { "kind": "c", "c": 0 }, "m": null }));
    let written = shape.write(&value, &mut |index| names[index].to_owned());
    assert_eq!(
        to_serde(&written),
        json!({ "x": "B", "ys": ["A", "B"], "g": null, "level": 95, "k": { "kind": "c", "c": "A" }, "m": null })
    );
    let read = |shape: &Shape, json: &Json| {
        let mut find = |name: &str| names.iter().position(|n| *n == name).map_or(-1.0, |i| i as f64);
        shape.read(&from_serde(json), &mut find, &mut Vec::new(), "")
    };
    assert_eq!(read(&shape, &to_serde(&written)).map(|v| to_serde(&v)), Some(to_serde(&value)));
    assert_eq!(read(&shape, &merged(to_serde(&written), json!({ "m": -1 }))), None);
    assert_eq!(read(&shape, &merged(to_serde(&written), json!({ "k": { "kind": "z" } }))), None);
    assert_eq!(read(&list(num(), 0, 2), &json!([1, 2, 3])), None);
}

/// A factor whose runs missed their planned levels needs those levels: without them it has more
/// than two settings and is refused, with them each run is coded as it was set, (x − m)/h.
#[test]
fn takes_botched_runs_once_their_planned_levels_are_given() {
    let sheet = sheet();
    let settings = |levels: Json| json!({ "response": 0, "factors": [1], "levels": levels, "blocks": -1, "order": 1, "curvature": true, "alpha": 0.05, "residuals": false });
    let refused = analysis_run("stat.doe.factorial.analyze", &sheet, &settings(Json::Null), DEFAULT_REGIONAL, &natural);
    assert!(refused.err().is_some_and(|error| error.contains("give its low and high levels")));
    let run = analysis_run("stat.doe.factorial.analyze", &sheet, &settings(json!([[179, 185]])), DEFAULT_REGIONAL, &natural)
        .expect("the levels make a design");
    let coded: Vec<f64> = run.input["factors"][0].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    let expected = [-2.0 / 3.0, 0.0, -1.0, 1.0, -1.0 / 3.0, -4.0 / 3.0, 2.0 / 3.0, 4.0 / 3.0, -2.0 / 3.0, 1.0 / 3.0];
    for (c, e) in coded.iter().zip(expected) {
        assert!((c - e).abs() <= 1e-15, "{c} against {e}");
    }
    assert_eq!(run.input["ranges"], json!([[179.0, 185.0]]));
    // A text factor takes no levels.
    let text = json!({ "response": 0, "factors": [2], "levels": [[1, 2]], "blocks": -1, "order": 1, "curvature": true, "alpha": 0.05, "residuals": false });
    assert!(analysis_run("stat.doe.factorial.analyze", &sheet, &text, DEFAULT_REGIONAL, &natural).is_err());
}
