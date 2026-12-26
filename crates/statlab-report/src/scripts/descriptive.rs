//! v1's `descriptive.ts`, its build half: Stat › Basic Statistics › Descriptive statistics, and the
//! pieces every builder shares (a column's name, its decimals, its values as Python reads them).

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::source::column_ref;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::{Built, PythonScript, fill, finite, json_text, values_of};

/// `variableName`: a column's name, or C1, C2… for an unnamed one (C2_2 if another column is
/// already named C2).
pub fn variable_name(worksheet: &Worksheet, index: usize) -> String {
    column_ref(worksheet, index)
}

/// `decimalsOf`: decimals of a number written to 6 significant digits: 9.85 has 2, 1/3 has 6, 1e-7
/// has 7.
fn decimals_of(value: f64) -> f64 {
    let text = js::number_to_string(js::number(&js::to_precision(value, 6)));
    let (mantissa, exponent) = match text.split_once('e') {
        Some((mantissa, exponent)) => (mantissa, js::number(exponent)),
        None => (text.as_str(), 0.0),
    };
    let decimals = mantissa.split_once('.').map_or(0, |(_, fraction)| fraction.len());
    js::max(0.0, decimals as f64 - exponent)
}

/// `dataDecimals`: the most decimals any value has (at 6 significant digits), up to 10. A value that
/// is a whole number of the units of the last decimal found so far has no more of them, and is told
/// without writing it out, which 100,000 rows would feel.
pub fn data_decimals<'a>(values: impl IntoIterator<Item = &'a CellValue>) -> usize {
    const UNITS: [f64; 11] = [1.0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10];
    let mut most = 0.0;
    for value in values {
        let Some(x) = finite(value) else { continue };
        let Some(unit) = UNITS.get(most as usize) else { break };
        let whole = (x * unit).round();
        if whole.abs() < 1e15 && whole / unit == x {
            continue;
        }
        most = js::max(most, decimals_of(x));
    }
    js::min(most, 10.0) as usize
}

/// `finiteOrNull`: a cell as the Rust engine reads it, a finite number or null.
pub fn finite_or_null(value: &CellValue) -> Value {
    finite(value).map_or(Value::Null, |x| json!(x))
}

/// `pythonNumber`: a number as Python reads it back exactly, JavaScript's shortest round-trip form,
/// or nan.
pub(crate) fn python_number(value: &CellValue) -> String {
    finite(value).map_or_else(|| "nan".to_owned(), js::number_to_string)
}

/// `pythonValues`: a Python list literal's items, ten to a line.
pub fn python_values(values: &[CellValue]) -> String {
    values
        .chunks(10)
        .map(|chunk| format!("        {},", chunk.iter().map(python_number).collect::<Vec<_>>().join(", ")))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A column's name and decimals, as the metas hold them.
pub(crate) fn variable_json(name: &str, decimals: usize) -> Value {
    json!({ "name": name, "decimals": decimals })
}

/// Placeholders: `columns`.
pub const CODE: &str = r#"# Descriptive statistics, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy.
import math

import numpy as np

nan = float("nan")

# The columns analyzed; nan marks a missing value (*).
columns = {
${columns}
}


def describe(values):
    """Counts, mean, standard error of the mean, standard deviation, quartiles and extremes."""
    x = np.array(values, dtype=float)
    data = x[~np.isnan(x)]
    n = data.size
    stats = {"N": n, "N*": x.size - n}
    if n == 0:
        return stats | dict.fromkeys(["Mean", "SE Mean", "StDev", "Minimum", "Q1", "Median", "Q3", "Maximum"], nan)
    # A second pass corrects the rounding of the first, for data with many significant digits.
    mean = data.mean()
    mean += (data - mean).mean()
    # Sample standard deviation, with n - 1 in the denominator. Deviations past 2**128 or below
    # 2**-128 in size are squared in units of a power of two (exact), so values near 1e300 or
    # 1e-300 keep a standard deviation whose squares would overflow or underflow.
    deviations = data - mean
    finite = np.abs(deviations[np.isfinite(deviations)])
    largest = finite.max() if finite.size else 0.0
    k = -math.floor(math.log2(largest)) if largest and not 2.0 ** -128 <= largest <= 2.0 ** 128 else 0
    stdev = math.ldexp(math.sqrt(np.sum(np.ldexp(deviations, k) ** 2) / (n - 1)), -k) if n > 1 else nan
    # Quartiles at rank (n + 1)p of the sorted data, interpolating between neighbours
    # (definition 6 of Hyndman and Fan, 1996; NIST/SEMATECH e-Handbook, section 7.2.6.2).
    q1, median, q3 = np.quantile(data, [0.25, 0.5, 0.75], method="weibull")
    return stats | {
        "Mean": mean,
        "SE Mean": stdev / np.sqrt(n),
        "StDev": stdev,
        "Minimum": data.min(),
        "Q1": q1,
        "Median": median,
        "Q3": q3,
        "Maximum": data.max(),
    }


result = {name: describe(values) for name, values in columns.items()}

# The table StatLab shows, at full precision.
statistics = ["N", "N*", "Mean", "SE Mean", "StDev", "Minimum", "Q1", "Median", "Q3", "Maximum"]
print("Variable".ljust(16) + "".join(name.rjust(12) for name in statistics))
for name, stats in result.items():
    print(name[:15].ljust(16) + "".join(f"{stats[s]:12.6g}" for s in statistics))
"#;

/// The Python function `describe`, for the commands that take Descriptive statistics' own numbers.
pub(super) fn describe_code() -> &'static str {
    let from = CODE.find("def describe").unwrap_or(0);
    let to = CODE.find("\n\nresult = ").unwrap_or(CODE.len());
    CODE[from..to].trim_end()
}

/// `descriptiveScript`: the Python that computes descriptive statistics of numeric columns, with
/// their data written in, and the same data for the Rust engine. The meta is v1's `variables`.
pub fn descriptive_script(worksheet: &Worksheet, columns: &[usize]) -> Built {
    let variables: Vec<(String, usize)> =
        columns.iter().map(|&index| (variable_name(worksheet, index), data_decimals(values_of(worksheet, index)))).collect();
    let literal = columns
        .iter()
        .zip(&variables)
        .map(|(&index, (name, _))| format!("    {}: [\n{}\n    ],", json_text(name), python_values(values_of(worksheet, index))))
        .collect::<Vec<_>>()
        .join("\n");
    let input = json!({
        "columns": columns.iter().zip(&variables).map(|(&index, (name, _))| json!({
            "name": name,
            "values": values_of(worksheet, index).iter().map(finite_or_null).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    });
    Built {
        script: PythonScript { code: fill(CODE, &[("columns", &literal)]), packages: vec!["numpy"] },
        meta: Value::Array(variables.iter().map(|(name, decimals)| variable_json(name, *decimals)).collect()),
        input,
    }
}
