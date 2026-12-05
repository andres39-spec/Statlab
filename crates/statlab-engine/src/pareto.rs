//! Stat › Quality Tools › Pareto chart: the categories from the largest down, with the percent and
//! the cumulative percent. A translation of the Python in src/analyses/pareto.ts, line by line.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use statlab_core::fsum;

/// The variables the Python script starts with.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParetoInput {
    /// The category of each row (None for a row without one).
    pub defects: Vec<Option<String>>,
    /// How much each row counts (None for a missing value); None counts every row once.
    pub frequencies: Option<Vec<Option<f64>>>,
    /// One chart for each value of the By variable (None for a row without one); None for one chart.
    pub groups: Option<Vec<Option<String>>>,
    /// Once the cumulative percent passes this, the remaining categories go into Other.
    pub combine: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ParetoBar {
    /// None for Other.
    pub label: Option<String>,
    pub count: f64,
    /// None when the total is 0.
    pub percent: Option<f64>,
    pub cumulative: Option<f64>,
    /// How many categories Other holds; 0 for a category of its own.
    pub combined: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ParetoGroup {
    /// The value of the By variable; None for a single chart.
    pub name: Option<String>,
    pub total: f64,
    pub missing: usize,
    pub bars: Vec<ParetoBar>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ParetoOutput {
    pub groups: Vec<ParetoGroup>,
    pub missing_by: usize,
}

/// Counts per category, from the largest down (ties in the order the categories first appear),
/// with the percent and the cumulative percent of the total. Once the cumulative percent passes
/// `combine`, the remaining categories go into Other, placed last; a single category left over
/// keeps its own name. Rows without a category, or with a missing or negative count, are left out.
pub fn pareto(labels: &[Option<String>], counts: &[f64], combine: Option<f64>, name: Option<String>) -> ParetoGroup {
    // Python's dict: totals in the order the categories first appear.
    let mut order: Vec<(String, f64)> = Vec::new();
    let mut index: HashMap<&str, usize> = HashMap::new();
    let mut missing = 0;
    for (label, &count) in labels.iter().zip(counts) {
        let Some(label) = label else {
            missing += 1;
            continue;
        };
        // Python's `not count >= 0`: negative or NaN.
        if count.is_nan() || count < 0.0 {
            missing += 1;
            continue;
        }
        match index.get(label.as_str()) {
            Some(&k) => order[k].1 += count,
            None => {
                index.insert(label, order.len());
                order.push((label.clone(), count));
            }
        }
    }
    // A stable sort, from the largest down, keeps ties in order.
    order.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let total = fsum(order.iter().map(|(_, count)| *count));
    let share = |value: f64| if total > 0.0 { Some(100.0 * value / total) } else { None };
    let mut bars = Vec::new();
    let mut cumulative = 0.0;
    for (k, (label, count)) in order.iter().enumerate() {
        if let Some(combine) = combine
            && !bars.is_empty()
            && total > 0.0
            && 100.0 * cumulative / total > combine
            && order.len() - k > 1
        {
            let rest = fsum(order[k..].iter().map(|(_, count)| *count));
            cumulative += rest;
            bars.push(ParetoBar {
                label: None,
                count: rest,
                percent: share(rest),
                cumulative: share(cumulative),
                combined: order.len() - k,
            });
            break;
        }
        cumulative += count;
        bars.push(ParetoBar {
            label: Some(label.clone()),
            count: *count,
            percent: share(*count),
            cumulative: share(cumulative),
            combined: 0,
        });
    }
    ParetoGroup { name, total, missing, bars }
}

/// The whole chart: one group, or one per value of the By variable in the order they first appear.
pub fn pareto_chart(input: &ParetoInput) -> ParetoOutput {
    let defects = &input.defects;
    let counts: Vec<f64> = match &input.frequencies {
        None => vec![1.0; defects.len()],
        Some(frequencies) => frequencies.iter().map(|value| value.unwrap_or(f64::NAN)).collect(),
    };
    let Some(groups) = &input.groups else {
        return ParetoOutput { groups: vec![pareto(defects, &counts, input.combine, None)], missing_by: 0 };
    };
    let mut names: Vec<&String> = Vec::new();
    for name in groups.iter().flatten() {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    let charts = names
        .into_iter()
        .map(|name| {
            let mine = |k: &usize| groups.get(*k).and_then(Option::as_ref) == Some(name);
            // zip() in Python stops at the shorter list.
            let rows: Vec<usize> = (0..defects.len().min(counts.len()).min(groups.len())).filter(mine).collect();
            let labels: Vec<Option<String>> = rows.iter().map(|&k| defects[k].clone()).collect();
            let row_counts: Vec<f64> = rows.iter().map(|&k| counts[k]).collect();
            pareto(&labels, &row_counts, input.combine, Some(name.clone()))
        })
        .collect();
    ParetoOutput { groups: charts, missing_by: groups.iter().filter(|g| g.is_none()).count() }
}
