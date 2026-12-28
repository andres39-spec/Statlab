//! The worksheet rows behind a graph's points (P10), so points selected in a graph can be marked in
//! the worksheet and in every other graph of the same rows. The drawings say which data points
//! each shape stands for (`Shape::marks`: a plot of the result, a series of it and a place in the
//! series); `rows` finds, for a result still up to date with the worksheet it was computed from,
//! the row or rows of each. Results do not keep their rows, so they are found again from the
//! worksheet and checked against the result's own values: a point whose row cannot be told has none.
//!
//! For a new chart's points to be selectable: give each shape its data points with
//! `Shape::stands_for(series, [(index, x, y)])`, its graph its plot's number with
//! `ViewGraph::as_plot` when a result has several, and its rows here.

use std::collections::{HashMap, HashSet, VecDeque};

use serde_json::Value;
use statlab_data::json::{Js, array, get, number};
use statlab_data::regional::Regional;
use statlab_data::settings::{Reading, read_settings};
use statlab_data::source::find_column;
use statlab_data::worksheet::Worksheet;

use crate::scripts::analyses::{Rerun, rerun};
use crate::scripts::graphs::group_index;
use crate::scripts::{Natural, finite, values_of};
use crate::views::results::{AnalysisResult, CurvePlot, TestResult};

/// The plots of a "test" result are numbered by kind: its control charts from here on, its curves,
/// its parallel coordinates plots, its wafer plots and its Pre-Control charts.
pub const CHARTS: usize = 0;
pub const CURVES: usize = 1_000;
pub const PARALLELS: usize = 2_000;
pub const WAFERS: usize = 3_000;
pub const ZONES: usize = 4_000;
/// P11: maps of points.
pub const POINT_MAPS: usize = 5_000;

/// The rows of each point of a series, 0 for the worksheet's first.
#[derive(Clone, Debug, PartialEq)]
enum Series {
    /// A row a point, in order.
    Each(Vec<u32>),
    /// Rows from the first to the last (a subgroup).
    Runs(Vec<(u32, u32)>),
    /// Any rows (the repeats at a wafer's site).
    Any(Vec<Vec<u32>>),
}

/// The rows behind the points of a result's graphs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rows(HashMap<(u32, u32), Series>);

impl Rows {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The rows of a point, none when they are not known.
    pub fn of(&self, plot: u32, series: u32, index: u32) -> Vec<u32> {
        let mut out = Vec::new();
        self.any(plot, series, index, |row| {
            out.push(row);
            false
        });
        out
    }

    /// Whether `test` holds for a row of the point.
    pub fn any(&self, plot: u32, series: u32, index: u32, test: impl FnMut(u32) -> bool) -> bool {
        let at = index as usize;
        match self.0.get(&(plot, series)) {
            None => false,
            Some(Series::Each(rows)) => rows.get(at).copied().into_iter().any(test),
            Some(Series::Runs(rows)) => rows.get(at).is_some_and(|(first, last)| (*first..=*last).any(test)),
            Some(Series::Any(rows)) => rows.get(at).is_some_and(|rows| rows.iter().copied().any(test)),
        }
    }

    fn put(&mut self, plot: usize, series: usize, rows: Option<Series>) {
        if let Some(rows) = rows {
            self.0.insert((plot as u32, series as u32), rows);
        }
    }
}

/// Curve plots whose marks are data points, by their title.
const DATA_CURVES: [&str; 10] = [
    "regTitle",
    "regNormalTitle",
    "regVersusFitsTitle",
    "regOrderTitle",
    "gageLinTitle",
    "gageT1Title",
    "mgTitle",
    "tpTitle",
    "pcaScoreTitle",
    // P11: factor analysis.
    "fanScoreTitle",
];

/// Fitted curves whose marks are the rows a P11 model was fitted to, in order.
const FITTED_CURVES: [&str; 2] = ["nlTitle", "orTitle"];

/// Whether a curve plot's marks are data points: those above, and a series against time (trend
/// analysis, decomposition).
fn data_curve(curve: &CurvePlot) -> bool {
    [&DATA_CURVES[..], &FITTED_CURVES].concat().contains(&curve.title.key.as_str()) || over_time(curve)
}

fn over_time(curve: &CurvePlot) -> bool {
    curve.key.as_ref().is_some_and(|key| key.key == "trKey")
}

/// The commands whose charts are of subgroups or single values in time order.
fn control_command(command: &str) -> bool {
    command.starts_with("stat.control-charts.")
}

/// Whether the points of a result's plot are the worksheet's rows, so they can be selected.
pub fn selectable(result: &AnalysisResult, plot: u32) -> bool {
    let AnalysisResult::Test(result) = result else { return true };
    let plot = plot as usize;
    if plot >= POINT_MAPS {
        // P11: a map's points are rows (discriminant analysis) or categories (correspondence analysis).
        result.point_maps.get(plot - POINT_MAPS).is_some_and(|map| map.sets.iter().any(|set| set.rows.is_some()))
    } else if plot >= PARALLELS {
        true
    } else if plot >= CURVES {
        result.curves.get(plot - CURVES).is_some_and(data_curve)
    } else {
        control_command(&result.command)
    }
}

/// The key of some values: 0 and −0 are one.
fn bits(values: &[f64]) -> Vec<u64> {
    values.iter().map(|v| if *v == 0.0 { 0 } else { v.to_bits() }).collect()
}

/// The worksheet and what its rows hold.
struct Sheet<'a> {
    worksheet: &'a Worksheet,
    regional: Regional,
    natural: Natural<'a>,
}

impl Sheet<'_> {
    fn column(&self, name: &str) -> Option<usize> {
        find_column(self.worksheet, name)
    }

    /// The rows where every column holds a finite number, with the numbers.
    fn complete(&self, columns: &[usize]) -> Vec<(u32, Vec<f64>)> {
        let length = columns.iter().map(|&c| values_of(self.worksheet, c).len()).max().unwrap_or(0);
        (0..length)
            .filter_map(|row| {
                let numbers: Option<Vec<f64>> = columns.iter().map(|&c| values_of(self.worksheet, c).get(row).and_then(finite)).collect();
                Some((row as u32, numbers?))
            })
            .collect()
    }

    /// Each row's group in a column, by the group's label.
    fn groups(&self, name: Option<&str>) -> Option<Vec<Option<String>>> {
        let groups = group_index(self.worksheet, Some(self.column(name?)?), self.regional, self.natural)?;
        Some(groups.of.iter().map(|g| g.map(|g| groups.labels[g].clone())).collect())
    }

    /// The rows of a group (every row without a grouping column).
    fn in_group(&self, rows: Vec<(u32, Vec<f64>)>, groups: Option<&Vec<Option<String>>>, group: Option<&str>) -> Vec<(u32, Vec<f64>)> {
        match (groups, group) {
            (Some(groups), Some(group)) => {
                rows.into_iter().filter(|(row, _)| groups.get(*row as usize).and_then(Option::as_deref) == Some(group)).collect()
            }
            _ => rows,
        }
    }
}

/// The row of each point, by its values: equal values take their rows in order. None unless every
/// point has one.
fn matched(points: impl Iterator<Item = Vec<f64>>, rows: &[(u32, Vec<f64>)]) -> Option<Series> {
    let mut at: HashMap<Vec<u64>, VecDeque<u32>> = HashMap::new();
    for (row, values) in rows {
        at.entry(bits(values)).or_default().push_back(*row);
    }
    points.map(|point| at.get_mut(&bits(&point))?.pop_front()).collect::<Option<Vec<u32>>>().map(Series::Each)
}

/// A control chart's subgroups, as its result keeps them: first and last rows, 1 for the first.
fn runs(rows: &[(f64, f64)]) -> Option<Series> {
    let row = |at: f64| (at >= 1.0 && at < f64::from(u32::MAX)).then(|| at as u32 - 1);
    rows.iter().map(|&(first, last)| Some((row(first)?, row(last)?))).collect::<Option<Vec<_>>>().map(Series::Runs)
}

/// A dotplot's values, stack by stack from the lowest: each value goes to the stack whose center is
/// nearest, a value halfway to the upper or the lower one, whichever gives the result's counts.
fn dots(values: &[(u32, Vec<f64>)], centers: &[f64], counts: &[f64]) -> Option<Series> {
    for upper in [true, false] {
        let mut stacks: Vec<Vec<(f64, u32)>> = vec![Vec::new(); centers.len()];
        for (row, value) in values {
            let above = centers.partition_point(|center| *center < value[0]);
            let nearest = match (above.checked_sub(1), centers.get(above)) {
                (Some(below), Some(center)) => {
                    let (down, up) = (value[0] - centers[below], center - value[0]);
                    let tie = (up - down).abs() <= 1e-9 * (up + down);
                    if if tie { upper } else { up < down } { above } else { below }
                }
                (Some(below), None) => below,
                (None, _) => 0,
            };
            stacks.get_mut(nearest)?.push((value[0], *row));
        }
        if stacks.iter().zip(counts).all(|(stack, count)| stack.len() as f64 == *count) {
            for stack in &mut stacks {
                stack.sort_by(|a, b| a.0.total_cmp(&b.0));
            }
            return Some(Series::Each(stacks.into_iter().flatten().map(|(_, row)| row).collect()));
        }
    }
    None
}

/// The variables of a graph of groups, in the order its views draw them: one graph of every
/// variable, or one a variable with its groups.
fn sets<'a, T>(rows: &'a [T], grouped: bool, variable: impl Fn(&'a T) -> &'a str) -> Vec<Vec<&'a T>> {
    if !grouped {
        return vec![rows.iter().collect()];
    }
    let mut seen = HashSet::new();
    let names: Vec<&str> = rows.iter().map(&variable).filter(|name| seen.insert(*name)).collect();
    names.into_iter().map(|name| rows.iter().filter(|row| variable(row) == name).collect()).collect()
}

/// The rows behind the points of a result's graphs: the result of `settings` on the worksheet as it
/// is now (the caller checks that its data have not changed).
pub fn rows(analysis: &str, settings: &Js, worksheet: &Worksheet, regional: Regional, natural: Natural, result: &AnalysisResult) -> Rows {
    let sheet = Sheet { worksheet, regional, natural };
    let mut out = Rows::default();
    match result {
        AnalysisResult::Scatterplot(result) => {
            let groups = sheet.groups(result.group_name.as_deref());
            for (plot, pair) in result.pairs.iter().enumerate() {
                let (Some(x), Some(y)) = (sheet.column(&pair.x.name), sheet.column(&pair.y.name)) else { continue };
                let rows = sheet.complete(&[x, y]);
                for (k, group) in pair.groups.iter().filter(|group| !group.x.is_empty()).enumerate() {
                    let rows = sheet.in_group(rows.clone(), groups.as_ref(), group.group.as_deref());
                    out.put(plot, k, matched(group.x.iter().zip(&group.y).map(|(x, y)| vec![*x, *y]), &rows));
                }
            }
        }
        AnalysisResult::MatrixPlot(result) => {
            let groups = sheet.groups(result.group_name.as_deref());
            let length = result.variables.first().map_or(0, |variable| variable.values.len());
            let rows: Vec<u32> = match &groups {
                Some(groups) => (0..groups.len()).filter(|&row| groups[row].is_some()).map(|row| row as u32).collect(),
                None => (0..length as u32).collect(),
            };
            let same = result.variables.iter().all(|variable| {
                let Some(column) = sheet.column(&variable.name) else { return false };
                let values = values_of(worksheet, column);
                rows.len() >= length
                    && rows.iter().zip(&variable.values).all(|(row, value)| values.get(*row as usize).and_then(finite) == *value)
            });
            out.put(0, 0, same.then_some(Series::Each(rows)));
        }
        AnalysisResult::BubblePlot(result) => {
            let columns: Option<Vec<usize>> =
                [&result.x.name, &result.y.name, &result.size.name].into_iter().map(|name| sheet.column(name)).collect();
            let Some(columns) = columns else { return out };
            let groups = sheet.groups(result.group_name.as_deref());
            let rows = sheet.complete(&columns);
            let sets: Vec<Option<usize>> =
                if result.group_name.is_some() { (0..result.group_names.len()).map(Some).collect() } else { vec![None] };
            for (k, group) in sets.into_iter().enumerate() {
                let rows = sheet.in_group(rows.clone(), groups.as_ref(), group.map(|g| result.group_names[g].as_str()));
                let points = result.points.iter().filter(|point| group.is_none() || point.group == group);
                out.put(0, k, matched(points.map(|p| vec![p.x, p.y, p.size]), &rows));
            }
        }
        AnalysisResult::Boxplot(result) | AnalysisResult::IndividualValue(result) => {
            let groups = sheet.groups(result.group_name.as_deref());
            for (plot, set) in sets(&result.rows, result.group_name.is_some(), |row| &row.variable).into_iter().enumerate() {
                for (k, row) in set.into_iter().enumerate() {
                    let Some(column) = sheet.column(&row.variable) else { continue };
                    let rows = sheet.in_group(sheet.complete(&[column]), groups.as_ref(), row.group.as_deref());
                    let points = row.values.as_ref().unwrap_or(&row.outliers);
                    out.put(plot, k, matched(points.iter().map(|v| vec![*v]), &rows));
                }
            }
        }
        AnalysisResult::IntervalPlot(result) => {
            let groups = sheet.groups(result.group_name.as_deref());
            for (plot, set) in sets(&result.rows, result.group_name.is_some(), |row| &row.variable).into_iter().enumerate() {
                for (k, row) in set.into_iter().enumerate() {
                    let (Some(column), Some(values)) = (sheet.column(&row.variable), &row.values) else { continue };
                    let rows = sheet.in_group(sheet.complete(&[column]), groups.as_ref(), row.group.as_deref());
                    out.put(plot, k, matched(values.iter().map(|v| vec![*v]), &rows));
                }
            }
        }
        AnalysisResult::Dotplot(result) => {
            let groups = sheet.groups(result.group_name.as_deref());
            for (plot, set) in sets(&result.rows, result.group_name.is_some(), |row| &row.variable).into_iter().enumerate() {
                for (k, row) in set.into_iter().filter(|row| row.n > 0.0).enumerate() {
                    let Some(column) = sheet.column(&row.variable) else { continue };
                    let rows = sheet.in_group(sheet.complete(&[column]), groups.as_ref(), row.group.as_deref());
                    out.put(plot, k, dots(&rows, &row.centers, &row.counts));
                }
            }
        }
        AnalysisResult::GraphicalSummary(result) => {
            for (plot, row) in result.rows.iter().enumerate() {
                let Some(column) = sheet.column(&row.name) else { continue };
                out.put(plot, 0, matched(row.outliers.iter().map(|v| vec![*v]), &sheet.complete(&[column])));
            }
        }
        AnalysisResult::TimeSeries(result) => {
            let sets: Vec<Vec<_>> =
                if result.overlay { vec![result.rows.iter().collect()] } else { result.rows.iter().map(|row| vec![row]).collect() };
            for (plot, set) in sets.into_iter().enumerate() {
                for (k, row) in set.into_iter().filter(|row| row.n > 0.0).enumerate() {
                    let Some(column) = sheet.column(&row.name) else { continue };
                    let values = values_of(worksheet, column);
                    let same = row.values.iter().enumerate().all(|(i, value)| values.get(i).and_then(finite) == *value);
                    out.put(plot, k, same.then(|| Series::Each((0..row.values.len() as u32).collect())));
                }
            }
        }
        AnalysisResult::ControlChart(result) => {
            for (plot, row) in result.rows.iter().enumerate() {
                out.put(plot, 0, runs(&row.rows));
            }
        }
        AnalysisResult::RunChart(result) => {
            for (plot, row) in result.rows.iter().enumerate() {
                out.put(plot, 0, runs(&row.rows));
            }
        }
        AnalysisResult::Chunky(result) => {
            for (plot, row) in result.rows.iter().enumerate() {
                out.put(plot, 0, runs(&row.rows));
            }
        }
        AnalysisResult::Capability(result) => {
            let Some(summary) = &result.summary else { return out };
            let subgroups = runs(&summary.row.rows);
            let column = sheet.column(&result.name);
            if let (Some(Series::Runs(subgroups)), Some(column)) = (&subgroups, column) {
                let rows = sheet.complete(&[column]);
                out.put(2, 0, matched(summary.sorted.iter().map(|v| vec![*v]), &rows));
                let start = summary.last.start.max(0.0) as usize;
                for (k, values) in summary.last.subgroups.iter().enumerate() {
                    let Some(&(first, last)) = subgroups.get(start + k) else { continue };
                    let rows: Vec<_> = rows.iter().filter(|(row, _)| (first..=last).contains(row)).cloned().collect();
                    out.put(1, k, matched(values.iter().map(|v| vec![*v]), &rows));
                }
            }
            out.put(0, 0, subgroups);
        }
        AnalysisResult::ProbabilityPlot(result) => {
            for (plot, column) in result.columns.iter().filter(|column| column.problem.is_none()).enumerate() {
                let Some(at) = sheet.column(&column.name) else { continue };
                out.put(plot, 0, matched(column.sorted.iter().map(|v| vec![*v]), &sheet.complete(&[at])));
            }
        }
        AnalysisResult::Normality(result) => {
            let Some(at) = sheet.column(&result.name) else { return out };
            out.put(0, 0, matched(result.sorted.iter().map(|v| vec![*v]), &sheet.complete(&[at])));
        }
        AnalysisResult::Test(result) => test_rows(analysis, settings, &sheet, result, &mut out),
        _ => {}
    }
    out
}

/// A "test" result's: the builder's own rows, where it keeps them, or the columns its settings name.
fn test_rows(analysis: &str, settings: &Js, sheet: &Sheet, result: &TestResult, out: &mut Rows) {
    let saved = settings;
    let Reading::Settings(settings) = read_settings(analysis, saved, sheet.worksheet) else { return };
    let column = |key: &str| number(get(Some(&settings), key)).filter(|c| *c >= 0.0).map(|c| c as usize);
    let columns = |keys: [&str; 2]| Some([column(keys[0])?, column(keys[1])?]);

    for (k, plot) in result.parallels.iter().enumerate() {
        let rows: Vec<u32> = plot.lines.iter().map(|line| line.row as u32 - 1).collect();
        out.put(PARALLELS + k, 0, Some(Series::Each(rows)));
    }
    // P11: maps of points carry their rows.
    for (k, map) in result.point_maps.iter().enumerate() {
        for (series, set) in map.sets.iter().enumerate() {
            out.put(POINT_MAPS + k, series, set.rows.as_ref().map(|rows| Series::Each(rows.iter().map(|row| *row as u32 - 1).collect())));
        }
    }
    for (k, chart) in result.zones.iter().enumerate() {
        out.put(ZONES + k, 0, Some(Series::Each((0..chart.values.len() as u32).collect())));
    }
    for (k, plot) in result.wafers.iter().enumerate() {
        let Some(at) = columns(["x", "y"]) else { continue };
        let wafers = column("wafer").and_then(|c| group_index(sheet.worksheet, Some(c), sheet.regional, sheet.natural));
        let of = |row: u32| {
            let wafers = wafers.as_ref()?;
            Some(wafers.labels[wafers.of.get(row as usize).copied().flatten()?].clone())
        };
        let alone = plot.maps.len() == 1;
        let mut places: HashMap<(Option<String>, Vec<u64>), Vec<u32>> = HashMap::new();
        for (row, values) in sheet.complete(&at) {
            places.entry((of(row), bits(&values))).or_default().push(row);
            places.entry((None, bits(&values))).or_default().push(row);
        }
        for (series, map) in plot.maps.iter().enumerate() {
            let name = (wafers.is_some() && !(alone && map.name.is_empty())).then(|| map.name.clone());
            let sites = map.sites.iter().map(|&(x, y, ..)| {
                let at = bits(&[x, y]);
                let mut rows = places.get(&(name.clone(), at.clone())).or_else(|| places.get(&(None, at))).cloned().unwrap_or_default();
                rows.dedup();
                rows
            });
            out.put(WAFERS + k, series, Some(Series::Any(sites.collect())));
        }
    }

    let curves = result.curves.iter().any(|curve| [&DATA_CURVES[..4], &FITTED_CURVES].concat().contains(&curve.title.key.as_str()));
    let run = if curves || (!result.charts.is_empty() && control_command(&result.command)) {
        rerun(analysis, saved, sheet.worksheet, sheet.regional, sheet.natural).ok()
    } else {
        None
    };
    let (mut meta, mut input) = (Value::Null, Value::Null);
    if let Some(Rerun::Run(run)) = run {
        (meta, input) = (run.meta, run.input);
    }
    // A control chart's subgroups.
    let subgroups: Option<Vec<(f64, f64)>> =
        meta["rows"].as_array().and_then(|rows| rows.iter().map(|pair| Some((pair.get(0)?.as_f64()?, pair.get(1)?.as_f64()?))).collect());
    for (k, chart) in result.charts.iter().enumerate() {
        if let Some(rows) = subgroups.as_ref().filter(|rows| rows.len() == chart.points.len()) {
            out.put(CHARTS + k, 0, runs(rows));
        }
    }
    // The rows a model was fitted to, in order, and its residuals against that order.
    let observed: Option<Vec<u32>> =
        input["rows"].as_array().and_then(|rows| rows.iter().map(|row| Some(row.as_u64()?.checked_sub(1)? as u32)).collect());
    // P11: ARIMA's series runs without a gap from its column's first value.
    let observed = observed.or_else(|| {
        let values = meta["values"].as_array().filter(|_| result.command.ends_with("arima"))?;
        Some((values.iter().position(|value| !value.is_null())? as u32..values.len() as u32).collect())
    });
    let order: Vec<(u32, Vec<f64>)> = match (&observed, result.curves.iter().find(|curve| curve.title.key == "regOrderTitle")) {
        (Some(observed), Some(curve)) => {
            curve.marks.iter().filter_map(|(i, residual)| Some((*observed.get((*i - 1.0) as usize)?, vec![*residual]))).collect()
        }
        _ => Vec::new(),
    };
    for (k, curve) in result.curves.iter().enumerate() {
        let xy = || curve.marks.iter().map(|(x, y)| vec![*x, *y]);
        let rows = match curve.title.key.as_str() {
            // The values stand at their row's number.
            _ if over_time(curve) => {
                Some(Series::Each(curve.marks.iter().map(|(x, _)| if *x >= 1.0 { *x as u32 - 1 } else { u32::MAX }).collect()))
            }
            key if key == "regTitle" || FITTED_CURVES.contains(&key) => {
                observed.clone().filter(|rows| rows.len() == curve.marks.len()).map(Series::Each)
            }
            "regNormalTitle" => matched(curve.marks.iter().map(|(x, _)| vec![*x]), &order),
            "regVersusFitsTitle" | "regOrderTitle" if order.len() == curve.marks.len() => {
                Some(Series::Each(order.iter().map(|(row, _)| *row).collect()))
            }
            // Its marks are each reference and bias, whose own rounding differs: the rows in order.
            "gageLinTitle" => columns(["reference", "column"])
                .map(|at| sheet.complete(&at))
                .filter(|rows| rows.len() == curve.marks.len() && rows.iter().zip(&curve.marks).all(|((_, v), (x, _))| v[0] == *x))
                .map(|rows| Series::Each(rows.into_iter().map(|(row, _)| row).collect())),
            "gageT1Title" => column("column").and_then(|c| matched(curve.marks.iter().map(|(_, y)| vec![*y]), &sheet.complete(&[c]))),
            "mgTitle" => columns(["first", "second"]).and_then(|at| matched(xy(), &sheet.complete(&at))),
            "tpTitle" => columns(["x", "y"]).and_then(|at| matched(xy(), &sheet.complete(&at))),
            "pcaScoreTitle" | "fanScoreTitle" => array(get(Some(&settings), "columns"))
                .map(|items| items.iter().filter_map(|item| number(Some(item)).map(|c| c as usize)).collect::<Vec<_>>())
                .map(|columns| sheet.complete(&columns))
                .filter(|rows| rows.len() == curve.marks.len())
                .map(|rows| Series::Each(rows.into_iter().map(|(row, _)| row).collect())),
            _ => None,
        };
        out.put(CURVES + k, 0, rows);
    }
}
