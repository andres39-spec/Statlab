//! The super calculator's memory, a translation of v1's `src/tools/calcPad.ts`: the lines worked
//! out so far and the variables they stored, including `ans`, the last answer. Kept in the
//! browser between visits (`ui/super_calc.rs` reads and writes it); none of it touches the
//! worksheet. Tested natively.

use statlab_data::format::format_value;
use statlab_data::formula::{Calculation, FormulaValue};
use statlab_data::json::{self, Js};
use statlab_data::regional::Regional;
use statlab_data::worksheet::{ColumnType, Value};

#[derive(Clone, Debug, PartialEq)]
pub struct PadEntry {
    pub id: f64,
    pub input: String,
    pub name: Option<String>,
    pub value: FormulaValue,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PadState {
    pub entries: Vec<PadEntry>,
    /// By name, in the order they were set.
    pub variables: Vec<(String, FormulaValue)>,
}

/// The oldest lines go once the history is this long.
pub const MAX_ENTRIES: usize = 200;

/// Set a variable, replacing one whose name differs only in case.
fn with_variable(variables: &[(String, FormulaValue)], name: &str, value: &FormulaValue) -> Vec<(String, FormulaValue)> {
    let lower = name.to_lowercase();
    let mut out: Vec<(String, FormulaValue)> = variables.iter().filter(|(key, _)| key.to_lowercase() != lower).cloned().collect();
    out.push((name.to_owned(), value.clone()));
    out
}

/// `text.trim()`, JavaScript's white space and line ends.
fn trim(text: &str) -> &str {
    text.trim_matches(statlab_data::js::is_space)
}

/// Add a worked-out line: it joins the history, sets `ans`, and stores its variable if it names one.
pub fn add_calculation(state: &PadState, input: &str, calculation: &Calculation) -> PadState {
    let id = state.entries.last().map_or(0.0, |entry| entry.id) + 1.0;
    let mut entries = state.entries.clone();
    entries.push(PadEntry { id, input: trim(input).to_owned(), name: calculation.name.clone(), value: calculation.value.clone() });
    let entries = entries.split_off(entries.len().saturating_sub(MAX_ENTRIES));
    let named = match &calculation.name {
        None => state.variables.clone(),
        Some(name) => with_variable(&state.variables, name, &calculation.value),
    };
    PadState { entries, variables: with_variable(&named, "ans", &calculation.value) }
}

/// The text a Copy button puts on the clipboard: every value in full, one per line, ready to paste
/// into a column.
pub fn copy_text(value: &FormulaValue, regional: Regional) -> String {
    value.values.iter().map(|each| format_value(each, value.kind, regional)).collect::<Vec<_>>().join("\n")
}

fn kind_name(kind: ColumnType) -> &'static str {
    match kind {
        ColumnType::Numeric => "numeric",
        ColumnType::Text => "text",
        ColumnType::Date => "date",
    }
}

/// A saved value, if it is one (`isValue`).
fn read_value(value: Option<&Js>) -> Option<FormulaValue> {
    let kind = match json::text(json::get(value, "type"))? {
        "numeric" => ColumnType::Numeric,
        "text" => ColumnType::Text,
        "date" => ColumnType::Date,
        _ => return None,
    };
    let Some(Js::Bool(scalar)) = json::get(value, "scalar") else { return None };
    let values = json::array(json::get(value, "values"))?
        .iter()
        .map(|each| match each {
            Js::Null => Some(None),
            Js::String(text) => Some(Some(Value::Text(text.clone()))),
            Js::Number(x) if x.is_finite() => Some(Some(Value::Number(*x))),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    Some(FormulaValue { kind, values, scalar: *scalar })
}

/// Read the saved pad, ignoring anything malformed.
pub fn parse_pad(text: Option<&str>) -> PadState {
    let Some(text) = text.filter(|text| !text.is_empty()) else { return PadState::default() };
    let Ok(data) = json::parse(text) else { return PadState::default() };
    let entries: Vec<PadEntry> = json::array(data.get("entries"))
        .unwrap_or_default()
        .iter()
        .filter_map(|entry| {
            let id = match entry.get("id") {
                Some(Js::Number(id)) => *id,
                _ => return None,
            };
            let input = json::text(entry.get("input"))?.to_owned();
            let name = match entry.get("name") {
                Some(Js::Null) => None,
                Some(Js::String(name)) => Some(name.clone()),
                _ => return None,
            };
            Some(PadEntry { id, input, name, value: read_value(entry.get("value"))? })
        })
        .collect();
    let variables = match data.get("variables") {
        Some(Js::Object(pairs)) => {
            json::ordered(pairs).into_iter().filter_map(|(name, value)| Some((name.clone(), read_value(Some(value))?))).collect()
        }
        Some(Js::Array(items)) => {
            // An array is an object to `typeof`; its entries are its indices.
            items.iter().enumerate().filter_map(|(i, value)| Some((i.to_string(), read_value(Some(value))?))).collect()
        }
        _ => Vec::new(),
    };
    let entries = entries.clone().split_off(entries.len().saturating_sub(MAX_ENTRIES));
    PadState { entries, variables }
}

fn value_json(value: &FormulaValue) -> Js {
    let values = value
        .values
        .iter()
        .map(|each| match each {
            None => Js::Null,
            Some(Value::Number(x)) => Js::Number(*x),
            Some(Value::Text(text)) => Js::String(text.clone()),
        })
        .collect();
    Js::Object(vec![
        ("type".to_owned(), Js::String(kind_name(value.kind).to_owned())),
        ("values".to_owned(), Js::Array(values)),
        ("scalar".to_owned(), Js::Bool(value.scalar)),
    ])
}

/// `JSON.stringify(state)`, or none for an empty pad, which is not kept.
pub fn save_text(state: &PadState) -> Option<String> {
    if state.entries.is_empty() && state.variables.is_empty() {
        return None;
    }
    let entries = state
        .entries
        .iter()
        .map(|entry| {
            Js::Object(vec![
                ("id".to_owned(), Js::Number(entry.id)),
                ("input".to_owned(), Js::String(entry.input.clone())),
                ("name".to_owned(), entry.name.clone().map_or(Js::Null, Js::String)),
                ("value".to_owned(), value_json(&entry.value)),
            ])
        })
        .collect();
    let variables = state.variables.iter().map(|(name, value)| (name.clone(), value_json(value))).collect();
    Some(json::stringify(&Js::Object(vec![("entries".to_owned(), Js::Array(entries)), ("variables".to_owned(), Js::Object(variables))])))
}

/// The variables as the pad lists them: `ans` first, then by name (`localeCompare`, given).
pub fn listed_variables<'a>(state: &'a PadState, compare: &dyn Fn(&str, &str) -> std::cmp::Ordering) -> Vec<&'a (String, FormulaValue)> {
    let mut variables: Vec<&(String, FormulaValue)> = state.variables.iter().collect();
    variables.sort_by(|(a, _), (b, _)| {
        if a == "ans" {
            std::cmp::Ordering::Less
        } else if b == "ans" {
            std::cmp::Ordering::Greater
        } else {
            compare(a, b)
        }
    });
    variables
}

// v1's tests of `calcPad.ts` (src/tools/superCalculator.test.tsx), translated.
#[cfg(test)]
mod tests {
    use super::*;
    use statlab_data::regional::{DateOrder, Decimal};

    const MX: Regional = Regional { decimal: Decimal::Point, date_order: DateOrder::Dmy };
    const DE: Regional = Regional { decimal: Decimal::Comma, date_order: DateOrder::Dmy };

    fn number(x: f64) -> FormulaValue {
        FormulaValue { kind: ColumnType::Numeric, values: vec![Some(Value::Number(x))], scalar: true }
    }

    fn calc(name: Option<&str>, value: FormulaValue) -> Calculation {
        Calculation { name: name.map(str::to_owned), value }
    }

    #[test]
    fn keeps_each_line_sets_ans_and_stores_named_results() {
        let pad = add_calculation(&PadState::default(), " 1 + 1 ", &calc(None, number(2.0)));
        let pad = add_calculation(&pad, "x = ans * 3", &calc(Some("x"), number(6.0)));
        let lines: Vec<(f64, &str, Option<&str>)> = pad.entries.iter().map(|e| (e.id, e.input.as_str(), e.name.as_deref())).collect();
        assert_eq!(lines, vec![(1.0, "1 + 1", None), (2.0, "x = ans * 3", Some("x"))]);
        assert_eq!(pad.variables, vec![("x".to_owned(), number(6.0)), ("ans".to_owned(), number(6.0))]);
    }

    #[test]
    fn replaces_a_variable_whose_name_differs_only_in_case() {
        let start = PadState { entries: vec![], variables: vec![("Rate".to_owned(), number(1.0))] };
        let pad = add_calculation(&start, "RATE = 2", &calc(Some("RATE"), number(2.0)));
        let mut names: Vec<&str> = pad.variables.iter().map(|(name, _)| name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, vec!["RATE", "ans"]);
    }

    #[test]
    fn forgets_the_oldest_lines_past_the_limit() {
        let mut pad = PadState::default();
        for i in 0..MAX_ENTRIES + 5 {
            pad = add_calculation(&pad, &i.to_string(), &calc(None, number(i as f64)));
        }
        assert_eq!(pad.entries.len(), MAX_ENTRIES);
        assert_eq!(pad.entries[0].input, "5");
        assert_eq!(pad.entries[MAX_ENTRIES - 1].id, (MAX_ENTRIES + 5) as f64);
    }

    #[test]
    fn copies_every_value_in_full_one_per_line_in_the_regional_format() {
        assert_eq!(copy_text(&number(1.0 / 3.0), DE), "0,333333333333333");
        let column = FormulaValue {
            kind: ColumnType::Numeric,
            values: vec![Some(Value::Number(1.5)), None, Some(Value::Number(2.0))],
            scalar: false,
        };
        assert_eq!(copy_text(&column, MX), "1.5\n*\n2");
    }

    #[test]
    fn reads_back_what_it_saved_and_ignores_anything_malformed() {
        let pad = add_calculation(&PadState::default(), "x = 2", &calc(Some("x"), number(2.0)));
        assert_eq!(parse_pad(save_text(&pad).as_deref()), pad);
        assert_eq!(parse_pad(Some("{not json")), PadState::default());
        assert_eq!(parse_pad(None), PadState::default());
        let bad = r#"{"entries":[{"id":1,"input":"1","name":null,"value":{"type":"numeric","values":["NaN"]}}],"variables":{"y":5}}"#;
        assert_eq!(parse_pad(Some(bad)), PadState::default());
    }

    #[test]
    fn saves_as_v1_saved_it() {
        let pad = add_calculation(&PadState::default(), "x = 2", &calc(Some("x"), number(2.0)));
        assert_eq!(
            save_text(&pad).as_deref(),
            Some(
                r#"{"entries":[{"id":1,"input":"x = 2","name":"x","value":{"type":"numeric","values":[2],"scalar":true}}],"variables":{"x":{"type":"numeric","values":[2],"scalar":true},"ans":{"type":"numeric","values":[2],"scalar":true}}}"#
            )
        );
        assert_eq!(save_text(&PadState::default()), None);
    }

    #[test]
    fn lists_ans_first_then_the_rest_by_name() {
        let pad = PadState {
            entries: vec![],
            variables: vec![("m".to_owned(), number(1.0)), ("ans".to_owned(), number(2.0)), ("b".to_owned(), number(3.0))],
        };
        let names: Vec<&str> = listed_variables(&pad, &|a, b| a.cmp(b)).iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, vec!["ans", "b", "m"]);
    }
}
