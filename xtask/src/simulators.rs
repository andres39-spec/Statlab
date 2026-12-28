//! Help › Simulators' guided exercises (P10): each Learn article's stated run played on the model and
//! analyzed by the Rust engine, and every number the article quotes held to what they give.

use serde_json::{Value, json};
use statlab_data::doe_design::{DesignColumnNames, FactorLevels, Layout, TwoLevel, add_design_worksheet, factorial_runs};
use statlab_data::js::to_fixed;
use statlab_data::json;
use statlab_data::recipe::{StepCheck, check_step};
use statlab_data::simulators::catapult::{self, Kind, MIDDLE, Session, Settings};
use statlab_data::simulators::gage::{Gauge, Instrument, Plan as GagePlan, Study, crossed_columns, master_columns};
use statlab_data::simulators::line::{self, Act, CauseKind, Level, Run};
use statlab_data::worksheet::{Column, ColumnType, Value as Cell, Worksheet};
use statlab_report::charts::axes::Decimal;
use statlab_report::examples::build::example_regional;
use statlab_report::examples::examples_date;
use statlab_report::i18n::Lang;
use statlab_report::scripts::analyses::analysis_run;
use statlab_report::scripts::steps::{StepRunOptions, run_analysis_entry};
use statlab_report::simulators::{Page, StudyResult, Told, catapult_debrief, gauge_debrief, line_debrief};

use crate::example_notes::{quoted_numbers, view_numbers};

/// A command run on a worksheet as a recipe runs it: its saved result.
fn result(command: &str, settings: Value, worksheet: &Worksheet) -> Value {
    let step = json::from_serde(&json!({ "command": command, "settings": settings }));
    let (id, settings) = match check_step(&step, worksheet) {
        StepCheck::Analysis { id, settings, .. } => (id, settings),
        other => panic!("{command}: {other:?}"),
    };
    let natural = |a: &str, b: &str| statlab_data::collate::natural_compare(a, b);
    let options = StepRunOptions { worksheet, regional: example_regional(Lang::En), natural: &natural, now: examples_date(), author: None };
    let entry = json::to_serde(&run_analysis_entry(&id, &settings, &options, &mut crate::build::engine, "").unwrap());
    assert_eq!(entry["status"]["state"], "done", "{}", entry["status"]);
    entry["status"]["result"].clone()
}

fn xbar_r(run: &Run) -> Value {
    let worksheet = Worksheet { columns: run.columns(["Sample", "Shaft", "Diameter"]) };
    result(
        "stat.control-charts.subgroups.xbar-r",
        json!({ "columns": ["Diameter"], "subgroup": { "kind": "column", "column": "Sample" }, "historical": { "mean": [20], "sigma": [] } }),
        &worksheet,
    )
}

fn code(lang: Lang) -> &'static str {
    if lang == Lang::Es { "es" } else { "en" }
}

/// The page of a debrief: the articles write decimal points in both languages.
fn page(lang: Lang) -> Page {
    Page { lang, decimal: Decimal::Point }
}

/// The sections of an article that work its example, from its `Example` heading to the common mistakes.
fn worked(id: &str, lang: Lang) -> String {
    let text = std::fs::read_to_string(crate::root().join(format!("content/learn/{}/{id}.md", code(lang)))).unwrap();
    let [from, to] = match lang {
        Lang::En => ["## Example", "## Common mistakes"],
        Lang::Es => ["## Ejemplo", "## Errores comunes"],
    };
    let (_, rest) = text.split_once(from).unwrap();
    rest.split_once(to).unwrap().0.to_owned()
}

/// Every number of three digits or more, or with decimals, that the article's example quotes is one the
/// results show, the debriefs tell or `given` lists (the exercise's own settings and the sums it does).
fn quotes_only(id: &str, lang: Lang, results: &[&Value], debriefs: &[&Told], given: &[f64]) {
    let mut shown = given.to_vec();
    for result in results {
        shown.extend(view_numbers(&serde_json::from_value((*result).clone()).unwrap(), lang));
    }
    let every = |text: &str| -> Vec<f64> {
        text.split(|c: char| !c.is_ascii_digit() && c != '.').filter_map(|part| part.trim_matches('.').parse().ok()).collect()
    };
    for told in debriefs {
        shown.extend(told.plain.iter().chain(&told.details).flat_map(|text| every(text)));
    }
    let stray: Vec<String> = quoted_numbers(&worked(id, lang))
        .into_iter()
        .filter(|quoted| !shown.iter().any(|value| to_fixed(value.abs(), quoted.decimals) == to_fixed(quoted.value, quoted.decimals)))
        .map(|quoted| quoted.written)
        .collect();
    assert!(stray.is_empty(), "{id} ({}) quotes {stray:?}, which nothing shows", code(lang));
}

/// The article says these, word for word.
fn says(id: &str, lang: Lang, parts: &[&str]) {
    let text = worked(id, lang);
    for part in parts {
        assert!(text.contains(part), "{id} ({}) does not say {part:?}", code(lang));
    }
}

fn design(seed: u32) -> Worksheet {
    let factors = [("Pull angle", 155.0, 175.0), ("Band tension", 6.0, 10.0), ("Cup position", 22.0, 28.0)];
    let layout = Layout { replicates: 1, blocks: 1, center_points: 3, randomize: true, seed };
    let runs = factorial_runs(&TwoLevel::full(3), &layout).unwrap();
    let factors: Vec<_> =
        factors.iter().map(|(n, low, high)| ((*n).to_owned(), FactorLevels::Numeric { low: *low, high: *high })).collect();
    add_design_worksheet(
        &Worksheet { columns: vec![] },
        &runs,
        &factors,
        &DesignColumnNames { standard: "Std order", run: "Run order", center: "Center pt", blocks: "Blocks" },
    )
}

/// The engine's own answer to a gauge study's command, as the panel asks for it.
fn study(plan: &GagePlan, names: &[&str]) -> (StudyResult, Value, Gauge) {
    let gauge = Gauge::new(plan.seed, plan.instrument);
    let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
    let columns = match plan.study {
        Study::Crossed => crossed_columns(&gauge.crossed(plan), [&names[0], &names[1], &names[2], &names[3]]),
        Study::Masters => master_columns(&gauge.masters(), [&names[0], &names[1]]),
    };
    let worksheet = Worksheet { columns };
    let (command, settings) = StudyResult::settings(plan, &names).unwrap();
    let step = json::from_serde(&json!({ "command": command, "settings": settings }));
    let StepCheck::Analysis { id, settings: full, .. } = check_step(&step, &worksheet) else { panic!("{command}") };
    let natural = |a: &str, b: &str| statlab_data::collate::natural_compare(a, b);
    let run = analysis_run(&id, &worksheet, &json::to_serde(&full), example_regional(Lang::En), &natural).unwrap();
    let output: Value = serde_json::from_str(&statlab_engine::run(&run.command, &run.input.to_string()).unwrap()).unwrap();
    (StudyResult::read(plan, &output).unwrap(), result(command, settings, &worksheet), gauge)
}

#[test]
fn the_machining_line_article_is_the_run_it_tells() {
    // Process 51: 27 samples between the limits, and the 28th above them.
    let mut run = Run::new(line::Plan { seed: 51, level: Level::Medium, size: 5, every: 20 });
    for _ in 0..27 {
        assert!(run.act(Act::Sample));
    }
    let quiet = xbar_r(&run);
    assert_eq!(quiet["rows"][0]["panels"][0]["tests"][0]["points"], json!([]));
    run.act(Act::Sample);
    let signal = xbar_r(&run);
    assert_eq!(signal["rows"][0]["panels"][0]["tests"][0]["points"], json!([27]));
    let means: Vec<String> = run.samples.iter().map(|sample| to_fixed(sample.mean(), 4)).collect();
    assert_eq!(run.now, 560);
    run.act(Act::Stop);
    while run.act(Act::Sample) {}
    let truth = run.debrief();
    assert_eq!((truth.made, truth.bad, truth.bad_alone, truth.false_stops, truth.moves), (940, 1, 20, 0, 0));
    let [caught] = truth.causes.as_slice() else { panic!("{:?}", truth.causes) };
    assert_eq!((caught.cause.kind, caught.cause.start, caught.found, caught.parts, caught.bad), (CauseKind::Chip, 541, Some(560), 20, 1));

    // Process 3, corrected after every shaft measured: nothing happened, and the corrections did harm.
    let mut chased = Run::new(line::Plan { seed: 3, level: Level::Hard, size: 1, every: 10 });
    chased.act(Act::Correct(true));
    while chased.act(Act::Sample) {}
    let harm = chased.debrief();
    assert!(harm.causes.is_empty());
    assert_eq!((harm.bad, harm.bad_alone, harm.moves), (3, 0, 92));

    let sum = 2f64.sqrt();
    for (lang, more) in [(Lang::En, "1.40 times as much"), (Lang::Es, "1.40 veces más dispersos")] {
        let debriefs = [&line_debrief(&run, page(lang)), &line_debrief(&chased, page(lang))];
        let mut given = vec![19.975, 20.025, 125.0, 541.0, 560.0, sum];
        given.extend(means.iter().map(|mean| mean.parse::<f64>().unwrap()));
        quotes_only("simulator-machining-line", lang, &[&signal], &debriefs, &given);
        says("simulator-machining-line", lang, &[&format!("\"y\": [{}]", means.join(", ")), more, "20.0108", "541"]);
    }
}

#[test]
fn the_gauge_article_is_the_study_it_tells() {
    let plan =
        GagePlan { seed: 14, instrument: Instrument::Unknown, study: Study::Crossed, parts: 10, operators: 3, trials: 3, shuffled: true };
    let (found, crossed, gauge) = study(&plan, &["Pin", "Person", "Trial", "Reading"]);
    assert_eq!(gauge.instrument, Instrument::Poor);
    let masters = GagePlan { study: Study::Masters, ..plan };
    let (bias, linearity, _) = study(&masters, &["Master size", "Reading"]);
    for lang in [Lang::En, Lang::Es] {
        let debriefs = [&gauge_debrief(&gauge, &plan, Some(found), page(lang)), &gauge_debrief(&gauge, &masters, Some(bias), page(lang))];
        quotes_only("simulator-gage", lang, &[&crossed, &linearity], &debriefs, &[]);
        says("simulator-gage", lang, &["32.94", "p = 0.436", "p = 0.046", "Bruno", "0.0032 mil", "0.00419"]);
    }
}

#[test]
fn the_catapult_article_is_the_experiment_it_tells() {
    let mut worksheet = design(1);
    let columns = [Some(4), None, None, Some(5), Some(6), None];
    let runs = catapult::read_design(&worksheet, &columns, &MIDDLE, [&["Foam"], &["Rubber"]]).unwrap();
    let mut session = Session::new(3);
    let values = runs.iter().map(|(_, settings)| session.shoot(settings, Kind::Design).map(Cell::Number)).collect();
    worksheet.columns.push(Column { name: "Distance".to_owned(), kind: ColumnType::Numeric, values });
    let factors = json!(["Pull angle", "Band tension", "Cup position"]);
    let effects = result("stat.doe.factorial.analyze", json!({ "response": "Distance", "factors": factors, "order": 2 }), &worksheet);
    let goal =
        json!([{ "response": "Distance", "goal": "target", "lower": 230, "target": 240, "upper": 250, "weight": 1, "importance": 1 }]);
    let best =
        result("stat.regression.optimizer", json!({ "responses": goal, "continuous": factors, "model": "interactions" }), &worksheet);
    // The settings the optimizer gives, to a decimal, as the article shoots them.
    let aimed = Settings { pull: 159.5, tension: 9.2, cup: 27.3, ..MIDDLE };
    let shown = view_numbers(&serde_json::from_value(best.clone()).unwrap(), Lang::En);
    for value in [aimed.pull, aimed.tension, aimed.cup] {
        assert!(shown.iter().any(|x| to_fixed(*x, 1) == to_fixed(value, 1)), "the optimizer does not give {value}");
    }
    let shots: Vec<f64> = (0..5).map(|_| session.shoot(&aimed, Kind::Aimed).unwrap()).collect();
    assert_eq!(session.catapult.target, 240.0);
    let list = |and: &str| {
        let [first @ .., last] = shots.as_slice() else { panic!() };
        format!("{} {and} {last}", first.iter().map(f64::to_string).collect::<Vec<_>>().join(", "))
    };
    for (lang, and) in [(Lang::En, "and"), (Lang::Es, "y")] {
        // The settings of steps 2 and 6, and those the design holds.
        let mut given = vec![155.0, 175.0, 120.0, aimed.pull, aimed.tension, aimed.cup];
        given.extend(&shots);
        quotes_only("simulator-catapult", lang, &[&effects, &best], &[&catapult_debrief(&session, page(lang))], &given);
        says("simulator-catapult", lang, &[&list(and), "74.5", "65.5", "p = 0.336", "113"]);
    }
}
