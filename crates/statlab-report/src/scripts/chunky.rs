//! v1's `chunky.ts`, its build half: Stat › Quality Tools › Chunky-data check, whether the data were
//! recorded finely enough to show the process's variation, by Wheeler's rule ("What is Chunky Data?",
//! Quality Digest manuscript 235).

use serde_json::json;
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::control_data::SubgroupSpec;
use super::control_python::RANGE_CONSTANTS;
use super::descriptive::data_decimals;
use super::run_chart::{quality_series, sets_of, subgroups_literal, values_literal};
use super::{Built, PythonScript, fill};

/// `ChunkySettings`.
#[derive(Clone, Debug)]
pub struct ChunkySettings {
    /// "column" or "rows".
    pub layout: String,
    pub columns: Vec<usize>,
    /// Column layout: the subgroup size (1 for single values, checked on their moving ranges) or a
    /// subgroup ID column.
    pub subgroup: SubgroupSpec,
    /// The measurement increment, such as 0.01; `None` finds it in the data.
    pub increment: Option<f64>,
}

pub const INCREMENT_OF: &str = r#"def increment_of(values):
    """The step between recorded values: the greatest common divisor of their differences, from the
    values as written to 12 significant digits (so 0.1 + 0.2 counts as 0.3). None if all are equal."""
    if not values:
        return None
    decimals = [Decimal(f"{v:.12g}") for v in values]
    exponent = min(d.as_tuple().exponent for d in decimals)
    whole = [int(d.scaleb(-exponent)) for d in decimals]
    step = 0
    for w in whole:
        step = math.gcd(step, w - whole[0])
    return float(Decimal(step).scaleb(exponent)) if step else None"#;

pub const POSSIBLE_VALUES: &str = r#"def possible_values(increment, lcl, ucl):
    """The values the range can take, multiples of the increment with zero included, from the lower
    limit (from zero when the chart has none) up to the upper limit, limits included."""
    if increment is None:
        return 1  # all the values are equal: the only range is zero
    first = math.ceil((lcl if lcl is not None else 0) / increment - 1e-9)
    last = math.floor(ucl / increment + 1e-9)
    return max(0, last - first + 1)


def verdict(count, n):
    """Wheeler's rule: with subgroups of 2 and with moving ranges, three or fewer possible values
    mean chunky data and four is the borderline; with subgroups of 3 or more, four or fewer mean
    chunky data and five is the borderline. Fewer than the threshold is severe chunkiness."""
    threshold = 3 if n == 2 else 4
    if count > threshold + 1:
        return "adequate"
    if count == threshold + 1:
        return "borderline"
    return "chunky" if count == threshold else "severe""#;

/// Placeholders: `data`, `increment`, `RANGE_CONSTANTS`, `INCREMENT_OF`, `POSSIBLE_VALUES`.
pub const CODE: &str = r#"# Chunky-data check, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy.
#
# Data are chunky when they are recorded too coarsely to show the process's variation: the range
# chart then has too few possible values within its limits (Donald J. Wheeler, "What is Chunky
# Data?", Quality Digest, manuscript 235).
import math
from decimal import Decimal

import numpy as np

nan = float("nan")

# Each check's data: single values (checked on their moving ranges) or subgroups, in time order;
# nan marks a missing value.
charts = {
${data}
}
# The measurement increment, such as 0.01; None finds it in the data.
increment = ${increment}


${RANGE_CONSTANTS}


${INCREMENT_OF}


${POSSIBLE_VALUES}


def check(chart):
    """The range chart, point by point, from σ within subgroups estimated by the average range
    (weighted by d2²/d3² when the subgroups differ in size), and the possible values of the range
    within its limits for each subgroup size."""
    if "values" in chart:
        x = np.array(chart["values"], dtype=float)
        data = x[~np.isnan(x)]
        # The moving range of each value and the one before; none where either is missing.
        ranges = np.concatenate(([nan], np.abs(np.diff(x))))
        sizes = np.where(np.isnan(ranges), 0, 2)
        observed, missing = data.size, x.size - data.size
    else:
        groups = [np.array(g, dtype=float) for g in chart["subgroups"]]
        present = [g[~np.isnan(g)] for g in groups]
        data = np.concatenate(present) if present else np.array([])
        ranges = np.array([np.ptp(g) if g.size >= 2 else nan for g in present])
        sizes = np.array([g.size if g.size >= 2 else 0 for g in present])
        observed, missing = data.size, sum(g.size for g in groups) - data.size
    step = increment if increment is not None else increment_of(data.tolist())
    out = {
        "N": observed,
        "N*": missing,
        "increment": step,
        "distinct": len({f"{v:.12g}" for v in data}),
        "ranges": ranges,
    }
    used = np.flatnonzero(sizes >= 2)
    if used.size == 0:
        blank = np.full(ranges.size, nan)
        return out | {"sigma": None, "center": blank, "ucl": blank, "lcl": blank, "limits": []}
    d2, d3 = np.array([range_constants(int(n)) for n in sizes[used]]).T
    weights = d2**2 / d3**2
    sigma = float(np.sum(weights * ranges[used] / d2) / np.sum(weights))
    center, ucl, lcl = (np.full(ranges.size, nan) for _ in range(3))
    limits = []
    for n in sorted({int(n) for n in sizes[used]}):
        d2n, d3n = range_constants(n)
        upper, lower = (d2n + 3 * d3n) * sigma, (d2n - 3 * d3n) * sigma
        lower = lower if lower > 0 else None
        points = used[sizes[used] == n]
        center[points], ucl[points], lcl[points] = d2n * sigma, upper, nan if lower is None else lower
        count = possible_values(step, lower, upper)
        limits.append({
            "n": n,
            "ranges": int(points.size),
            "zeros": int(np.sum(ranges[points] == 0)),
            "center": d2n * sigma,
            "ucl": upper,
            "lcl": lower,
            "values": count,
            "verdict": verdict(count, n),
        })
    return out | {"sigma": sigma, "center": center, "ucl": ucl, "lcl": lcl, "limits": limits}


result = {name: check(chart) for name, chart in charts.items()}

for name, row in result.items():
    step = "none (all values equal)" if row["increment"] is None else f"{row['increment']:.12g}"
    print(f"{name}: increment {step}, {row['distinct']} different values")
    for limits in row["limits"]:
        kind = "moving ranges" if "values" in charts[name] else f"subgroups of {limits['n']}"
        print(f"  {kind}: {limits['values']} possible values within the limits (UCL {limits['ucl']:.6g}): {limits['verdict']}")
"#;

/// `chunkyScript`: the Python behind a chunky-data check.
pub fn chunky_script(worksheet: &Worksheet, settings: &ChunkySettings, regional: Regional) -> Built {
    let checks: Vec<_> = sets_of(worksheet, &settings.layout, &settings.columns, settings.subgroup, regional)
        .into_iter()
        .map(|(name, values, data)| {
            // Single values (subgroups of one, without an ID column) are checked on their moving ranges.
            let individual = data.labels.is_none() && data.subgroups.iter().all(|group| group.len() <= 1);
            (name, values, data, individual)
        })
        .collect();
    let increment = settings.increment.filter(|&increment| increment.is_finite() && increment > 0.0);
    let data = checks
        .iter()
        .map(
            |(name, _, data, individual)| {
                if *individual { values_literal(name, &data.subgroups) } else { subgroups_literal(name, &data.subgroups) }
            },
        )
        .collect::<Vec<_>>()
        .join("\n");
    let code = fill(
        CODE,
        &[
            ("data", &data),
            ("increment", &increment.map_or_else(|| "None".to_owned(), js::number_to_string)),
            ("RANGE_CONSTANTS", RANGE_CONSTANTS),
            ("INCREMENT_OF", INCREMENT_OF),
            ("POSSIBLE_VALUES", POSSIBLE_VALUES),
        ],
    );
    Built {
        script: PythonScript { code, packages: vec!["numpy"] },
        input: json!({
            "charts": checks.iter().map(|(name, _, data, individual)| quality_series(name, &data.subgroups, !individual)).collect::<Vec<_>>(),
            "increment": increment,
        }),
        meta: json!({
            "given": increment.is_some(),
            "checks": checks.iter().map(|(name, values, data, individual)| json!({
                "name": name,
                "decimals": data_decimals(values),
                "individual": individual,
                "labels": data.labels,
                "rows": data.rows,
            })).collect::<Vec<_>>(),
        }),
    }
}
