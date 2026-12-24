//! The project workspace's pure logic (P4): which phase becomes current once one passes its
//! tollgate, which phase the stepper's keys move to, how Undo puts a removed tool back, and the words
//! the tool editor shows for coded computed columns. Pure, so native tests hold them.

use statlab_data::json::{self, Js};
use statlab_data::workspace::{Words, with_field, workspace_tools};

/// Once phase `passed` passes, the phase that becomes current: the first phase after it that has
/// not passed, else the first before it that has not, else `passed` itself (every phase is done).
/// `done[i]` says whether phase `i` has passed; `passed` counts as done.
pub(crate) fn next_current(done: &[bool], passed: usize) -> usize {
    let open = |&index: &usize| index != passed && !done[index];
    (passed + 1..done.len()).find(open).or_else(|| (0..passed).find(open)).unwrap_or(passed)
}

/// The phase a key moves the stepper to from phase `at` of `count`: the arrows wrap round, Home
/// and End go to the ends; `None` for any other key.
pub(crate) fn step_key(key: &str, at: usize, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    match key {
        "ArrowRight" | "ArrowDown" => Some((at + 1) % count),
        "ArrowLeft" | "ArrowUp" => Some((at + count - 1) % count),
        "Home" => Some(0),
        "End" => Some(count - 1),
        _ => None,
    }
}

/// A workspace with a removed tool put back where it was (or at the end), and the id it has now:
/// its own, unless another tool took that id meanwhile, then `t` and one more than the largest
/// number any `t<number>` id has, so two tools never share an id.
// statlab-data's `restore_tool` can take this one's place once it lands.
pub(crate) fn restore_tool(workspace: &Js, item: &Js, at: usize) -> (Js, String) {
    let items = workspace_tools(workspace);
    let taken = |id: &str| items.iter().any(|other| json::text(other.get("id")) == Some(id));
    let own = json::text(item.get("id")).unwrap_or_default();
    let id = if !own.is_empty() && !taken(own) {
        own.to_owned()
    } else {
        let largest = items
            .iter()
            .filter_map(|other| json::text(other.get("id"))?.strip_prefix('t')?.parse::<u64>().ok())
            .chain(own.strip_prefix('t').and_then(|n| n.parse::<u64>().ok()))
            .max()
            .unwrap_or(0);
        format!("t{}", largest.saturating_add(1))
    };
    let mut next = items.to_vec();
    next.insert(at.min(next.len()), with_field(item, "id", Js::String(id.clone())));
    (with_field(workspace, "tools", Js::Array(next)), id)
}

/// The words for a code a computed column gives (an FMEA's action priority, a Kano category, an
/// idea's quadrant), which the editor shows instead of the number; `None` for any other column or
/// value. These mirror the codes statlab-data's `risk::priority`, `decisions::kano_category` and
/// `decisions::quadrant` give and their columns' hints spell out; when the model's column
/// definitions carry display labels of their own, those can take this table's place.
pub(crate) fn coded(kind: &str, column: &str, value: f64) -> Option<Words> {
    const PRIORITY: [Words; 3] = [Words::new("Low", "Baja"), Words::new("Medium", "Media"), Words::new("High", "Alta")];
    const KANO: [Words; 6] = [
        Words::new("Attractive", "Atractiva"),
        Words::new("One-dimensional (performance)", "Unidimensional (de desempeño)"),
        Words::new("Must-be", "Obligatoria"),
        Words::new("Indifferent", "Indiferente"),
        Words::new("Reverse", "Inversa"),
        Words::new("Questionable", "Dudosa"),
    ];
    const QUADRANT: [Words; 4] = [
        Words::new("Quick win", "Victoria rápida"),
        Words::new("Major project", "Proyecto mayor"),
        Words::new("Fill-in", "Relleno"),
        Words::new("Thankless task", "Tarea ingrata"),
    ];
    let table: &[Words] = match (kind, column) {
        ("dfmea" | "pfmea", "priority" | "priorityAfter") => &PRIORITY,
        ("kano", "category") => &KANO,
        ("impact-effort", "quadrant") => &QUADRANT,
        _ => return None,
    };
    if value.fract() != 0.0 || value < 1.0 {
        return None;
    }
    table.get(value as usize - 1).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_open_phase_after_the_one_passed_becomes_current() {
        // DMAIC: Define passes, Measure is next.
        assert_eq!(next_current(&[false; 5], 0), 1);
        // Measure was passed before Define: Define passing skips to Analyze.
        assert_eq!(next_current(&[false, true, false, false, false], 0), 2);
        // Control passes last but Measure was reopened: back to Measure.
        assert_eq!(next_current(&[true, false, true, true, false], 4), 1);
        // Every other phase passed: the last stays current.
        assert_eq!(next_current(&[true, true, true, true, false], 4), 4);
        // A one-phase roadmap.
        assert_eq!(next_current(&[false], 0), 0);
    }

    #[test]
    fn the_stepper_keys_wrap_round_and_jump_to_the_ends() {
        assert_eq!(step_key("ArrowRight", 4, 5), Some(0));
        assert_eq!(step_key("ArrowLeft", 0, 5), Some(4));
        assert_eq!(step_key("ArrowDown", 1, 5), Some(2));
        assert_eq!(step_key("ArrowUp", 1, 5), Some(0));
        assert_eq!(step_key("Home", 3, 5), Some(0));
        assert_eq!(step_key("End", 1, 5), Some(4));
        assert_eq!(step_key("Enter", 1, 5), None);
        assert_eq!(step_key("Home", 0, 0), None);
    }

    fn ids(workspace: &Js) -> Vec<String> {
        workspace_tools(workspace).iter().filter_map(|tool| json::text(tool.get("id")).map(str::to_owned)).collect()
    }

    #[test]
    fn undo_puts_a_tool_back_in_its_place_with_its_own_id_when_free() {
        let workspace = json::parse(r#"{"roadmap":"dmaic","tools":[{"id":"t1"},{"id":"t3"}]}"#).unwrap();
        let item = json::parse(r#"{"id":"t2","title":"SIPOC"}"#).unwrap();
        let (next, id) = restore_tool(&workspace, &item, 1);
        assert_eq!(id, "t2");
        assert_eq!(ids(&next), ["t1", "t2", "t3"]);
        // Past the end, it goes last.
        let (next, _) = restore_tool(&workspace, &item, 9);
        assert_eq!(ids(&next), ["t1", "t3", "t2"]);
    }

    #[test]
    fn undo_gives_a_new_id_when_a_tool_added_meanwhile_took_it() {
        // t2 removed, then a new tool took the freed t2.
        let workspace = json::parse(r#"{"roadmap":"dmaic","tools":[{"id":"t1"},{"id":"t3"},{"id":"t2","title":"New"}]}"#).unwrap();
        let item = json::parse(r#"{"id":"t2","title":"Old"}"#).unwrap();
        let (next, id) = restore_tool(&workspace, &item, 1);
        assert_eq!(id, "t4");
        assert_eq!(ids(&next), ["t1", "t4", "t3", "t2"]);
        let titles: Vec<&str> = workspace_tools(&next).iter().filter_map(|tool| json::text(tool.get("title"))).collect();
        assert_eq!(titles, ["Old", "New"]);
        // Ids that are not t and a number are skipped when looking for the largest.
        let odd = json::parse(r#"{"tools":[{"id":"x9"},{"id":"t"},{"id":"t2"}]}"#).unwrap();
        assert_eq!(restore_tool(&odd, &item, 0).1, "t3");
        // A tool with no id gets one.
        assert_eq!(restore_tool(&odd, &json::parse("{}").unwrap(), 0).1, "t3");
        // An empty workspace stays empty.
        assert_eq!(restore_tool(&Js::Null, &item, 0).0, Js::Null);
    }

    #[test]
    fn coded_columns_read_as_words() {
        assert_eq!(coded("pfmea", "priority", 3.0).map(|w| w.en), Some("High"));
        assert_eq!(coded("dfmea", "priorityAfter", 1.0).map(|w| w.es), Some("Baja"));
        assert_eq!(coded("kano", "category", 2.0).map(|w| w.en), Some("One-dimensional (performance)"));
        assert_eq!(coded("kano", "category", 6.0).map(|w| w.es), Some("Dudosa"));
        assert_eq!(coded("impact-effort", "quadrant", 4.0).map(|w| w.en), Some("Thankless task"));
        // Any other column, or a value that is no code, stays a number.
        assert_eq!(coded("pfmea", "rpn", 3.0), None);
        assert_eq!(coded("kano", "category", 7.0), None);
        assert_eq!(coded("kano", "category", 0.0), None);
        assert_eq!(coded("impact-effort", "quadrant", 1.5), None);
        assert_eq!(coded("impact-effort", "quadrant", f64::NAN), None);
    }

    #[test]
    fn the_codes_match_the_models_definitions() {
        use statlab_data::workspace::tools::{decisions, risk};
        // The FMEA's priority from its ratings, the Kano grid and the quadrants give the codes the
        // words stand for.
        assert_eq!(coded("pfmea", "priority", f64::from(risk::action_priority(10, 10, 10))).map(|w| w.en), Some("High"));
        assert_eq!(coded("pfmea", "priority", f64::from(risk::action_priority(1, 1, 1))).map(|w| w.en), Some("Low"));
        assert_eq!(coded("kano", "category", decisions::ATTRACTIVE).map(|w| w.en), Some("Attractive"));
        assert_eq!(coded("kano", "category", decisions::MUST_BE).map(|w| w.en), Some("Must-be"));
        assert_eq!(coded("kano", "category", decisions::QUESTIONABLE).map(|w| w.en), Some("Questionable"));
        let quadrant = |impact: f64, effort: f64| {
            let row = Js::Object(vec![("impact".to_owned(), Js::Number(impact)), ("effort".to_owned(), Js::Number(effort))]);
            decisions::quadrant(&row, &Js::Null).and_then(|code| coded("impact-effort", "quadrant", code)).map(|w| w.en)
        };
        assert_eq!(quadrant(9.0, 2.0), Some("Quick win"));
        assert_eq!(quadrant(2.0, 2.0), Some("Fill-in"));
    }
}
