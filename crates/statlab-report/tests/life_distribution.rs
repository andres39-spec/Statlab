//! The builder of the distribution analysis of life data (P11): which rows count as still running,
//! by each way to say so, and the rows it refuses. The readings of its results are held in
//! `xtask/src/life_readings.rs`, which has the engine to give them.

use serde_json::{Value, json};
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, ColumnType, Value as Cell, Worksheet};
use statlab_report::scripts::life_distribution::{LifeDistributionSettings, life_distribution_script};

fn numeric(name: &str, values: &[Option<f64>]) -> Column {
    Column { name: name.into(), kind: ColumnType::Numeric, values: values.iter().map(|v| v.map(Cell::Number)).collect() }
}

fn words(name: &str, values: &[&str]) -> Column {
    let cells = values.iter().map(|v| (!v.is_empty()).then(|| Cell::Text((*v).to_owned()))).collect();
    Column { name: name.into(), kind: ColumnType::Text, values: cells }
}

fn sheet() -> Worksheet {
    let some = |values: &[f64]| values.iter().map(|v| Some(*v)).collect::<Vec<_>>();
    Worksheet {
        columns: vec![
            numeric("Hours", &some(&[455.0, 760.0, 935.0, 1080.0, 1080.0, 2000.0])),
            words("Status", &["Failed", "Failed", "Running", "Failed", "Failed", "Running"]),
            words("Design", &["A", "B", "A", "B", "A", ""]),
            words("What failed", &["Cage", "Race", "", "Cage", "Race", ""]),
            numeric("Units", &some(&[1.0, 2.0, 1.0, 1.0, 1.0, 3.0])),
            numeric("Found by", &[Some(500.0), Some(760.0), None, Some(1200.0), Some(1200.0), None]),
        ],
    }
}

fn settings() -> LifeDistributionSettings {
    LifeDistributionSettings {
        time: 0,
        end: None,
        status: Some(1),
        censored: None,
        stop_time: None,
        stop_failures: None,
        frequencies: None,
        group: None,
        mode: None,
        analysis: "fit".to_owned(),
        distribution: "weibull".to_owned(),
        distributions: vec!["weibull".to_owned(), "lognormal".to_owned()],
        method: "ml".to_owned(),
        assumed: None,
        positions: "median".to_owned(),
        estimate: "kaplan-meier".to_owned(),
        cuts: Vec::new(),
        percents: vec![10.0],
        times: vec![1000.0],
        confidence: 0.95,
    }
}

fn natural(a: &str, b: &str) -> std::cmp::Ordering {
    a.cmp(b)
}

fn input(sheet: &Worksheet, settings: &LifeDistributionSettings) -> Result<Value, String> {
    life_distribution_script(sheet, settings, DEFAULT_REGIONAL, &natural).map(|built| built.input)
}

#[test]
fn takes_each_way_to_say_what_was_still_running() {
    let sheet = sheet();
    let whole = json!([455.0, 760.0, 935.0, 1080.0, 1080.0, 2000.0]);
    // By the status column's own words.
    let got = input(&sheet, &settings()).unwrap();
    assert_eq!(got["samples"][0], json!({ "start": whole, "end": [455.0, 760.0, null, 1080.0, 1080.0, null] }));
    // A word given counts as it is; every other means failed.
    let got = input(&sheet, &LifeDistributionSettings { censored: Some("Failed".to_owned()), ..settings() }).unwrap();
    assert_eq!(got["samples"][0]["end"], json!([null, null, 935.0, null, null, 2000.0]));
    // Without a status every time is a failure, unless the test stopped.
    let none = LifeDistributionSettings { status: None, ..settings() };
    assert_eq!(input(&sheet, &none).unwrap()["samples"][0]["end"], whole);
    let stopped = LifeDistributionSettings { stop_time: Some(1000.0), ..none.clone() };
    let got = input(&sheet, &stopped).unwrap();
    assert_eq!(got["samples"][0]["start"], json!([455.0, 760.0, 935.0, 1000.0, 1000.0, 1000.0]));
    assert_eq!(got["samples"][0]["end"], json!([455.0, 760.0, 935.0, null, null, null]));
    // The fourth failure ties with the fifth: both count, and only what came later is cut.
    let failures = LifeDistributionSettings { stop_failures: Some(4), ..none.clone() };
    let got = input(&sheet, &failures).unwrap();
    assert_eq!(got["samples"][0]["start"], json!([455.0, 760.0, 935.0, 1080.0, 1080.0, 1080.0]));
    assert_eq!(got["samples"][0]["end"], json!([455.0, 760.0, 935.0, 1080.0, 1080.0, null]));
    // Frequencies, and groups: a row without a group is left out.
    let grouped = LifeDistributionSettings { frequencies: Some(4), group: Some(2), ..settings() };
    let got = input(&sheet, &grouped).unwrap();
    assert_eq!(got["samples"][1], json!({ "start": [760.0, 1080.0], "end": [760.0, 1080.0], "count": [2.0, 1.0] }));
    // Looks: the last time running and the first time found failed.
    let looks = LifeDistributionSettings { status: None, end: Some(5), ..settings() };
    let got = input(&sheet, &looks).unwrap();
    assert_eq!(got["samples"][0]["end"], json!([500.0, 760.0, null, 1200.0, 1200.0, null]));
    // Several ways to fail, with a blank for those still running.
    let modes = LifeDistributionSettings { status: None, mode: Some(3), analysis: "modes".to_owned(), ..settings() };
    let got = input(&sheet, &modes).unwrap();
    assert_eq!((got["modes"].clone(), got["samples"][0]["mode"].clone()), (json!(2), json!([0, 1, null, 0, 1, null])));
    // And the same column as status and as what failed.
    let modes = LifeDistributionSettings { status: Some(3), ..modes };
    assert_eq!(input(&sheet, &modes).unwrap()["samples"][0]["mode"], json!([0, 1, null, 0, 1, null]));
}

#[test]
fn refuses_rows_it_cannot_read() {
    let mut sheet = sheet();
    let refused = |sheet: &Worksheet, settings: &LifeDistributionSettings| input(sheet, settings).unwrap_err();
    sheet.columns[1] = words("Status", &["Bad", "Bad", "Fine", "Bad", "Bad", "Fine"]);
    assert_eq!(
        refused(&sheet, &settings()),
        "StatLab cannot tell which value of Status means a unit was still running; choose it in the dialog."
    );
    sheet.columns[1] = words("Status", &["Failed", "Failed", "Fine", "", "Failed", "Fine"]);
    assert_eq!(
        refused(&sheet, &settings()),
        "Row 4 has a time but Status is blank there; write whether the unit failed or was still running."
    );
    sheet.columns[1] = words("Status", &["Failed", "Failed", "Fine", "Failed", "Failed", "Fine"]);
    assert_eq!(input(&sheet, &settings()).unwrap()["samples"][0]["end"][2], Value::Null);
    // A word given that no row says: wrong when another says still running, or may; right when all failed.
    let given = |word: &str| LifeDistributionSettings { censored: Some(word.to_owned()), ..settings() };
    assert_eq!(
        refused(&sheet, &given("Running")),
        "No row of Status says Running; choose the word there that means a unit was still running."
    );
    sheet.columns[1] = words("Status", &["Kaput"; 6]);
    assert!(input(&sheet, &given("Fine")).unwrap()["samples"][0]["end"].as_array().unwrap().iter().all(Value::is_number));
    sheet.columns[1] = words("Status", &["Failed", "Failed", "Fine", "Failed", "Failed", "Fine"]);
    let modes = LifeDistributionSettings { mode: Some(3), analysis: "modes".to_owned(), ..settings() };
    sheet.columns[3] = words("What failed", &["Cage", "", "", "Cage", "Race", ""]);
    assert_eq!(refused(&sheet, &modes), "Row 2 failed, but what failed is blank; name it, or give all such rows one name.");
    let looks = LifeDistributionSettings { status: None, end: Some(4), ..settings() };
    assert_eq!(refused(&sheet, &looks), "In row 1, the unit was found failed before it was last seen running.");
    let counted = LifeDistributionSettings { frequencies: Some(3), ..settings() };
    assert_eq!(refused(&sheet, &counted), "Row 1 needs how many units it stands for, a whole number of 0 or more.");
    let empty = LifeDistributionSettings { time: 1, status: None, ..settings() };
    assert_eq!(refused(&sheet, &empty), "There are no times to analyze; choose the column that holds how long each unit ran.");
}
