//! Project files and the output log's entries, as v1's `src/files/project.test.ts` and
//! `src/output/entries.test.ts` checked them.

use statlab_data::entries::{read_entries, save_entries};
use statlab_data::files::project::{OpenedProject, ProjectContent, ProjectError, parse_project, project_to_json};
use statlab_data::js::date_utc;
use statlab_data::json::{self, Js, to_serde};
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};

fn js(text: &str) -> Js {
    json::parse(text).unwrap()
}

/// `toEqual`: the same values, whatever the order of an object's keys.
fn same(a: &Js, b: &Js) -> bool {
    to_serde(a) == to_serde(b)
}

fn set(value: &mut Js, path: &[&str], new: Js) {
    let mut at = value;
    for key in path {
        at = match at {
            Js::Object(fields) => {
                if !fields.iter().any(|(k, _)| k == key) {
                    fields.push(((*key).to_owned(), Js::Null));
                }
                &mut fields.iter_mut().find(|(k, _)| k == key).unwrap().1
            }
            Js::Array(items) => &mut items[key.parse::<usize>().unwrap()],
            _ => panic!("no {key}"),
        };
    }
    *at = new;
}

fn push(value: &mut Js, key: &str, item: Js) {
    let Js::Object(fields) = value else { panic!() };
    let Js::Array(items) = &mut fields.iter_mut().find(|(k, _)| k == key).unwrap().1 else { panic!() };
    items.push(item);
}

fn worksheet() -> Worksheet {
    Worksheet {
        columns: vec![
            Column {
                name: "Diameter".into(),
                kind: ColumnType::Numeric,
                values: vec![Some(Value::Number(10.02)), None, Some(Value::Number(10.05))],
            },
            Column { name: "Line".into(), kind: ColumnType::Text, values: vec![Some(Value::Text("A".into()))] },
        ],
    }
}

const OUTPUT: &str = r#"[
  {"id":"e-1","createdAt":"2026-12-02T09:00:00.000Z","author":"Ana","kind":"analysis","analysis":"stat.basic.descriptive",
   "title":{"en":"Descriptive statistics","es":"Estadísticas descriptivas"},"code":"print(1)","fileName":"descriptive_statistics.py",
   "status":{"state":"done","result":{"kind":"descriptive","rows":[{"name":"Diameter","decimals":2,
     "stats":{"N":2,"N*":1,"Mean":10.035,"SE Mean":0.015,"StDev":0.0212,"Minimum":10.02,"Q1":null,"Median":10.035,"Q3":null,"Maximum":10.05}}]}}},
  {"id":"e-2","createdAt":"2026-12-02T09:05:00.000Z","author":"Luis","kind":"note","text":"Checked with the gauge on line 3."},
  {"id":"e-3","createdAt":"2026-12-02T09:06:00.000Z","kind":"message","title":{"en":"Sort","es":"Ordenar"},
   "text":{"en":"Sorted by {column}.","es":"Ordenado por {column}."},"vars":{"column":"Diameter"},"tone":"info"}
]"#;

fn content() -> ProjectContent {
    ProjectContent {
        worksheet: worksheet(),
        info: js(r#"{"title":"Line 3 bore diameter","description":"Baseline before the fixture change."}"#),
        output: js(OUTPUT),
        report: js(r#"{"toggled":["e-1#code"],"paper":"a4"}"#),
        workspace: Js::Null,
        plant_floor: Js::Null,
    }
}

fn when() -> f64 {
    date_utc(2026.0, 11.0, 2.0).unwrap() + 9.0 * 3_600_000.0
}

fn saved(saved_by: &str) -> Js {
    js(&project_to_json(&content(), when(), saved_by, "dev").unwrap())
}

fn open(data: &Js) -> OpenedProject {
    parse_project(&json::stringify(data)).unwrap_or_else(|error| panic!("{}", error.code()))
}

#[test]
fn round_trips_the_worksheet_the_output_the_details_and_the_report_settings() {
    let text = project_to_json(&content(), when(), "Ana", "abc1234").unwrap();
    let data = js(&text);
    for (key, value) in [("format", "statlab-project"), ("savedAt", "2026-12-02T09:00:00.000Z"), ("savedBy", "Ana"), ("app", "abc1234")] {
        assert_eq!(data.get(key), Some(&Js::String(value.into())), "{key}");
    }
    assert_eq!(data.get("version"), Some(&Js::Number(2.0)));
    let opened = parse_project(&text).unwrap_or_else(|error| panic!("{}", error.code()));
    let expected = content();
    assert_eq!(opened.content.worksheet, expected.worksheet);
    assert!(same(&opened.content.info, &expected.info));
    assert!(same(&opened.content.output, &expected.output));
    assert!(same(&opened.content.report, &expected.report));
    assert_eq!(opened.saved_at.as_deref(), Some("2026-12-02T09:00:00.000Z"));
    assert_eq!(opened.saved_by.as_deref(), Some("Ana"));
    assert_eq!(opened.skipped, 0);
}

#[test]
fn leaves_out_who_saved_it_when_no_name_was_given() {
    assert_eq!(saved("").get("savedBy"), None);
    assert_eq!(saved("   ").get("savedBy"), None);
}

#[test]
fn opens_version_1_files_which_hold_only_the_worksheet() {
    let opened = parse_project(
        r#"{"format":"statlab-project","version":1,"savedAt":"2026-12-01T08:00:00.000Z","worksheet":{"version":1,"columns":[]}}"#,
    )
    .unwrap_or_else(|error| panic!("{}", error.code()));
    assert!(opened.content.worksheet.columns.is_empty());
    assert!(same(&opened.content.info, &js(r#"{"title":"","description":""}"#)));
    assert!(same(&opened.content.output, &js("[]")));
    assert!(same(&opened.content.report, &js(r#"{"toggled":[],"paper":"auto"}"#)));
    assert_eq!(opened.saved_at.as_deref(), Some("2026-12-01T08:00:00.000Z"));
    assert_eq!(opened.saved_by, None);
    assert_eq!(opened.skipped, 0);
}

#[test]
fn leaves_out_damaged_output_entries_counts_them_and_keeps_the_rest() {
    let mut data = saved("Ana");
    push(&mut data, "output", js(r#"{"id":"e-4","createdAt":"yesterday","kind":"note","text":"x"}"#));
    push(&mut data, "output", js(r#"{"id":"e-5","createdAt":"2026-12-02T10:00:00Z","kind":"chart3d"}"#));
    let repeated = data.get("output").and_then(|output| if let Js::Array(items) = output { Some(items[1].clone()) } else { None }).unwrap();
    push(&mut data, "output", repeated);
    set(&mut data, &["output", "0", "status", "result", "rows", "0", "stats", "Mean"], Js::String("big".into()));
    let opened = open(&data);
    let Js::Array(entries) = &opened.content.output else { panic!() };
    let ids: Vec<_> = entries.iter().map(|entry| entry.get("id").cloned()).collect();
    assert_eq!(ids, [Some(Js::String("e-2".into())), Some(Js::String("e-3".into()))]);
    assert_eq!(opened.skipped, 4);
}

#[test]
fn reads_a_running_analysis_as_interrupted() {
    let mut data = saved("");
    set(&mut data, &["output", "0", "status"], js(r#"{"state":"running"}"#));
    let opened = open(&data);
    let Js::Array(entries) = &opened.content.output else { panic!() };
    let status = entries[0].get("status").unwrap();
    assert_eq!(status.get("state"), Some(&Js::String("failed".into())));
    assert_eq!(status.get("reason"), Some(&Js::String("interrupted".into())));
}

#[test]
fn ignores_unknown_report_settings_and_falls_back_to_defaults() {
    let mut data = saved("");
    set(&mut data, &["report"], js(r#"{"toggled":[1,"data","data"],"paper":"tabloid"}"#));
    set(&mut data, &["info"], js(r#"{"title":7}"#));
    let opened = open(&data);
    assert!(same(&opened.content.report, &js(r#"{"toggled":["data"],"paper":"auto"}"#)));
    assert!(same(&opened.content.info, &js(r#"{"title":"","description":""}"#)));
}

#[test]
fn rejects_what_is_not_a_project_it_can_read() {
    for (text, error) in [
        ("Diameter,Line\n1,A", ProjectError::NotAProject),
        (r#"{"hello":"world"}"#, ProjectError::NotAProject),
        (r#"{"format":"statlab-project","version":5}"#, ProjectError::NewerVersion),
        (
            r#"{"format":"statlab-project","version":2,"worksheet":{"version":1,"columns":[{"name":"x","type":"numeric","values":["?"]}]}}"#,
            ProjectError::Damaged,
        ),
        (r#"{"format":"statlab-project","worksheet":{"version":1,"columns":[]}}"#, ProjectError::Damaged),
    ] {
        assert_eq!(parse_project(text).err(), Some(error), "{text}");
    }
}

// ---- The output log's entries ----------------------------------------------------------------

const BASE: &str = r#""createdAt":"2026-12-02T09:00:00.000Z""#;
const MESSAGE: &str = r#""kind":"message","title":{"en":"T","es":"T"},"text":{"en":"x","es":"x"},"tone":"info""#;

fn ids(entries: &[Js]) -> Vec<String> {
    entries.iter().map(|entry| json::text(entry.get("id")).unwrap_or_default().to_owned()).collect()
}

#[test]
fn saves_results_notes_and_what_was_done_but_not_file_messages_or_planned_tools() {
    let entries = [
        js(&format!(r#"{{{BASE},"id":"a",{MESSAGE}}}"#)),
        js(&format!(r#"{{{BASE},"id":"b",{MESSAGE},"transient":true}}"#)),
        js(&format!(
            r#"{{{BASE},"id":"c","kind":"planned","leaf":{{"kind":"leaf","id":"x","label":{{"en":"X","es":"X"}},"phase":"P2"}},"trail":[]}}"#
        )),
        js(&format!(r#"{{{BASE},"id":"d","kind":"note","text":"hello"}}"#)),
    ];
    assert_eq!(ids(&save_entries(&entries)), ["a", "d"]);
}

#[test]
fn saves_an_analysis_still_running_as_interrupted() {
    let running = js(&format!(
        r#"{{{BASE},"id":"r","kind":"analysis","analysis":"stat.basic.descriptive","title":{{"en":"D","es":"D"}},"code":"","fileName":"d.py","status":{{"state":"running"}}}}"#
    ));
    let saved = save_entries(&[running]);
    let status = saved[0].get("status").unwrap();
    assert_eq!(status.get("state"), Some(&Js::String("failed".into())));
    assert_eq!(status.get("reason"), Some(&Js::String("interrupted".into())));
}

#[test]
fn reads_entries_back_leaving_out_what_is_damaged() {
    let saved = save_entries(&[js(&format!(
        r#"{{{BASE},"id":"n","kind":"note","text":"Checked","author":"Ana","editedAt":"2026-12-02T10:00:00Z"}}"#
    ))]);
    let saved_json = js(&json::stringify(&Js::Array(saved.clone())));
    let (entries, skipped) = read_entries(Some(&saved_json));
    assert!(same(&Js::Array(entries), &Js::Array(saved.clone())));
    assert_eq!(skipped, 0);

    let Js::Array(mut items) = saved_json.clone() else { panic!() };
    let mut damaged = items[0].clone();
    set(&mut damaged, &["id"], Js::String("m".into()));
    set(&mut damaged, &["text"], Js::Number(5.0));
    items.extend([damaged, Js::Null, Js::String("note".into())]);
    let (entries, skipped) = read_entries(Some(&Js::Array(items)));
    assert!(same(&Js::Array(entries), &Js::Array(saved)));
    assert_eq!(skipped, 3);

    let (entries, skipped) = read_entries(Some(&js(r#"{"not":"a list"}"#)));
    assert!(entries.is_empty());
    assert_eq!(skipped, 0);
}

#[test]
fn reads_back_what_a_result_needs_to_follow_its_data_and_drops_only_that_if_it_is_damaged() {
    let result = js(&format!(
        r#"{{{BASE},"id":"a","kind":"analysis","analysis":"stat.basic.descriptive","title":{{"en":"D","es":"D"}},"code":"result = {{}}","fileName":"d.py",
            "status":{{"state":"failed","reason":"python","message":"ValueError"}},
            "source":{{"settings":{{"columns":["Diameter"]}},"columns":["Diameter"],"data":"0123456789abcdef"}},
            "updatedAt":"2026-12-03T10:00:00.000Z"}}"#
    ));
    let saved = js(&json::stringify(&Js::Array(save_entries(std::slice::from_ref(&result)))));
    let (entries, skipped) = read_entries(Some(&saved));
    assert!(same(&Js::Array(entries), &Js::Array(vec![result.clone()])));
    assert_eq!(skipped, 0);

    let Js::Array(items) = &saved else { panic!() };
    let mut bad_source = items[0].clone();
    set(&mut bad_source, &["source"], js(r#"{"settings":{},"columns":"Diameter","data":"x"}"#));
    let Js::Object(fields) = &result else { panic!() };
    let without = Js::Object(fields.iter().filter(|(key, _)| key != "source").cloned().collect());
    let (entries, skipped) = read_entries(Some(&Js::Array(vec![bad_source])));
    assert!(same(&Js::Array(entries), &Js::Array(vec![without])));
    assert_eq!(skipped, 0);

    let mut bad_update = items[0].clone();
    set(&mut bad_update, &["updatedAt"], Js::String("yesterday".into()));
    let (entries, skipped) = read_entries(Some(&Js::Array(vec![bad_update])));
    assert!(entries.is_empty());
    assert_eq!(skipped, 1);
}
