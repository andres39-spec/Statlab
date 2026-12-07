//! Help › Examples and the file for AI assistants: what the TypeScript's own types and tests
//! guaranteed, checked here; `src/examples/examples.differential.test.ts` and
//! `src/recipes/aiFile.differential.test.ts` hold the rest to v1.

use statlab_data::json::Js;
use statlab_data::menu_leaves::MENU_LEAVES;
use statlab_data::results::ANALYSIS_IDS;
use statlab_data::settings::shape_of;
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};
use statlab_report::examples::ai_file::{AiFileOptions, LearnSummaries, Via, ai_file, fill_template};
use statlab_report::examples::build::{StepRun, build_example, example_worksheet};
use statlab_report::examples::docs;
use statlab_report::examples::example::ExampleItem;
use statlab_report::examples::menus::{all_leaves, command_title};
use statlab_report::examples::{examples, examples_date};
use statlab_report::i18n::Lang;

fn done(run: &StepRun) -> Result<Js, String> {
    Ok(Js::Object(vec![
        ("id".to_owned(), Js::String("random".to_owned())),
        ("analysis".to_owned(), Js::String(run.id.to_owned())),
        ("status".to_owned(), Js::Object(vec![("state".to_owned(), Js::String("done".to_owned()))])),
    ]))
}

#[test]
fn the_menus_have_the_leaves_the_recipes_know() {
    let leaves: Vec<(String, Option<&str>)> = all_leaves().into_iter().map(|(id, leaf)| (id, leaf.phase)).collect();
    let known: Vec<(String, Option<&str>)> = MENU_LEAVES.iter().map(|(id, phase)| ((*id).to_owned(), *phase)).collect();
    assert_eq!(leaves, known);
    assert_eq!(command_title("calc.calculator").en, "Calculator");
    assert_eq!(command_title("stat.quality.capability.normal").es, "Análisis de capacidad normal");
    assert_eq!(command_title("nothing").en, "nothing");
}

#[test]
fn every_example_builds_in_both_languages_with_every_step_checked() {
    for example in examples() {
        for lang in [Lang::En, Lang::Es] {
            let mut runs = Vec::new();
            let mut run = |step: StepRun| {
                runs.push(step.id.to_owned());
                done(&step)
            };
            let built = build_example(&example, lang, &mut run, examples_date()).unwrap();
            let steps = example.items.iter().filter(|item| matches!(item, ExampleItem::Step { .. })).count();
            assert_eq!(runs.len(), steps, "{}", example.id);
            let Js::Array(output) = &built.content.output else { panic!("no output") };
            assert_eq!(output.len(), example.items.len());
            assert_eq!(
                output[0].get("id"),
                Some(&Js::String(format!("e-example-{}-{}-01", example.id, if lang == Lang::En { "en" } else { "es" })))
            );
            assert_eq!(output[0].get("createdAt"), Some(&Js::String("2026-12-03T12:00:00.000Z".to_owned())));
            // The data, which would open the report of a small worksheet (the shafts' and the resin's,
            // not the molding cell's), stay in the project file; the resin example's message, which its
            // notes refer to, goes into the report.
            let toggled = built.content.report.get("toggled").cloned();
            let expected = match example.id {
                "shaft-diameters" => vec!["data".to_owned()],
                "molding-defects" => vec![],
                _ => vec!["data".to_owned(), format!("e-example-resin-strength-{}-02", if lang == Lang::En { "en" } else { "es" })],
            };
            assert_eq!(toggled, Some(Js::Array(expected.into_iter().map(Js::String).collect())), "{}", example.id);
        }
    }
}

#[test]
fn the_calculated_column_is_strength_to_two_decimals() {
    let resin = examples().into_iter().find(|example| example.id == "resin-strength").unwrap();
    let (worksheet, formulas) = example_worksheet(&resin, Lang::Es).unwrap();
    assert_eq!(formulas[0].1.formula, "round('Carga' / 'Área', 2)");
    assert_eq!(formulas[0].1.index, 5);
    assert_eq!(worksheet.columns[5].name, "Resistencia");
    assert_eq!(worksheet.columns[5].values[0], Some(Value::Number(50.87)));
}

#[test]
fn a_step_that_fails_stops_the_build() {
    let shafts = examples().into_iter().next().unwrap();
    let mut fail =
        |_: StepRun| Ok(Js::Object(vec![("status".to_owned(), Js::Object(vec![("state".to_owned(), Js::String("failed".to_owned()))]))]));
    let error = build_example(&shafts, Lang::En, &mut fail, examples_date()).err().unwrap();
    assert_eq!(error, "Example shaft-diameters (en): stat.basic.descriptive failed: {\"state\":\"failed\"}");
}

#[test]
fn every_setting_of_every_command_has_a_note() {
    for id in ANALYSIS_IDS {
        let notes = docs::notes(id);
        for (key, _) in shape_of(id).unwrap().fields() {
            assert!(notes.iter().any(|(known, _)| known == key), "{id}: {key}");
        }
    }
}

#[test]
fn templates_keep_the_blocks_whose_flags_hold() {
    let template = [
        "a {{x}}",
        "<!-- if one -->",
        "b",
        "<!-- if !two -->",
        "c",
        "<!-- end -->",
        "<!-- end -->",
        "<!-- if two -->",
        "d",
        "<!-- end -->",
        "e",
    ]
    .join("\n");
    let fill = |one, two, x: &str| fill_template(&template, &[("one", one), ("two", two)], &[("x", x.to_owned())]).unwrap();
    assert_eq!(fill(true, false, "1"), "a 1\nb\nc\ne");
    assert_eq!(fill(false, true, "2"), "a 2\nd\ne");
    assert_eq!(fill(true, true, "3"), "a 3\nb\nd\ne");
    assert_eq!(fill_template("{{nope}}", &[], &[]), Err("Unknown placeholder: nope".to_owned()));
    assert_eq!(fill_template("<!-- if x -->", &[], &[]), Err("Unknown flag: x".to_owned()));
    assert_eq!(fill_template("<!-- end -->", &[], &[]), Err("An <!-- end --> without its <!-- if -->".to_owned()));
    assert_eq!(fill_template("<!-- if x -->", &[("x", true)], &[]), Err("An <!-- if --> without its <!-- end -->".to_owned()));
    assert_eq!(fill_template("a\n\n\n\nb{{{x}}}", &[], &[("x", "\n\n\n".to_owned())]).unwrap(), "a\n\nb{\n\n}");
}

#[test]
fn the_file_for_ai_assistants_names_the_columns_and_every_command() {
    let worksheet = Worksheet {
        columns: vec![
            Column {
                name: "Shift".to_owned(),
                kind: ColumnType::Text,
                values: vec![Some(Value::Text("A".to_owned())), Some(Value::Text("B".to_owned())), None],
            },
            Column {
                name: "Bore".to_owned(),
                kind: ColumnType::Numeric,
                values: vec![Some(Value::Number(10.02)), Some(Value::Number(9.98))],
            },
            Column { name: String::new(), kind: ColumnType::Numeric, values: vec![Some(Value::Number(4.0))] },
        ],
    };
    let none: &LearnSummaries = &|_, _| None;
    for lang in [Lang::En, Lang::Es] {
        let file = ai_file(&AiFileOptions {
            worksheet: &worksheet,
            lang,
            statistics: true,
            build: "abc",
            date: "2026-12-07",
            via: Via::Chat,
            summaries: none,
        })
        .unwrap();
        assert!(!file.contains("{{"), "a placeholder is left");
        for id in ANALYSIS_IDS {
            assert!(file.contains(&format!("`{id}`.")), "{id}");
        }
        assert!(file.contains("`C3`"));
        assert!(file.contains("1,000"));
    }
    let en = ai_file(&AiFileOptions {
        worksheet: &worksheet,
        lang: Lang::En,
        statistics: true,
        build: "abc",
        date: "2026-12-07",
        via: Via::Mcp,
        summaries: none,
    })
    .unwrap();
    assert!(en.contains("- `Bore`: numeric; 2 values, 0 missing; mean 10, standard deviation 0.0282843, minimum 9.98, maximum 10.02"));
    assert!(en.contains("- `Shift`: text; 2 values, 1 missing; 2 distinct values"));
}
