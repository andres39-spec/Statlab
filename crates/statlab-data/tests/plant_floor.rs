//! Plant-floor data entry's station (P10): what a project keeps of it, and the worksheet columns
//! its entries go into.

use statlab_data::files::project::{ProjectContent, parse_project, project_to_json};
use statlab_data::json::{self, Js};
use statlab_data::plant_floor::*;
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};

const NAMES: Names = Names { time: "Time", size: "Inspected", cause: "Found", action: "Done" };

fn station(chart: &str) -> Station {
    let counts = matches!(chart, "p" | "np" | "c" | "u");
    Station {
        measure: "Bore".into(),
        unit: "mm".into(),
        chart: chart.into(),
        size: if chart.starts_with("xbar") { 3.0 } else { 50.0 },
        lsl: (!counts).then_some(24.9),
        usl: (!counts).then_some(25.1),
        target: None,
        tests: USUAL_TESTS.to_vec(),
        decimals: Some(3),
        fields: vec![
            EntryField { name: "Operator".into(), choices: vec!["Ana".into(), "Luis".into()] },
            EntryField { name: "Lot".into(), choices: vec![] },
        ],
        causes: vec!["Worn tool".into()],
        actions: vec!["Changed the tool".into()],
        from: LimitsFrom::Estimate,
        points: 20,
        limits: None,
        columns: Columns::default(),
        start: 0,
        judged: 0,
        running: true,
        waiting: vec![],
    }
}

fn entry(value: f64, minute: f64) -> Entry {
    Entry { time: minute * 60_000.0, value, size: None, fields: vec!["Ana".into(), " ".into()] }
}

#[test]
fn readings_waiting_for_an_answer_stay_with_the_station() {
    let waiting = vec![entry(253.0, 1.0), Entry { value: 25.2, ..entry(25.2, 2.0) }];
    let station = Station { waiting: waiting.clone(), ..placed("i-mr") };
    assert_eq!(read_station(&write_station(&station)).map(|station| station.waiting), Some(waiting));
    // One a chart of sizes cannot place, and what is no entry at all, are left out; the rest stay.
    let sized = Station { waiting: vec![entry(3.0, 1.0), Entry { size: Some(50.0), ..entry(4.0, 2.0) }], ..placed("p") };
    let read = read_station(&write_station(&sized)).expect("a station");
    assert_eq!(read.waiting.iter().map(|entry| entry.value).collect::<Vec<_>>(), [4.0]);
    let mut damaged = write_station(&station);
    if let Js::Object(fields) = &mut damaged {
        for (key, value) in fields.iter_mut().filter(|(key, _)| key.as_str() == "waiting") {
            let _ = key;
            *value = Js::Array(vec![Js::Null, Js::Number(3.0)]);
        }
    }
    assert_eq!(read_station(&damaged).map(|station| station.waiting), Some(vec![]));
}

fn numbers(values: &[f64]) -> Vec<Option<Value>> {
    values.iter().map(|&x| Some(Value::Number(x))).collect()
}

fn names(sheet: &Worksheet) -> Vec<&str> {
    sheet.columns.iter().map(|column| column.name.as_str()).collect()
}

#[test]
fn entries_go_row_by_row_into_columns_of_their_own() {
    // The worksheet already has a Time and a longer column: the station's stand beside them.
    let before = Worksheet {
        columns: vec![
            Column { name: "time".into(), kind: ColumnType::Text, values: vec![Some(Value::Text("x".into()))] },
            Column { name: "Other".into(), kind: ColumnType::Numeric, values: numbers(&[1.0, 2.0, 3.0]) },
        ],
    };
    let mut station = station("i-mr");
    let sheet = make_columns(&before, &mut station, None, None, &NAMES);
    assert_eq!(names(&sheet), ["time", "Other", "Time_2", "Bore", "Operator", "Lot", "Found", "Done"]);
    assert_eq!(sheet.columns[..2], before.columns[..]);
    let found = find_columns(&sheet, &station).unwrap();
    let (sheet, row) = add_entry(&sheet, &found, &entry(25.01, 1.0));
    assert_eq!(row, 0);
    let (sheet, row) = add_entry(&sheet, &found, &entry(25.02, 2.0));
    assert_eq!(row, 1);
    assert_eq!(sheet.columns[2].values, numbers(&[60_000.0, 120_000.0]));
    assert_eq!(sheet.columns[2].kind, ColumnType::Date);
    assert_eq!(sheet.columns[3].values, numbers(&[25.01, 25.02]));
    assert_eq!(sheet.columns[4].values[1], Some(Value::Text("Ana".into())));
    assert_eq!(sheet.columns[5].values[1], None);
    let sheet = explain(&sheet, &found, 1, "Worn tool", " ");
    let data = readings(&sheet, &found);
    assert_eq!((data.values, data.explained), (vec![Some(25.01), Some(25.02)], vec![false, true]));

    // Undo takes back the last entry with its answers, and nothing the station did not write.
    let (sheet, row) = remove_last(&sheet, &station, &found).unwrap();
    assert_eq!(row, 1);
    assert_eq!(readings(&sheet, &found).values, [Some(25.01)]);
    assert_eq!(sheet.columns[6].values.iter().flatten().count(), 0);
    let (sheet, _) = remove_last(&sheet, &station, &found).unwrap();
    assert!(remove_last(&sheet, &station, &found).is_none());
    assert_eq!(sheet.columns[..2], before.columns[..]);
    // The row used again starts without an old answer.
    let (sheet, row) = add_entry(&sheet, &found, &entry(25.0, 3.0));
    assert_eq!((row, readings(&sheet, &found).explained), (0, vec![false]));
}

#[test]
fn a_station_goes_on_with_columns_already_there() {
    let before = Worksheet { columns: vec![Column { name: String::new(), kind: ColumnType::Numeric, values: numbers(&[3.0, 1.0, 4.0]) }] };
    let mut station = station("p");
    station.start = 3;
    let sheet = make_columns(&before, &mut station, Some(0), None, &NAMES);
    // A nameless column takes its label, by which the station finds it; the counts already there
    // were out of the usual number inspected.
    assert_eq!(names(&sheet), ["C1", "Time", "Inspected", "Operator", "Lot", "Found", "Done"]);
    let found = find_columns(&sheet, &station).unwrap();
    assert_eq!(readings(&sheet, &found).sizes, [Some(50.0); 3]);
    let (sheet, row) = add_entry(&sheet, &found, &Entry { size: Some(40.0), ..entry(2.0, 5.0) });
    assert_eq!(row, 3);
    assert_eq!(readings(&sheet, &found).values, [Some(3.0), Some(1.0), Some(4.0), Some(2.0)]);
    assert_eq!(readings(&sheet, &found).sizes[3], Some(40.0));
    let (sheet, _) = remove_last(&sheet, &station, &found).unwrap();
    assert!(remove_last(&sheet, &station, &found).is_none(), "the readings that were there stay");
}

#[test]
fn a_new_setup_goes_on_with_the_columns_of_the_one_before() {
    let mut before = station("i-mr");
    let sheet = make_columns(&Worksheet::default(), &mut before, None, None, &NAMES);
    let found = find_columns(&sheet, &before).unwrap();
    let (sheet, _) = add_entry(&sheet, &found, &entry(3.0, 1.0));
    // Another chart, the lot no longer written, a machine added.
    let mut now = Station {
        fields: vec![EntryField { name: "Machine".into(), choices: vec![] }, EntryField { name: "operator".into(), choices: vec![] }],
        ..station("p")
    };
    let after = go_on(&sheet, &before, &mut now, &NAMES).unwrap();
    assert_eq!(names(&after), ["Time", "Bore", "Operator", "Lot", "Found", "Done", "Inspected", "Machine"]);
    assert_eq!(now.columns.fields, ["Machine", "Operator"]);
    let data = readings(&after, &find_columns(&after, &now).unwrap());
    assert_eq!((data.values, data.sizes), (vec![Some(3.0)], vec![Some(50.0)]));
    assert_eq!(go_on(&Worksheet::default(), &before, &mut now, &NAMES), None);
}

#[test]
fn a_column_already_there_gives_the_readings_limits_come_from() {
    let sheet = Worksheet {
        columns: vec![
            Column {
                name: "Bad".into(),
                kind: ColumnType::Numeric,
                values: vec![Some(Value::Number(1.0)), None, Some(Value::Number(2.0)), None],
            },
            Column { name: "Of".into(), kind: ColumnType::Numeric, values: numbers(&[10.0, 20.0, 30.0, 40.0]) },
        ],
    };
    let given = column_readings(&sheet, 0, Some(1), 50.0);
    assert_eq!((given.values.clone(), given.sizes), (vec![Some(1.0), None, Some(2.0)], vec![Some(10.0), Some(20.0), Some(30.0)]));
    assert_eq!(column_readings(&sheet, 0, None, 50.0).sizes, [Some(50.0); 3]);
}

#[test]
fn a_column_gone_or_of_another_kind_is_named() {
    let mut station = station("i-mr");
    let mut sheet = make_columns(&Worksheet::default(), &mut station, None, None, &NAMES);
    sheet.columns[1] = Column { name: "bore".into(), kind: ColumnType::Text, values: vec![Some(Value::Text("high".into()))] };
    sheet.columns.pop();
    assert_eq!(find_columns(&sheet, &station), Err(vec!["Bore".to_owned(), "Done".to_owned()]));
}

fn placed(chart: &str) -> Station {
    let mut station = station(chart);
    make_columns(&Worksheet::default(), &mut station, None, None, &NAMES);
    station
}

#[test]
fn a_station_reads_back_as_it_was_written() {
    for chart in CHARTS {
        let mut station = placed(chart);
        assert_eq!(read_station(&write_station(&station)), Some(station.clone()), "{chart}");
        if chart != PRE_CONTROL {
            station.limits = Some(Limits { mean: 25.0, sigma: (!station.counts()).then_some(0.01), points: 20 });
            station.judged = 20;
            assert_eq!(read_station(&write_station(&station)), Some(station), "{chart}");
        }
    }
}

fn js(text: &str) -> Js {
    json::parse(text).unwrap()
}

/// A saved station with one of its parts changed.
fn with(station: &Station, key: &str, value: Js) -> Js {
    let Js::Object(mut entries) = write_station(station) else { panic!() };
    entries.iter_mut().find(|(name, _)| name == key).unwrap().1 = value;
    Js::Object(entries)
}

#[test]
fn a_damaged_or_newer_station_is_not_read_and_is_said() {
    let good = placed("xbar-r");
    for (key, value) in [
        ("version", "2"),
        ("chart", "\"radar\""),
        ("size", "1"),
        ("size", "2.5"),
        ("measure", "\"  \""),
        ("tests", "[9]"),
        ("limits", r#"{"mean":25,"sigma":0,"points":20}"#),
        ("lsl", "30"),
        ("columns", "{}"),
        ("start", "-1"),
    ] {
        assert_eq!(read_station(&with(&good, key, js(value))), None, "{key} {value}");
        assert_eq!(checked_station(Some(&with(&good, key, js(value)))), (Js::Null, true), "{key} {value}");
    }
    let no_limits = Station { lsl: None, usl: None, ..placed(PRE_CONTROL) };
    assert_eq!(read_station(&write_station(&no_limits)), None);
    assert_eq!(checked_station(None), (Js::Null, false));
    assert_eq!(checked_station(Some(&Js::Null)), (Js::Null, false));
}

fn content(workspace: Js, plant_floor: Js) -> ProjectContent {
    ProjectContent {
        worksheet: Worksheet::default(),
        info: js(r#"{"title":"Line 3","description":""}"#),
        output: js("[]"),
        report: js(r#"{"toggled":[],"paper":"auto"}"#),
        workspace,
        plant_floor,
    }
}

/// A project without a station is written as before, so the StatLab before P10 opens it; one with a
/// station is version 4, which that StatLab refuses as newer rather than lose the station.
#[test]
fn a_project_keeps_its_station_as_version_4() {
    let save = |content: &ProjectContent| project_to_json(content, 0.0, "", "test").unwrap();
    let text = save(&content(Js::Null, Js::Null));
    assert!(text.contains(r#""version":2"#) && !text.contains("plantFloor"), "{text}");
    let workspace = statlab_data::workspace::new_workspace("dmaic").unwrap();
    let text = save(&content(workspace.clone(), Js::Null));
    assert!(text.contains(r#""version":3"#) && !text.contains("plantFloor"), "{text}");
    let opened = parse_project(&text).ok().unwrap();
    assert_eq!((opened.content.plant_floor, opened.station_lost), (Js::Null, false));

    let saved = write_station(&placed("i-mr"));
    for workspace in [Js::Null, workspace] {
        let text = save(&content(workspace.clone(), saved.clone()));
        assert!(text.contains(r#""version":4"#), "{text}");
        let opened = parse_project(&text).ok().unwrap();
        assert_eq!((opened.content.workspace, opened.content.plant_floor), (workspace, saved.clone()));
        assert!(!opened.station_lost);
    }
    let text = save(&content(Js::Null, saved)).replace(r#""chart":"i-mr""#, r#""chart":"radar""#);
    let opened = parse_project(&text).ok().unwrap();
    assert_eq!((opened.content.plant_floor, opened.station_lost), (Js::Null, true));
}
