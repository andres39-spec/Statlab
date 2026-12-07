//! Graph › Bar chart and Graph › Pie chart against the reference values of
//! scripts/references/categoryGraphs.py: Freedman, Pisani and Purves's Berkeley admissions table,
//! Montgomery's etch rates (Table 3.1) and the Learn articles' examples, worked out with exact
//! fractions, as src/analyses/categoryGraphs.python.test.ts holds v1's Python to them.

use serde_json::Value;
use statlab_engine::category_graphs::{BarInput, Column, PieInput, bar_chart, pie_chart};
use statlab_engine::descriptive::NamedColumn;

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/category-graphs.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Labels as the reference file writes them: a list, or runs of [label, count].
fn expand(labels: &Value) -> Vec<Option<String>> {
    match labels.get("runs") {
        Some(runs) => runs
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|run| std::iter::repeat_n(run[0].as_str().map(str::to_owned), run[1].as_u64().unwrap() as usize))
            .collect(),
        None => labels.as_array().unwrap().iter().map(|label| label.as_str().map(str::to_owned)).collect(),
    }
}

/// A category variable as `categoryColumn` in src/analyses/categoryGraphs.ts gives it: its
/// categories in order of appearance, or sorted (numbers by value, as the etch powers, text
/// alphabetically, which for these plain labels is their order ignoring case).
fn category(name: &str, labels: &Value, order: &str) -> Column {
    let labels = expand(labels);
    let mut levels: Vec<String> = Vec::new();
    for label in labels.iter().flatten() {
        if !levels.contains(label) {
            levels.push(label.clone());
        }
    }
    if order != "worksheet" {
        if levels.iter().all(|level| level.parse::<f64>().is_ok()) {
            levels.sort_by(|a, b| a.parse::<f64>().unwrap().total_cmp(&b.parse::<f64>().unwrap()));
        } else {
            levels.sort_by_key(|level| level.to_lowercase());
        }
    }
    Column { name: name.into(), labels, levels, values: Vec::new() }
}

fn values(value: &Value) -> Vec<Option<f64>> {
    value.as_array().unwrap().iter().map(Value::as_f64).collect()
}

fn text<'a>(value: &'a Value, key: &str, default: &'a str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or(default)
}

fn assert_close(actual: &[Vec<Option<f64>>], expected: &Value, what: &str) {
    let expected = expected.as_array().unwrap();
    assert_eq!(actual.len(), expected.len(), "{what}");
    for (i, (row, want)) in actual.iter().zip(expected).enumerate() {
        let want = want.as_array().unwrap();
        assert_eq!(row.len(), want.len(), "{what} [{i}]");
        for (j, (got, want)) in row.iter().zip(want).enumerate() {
            match want.as_f64() {
                None => assert_eq!(*got, None, "{what} [{i}][{j}]"),
                Some(want) => {
                    let got = got.unwrap_or(f64::NAN);
                    assert!((got - want).abs() / want.abs().max(1.0) < 1e-13, "{what} [{i}][{j}]: {got} vs {want}");
                }
            }
        }
    }
}

fn strings(value: &Value) -> Option<Vec<String>> {
    value.as_array().map(|items| items.iter().map(|item| item.as_str().unwrap().to_owned()).collect())
}

#[test]
fn reproduces_every_bar_chart_reference() {
    let references = references();
    let cases = references["bar"].as_array().unwrap();
    assert!(cases.len() >= 20);
    for case in cases {
        let (name, input, expected) = (case["name"].as_str().unwrap(), &case["input"], &case["expected"]);
        let bars = input["bars"].as_str().unwrap();
        let order = text(input, "order", "alphabetical");
        let stat = match bars {
            "counts" => "count",
            "table" => "sum",
            _ => text(input, "stat", "sum"),
        };
        let ys = input.get("ys").and_then(Value::as_array).map_or(Vec::new(), |ys| {
            ys.iter().map(|y| NamedColumn { name: y[0].as_str().unwrap().into(), values: values(&y[1]) }).collect()
        });
        let categories = input.get("categories").and_then(Value::as_array).map_or(Vec::new(), |categories| {
            categories.iter().map(|c| category(c["name"].as_str().unwrap(), &c["labels"], order)).collect()
        });
        let result = bar_chart(&BarInput {
            bars: bars.into(),
            stat: stat.into(),
            ys,
            categories,
            order: order.into(),
            percent: text(input, "percent", "none").into(),
            layout: text(input, "layout", "cluster").into(),
        })
        .unwrap();
        assert_eq!(Some(result.outer.clone()), strings(&expected["outer"]), "{name} outer");
        assert_eq!(result.inner, strings(&expected["inner"]), "{name} inner");
        assert_close(&result.values, &expected["values"], &format!("{name} values"));
        match &result.percents {
            Some(percents) => assert_close(percents, &expected["percents"], &format!("{name} percents")),
            None => assert!(expected["percents"].is_null(), "{name} percents"),
        }
        let n: Option<Vec<Vec<usize>>> = serde_json::from_value(expected["n"].clone()).unwrap();
        assert_eq!(result.n, n, "{name} n");
        assert_eq!(result.missing as u64, expected["missing"].as_u64().unwrap(), "{name} missing");
    }
}

#[test]
fn reproduces_every_pie_chart_reference() {
    let references = references();
    let cases = references["pie"].as_array().unwrap();
    assert!(cases.len() >= 7);
    for case in cases {
        let (name, input, expected) = (case["name"].as_str().unwrap(), &case["input"], &case["expected"]);
        let order = text(input, "order", "alphabetical");
        let columns = input["columns"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                let column_name = c["name"].as_str().unwrap().to_owned();
                match c.get("values") {
                    Some(v) => Column { name: column_name, values: values(v), ..Column::default() },
                    None => category(&column_name, &c["labels"], order),
                }
            })
            .collect();
        let result = pie_chart(&PieInput {
            pies: input["pies"].as_str().unwrap().into(),
            columns,
            categories: input.get("categories").map(|c| category(c["name"].as_str().unwrap(), &c["labels"], order)),
            by: input.get("by").map(|c| category(c["name"].as_str().unwrap(), &c["labels"], "alphabetical")),
            order: order.into(),
            combine: input.get("combine").and_then(Value::as_f64),
        })
        .unwrap();
        assert_eq!(result.missing_by as u64, expected["missing_by"].as_u64().unwrap(), "{name} missing_by");
        let want = expected["pies"].as_array().unwrap();
        assert_eq!(result.pies.len(), want.len(), "{name}");
        for (pie, want) in result.pies.iter().zip(want) {
            assert_eq!(pie.variable, want["variable"].as_str().unwrap(), "{name}");
            assert_eq!(pie.group.as_deref(), want["group"].as_str(), "{name}");
            assert_eq!(pie.missing as u64, want["missing"].as_u64().unwrap(), "{name}");
            assert!((pie.total - want["total"].as_f64().unwrap()).abs() < 1e-9, "{name} total");
            let categories: Vec<(String, f64)> = pie.categories.iter().map(|c| (c.label.clone(), c.count)).collect();
            let wanted: Vec<(String, f64)> = want["categories"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| (c["label"].as_str().unwrap().into(), c["count"].as_f64().unwrap()))
                .collect();
            assert_eq!(categories, wanted, "{name} categories");
            let slices: Vec<(Option<String>, f64, usize)> = pie.slices.iter().map(|s| (s.label.clone(), s.count, s.combined)).collect();
            let wanted: Vec<(Option<String>, f64, usize)> = want["slices"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| (s["label"].as_str().map(str::to_owned), s["count"].as_f64().unwrap(), s["combined"].as_u64().unwrap() as usize))
                .collect();
            assert_eq!(slices, wanted, "{name} slices");
            let percents = vec![pie.slices.iter().map(|s| s.percent).collect::<Vec<_>>()];
            let wanted =
                Value::Array(vec![Value::Array(want["slices"].as_array().unwrap().iter().map(|s| s["percent"].clone()).collect())]);
            assert_close(&percents, &wanted, &format!("{name} slice percents"));
            let percents = vec![pie.categories.iter().map(|c| c.percent).collect::<Vec<_>>()];
            let wanted =
                Value::Array(vec![Value::Array(want["categories"].as_array().unwrap().iter().map(|c| c["percent"].clone()).collect())]);
            assert_close(&percents, &wanted, &format!("{name} category percents"));
        }
    }
}

#[test]
fn takes_the_standard_deviation_and_median_as_pythons_statistics_module() {
    // statistics.stdev([2, 4, 4, 4, 5, 5, 7, 9]) = sqrt(32 / 7); statistics.median of an even count
    // is the mean of the middle two.
    let ys = vec![NamedColumn {
        name: "Y".into(),
        values: [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0, f64::NAN].map(|v| (!v.is_nan()).then_some(v)).to_vec(),
    }];
    let run = |stat: &str| {
        bar_chart(&BarInput {
            bars: "function".into(),
            stat: stat.into(),
            ys: ys.clone(),
            categories: Vec::new(),
            order: "alphabetical".into(),
            percent: "none".into(),
            layout: "cluster".into(),
        })
        .unwrap()
    };
    assert_eq!(run("stdev").values, vec![vec![Some((32.0_f64 / 7.0).sqrt())]]);
    assert_eq!(run("median").values, vec![vec![Some(4.5)]]);
    assert_eq!(run("missing").values, vec![vec![Some(1.0)]]);
    assert_eq!(run("count").n, Some(vec![vec![8]]));
    // Values far from 1, where squaring them as they are would overflow or underflow.
    for scale in [1e300, 1e-300] {
        let ys = vec![NamedColumn { name: "Y".into(), values: [1.0, 3.0].map(|v| Some(v * scale)).to_vec() }];
        let out = bar_chart(&BarInput {
            ys,
            ..BarInput {
                bars: "function".into(),
                stat: "stdev".into(),
                ys: Vec::new(),
                categories: Vec::new(),
                order: String::new(),
                percent: String::new(),
                layout: String::new(),
            }
        })
        .unwrap();
        let got = out.values[0][0].unwrap();
        assert!((got / (2.0_f64.sqrt() * scale) - 1.0).abs() < 1e-15, "{got}");
    }
}

#[test]
fn fails_where_python_fails() {
    let huge = vec![NamedColumn { name: "Y".into(), values: vec![Some(1e308), Some(1e308)] }];
    let input = BarInput {
        bars: "function".into(),
        stat: "sum".into(),
        ys: huge,
        categories: Vec::new(),
        order: "alphabetical".into(),
        percent: "none".into(),
        layout: "cluster".into(),
    };
    // math.fsum raises OverflowError.
    assert!(bar_chart(&input).is_err());
    let empty = BarInput { ys: Vec::new(), ..input };
    // max() of nothing raises ValueError.
    assert!(bar_chart(&empty).is_err());
}
