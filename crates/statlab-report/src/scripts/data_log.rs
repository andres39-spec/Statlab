//! What a Data or Calc command did, in a line of each language: the entry the Output pane shows, the
//! recipe's run on the command line and the command history. The dialogs and the recipes run the
//! commands with `statlab_data::data_steps::change` and say what they did with this.

use statlab_core::distribution_catalog::DistributionId;
use statlab_data::data_steps::Change;
use statlab_data::format::{column_label, display_number};
use statlab_data::json::Js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{Worksheet, row_count};

use crate::i18n::{Lang, Localized, plural, strings as ui, translate};
use crate::views::distribution_text::describe_distribution;

const LANGS: [Lang; 2] = [Lang::En, Lang::Es];

/// The parts of a date in a sentence, by the words recipes have for them.
const PARTS: [(&str, Localized); 10] = [
    ("year", ui::partYear),
    ("quarter", ui::partQuarter),
    ("month", ui::partMonth),
    ("day", ui::partDay),
    ("weekday", ui::partWeekday),
    ("week", ui::partWeek),
    ("hour", ui::partHour),
    ("minute", ui::partMinute),
    ("second", ui::partSecond),
    ("date", ui::partDate),
];

fn number(value: &Js, key: &str) -> f64 {
    if let Some(Js::Number(x)) = value.get(key) { *x } else { f64::NAN }
}

fn string<'a>(value: &'a Js, key: &str) -> &'a str {
    if let Some(Js::String(text)) = value.get(key) { text } else { "" }
}

/// A count as each language writes it: 12,345 and 12.345, and in Spanish 1234 without a mark.
fn count(n: usize, lang: Lang) -> String {
    let digits = n.to_string();
    let (mark, from) = if lang == Lang::Es { ('.', 5) } else { (',', 4) };
    if digits.len() < from {
        return digits;
    }
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(mark);
        }
        out.push(digit);
    }
    out
}

/// "C2-T Line": the label, then the name if there is one.
fn title(worksheet: &Worksheet, index: f64) -> String {
    let index = index as usize;
    let column = worksheet.columns.get(index);
    let label = column_label(index, column);
    match column {
        Some(column) if !column.name.is_empty() => format!("{label} {}", column.name),
        _ => label,
    }
}

fn fill(template: &Localized, vars: &[(&str, [String; 2])]) -> [String; 2] {
    [0, 1].map(|i| {
        let vars: Vec<(&str, &str)> = vars.iter().map(|(name, values)| (*name, values[i].as_str())).collect();
        translate(template, LANGS[i], &vars)
    })
}

fn same(text: String) -> [String; 2] {
    [text.clone(), text]
}

fn counts(n: usize) -> [String; 2] {
    LANGS.map(|lang| count(n, lang))
}

/// The line, in English and Spanish, for the command `id` run with `settings` (columns by position) on
/// `before`, which `change` came of.
pub fn data_log(id: &str, settings: &Js, before: &Worksheet, change: &Change, regional: Regional) -> [String; 2] {
    let s = settings;
    let target = || same(column_label(change.target.unwrap_or_default(), None));
    let made = |offset: usize| change.worksheet.columns.get(change.target.unwrap_or_default() + offset);
    let distribution = || {
        let values: Vec<f64> = match s.get("values") {
            Some(Js::Array(items)) => items.iter().filter_map(|x| if let Js::Number(x) = x { Some(*x) } else { None }).collect(),
            _ => Vec::new(),
        };
        let id = string(s, "distribution");
        let params: Vec<&str> =
            DistributionId::parse(id).map_or_else(Vec::new, |id| id.spec().params.iter().map(|param| param.id).collect());
        LANGS.map(|lang| describe_distribution(id, &params, &values, lang, &|value| display_number(value, regional)))
    };
    let n = change.count;
    let many = |one: Localized, all: Localized| plural(n as f64, one, all);
    match id {
        "data.sort" => {
            let keys: Vec<String> = match s.get("by") {
                Some(Js::Array(keys)) => keys
                    .iter()
                    .map(|key| {
                        let down = matches!(key.get("descending"), Some(Js::Bool(true)));
                        format!("{} {}", title(before, number(key, "column")), if down { '↓' } else { '↑' })
                    })
                    .collect(),
                _ => Vec::new(),
            };
            fill(&many(ui::logSortedOne, ui::logSorted), &[("count", counts(n)), ("keys", same(keys.join(", ")))])
        }
        "data.subset" => fill(&ui::logSubset, &[("kept", counts(n)), ("total", counts(row_count(before)))]),
        "data.stack" => fill(&many(ui::logStackedOne, ui::logStacked), &[("count", counts(n)), ("target", target())]),
        "data.unstack" => {
            let source = same(title(before, number(s, "values")));
            fill(&many(ui::logUnstackedOne, ui::logUnstacked), &[("source", source), ("count", counts(n))])
        }
        "data.recode" => fill(&ui::logRecoded, &[("source", same(title(before, number(s, "column")))), ("target", target())]),
        "data.change-type" => {
            let template = if n > 0 { many(ui::logChangedTypeFailedOne, ui::logChangedTypeFailed) } else { ui::logChangedType };
            let kind = match string(s, "to") {
                "numeric" => ui::typeNumeric,
                "date" => ui::typeDate,
                _ => ui::typeText,
            };
            let kind = LANGS.map(|lang| kind.get(lang).to_lowercase());
            fill(&template, &[("column", same(title(before, number(s, "column")))), ("type", kind), ("failed", counts(n))])
        }
        "data.extract-date" => {
            let part = PARTS.iter().find(|(word, _)| *word == string(s, "part")).map_or(ui::partDate, |(_, label)| *label);
            let part = LANGS.map(|lang| part.get(lang).to_lowercase());
            fill(&ui::logExtracted, &[("part", part), ("source", same(title(before, number(s, "column")))), ("target", target())])
        }
        "calc.calculator" => fill(&ui::logCalculated, &[("formula", same(string(s, "formula").trim().to_owned())), ("target", target())]),
        "calc.patterned" => {
            let n = made(0).map_or(0, |column| column.values.len());
            fill(&plural(n as f64, ui::logPatternOne, ui::logPattern), &[("count", counts(n)), ("target", target())])
        }
        "calc.random" => {
            let first = change.target.unwrap_or_default();
            fill(
                if n > 1 { &ui::logRandomColumns } else { &ui::logRandom },
                &[
                    ("rows", counts(number(s, "rows") as usize)),
                    ("columns", counts(n)),
                    ("target", target()),
                    ("first", target()),
                    ("last", same(column_label(first + n.max(1) - 1, None))),
                    ("seed", same((number(s, "seed") as u64).to_string())),
                    ("distribution", distribution()),
                ],
            )
        }
        "calc.distributions" => {
            let discrete = DistributionId::parse(string(s, "distribution")).is_some_and(|id| id.spec().discrete);
            let what = match string(s, "function") {
                "density" if discrete => ui::probWhatMass,
                "density" => ui::probWhatDensity,
                "inverse" => ui::probWhatInverse,
                _ => ui::probWhatCumulative,
            };
            // The column's name alone, as the dialog names the new one; its label without a name.
            let index = number(s, "column") as usize;
            let source = match before.columns.get(index) {
                Some(column) if !column.name.is_empty() => column.name.clone(),
                _ => column_label(index, None),
            };
            let vars = [
                ("what", LANGS.map(|lang| what.get(lang).to_owned())),
                ("source", same(source)),
                ("target", target()),
                ("distribution", distribution()),
            ];
            fill(&ui::logProbabilityColumn, &vars)
        }
        _ => [String::new(), String::new()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use statlab_data::data_steps::{change, plain_orders, read_data};
    use statlab_data::json::parse;
    use statlab_data::regional::{DateOrder, Decimal};
    use statlab_data::settings::Reading;
    use statlab_data::worksheet::{Column, ColumnType, Value};

    #[test]
    fn counts_as_each_language_does() {
        assert_eq!([999, 1234, 12345, 1234567].map(|n| count(n, Lang::En)), ["999", "1,234", "12,345", "1,234,567"]);
        assert_eq!([999, 1234, 12345, 1234567].map(|n| count(n, Lang::Es)), ["999", "1234", "12.345", "1.234.567"]);
    }

    #[test]
    fn says_what_each_command_did() {
        let sheet = Worksheet {
            columns: vec![
                Column {
                    name: "Weight".into(),
                    kind: ColumnType::Numeric,
                    values: vec![Some(Value::Number(2.0)), Some(Value::Number(1.5))],
                },
                Column {
                    name: String::new(),
                    kind: ColumnType::Text,
                    values: vec![Some(Value::Text("a".into())), Some(Value::Text("7".into()))],
                },
            ],
        };
        let regional = Regional { decimal: Decimal::Comma, date_order: DateOrder::Dmy };
        let said = |id: &str, settings: &str| {
            let Reading::Settings(settings) = read_data(id, &parse(settings).unwrap(), &sheet) else { panic!("{id}") };
            data_log(id, &settings, &sheet, &change(id, &settings, &sheet, plain_orders()).unwrap(), regional)
        };
        assert_eq!(
            said("data.sort", r#"{"by":[{"column":"Weight","descending":true},{"column":"C2","descending":false}]}"#),
            ["Sorted 2 columns by C1 Weight ↓, C2-T ↑.", "Se ordenaron 2 columnas por C1 Weight ↓, C2-T ↑."]
        );
        assert_eq!(said("data.subset", r#"{"condition":"'Weight' > 1.8"}"#)[0], "Kept 1 of 2 rows.");
        assert_eq!(
            said("data.change-type", r#"{"column":"C2","to":"numeric"}"#),
            [
                "Changed C2-T to numbers. 1 value could not be read and is now missing.",
                "Se cambió C2-T a números. 1 valor no se pudo leer y ahora falta."
            ]
        );
        assert_eq!(said("calc.calculator", r#"{"formula":"'Weight'*2"}"#)[0], "Stored 'Weight'*2 in C3.");
        assert_eq!(said("calc.patterned", r#"{"first":1,"last":3,"name":"x"}"#)[1], "Se guardaron 3 valores en C3.");
        let random = said("calc.random", r#"{"distribution":"normal","values":[10,0.5],"rows":4,"columns":2,"name":"x","seed":9}"#);
        assert!(
            random[0].starts_with("Stored 2 columns of 4 random values in C3 to C4. Normal") && random[0].contains("0,5"),
            "{}",
            random[0]
        );
        let made =
            said("calc.distributions", r#"{"function":"density","distribution":"normal","values":[0,1],"column":"Weight","name":"d"}"#);
        assert!(made[1].contains(" Weight en C3") && !made[1].contains("C1"), "{}", made[1]);
        for (id, settings) in [
            ("data.stack", r#"{"columns":["Weight"]}"#),
            ("data.unstack", r#"{"values":"Weight","by":"C2"}"#),
            ("data.recode", r#"{"column":"C2","rules":[{"from":"a","to":"b"}]}"#),
        ] {
            let lines = said(id, settings);
            assert!(lines.iter().all(|line| !line.contains('{') && line.ends_with('.')), "{lines:?}");
        }
    }
}
