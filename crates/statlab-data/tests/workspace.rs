//! The project workspace (P4): roadmaps, the tool library's definitions, reading damaged files and
//! the project file's version 3.

use std::collections::HashSet;

use statlab_data::files::project::{ProjectContent, parse_project, project_to_json};
use statlab_data::json::{self, Js};
use statlab_data::menu_leaves::MENU_LEAVES;
use statlab_data::worksheet::Worksheet;
use statlab_data::workspace::{
    FieldKind, Section, Words, add_tool, entry_phase, is_id, link_entry, new_workspace, next_tool_id, read_workspace, remove_tool, roadmap,
    roadmaps, tool, tools, update_phase, update_tool, with_field, workspace_tools,
};

fn js(text: &str) -> Js {
    json::parse(text).unwrap()
}

fn words_ok(words: Words) -> bool {
    !words.en.trim().is_empty() && !words.es.trim().is_empty()
}

#[test]
fn every_roadmap_has_phases_with_tollgates_in_both_languages() {
    let mut ids = HashSet::new();
    for map in roadmaps() {
        assert!(ids.insert(map.id), "{} twice", map.id);
        assert!(is_id(map.id));
        assert!(words_ok(map.name) && words_ok(map.purpose), "{}", map.id);
        assert!(!map.phases.is_empty(), "{}", map.id);
        let mut phases = HashSet::new();
        for phase in map.phases {
            assert!(phases.insert(phase.id), "{}: {} twice", map.id, phase.id);
            assert!(is_id(phase.id));
            assert!(words_ok(phase.name) && words_ok(phase.tollgate), "{}/{}", map.id, phase.id);
            assert!(!phase.checklist.is_empty(), "{}/{} has no checklist", map.id, phase.id);
            assert!(phase.checklist.iter().all(|item| words_ok(*item)));
            for id in phase.analyses {
                assert!(MENU_LEAVES.iter().any(|(leaf, _)| leaf == id), "{}/{}: {id} is not a menu command", map.id, phase.id);
            }
        }
    }
    for id in ["dmaic", "dmadv", "cdov", "dominant-cause", "8d", "a3", "pdca", "kaizen", "qfd", "just-do-it"] {
        assert!(roadmap(id).is_some(), "{id}");
    }
    assert_eq!(
        roadmap("dmaic").unwrap().phases.iter().map(|phase| phase.id).collect::<Vec<_>>(),
        ["define", "measure", "analyze", "improve", "control"]
    );
    assert_eq!(roadmap("8d").unwrap().phases.len(), 9);
}

#[test]
fn every_tool_is_well_formed() {
    let mut kinds = HashSet::new();
    for def in tools() {
        assert!(kinds.insert(def.kind), "{} twice", def.kind);
        assert!(is_id(def.kind));
        assert!(words_ok(def.name) && words_ok(def.purpose), "{}", def.kind);
        assert!(!def.sections.is_empty(), "{}", def.kind);
        let mut keys = HashSet::new();
        for section in def.sections {
            match section {
                Section::Fields { heading, fields } => {
                    assert!(heading.is_none_or(words_ok));
                    for field in *fields {
                        assert!(keys.insert(field.key), "{}: {} twice", def.kind, field.key);
                        assert!(words_ok(field.label) && field.hint.is_none_or(words_ok), "{}.{}", def.kind, field.key);
                        if let FieldKind::Choice(options) = field.kind {
                            assert!(options.len() >= 2 && options.iter().all(|(id, words)| !id.is_empty() && words_ok(*words)));
                        }
                    }
                }
                Section::Table(table) => {
                    assert!(keys.insert(table.key), "{}: {} twice", def.kind, table.key);
                    assert!(words_ok(table.label) && !table.columns.is_empty(), "{}.{}", def.kind, table.key);
                    let mut columns = HashSet::new();
                    for column in table.columns {
                        assert!(columns.insert(column.key), "{}.{}: {} twice", def.kind, table.key, column.key);
                        assert!(words_ok(column.label));
                        if let FieldKind::Choice(options) = column.kind {
                            assert!(options.len() >= 2 && options.iter().all(|(id, words)| !id.is_empty() && words_ok(*words)));
                        }
                    }
                    assert!(table.totals.iter().all(|(label, _)| words_ok(*label)));
                }
            }
        }
    }
}

#[test]
fn a_new_workspace_starts_at_the_first_phase_with_nothing_in_it() {
    for map in roadmaps() {
        let workspace = new_workspace(map.id).unwrap();
        assert_eq!(read_workspace(Some(&workspace)), workspace, "{} reads back as written", map.id);
        assert_eq!(json::text(workspace.get("current")), Some(map.phases[0].id));
        assert!(workspace_tools(&workspace).is_empty());
    }
    assert!(new_workspace("six-hats").is_none());
}

#[test]
fn a_damaged_workspace_keeps_what_it_can() {
    assert_eq!(read_workspace(None), Js::Null);
    assert_eq!(read_workspace(Some(&js("[]"))), Js::Null);
    assert_eq!(read_workspace(Some(&js(r#"{"roadmap":"nope"}"#))), Js::Null);
    let read = read_workspace(Some(&js(r#"{"roadmap":"dmaic","current":"elsewhere",
            "phases":[{"id":"measure","status":"passed","checks":[true,"yes",true],"notes":7,"signedBy":"Ana","signedAt":"2026-12-20"},{"id":"ghost"}],
            "tools":[
              {"id":"t1","kind":"charter","phase":"define","title":"Charter","data":{"problem":"Scrap at 4%","baseline":"4","goal":1,"stray":1,"team":[{"name":"Ana","x":1},5]}},
              {"id":"t1","kind":"sipoc","phase":"define","title":"Twice"},
              {"id":"t2","kind":"time-machine","phase":"define"},
              {"id":"bad id","kind":"sipoc","phase":"define"},
              {"id":"t3","kind":"sipoc","phase":"nowhere"}
            ],
            "links":[{"entry":"e-1","phase":"analyze"},{"entry":"e-2","phase":"nowhere"},{"entry":"","phase":"define"}]}"#)));
    assert_eq!(json::text(read.get("current")), Some("define"));
    let phases = json::array(read.get("phases")).unwrap();
    assert_eq!(phases.len(), 5);
    assert_eq!(json::text(phases[1].get("status")), Some("passed"));
    assert_eq!(phases[1].get("checks"), Some(&js("[true,false,true,false,false]")));
    assert_eq!(json::text(phases[1].get("notes")), Some(""));
    assert_eq!(json::text(phases[1].get("signedBy")), Some("Ana"));
    assert_eq!(json::text(phases[0].get("status")), Some("open"));
    let tools = workspace_tools(&read);
    assert_eq!(tools.len(), 1);
    let data = tools[0].get("data").unwrap();
    assert_eq!(json::text(data.get("problem")), Some("Scrap at 4%"));
    assert_eq!(data.get("baseline"), Some(&Js::Null), "a number written as text is not a number");
    assert_eq!(data.get("goal"), Some(&Js::Number(1.0)));
    assert_eq!(data.get("stray"), None);
    assert_eq!(data.get("team"), Some(&js(r#"[{"name":"Ana","role":"","area":""},{"name":"","role":"","area":""}]"#)));
    assert_eq!(read.get("links"), Some(&js(r#"[{"entry":"e-1","phase":"analyze"}]"#)));
    assert_eq!(read_workspace(Some(&read)), read, "reading is idempotent");
}

#[test]
fn tools_are_added_edited_and_removed() {
    let workspace = new_workspace("dmaic").unwrap();
    assert_eq!(next_tool_id(&workspace), "t1");
    let (workspace, id) = add_tool(&workspace, "charter", "define", "", "2026-12-23T10:00:00.000Z").unwrap();
    assert_eq!(id, "t1");
    let charter = &workspace_tools(&workspace)[0];
    assert_eq!(json::text(charter.get("title")), Some("Project charter"));
    assert_eq!(json::array(charter.get("data").unwrap().get("team")).unwrap().len(), 3, "a new charter starts with three team rows");
    assert!(add_tool(&workspace, "charter", "nowhere", "", "").is_none());
    assert!(add_tool(&workspace, "nope", "define", "", "").is_none());
    let (workspace, second) = add_tool(&workspace, "sipoc", "define", "Line 3 SIPOC", "").unwrap();
    assert_eq!(second, "t2");
    let workspace = update_tool(&workspace, "t1", |tool| with_field(tool, "title", Js::String("Charter v2".into())));
    assert_eq!(json::text(workspace_tools(&workspace)[0].get("title")), Some("Charter v2"));
    let workspace = remove_tool(&workspace, "t1");
    assert_eq!(workspace_tools(&workspace).len(), 1);
    assert_eq!(next_tool_id(&workspace), "t1", "a removed tool's id is free again");
    assert!(tool("charter").is_some() && tool("sipoc").is_some());
}

#[test]
fn output_entries_attach_to_one_phase() {
    let workspace = new_workspace("dmaic").unwrap();
    let workspace = link_entry(&workspace, "e-1", Some("measure"));
    let workspace = link_entry(&workspace, "e-1", Some("analyze"));
    assert_eq!(entry_phase(&workspace, "e-1"), Some("analyze"));
    let workspace = link_entry(&workspace, "e-1", None);
    assert_eq!(entry_phase(&workspace, "e-1"), None);
    let workspace = update_phase(&workspace, "define", |phase| with_field(phase, "status", Js::String("passed".into())));
    assert_eq!(json::text(json::array(workspace.get("phases")).unwrap()[0].get("status")), Some("passed"));
}

fn content(workspace: Js) -> ProjectContent {
    ProjectContent {
        worksheet: Worksheet::default(),
        info: js(r#"{"title":"Scrap on line 3","description":""}"#),
        output: js("[]"),
        report: js(r#"{"toggled":[],"paper":"auto"}"#),
        workspace,
    }
}

#[test]
fn a_project_with_a_workspace_is_version_3_and_one_without_stays_version_2() {
    let text = project_to_json(&content(Js::Null), 0.0, "", "test").unwrap();
    assert!(text.contains(r#""version":2"#) && !text.contains("workspace"), "{text}");
    assert_eq!(parse_project(&text).ok().unwrap().content.workspace, Js::Null);
    let (workspace, _) = add_tool(&new_workspace("8d").unwrap(), "charter", "d1", "Team charter", "").unwrap();
    let workspace = link_entry(&workspace, "e-1", Some("d4"));
    let text = project_to_json(&content(workspace.clone()), 0.0, "", "test").unwrap();
    assert!(text.contains(r#""version":3"#), "{text}");
    assert_eq!(parse_project(&text).ok().unwrap().content.workspace, workspace);
    let newer = text.replace(r#""version":3"#, r#""version":4"#);
    assert!(parse_project(&newer).is_err());
}

#[test]
fn the_define_and_improve_tools_keep_their_contracts() {
    use statlab_data::workspace::Family;
    let kinds = [
        ("charter", "project-charter"),
        ("sipoc", "sipoc-diagram"),
        ("voc", "voice-of-the-customer"),
        ("ctq-tree", "ctq-tree"),
        ("stakeholders", "stakeholder-analysis"),
        ("raci", "raci-chart"),
        ("benefits", "financial-benefits"),
        ("plan", "project-plan-gantt"),
        ("action-plan", "action-plan"),
    ];
    for (kind, learn) in kinds {
        let def = tool(kind).unwrap_or_else(|| panic!("{kind}"));
        assert_eq!((def.family, def.learn), (Family::Define, learn), "{kind}");
    }
    for (kind, learn) in [
        ("containment", "containment-actions"),
        ("pilot-plan", "pilot-plan"),
        ("handoff", "project-handoff"),
        ("lessons", "lessons-learned"),
    ] {
        let def = tool(kind).unwrap_or_else(|| panic!("{kind}"));
        assert_eq!((def.family, def.learn), (Family::Improve, learn), "{kind}");
    }
    // The columns other tools and the Gantt drawing read.
    let columns = |kind: &str, key: &str| -> Vec<(&'static str, bool)> {
        let def = tool(kind).unwrap();
        def.sections
            .iter()
            .find_map(|section| match section {
                Section::Table(table) if table.key == key => Some(table.columns),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{kind}.{key}"))
            .iter()
            .map(|column| (column.key, matches!(column.kind, FieldKind::Date)))
            .collect()
    };
    let plan = columns("plan", "tasks");
    for (key, date) in [("task", false), ("phase", false), ("owner", false), ("start", true), ("end", true), ("done", false)] {
        assert!(plan.contains(&(key, date)), "plan.tasks.{key}");
    }
    let actions = columns("action-plan", "actions");
    for (key, date) in [("action", false), ("owner", false), ("due", true), ("status", false), ("notes", false)] {
        assert!(actions.contains(&(key, date)), "action-plan.actions.{key}");
    }
    // Each can be added to a DMAIC project, and its data read back as written.
    let mut workspace = new_workspace("dmaic").unwrap();
    for kind in
        ["voc", "ctq-tree", "stakeholders", "raci", "benefits", "plan", "action-plan", "containment", "pilot-plan", "handoff", "lessons"]
    {
        workspace = add_tool(&workspace, kind, "define", "", "").unwrap().0;
    }
    assert_eq!(read_workspace(Some(&workspace)), workspace);
}

#[test]
fn decisions_tools_read_back_and_feed_each_other() {
    use statlab_data::workspace::computed;
    let workspace = new_workspace("dmaic").unwrap();
    let (workspace, pugh) = add_tool(&workspace, "pugh", "improve", "", "").unwrap();
    let workspace = update_tool(&workspace, &pugh, |item| {
        with_field(
            item,
            "data",
            js(
                r#"{"datum":"Bolted","concept1":"Clamp","concept2":"Magnet","criteria":[{"criterion":"Cost","weight":2,"c1":"1","c2":"maybe"}]}"#,
            ),
        )
    });
    let read = read_workspace(Some(&workspace));
    let data = workspace_tools(&read)[0].get("data").unwrap();
    let criteria = json::array(data.get("criteria")).unwrap();
    assert_eq!(json::text(criteria[0].get("c1")), Some("1"));
    assert_eq!(json::text(criteria[0].get("c2")), Some(""), "a score that is not +, S or − is dropped");
    // The desirability matrix takes the Pugh concepts as its solutions.
    let (workspace, _) = add_tool(&read, "desirability", "improve", "", "").unwrap();
    let data = workspace_tools(&workspace)[1].get("data").unwrap();
    let solutions = json::array(data.get("solutions")).unwrap();
    assert_eq!(solutions.iter().map(|row| json::text(row.get("solution")).unwrap()).collect::<Vec<_>>(), ["Clamp", "Magnet"]);
    // Its computed desirability: impact 5 → 1 and cost 3 → 0.5 (lower is better), weights 1 and 1:
    // 100·(1 + 0.5)/2 = 75.
    let def = tool("desirability").unwrap();
    let column = def
        .sections
        .iter()
        .find_map(|section| match section {
            Section::Table(table) => table.columns.iter().find(|column| column.key == "desirability"),
            _ => None,
        })
        .unwrap();
    let scored = js(r#"{"impact":5,"cost":3}"#);
    assert_eq!(computed(&column.kind, &scored, data), Some(75.0));
}

#[test]
fn lean_tools_start_from_the_lean_tools_before_them() {
    use statlab_data::workspace::{computed, num, rows, txt};
    let workspace = new_workspace("kaizen").unwrap();
    let phase = roadmap("kaizen").unwrap().phases[1].id;
    let set_data = |workspace: &Js, id: &str, data: &str| update_tool(workspace, id, |tool| with_field(tool, "data", js(data)));
    let (workspace, balance) = add_tool(&workspace, "line-balancing", phase, "", "").unwrap();
    // Takt time = 25200 s / 420 = 60 s.
    let workspace =
        set_data(&workspace, &balance, r#"{"unit":"s","available":25200,"demand":420,"elements":[{"station":"S1","time":50}]}"#);
    let (workspace, sheet) = add_tool(&workspace, "standard-work", phase, "", "").unwrap();
    let sheet_data =
        workspace_tools(&workspace).iter().find(|tool| json::text(tool.get("id")) == Some(sheet.as_str())).unwrap().get("data").unwrap();
    assert_eq!((num(sheet_data, "takt"), txt(sheet_data, "unit")), (Some(60.0), "s"), "standard work takes the balance's takt time");
    let workspace = set_data(
        &workspace,
        &sheet,
        r#"{"job":"Fit cover","unit":"s","takt":60,"steps":[{"step":"Pick","time":12},{"step":"Fit","time":30}]}"#,
    );
    let (workspace, chart) = add_tool(&workspace, "work-combination", phase, "", "").unwrap();
    let chart =
        workspace_tools(&workspace).iter().find(|tool| json::text(tool.get("id")) == Some(chart.as_str())).unwrap().get("data").unwrap();
    assert_eq!(txt(chart, "job"), "Fit cover");
    let steps = rows(chart, "steps");
    assert_eq!(steps.len(), 2);
    assert_eq!((txt(&steps[1], "step"), num(&steps[1], "manual"), steps[1].get("walk")), ("Fit", Some(30.0), Some(&Js::Null)));
    // Its cycle: no walking or machine time typed yet, so the loop 12 + 30 = 42 s.
    let def = tool("work-combination").unwrap();
    let cycle = def
        .sections
        .iter()
        .find_map(|section| match section {
            Section::Fields { fields, .. } => fields.iter().find(|field| field.key == "cycle"),
            Section::Table(_) => None,
        })
        .unwrap();
    assert_eq!(computed(&cycle.kind, chart, chart), Some(42.0));
    // A second 5S audit takes the first one's scores as an earlier round: sort (4 + 2) / 8 = 75%.
    let (workspace, first) = add_tool(&workspace, "five-s", phase, "", "").unwrap();
    let workspace = set_data(&workspace, &first, r#"{"area":"Cell 4","date":"2026-12-01","sort1":4,"sort2":2}"#);
    let (workspace, _) = add_tool(&workspace, "five-s", phase, "", "").unwrap();
    let second = workspace_tools(&workspace).last().unwrap().get("data").unwrap();
    let rounds = rows(second, "rounds");
    assert_eq!(rounds.len(), 1);
    assert_eq!((txt(&rounds[0], "date"), num(&rounds[0], "sort"), num(&rounds[0], "order")), ("2026-12-01", Some(75.0), None));
    let read = read_workspace(Some(&workspace));
    assert_eq!(workspace_tools(&read)[4], workspace_tools(&workspace)[4], "a seeded audit reads back as written");
    assert_eq!(read_workspace(Some(&read)), read, "reading the lean tools is idempotent");
}

#[test]
fn every_lean_tool_is_in_the_library_with_its_learn_article() {
    for (kind, learn) in [
        ("line-balancing", "line-balancing"),
        ("smed", "smed-quick-changeover"),
        ("kanban", "kanban-sizing"),
        ("five-s", "five-s-audit"),
        ("standard-work", "standard-work"),
        ("work-combination", "standard-work-combination-chart"),
    ] {
        let def = tool(kind).unwrap_or_else(|| panic!("{kind}"));
        assert_eq!(def.family, statlab_data::workspace::Family::Lean, "{kind}");
        assert_eq!(def.learn, learn, "{kind}");
        assert!(MENU_LEAVES.iter().any(|(leaf, _)| *leaf == format!("project.lean.{kind}")), "{kind} has its menu entry");
    }
}

#[test]
fn a_ce_matrix_added_after_a_fishbone_takes_its_causes() {
    let (workspace, fishbone) = add_tool(&new_workspace("dmaic").unwrap(), "fishbone", "analyze", "", "").unwrap();
    let workspace = update_tool(&workspace, &fishbone, |item| {
        with_field(
            item,
            "data",
            js(r#"{"effect":"Cracked housings","causes":[
                {"category":"Machines","cause":"Worn die","notes":""},{"category":"Materials","cause":"Wet resin","notes":""},
                {"category":"Machines","cause":"","notes":""}]}"#),
        )
    });
    let (workspace, matrix) = add_tool(&workspace, "ce-matrix", "analyze", "", "").unwrap();
    let data =
        workspace_tools(&workspace).iter().find(|item| json::text(item.get("id")) == Some(matrix.as_str())).unwrap().get("data").unwrap();
    let inputs: Vec<(&str, &str)> = json::array(data.get("inputs"))
        .unwrap()
        .iter()
        .map(|item| (json::text(item.get("step")).unwrap(), json::text(item.get("input")).unwrap()))
        .collect();
    assert_eq!(inputs, [("Machines", "Worn die"), ("Materials", "Wet resin")]);
    assert_eq!(json::array(data.get("inputs")).unwrap()[0].get("s1"), Some(&Js::Null), "the scores start blank");
    assert_eq!(json::array(data.get("outputs")).unwrap().len(), 3);
}

#[test]
fn the_maps_and_ideas_tools_are_in_the_library() {
    for kind in ["process-map", "vsm", "data-collection", "fishbone", "mind-map", "ct-tree", "five-whys", "ce-matrix"] {
        let def = tool(kind).unwrap_or_else(|| panic!("{kind}"));
        assert!(!def.learn.is_empty(), "{kind} names its Learn article");
    }
}
