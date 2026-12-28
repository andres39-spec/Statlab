//! The report cards' settings (P10): another command as a step, its defaults filled in, its columns
//! by name, and what is wrong said at its path.

use statlab_data::assistant::{AREAS, WITH_DIFFERENCE, area_of, commands_of};
use statlab_data::json::{Js, parse, stringify};
use statlab_data::menu_leaves::menu_leaf;
use statlab_data::recipe::{StepCheck, StepProblem, check_step};
use statlab_data::results::ANALYSIS_IDS;
use statlab_data::settings::{read_settings, shape_of, write_settings};
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};

fn worksheet() -> Worksheet {
    let column = |name: &str| Column { name: name.into(), kind: ColumnType::Numeric, values: vec![Some(Value::Number(1.0))] };
    Worksheet { columns: vec![column("Before"), column("After"), column("Fill")] }
}

fn js(text: &str) -> Js {
    parse(text).unwrap()
}

fn check(step: &str) -> StepCheck {
    check_step(&js(step), &worksheet())
}

#[test]
fn every_area_checks_working_commands_each_in_one_area() {
    let mut seen = Vec::new();
    for (area, commands) in AREAS {
        assert_eq!(menu_leaf(area), Some(None), "{area}");
        assert!(ANALYSIS_IDS.contains(area), "{area}");
        for command in *commands {
            assert_eq!(menu_leaf(command), Some(None), "{command}");
            assert!(shape_of(command).is_some(), "{command}");
            assert!(!seen.contains(command), "{command} is in two areas");
            assert_eq!(area_of(command), Some(*area));
            seen.push(*command);
        }
    }
    assert!(WITH_DIFFERENCE.iter().all(|command| matches!(area_of(command), Some("assistant.tests" | "assistant.doe"))));
    assert_eq!(commands_of("stat.basic.one-t"), None);
}

#[test]
fn a_step_takes_the_inner_commands_defaults_and_reads_its_columns_by_name() {
    let step = r#"{"command":"assistant.tests","settings":{"analysis":{"command":"stat.basic.paired-t","settings":{"first":"before","second":"After"}},"difference":0.5}}"#;
    let StepCheck::Analysis { id, settings, columns } = check(step) else { panic!("{:?}", check(step)) };
    assert_eq!(id, "assistant.tests");
    assert_eq!(columns, ["Before", "After"]);
    assert_eq!(
        stringify(&settings),
        r#"{"analysis":{"command":"stat.basic.paired-t","settings":{"first":0,"second":1,"summary":null,"hypothesized":0,"alternative":"not-equal","level":0.95}},"difference":0.5,"inOrder":false}"#
    );
    // Written with the columns by name and read back, the settings are the same.
    let (json, _) = write_settings(&id, &settings, &worksheet()).unwrap();
    assert!(stringify(&json).contains(r#""first":"Before""#));
    assert!(matches!(read_settings(&id, &json, &worksheet()), statlab_data::settings::Reading::Settings(read) if read == settings));
}

#[test]
fn what_is_wrong_is_said_where_it_is() {
    let problems = |step: &str| match check(step) {
        StepCheck::Bad { problems, .. } => problems,
        other => panic!("{other:?}"),
    };
    let setting = |problem: &StepProblem| match problem {
        StepProblem::Setting(problem) => format!("{} {}", problem.path, problem.kind.as_str()),
        other => format!("{other:?}"),
    };
    let first = |step: &str| setting(&problems(step)[0]);
    assert_eq!(first(r#"{"command":"assistant.tests","settings":{}}"#), "analysis missing");
    assert_eq!(first(r#"{"command":"assistant.tests","settings":{"analysis":{}}}"#), "analysis.command missing");
    let other = r#"{"command":"assistant.tests","settings":{"analysis":{"command":"stat.regression.fit"}}}"#;
    assert_eq!(first(other), "analysis.command expected");
    let inner = r#"{"command":"assistant.tests","settings":{"analysis":{"command":"stat.basic.one-t","settings":{"columns":["Fill"],"hypothesized":"ten"}}}}"#;
    assert_eq!(first(inner), "analysis.settings.hypothesized expected");
    let extra = r#"{"command":"assistant.tests","settings":{"analysis":{"command":"stat.basic.one-t","settings":{"columns":["Fill"],"hypothesized":1},"note":1}}}"#;
    assert_eq!(first(extra), "analysis.note unknown");
    let column = r#"{"command":"assistant.tests","settings":{"analysis":{"command":"stat.basic.one-t","settings":{"columns":["Nope"],"hypothesized":1}}}}"#;
    assert_eq!(problems(column), [StepProblem::Columns(vec!["Nope".into()])]);
    // The inner command's own rules, and a difference where no power is worked out.
    let rules = r#"{"command":"assistant.capability","settings":{"analysis":{"command":"stat.quality.capability.normal","settings":{"columns":["Fill"],"subgroup":{"kind":"number","value":1},"lsl":5,"usl":4}}}}"#;
    assert_eq!(problems(rules), [StepProblem::Rules]);
    let difference = r#"{"command":"assistant.tests","settings":{"analysis":{"command":"stat.basic.one-variance","settings":{"columns":["Fill"],"hypothesized":1}},"difference":1}}"#;
    assert_eq!(problems(difference), [StepProblem::Rules]);
}
