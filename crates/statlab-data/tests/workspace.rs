//! The project workspace (P4): roadmaps, the tool library's definitions, reading damaged files and
//! the project file's version 3.

use std::collections::HashSet;

use statlab_data::files::project::{ProjectContent, parse_project, project_to_json};
use statlab_data::json::{self, Js};
use statlab_data::menu_leaves::MENU_LEAVES;
use statlab_data::worksheet::Worksheet;
use statlab_data::workspace::{
    FieldKind, Section, Words, add_tool, entry_phase, is_id, link_entry, new_workspace, next_tool_id, read_workspace, remove_tool,
    restore_tool, restore_tool_at, roadmap, roadmaps, tool, tools, update_phase, update_tool, with_field, workspace_tools,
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
fn what_a_workspace_could_not_read_is_counted_and_long_text_is_cut() {
    use statlab_data::workspace::{WorkspaceLoss, read_workspace_counted};
    assert_eq!(read_workspace_counted(None).1, WorkspaceLoss::default());
    assert_eq!(read_workspace_counted(Some(&Js::Null)).1, WorkspaceLoss::default());
    // A roadmap from a newer StatLab: the whole workspace, with its two tools.
    let newer = js(r#"{"roadmap":"six-hats","tools":[{"id":"t1"},{"id":"t2"}]}"#);
    assert_eq!(read_workspace_counted(Some(&newer)), (Js::Null, WorkspaceLoss { lost: true, tools: 2 }));
    assert_eq!(read_workspace_counted(Some(&js("[]"))).1, WorkspaceLoss { lost: true, tools: 0 });
    // A tool of a kind this StatLab does not know, a repeat and one in no phase: three left out.
    let some = js(r#"{"roadmap":"dmaic","tools":[
        {"id":"t1","kind":"charter","phase":"define"},{"id":"t2","kind":"time-machine","phase":"define"},
        {"id":"t1","kind":"sipoc","phase":"define"},{"id":"t3","kind":"sipoc","phase":"nowhere"}]}"#);
    let (read, loss) = read_workspace_counted(Some(&some));
    assert_eq!((workspace_tools(&read).len(), loss), (1, WorkspaceLoss { lost: false, tools: 3 }));
    // The project file says so beside the Output entries it left out.
    let text = project_to_json(&content(some.clone()), 0.0, "", "test").unwrap();
    let opened = parse_project(&text).expect("a project");
    assert_eq!(opened.workspace_loss, WorkspaceLoss { lost: false, tools: 3 });
    // A text past its limit is cut to it, not dropped: a title of 600 characters keeps its first
    // 500, and a cut never splits a character written with two UTF-16 units.
    let long_title = format!("{}{}", "a".repeat(499), "😀".repeat(50));
    let item = format!(
        r#"{{"roadmap":"dmaic","phases":[{{"id":"define","signedBy":"{}"}}],"tools":[{{"id":"t1","kind":"charter","phase":"define","title":"{long_title}","data":{{"problem":"{}"}}}}]}}"#,
        "B".repeat(250),
        "x".repeat(100_010)
    );
    let read = read_workspace(Some(&js(&item)));
    let tool = &workspace_tools(&read)[0];
    assert_eq!(json::text(tool.get("title")), Some("a".repeat(499).as_str()), "the emoji would pass 500 units");
    assert_eq!(json::text(tool.get("data").unwrap().get("problem")).map(str::len), Some(100_000));
    let phase = &json::array(read.get("phases")).unwrap()[0];
    assert_eq!(json::text(phase.get("signedBy")).map(str::len), Some(200));
}

#[test]
fn the_newest_links_are_kept() {
    // 5,003 links to 5,002 entries, e-4000 linked twice (the later link wins): the newest 5,000
    // entries are kept, in their order, so e-0 and e-1 go.
    let mut links: Vec<String> = (0..5002).map(|i| format!(r#"{{"entry":"e-{i}","phase":"define"}}"#)).collect();
    links.push(r#"{"entry":"e-4000","phase":"measure"}"#.into());
    let read = read_workspace(Some(&js(&format!(r#"{{"roadmap":"dmaic","links":[{}]}}"#, links.join(",")))));
    let kept = json::array(read.get("links")).unwrap();
    assert_eq!(kept.len(), 5000);
    assert_eq!(json::text(kept[0].get("entry")), Some("e-2"));
    assert_eq!(json::text(kept[4999].get("entry")), Some("e-4000"));
    assert_eq!(json::text(kept[4999].get("phase")), Some("measure"));
    assert_eq!(entry_phase(&read, "e-4000"), Some("measure"));
    assert_eq!((entry_phase(&read, "e-0"), entry_phase(&read, "e-1")), (None, None), "the oldest links go");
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
    assert_eq!(next_tool_id(&workspace), "t3", "a removed tool's id is not given again while a later one is there");
    assert!(tool("charter").is_some() && tool("sipoc").is_some());
}

#[test]
fn undo_puts_a_removed_tool_back_under_an_id_no_other_tool_has() {
    let workspace = new_workspace("dmaic").unwrap();
    let (workspace, _) = add_tool(&workspace, "charter", "define", "Charter", "").unwrap();
    let (workspace, _) = add_tool(&workspace, "sipoc", "define", "SIPOC", "").unwrap();
    let removed = workspace_tools(&workspace)[1].clone();
    let without = remove_tool(&workspace, "t2");
    // Back in the same workspace, the tool keeps its id.
    let (back, id) = restore_tool(&without, &removed);
    assert_eq!(id, "t2");
    assert_eq!(back, workspace);
    // Once another tool has taken t2, the restored one gets a fresh id, so no two tools share one.
    let (taken, new_id) = add_tool(&without, "fishbone", "analyze", "", "").unwrap();
    assert_eq!(new_id, "t2");
    let (back, id) = restore_tool(&taken, &removed);
    assert_eq!(id, "t3");
    let ids: Vec<_> = workspace_tools(&back).iter().map(|tool| json::text(tool.get("id")).unwrap()).collect();
    assert_eq!(ids, ["t1", "t2", "t3"]);
    assert_eq!(json::text(workspace_tools(&back)[2].get("kind")), Some("sipoc"));
    // Editing t2 now changes only the fishbone.
    let edited = update_tool(&back, "t2", |tool| with_field(tool, "title", Js::String("Causes".into())));
    assert_eq!(json::text(workspace_tools(&edited)[2].get("title")), Some("SIPOC"));
    // At a place, and refused for a tool this roadmap cannot hold.
    let (first, _) = restore_tool_at(&taken, &removed, 0);
    assert_eq!(json::text(workspace_tools(&first)[0].get("kind")), Some("sipoc"));
    let (same, id) = restore_tool(&taken, &js(r#"{"id":"t9","kind":"sipoc","phase":"d4"}"#));
    assert_eq!((same, id.as_str()), (taken.clone(), ""));
    let (_, id) = restore_tool(&taken, &js(r#"{"id":"bad id","kind":"sipoc","phase":"define"}"#));
    assert_eq!(id, "t3");
    // A damaged workspace with two tools of one id: an edit changes only the first.
    let twice = with_field(&taken, "tools", Js::Array(vec![removed.clone(), removed.clone()]));
    let edited = update_tool(&twice, "t2", |tool| with_field(tool, "title", Js::String("Once".into())));
    assert_eq!(json::text(workspace_tools(&edited)[1].get("title")), Some("SIPOC"));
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
        plant_floor: Js::Null,
    }
}

#[test]
fn a_project_with_a_workspace_is_version_3_and_one_without_stays_version_2() {
    let text = project_to_json(&content(Js::Null), 0.0, "", "test").unwrap();
    assert!(text.contains(r#""version":2"#) && !text.contains("workspace"), "{text}");
    assert_eq!(parse_project(&text).ok().unwrap().content.workspace, Js::Null);
    let (workspace, _) = add_tool(&new_workspace("8d").unwrap(), "charter", "d1", "Team charter", "").unwrap();
    let workspace = link_entry(&workspace, "e-1", Some("d4"));
    let mut with_note = content(workspace.clone());
    with_note.output = js(r#"[{"id":"e-1","createdAt":"2026-12-02T10:00:00Z","kind":"note","text":"x"}]"#);
    let text = project_to_json(&with_note, 0.0, "", "test").unwrap();
    assert!(text.contains(r#""version":3"#), "{text}");
    let opened = parse_project(&text).ok().unwrap();
    assert_eq!(opened.content.workspace, workspace);
    assert!(!opened.workspace_loss.any());
    // Without the entry in the output, its link goes when the project is read.
    let text = project_to_json(&content(workspace.clone()), 0.0, "", "test").unwrap();
    assert_eq!(parse_project(&text).ok().unwrap().content.workspace.get("links"), Some(&js("[]")));
    let newer = text.replace(r#""version":3"#, r#""version":5"#);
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
    assert_eq!(inputs, [("", "Worn die (Machines)"), ("", "Wet resin (Materials)")], "a category is not a process step");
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

/// A DMAIC workspace with a fishbone and the cause-and-effect matrix it fed, its process steps
/// filled in by the team.
fn fishbone_fed_workspace() -> Js {
    let tools = js(r#"[
        {"id":"t1","kind":"fishbone","phase":"analyze","title":"Short shots","data":{"effect":"Short shots on cap 12",
          "causes":[{"category":"machine","cause":"Barrel temperature"},{"category":"machine","cause":"Injection pressure"},
                    {"category":"material","cause":"Resin moisture"},{"category":"method","cause":"Cycle time"}]}},
        {"id":"t2","kind":"ce-matrix","phase":"analyze","title":"C&E","data":{
          "outputs":[{"output":"Fill","weight":10},{"output":"Flash","weight":6},{"output":"Cycle cost","weight":2}],
          "inputs":[{"step":"machine","input":"Barrel temperature","s1":9,"s2":3,"s3":1},
                    {"step":"machine","input":"Injection pressure","s1":9,"s2":9,"s3":0},
                    {"step":"material","input":"Resin moisture","s1":3,"s2":1,"s3":0},
                    {"step":"method","input":"Cycle time","s1":1,"s2":0,"s3":9}]}}
    ]"#);
    with_field(&new_workspace("dmaic").unwrap(), "tools", tools)
}

#[test]
fn a_pfmea_seeded_from_the_matrix_feeds_the_control_plan() {
    // The matrix's totals: Barrel temperature 10·9 + 6·3 + 2·1 = 110, Injection pressure 90 + 54 + 0 =
    // 144, Resin moisture 30 + 6 = 36, Cycle time 10 + 0 + 18 = 28; mean (110 + 144 + 36 + 28)/4 =
    // 79.5, so the PFMEA starts with Injection pressure (144) and Barrel temperature (110).
    let (workspace, id) = add_tool(&fishbone_fed_workspace(), "pfmea", "analyze", "", "").unwrap();
    let pfmea = workspace_tools(&workspace).iter().find(|tool| json::text(tool.get("id")) == Some(id.as_str())).unwrap();
    let rows = json::array(pfmea.get("data").unwrap().get("rows")).unwrap();
    let causes: Vec<_> = rows.iter().map(|row| (json::text(row.get("step")).unwrap(), json::text(row.get("cause")).unwrap())).collect();
    assert_eq!(causes, [("machine", "Injection pressure"), ("machine", "Barrel temperature")]);
    assert_eq!(rows[0].get("severity"), Some(&Js::Null), "the ratings start blank");
    // The team fills in the first row's controls and the process; a new control plan takes both rows.
    let filled = js(r#"{"process":"Cap 12 molding","rows":[
        {"step":"Molding","mode":"Short shot","cause":"Injection pressure","prevention":"Pressure alarm","detectionControl":"Weight check"},
        {"step":"Molding","mode":"Short shot","cause":"Barrel temperature"}]}"#);
    let def = tool("pfmea").unwrap();
    let workspace = update_tool(&workspace, &id, |tool| with_field(tool, "data", statlab_data::workspace::read_data(def, Some(&filled))));
    let (workspace, plan_id) = add_tool(&workspace, "control-plan", "control", "", "").unwrap();
    let plan = workspace_tools(&workspace).iter().find(|tool| json::text(tool.get("id")) == Some(plan_id.as_str())).unwrap();
    let data = plan.get("data").unwrap();
    assert_eq!(json::text(data.get("part")), Some("Cap 12 molding"));
    assert_eq!(json::text(data.get("stage")), Some(""));
    let rows = json::array(data.get("rows")).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(json::text(rows[0].get("characteristic")), Some("Injection pressure"));
    assert_eq!(json::text(rows[0].get("controlMethod")), Some("Pressure alarm; Weight check"));
    assert_eq!(json::text(rows[1].get("controlMethod")), Some(""));
    assert_eq!(json::text(rows[1].get("reaction")), Some(""), "every column of the plan is there");
}

#[test]
fn the_risk_tools_compute_and_read_back() {
    use statlab_data::workspace::computed;
    let def = tool("pfmea").unwrap();
    let Section::Table(table) = def.sections[1] else { panic!("the PFMEA's second section is its table") };
    // S 7, O 6, D 3: RPN 126, high (S ≥ 7 with O ≥ 6); after O 2: 7·2·3 = 42, low.
    let data = statlab_data::workspace::read_data(
        def,
        Some(&js(r#"{"rows":[{"severity":7,"occurrence":6,"detection":3,"occurrenceAfter":2,"rpn":999}]}"#)),
    );
    let row = &json::array(data.get("rows")).unwrap()[0];
    assert_eq!(row.get("rpn"), None, "a computed value is never stored");
    let value = |key: &str| computed(&table.columns.iter().find(|c| c.key == key).unwrap().kind, row, &data);
    assert_eq!((value("rpn"), value("priority")), (Some(126.0), Some(3.0)));
    assert_eq!((value("rpnAfter"), value("priorityAfter")), (Some(42.0), Some(1.0)));
    assert_eq!(table.totals.len(), 4);
    for kind in ["dfmea", "pfmea", "control-plan", "monte-carlo"] {
        assert!(tool(kind).is_some(), "{kind}");
    }
    // A new simulation starts with 10,000 runs from seed 1 and three normal inputs to fill in.
    let (workspace, _) = add_tool(&new_workspace("dmadv").unwrap(), "monte-carlo", "design", "", "").unwrap();
    let data = workspace_tools(&workspace)[0].get("data").unwrap();
    assert_eq!((data.get("runs"), data.get("seed")), (Some(&Js::Number(10_000.0)), Some(&Js::Number(1.0))));
    let inputs = json::array(data.get("inputs")).unwrap();
    assert_eq!(inputs.len(), 3);
    assert_eq!(json::text(inputs[0].get("distribution")), Some("normal"));
    assert_eq!(read_workspace(Some(&workspace)), workspace);
}

#[test]
fn every_roadmap_names_only_tools_and_analyses_that_exist() {
    for map in roadmaps() {
        for phase in map.phases {
            for kind in phase.tools {
                assert!(tool(kind).is_some(), "{} names the tool {kind}, which the library lacks", map.id);
            }
            for id in phase.analyses {
                assert!(MENU_LEAVES.iter().any(|(leaf, _)| leaf == id), "{} names the analysis {id}, which no menu has", map.id);
            }
        }
    }
}

/// Every computed column of a table, for every row, as the editor and the storyboard ask for them.
fn every_computed(kind: &str, table: &str, data: &Js) -> Vec<Vec<Option<f64>>> {
    use statlab_data::workspace::computed;
    let def = tool(kind).unwrap();
    let columns = def
        .sections
        .iter()
        .find_map(|section| match section {
            Section::Table(t) if t.key == table => Some(t.columns),
            _ => None,
        })
        .unwrap();
    json::array(data.get(table))
        .unwrap()
        .iter()
        .map(|row| columns.iter().filter(|c| matches!(c.kind, FieldKind::Computed(_))).map(|c| computed(&c.kind, row, data)).collect())
        .collect()
}

#[test]
fn tables_of_two_thousand_rows_work_out_quickly() {
    use statlab_data::workspace::computed;
    use std::time::Instant;
    let started = Instant::now();
    // A mind map that is one chain of 2,000 nodes: each node one level below the one before.
    let nodes: Vec<String> = (0..2000)
        .map(|i| format!(r#"{{"node":"N{i}","parent":"{}"}}"#, if i == 0 { String::new() } else { format!("n{}", i - 1) }))
        .collect();
    let map = js(&format!(r#"{{"topic":"Scrap","nodes":[{}]}}"#, nodes.join(",")));
    let levels = every_computed("mind-map", "nodes", &map);
    assert_eq!(levels[0], [Some(1.0)]);
    assert_eq!(levels[1999], [Some(2000.0)]);
    let Section::Table(nodes_table) = tool("mind-map").unwrap().sections.iter().find(|s| matches!(s, Section::Table(_))).unwrap() else {
        unreachable!()
    };
    let deepest = nodes_table.totals.iter().find(|(words, _)| words.en == "Deepest level").expect("the mind map's deepest level").1;
    assert_eq!(deepest(&map, &map), Some(2000.0));
    // Close the chain into a circle: no node has a level, and the answer is not the kept one.
    let circle = with_field(&map, "nodes", {
        let mut all = json::array(map.get("nodes")).unwrap().to_vec();
        all[0] = js(r#"{"node":"N0","parent":"N1999"}"#);
        Js::Array(all)
    });
    assert!(every_computed("mind-map", "nodes", &circle).iter().all(|row| row[0].is_none()));
    // A line of 2,000 elements at 100 stations, each element 1 s: each station 20 s.
    let elements: Vec<String> = (0..2000).map(|i| format!(r#"{{"station":"S{}","element":"E{i}","time":1}}"#, i % 100)).collect();
    let stations: Vec<String> = (0..2000).map(|i| format!(r#"{{"station":"s{}"}}"#, i % 100)).collect();
    let line =
        js(&format!(r#"{{"available":27000,"demand":450,"elements":[{}],"stations":[{}]}}"#, elements.join(","), stations.join(",")));
    let times = every_computed("line-balancing", "stations", &line);
    assert!(times.iter().all(|row| row[0] == Some(20.0)), "{:?}", &times[..3]);
    // 2,000 solutions with impacts 1 to 5 in turn: 400 of each, so impact 5 ranks 1st and 4 401st.
    let solutions: Vec<String> = (0..2000).map(|i| format!(r#"{{"solution":"S{i}","impact":{}}}"#, 5 - i % 5)).collect();
    let matrix = js(&format!(r#"{{"solutions":[{}]}}"#, solutions.join(",")));
    let def = tool("desirability").unwrap();
    let Section::Table(table) = def.sections.iter().find(|s| matches!(s, Section::Table(_))).unwrap() else { unreachable!() };
    let rank = table.columns.iter().find(|c| c.key == "rank").unwrap();
    let ranks: Vec<_> = json::array(matrix.get("solutions")).unwrap().iter().map(|row| computed(&rank.kind, row, &matrix)).collect();
    assert_eq!(&ranks[..5], [Some(1.0), Some(401.0), Some(801.0), Some(1201.0), Some(1601.0)]);
    // Impact counted as lower is better: the order turns round.
    let lower = with_field(&matrix, "impactDirection", Js::String("lower".into()));
    assert_eq!(computed(&rank.kind, &json::array(lower.get("solutions")).unwrap()[0], &lower), Some(1601.0));
    // Each table's answers take a fingerprint of the table and one pass over it, not a pass for
    // every row: about 0.1 s in all in a release build, a few seconds unoptimized; the cubic
    // levels and station times took minutes.
    assert!(started.elapsed().as_secs_f64() < 20.0, "took {:?}", started.elapsed());
}
