//! Help › Examples and the file for AI assistants: what the TypeScript's own types and tests
//! guaranteed, checked here; until R11 `src/examples/examples.differential.test.ts`
//! and `src/recipes/aiFile.differential.test.ts` held the rest to v1, and `cargo xtask referee`
//! runs the examples step by step in CPython.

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
            assert_eq!(output[0].get("createdAt"), Some(&Js::String("2027-01-14T05:00:00.000Z".to_owned())));
            // The data, which would open the report of a small worksheet (the resin's, not the
            // molding cell's, the shafts' with their gage study or the welds' with their dominant-cause search), stay in the project file; the resin example's message, which its
            // notes refer to, goes into the report.
            let toggled = built.content.report.get("toggled").cloned();
            let expected = match example.id {
                "shaft-diameters" | "molding-defects" | "spot-welding" | "coffee-roastery" | "oxide-film" => vec![],
                "fill-weights" | "pump-noise" => vec!["data".to_owned()],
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

/// The file for AI assistants as v1's `src/recipes/aiFile.test.ts` made it.
fn ai(lang: Lang, worksheet: &Worksheet, statistics: bool, via: Via) -> String {
    let none: &LearnSummaries = &|_, _| None;
    ai_file(&AiFileOptions { worksheet, lang, statistics, build: "abc1234", date: "2026-12-03", via, summaries: none }).unwrap()
}

fn empty() -> Worksheet {
    Worksheet { columns: Vec::new() }
}

/// The text under a level-2 heading, up to the next one.
fn section<'a>(text: &'a str, heading: &str) -> &'a str {
    let start = text.find(&format!("\n## {heading}\n")).unwrap_or_else(|| panic!("no section {heading}"));
    let end = text[start + 1..].find("\n## ").map_or(text.len(), |end| start + 1 + end);
    &text[start..end]
}

/// The command ids in backticks: `graph.histogram`.
fn command_ids(text: &str) -> Vec<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter(|word| {
            let mut parts = word.split('.');
            parts.next().is_some_and(|first| !first.is_empty() && first.bytes().all(|b| b.is_ascii_lowercase()))
                && word.contains('.')
                && parts.all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
        })
        .map(str::to_owned)
        .collect()
}

const PROBLEMS: [(Lang, &str); 2] = [(Lang::En, "Start from the person’s problem"), (Lang::Es, "Empezar por el problema de la persona")];

fn ai_sheet() -> Worksheet {
    const MARCH: f64 = 1_772_323_200_000.0; // 1 March 2026, UTC
    let text = |v: &str| Some(Value::Text(v.to_owned()));
    let number = |v: f64| Some(Value::Number(v));
    Worksheet {
        columns: vec![
            Column { name: "Shift".to_owned(), kind: ColumnType::Text, values: vec![text("A"), text("B"), text("A"), text("C"), None] },
            Column {
                name: "Bore".to_owned(),
                kind: ColumnType::Numeric,
                values: vec![number(10.02), number(9.98), number(10.01), None, number(10.03)],
            },
            Column {
                name: "Made".to_owned(),
                kind: ColumnType::Date,
                values: (0..5).map(|d| number(MARCH + f64::from(d) * 86_400_000.0)).collect(),
            },
            Column { name: String::new(), kind: ColumnType::Numeric, values: vec![number(4.0), number(5.0)] },
        ],
    }
}

#[test]
fn the_ai_file_sets_the_assistant_to_interview_the_person_in_the_interface_language() {
    let (en, es) = (ai(Lang::En, &empty(), false, Via::Chat), ai(Lang::Es, &empty(), false, Via::Chat));
    assert!(en.starts_with("# StatLab for AI assistants\n\nMade by StatLab SPC (build abc1234) on 2026-12-03."));
    assert!(section(&en, "Your job").contains("Never compute, estimate or state results"));
    let interview = section(&en, "The interview");
    for step in [
        "Their question",
        "The goal",
        "The data",
        "Check the data back",
        "The project",
        "The plan",
        "Write the project",
        "Deliver it",
        "Afterwards",
    ] {
        assert!(interview.contains(&format!("**{step}.**")), "{step}");
    }
    assert!(en.contains("**Privacy:** data you give an AI assistant go to the company that runs it."));
    assert!(es.starts_with("# StatLab para asistentes de IA\n\nHecho por StatLab SPC (versión abc1234) el 2026-12-03."));
    assert!(section(&es, "Cómo entregar el proyecto").contains("Archivo › Abrir proyecto…"));
    for text in [&en, &es] {
        assert!(!text.contains("{{") && !text.contains("<!--") && !text.contains("\n\n\n"));
    }
}

#[test]
fn the_ai_file_tells_a_chat_how_to_deliver_the_project_and_an_mcp_client_how_to_run_it() {
    let en = ai(Lang::En, &empty(), false, Via::Chat);
    assert!(section(&en, "Delivering the project").contains("File › Open project…"));
    assert!(!en.contains("## Using StatLab’s tools"));
    let mcp = ai(Lang::En, &empty(), false, Via::Mcp);
    let tools = section(&mcp, "Using StatLab’s tools");
    for tool in ["describe_data", "check_recipe", "run_recipe"] {
        assert!(tools.contains(&format!("`{tool}`")), "{tool}");
    }
    assert!(!mcp.contains("## Delivering the project"));
    assert!(!mcp.contains("**For you, the person:**"));
    assert!(section(&ai(Lang::Es, &empty(), false, Via::Mcp), "Cómo usar las herramientas de StatLab").contains("`run_recipe`"));
}

#[test]
fn the_ai_file_lists_the_columns_by_name_and_type_with_statistics_only_when_asked() {
    let data = "The person’s data";
    assert!(section(&ai(Lang::En, &empty(), false, Via::Chat), data).contains("StatLab hasn’t seen any data yet"));
    let plain = ai(Lang::En, &ai_sheet(), false, Via::Chat);
    let columns = section(&plain, data);
    for line in [
        "data already in their worksheet (4 columns, 5 rows)",
        "- `Shift`: text; 4 values, 1 missing",
        "- `Bore`: numeric; 4 values, 1 missing",
        "- `Made`: date/time; 5 values, 0 missing",
        "- `C4` (no name): numeric; 2 values, 0 missing",
        "chose not to include summary statistics",
        "write a recipe **without \"data\"**",
    ] {
        assert!(columns.contains(line), "{line}");
    }
    assert!(!columns.contains("10.02"));
    let with = ai(Lang::En, &ai_sheet(), true, Via::Chat);
    let stats = section(&with, data);
    assert!(
        stats.contains("- `Bore`: numeric; 4 values, 1 missing; mean 10.01, standard deviation 0.0216025, minimum 9.98, maximum 10.03")
    );
    assert!(stats.contains("- `Shift`: text; 4 values, 1 missing; 3 distinct values"));
    assert!(stats.contains("- `Made`: date/time; 5 values, 0 missing; from 2026-03-01 to 2026-03-05"));
    assert!(!stats.contains("chose not to include"));
    assert!(
        section(&ai(Lang::Es, &ai_sheet(), true, Via::Chat), "Los datos de la persona")
            .contains("- `Bore`: numérica; 4 valores, 1 faltantes; media 10.01, desviación estándar 0.0216025, mínimo 9.98, máximo 10.03")
    );
    assert!(section(&ai(Lang::En, &ai_sheet(), false, Via::Mcp), data).contains("pass the same file as `data_file`"));
}

#[test]
fn the_ai_file_gives_a_worked_example_project_that_statlab_opens_and_runs_as_it_stands() {
    use statlab_data::recipe::{StepCheck, parse_recipe};
    use statlab_data::recipe_data::prepare_recipe;
    use statlab_report::examples::ai_example::ai_example;
    for (lang, heading) in [(Lang::En, "The project file"), (Lang::Es, "El archivo del proyecto")] {
        let recipe = parse_recipe(section(&ai(lang, &empty(), false, Via::Chat), heading)).unwrap();
        assert_eq!(recipe, ai_example(lang));
        let prepared = prepare_recipe(&recipe, &empty());
        assert!(prepared.data_problems.is_empty());
        let kinds: Vec<(ColumnType, usize)> = prepared.data.unwrap().columns.iter().map(|c| (c.kind, c.values.len())).collect();
        assert_eq!(kinds, [(ColumnType::Numeric, 20), (ColumnType::Text, 20), (ColumnType::Date, 20)]);
        assert!(prepared.checks.iter().all(|check| !matches!(check, StepCheck::Bad { .. })));
        assert_eq!(prepared.counts, (3, 3, 5));
    }
}

#[test]
fn the_ai_file_documents_every_data_step_with_an_example_that_runs() {
    use statlab_data::data_steps::{DATA_STEPS, data_shape};
    use statlab_data::json::parse;
    use statlab_data::recipe::{StepCheck, check_step};
    let column = |name: &str, kind: ColumnType, value: Value| Column { name: name.into(), kind, values: vec![Some(value)] };
    let mut columns: Vec<Column> = ["Weight", "Head 1", "Head 2", "Lot", "Gross", "Tare", "z"]
        .map(|name| column(name, ColumnType::Numeric, Value::Number(1.0)))
        .into();
    columns.push(column("Head", ColumnType::Text, Value::Text("H1".into())));
    columns.push(column("Day", ColumnType::Date, Value::Number(1_796_601_600_000.0)));
    let sheet = Worksheet { columns };
    for (lang, heading) in [(Lang::En, "Data and Calc steps"), (Lang::Es, "Pasos de Datos y Calc")] {
        let file = ai(lang, &empty(), false, Via::Chat);
        let text = section(&file, heading);
        let steps: Vec<Js> = text
            .lines()
            .filter_map(|line| line.strip_prefix("- `")?.split_once("`:"))
            .map(|(step, _)| parse(step).unwrap_or_else(|_| panic!("{step}")))
            .collect();
        let mut ids = Vec::new();
        for step in &steps {
            let check = check_step(step, &sheet);
            let StepCheck::Data { id, .. } = &check else { panic!("{check:?}") };
            for (key, _) in data_shape(id).unwrap().fields() {
                assert!(text.contains(&format!("\"{key}\"")), "{lang:?} {id} {key}");
            }
            ids.push(id.clone());
        }
        assert_eq!(ids, DATA_STEPS, "{lang:?}");
    }
}

#[test]
fn the_ai_file_matches_every_working_command_to_a_question_and_names_no_other() {
    for (lang, heading) in [(Lang::En, "Which analyses answer which question"), (Lang::Es, "Qué análisis responden qué pregunta")] {
        let mut named = command_ids(section(&ai(lang, &empty(), false, Via::Chat), heading));
        named.sort();
        named.dedup();
        let mut all: Vec<&str> = ANALYSIS_IDS.to_vec();
        all.sort_unstable();
        assert_eq!(named, all, "{lang:?}");
    }
}

#[test]
fn the_ai_file_starts_from_the_persons_problem_with_questions_and_working_commands() {
    let settings: Vec<&str> =
        ANALYSIS_IDS.iter().flat_map(|id| shape_of(id).unwrap().fields().iter().map(|(key, _)| *key).collect::<Vec<_>>()).collect();
    let mut by_lang = Vec::new();
    for ((lang, heading), (ask, use_)) in PROBLEMS.into_iter().zip([("Ask: ", "Use "), ("Pregunta: ", "Usa ")]) {
        let text = ai(lang, &empty(), false, Via::Chat);
        let listed: Vec<&str> = section(&text, heading).lines().filter(|line| line.starts_with("- **")).collect();
        assert!(listed.len() >= 35, "{lang:?}: {}", listed.len());
        for line in &listed {
            assert!(line.contains(ask) && line.contains(use_), "{line}");
            let ids = command_ids(line);
            assert!(!ids.is_empty(), "{line}");
            for id in &ids {
                assert!(ANALYSIS_IDS.contains(&id.as_str()), "{id} in {line}");
            }
            for key in line.split("`\"").skip(1).map(|rest| rest.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').next().unwrap()) {
                assert!(settings.contains(&key), "{key} in {line}");
            }
        }
        let interview = section(&text, if lang == Lang::En { "The interview" } else { "La entrevista" });
        assert!(interview.contains(&format!("“{heading}”")), "{lang:?}");
        by_lang.push(listed.iter().map(|line| command_ids(line)).collect::<Vec<_>>());
    }
    // The two languages give the same situations, in the same order, with the same commands.
    assert_eq!(by_lang[0], by_lang[1]);
    assert!(section(&ai(Lang::En, &empty(), false, Via::Chat), PROBLEMS[0].1).contains("### What StatLab can do for them"));
}

#[test]
fn the_ai_file_documents_every_command_with_every_setting_its_type_and_default() {
    use statlab_report::examples::ai_file::LearnSummary;
    let summaries: &LearnSummaries = &|id, _| {
        (id == "graph.histogram")
            .then(|| LearnSummary { path: "/learn/histogram/".to_owned(), description: "Shape of a sample.".to_owned() })
    };
    let options = AiFileOptions {
        worksheet: &empty(),
        lang: Lang::En,
        statistics: false,
        build: "abc1234",
        date: "2026-12-03",
        via: Via::Chat,
        summaries,
    };
    let en = ai_file(&options).unwrap();
    let commands = section(&en, "Commands");
    for id in ANALYSIS_IDS {
        let start = commands.find(&format!("`{id}`")).unwrap_or_else(|| panic!("{id}"));
        let block = &commands[start..commands[start..].find("\n### ").map_or(commands.len(), |end| start + end)];
        for (key, shape) in shape_of(id).unwrap().fields() {
            assert!(block.contains(&format!("- `{key}`: {}", shape.doc(true))), "{id}: {key}");
        }
    }
    assert!(commands.contains("### Graph › Histogram\n\n`graph.histogram`"));
    assert!(commands.contains("- `columns`: [column name, …] (1 or more); required. Numeric columns, one histogram each."));
    assert!(commands.contains("- `fit`: true | false; default false. Draw the normal curve"));
    assert!(commands.contains("`graph.histogram`. Shape of a sample. [Learn more](https://statlab.cc/learn/histogram/)"));
    assert!(commands.contains("Rules: Subgroups have at least 2 values each"));
    assert!(section(&ai(Lang::Es, &empty(), false, Via::Chat), "Comandos").contains("### Gráfica › Histograma"));
}

#[test]
fn the_ai_file_lists_the_tests_and_distributions_and_the_commands_not_built_yet() {
    let (en, es) = (ai(Lang::En, &empty(), false, Via::Chat), ai(Lang::Es, &empty(), false, Via::Chat));
    assert!(section(&en, "Tests for special causes").contains("2. 9 points in a row on the same side of the center line"));
    assert!(section(&en, "Distributions").contains("- \"normal\": mean (any number), standard deviation (positive)"));
    assert!(section(&es, "Distribuciones").contains("- \"binomial\":"));
    // Every P2, P3, P5, P6, P7, P8 and P9 command is built, so the planned commands are later phases'.
    let planned = section(&en, "Not in StatLab yet");
    assert!(
        planned.contains(", phase P11: ")
            && !planned.contains(", phase P9: ")
            && !planned.contains(", phase P5: ")
            && !planned.contains(", phase P8: ")
            && !planned.contains(", phase P7: ")
            && !planned.contains(", phase P2: ")
            && !planned.contains(", phase P3: ")
            && !planned.contains(", phase P6: ")
    );
    for (id, leaf) in all_leaves() {
        if leaf.phase.is_some() {
            assert!(!en.contains(&format!("`{id}`")), "{id}");
        }
    }
}

#[test]
fn the_ai_guides_have_the_same_blocks_placeholders_and_headings_and_no_trademarks() {
    const EN: &str = include_str!("../src/examples/aiGuide.en.md");
    const ES: &str = include_str!("../src/examples/aiGuide.es.md");
    // Each line that is a block's start or end, a heading's level, or ends in a placeholder.
    let shape = |text: &str| -> Vec<String> {
        text.lines()
            .filter_map(|line| {
                if line.starts_with("<!-- if ") || line == "<!-- end -->" {
                    Some(line.to_owned())
                } else if let Some(level) = ["### ", "## ", "# "].iter().find(|level| line.starts_with(**level)) {
                    Some((*level).to_owned())
                } else if line.ends_with("}}") {
                    line.rfind("{{").map(|start| line[start..].to_owned())
                } else {
                    None
                }
            })
            .collect()
    };
    assert_eq!(shape(ES), shape(EN));
    let mcp = ai(Lang::En, &empty(), false, Via::Mcp);
    for text in [ai(Lang::En, &empty(), false, Via::Chat), ai(Lang::Es, &empty(), false, Via::Chat), mcp, EN.to_owned(), ES.to_owned()] {
        let lower = text.to_lowercase();
        for mark in [concat!("mini", "tab"), "red x", "shainin", "isoplot", "sixpack"] {
            assert!(!lower.contains(mark), "{mark}");
        }
    }
}

#[test]
fn the_fill_weights_example_carries_a_dmaic_workspace_whose_tools_feed_each_other() {
    use statlab_data::json::{array, text};
    use statlab_data::workspace::{data_of, entry_phase, workspace_tools};
    let example = examples().into_iter().find(|example| example.id == "fill-weights").unwrap();
    for lang in [Lang::En, Lang::Es] {
        let built = build_example(&example, lang, &mut |step: StepRun| done(&step), examples_date()).unwrap();
        let workspace = &built.content.workspace;
        assert_eq!(text(workspace.get("roadmap")), Some("dmaic"));
        assert_eq!(text(workspace.get("current")), Some("improve"));
        let kinds: Vec<&str> = workspace_tools(workspace).iter().filter_map(|tool| text(tool.get("kind"))).collect();
        assert_eq!(kinds, ["charter", "sipoc", "fishbone", "ce-matrix", "pfmea", "control-plan"]);
        let passed: Vec<&str> = array(workspace.get("phases"))
            .unwrap()
            .iter()
            .filter(|phase| text(phase.get("status")) == Some("passed"))
            .filter_map(|phase| text(phase.get("id")))
            .collect();
        assert_eq!(passed, ["define", "measure", "analyze"]);
        // The matrix took the fishbone's five causes; its totals 10·s1 + 8·s2 are 162, 102, 114, 54
        // and 34, mean 93.2, so the PFMEA took the three at or above it, highest first, and the
        // control plan each of those.
        let matrix = data_of(workspace, "ce-matrix")[0];
        assert_eq!(array(matrix.get("inputs")).unwrap().len(), 5);
        let pfmea = array(data_of(workspace, "pfmea")[0].get("rows")).unwrap();
        assert_eq!(pfmea.len(), 3);
        assert!(pfmea.iter().all(|row| matches!(row.get("severity"), Some(Js::Number(_)))), "the ratings are kept");
        let plan = array(data_of(workspace, "control-plan")[0].get("rows")).unwrap();
        assert_eq!(plan.len(), 3);
        // Every analysis is filed in a phase: the measurements in Measure, the charts in Control.
        let Js::Array(output) = &built.content.output else { panic!() };
        for entry in output.iter().filter(|entry| text(entry.get("kind")) == Some("analysis")) {
            let id = text(entry.get("id")).unwrap();
            let phase = entry_phase(workspace, id).unwrap_or_else(|| panic!("{id} unfiled"));
            match text(entry.get("analysis")).unwrap() {
                "stat.basic.descriptive" => assert_eq!(phase, "measure"),
                "stat.control-charts.time-weighted.ewma" => assert_eq!(phase, "control"),
                "stat.basic.two-t" => assert_eq!(phase, "analyze"),
                _ => {}
            }
        }
    }
}
