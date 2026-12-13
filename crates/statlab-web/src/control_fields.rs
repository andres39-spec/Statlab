//! The pure parts of Stat › Control Charts' dialog (v1's `src/analyses/controlCharts.ts`), kept
//! apart from Leptos so they are tested natively: the usual estimate of σ, the tests each chart
//! runs, known values typed into a field, and how many stages a chart has.

use statlab_data::js::is_space;
use statlab_data::parse::parse_number;
use statlab_data::regional::{Decimal, Regional};
use statlab_data::worksheet::Worksheet;
use statlab_report::scripts::control_charts::family_of;
use statlab_report::scripts::control_data::{SubgroupSpec, column_subgroups, row_subgroups, stages_of};

/// The usual estimate for each subgroup chart: ranges for range charts, standard deviations for S
/// charts, pooled for the Xbar chart alone (`defaultSigma`).
pub(crate) fn default_sigma(kind: &str) -> &'static str {
    match kind {
        "xbar-r" | "r" => "rbar",
        "xbar-s" | "s" => "sbar",
        _ => "pooled",
    }
}

/// The tests each statistic can run (`testsFor`).
pub(crate) fn tests_for(statistic: &str) -> &'static [u8] {
    if statistic == "xbar" || statistic == "i" { &[1, 2, 3, 4, 5, 6, 7, 8] } else { &[1, 2, 3, 4] }
}

/// Known values typed into a field: numbers, or `*` to estimate, apart by spaces or semicolons
/// (and commas where the decimal mark is a point); none when one cannot be read (`parseKnown`).
pub(crate) fn parse_known(text: &str, regional: Regional) -> Option<Vec<Option<f64>>> {
    let comma = regional.decimal == Decimal::Comma;
    let apart = |c: char| is_space(c) || c == ';' || (!comma && c == ',');
    let mut values = Vec::new();
    for token in text.split(apart).filter(|token| !token.is_empty()) {
        if token == "*" {
            values.push(None);
            continue;
        }
        values.push(Some(parse_number(token, regional.decimal)?));
    }
    Some(values)
}

/// How many stages the chart has, as the known values must match (`stageCount`).
pub(crate) fn stage_count(
    worksheet: &Worksheet,
    kind: &str,
    columns: &[usize],
    layout: &str,
    subgroup: SubgroupSpec,
    stage: i64,
    regional: Regional,
) -> usize {
    if stage < 0 || columns.is_empty() {
        return 1;
    }
    let first_rows: Vec<usize> = if family_of(kind) != "subgroups" {
        (1..=worksheet.columns.get(columns[0]).map_or(0, |column| column.values.len())).collect()
    } else {
        let data =
            if layout == "rows" { row_subgroups(worksheet, columns) } else { column_subgroups(worksheet, columns[0], subgroup, regional) };
        data.rows.iter().map(|[first, _]| *first).collect()
    };
    stages_of(worksheet, Some(stage as usize), &first_rows, regional).len().max(1)
}

#[cfg(test)]
mod tests {
    //! v1's `src/analyses/controlCharts.test.ts` on the dialog's helpers.
    use super::*;
    use statlab_data::regional::{DEFAULT_REGIONAL, DateOrder};
    use statlab_data::worksheet::{Column, ColumnType, Value};

    fn sheet() -> Worksheet {
        let numbers = |values: &[f64]| values.iter().map(|&x| Some(Value::Number(x))).collect();
        Worksheet {
            columns: vec![
                Column {
                    name: "Width".into(),
                    kind: ColumnType::Numeric,
                    values: numbers(&[10.1, 10.3, 9.9, 10.0, 10.2, 10.4, 9.8, 10.1]),
                },
                Column {
                    name: "Phase".into(),
                    kind: ColumnType::Text,
                    values: ["A", "A", "A", "A", "B", "B", "B", "B"].iter().map(|p| Some(Value::Text((*p).into()))).collect(),
                },
                Column {
                    name: "Size".into(),
                    kind: ColumnType::Numeric,
                    values: numbers(&[50.0, 50.0, 60.0, 60.0, 50.0, 50.0, 60.0, 60.0]),
                },
            ],
        }
    }

    #[test]
    fn use_the_usual_estimate_of_sigma_and_run_tests_5_to_8_only_on_xbar_and_i_charts() {
        let sigmas: Vec<&str> = ["xbar-r", "r", "xbar-s", "s", "xbar"].iter().map(|kind| default_sigma(kind)).collect();
        assert_eq!(sigmas, ["rbar", "rbar", "sbar", "sbar", "pooled"]);
        assert_eq!(tests_for("xbar").len(), 8);
        assert_eq!(tests_for("i").len(), 8);
        assert_eq!(tests_for("mr"), [1, 2, 3, 4]);
        assert_eq!(tests_for("p"), [1, 2, 3, 4]);
    }

    #[test]
    fn known_values_are_numbers_apart_by_spaces_with_a_star_for_a_stage_to_estimate() {
        let comma = Regional { decimal: Decimal::Comma, date_order: DateOrder::Dmy };
        assert_eq!(parse_known("", DEFAULT_REGIONAL), Some(vec![]));
        assert_eq!(parse_known(" 1.5  *  2 ", DEFAULT_REGIONAL), Some(vec![Some(1.5), None, Some(2.0)]));
        assert_eq!(parse_known("1.5, 2", DEFAULT_REGIONAL), Some(vec![Some(1.5), Some(2.0)]));
        assert_eq!(parse_known("1,5 2", comma), Some(vec![Some(1.5), Some(2.0)]));
        assert_eq!(parse_known("1,5; 2", comma), Some(vec![Some(1.5), Some(2.0)]));
        assert_eq!(parse_known("one", DEFAULT_REGIONAL), None);
    }

    #[test]
    fn count_the_stages_of_the_first_chart() {
        let count = |kind: &str, subgroup: f64, stage: i64| {
            stage_count(&sheet(), kind, &[0], "column", SubgroupSpec::Number(subgroup), stage, DEFAULT_REGIONAL)
        };
        assert_eq!(count("i-mr", 2.0, 1), 2);
        assert_eq!(count("xbar-r", 3.0, 1), 2);
        assert_eq!(count("i-mr", 2.0, -1), 1);
    }
}
