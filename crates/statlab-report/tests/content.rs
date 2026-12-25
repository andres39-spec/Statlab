//! The words StatLab ships beside its code: Help › Examples (v1's `src/examples/examples.test.ts`)
//! and the file for AI assistants with its template (v1's `src/recipes/aiFile.test.ts`).

use statlab_data::recipe::{StepCheck, parse_recipe};
use statlab_data::recipe_data::prepare_recipe;
use statlab_data::results::ANALYSIS_IDS;
use statlab_data::settings::shape_of;
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};
use statlab_report::examples::ai_example::ai_example;
use statlab_report::examples::ai_file::{AiFileOptions, LearnSummary, Via, ai_file};
use statlab_report::examples::build::example_worksheet;
use statlab_report::examples::example::{ExampleItem, example_path};
use statlab_report::examples::examples;
use statlab_report::examples::menus::all_leaves;
use statlab_report::i18n::{Lang, Localized};

const LANGS: [Lang; 2] = [Lang::En, Lang::Es];

/// Whether `text` holds `word` with a word boundary at both ends, as `\b` reads them.
fn has_word(text: &str, word: &str) -> bool {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(word)
        .any(|(at, _)| !text[..at].chars().next_back().is_some_and(is_word) && !text[at + word.len()..].chars().next().is_some_and(is_word))
}

/// v1's `TRADEMARKS` (CLAUDE.md, "Naming and legal"): the trademark `text` names, if any.
fn trademark(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    for name in [
        concat!("mini", "tab"),
        "shainin",
        "isoplot",
        "sixpack",
        "positrol",
        "rolling top 5",
        "gemba kaizen",
        "gembakaizen",
        "blitz qfd",
        "global 8d",
        "treenet",
    ] {
        if lower.contains(name) {
            return Some(name.to_owned());
        }
    }
    for name in ["redx", "red x", "red-x", "greeny", "green y", "green-y"] {
        if has_word(&lower, name) {
            return Some(name.to_owned());
        }
    }
    for name in ["CART", "MARS"] {
        if has_word(text, name) {
            return Some(name.to_owned());
        }
    }
    ["Random Forests", "®", "™"].into_iter().find(|name| text.contains(name)).map(str::to_owned)
}

fn is_kebab(text: &str) -> bool {
    text.split('-').all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}

// ---- Help › Examples ------------------------------------------------------------------------

#[test]
fn the_examples_use_every_stat_and_graph_command_that_works() {
    let used: Vec<&str> = examples()
        .iter()
        .flat_map(|example| {
            example
                .items
                .iter()
                .filter_map(|item| if let ExampleItem::Step { command, .. } = item { Some(*command) } else { None })
                .collect::<Vec<_>>()
        })
        .collect();
    // The Assistant's report cards check these same analyses: a card or two show them.
    let unused: Vec<&&str> = ANALYSIS_IDS.iter().filter(|id| !id.starts_with("assistant.") && !used.contains(id)).collect();
    assert_eq!(unused, Vec::<&&str>::new());
}

#[test]
fn the_examples_have_unique_ids_and_file_names_that_are_safe_in_a_url() {
    let examples = examples();
    let mut ids: Vec<&str> = examples.iter().map(|example| example.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), examples.len());
    for lang in LANGS {
        let mut paths: Vec<String> = examples.iter().map(|example| example_path(example.file, lang, ".statlab")).collect();
        paths.sort();
        paths.dedup();
        assert_eq!(paths.len(), examples.len());
        for example in &examples {
            assert!(is_kebab(example.file.get(lang)), "{}", example.file.get(lang));
        }
    }
}

#[test]
fn the_examples_give_every_column_rows_and_a_name_in_each_language() {
    for example in examples() {
        for lang in LANGS {
            let mut names: Vec<&str> = example.columns.iter().map(|column| column.name.get(lang)).collect();
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), example.columns.len(), "{} ({lang:?})", example.id);
            let (worksheet, _) = example_worksheet(&example, lang).unwrap();
            for column in &worksheet.columns {
                assert!(!column.values.is_empty(), "{}: {}", example.id, column.name);
            }
        }
    }
}

#[test]
fn the_examples_explain_their_steps_in_both_languages_in_finished_words_free_of_trademarks() {
    for example in examples() {
        let notes = example.items.iter().filter_map(|item| if let ExampleItem::Note(text) = item { Some(*text) } else { None });
        let texts: Vec<Localized> = [example.title, example.summary].into_iter().chain(notes).collect();
        for text in &texts {
            for lang in LANGS {
                let words = text.get(lang);
                assert!(!words.trim().is_empty(), "{}", example.id);
                assert!(!words.contains('[') && !words.contains("TODO"), "{}: {words}", example.id);
                assert_eq!(trademark(words), None, "{} ({lang:?})", example.id);
            }
            // The same paragraphs and numbered points in both languages.
            assert_eq!(text.es.split('\n').count(), text.en.split('\n').count(), "{}: {}", example.id, text.en);
        }
        let notes = example.items.iter().filter(|item| matches!(item, ExampleItem::Note(_))).count();
        assert!(notes * 3 > example.items.len(), "{}", example.id);
    }
}

#[test]
fn finds_the_trademarks_v1_found() {
    for text in [concat!("Mini", "tab"), "Red-X", "GREEN Y", "a CART model", "MARS", "Random Forests", "Positrol", "StatLab®", "Sixpack™"]
    {
        assert!(trademark(text).is_some(), "{text}");
    }
    for text in ["shredx", "Cartesian", "Mars", "random forests of trees", "green yellow"] {
        assert_eq!(trademark(text), None, "{text}");
    }
}

// ---- The file for AI assistants -------------------------------------------------------------

const GUIDE_EN: &str = include_str!("../src/examples/aiGuide.en.md");
const GUIDE_ES: &str = include_str!("../src/examples/aiGuide.es.md");

fn learn_more(tool: &str, _: Lang) -> Option<LearnSummary> {
    Some(LearnSummary { path: format!("/learn/{}/", tool.replace('.', "-")), description: "What it does.".to_owned() })
}

fn make(lang: Lang, worksheet: &Worksheet, statistics: bool, via: Via) -> String {
    ai_file(&AiFileOptions { worksheet, lang, statistics, build: "abc1234", date: "2026-12-03", via, summaries: &learn_more }).unwrap()
}

fn empty() -> Worksheet {
    Worksheet { columns: Vec::new() }
}

fn en() -> String {
    make(Lang::En, &empty(), false, Via::Chat)
}

fn es() -> String {
    make(Lang::Es, &empty(), false, Via::Chat)
}

/// The text under a level-2 heading, up to the next one.
fn section(text: &str, heading: &str) -> String {
    let start = text.find(&format!("\n## {heading}\n")).unwrap_or_else(|| panic!("no section {heading}"));
    let end = text[start + 1..].find("\n## ").map_or(text.len(), |at| start + 1 + at);
    text[start..end].to_owned()
}

/// `Date.UTC(2026, 2, d)`.
fn day(d: u32) -> f64 {
    statlab_data::js::date_utc(2026.0, 2.0, f64::from(d)).unwrap()
}

fn sheet() -> Worksheet {
    let text = |t: &str| Some(Value::Text(t.to_owned()));
    let num = |v: f64| Some(Value::Number(v));
    Worksheet {
        columns: vec![
            Column { name: "Shift".to_owned(), kind: ColumnType::Text, values: vec![text("A"), text("B"), text("A"), text("C"), None] },
            Column {
                name: "Bore".to_owned(),
                kind: ColumnType::Numeric,
                values: vec![num(10.02), num(9.98), num(10.01), None, num(10.03)],
            },
            Column { name: "Made".to_owned(), kind: ColumnType::Date, values: (1..=5).map(|d| num(day(d))).collect() },
            Column { name: String::new(), kind: ColumnType::Numeric, values: vec![num(4.0), num(5.0)] },
        ],
    }
}

struct Headings {
    data: &'static str,
    file: &'static str,
    problems: &'static str,
    goals: &'static str,
}

fn headings(lang: Lang) -> Headings {
    match lang {
        Lang::En => Headings {
            data: "The person’s data",
            file: "The project file",
            problems: "Start from the person’s problem",
            goals: "Which analyses answer which question",
        },
        Lang::Es => Headings {
            data: "Los datos de la persona",
            file: "El archivo del proyecto",
            problems: "Empezar por el problema de la persona",
            goals: "Qué análisis responden qué pregunta",
        },
    }
}

/// The dotted command ids in backquotes, as v1's `/`([a-z]+(?:\.[a-z-]+)+)`/g` finds them.
fn command_ids(text: &str) -> Vec<String> {
    let is_id = |id: &str| {
        let mut parts = id.split('.');
        let first = parts.next().is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_lowercase()));
        let rest: Vec<&str> = parts.collect();
        first
            && !rest.is_empty()
            && rest.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
    };
    let mut ids = Vec::new();
    let mut at = 0;
    while let Some(open) = text[at..].find('`').map(|i| at + i) {
        match text[open + 1..].find('`').map(|i| open + 1 + i) {
            Some(close) if is_id(&text[open + 1..close]) => {
                ids.push(text[open + 1..close].to_owned());
                at = close + 1;
            }
            _ => at = open + 1,
        }
    }
    ids
}

#[test]
fn the_template_has_the_same_blocks_placeholders_and_headings_in_both_languages() {
    // v1's `shape`: each block marker, heading mark and last placeholder of a line, in order.
    let shape = |text: &str| -> Vec<String> {
        text.lines()
            .filter_map(|line| {
                if line.starts_with("<!-- if ") || line.starts_with("<!-- end -->") {
                    return Some(line.split(" -->").next().unwrap().to_owned());
                }
                let hashes = line.bytes().take_while(|&b| b == b'#').count();
                if (1..=3).contains(&hashes) && line.as_bytes().get(hashes) == Some(&b' ') {
                    return Some(line[..=hashes].to_owned());
                }
                let end = line.rfind("}}")?;
                let start = line[..end].rfind("{{")?;
                Some(line[start..end + 2].to_owned())
            })
            .collect()
    };
    assert_eq!(shape(GUIDE_ES), shape(GUIDE_EN));
    assert!(shape(GUIDE_EN).len() > 20);
}

#[test]
fn sets_the_assistant_to_interview_the_person_and_write_their_whole_project_in_the_interface_language() {
    let (en, es) = (en(), es());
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
fn tells_a_chat_assistant_how_to_deliver_the_project_and_an_mcp_client_how_to_run_it() {
    let en = en();
    assert!(section(&en, "Delivering the project").contains("File › Open project…"));
    assert!(!en.contains("## Using StatLab’s tools"));
    let mcp = make(Lang::En, &empty(), false, Via::Mcp);
    let tools = section(&mcp, "Using StatLab’s tools");
    for tool in ["describe_data", "check_recipe", "run_recipe"] {
        assert!(tools.contains(&format!("`{tool}`")), "{tool}");
    }
    assert!(!mcp.contains("## Delivering the project"));
    assert!(!mcp.contains("**For you, the person:**"));
    assert!(section(&make(Lang::Es, &empty(), false, Via::Mcp), "Cómo usar las herramientas de StatLab").contains("`run_recipe`"));
}

#[test]
fn lists_the_worksheets_columns_by_name_and_type_with_statistics_only_when_asked() {
    let data = headings(Lang::En).data;
    assert!(section(&en(), data).contains("StatLab hasn’t seen any data yet"));
    let columns = section(&make(Lang::En, &sheet(), false, Via::Chat), data);
    for line in [
        "data already in their worksheet (4 columns, 5 rows)",
        "- `Shift`: text; 4 values, 1 missing",
        "- `Bore`: numeric; 4 values, 1 missing",
        "- `Made`: date/time; 5 values, 0 missing",
        "- `C4` (no name): numeric; 2 values, 0 missing",
        "chose not to include summary statistics",
        "write a recipe **without \"data\"**",
    ] {
        assert!(columns.contains(line), "{line}\n{columns}");
    }
    assert!(!columns.contains("10.02"));
    let with_statistics = section(&make(Lang::En, &sheet(), true, Via::Chat), data);
    for line in [
        "- `Bore`: numeric; 4 values, 1 missing; mean 10.01, standard deviation 0.0216025, minimum 9.98, maximum 10.03",
        "- `Shift`: text; 4 values, 1 missing; 3 distinct values",
        "- `Made`: date/time; 5 values, 0 missing; from 2026-03-01 to 2026-03-05",
    ] {
        assert!(with_statistics.contains(line), "{line}\n{with_statistics}");
    }
    assert!(!with_statistics.contains("chose not to include"));
    assert!(
        section(&make(Lang::Es, &sheet(), true, Via::Chat), headings(Lang::Es).data)
            .contains("- `Bore`: numérica; 4 valores, 1 faltantes; media 10.01, desviación estándar 0.0216025, mínimo 9.98, máximo 10.03")
    );
    assert!(section(&make(Lang::En, &sheet(), false, Via::Mcp), data).contains("pass the same file as `data_file`"));
}

#[test]
fn gives_a_worked_example_project_that_statlab_opens_and_runs_as_it_stands() {
    for lang in LANGS {
        let text = if lang == Lang::En { en() } else { es() };
        let recipe = parse_recipe(&section(&text, headings(lang).file)).unwrap();
        assert_eq!(recipe, ai_example(lang));
        let prepared = prepare_recipe(&recipe, &empty());
        assert_eq!(prepared.data_problems, vec![]);
        let shapes: Vec<(ColumnType, usize)> =
            prepared.data.unwrap().columns.iter().map(|column| (column.kind, column.values.len())).collect();
        assert_eq!(shapes, [(ColumnType::Numeric, 20), (ColumnType::Text, 20), (ColumnType::Date, 20)]);
        assert!(prepared.checks.iter().all(|check| !matches!(check, StepCheck::Bad { .. })));
        assert_eq!(prepared.counts, (3, 3, 5));
    }
}

#[test]
fn matches_every_working_command_to_a_question_and_names_no_other() {
    for lang in LANGS {
        let text = if lang == Lang::En { en() } else { es() };
        let mut named = command_ids(&section(&text, headings(lang).goals));
        named.sort();
        named.dedup();
        let mut ids: Vec<String> = ANALYSIS_IDS.iter().map(|id| (*id).to_owned()).collect();
        ids.sort();
        assert_eq!(named, ids, "{lang:?}");
    }
}

/// The situations of “Start from the person’s problem”: each bullet that opens with a bold title.
fn situations(text: &str, lang: Lang) -> Vec<String> {
    section(text, headings(lang).problems).lines().filter(|line| line.starts_with("- **")).map(str::to_owned).collect()
}

#[test]
fn starts_from_the_persons_problem_many_shop_floor_situations_each_with_questions_and_working_commands() {
    let settings: Vec<&str> =
        ANALYSIS_IDS.iter().flat_map(|id| shape_of(id).unwrap().fields().iter().map(|(key, _)| *key).collect::<Vec<_>>()).collect();
    let (en, es) = (en(), es());
    for (lang, text, ask, use_) in [(Lang::En, &en, "Ask: ", "Use "), (Lang::Es, &es, "Pregunta: ", "Usa ")] {
        let listed = situations(text, lang);
        assert!(listed.len() >= 35, "{lang:?}: {}", listed.len());
        for line in &listed {
            assert!(line.contains(ask) && line.contains(use_), "{line}");
            let ids = command_ids(line);
            assert!(!ids.is_empty(), "{line}");
            for id in &ids {
                assert!(ANALYSIS_IDS.contains(&id.as_str()), "{id} in {line}");
            }
            for (at, _) in line.match_indices("`\"") {
                let key: String = line[at + 2..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                if line[at + 2 + key.len()..].starts_with('"') {
                    assert!(settings.contains(&key.as_str()), "{key} in {line}");
                }
            }
        }
        let interview = section(text, if lang == Lang::En { "The interview" } else { "La entrevista" });
        assert!(interview.contains(&format!("“{}”", headings(lang).problems)));
    }
    // The two languages give the same situations, in the same order, with the same commands.
    let commands = |lines: Vec<String>| lines.iter().map(|line| command_ids(line)).collect::<Vec<_>>();
    assert_eq!(commands(situations(&es, Lang::Es)), commands(situations(&en, Lang::En)));
    assert!(section(&en, headings(Lang::En).problems).contains("### What StatLab can do for them"));
}

#[test]
fn documents_every_command_with_every_setting_its_type_and_default() {
    let en = en();
    let commands = section(&en, "Commands");
    for id in ANALYSIS_IDS {
        let start = commands.find(&format!("`{id}`")).unwrap_or_else(|| panic!("{id}"));
        let end = commands[start..].find("\n### ").map_or(commands.len(), |at| start + at);
        let block = &commands[start..end];
        for (key, shape) in shape_of(id).unwrap().fields() {
            assert!(block.contains(&format!("- `{key}`: {}", shape.doc(true))), "{id}: {key}");
        }
    }
    assert!(commands.contains("### Graph › Histogram\n\n`graph.histogram`"));
    assert!(commands.contains("- `columns`: [column name, …] (1 or more); required. Numeric columns, one histogram each."));
    assert!(commands.contains("- `fit`: true | false; default false. Draw the normal curve"));
    assert!(commands.contains("[Learn more](https://statlab.cc/learn/"));
    assert!(commands.contains("Rules: Subgroups have at least 2 values each"));
    assert!(section(&es(), "Comandos").contains("### Gráfica › Histograma"));
}

#[test]
fn lists_the_tests_for_special_causes_and_the_distributions_parameters() {
    let en = en();
    assert!(section(&en, "Tests for special causes").contains("2. 9 points in a row on the same side of the center line"));
    assert!(section(&en, "Distributions").contains("- \"normal\": mean (any number), standard deviation (positive)"));
    assert!(section(&es(), "Distribuciones").contains("- \"binomial\":"));
}

#[test]
fn names_the_commands_that_are_not_built_yet_so_the_assistant_does_not_make_them_up() {
    let en = en();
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
fn the_file_for_ai_assistants_keeps_trademarks_out() {
    for text in [en(), es(), make(Lang::En, &empty(), false, Via::Mcp), GUIDE_EN.to_owned(), GUIDE_ES.to_owned()] {
        let lower = text.to_lowercase();
        for name in [concat!("mini", "tab"), "red x", "shainin", "isoplot", "sixpack"] {
            assert!(!lower.contains(name), "{name}");
        }
    }
}

// ---- The Assistant's questions (P10) ---------------------------------------------------------

#[test]
fn the_assistants_questions_and_report_cards_are_free_of_trademarks() {
    let tree = include_str!("../src/assistant/tree.rs");
    let words = include_str!("../src/views/plain/assistant.rs");
    for text in [tree, words].into_iter().flat_map(|source| source.split('"').skip(1).step_by(2)) {
        assert_eq!(trademark(text), None, "{text}");
    }
}
