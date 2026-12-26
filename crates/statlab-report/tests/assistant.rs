//! The Assistant's questions (P10): every path ends, every analysis it names works with the settings
//! it presets, the choices are checked before they run, and every text keeps the plain words' rules
//! in both languages.

use std::collections::BTreeSet;

use serde_json::{Value, json};
use statlab_data::assistant::AREAS;
use statlab_data::collate::natural_compare;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, ColumnType, Value as Cell, Worksheet};
use statlab_report::assistant::{Area, Filled, Holds, Kind, Leaf, Next, areas, columns_offered, first_guess, steps, tree, troubles};
use statlab_report::examples::menus::{command_label, command_title};
use statlab_report::i18n::{Lang, Localized};
use statlab_report::scripts::analyses::analysis_run;
use statlab_report::views::plain::check;

/// Every leaf reached from the start, walking each answer; a question met twice on one path loops.
fn walk(area: &Area, next: Next, path: &mut Vec<&'static str>, leaves: &mut BTreeSet<&'static str>, asked: &mut BTreeSet<&'static str>) {
    match next {
        Next::Do(id) => {
            assert!(area.leaf(id).is_some(), "{}: no analysis {id}", area.id);
            leaves.insert(id);
        }
        Next::Ask(id) => {
            assert!(!path.contains(&id), "{}: {id} is asked again after {path:?}", area.id);
            let question = area.question(id).unwrap_or_else(|| panic!("{}: no question {id}", area.id));
            assert!(question.answers.len() >= 2, "{}: {id} leaves no choice", area.id);
            asked.insert(id);
            path.push(id);
            for answer in question.answers {
                walk(area, answer.next, path, leaves, asked);
            }
            path.pop();
        }
    }
}

#[test]
fn every_path_ends_in_an_analysis_and_every_question_is_reached() {
    assert_eq!(areas().iter().map(|area| area.id).collect::<Vec<_>>(), AREAS.iter().map(|(id, _)| *id).collect::<Vec<_>>());
    for area in areas() {
        let (mut leaves, mut asked) = (BTreeSet::new(), BTreeSet::new());
        walk(area, Next::Ask(area.start), &mut Vec::new(), &mut leaves, &mut asked);
        assert_eq!(leaves.len(), area.leaves.len(), "{}: an analysis no answer leads to", area.id);
        assert_eq!(asked.len(), area.questions.len(), "{}: a question no answer leads to", area.id);
        assert!(area.questions_left(Next::Ask(area.start)) <= 4, "{}: a long interview", area.id);
        assert!(leaves.iter().all(|id| area.questions_left(Next::Do(id)) == 0));
    }
}

/// The area's report card covers its analyses, and every command it covers is one a path leads to.
#[test]
fn the_questions_lead_to_every_command_the_report_cards_check() {
    for (area, (id, commands)) in areas().iter().zip(AREAS) {
        let led: BTreeSet<&str> = area.leaves.iter().filter(|leaf| leaf.has_card()).map(|leaf| leaf.command).collect();
        assert_eq!(led, commands.iter().copied().collect(), "{id}");
        for leaf in area.leaves {
            assert!(command_label(leaf.command).is_some(), "{id}: {} is not in the menus", leaf.command);
            assert!(!command_title(leaf.command).en.is_empty());
        }
    }
}

fn texts(name: &str, values: Vec<&str>) -> Column {
    Column { name: name.into(), kind: ColumnType::Text, values: values.into_iter().map(|x| Some(Cell::Text(x.into()))).collect() }
}

fn numbers(name: &str, values: Vec<f64>) -> Column {
    Column { name: name.into(), kind: ColumnType::Numeric, values: values.into_iter().map(|x| Some(Cell::Number(x))).collect() }
}

/// A worksheet each analysis can run on: 48 rows, a 2 × 2 × 2 experiment six times over among them.
fn worksheet() -> Worksheet {
    let rows = 0..48_usize;
    let wave = |i: usize, k: usize| f64::from(((i * 37 + k * 11) % 48) as u32) / 10.0;
    Worksheet {
        columns: vec![
            texts("Shift", rows.clone().map(|i| ["day", "night"][(i / 4) % 2]).collect()),
            texts("Person", rows.clone().map(|i| ["Ana", "Ben", "Cruz"][(i / 8) % 3]).collect()),
            texts("Verdict", rows.clone().map(|i| if wave(i, 3) > 3.5 { "pass" } else { "fail" }).collect()),
            texts("Second verdict", rows.clone().map(|i| if wave(i, 5) > 2.5 { "pass" } else { "fail" }).collect()),
            numbers("Speed", rows.clone().map(|i| [10.0, 20.0][i % 2]).collect()),
            numbers("Heat", rows.clone().map(|i| [100.0, 200.0][(i / 2) % 2]).collect()),
            numbers("Item", rows.clone().map(|i| (i % 8 + 1) as f64).collect()),
            numbers("Bad", rows.clone().map(|i| f64::from((i * 7 % 5) as u32)).collect()),
            numbers("Weight", rows.clone().map(|i| 500.0 + wave(i, 1) + 0.3 * [10.0, 20.0][i % 2]).collect()),
            numbers("Length", rows.map(|i| 498.0 + wave(i, 2)).collect()),
        ],
    }
}

fn at(worksheet: &Worksheet, name: &str) -> i64 {
    worksheet.columns.iter().position(|column| column.name == name).unwrap() as i64
}

/// The leaf's fields filled as a person would on `worksheet`.
fn fill(leaf: &Leaf, ws: &Worksheet) -> Filled {
    let mut filled = first_guess(leaf, ws);
    let mut set = |key: &str, value: Value| {
        if leaf.fields.iter().any(|field| field.key == key) {
            filled.insert(key.to_owned(), value);
        }
    };
    let c = |name: &str| json!(at(ws, name));
    for (key, value) in [
        ("part", c("Item")),
        ("operator", c("Person")),
        ("column", c("Weight")),
        ("sample", c("Item")),
        ("appraiser", c("Person")),
        ("rating", c("Verdict")),
        ("first", c("Weight")),
        ("second", c("Length")),
        ("samples", c("Weight")),
        ("groups", c("Shift")),
        ("factor", c("Shift")),
        ("response", c("Weight")),
        ("predictor", c("Length")),
        ("continuous", json!([at(ws, "Length")])),
        ("categorical", json!([at(ws, "Shift")])),
        ("factors", json!([at(ws, "Speed"), at(ws, "Heat")])),
        ("lsl", json!(480)),
        ("usl", json!(520)),
        ("lower", json!(480)),
        ("upper", json!(520)),
        ("tolerance", json!(40)),
        ("hypothesized", json!(500)),
        ("rowVariable", c("Verdict")),
        ("columnVariable", c("Shift")),
        ("defects", c("Verdict")),
    ] {
        set(key, value);
    }
    if leaf.fields.iter().any(|field| field.key == "columns" && !matches!(field.kind, Kind::Columns(..))) {
        filled.insert("columns".into(), json!(at(ws, "Weight")));
    }
    match leaf.id {
        "linearity" | "type-1" => {
            drop(filled.insert("reference".into(), if leaf.id == "type-1" { json!(500) } else { json!(at(ws, "Item")) }))
        }
        "two-shares" => {
            drop((filled.insert("first".into(), json!(at(ws, "Verdict"))), filled.insert("second".into(), json!(at(ws, "Second verdict")))))
        }
        "one-share" => drop((filled.insert("columns".into(), json!(at(ws, "Verdict"))), filled.insert("hypothesized".into(), json!(0.2)))),
        "chance" => drop(filled.insert("response".into(), json!(at(ws, "Verdict")))),
        "count" => drop(filled.insert("response".into(), json!(at(ws, "Bad")))),
        "two-counts" => drop((filled.insert("first".into(), json!(at(ws, "Bad"))), filled.insert("second".into(), json!(at(ws, "Item"))))),
        "one-count" | "bad-items" | "bad-same" | "bad-varies" | "bad-thousands" | "flaws" | "flaws-same" | "flaws-varies"
        | "flaws-thousands" | "rare" => drop(filled.insert("columns".into(), json!(at(ws, "Bad")))),
        _ => {}
    }
    filled
}

#[test]
fn every_analysis_runs_with_what_it_presets_and_its_report_card_beside_it() {
    let ws = worksheet();
    for area in areas() {
        for leaf in area.leaves {
            if leaf.opens() {
                assert!(
                    statlab_report::scripts::analyses::ANALYSES.iter().any(|(id, _)| *id == leaf.command)
                        || leaf.command.ends_with("create")
                        || leaf.command.ends_with("worksheet")
                        || leaf.command.ends_with("plackett-burman"),
                    "{}",
                    leaf.command
                );
                continue;
            }
            let filled = fill(leaf, &ws);
            assert_eq!(troubles(leaf, &ws, &filled), [], "{} {}", area.id, leaf.id);
            let steps = steps(leaf, &ws, &filled).unwrap_or_else(|error| panic!("{} {}: {error}", area.id, leaf.id));
            assert_eq!(steps.len(), if leaf.has_card() { 2 } else { 1 }, "{}", leaf.id);
            for (id, settings) in &steps {
                analysis_run(id, &ws, settings, DEFAULT_REGIONAL, &natural_compare)
                    .unwrap_or_else(|error| panic!("{} {}: {id}: {error}", area.id, leaf.id));
            }
        }
    }
}

fn said(text: Localized) -> [String; 2] {
    [text.en.to_owned(), text.es.to_owned()]
}

/// Each question with its answers, and each analysis with its fields, is read as one passage.
#[test]
fn every_text_keeps_the_plain_words_rules_in_both_languages() {
    let mut failures = Vec::new();
    let mut hold = |at: String, texts: Vec<Localized>| {
        for (index, lang) in [Lang::En, Lang::Es].into_iter().enumerate() {
            let words: Vec<String> = texts.iter().map(|text| said(*text)[index].clone()).collect();
            assert!(words.iter().all(|text| !text.trim().is_empty()), "{at}");
            // A menu trail reads with the menus' own mark, which is not a symbol.
            if let Err(error) = check(&words, lang) {
                failures.push(format!("{at}: {error}"));
            }
        }
    };
    for area in areas() {
        for question in area.questions {
            let mut texts = vec![question.text];
            texts.extend(question.hint);
            texts.extend(question.answers.iter().flat_map(|answer| [answer.label, answer.meaning]));
            hold(format!("{} {}", area.id, question.id), texts);
        }
        for leaf in area.leaves {
            hold(format!("{} {}", area.id, leaf.id), vec![leaf.why]);
            for field in leaf.fields {
                let mut texts = vec![field.label, field.hint];
                if let Kind::Choice(choices) = field.kind {
                    texts.extend(choices.iter().map(|(_, text)| *text));
                }
                hold(format!("{} {} {}", area.id, leaf.id, field.key), texts);
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn leaf(area: &str, id: &str) -> &'static Leaf {
    statlab_report::assistant::area(area).unwrap().leaf(id).unwrap()
}

#[test]
fn says_what_is_wrong_with_a_choice_before_it_runs() {
    let mut ws = worksheet();
    ws.columns.push(numbers("One", vec![5.0]));
    ws.columns.push(texts("Same", vec!["x"; 48]));
    let dates = Column { name: "Day".into(), kind: ColumnType::Date, values: vec![Some(Cell::Number(0.0)); 48] };
    ws.columns.push(dates);
    let two = leaf("assistant.tests", "two-averages");
    let found = |leaf: &Leaf, changes: Value| {
        let mut filled = fill(leaf, &ws);
        filled.extend(changes.as_object().unwrap().clone());
        troubles(leaf, &ws, &filled).into_iter().map(|trouble| (trouble.field, trouble.text)).collect::<Vec<_>>()
    };
    assert_eq!(found(two, json!({})), []);
    assert_eq!(found(two, json!({ "first": -1 })), [("first", tree::troubleColumn)]);
    assert_eq!(found(two, json!({ "first": at(&ws, "Shift") })), [("first", tree::troubleText)]);
    assert_eq!(found(two, json!({ "first": at(&ws, "Day") })), [("first", tree::troubleDates)]);
    assert_eq!(found(two, json!({ "first": at(&ws, "One") })), [("first", tree::troubleFew)]);
    assert_eq!(found(two, json!({ "second": at(&ws, "Weight") })), [("second", tree::troubleTwice)]);
    assert_eq!(found(two, json!({ "difference": -2 })), [("difference", tree::troubleDifference)]);
    let stacked = leaf("assistant.tests", "several-averages-stacked");
    assert_eq!(found(stacked, json!({ "factor": at(&ws, "Same") })), [("factor", tree::troubleOneGroup)]);
    let several = leaf("assistant.tests", "several-averages");
    assert_eq!(found(several, json!({ "columns": [at(&ws, "Weight")] })), [("columns", tree::troubleColumns)]);
    let groups = leaf("assistant.capability", "groups");
    assert_eq!(found(groups, json!({ "lsl": 520, "usl": 480 })), [("usl", tree::troubleLimits)]);
    assert_eq!(found(groups, json!({ "lsl": null, "usl": null })), [("lsl", tree::troubleNoLimit)]);
    assert_eq!(found(groups, json!({ "subgroup": { "column": -1, "value": 2.5 } })), [("subgroup", tree::troubleSize)]);
    // What drives a result may be all numbers or all groups, but not nothing.
    for id in ["several", "many", "chance", "count"] {
        let causes = leaf("assistant.regression", id);
        assert_eq!(found(causes, json!({ "continuous": [] })), [], "{id}");
        assert_eq!(found(causes, json!({ "categorical": [] })), [], "{id}");
        assert_eq!(found(causes, json!({ "continuous": [], "categorical": [] })), [("continuous", tree::troubleNoCause)], "{id}");
    }
    let target = leaf("assistant.tests", "one-average");
    assert_eq!(found(target, json!({ "hypothesized": null })), [("hypothesized", tree::troubleNumber)]);
}

/// The first offer: the columns that hold what each field needs, names where names go.
#[test]
fn offers_the_columns_that_fit() {
    let ws = worksheet();
    assert_eq!(columns_offered(&ws).len(), ws.columns.len());
    let filled = first_guess(leaf("assistant.tests", "two-averages-stacked"), &ws);
    assert_eq!(ws.columns[filled["samples"].as_u64().unwrap() as usize].kind, ColumnType::Numeric);
    assert_eq!(ws.columns[filled["groups"].as_u64().unwrap() as usize].name, "Shift");
    for area in areas() {
        for leaf in area.leaves {
            let filled = first_guess(leaf, &ws);
            for field in leaf.fields {
                if let Kind::Column(Holds::Numbers) = field.kind {
                    let index = filled[field.key].as_u64().unwrap() as usize;
                    assert_eq!(ws.columns[index].kind, ColumnType::Numeric, "{} {}", leaf.id, field.key);
                }
            }
        }
    }
    // Nothing to offer: every column stays unchosen, and each is asked for.
    let empty = Worksheet { columns: vec![] };
    let two = leaf("assistant.tests", "two-averages");
    let filled = first_guess(two, &empty);
    assert_eq!(troubles(two, &empty, &filled).iter().map(|trouble| trouble.field).collect::<Vec<_>>(), ["first", "second"]);
}
