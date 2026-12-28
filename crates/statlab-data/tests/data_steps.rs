//! The Data and Calc commands as recipe steps (P10): each does to the worksheet what its operation
//! does, the steps after one see what it left, and what it cannot do is said.

use statlab_data::data_steps::{
    ChangeProblem, DATA_STEPS, change, data_columns, data_defaults, data_shape, data_step, is_data_step, plain_orders, read_data,
};
use statlab_data::format::column_label;
use statlab_data::json::{self, Js};
use statlab_data::recipe::{RECIPE_VERSION, StepCheck, StepProblem, check_step, check_steps, parse_recipe, version_of};
use statlab_data::settings::Reading;
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet, row_count, used_column_count};

fn js(text: &str) -> Js {
    json::parse(text).unwrap()
}

fn numbers(name: &str, values: &[f64]) -> Column {
    Column {
        name: name.into(),
        kind: ColumnType::Numeric,
        values: values.iter().map(|x| x.is_finite().then_some(Value::Number(*x))).collect(),
    }
}

fn texts(name: &str, values: &[&str]) -> Column {
    Column { name: name.into(), kind: ColumnType::Text, values: values.iter().map(|x| Some(Value::Text((*x).into()))).collect() }
}

fn sheet() -> Worksheet {
    Worksheet {
        columns: vec![
            numbers("Weight", &[3.0, 1.0, f64::NAN, 2.0]),
            texts("Line", &["Line 10", "Line 2", "Line 2", "Line 1"]),
            // 2026-12-07, 2026-01-31, 2025-07-04 and 2024-02-29.
            Column {
                name: "Day".into(),
                kind: ColumnType::Date,
                values: [1796601600000.0, 1769817600000.0, 1751587200000.0, 1709164800000.0].map(|x| Some(Value::Number(x))).into(),
            },
        ],
    }
}

/// The worksheet after steps that must all be ready.
fn after(steps: &str, mut worksheet: Worksheet) -> Worksheet {
    let Js::Array(steps) = js(steps) else { panic!() };
    for step in &steps {
        let check = check_step(step, &worksheet);
        let StepCheck::Data { id, settings, .. } = &check else { panic!("{check:?}") };
        worksheet = change(id, settings, &worksheet, plain_orders()).unwrap().worksheet;
    }
    worksheet
}

fn column(worksheet: &Worksheet, index: usize) -> Vec<String> {
    let cell = |value: &Option<Value>| match value {
        None => "*".to_owned(),
        Some(Value::Number(x)) => x.to_string(),
        Some(Value::Text(text)) => text.clone(),
    };
    worksheet.columns[index].values.iter().map(cell).collect()
}

fn problem(step: &str, worksheet: &Worksheet) -> ChangeProblem {
    match check_step(&js(step), worksheet) {
        StepCheck::Bad { problems, .. } => match problems.into_iter().next() {
            Some(StepProblem::Change(problem)) => problem,
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

#[test]
fn sorts_rows_with_numbers_in_text_in_order() {
    let sorted = after(
        r#"[{"command":"data.sort","settings":{"by":[{"column":"Line","descending":false},{"column":"Weight","descending":true}]}}]"#,
        sheet(),
    );
    assert_eq!(column(&sorted, 1), ["Line 1", "Line 2", "Line 2", "Line 10"]);
    assert_eq!(column(&sorted, 0), ["2", "1", "*", "3"]);
    // Only the columns named move.
    let one =
        after(r#"[{"command":"data.sort","settings":{"columns":["Weight"],"by":[{"column":"Weight","descending":false}]}}]"#, sheet());
    assert_eq!(column(&one, 0), ["1", "2", "3", "*"]);
    assert_eq!(column(&one, 1), column(&sheet(), 1));
}

#[test]
fn keeps_or_deletes_the_rows_a_condition_or_a_list_matches() {
    let kept = after(r#"[{"command":"data.subset","settings":{"condition":"'Weight' > 1"}}]"#, sheet());
    assert_eq!(column(&kept, 0), ["3", "2"]);
    let dropped = after(r#"[{"command":"data.subset","settings":{"rows":"1, 3:4","keep":false}}]"#, sheet());
    assert_eq!(column(&dropped, 1), ["Line 2"]);
}

#[test]
fn stacks_unstacks_recodes_and_changes_type() {
    let wide = Worksheet { columns: vec![numbers("A", &[1.0, 2.0]), numbers("B", &[3.0, 4.0])] };
    let long = after(r#"[{"command":"data.stack","settings":{"columns":["A","B"],"name":"Fill","sources":"Head"}}]"#, wide);
    assert_eq!(column(&long, 2), ["1", "2", "3", "4"]);
    assert_eq!(column(&long, 3), ["A", "A", "B", "B"]);
    let back = after(r#"[{"command":"data.unstack","settings":{"values":"Fill","by":"Head"}}]"#, long);
    assert_eq!((column(&back, 4), column(&back, 5)), (vec!["1".into(), "2".into()], vec!["3".into(), "4".into()]));
    let coded = after(
        r#"[{"command":"data.recode","settings":{"column":"Line","rules":[{"from":"Line 2","to":"Two"}],"name":"Code"}},
            {"command":"data.change-type","settings":{"column":"Weight","to":"text"}}]"#,
        sheet(),
    );
    assert_eq!(column(&coded, 3), ["Line 10", "Two", "Two", "Line 1"]);
    assert_eq!(coded.columns[3].name, "Code");
    assert_eq!(coded.columns[0].kind, ColumnType::Text);
    // Without a name, a recode replaces its column.
    let replaced = after(r#"[{"command":"data.recode","settings":{"column":"Line","rules":[{"from":"Line 2","to":"Two"}]}}]"#, sheet());
    assert_eq!((column(&replaced, 1)[1].as_str(), used_column_count(&replaced)), ("Two", 3));
}

#[test]
fn makes_columns_from_dates_formulas_patterns_and_distributions() {
    let made = after(
        r#"[{"command":"data.extract-date","settings":{"column":"Day","part":"month"}},
            {"command":"calc.calculator","settings":{"formula":"'Weight' * 2","name":"Double"}},
            {"command":"calc.calculator","settings":{"formula":"'Double' + 1","store":"Double"}},
            {"command":"calc.patterned","settings":{"first":1,"last":3,"each":2,"name":"Batch"}},
            {"command":"calc.random","settings":{"distribution":"normal","values":[10,2],"rows":4,"columns":2,"name":"X","seed":7}},
            {"command":"calc.distributions","settings":{"function":"cumulative","distribution":"normal","values":[0,1],"column":"Weight","name":"P"}}]"#,
        sheet(),
    );
    assert_eq!(made.columns[3].name, "Day_month");
    assert_eq!(column(&made, 3), ["12", "1", "7", "2"]);
    assert_eq!(column(&made, 4)[..4], ["7", "3", "*", "5"]);
    assert_eq!(column(&made, 5), ["1", "1", "2", "2", "3", "3"]);
    assert_eq!((made.columns[6].name.as_str(), made.columns[7].name.as_str()), ("X 1", "X 2"));
    let Some(Value::Number(p)) = made.columns[8].values[1] else { panic!() };
    assert!((p - 0.841_344_746_068_542_9).abs() < 1e-15);
    // The same seed gives the same values.
    let step = r#"[{"command":"calc.random","settings":{"distribution":"normal","values":[10,2],"rows":4,"name":"X","seed":7}}]"#;
    assert_eq!(after(step, sheet()).columns[3].values, after(step, sheet()).columns[3].values);
}

#[test]
fn each_step_sees_what_the_ones_before_it_left() {
    let Js::Array(steps) = js(r#"[
        {"command":"calc.calculator","settings":{"formula":"'Weight' * 1000","name":"Grams"}},
        {"command":"graph.histogram","settings":{"columns":["Grams"]}},
        {"note":"Then the light ones go."},
        {"command":"data.subset","settings":{"condition":"'Grams' >= 2000"}},
        {"command":"graph.histogram","settings":{"columns":["Kilos"]}}]"#)
    else {
        panic!()
    };
    let checks = check_steps(&steps, &sheet());
    assert!(matches!(&checks[1], StepCheck::Analysis { columns, .. } if columns == &["Grams"]), "{:?}", checks[1]);
    assert!(matches!(&checks[3], StepCheck::Data { id, .. } if id == "data.subset"));
    assert!(matches!(&checks[4], StepCheck::Bad { problems, .. } if problems == &[StepProblem::Columns(vec!["Kilos".into()])]));
    assert!(matches!(check_step(&steps[1], &sheet()), StepCheck::Bad { .. }));
}

#[test]
fn says_what_a_step_cannot_do() {
    let ws = sheet();
    assert!(matches!(problem(r#"{"command":"calc.calculator","settings":{"formula":"'Wait' * 2"}}"#, &ws), ChangeProblem::Formula(_)));
    let refused = [
        (r#"{"command":"data.subset","settings":{}}"#, ChangeProblem::ConditionOrRows),
        (r#"{"command":"data.subset","settings":{"condition":"'Line'"}}"#, ChangeProblem::Condition),
        (r#"{"command":"data.subset","settings":{"rows":"one"}}"#, ChangeProblem::Rows),
        (r#"{"command":"data.unstack","settings":{"values":"Line","by":"Line"}}"#, ChangeProblem::SameColumn),
        (r#"{"command":"data.extract-date","settings":{"column":"Line","part":"year"}}"#, ChangeProblem::NoDates),
        (r#"{"command":"calc.patterned","settings":{"first":1,"last":9,"step":-1,"name":"x"}}"#, ChangeProblem::Pattern),
        (
            r#"{"command":"calc.random","settings":{"distribution":"normal","values":[0,-1],"rows":4,"name":"x"}}"#,
            ChangeProblem::Parameters,
        ),
        (
            r#"{"command":"calc.random","settings":{"distribution":"normal","values":[0,1],"rows":1000000,"columns":2,"name":"x"}}"#,
            ChangeProblem::TooMany,
        ),
        (
            r#"{"command":"calc.distributions","settings":{"function":"density","distribution":"normal","values":[0,1],"column":"Line","name":"x"}}"#,
            ChangeProblem::NoNumbers,
        ),
    ];
    for (step, expected) in refused {
        assert_eq!(problem(step, &ws), expected, "{step}");
    }
    // Settings out of shape and columns that are not there are said as an analysis's are.
    let check = check_step(&js(r#"{"command":"data.sort","settings":{"by":[{"column":"Wait","descending":false}],"order":1}}"#), &ws);
    assert!(matches!(&check, StepCheck::Bad { problems, .. } if problems.len() == 2), "{check:?}");
}

/// What a dialog ran, written as a step and read again, is the same settings.
#[test]
fn writes_a_step_that_reads_back() {
    let settings = [
        ("data.sort", r#"{"columns":[0,1],"by":[{"column":1,"descending":true}]}"#),
        ("data.subset", r#"{"condition":null,"rows":"1:2","keep":false}"#),
        ("data.stack", r#"{"columns":[0],"name":"S","sources":null,"decimal":",","dateOrder":"dmy"}"#),
        ("data.unstack", r#"{"values":0,"by":1,"decimal":".","dateOrder":"mdy"}"#),
        ("data.recode", r#"{"column":1,"rules":[{"from":"a","to":"b"}],"name":null,"decimal":".","dateOrder":"ymd"}"#),
        ("data.change-type", r#"{"column":0,"to":"date","decimal":".","dateOrder":"mdy"}"#),
        ("data.extract-date", r#"{"column":2,"part":"weekday","name":"W"}"#),
        ("calc.calculator", r#"{"formula":"1 + 1","name":null,"store":0}"#),
        ("calc.patterned", r#"{"first":1,"last":5,"step":2,"each":1,"list":3,"name":"P"}"#),
        ("calc.random", r#"{"distribution":"weibull","values":[2,3],"rows":5,"columns":1,"name":"","seed":4294967295}"#),
        ("calc.distributions", r#"{"function":"inverse","distribution":"normal","values":[0,1],"column":0,"name":"Q"}"#),
    ];
    assert_eq!(settings.map(|(id, _)| id), DATA_STEPS);
    let ws = sheet();
    for (id, text) in settings {
        let step = data_step(id, &js(text), &ws).unwrap();
        assert!(is_data_step(&step));
        let Reading::Settings(read) = read_data(id, step.get("settings").unwrap(), &ws) else { panic!("{id}") };
        assert_eq!(json::stringify(&read), json::stringify(&js(text)), "{id}");
        // Every default is a setting of the command.
        let shape = data_shape(id).unwrap();
        assert!(data_defaults(id).iter().all(|(key, _)| shape.fields().iter().any(|(field, _)| field == key)));
    }
    assert_eq!(data_columns("data.sort", &js(settings[0].1), &ws), ["Weight", "Line"]);
    // A column without a name goes by its label.
    let unnamed = Worksheet { columns: vec![numbers("", &[1.0])] };
    assert_eq!(data_columns("data.change-type", &js(r#"{"column":0,"to":"text"}"#), &unnamed), [column_label(0, None)]);
}

#[test]
fn a_recipe_is_version_3_only_with_a_data_step() {
    let Js::Array(plain) = js(r#"[{"command":"graph.histogram","settings":{"columns":["Weight"]}}]"#) else { panic!() };
    let Js::Array(data) = js(r#"[{"command":"data.sort","settings":{"by":[{"column":"Weight","descending":false}]}}]"#) else { panic!() };
    assert_eq!((version_of(&plain), version_of(&data)), (2.0, RECIPE_VERSION));
    let text = format!(r#"{{"format":"statlab-recipe","version":3,"steps":{}}}"#, json::stringify(&Js::Array(data.clone())));
    assert_eq!(parse_recipe(&text).unwrap().steps, data);
}

/// Hostile settings are refused, never a crash or a runaway.
#[test]
fn refuses_hostile_settings() {
    let ws = sheet();
    let values =
        ["null", "true", "-1", "1e300", "0", "\"\"", "\"C1\"", "[]", "[null]", "{}", "\"Weight\"", "[\"Weight\"]", "[1e308,1e308]"];
    for id in DATA_STEPS {
        let shape = data_shape(id).unwrap();
        let keys: Vec<&str> = shape.fields().iter().map(|(key, _)| *key).collect();
        for first in values {
            for second in values {
                for (i, key) in keys.iter().enumerate() {
                    let fields: Vec<String> = keys
                        .iter()
                        .enumerate()
                        .map(|(j, k)| format!("\"{k}\":{}", if i == j || *k == *key { first } else { second }))
                        .collect();
                    let step = format!(r#"{{"command":"{id}","settings":{{{}}}}}"#, fields.join(","));
                    let check = check_step(&js(&step), &ws);
                    if let StepCheck::Data { id, settings, .. } = &check {
                        assert!(row_count(&change(id, settings, &ws, plain_orders()).unwrap().worksheet) <= 1_000_000);
                    }
                }
            }
        }
    }
}
