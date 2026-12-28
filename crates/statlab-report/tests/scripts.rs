//! The analyses' builders (`scripts`): every command builds its Show-code Python with every
//! placeholder filled in, its engine input and its saved settings; a saved result runs again, or
//! names its missing columns, or is refused; the engine's output is read, and made into the entries
//! `runAnalysisEntry` and `runSteps` make. Until R11, src/analyses/builders.differential.test.ts
//! and readers.differential.test.ts held them to v1's TypeScript byte for byte.

use serde_json::{Value, json};
use statlab_report::run;
use statlab_report::scripts::analyses::ANALYSES;

fn call(command: &str, input: &Value) -> Result<Value, String> {
    run(command, &input.to_string()).map(|output| serde_json::from_str(&output).unwrap())
}

fn worksheet() -> Value {
    let width: Vec<Value> = (0..20)
        .map(|i| if i == 7 { Value::Null } else { json!(10.0 + f64::from((i * 7) % 5) * 0.25 - f64::from(i % 3) * 0.125) })
        .collect();
    let machine: Vec<Value> = (0..20).map(|i| json!(if i < 10 { "Lot 10" } else { "Lot 9" })).collect();
    let count: Vec<Value> = (0..20).map(|i| json!((i * 3) % 7)).collect();
    let size: Vec<Value> = (0..20).map(|_| json!(50)).collect();
    json!({ "columns": [
        { "name": "Width \"mm\"", "type": "numeric", "values": width },
        { "name": "Machine", "type": "text", "values": machine },
        { "name": "Count", "type": "numeric", "values": count },
        { "name": "Size", "type": "numeric", "values": size },
    ] })
}

/// Settings for each command, as its dialog would fill them in.
fn settings(id: &str) -> Value {
    let chart = |subgroup: Value| json!({ "columns": [0], "layout": "column", "subgroup": subgroup, "stage": -1, "tests": [1, 2, 5], "sigma": "rbar", "historical": { "mean": [], "sigma": [] } });
    let capability = json!({
        "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": 4 }, "lsl": 9.5, "usl": 11, "target": null,
        "subgroupMethod": "pooled", "individualMethod": "average-mr", "unbiased": true, "historical": { "mean": null, "sigma": null },
        "tolerance": 6, "confidence": { "level": 0.95, "sides": "two" }, "zValues": true, "tests": [1, 2],
    });
    match id {
        "stat.basic.descriptive" => json!({ "columns": [0, 2] }),
        "stat.basic.graphical-summary" => json!({ "columns": [0], "confidence": 0.95 }),
        "stat.basic.normality" => json!({ "column": 0, "test": "ad" }),
        "stat.basic.one-z" => {
            json!({ "columns": [0], "summary": null, "sigma": 0.2, "hypothesized": 10, "alternative": "not-equal", "level": 0.95 })
        }
        "stat.basic.one-t" => {
            json!({ "columns": [0, 2], "summary": null, "hypothesized": null, "alternative": "not-equal", "level": 0.95 })
        }
        "stat.basic.two-t" => {
            json!({ "first": 0, "second": 2, "summary": null, "hypothesized": 0, "alternative": "greater", "level": 0.9, "pooled": false })
        }
        "stat.basic.paired-t" => {
            json!({ "first": 0, "second": 2, "summary": null, "hypothesized": 0, "alternative": "less", "level": 0.99 })
        }
        "stat.basic.one-proportion" => {
            json!({ "columns": [1], "summary": null, "event": "Lot 9", "hypothesized": 0.4, "alternative": "not-equal", "level": 0.95, "method": "exact" })
        }
        "stat.basic.two-proportions" => {
            json!({ "first": 1, "second": 2, "summary": null, "event": null, "hypothesized": 0, "alternative": "less", "level": 0.95, "pooled": true })
        }
        "stat.basic.one-poisson" => {
            json!({ "columns": [2], "summary": null, "length": 2, "hypothesized": 1, "alternative": "greater", "level": 0.9, "method": "normal" })
        }
        "stat.basic.two-poisson" => {
            json!({ "first": 2, "second": 3, "summary": null, "length": 1, "hypothesized": 0, "alternative": "not-equal", "level": 0.95, "pooled": false })
        }
        "stat.basic.one-variance" => {
            json!({ "columns": [0, 2], "summary": null, "hypothesized": 1, "alternative": "not-equal", "level": 0.95 })
        }
        "stat.basic.two-variances" => {
            json!({ "first": 0, "second": 2, "summary": null, "hypothesized": 1, "alternative": "less", "level": 0.95, "normal": true })
        }
        "stat.basic.correlation" => json!({ "columns": [0, 2, 3], "method": "pearson", "level": 0.95 }),
        "stat.basic.covariance" => json!({ "columns": [0, 2] }),
        "stat.basic.outlier" => json!({ "columns": [0, 2], "method": "grubbs", "alternative": "either", "level": 0.95 }),
        "stat.basic.poisson-fit" => json!({ "column": 2, "frequencies": 3, "historical": 2.5 }),
        "stat.anova.one-way" => {
            json!({ "columns": [0], "factor": 1, "equalVariances": false, "level": 0.95, "comparisons": ["games-howell"] })
        }
        "stat.anova.means" => json!({ "column": 0, "distribution": "normal", "factor": 1, "factor2": -1, "size": null, "alpha": 0.05 }),
        "stat.anova.equal-variances" => json!({ "columns": [0], "factor": 1, "level": 0.95, "normal": true }),
        "stat.quality.gage.crossed" => json!({
            "part": 1, "operator": -1, "column": 2, "method": "anova", "alpha": 0.05, "multiplier": 6, "lower": null, "upper": 8, "tolerance": null, "historical": null,
        }),
        "stat.quality.gage.nested" => json!({
            "part": 2, "operator": 1, "column": 0, "multiplier": 5.15, "lower": 9, "upper": 12, "tolerance": null, "historical": null,
        }),
        "stat.quality.gage.run-chart" => json!({ "part": 2, "operator": 1, "column": 0 }),
        "stat.regression.fitted-line" => json!({
            "response": 0, "predictor": 2, "model": "quadratic", "level": 0.95, "predict": [3, 9], "showCi": true, "showPi": true, "residuals": true,
        }),
        "stat.regression.fit" => json!({
            "response": 0, "continuous": [2], "categorical": [1], "model": "quadratic", "weights": 3, "residuals": true,
            "selection": "none", "alphaEnter": null, "alphaRemove": null, "hierarchical": true,
            "predict": true, "level": 0.9,
        }),
        "stat.anova.glm" => json!({
            "response": 0, "factors": [1], "covariates": [2], "model": "main", "means": true, "comparisons": true,
            "level": 0.95, "residuals": false, "predict": true,
        }),
        // P11: the multivariate methods and MANOVA.
        "stat.multivariate.correspondence" => json!({
            "data": "multiple", "rowVariable": -1, "columnVariable": -1, "frequencies": 3, "counts": [], "variables": [1, 2],
            "extraVariables": [], "extraRows": "", "extraColumns": "", "components": 3, "map": "symmetric", "tables": false,
        }),
        // P12: the decision tree.
        "stat.predictive.decision-tree" => json!({
            "response": 0, "classes": false, "continuous": [2, 3], "categorical": [1], "prior": "data", "priors": null, "maxDepth": 3,
            "minSplit": 4, "minLeaf": 1, "validation": "held", "folds": 10, "share": 0.3, "groups": -1, "seed": 7, "size": "leaves",
            "leaves": 4,
        }),
        "stat.multivariate.discriminant" => json!({
            "groups": 1, "predictors": [0, 2], "method": "linear", "prior": "proportional", "priors": null, "cross": true, "every": true,
            "summary": true,
        }),
        // P12: the random forest.
        "stat.predictive.random-forest" => json!({
            "response": 1, "classes": false, "event": null, "continuous": [0, 2, 3], "categorical": [], "groups": -1, "trees": 10,
            "tries": 2, "minLeaf": null, "prior": "equal", "validation": "held", "folds": 10, "share": 0.25, "seed": 1,
        }),
        "stat.multivariate.factor" => json!({
            "columns": [0, 2, 3], "source": "data", "n": null, "matrix": "covariance", "method": "principal", "factors": 2,
            "rotation": "orthomax", "gamma": 0.5, "normalize": true, "sort": true, "residuals": true, "scores": true,
        }),
        // P12: gradient boosting.
        "stat.predictive.gradient-boosting" => json!({
            "response": 1, "classes": true, "event": null, "continuous": [0, 2], "categorical": [], "groups": 3, "trees": 20, "rate": 0.2,
            "limit": "depth", "size": 2, "minLeaf": 1, "sample": 0.8, "tries": null, "choose": true, "validation": "auto", "folds": 3,
            "share": 0.3, "prior": "equal", "seed": 7,
        }),
        // P12: model comparison.
        "stat.predictive.model-comparison" => json!({
            "response": 1, "classes": true, "event": null, "continuous": [0, 2], "categorical": [], "groups": 3,
            "candidates": ["linear", "tree", "forest", "boosting"], "measure": "wrong", "folds": 3, "alpha": 0.1, "seed": 7,
        }),
        "stat.anova.manova" => json!({
            "responses": [0, 2], "factors": [1], "covariates": [3], "model": "main", "means": true, "anovas": false, "matrices": true,
        }),
        "stat.regression.optimizer" => json!({
            "responses": [
                { "response": 0, "goal": "maximize", "lower": 10, "target": 10.5, "upper": null, "weight": 1, "importance": 1 },
                { "response": 3, "goal": "minimize", "lower": null, "target": 40, "upper": 60, "weight": 2, "importance": 1 },
            ],
            "continuous": [2], "categorical": [1], "model": "quadratic", "level": 0.9,
        }),
        // P11: nonlinear, orthogonal and partial least squares regression.
        "stat.regression.nonlinear" => json!({
            "response": 0, "predictors": [2], "curve": "own", "formula": "a + b*x", "parameters": [], "method": "levenberg-marquardt",
            "predict": [3, 9], "predictRows": false, "level": 0.95, "showCi": true, "showPi": true, "residuals": true,
        }),
        "stat.regression.pls" => json!({
            "responses": [0], "continuous": [2], "categorical": [], "components": null, "validation": "one", "size": 5, "groups": -1,
            "predict": false, "level": 0.9, "listed": false, "residuals": false,
        }),
        "stat.regression.orthogonal" => json!({
            "response": [0], "predictor": [2], "ratio": 1, "compare": false, "at": [], "level": 0.9, "leastSquares": false, "residuals": false,
        }),
        "stat.regression.best-subsets" => json!({ "response": 0, "free": [2], "always": [3], "best": 1 }),
        "stat.doe.factorial.analyze" => {
            json!({ "response": 0, "factors": [1], "blocks": -1, "order": 1, "curvature": false, "alpha": 0.1, "residuals": false })
        }
        "stat.control-charts.attributes.laney-p" => json!({
            "columns": [2], "subgroup": { "kind": "column", "column": 3 }, "tests": [1, 2], "mean": null, "sigma": null,
        }),
        "stat.control-charts.attributes.laney-u" => json!({
            "columns": [2], "subgroup": { "kind": "number", "value": 4 }, "tests": [1], "mean": 0.6, "sigma": 1.2,
        }),
        "stat.control-charts.individuals.z-mr" => json!({
            "columns": [0], "part": 1, "means": -1, "sigmas": -1, "sigmaBy": "parts", "tests": [1, 2],
        }),
        "stat.control-charts.subgroups.i-mr-r-s" => json!({
            "columns": [0], "layout": "column", "subgroup": { "kind": "number", "value": 4 }, "sigmaMethod": "sbar", "within": "s",
            "tests": [1, 2],
        }),
        "stat.control-charts.rare-events.g" => json!({
            "columns": [2], "baseline": 10, "distribution": "weibull", "p": null, "scale": null, "shape": null, "k": 3, "tests": [1, 2], "run": 9,
        }),
        "stat.control-charts.rare-events.t" => json!({
            "columns": [0], "baseline": null, "distribution": "exponential", "p": null, "scale": 10, "shape": null, "k": 2.5, "tests": [1], "run": 9,
        }),
        "stat.quality.capability.nonnormal" => json!({ "columns": [0], "lsl": 9, "usl": 12, "distribution": "lognormal" }),
        "stat.quality.capability.nonparametric" => json!({ "columns": [0], "lsl": 9, "usl": 12, "confidence": 0.95 }),
        "stat.quality.box-cox" => json!({ "columns": [0], "lsl": null, "usl": null, "lambdaChoice": "rounded", "lambda": null }),
        "stat.quality.tolerance-intervals" => {
            json!({ "columns": [0], "summary": null, "coverage": 0.95, "confidence": 0.95, "interval": "two-sided" })
        }
        "stat.quality.multi-vari" => json!({ "response": 0, "factors": [1], "center": "median" }),
        "stat.quality.variability" => json!({ "response": 0, "factors": [1], "model": "crossed", "sdChart": true }),
        "stat.dominant-cause.measurement-agreement" => json!({ "first": 0, "second": 2, "band": "sd", "level": 0.9, "guide": 6 }),
        "stat.dominant-cause.tolerance-parallelogram" => {
            json!({ "x": 2, "y": 0, "lsl": 9.5, "usl": 11, "band": "prediction", "k": 3, "level": 0.95 })
        }
        "stat.quality.gage.vda-5" => json!({
            "components": [
                { "name": "Calibration", "stage": "ms", "kind": "expanded", "value": 0.02, "k": 2 },
                { "name": "Operators", "stage": "mp", "kind": "standard", "value": 0.03, "k": null },
            ],
            "readings": 0, "reference": 10, "lsl": 9, "usl": 12, "tolerance": null, "k": 2,
            "qMsLimit": 0.15, "qMpLimit": 0.3, "resolutionLimit": 0.05,
        }),
        "stat.dominant-cause.end-count" => json!({ "first": -1, "second": -1, "samples": 0, "groups": 1 }),
        "stat.dominant-cause.b-vs-c" => json!({ "better": 0, "current": 2, "direction": "lower" }),
        "stat.dominant-cause.paired-comparisons" | "stat.dominant-cause.product-process-search" => {
            json!({ "columns": [0, 2], "status": 1, "good": "Lot 10" })
        }
        "stat.control-charts.acceptance" => json!({
            "columns": [0], "layout": "column", "subgroup": { "kind": "number", "value": 4 }, "lsl": 9, "usl": 12,
            "sigma": null, "sigmaMethod": "pooled", "p1": 0.001, "alpha": 0.05, "p2": 0.02, "beta": 0.1,
        }),
        "stat.dominant-cause.pre-control" => json!({ "column": 0, "lsl": 9, "usl": 11, "target": null }),
        // P9: trend analysis and decomposition.
        "stat.time-series.trend" => json!({ "column": 0, "model": "linear", "forecasts": 3, "origin": null }),
        "stat.time-series.decomposition" => json!({
            "column": 0, "length": 4, "model": "multiplicative", "components": "trend", "first": 1, "forecasts": 4, "origin": null,
        }),
        // P9: cluster observations and cluster variables.
        "stat.multivariate.cluster-observations" => json!({
            "columns": [0, 2], "labels": 1, "standardize": true, "distance": "squaredEuclidean", "linkage": "ward",
            "partition": "clusters", "clusters": 3, "similarity": null,
        }),
        "stat.multivariate.cluster-variables" => json!({
            "columns": [0, 2], "distance": "absolute", "linkage": "single", "partition": "similarity", "clusters": 1, "similarity": 50,
        }),
        // P9: the correlograms.
        "stat.time-series.autocorrelation" | "stat.time-series.partial-autocorrelation" => {
            json!({ "column": 0, "lags": null, "difference": 0 })
        }
        "stat.time-series.cross-correlation" => json!({ "x": 0, "y": 2, "lags": 2, "difference": 0 }),
        // P9: principal components and item analysis.
        "stat.multivariate.principal-components" => json!({ "columns": [0, 2], "matrix": "covariance", "components": 2, "scores": true }),
        "stat.multivariate.item" => json!({ "columns": [0, 2], "standardize": true }),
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
            let mut checked = settings(command);
            if let Some(columns) = checked.get_mut("columns").and_then(serde_json::Value::as_array_mut) {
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
            "part": 2, "operator": -1, "factors": [1], "column": 0, "fixed": [], "process": [1], "nested": [], "model": "chosen",
            "terms": [[1], [2]], "alpha": 0.1, "multiplier": 5.15, "lower": null, "upper": null, "tolerance": 4, "historical": 0.6,
        }),
        "stat.anova.mixed" => json!({
            "response": 0, "fixed": [2], "random": [1], "covariates": [], "nested": [], "model": "chosen", "terms": [[1], [2]],
            "method": "ml", "test": "satterthwaite", "means": true, "comparisons": true, "residuals": true, "predict": true, "level": 0.9,
        }),
        "stat.time-series.arima" => json!({
            "column": 3, "ar": 1, "difference": 0, "ma": 1, "seasonalAr": 0, "seasonalDifference": 0, "seasonalMa": 0, "period": 1,
            "constant": true, "method": "likelihood", "start": null, "forecasts": 3, "origin": null, "confidence": 0.95, "residuals": true,
        }),
        "stat.time-series.best-arima" => json!({
            "column": 3, "difference": 0, "seasonalDifference": 0, "period": 1, "mostAr": 1, "mostMa": 1, "mostSeasonalAr": 0,
            "mostSeasonalMa": 0, "mostTerms": 2, "constant": "both", "criterion": "aicc", "forecasts": 3, "origin": null,
            "confidence": 0.95, "residuals": true,
        }),
        "stat.time-series.dickey-fuller" => json!({
            "column": 3, "terms": "constant", "choice": "aic", "lags": null, "difference": 0, "alpha": 0.05,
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
            "stress": 2, "relation": "linear", "stress2": -1, "relation2": "linear", "interaction": false, "design": [1], "design2": [],
            "given": null, "percents": [10, 50], "survivalAt": [9], "level": 0.95, "residuals": true,
        }),
        "stat.reliability.life-regression" => json!({
            "times": 0, "ends": -1, "status": -1, "failed": null, "frequency": -1, "family": "lognormal",
            "continuous": [2], "categorical": [1], "model": "linear", "predict": true,
            "given": null, "percents": [10], "survivalAt": [], "level": 0.9, "residuals": false,
        }),
        "stat.reliability.probit" => json!({
            "response": 2, "trials": 3, "event": null, "stress": 0, "group": -1, "family": "normal", "natural": 0, "estimateNatural": false,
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
            "response": 2, "time": 3, "batch": -1, "batches": "fixed", "lower": 0.5, "upper": null, "change": "either", "percent": null,
            "level": 95, "alpha": 0.25, "unit": "month", "residuals": true,
        }),
        "stat.reliability.warranty" => json!({
            "layout": "triangle", "cells": "age", "shipments": 3, "returns": [2], "start": -1, "end": -1, "frequency": -1,
            "family": "weibull", "given": false, "shape": null, "scale": null, "warranty": 12, "ages": [24], "periods": 3,
            "production": [100], "cost": null, "level": 95, "unit": "month",
        }),
        "stat.time-series.winters" => json!({
            "column": 3, "length": 4, "model": "additive", "level": 0.3, "trend": 0.1, "seasonal": 0.2, "optimize": false,
            "forecasts": 6, "origin": 16, "confidence": 0.9,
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
            "entry": "columns", "labels": 1, "planned": 3, "downtime": 2, "breakdowns": -1, "setups": -1, "smallStops": -1,
            "cycle": 0, "cycleValue": null, "total": 3, "good": 2, "startupRejects": -1,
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
            "columns": [0], "layout": "column", "subgroup": { "kind": "column", "column": 1 }, "lsl": 9, "usl": 12,
        }),
        "stat.quality.capability.binomial" => json!({ "columns": [2], "size": { "kind": "column", "column": 3 }, "confidence": 0.95 }),
        "stat.quality.capability.poisson" => json!({
            "columns": [2], "size": { "kind": "number", "value": 5 }, "confidence": 0.95, "opportunities": 4,
        }),
        "stat.control-charts.multivariate.t-squared" => json!({
            "columns": [0, 2], "size": 1, "baseline": 12, "mean": null, "covariance": null, "estimatedFrom": null, "alpha": 0.01,
        }),
        "stat.control-charts.multivariate.generalized-variance" => json!({
            "columns": [0, 2], "size": 4, "baseline": null, "mean": null, "covariance": null, "determinant": null, "k": 3,
        }),
        "stat.control-charts.multivariate.mewma" => json!({
            "columns": [0, 2], "size": 1, "baseline": null, "mean": [10, 3], "covariance": [0.1, 0, 0, 4], "lambda": 0.2, "h": null, "arl": 370,
        }),
        "stat.control-charts.subgroups.zone" => json!({
            "columns": [0], "layout": "column", "subgroup": { "kind": "number", "value": 1 }, "sigmaMethod": "pooled", "mean": 10.3,
            "sigma": null, "weights": [1, 2, 4, 8], "reset": false,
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
            "response": 2, "trials": 3, "event": null, "factors": [1], "levels": null, "blocks": -1, "order": 1, "curvature": false,
            "link": "gompit", "alpha": 0.1, "residuals": false,
        }),
        "stat.doe.response-surface.analyze" => {
            json!({ "response": 3, "factors": [0, 2], "blocks": -1, "model": "squares", "alpha": 0.1, "residuals": false })
        }
        // P11: screening and split-plot designs.
        "stat.doe.screening.analyze" => json!({
            "response": 0, "factors": [1, 2], "levels": [null, [0, 6]], "blocks": -1, "terms": "quadratic",
            "selection": "stepwise", "alphaEnter": 0.1, "alphaRemove": 0.2, "hierarchical": false, "alpha": 0.1, "residuals": false,
        }),
        "stat.doe.factorial.analyze-split-plot" => json!({
            "response": 0, "hard": [1], "easy": [2], "plots": -1, "blocks": -1, "order": 1, "alpha": 0.1, "residuals": false,
        }),
        "stat.doe.taguchi.analyze" => json!({ "responses": [0, 2], "factors": [1], "signal": "smaller", "alpha": 0.1 }),
        "stat.doe.mixture.analyze" => json!({
            "response": 3, "components": [0, 2], "blocks": -1, "model": "linear", "pseudo": true, "alpha": 0.1, "trace": false, "residuals": false,
        }),
        // P11: repairable systems.
        "stat.reliability.repairable" => json!({
            "time": 0, "status": -1, "ended": null, "system": 1, "group": -1, "cost": -1, "model": "poisson", "method": "ml",
            "level": 0.95, "at": [], "ahead": null,
        }),
        // P11: Cox regression.
        "stat.reliability.cox" => json!({
            "time": 0, "start": -1, "status": -1, "censored": null, "continuous": [2], "categorical": [1], "model": "interactions", "strata": [],
            "cluster": -1, "ties": "breslow", "level": 0.9, "transform": "km", "times": [], "residuals": false, "predict": true,
        }),
        "stat.regression.binary-logistic" => json!({
            "response": 2, "trials": 3, "event": null, "continuous": [0], "categorical": [1], "model": "linear", "link": "gompit", "level": 0.9, "residuals": true, "predict": true,
        }),
        "stat.regression.ordinal-logistic" => json!({
            "response": 2, "frequencies": 3, "order": null, "continuous": [0], "categorical": [], "model": "linear", "link": "gompit", "level": 0.9, "predict": true,
        }),
        "stat.regression.nominal-logistic" => json!({
            "response": 2, "frequencies": -1, "reference": null, "continuous": [0], "categorical": [1], "model": "linear", "level": 0.95, "predict": true,
        }),
        "stat.regression.poisson" => json!({
            "response": 2, "exposure": 3, "continuous": [0], "categorical": [1], "model": "interactions", "level": 0.95, "residuals": false, "predict": true,
        }),
        "stat.quality.gage.emp" => {
            json!({ "part": 2, "operator": 1, "column": 0, "method": "anova", "alpha": 0.05, "decision": 0.05, "increment": null })
        }
        "stat.quality.gage.linearity-bias" => json!({ "reference": 2, "column": 0, "variation": null, "method": "range" }),
        "stat.quality.gage.attribute" => json!({
            "part": 1, "reference": 0, "column": 2, "data": "summarized", "trials": 6, "accept": "", "side": "lower", "limit": 10.25, "method": "aiag",
        }),
        "stat.quality.attribute-agreement" => {
            json!({ "rating": 2, "sample": 3, "appraiser": 1, "standard": -1, "ordered": true, "level": 0.9 })
        }
        "stat.quality.gage.type-1" => json!({
            "column": 0, "reference": 10.2, "lower": 9, "upper": 12, "tolerance": null, "percent": 15, "multiplier": 4, "resolution": null,
        }),
        "stat.anova.main-effects" => json!({ "columns": [0, 3], "factors": [1, 2] }),
        "stat.anova.interaction" => json!({ "columns": [0], "factors": [1, 2], "full": false }),
        "stat.tables.tally" => json!({ "columns": [1, 2], "percents": true, "cumulative": false }),
        "stat.tables.cross-tabulation" => json!({
            "rowVariable": 1, "columnVariable": 2, "frequencies": -1, "percents": "column", "expected": true, "contributions": false, "residuals": true,
        }),
        "stat.tables.chi-square-fit" => json!({ "column": 1, "summarized": false, "names": -1, "test": "equal", "proportions": -1 }),
        "stat.tables.tabulated" => json!({
            "rowVariable": 1, "columnVariable": -1, "layerVariable": -1, "columns": [0, 2],
            "statistics": ["count", "missing", "sum", "mean", "stdev", "variance", "minimum", "q1", "median", "q3", "maximum", "columnPercent"],
        }),
        "graph.advanced.heatmap" => json!({
            "rowVariable": 1, "columnVariable": 3, "value": 0, "statistic": "median", "rowOrder": "data", "columnOrder": "natural",
            "scale": "sequential", "center": null, "low": null, "high": null, "show": false,
        }),
        "graph.builder" => json!({
            "type": "scatter", "ys": [0], "x": 2, "color": 1, "panel": -1, "size": -1, "statistic": "mean", "overlay": false,
            "connect": false, "means": false, "fit": true, "shared": true, "title": "", "filter": null,
        }),
        "graph.advanced.correlogram" => {
            json!({ "columns": [0, 2, 3], "method": "pearson", "level": 0.95, "order": "given", "shape": "triangle" })
        }
        "stat.nonparametrics.sign" | "stat.nonparametrics.wilcoxon" => {
            json!({ "columns": [0, 2], "hypothesized": 1, "alternative": "greater", "level": 0.9 })
        }
        "stat.nonparametrics.mann-whitney" => {
            json!({ "first": 0, "second": 2, "hypothesized": 0, "alternative": "not-equal", "level": 0.95 })
        }
        "stat.nonparametrics.kruskal-wallis" | "stat.nonparametrics.mood-median" => json!({ "column": 0, "factor": 1 }),
        "stat.nonparametrics.friedman" => json!({ "column": 0, "treatment": 1, "block": 2 }),
        "stat.nonparametrics.runs" => json!({ "columns": [0, 2], "above": null }),
        "stat.equivalence.one-sample" => json!({
            "column": 0, "summary": null, "target": 10, "multiply": true, "hypothesis": "between", "lower": -0.05, "upper": 0.05,
            "level": 0.95,
        }),
        "stat.equivalence.two-sample" => json!({
            "test": 0, "reference": 2, "summary": null, "form": "log", "pooled": true, "hypothesis": "between", "lower": 0.8, "upper": 1.25, "level": 0.95,
        }),
        "stat.equivalence.paired" => {
            json!({ "test": 0, "reference": 2, "form": "ratio", "hypothesis": "between", "lower": 0.8, "upper": 1.25, "level": 0.95 })
        }
        "stat.equivalence.crossover" => json!({
            "column": 0, "subject": 2, "period": 3, "treatment": 1, "testLevel": "Lot 9", "form": "difference", "hypothesis": "greater",
            "lower": -1, "upper": null, "level": 0.95,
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
        "graph.boxplot" | "graph.individual-value" => json!({ "columns": [0], "group": 1, "showMean": true }),
        "graph.time-series" => json!({ "columns": [0, 2], "stamp": -1, "overlay": false }),
        "graph.probability" => json!({ "columns": [0], "distribution": "weibull", "level": 95 }),
        "graph.distribution" => {
            json!({ "distributions": [{ "id": "normal", "values": [0, 1] }], "shade": { "by": "x", "area": "middle", "values": [-1, 1] } })
        }
        "graph.dotplot" => json!({ "columns": [0], "group": 1 }),
        "graph.interval" => json!({ "columns": [0], "group": 1, "bars": "ci", "level": 95, "pooled": true, "showData": true }),
        "graph.scatterplot" => json!({ "ys": [0], "x": 2, "group": 1, "line": "linear" }),
        "graph.matrix" => json!({ "columns": [0, 2, 3], "group": -1, "layout": "lower", "line": true }),
        "graph.bubble" => json!({ "y": 0, "x": 2, "size": 3, "group": 1, "label": -1 }),
        "graph.bar" => {
            json!({ "bars": "counts", "ys": [], "stat": "sum", "categories": [1], "layout": "cluster", "percent": "none", "order": "alphabetical", "labels": true })
        }
        "graph.advanced.parallel" => json!({ "columns": [0, 2, 3], "scale": "z", "flipped": [2], "group": 1, "top": null }),
        "graph.advanced.binned-scatterplot" => json!({
            "y": 0, "x": 2, "shape": "rectangles", "rule": "auto", "xBins": null, "yBins": null, "xWidth": null, "yWidth": null,
            "xStart": null, "yStart": null, "means": true, "scale": "linear",
        }),
        "graph.advanced.wafer" => json!({
            "x": 2, "y": 3, "measure": "code", "value": 1, "pass": "Lot 10", "wafer": -1, "layout": "each", "diameter": null, "notch": "bottom",
            "exclusion": 0, "rings": 3, "scale": "sequential", "target": null, "smooth": false,
        }),
        "graph.3d.contour" | "graph.3d.surface" | "graph.3d.wireframe" => json!({ "z": 0, "y": 2, "x": 3, "mesh": 10, "levels": 0 }),
        "graph.pie" => {
            json!({ "pies": "counts", "columns": [1], "categories": -1, "by": -1, "order": "worksheet", "combine": null, "labels": "percent" })
        }
        "stat.quality.run-chart" => {
            json!({ "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": 1 }, "plot": "mean" })
        }
        "stat.quality.pareto" => json!({ "defects": 1, "frequencies": 2, "by": -1, "combine": 95 }),
        "stat.quality.cause-effect" => {
            json!({ "effect": " Wide parts ", "branches": [{ "label": "", "column": 1 }, { "label": "Methods", "column": -1 }], "dropEmpty": false })
        }
        "stat.quality.chunky-data" => {
            json!({ "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": 1 }, "increment": null })
        }
        "stat.quality.capability.normal" | "stat.quality.capability.summary" => capability,
        // P5's dominant-cause tools.
        "stat.dominant-cause.components-search" | "stat.dominant-cause.variables-search" => {
            json!({ "stage": 2, "name": 1, "best": 0, "worst": 3 })
        }
        "stat.dominant-cause.concentration" => json!({
            "layout": "zones", "zones": 1, "x": -1, "y": -1, "counts": 2, "areas": -1, "columns": 4, "rows": 3,
            "xFrom": null, "xTo": null, "yFrom": null, "yTo": null, "seed": 1, "simulations": 10000,
        }),
        id if id.starts_with("stat.control-charts.subgroups.") => chart(json!({ "kind": "number", "value": 4 })),
        id if id.starts_with("stat.control-charts.individuals.") => chart(json!({ "kind": "number", "value": 1 })),
        id if id.ends_with(".p") || id.ends_with(".np") || id.ends_with(".u") => {
            let mut chart = chart(json!({ "kind": "column", "column": 3 }));
            chart["columns"] = json!([2]);
            chart
        }
        _ => {
            let mut chart = chart(json!({ "kind": "number", "value": 1 }));
            chart["columns"] = json!([2]);
            chart
        }
    }
}

#[test]
fn every_command_builds_its_python_and_engine_input() {
    assert_eq!(ANALYSES.len(), 202);
    for (id, file_name) in ANALYSES {
        let output = call(
            "build.run",
            &json!({ "id": id, "settings": settings(id), "worksheet": worksheet(), "regional": { "decimal": ".", "dateOrder": "mdy" } }),
        )
        .unwrap();
        let code = output["script"]["code"].as_str().unwrap();
        assert!(code.contains("StatLab (https://statlab.cc)"), "{id}");
        assert!(!code.contains("${"), "{id}: a placeholder is left in its Python");
        assert_eq!(output["fileName"], json!(file_name), "{id}");
        assert_eq!(output["rust"]["command"], json!(id), "{id}");
        assert!(output["rust"]["input"].is_object(), "{id}");
        // The saved settings name their columns, and the data's fingerprint is taken.
        assert!(output["source"]["settings"].is_object(), "{id}");
        if *id != "graph.distribution"
            && *id != "stat.quality.acceptance-sampling"
            && *id != "stat.reliability.test-plans"
            && !id.starts_with("stat.power.")
        {
            assert!(!output["source"]["columns"].as_array().unwrap().is_empty(), "{id}");
            assert!(!output["source"]["data"].as_str().unwrap().is_empty(), "{id}");
        }
        // And it runs again, the same, from them.
        let again = call("build.rerun", &json!({ "id": id, "settings": output["source"]["settings"], "worksheet": worksheet() })).unwrap();
        assert_eq!(again["run"], output, "{id}");
    }
}

#[test]
fn writes_the_data_into_the_python_as_v1_does() {
    let pareto =
        call("build.run", &json!({ "id": "stat.quality.pareto", "settings": settings("stat.quality.pareto"), "worksheet": worksheet() }))
            .unwrap();
    let code = pareto["script"]["code"].as_str().unwrap();
    assert!(code.contains("defects = [\n    \"Lot 10\", \"Lot 10\", \"Lot 10\", \"Lot 10\", \"Lot 10\", \"Lot 10\",\n"), "{code}");
    assert!(code.contains("frequencies = [\n    0, 3, 6, 2, 5, 1, 4, 0, 3, 6,\n"), "{code}");
    assert!(code.contains("combine = 95\n"), "{code}");
    assert_eq!(pareto["meta"], json!({ "defects": "Machine", "frequencies": "Count", "by": null, "combine": 95.0, "decimals": 0 }));

    let fishbone = call(
        "build.run",
        &json!({ "id": "stat.quality.cause-effect", "settings": settings("stat.quality.cause-effect"), "worksheet": worksheet() }),
    )
    .unwrap();
    let code = fishbone["script"]["code"].as_str().unwrap();
    assert!(code.contains("effect = \"Wide parts\"\n"), "{code}");
    assert!(code.contains("    (\"Machine\", [\n        \"Lot 10\", "), "{code}");
    assert!(code.contains("    (\"Methods\", []),\n"), "{code}");
    assert!(code.contains("drop_empty = False\n"), "{code}");
    assert_eq!(fishbone["rust"]["input"]["effect"], json!("Wide parts"));

    let descriptive = call(
        "build.run",
        &json!({ "id": "stat.basic.descriptive", "settings": settings("stat.basic.descriptive"), "worksheet": worksheet() }),
    )
    .unwrap();
    assert_eq!(descriptive["meta"][0]["name"], json!("Width \"mm\""));
    assert_eq!(descriptive["meta"][0]["decimals"], json!(3));
    assert!(descriptive["script"]["code"].as_str().unwrap().contains("nan"));
}

#[test]
fn puts_text_in_the_browsers_order_from_its_ranks() {
    let input =
        |ranks: Value| json!({ "id": "graph.boxplot", "settings": settings("graph.boxplot"), "worksheet": worksheet(), "ranks": ranks });
    // Numeric collation puts "Lot 9" before "Lot 10"; code-unit order puts it after.
    let natural = call("build.run", &input(json!({ "Lot 9": 0, "Lot 10": 1 }))).unwrap();
    let plain = call("build.run", &input(json!({}))).unwrap();
    let groups =
        |run: &Value| run["meta"]["series"].as_array().unwrap().iter().map(|s| s["group"].as_str().unwrap().to_owned()).collect::<Vec<_>>();
    assert_eq!(groups(&natural), ["Lot 9", "Lot 10"]);
    assert_eq!(groups(&plain), ["Lot 10", "Lot 9"]);
}

#[test]
fn names_missing_columns_and_refuses_settings_out_of_shape() {
    let sheet = worksheet();
    assert_eq!(
        call(
            "build.rerun",
            &json!({ "id": "stat.basic.descriptive", "settings": { "columns": ["Gone", "Machine", "Gone"] }, "worksheet": sheet })
        )
        .unwrap(),
        json!({ "missing": ["Gone"] })
    );
    assert_eq!(
        call("build.rerun", &json!({ "id": "stat.basic.descriptive", "settings": { "columns": 3 }, "worksheet": sheet })).unwrap(),
        json!({ "invalid": true })
    );
    // A Pareto chart combining at 100% or more breaks the dialog's rule.
    assert_eq!(call("build.rerun", &json!({ "id": "stat.quality.pareto", "settings": { "defects": "Machine", "frequencies": null, "by": null, "combine": 100 }, "worksheet": sheet })).unwrap(), json!({ "invalid": true }));
    assert_eq!(
        call("build.run", &json!({ "id": "stat.nothing", "settings": {}, "worksheet": sheet })),
        Err("Unknown analysis: stat.nothing".to_owned())
    );
    assert_eq!(
        call("build.run", &json!({ "id": "graph.histogram", "settings": { "columns": [0] }, "worksheet": sheet })),
        Err("The settings lack fit.".to_owned())
    );
}

#[test]
fn reads_the_engines_output_as_v1_does() {
    let input = |value: &str| json!({ "id": "stat.quality.cause-effect", "settings": settings("stat.quality.cause-effect"), "worksheet": worksheet(), "value": value });
    let value = r#"{"branches":[{"label":"Machine","causes":["Lot 10","Lot 9"]}],"effect":"Wide parts","extra":1}"#;
    assert_eq!(
        call("build.read", &input(value)).unwrap(),
        json!({ "result": r#"{"kind":"cause-effect","effect":"Wide parts","branches":[{"label":"Machine","causes":["Lot 10","Lot 9"]}]}"# })
    );
    // A result that does not read: a cause that is not text, a missing effect, nothing at all.
    for broken in [r#"{"effect":"Wide","branches":[{"label":"M","causes":[1]}]}"#, r#"{"branches":[]}"#, "null", "[]"] {
        assert_eq!(call("build.read", &input(broken)).unwrap(), json!({ "result": null }), "{broken}");
    }
}

#[test]
fn makes_the_entries_runsteps_makes() {
    let sheet = worksheet();
    let entry = |output: Value, author: Value| {
        let input = json!({ "id": "stat.quality.cause-effect", "settings": settings("stat.quality.cause-effect"), "worksheet": sheet, "output": output, "entryId": "e-1", "now": 0, "author": author });
        let text = call("build.entry", &input).unwrap()["entry"].as_str().unwrap().to_owned();
        serde_json::from_str::<Value>(&text).unwrap()
    };
    let done = entry(json!({ "value": r#"{"effect":"Wide","branches":[]}"# }), json!("Ana"));
    assert_eq!(done["id"], "e-1");
    assert_eq!(done["createdAt"], "1970-01-01T00:00:00.000Z");
    assert_eq!(done["author"], "Ana");
    assert_eq!(done["kind"], "analysis");
    assert_eq!(done["analysis"], "stat.quality.cause-effect");
    assert_eq!(done["status"], json!({ "state": "done", "result": { "kind": "cause-effect", "effect": "Wide", "branches": [] } }));
    assert_eq!(done["source"]["columns"], json!(["Machine"]));
    let unread = entry(json!({ "value": "[]" }), json!(""));
    assert_eq!(unread["status"], json!({ "state": "failed", "reason": "result", "message": "" }));
    assert!(unread.get("author").is_none());
    let failed = entry(json!({ "error": "Traceback\n  File 1\nValueError: no data\n" }), Value::Null);
    assert_eq!(failed["status"], json!({ "state": "failed", "reason": "python", "message": "ValueError: no data" }));

    // Steps: notes trimmed, steps that do not check skipped, each analysis given the next output.
    let steps = json!([
        { "note": "  First " },
        { "command": "graph.nothing" },
        { "command": "stat.quality.cause-effect", "settings": { "effect": "Wide", "branches": [{ "label": "", "column": "Machine" }] } },
        { "note": "" },
    ]);
    let input = json!({ "steps": steps, "worksheet": sheet, "outputs": [{ "error": "no" }], "ids": ["a", "b"], "now": 0 });
    let text = call("build.steps", &input).unwrap()["entries"].as_str().unwrap().to_owned();
    let entries: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(entries[0], json!({ "id": "a", "createdAt": "1970-01-01T00:00:00.000Z", "kind": "note", "text": "First" }));
    assert_eq!(entries[1]["id"], "b");
    assert_eq!(entries[1]["status"], json!({ "state": "failed", "reason": "python", "message": "no" }));
    assert_eq!(entries.as_array().unwrap().len(), 2);
    let short = json!({ "steps": steps, "worksheet": sheet, "outputs": [], "now": 0 });
    assert_eq!(call("build.steps", &short), Err("Too few engine outputs for the steps".to_owned()));
}

#[test]
fn keeps_a_group_columns_name_out_of_the_bubble_plots_placeholders() {
    // A group column named with "GROUPS" broke v1's Show code (fixed in R6); a name that looks like a
    // placeholder stays as it is too.
    let mut sheet = worksheet();
    sheet["columns"][1]["name"] = json!("Lot GROUPS ${groups}");
    let bubble = call("build.run", &json!({ "id": "graph.bubble", "settings": settings("graph.bubble"), "worksheet": sheet })).unwrap();
    let code = bubble["script"]["code"].as_str().unwrap();
    assert!(code.contains("# Each row's group (Lot GROUPS ${groups}), numbered from 0; None for a row with no group.\n"), "{code}");
    assert!(code.contains("groups = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]\n"), "{code}");
    assert_eq!(bubble["meta"]["groupName"], json!("Lot GROUPS ${groups}"));
    assert_eq!(bubble["meta"]["groupNames"], json!(["Lot 10", "Lot 9"]));
}
