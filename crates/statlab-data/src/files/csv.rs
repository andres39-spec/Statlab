//! CSV the way Excel in the user's region reads it: v1's `src/files/csv.ts`.

use serde::{Deserialize, Serialize};

use crate::delimited::to_delimited;
use crate::format::{column_label, format_value};
use crate::regional::{DateOrder, Decimal, Regional};
use crate::worksheet::{Worksheet, row_count, used_column_count};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CsvOptions {
    /// `,` or `;`.
    pub delimiter: char,
    pub decimal: Decimal,
}

/// Commas and decimal points where people write 1.5, semicolons and decimal commas where they
/// write 1,5.
pub fn csv_options_for(regional: Regional) -> CsvOptions {
    match regional.decimal {
        Decimal::Comma => CsvOptions { delimiter: ';', decimal: Decimal::Comma },
        Decimal::Point => CsvOptions { delimiter: ',', decimal: Decimal::Point },
    }
}

/// The worksheet as CSV text: a header row of column names (the column label where a column has
/// none), then the data. Missing values are blank; dates are ISO (2026-12-02), which every
/// spreadsheet reads the same way. The page adds the byte-order mark that makes Excel read it as
/// UTF-8.
pub fn worksheet_to_csv(worksheet: &Worksheet, options: CsvOptions) -> String {
    let columns = &worksheet.columns[..used_column_count(worksheet)];
    if columns.is_empty() {
        return String::new();
    }
    let formats = Regional { decimal: options.decimal, date_order: DateOrder::Ymd };
    let mut lines: Vec<Vec<String>> = vec![
        columns
            .iter()
            .enumerate()
            .map(|(i, column)| if column.name.is_empty() { column_label(i, None) } else { column.name.clone() })
            .collect(),
    ];
    for row in 0..row_count(worksheet) {
        lines.push(
            columns
                .iter()
                .map(|column| match column.values.get(row).cloned().flatten() {
                    None => String::new(),
                    value => format_value(&value, column.kind, formats),
                })
                .collect(),
        );
    }
    format!("{}\r\n", to_delimited(&lines, options.delimiter))
}
