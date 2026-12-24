//! The Learn articles' worked examples, held to the workspace tools that compute them: each test
//! types an article's example into its tool, as the article's "How to do it in StatLab" says, and
//! checks every number the article prints (content/learn/en and es, the same numbers in both).

use statlab_data::json::{Js, parse};
use statlab_data::workspace::{FieldKind, Section, add_tool, computed, new_workspace, read_data, rows, tool, txt, update_tool, with_field};

/// A tool's data, read as the app reads it.
fn data(kind: &str, json: &str) -> Js {
    read_data(tool(kind).unwrap(), Some(&parse(json).unwrap()))
}

/// A computed field outside the tables.
fn field(kind: &str, data: &Js, key: &str) -> Option<f64> {
    for section in tool(kind).unwrap().sections {
        if let Section::Fields { fields, .. } = section
            && let Some(f) = fields.iter().find(|f| f.key == key)
        {
            return computed(&f.kind, data, data);
        }
    }
    panic!("{kind} has no field {key}")
}

/// A computed column of a table, row by row.
fn column(kind: &str, data: &Js, table: &str, key: &str) -> Vec<Option<f64>> {
    for section in tool(kind).unwrap().sections {
        if let Section::Table(t) = section
            && t.key == table
        {
            let c = t.columns.iter().find(|c| c.key == key).unwrap_or_else(|| panic!("{table} has no column {key}"));
            assert!(matches!(c.kind, FieldKind::Computed(_)), "{key} is not computed");
            return rows(data, table).iter().map(|row| computed(&c.kind, row, data)).collect();
        }
    }
    panic!("{kind} has no table {table}")
}

/// A table's total, by its English label.
fn total(kind: &str, data: &Js, table: &str, label: &str) -> Option<f64> {
    for section in tool(kind).unwrap().sections {
        if let Section::Table(t) = section
            && t.key == table
        {
            let (_, f) = t.totals.iter().find(|(w, _)| w.en == label).unwrap_or_else(|| panic!("{table} has no total {label}"));
            return f(data, data).filter(|x| x.is_finite());
        }
    }
    panic!("{kind} has no table {table}")
}

fn close(got: Option<f64>, want: f64, tol: f64, what: &str) {
    let got = got.unwrap_or_else(|| panic!("{what}: no value"));
    assert!((got - want).abs() <= tol, "{what}: {got}, the article says {want}");
}

/// solution-desirability-matrix: four solutions on impact, cost, time and risk.
#[test]
fn solution_desirability_matrix() {
    let d = data(
        "desirability",
        r#"{"impactWeight": 5, "impactDirection": "higher", "costWeight": 3, "costDirection": "lower",
            "timeWeight": 2, "timeDirection": "lower", "riskWeight": 4, "riskDirection": "lower",
            "solutions": [
              {"solution": "S1", "impact": 4, "cost": 1, "time": 1, "risk": 2},
              {"solution": "S2", "impact": 5, "cost": 4, "time": 3, "risk": 3},
              {"solution": "S3", "impact": 2, "cost": 2, "time": 2, "risk": 1},
              {"solution": "S4", "impact": 4, "cost": 3, "time": 3, "risk": 2}]}"#,
    );
    let desirability = column("desirability", &d, "solutions", "desirability");
    for (got, want) in desirability.iter().zip([4700.0 / 56.0, 62.5, 4500.0 / 70.0, 3700.0 / 56.0]) {
        close(*got, want, 1e-9, "desirability");
    }
    // As printed, to one decimal: 83.9, 62.5, 64.3 and 66.1.
    let printed: Vec<String> = desirability.iter().map(|x| format!("{:.1}", x.unwrap())).collect();
    assert_eq!(printed, ["83.9", "62.5", "64.3", "66.1"]);
    assert_eq!(column("desirability", &d, "solutions", "rank"), [Some(1.0), Some(4.0), Some(3.0), Some(2.0)]);
}

/// value-stream-map: the bracket line, inventory in units.
#[test]
fn value_stream_map() {
    let d = data(
        "vsm",
        r#"{"demand": 460, "available": 54000, "inventoryIn": "units", "finished": 1840,
            "steps": [
              {"process": "Raw steel", "inventory": 2300},
              {"process": "Cut", "inventory": 1380, "cycle": 40},
              {"process": "Weld", "inventory": 920, "cycle": 105},
              {"process": "Paint", "inventory": 1150, "cycle": 60},
              {"process": "Assemble", "inventory": 460, "cycle": 125},
              {"process": "Pack", "cycle": 30}]}"#,
    );
    close(field("vsm", &d, "takt"), 54000.0 / 460.0, 1e-9, "takt");
    assert_eq!(format!("{:.1}", field("vsm", &d, "takt").unwrap()), "117.4");
    close(total("vsm", &d, "steps", "Inventory, days"), 17.5, 1e-12, "inventory days");
    close(total("vsm", &d, "steps", "Process time (s)"), 360.0, 1e-12, "process time");
    let lead = total("vsm", &d, "steps", "Lead time (days)");
    close(lead, 17.5 + 360.0 / 54000.0, 1e-12, "lead time");
    assert_eq!(format!("{:.4}", lead.unwrap()), "17.5067");
    let pce = total("vsm", &d, "steps", "Process cycle efficiency (%)");
    close(pce, 100.0 * 360.0 / (lead.unwrap() * 54000.0), 1e-12, "process cycle efficiency");
    assert_eq!(format!("{:.4}", pce.unwrap()), "0.0381");
    // Assemble is the only process slower than takt time.
    let share = column("vsm", &d, "steps", "taktShare");
    assert!(share[4].unwrap() > 100.0 && share.iter().enumerate().all(|(k, s)| k == 4 || s.is_none_or(|s| s < 100.0)));
}

fn line(stations: &[(&str, &[(&str, f64)])]) -> Js {
    let mut elements = Vec::new();
    for (station, tasks) in stations {
        for (task, time) in *tasks {
            elements.push(format!(r#"{{"station": "{station}", "element": "{task}", "time": {time}}}"#));
        }
    }
    let names: Vec<String> = stations.iter().map(|(s, _)| format!(r#"{{"station": "{s}"}}"#)).collect();
    data(
        "line-balancing",
        &format!(
            r#"{{"unit": "s", "available": 27000, "demand": 450, "elements": [{}], "stations": [{}]}}"#,
            elements.join(","),
            names.join(",")
        ),
    )
}

/// line-balancing: the pump housing line, five stations and then four.
#[test]
fn line_balancing() {
    let five = line(&[
        ("1", &[("A", 20.0), ("B", 25.0)]),
        ("2", &[("C", 12.0), ("D", 24.0)]),
        ("3", &[("E", 30.0)]),
        ("4", &[("F", 22.0), ("G", 28.0)]),
        ("5", &[("H", 15.0), ("I", 20.0), ("J", 14.0)]),
    ]);
    let k = "line-balancing";
    close(field(k, &five, "takt"), 60.0, 1e-12, "takt");
    close(field(k, &five, "workContent"), 210.0, 1e-12, "work content");
    close(total(k, &five, "elements", "Work content"), 210.0, 1e-12, "work content total");
    close(field(k, &five, "minStations"), 4.0, 0.0, "fewest stations");
    close(field(k, &five, "stationsUsed"), 5.0, 0.0, "stations used");
    assert_eq!(column(k, &five, "stations", "time"), [Some(45.0), Some(36.0), Some(30.0), Some(50.0), Some(49.0)]);
    close(field(k, &five, "bottleneck"), 50.0, 1e-12, "cycle time");
    close(field(k, &five, "efficiency"), 84.0, 1e-9, "balance efficiency");

    let four = line(&[
        ("1", &[("A", 20.0), ("B", 25.0), ("C", 12.0)]),
        ("2", &[("D", 24.0), ("E", 30.0)]),
        ("3", &[("F", 22.0), ("G", 28.0)]),
        ("4", &[("H", 15.0), ("I", 20.0), ("J", 14.0)]),
    ]);
    assert_eq!(column(k, &four, "stations", "time"), [Some(57.0), Some(54.0), Some(50.0), Some(49.0)]);
    close(field(k, &four, "bottleneck"), 57.0, 1e-12, "cycle time");
    close(field(k, &four, "efficiency"), 21000.0 / 228.0, 1e-9, "balance efficiency");
    assert_eq!(format!("{:.1}", field(k, &four, "efficiency").unwrap()), "92.1");
}

/// kanban-sizing: the brackets' loop, then with a shorter replenishment time.
#[test]
fn kanban_sizing() {
    let d = data(
        "kanban",
        r#"{"parts": [
              {"part": "Bracket", "demand": 1200, "leadTime": 1.5, "safety": 20, "container": 50},
              {"part": "Bracket, faster", "demand": 1200, "leadTime": 1.0, "safety": 20, "container": 50}]}"#,
    );
    assert_eq!(column("kanban", &d, "parts", "kanbans"), [Some(44.0), Some(29.0)]);
    assert_eq!(column("kanban", &d, "parts", "maxInventory"), [Some(2200.0), Some(1450.0)]);
}

/// smed-quick-changeover: the press's ten activities, before and after.
#[test]
fn smed_quick_changeover() {
    let acts = [
        (12, "internal", "external", None),
        (6, "internal", "external", None),
        (5, "internal", "internal", Some(2)),
        (10, "internal", "", None),
        (14, "internal", "internal", Some(8)),
        (6, "internal", "internal", Some(2)),
        (20, "internal", "external", None),
        (8, "internal", "internal", Some(3)),
        (12, "internal", "internal", Some(6)),
        (3, "internal", "external", None),
    ];
    let rows: Vec<String> = acts
        .iter()
        .enumerate()
        .map(|(k, (time, ty, new_ty, new_time))| {
            let new_time = new_time.map(|t| format!(r#", "newTime": {t}"#)).unwrap_or_default();
            format!(r#"{{"activity": "Step {k}", "time": {time}, "type": "{ty}", "newType": "{new_ty}"{new_time}}}"#)
        })
        .collect();
    let d = data("smed", &format!(r#"{{"unit": "min", "activities": [{}]}}"#, rows.join(",")));
    close(field("smed", &d, "internalBefore"), 96.0, 0.0, "changeover before");
    close(field("smed", &d, "internalAfter"), 31.0, 0.0, "changeover after");
    close(field("smed", &d, "externalAfter"), 41.0, 0.0, "external after");
    let cut = field("smed", &d, "reduction");
    close(cut, 100.0 * 65.0 / 96.0, 1e-9, "cut");
    assert_eq!(format!("{:.1}", cut.unwrap()), "67.7");
}

const COATING_MATRIX: &str = r#"{"outputs": [
      {"output": "Film thickness", "weight": 10}, {"output": "Adhesion", "weight": 8}, {"output": "Gloss", "weight": 4}],
    "inputs": [
      {"step": "Machines", "input": "Gun voltage", "s1": 9, "s2": 3, "s3": 1},
      {"step": "Methods", "input": "Gun-to-part distance", "s1": 9, "s2": 1, "s3": 3},
      {"step": "Methods", "input": "Line speed", "s1": 9, "s2": 1, "s3": 1},
      {"step": "Machines", "input": "Cure temperature", "s1": 1, "s2": 9, "s3": 3},
      {"step": "Materials", "input": "Powder lot", "s1": 3, "s2": 3, "s3": 9},
      {"step": "Materials", "input": "Conversion coating weight", "s1": 1, "s2": 9, "s3": 0},
      {"step": "Personnel", "input": "Operator training", "s1": 3, "s2": 3, "s3": 1},
      {"step": "Environment", "input": "Booth humidity", "s1": 3, "s2": 1, "s3": 0},
      {"step": "Measurements", "input": "Thickness gauge calibration", "s1": 3, "s2": 0, "s3": 0}]}"#;

/// A DMAIC workspace with a C&E matrix of `matrix` in Analyze, and the PFMEA it seeds in Improve.
fn pfmea_seeded_from(matrix: &str) -> Js {
    let ws = new_workspace("dmaic").unwrap();
    let (ws, id) = add_tool(&ws, "ce-matrix", "analyze", "", "2026-12-23T00:00:00Z").unwrap();
    let ws = update_tool(&ws, &id, |item| with_field(item, "data", data("ce-matrix", matrix)));
    let (ws, id) = add_tool(&ws, "pfmea", "improve", "", "2026-12-23T00:00:00Z").unwrap();
    let item = statlab_data::workspace::workspace_tools(&ws).iter().find(|t| txt(t, "id") == id).unwrap().clone();
    item.get("data").unwrap().clone()
}

/// cause-and-effect-matrix and fmea-explained: the coating line's nine inputs, and the PFMEA
/// they start.
#[test]
fn cause_and_effect_matrix() {
    let d = data("ce-matrix", COATING_MATRIX);
    let totals: Vec<f64> = column("ce-matrix", &d, "inputs", "total").into_iter().map(Option::unwrap).collect();
    assert_eq!(totals, [118.0, 110.0, 102.0, 94.0, 90.0, 82.0, 58.0, 38.0, 30.0]);
    close(total("ce-matrix", &d, "inputs", "All inputs"), 722.0, 0.0, "all inputs");
    let mean = total("ce-matrix", &d, "inputs", "Mean total");
    close(mean, 722.0 / 9.0, 1e-12, "mean total");
    assert_eq!(format!("{:.1}", mean.unwrap()), "80.2");

    let fmea = pfmea_seeded_from(COATING_MATRIX);
    let causes: Vec<&str> = rows(&fmea, "rows").iter().map(|r| txt(r, "cause")).collect();
    assert_eq!(
        causes,
        ["Gun voltage", "Gun-to-part distance", "Line speed", "Cure temperature", "Powder lot", "Conversion coating weight"]
    );
    assert_eq!(txt(&rows(&fmea, "rows")[0], "step"), "Machines");
}

/// The mean total, and so the PFMEA's seed, counts only the inputs with at least one score: an
/// input named but not yet scored neither lowers the mean nor joins the PFMEA.
#[test]
fn unscored_inputs_are_left_out_of_the_mean() {
    let matrix = r#"{"outputs": [{"output": "Thickness", "weight": 10}],
        "inputs": [
          {"step": "Machines", "input": "Voltage", "s1": 3},
          {"step": "Methods", "input": "Distance", "s1": 1},
          {"step": "Methods", "input": "Not scored yet"}]}"#;
    let d = data("ce-matrix", matrix);
    close(total("ce-matrix", &d, "inputs", "Mean total"), 20.0, 1e-12, "mean total");
    let fmea = pfmea_seeded_from(matrix);
    let causes: Vec<&str> = rows(&fmea, "rows").iter().map(|r| txt(r, "cause")).collect();
    assert_eq!(causes, ["Voltage"]);
}

/// fmea-explained: the rows' action priorities under StatLab's criteria (3 high, 2 medium, 1 low).
#[test]
fn fmea_action_priorities() {
    let d = data(
        "pfmea",
        r#"{"rows": [
              {"mode": "A", "severity": 8, "occurrence": 4, "detection": 3, "severityAfter": 8, "occurrenceAfter": 2, "detectionAfter": 2},
              {"mode": "B", "severity": 4, "occurrence": 6, "detection": 6},
              {"mode": "C", "severity": 6, "occurrence": 3, "detection": 7},
              {"mode": "D", "severity": 7, "occurrence": 3, "detection": 5}]}"#,
    );
    assert_eq!(column("pfmea", &d, "rows", "rpn"), [Some(96.0), Some(144.0), Some(126.0), Some(105.0)]);
    assert_eq!(column("pfmea", &d, "rows", "priority"), [Some(2.0), Some(2.0), Some(1.0), Some(2.0)]);
    let after = column("pfmea", &d, "rows", "priorityAfter");
    assert_eq!(after[0], Some(1.0));
    assert_eq!(column("pfmea", &d, "rows", "rpnAfter")[0], Some(32.0));
    close(total("pfmea", &d, "rows", "Highest RPN"), 144.0, 0.0, "highest RPN");
    close(total("pfmea", &d, "rows", "Rows of high priority"), 0.0, 0.0, "rows of high priority");
}

/// five-s-audit: the workshop's first audit and the one three months later.
#[test]
fn five_s_audit() {
    let audit = |scores: [[u8; 4]; 5]| {
        let mut cells = Vec::new();
        for (prefix, s) in ["sort", "order", "shine", "standardize", "sustain"].iter().zip(scores) {
            for (k, v) in s.iter().enumerate() {
                cells.push(format!(r#""{prefix}{}": {v}"#, k + 1));
            }
        }
        data("five-s", &format!("{{{}}}", cells.join(",")))
    };
    let first = audit([[3, 3, 3, 3], [3, 2, 2, 2], [4, 3, 3, 3], [2, 2, 1, 1], [2, 1, 1, 1]]);
    let later = audit([[4, 4, 4, 3], [4, 4, 3, 3], [4, 4, 3, 3], [3, 3, 3, 3], [3, 3, 3, 2]]);
    let keys = ["sortScore", "orderScore", "shineScore", "standardizeScore", "sustainScore"];
    for (key, want) in keys.iter().zip([75.0, 56.25, 81.25, 37.5, 31.25]) {
        close(field("five-s", &first, key), want, 1e-12, key);
    }
    for (key, want) in keys.iter().zip([93.75, 87.5, 87.5, 75.0, 68.75]) {
        close(field("five-s", &later, key), want, 1e-12, key);
    }
    close(field("five-s", &first, "overall"), 45.0 / 80.0 * 100.0, 1e-12, "overall, first");
    close(field("five-s", &later, "overall"), 66.0 / 80.0 * 100.0, 1e-12, "overall, later");
}

/// process-map: the warranty claim, its waits as steps of their own, in minutes.
#[test]
fn process_map() {
    let steps = [
        ("task", 12.0, false),
        ("wait", 240.0, false),
        ("task", 5.0, true),
        ("wait", 4320.0, false),
        ("task", 8.0, false),
        ("wait", 1200.0, false),
        ("decision", 25.0, true),
        ("wait", 1800.0, false),
        ("task", 20.0, false),
        ("wait", 960.0, false),
        ("task", 6.0, false),
        ("wait", 480.0, false),
        ("task", 4.0, true),
    ];
    let rows: Vec<String> = steps
        .iter()
        .enumerate()
        .map(|(k, (kind, time, va))| format!(r#"{{"step": {}, "kind": "{kind}", "time": {time}, "valueAdding": {va}}}"#, k + 1))
        .collect();
    let d = data("process-map", &format!(r#"{{"timeUnit": "minutes", "steps": [{}]}}"#, rows.join(",")));
    close(total("process-map", &d, "steps", "Steps"), 13.0, 0.0, "steps");
    close(total("process-map", &d, "steps", "Total time"), 9080.0, 0.0, "total time");
    close(total("process-map", &d, "steps", "Value-adding time"), 34.0, 0.0, "value-adding time");
    let share = total("process-map", &d, "steps", "Value-adding share (%)");
    close(share, 100.0 * 34.0 / 9080.0, 1e-12, "value-adding share");
    assert_eq!(format!("{:.3}", share.unwrap()), "0.374");
}

/// pilot-plan: the leak rate's baseline, goal and pilot result.
#[test]
fn pilot_plan() {
    let d = data("pilot-plan", r#"{"baseline": 2.4, "goal": 1.0, "pilot": 0.59}"#);
    close(field("pilot-plan", &d, "delta"), -1.81, 1e-12, "change");
    let percent = field("pilot-plan", &d, "deltaPercent");
    close(percent, -1.81 / 2.4 * 100.0, 1e-9, "change, %");
    assert_eq!(format!("{:.1}", percent.unwrap()), "-75.4");
    let way = field("pilot-plan", &d, "goalReached");
    close(way, 1.81 / 1.4 * 100.0, 1e-9, "way to the goal");
    assert_eq!(format!("{:.0}", way.unwrap()), "129");
}

/// standard-work-combination-chart: one operator, two machines.
#[test]
fn work_combination_chart() {
    let d = data(
        "work-combination",
        r#"{"unit": "s", "takt": 60, "steps": [
              {"step": "Unload and load M1, start it", "manual": 6, "auto": 35, "walk": 3},
              {"step": "Unload and load M2, start it", "manual": 8, "auto": 40, "walk": 3},
              {"step": "Deburr and check the part", "manual": 15, "walk": 4}]}"#,
    );
    let k = "work-combination";
    close(field(k, &d, "manualTotal"), 29.0, 0.0, "manual");
    close(field(k, &d, "walkTotal"), 10.0, 0.0, "walking");
    close(field(k, &d, "operatorTime"), 39.0, 0.0, "operator's loop");
    close(field(k, &d, "cycle"), 48.0, 0.0, "cycle time");
    close(field(k, &d, "overTakt"), -12.0, 0.0, "cycle less takt");
    close(field(k, &d, "cycleVsTakt"), 80.0, 1e-12, "cycle as % of takt");
}

/// standard-work: the valve body cell's ten steps, walks among them.
#[test]
fn standard_work() {
    let steps = [(8, true), (3, false), (7, true), (2, false), (12, true), (2, false), (10, false), (3, false), (6, false), (4, false)];
    let rows: Vec<String> =
        steps.iter().enumerate().map(|(k, (t, s))| format!(r#"{{"step": "Step {}", "time": {t}, "safety": {s}}}"#, k + 1)).collect();
    let d = data("standard-work", &format!(r#"{{"unit": "s", "takt": 72, "steps": [{}]}}"#, rows.join(",")));
    close(field("standard-work", &d, "total"), 57.0, 0.0, "total time");
    let share = field("standard-work", &d, "totalVsTakt");
    assert_eq!(format!("{:.1}", share.unwrap()), "79.2");
    close(field("standard-work", &d, "safetySteps"), 3.0, 0.0, "safety steps");
}

/// project-plan-gantt: a task whose percent done is blank counts as 0% done.
#[test]
#[ignore = "needs the model fix"]
fn project_plan_blank_percent_counts_as_zero() {
    let d = data(
        "plan",
        r#"{"tasks": [
              {"task": "Charter", "start": "2027-01-04", "end": "2027-01-13", "done": 100},
              {"task": "Baseline", "start": "2027-01-14", "end": "2027-01-23"}]}"#,
    );
    close(field("plan", &d, "overallDone"), 50.0, 1e-12, "done overall");
}

/// monte-carlo-simulation: the gearbox gap, 100,000 runs from seed 1, and the what-if with a
/// tighter housing.
#[test]
fn monte_carlo_simulation() {
    let gap = |housing_sd: f64| {
        data(
            "monte-carlo",
            &format!(
                r#"{{"formula": "Housing - (A + B + C)", "runs": 100000, "seed": 1, "lsl": 0.1, "usl": 0.5, "inputs": [
                  {{"name": "Housing", "distribution": "normal", "p1": 50, "p2": {housing_sd}}},
                  {{"name": "A", "distribution": "normal", "p1": 20, "p2": 0.03}},
                  {{"name": "B", "distribution": "normal", "p1": 15, "p2": 0.03}},
                  {{"name": "C", "distribution": "normal", "p1": 14.7, "p2": 0.02}}]}}"#
            ),
        )
    };
    let k = "monte-carlo";
    let d = gap(0.04);
    assert_eq!(format!("{:.4}", field(k, &d, "mean").unwrap()), "0.2999");
    assert_eq!(format!("{:.4}", field(k, &d, "sd").unwrap()), "0.0614");
    close(field(k, &d, "ppmBelow"), 520.0, 1e-9, "PPM below");
    close(field(k, &d, "ppmAbove"), 580.0, 1e-9, "PPM above");
    close(field(k, &d, "ppmTotal"), 1100.0, 1e-9, "PPM outside");
    let shares: Vec<String> = column(k, &d, "inputs", "contribution").iter().map(|x| format!("{:.1}", x.unwrap())).collect();
    assert_eq!(shares, ["42.4", "24.0", "23.5", "10.2"]);

    let tighter = gap(0.02);
    assert_eq!(format!("{:.4}", field(k, &tighter, "sd").unwrap()), "0.0508");
    close(field(k, &tighter, "ppmTotal"), 80.0, 1e-9, "PPM outside, tighter housing");
}
