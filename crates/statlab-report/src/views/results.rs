//! The results the views show, as the engine gives them and project files keep them: v1's result
//! types (`src/analyses/types.ts`'s `AnalysisResult` and the `*Result.ts` files it gathers), read
//! from JSON. Numbers are `f64` as in JavaScript, `None` where v1 has null; positions in a list
//! (points, stages, groups) are `usize`. Choices v1 types as string unions stay strings, compared
//! as v1 compares them.

use serde::de::Error as _;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use std::collections::HashMap;

/// A statistic by name, as v1's `Record<Statistic, number | null>`.
pub type Stats = HashMap<String, Option<f64>>;

/// A `Stats` read as v1's views read one: by name, so a value that is neither a number nor null
/// (under a name v1's checks let through, which no view asks for) is left out rather than refused.
fn lenient_stats<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Stats, D::Error> {
    let map = serde_json::Map::<String, Value>::deserialize(deserializer)?;
    Ok(map
        .into_iter()
        .filter_map(|(name, value)| match value {
            Value::Null => Some((name, None)),
            Value::Number(number) => number.as_f64().map(|x| (name, Some(x))),
            _ => None,
        })
        .collect())
}

/// The capability indices' intervals, read leniently as `lenient_stats`: an entry that is not two
/// ends or null is left out, and so is the whole when it is not an object, as v1's
/// `intervals?.[name]` finds nothing in it.
fn lenient_intervals<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<HashMap<String, Option<Interval>>>, D::Error> {
    Ok(match Option::<Value>::deserialize(deserializer)? {
        Some(Value::Object(map)) => {
            Some(map.into_iter().filter_map(|(name, value)| Option::<Interval>::deserialize(value).ok().map(|ends| (name, ends))).collect())
        }
        _ => None,
    })
}

/// `stats[name]`: null, or missing, is `None`.
pub fn stat(stats: &Stats, name: &str) -> Option<f64> {
    stats.get(name).copied().flatten()
}

/// What an analysis gives back, ready to show (`AnalysisResult`), told apart by its `kind`. It is
/// read by hand rather than with serde's `tag = "kind"`, whose buffered reading doubled the
/// WebAssembly's code for every result type.
#[derive(Clone, Debug)]
pub enum AnalysisResult {
    Descriptive(DescriptiveResult),
    GraphicalSummary(GraphicalSummaryResult),
    Normality(NormalityResult),
    MeansTest(MeansTestResult),
    /// Boxed, being far larger than the others.
    Test(Box<TestResult>),
    Histogram(HistogramResult),
    Boxplot(GroupedResult),
    IndividualValue(GroupedResult),
    TimeSeries(TimeSeriesResult),
    ControlChart(ControlChartResult),
    Capability(Box<CapabilityResult>),
    RunChart(RunChartResult),
    Pareto(ParetoResult),
    CauseEffect(CauseEffectResult),
    Chunky(ChunkyResult),
    ProbabilityPlot(ProbabilityPlotResult),
    DistributionPlot(DistributionPlotResult),
    Dotplot(DotplotResult),
    IntervalPlot(IntervalPlotResult),
    Scatterplot(ScatterplotResult),
    MatrixPlot(MatrixPlotResult),
    BubblePlot(BubblePlotResult),
    BarChart(BarChartResult),
    PieChart(PieChartResult),
}

fn read<T: for<'de> Deserialize<'de>>(value: &Value) -> Result<T, String> {
    T::deserialize(value).map_err(|error| error.to_string())
}

impl AnalysisResult {
    /// The result in `value`, by its `kind`.
    pub fn from_value(value: &Value) -> Result<AnalysisResult, String> {
        let kind = value.get("kind").and_then(Value::as_str).ok_or("missing field `kind`")?;
        Ok(match kind {
            "descriptive" => AnalysisResult::Descriptive(read(value)?),
            "graphical-summary" => AnalysisResult::GraphicalSummary(read(value)?),
            "normality" => AnalysisResult::Normality(read(value)?),
            "means-test" => AnalysisResult::MeansTest(read(value)?),
            "test" => {
                let result: TestResult = read(value)?;
                if !super::test_result::known(&result) {
                    return Err("a message names no known text".to_owned());
                }
                AnalysisResult::Test(Box::new(result))
            }
            "histogram" => AnalysisResult::Histogram(read(value)?),
            "boxplot" => AnalysisResult::Boxplot(read(value)?),
            "individual-value" => AnalysisResult::IndividualValue(read(value)?),
            "time-series" => AnalysisResult::TimeSeries(read(value)?),
            "control-chart" => AnalysisResult::ControlChart(read(value)?),
            "capability" => AnalysisResult::Capability(Box::new(read(value)?)),
            "run-chart" => AnalysisResult::RunChart(read(value)?),
            "pareto" => AnalysisResult::Pareto(read(value)?),
            "cause-effect" => AnalysisResult::CauseEffect(read(value)?),
            "chunky" => AnalysisResult::Chunky(read(value)?),
            "probability-plot" => AnalysisResult::ProbabilityPlot(read(value)?),
            "distribution-plot" => AnalysisResult::DistributionPlot(read(value)?),
            "dotplot" => AnalysisResult::Dotplot(read(value)?),
            "interval-plot" => AnalysisResult::IntervalPlot(read(value)?),
            "scatterplot" => AnalysisResult::Scatterplot(read(value)?),
            "matrix-plot" => AnalysisResult::MatrixPlot(read(value)?),
            "bubble-plot" => AnalysisResult::BubblePlot(read(value)?),
            "bar-chart" => AnalysisResult::BarChart(read(value)?),
            "pie-chart" => AnalysisResult::PieChart(read(value)?),
            other => return Err(format!("unknown variant `{other}`")),
        })
    }
}

impl<'de> Deserialize<'de> for AnalysisResult {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        AnalysisResult::from_value(&Value::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

// ---- Descriptive statistics, graphical summary, normality test ----

#[derive(Clone, Debug, Deserialize)]
pub struct DescriptiveRow {
    pub name: String,
    pub decimals: f64,
    #[serde(deserialize_with = "lenient_stats")]
    pub stats: Stats,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DescriptiveResult {
    pub rows: Vec<DescriptiveRow>,
}

/// A p-value, or its bound: `<` 0.005, `>` 0.100 (`PValue`, and capability's `PBound`).
#[derive(Clone, Debug, Deserialize)]
pub struct PValue {
    pub value: f64,
    pub bound: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Bins {
    pub edges: Vec<f64>,
    pub counts: Vec<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SummaryRow {
    pub name: String,
    pub decimals: f64,
    #[serde(deserialize_with = "lenient_stats")]
    pub stats: Stats,
    pub p: Option<PValue>,
    pub outliers: Vec<f64>,
    pub bins: Bins,
}

#[derive(Clone, Debug, Deserialize)]
pub struct GraphicalSummaryResult {
    pub confidence: f64,
    pub rows: Vec<SummaryRow>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct NormalityResult {
    pub test: String,
    pub name: String,
    pub decimals: f64,
    pub n: f64,
    pub missing: f64,
    pub mean: Option<f64>,
    pub stdev: Option<f64>,
    pub statistic: Option<f64>,
    pub p: Option<PValue>,
    pub sorted: Vec<f64>,
    pub percent: Vec<f64>,
}

// ---- Tests of means ----

/// A sample's statistics; a row named null is the paired differences.
#[derive(Clone, Debug, Deserialize)]
pub struct MeansTestRow {
    pub name: Option<String>,
    pub n: f64,
    pub missing: Option<f64>,
    pub mean: Option<f64>,
    pub stdev: Option<f64>,
    pub se: Option<f64>,
}

/// An estimate with its interval (an end null for a one-sided alternative) and its test.
#[derive(Clone, Debug, Deserialize)]
pub struct MeansTestEstimate {
    pub name: Option<String>,
    pub estimate: Option<f64>,
    pub se: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub statistic: Option<f64>,
    pub df: Option<f64>,
    pub p: Option<f64>,
}

/// 1-sample Z, 1-sample t, 2-sample t or Paired t.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeansTestResult {
    pub test: String,
    pub names: Vec<String>,
    pub summarized: bool,
    pub decimals: f64,
    pub hypothesized: Option<f64>,
    pub alternative: String,
    pub level: f64,
    pub sigma: Option<f64>,
    pub pooled: bool,
    pub rows: Vec<MeansTestRow>,
    pub estimates: Vec<MeansTestEstimate>,
    #[serde(rename = "pooledStDev")]
    pub pooled_stdev: Option<f64>,
    pub missing_pairs: Option<f64>,
}

// ---- P2's tests (`kind: "test"`, `views/test_result.rs`) ----

/// A message: a text by its key, with its values (texts, nested messages, or `{ f, v }` numbers).
#[derive(Clone, Debug, Deserialize)]
pub struct TestMessage {
    pub key: String,
    #[serde(default)]
    pub values: serde_json::Map<String, Value>,
}

/// A table: its caption, each column's heading, meaning and format, and its rows of cells.
#[derive(Clone, Debug, Deserialize)]
pub struct TestTable {
    pub caption: TestMessage,
    pub head: Vec<TestMessage>,
    pub titles: Vec<Option<TestMessage>>,
    pub formats: Vec<String>,
    pub rows: Vec<Vec<Value>>,
}

/// A decision chart: a point per label against a center line and its limits (the analysis of means).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestChart {
    pub title: TestMessage,
    pub x_title: TestMessage,
    pub y_title: TestMessage,
    pub labels: Vec<String>,
    pub points: Vec<Option<f64>>,
    pub center: f64,
    pub lower: Vec<Option<f64>>,
    pub upper: Vec<Option<f64>>,
    /// The chart's key, where it is not the analysis of means' (a control chart's).
    #[serde(default)]
    pub key: Option<TestMessage>,
    /// The names of the upper limit, the center line and the lower limit, where they are not the
    /// analysis of means' decision limits.
    #[serde(default)]
    pub lines: Option<[TestMessage; 3]>,
}

/// A line of means across a panel's levels (a level of the interaction plot's second factor).
#[derive(Clone, Debug, Deserialize)]
pub struct MeansLine {
    pub name: Option<String>,
    pub values: Vec<Option<f64>>,
}

/// A panel of a plot of means: a factor's levels along the bottom and a line or more of means.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeansPanel {
    pub title: TestMessage,
    pub x_title: TestMessage,
    pub labels: Vec<String>,
    pub series: Vec<MeansLine>,
}

/// A plot of means (the main effects and interaction plots): panels on one vertical axis, with a
/// reference line at the overall mean.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeansPlot {
    pub title: TestMessage,
    pub y_title: TestMessage,
    pub reference: Option<f64>,
    pub panels: Vec<MeansPanel>,
}

/// A curve's name: a text (a power curve's sample size) or a message in the reader's language.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum CurveName {
    Text(String),
    Message(TestMessage),
}

/// A line of a curve plot: its name (a power curve's sample size) and its points, a y missing
/// where the line breaks; drawn dashed or in another line's color where it says so.
#[derive(Clone, Debug, Deserialize)]
pub struct CurveLine {
    pub name: CurveName,
    pub xs: Vec<f64>,
    pub ys: Vec<Option<f64>>,
    #[serde(default)]
    pub dashed: bool,
    #[serde(default)]
    pub color: Option<usize>,
}

/// A plot of curves on numeric axes (the power curves), with the table's points marked on them;
/// with `fitY` its vertical axis fits the data, and `reference` draws a dashed level across it.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurvePlot {
    pub title: TestMessage,
    pub x_title: TestMessage,
    pub y_title: TestMessage,
    pub series: Vec<CurveLine>,
    pub marks: Vec<(f64, f64)>,
    #[serde(default)]
    pub fit_y: bool,
    #[serde(default)]
    pub reference: Option<f64>,
    #[serde(default)]
    pub reference_name: Option<TestMessage>,
    /// What the plot shows, under it; a power curve's key when left out.
    #[serde(default)]
    pub key: Option<TestMessage>,
}

/// A vertical line on a histogram at a named value (the observed statistic, an interval's end).
#[derive(Clone, Debug, Deserialize)]
pub struct HistogramLine {
    pub at: f64,
    pub name: TestMessage,
}

/// A histogram of resampled statistics (bootstrapping and the randomization test).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestHistogram {
    pub title: TestMessage,
    pub x_title: TestMessage,
    pub y_title: TestMessage,
    pub edges: Vec<f64>,
    pub counts: Vec<f64>,
    #[serde(default)]
    pub lines: Vec<HistogramLine>,
    /// A fitted distribution's curve, as (x, count per bar) points.
    #[serde(default)]
    pub curve: Vec<[f64; 2]>,
    /// What the bars count, when not resampled statistics.
    #[serde(default)]
    pub key: Option<TestMessage>,
}

/// A series of clustered bars: its name and a value (or a gap) in each category.
#[derive(Clone, Debug, Deserialize)]
pub struct BarSeries {
    pub name: TestMessage,
    pub values: Vec<Option<f64>>,
}

/// A chart of clustered bars (the components of variation of a gage study).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestBars {
    pub title: TestMessage,
    pub y_title: TestMessage,
    pub categories: Vec<TestMessage>,
    pub series: Vec<BarSeries>,
}

/// A Pre-Control chart (P5): the readings in order with their zones, the limits and pre-control
/// lines the zones have, where production started and the readings that brought a signal.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZonesChart {
    pub title: TestMessage,
    pub x_title: TestMessage,
    pub y_title: TestMessage,
    pub key: TestMessage,
    /// The zones' names: green, yellow and red.
    pub names: Vec<TestMessage>,
    /// The lines' names: the lower limit, the lower and upper pre-control lines, the upper limit.
    pub lines: Vec<TestMessage>,
    pub values: Vec<Option<f64>>,
    pub zones: Vec<Option<String>>,
    #[serde(default)]
    pub lsl: Option<f64>,
    #[serde(default)]
    pub usl: Option<f64>,
    #[serde(default)]
    pub lower_line: Option<f64>,
    #[serde(default)]
    pub upper_line: Option<f64>,
    #[serde(default)]
    pub qualified: Vec<usize>,
    #[serde(default)]
    pub signals: Vec<usize>,
}

/// A correlogram (P9): the autocorrelation, partial autocorrelation or cross correlation at each
/// lag with its limits.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorrelogramChart {
    pub title: TestMessage,
    pub x_title: TestMessage,
    pub y_title: TestMessage,
    pub key: TestMessage,
    pub limit_line: TestMessage,
    pub lags: Vec<f64>,
    pub values: Vec<Option<f64>>,
    pub limits: Vec<f64>,
}

/// A graph of life data: one panel, or several two to a row, each with its series.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LifePlot {
    pub title: TestMessage,
    pub key: TestMessage,
    pub panels: Vec<LifePlotPanel>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LifePlotPanel {
    pub title: Option<TestMessage>,
    pub x_title: TestMessage,
    pub y_title: TestMessage,
    /// A distribution's scale ("smallest", "largest", "normal" or "logistic"), "percent" or "linear".
    pub scale: String,
    pub log: bool,
    pub series: Vec<LifePlotSeries>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LifePlotSeries {
    pub name: TestMessage,
    pub color: usize,
    pub points: Vec<(f64, f64)>,
    pub steps: Vec<(f64, f64)>,
    pub running: Vec<f64>,
    pub line: Option<LifePlotLine>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LifePlotLine {
    pub at: Vec<f64>,
    pub value: Vec<Option<f64>>,
    pub lower: Vec<Option<f64>>,
    pub upper: Vec<Option<f64>>,
}

/// An effects plot of a factorial design: a Pareto chart of the effects' sizes, or the effects
/// against their normal or half-normal scores, with the significant ones marked.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectsPlot {
    pub title: TestMessage,
    pub x_title: TestMessage,
    pub y_title: TestMessage,
    /// "pareto", "normal" or "halfNormal".
    pub kind: String,
    pub labels: Vec<String>,
    pub values: Vec<f64>,
    #[serde(default)]
    pub scores: Vec<f64>,
    pub significant: Vec<bool>,
    #[serde(default)]
    pub reference: Option<f64>,
    #[serde(default)]
    pub reference_name: Option<TestMessage>,
    /// The line of effects of pure noise, value = scale × score.
    #[serde(default)]
    pub scale: Option<f64>,
    pub key: TestMessage,
}

/// A contour plot, 3D surface plot or 3D wireframe plot of a grid of Z over X and Y (P7).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfacePlot {
    pub title: TestMessage,
    pub x_title: TestMessage,
    pub y_title: TestMessage,
    pub z_title: TestMessage,
    /// "contour", "surface" or "wireframe".
    pub kind: String,
    pub xs: Vec<f64>,
    pub ys: Vec<f64>,
    /// z[j][i] at (xs[i], ys[j]).
    pub z: Vec<Vec<f64>>,
    #[serde(default)]
    pub levels: Vec<f64>,
    /// The rows an interpolated grid was spread from, each (x, y, z).
    #[serde(default)]
    pub points: Vec<[f64; 3]>,
    pub key: TestMessage,
}

/// The concentration chart's map of counts over a grid of cells (P5).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeatmapPlot {
    pub title: TestMessage,
    pub x_title: TestMessage,
    pub y_title: TestMessage,
    pub key_title: TestMessage,
    pub x_edges: Vec<f64>,
    pub y_edges: Vec<f64>,
    /// counts[j][i]: the cell in column i and row j, row 0 at the bottom.
    pub counts: Vec<Vec<f64>>,
    pub key: TestMessage,
}

/// A map of categories (P10): the heatmap ("table") or the correlogram ("square" or "triangle"),
/// values[i][j] for row i from the top and column j from the left, in the order drawn.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryMap {
    pub kind: String,
    pub title: TestMessage,
    pub row_title: TestMessage,
    pub column_title: TestMessage,
    pub key_title: TestMessage,
    pub rows: Vec<String>,
    pub columns: Vec<String>,
    pub values: Vec<Vec<Option<f64>>>,
    pub format: String,
    /// Whether the values are written in the cells when they fit.
    pub show: bool,
    /// How many rows of data each cell rests on.
    #[serde(default)]
    pub counts: Option<Vec<Vec<f64>>>,
    #[serde(default)]
    pub p: Option<Vec<Vec<Option<f64>>>>,
    #[serde(default)]
    pub bold: Option<Vec<Vec<bool>>>,
    /// The cells marked with a dot in the corner.
    #[serde(default)]
    pub dots: Option<Vec<Vec<bool>>>,
    /// The breaks between the bands of color.
    pub breaks: Vec<f64>,
    pub diverging: bool,
    pub key: TestMessage,
}

/// An axis of a parallel coordinates plot (P10) and the values at its ends.
#[derive(Clone, Debug, Deserialize)]
pub struct ParallelAxisData {
    pub name: String,
    pub bottom: f64,
    pub top: f64,
}

/// A row of a parallel coordinates plot: its place on each axis from 0 to 1, none where it has no value.
#[derive(Clone, Debug, Deserialize)]
pub struct ParallelRow {
    pub row: f64,
    pub group: usize,
    pub at: Vec<Option<f64>>,
}

/// A parallel coordinates plot (P10).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParallelPlot {
    pub title: TestMessage,
    pub axes: Vec<ParallelAxisData>,
    pub group_title: String,
    pub groups: Vec<String>,
    #[serde(default)]
    pub top: Option<usize>,
    pub lines: Vec<ParallelRow>,
    pub key: TestMessage,
}

/// A binned scatterplot (P10): each bin's centre and count.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BinnedPlot {
    pub title: TestMessage,
    pub x_title: TestMessage,
    pub y_title: TestMessage,
    pub key_title: TestMessage,
    pub hexagons: bool,
    pub log: bool,
    pub x_width: f64,
    pub y_width: f64,
    pub cells: Vec<(f64, f64, f64)>,
    #[serde(default)]
    pub line: Option<(f64, f64)>,
    pub means: Vec<(f64, f64, Option<f64>)>,
    pub key: TestMessage,
}

/// A map of a wafer plot: its sites (x, y, value, code, left out by the edge) and its shading.
#[derive(Clone, Debug, Deserialize)]
pub struct WaferMapData {
    pub name: String,
    pub sites: Vec<(f64, f64, f64, Option<usize>, bool)>,
    pub shading: Vec<Vec<f64>>,
}

/// A wafer plot (P10): one map or several, on one scale of color.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WaferPlot {
    pub title: TestMessage,
    pub key_title: TestMessage,
    pub diameter: f64,
    pub exclusion: f64,
    pub notch: String,
    /// "sequential", "diverging" or "codes".
    pub kind: String,
    pub low: f64,
    pub high: f64,
    #[serde(default)]
    pub target: Option<f64>,
    pub codes: Vec<String>,
    pub passes: Vec<bool>,
    /// How a site's value is written.
    pub format: String,
    pub maps: Vec<WaferMapData>,
    pub key: TestMessage,
}

/// A set of points of a map: its name, a message or a text, its points, and beside them their names or
/// the worksheet's rows they are (1 for the first).
#[derive(Clone, Debug, Deserialize)]
pub struct PointSet {
    pub name: CurveName,
    pub points: Vec<(f64, f64)>,
    #[serde(default)]
    pub names: Option<Vec<String>>,
    #[serde(default)]
    pub rows: Option<Vec<f64>>,
}

/// A map of points (P11): a correspondence analysis's rows and columns, or the rows of each group on
/// the discriminant axes.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PointMap {
    pub title: TestMessage,
    pub x_title: TestMessage,
    pub y_title: TestMessage,
    /// One scale for both axes.
    pub square: bool,
    /// The line where both coordinates are the same (P12's predictions against their values), rather
    /// than the lines at 0.
    #[serde(default)]
    pub diagonal: bool,
    pub sets: Vec<PointSet>,
    pub key: TestMessage,
}

/// A node of a decision tree's outline (P12): the node it hangs from, the answer that leads to it,
/// its rows and prediction, and its classes' shares or its mean's place among the others.
#[derive(Clone, Debug, Deserialize)]
pub struct OutlineNode {
    #[serde(default)]
    pub parent: Option<usize>,
    pub test: TestMessage,
    pub says: TestMessage,
    /// The leaves folded under it, when there are any.
    #[serde(default)]
    pub note: Option<TestMessage>,
    pub leaf: bool,
    #[serde(default)]
    pub shares: Option<Vec<f64>>,
    #[serde(default)]
    pub at: Option<f64>,
}

/// A decision tree drawn as an outline (P12), each node after its parent, depth first.
#[derive(Clone, Debug, Deserialize)]
pub struct Outline {
    pub title: TestMessage,
    pub classes: Vec<String>,
    pub nodes: Vec<OutlineNode>,
    pub key: TestMessage,
}

/// The Graph builder's picture (P10): one kind of picture in as many as 24 panels. The words are
/// messages, X's labels and the colors' names texts; a group stands at its places among them.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuilderPlot {
    pub kind: String,
    pub title: TestMessage,
    #[serde(default)]
    pub x_title: Option<TestMessage>,
    #[serde(default)]
    pub color_title: Option<TestMessage>,
    #[serde(default)]
    pub size_title: Option<TestMessage>,
    pub labels: Vec<String>,
    /// X's labels as messages, in place of `labels`, where StatLab names them itself (P12's model
    /// comparison).
    #[serde(default)]
    pub label_names: Vec<TestMessage>,
    pub colors: Vec<String>,
    pub shared: bool,
    pub connect: bool,
    pub means: bool,
    pub fit: bool,
    /// What a series' axis shows at some of its rows.
    #[serde(default)]
    pub ticks: Option<Vec<(f64, String)>>,
    #[serde(default)]
    pub length: f64,
    pub panels: Vec<BuilderPanel>,
    pub key: TestMessage,
}

/// One panel: its Y column's place, name and format, and its groups.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuilderPanel {
    #[serde(default)]
    pub title: Option<TestMessage>,
    pub y_title: TestMessage,
    pub y: usize,
    /// How its values are written.
    pub format: String,
    #[serde(default)]
    pub edges: Vec<f64>,
    #[serde(default)]
    pub width: f64,
    #[serde(default)]
    pub breaks: Vec<f64>,
    pub groups: Vec<crate::charts::panels::PanelGroup>,
}

/// A dendrogram (P9's cluster analyses): the items' names in the order drawn, each join's two
/// nodes (the items by place, then the joins in order) and height, each item's final cluster and
/// the height of the cut into them.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DendrogramPlot {
    pub title: TestMessage,
    pub y_title: TestMessage,
    pub labels: Vec<String>,
    pub joins: Vec<(usize, usize, f64)>,
    #[serde(default)]
    pub groups: Vec<usize>,
    #[serde(default)]
    pub cut: Option<f64>,
    pub key: TestMessage,
}

/// Probability plots up to four to a graph (P11's distribution identification and Johnson
/// transformation).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FitPanels {
    pub title: TestMessage,
    pub y_title: TestMessage,
    pub key: TestMessage,
    /// The percent each point stands for.
    pub shares: Vec<f64>,
    pub plots: Vec<FitPlot>,
}

/// One of them: the values and their places on the distribution's scale, its line with its limits
/// at given places, and the percents marked with theirs.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FitPlot {
    pub title: TestMessage,
    pub note: TestMessage,
    pub x_title: TestMessage,
    pub log: bool,
    pub xs: Vec<f64>,
    pub scores: Vec<f64>,
    pub heights: Vec<f64>,
    pub line: Vec<Option<f64>>,
    pub lower: Vec<Option<f64>>,
    pub upper: Vec<Option<f64>>,
    pub ticks: Vec<(f64, f64)>,
}

/// A label under a chart of variation: its text and the first and last slot it spans.
#[derive(Clone, Debug, Deserialize)]
pub struct VariationSpan {
    pub text: String,
    pub from: usize,
    pub to: usize,
}

/// A row of labels under a chart of variation: a factor's name and its levels.
#[derive(Clone, Debug, Deserialize)]
pub struct VariationRow {
    pub name: String,
    pub labels: Vec<VariationSpan>,
}

/// A line of a chart of variation at fractional slots, a y missing where it breaks.
#[derive(Clone, Debug, Deserialize)]
pub struct VariationLine {
    #[serde(default)]
    pub name: Option<TestMessage>,
    pub xs: Vec<f64>,
    pub ys: Vec<Option<f64>>,
    #[serde(default)]
    pub color: Option<usize>,
    #[serde(default)]
    pub dashed: bool,
    #[serde(default)]
    pub marks: bool,
}

/// The lower panel of a chart of variation (the variability chart's standard deviations).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VariationPanel {
    pub y_title: TestMessage,
    pub lines: Vec<VariationLine>,
    #[serde(default)]
    pub reference: Option<f64>,
    /// The reference line's name; "Overall mean" when left out.
    #[serde(default)]
    pub reference_name: Option<TestMessage>,
}

/// A chart of variation by nested or crossed factors (P5's multi-vari and variability charts):
/// a slot for each combination of levels, every value as a dot, lines of centers across the
/// slots, the levels in rows under the axis, and an optional lower panel.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VariationPlot {
    pub title: TestMessage,
    pub y_title: TestMessage,
    pub slots: usize,
    pub rows: Vec<VariationRow>,
    #[serde(default)]
    pub points: Vec<Vec<f64>>,
    pub lines: Vec<VariationLine>,
    #[serde(default)]
    pub reference: Option<f64>,
    /// The reference line's name; "Overall mean" when left out.
    #[serde(default)]
    pub reference_name: Option<TestMessage>,
    #[serde(default)]
    pub lower: Option<VariationPanel>,
}

/// A series of a stress plot (P11): a line, solid or dashed, or points, filled or open, with its
/// limits if it has them, and the place of its color.
#[derive(Clone, Debug, Deserialize)]
pub struct StressLine {
    pub name: CurveName,
    /// "line", "dashed", "points" or "open".
    pub mark: String,
    pub color: usize,
    pub xs: Vec<f64>,
    pub ys: Vec<Option<f64>>,
    #[serde(default)]
    pub lower: Vec<Option<f64>>,
    #[serde(default)]
    pub upper: Vec<Option<f64>>,
}

/// A stress plot (P11): lives, strengths or chances against a stress or a distribution's scale, on
/// the scales `charts/stress_plot.rs` names, with dashed guides at named stresses.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StressPlot {
    pub title: TestMessage,
    pub x_title: TestMessage,
    pub y_title: TestMessage,
    pub key: TestMessage,
    pub x: String,
    pub y: String,
    pub series: Vec<StressLine>,
    #[serde(default)]
    pub guides: Vec<HistogramLine>,
}

/// A test's result: its tables, its charts, its reading and its glossary.
#[derive(Clone, Debug, Deserialize)]
pub struct TestResult {
    pub command: String,
    pub decimals: f64,
    pub tables: Vec<TestTable>,
    #[serde(default)]
    pub charts: Vec<TestChart>,
    #[serde(default)]
    pub plots: Vec<MeansPlot>,
    #[serde(default)]
    pub curves: Vec<CurvePlot>,
    #[serde(default)]
    pub histograms: Vec<TestHistogram>,
    #[serde(default)]
    pub bars: Vec<TestBars>,
    #[serde(default)]
    pub effects: Vec<EffectsPlot>,
    #[serde(default)]
    pub surfaces: Vec<SurfacePlot>,
    /// Charts of variation by nested or crossed factors (P5).
    #[serde(default)]
    pub variation: Vec<VariationPlot>,
    #[serde(default)]
    pub heatmaps: Vec<HeatmapPlot>,
    /// Maps of categories: the heatmap and the correlogram (P10).
    #[serde(default)]
    pub maps: Vec<CategoryMap>,
    /// The Graph builder's picture.
    #[serde(default)]
    pub panels: Vec<BuilderPlot>,
    /// Dendrograms of hierarchical clusterings (P9).
    #[serde(default)]
    pub dendrograms: Vec<DendrogramPlot>,
    /// Probability plots four to a graph (P11).
    #[serde(default)]
    pub fits: Vec<FitPanels>,
    #[serde(default)]
    pub zones: Vec<ZonesChart>,
    /// Parallel coordinates, binned scatter and wafer plots (P10).
    #[serde(default)]
    pub parallels: Vec<ParallelPlot>,
    #[serde(default)]
    pub binned: Vec<BinnedPlot>,
    #[serde(default)]
    pub wafers: Vec<WaferPlot>,
    /// Maps of points (P11): correspondence and discriminant analysis.
    #[serde(default, rename = "pointMaps")]
    pub point_maps: Vec<PointMap>,
    /// Decision trees (P12).
    #[serde(default)]
    pub outlines: Vec<Outline>,
    /// Correlograms (P9).
    #[serde(default)]
    pub correlograms: Vec<CorrelogramChart>,
    /// Graphs of life data (P11).
    #[serde(default)]
    pub lives: Vec<LifePlot>,
    /// Stress plots (P11).
    #[serde(default, rename = "stressPlots")]
    pub stress_plots: Vec<StressPlot>,
    pub readings: Vec<TestMessage>,
    pub glossary: Vec<(TestMessage, TestMessage)>,
    /// In plain words, a paragraph a message (none in results saved before P3).
    #[serde(default)]
    pub plain: Vec<TestMessage>,
    /// The details after the reading: method, assumptions, formulas and reference, a paragraph a message.
    #[serde(default)]
    pub details: Vec<TestMessage>,
}

// ---- Histogram, boxplot, individual value plot, time series plot ----

#[derive(Clone, Debug, Deserialize)]
pub struct HistogramRow {
    pub name: String,
    pub decimals: f64,
    pub n: f64,
    pub missing: f64,
    pub mean: Option<f64>,
    pub stdev: Option<f64>,
    pub skewness: Option<f64>,
    pub bins: Bins,
}

#[derive(Clone, Debug, Deserialize)]
pub struct HistogramResult {
    pub fit: bool,
    pub rows: Vec<HistogramRow>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct GroupRow {
    pub variable: String,
    pub group: Option<String>,
    pub decimals: f64,
    pub n: f64,
    pub missing: f64,
    pub mean: Option<f64>,
    pub stdev: Option<f64>,
    pub minimum: Option<f64>,
    pub q1: Option<f64>,
    pub median: Option<f64>,
    pub q3: Option<f64>,
    pub maximum: Option<f64>,
    pub low: Option<f64>,
    pub high: Option<f64>,
    pub outliers: Vec<f64>,
    pub values: Option<Vec<f64>>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupedResult {
    pub group_name: Option<String>,
    pub show_mean: bool,
    pub rows: Vec<GroupRow>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SeriesRow {
    pub name: String,
    pub decimals: f64,
    pub n: f64,
    pub missing: f64,
    pub mean: Option<f64>,
    pub stdev: Option<f64>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub values: Vec<Option<f64>>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeSeriesResult {
    pub overlay: bool,
    pub stamp_name: Option<String>,
    pub stamps: Option<Vec<String>>,
    pub rows: Vec<SeriesRow>,
}

// ---- Control charts ----

#[derive(Clone, Debug, Deserialize)]
pub struct Historical {
    pub mean: Vec<Option<f64>>,
    pub sigma: Vec<Option<f64>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PanelTest {
    pub test: f64,
    pub points: Vec<usize>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ControlPanelResult {
    pub statistic: String,
    pub values: Vec<Option<f64>>,
    pub center: Vec<Option<f64>>,
    pub ucl: Vec<Option<f64>>,
    pub lcl: Vec<Option<f64>>,
    pub tests: Vec<PanelTest>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ControlStageResult {
    pub start: usize,
    pub name: Option<String>,
    pub mean: Option<f64>,
    pub sigma: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ControlChartRow {
    pub name: String,
    pub decimals: f64,
    pub n: f64,
    pub missing: f64,
    pub labels: Option<Vec<String>>,
    pub sizes: Option<Vec<Option<f64>>>,
    pub rows: Vec<(f64, f64)>,
    pub stages: Vec<ControlStageResult>,
    pub panels: Vec<ControlPanelResult>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ControlChartResult {
    pub chart: String,
    pub tests: Vec<f64>,
    pub sigma: Option<String>,
    pub historical: Historical,
    pub stage_name: Option<String>,
    pub rows: Vec<ControlChartRow>,
}

// ---- Capability ----

/// An interval's two ends.
pub type Interval = (Option<f64>, Option<f64>);

#[derive(Clone, Debug, Deserialize)]
pub struct Confidence {
    pub level: f64,
    pub sides: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct HistoricalValues {
    pub mean: Option<f64>,
    pub sigma: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Sigmas {
    pub within: Option<f64>,
    pub overall: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Ppm {
    pub below: Option<f64>,
    pub above: Option<f64>,
    pub total: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PpmTable {
    pub observed: Ppm,
    pub within: Ppm,
    pub overall: Ppm,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ZValues {
    pub bench: Option<f64>,
    pub lsl: Option<f64>,
    pub usl: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ZTable {
    pub within: ZValues,
    pub overall: ZValues,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Normality {
    pub a2: Option<f64>,
    pub p: Option<PValue>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LastSubgroups {
    pub start: f64,
    pub subgroups: Vec<Vec<f64>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CapabilitySummary {
    pub chart: String,
    pub tests: Vec<f64>,
    pub row: ControlChartRow,
    pub normality: Normality,
    pub sorted: Vec<f64>,
    pub percent: Vec<f64>,
    pub last: LastSubgroups,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityResult {
    pub analysis: String,
    pub name: String,
    pub decimals: f64,
    pub lsl: Option<f64>,
    pub usl: Option<f64>,
    pub target: Option<f64>,
    pub method: String,
    pub unbiased: bool,
    pub historical: HistoricalValues,
    pub tolerance: f64,
    pub confidence: Option<Confidence>,
    pub z_values: bool,
    pub n: f64,
    pub missing: f64,
    pub subgroups: f64,
    pub individuals: bool,
    pub mean: Option<f64>,
    pub sigma: Sigmas,
    #[serde(deserialize_with = "lenient_stats")]
    pub indices: Stats,
    /// By index name: the interval's two ends, or null.
    #[serde(default, deserialize_with = "lenient_intervals")]
    pub intervals: Option<HashMap<String, Option<Interval>>>,
    pub z: ZTable,
    pub ppm: PpmTable,
    pub bins: Bins,
    pub summary: Option<CapabilitySummary>,
}

// ---- Run chart, Pareto chart, cause-and-effect diagram, chunky-data check ----

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunsAbout {
    pub runs: f64,
    pub expected: f64,
    pub on_median: f64,
    pub longest: f64,
    pub first: usize,
    pub last: usize,
    pub z: Option<f64>,
    pub clustering: Option<f64>,
    pub mixtures: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct RunsUpDown {
    pub runs: f64,
    pub expected: f64,
    pub flat: f64,
    pub longest: f64,
    pub trends: Option<f64>,
    pub oscillation: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct RunChartRow {
    pub name: String,
    pub decimals: f64,
    pub missing: f64,
    pub grouped: bool,
    pub labels: Option<Vec<String>>,
    pub rows: Vec<(f64, f64)>,
    pub points: Vec<Option<f64>>,
    pub observations: Option<Vec<Vec<Option<f64>>>>,
    pub median: Option<f64>,
    pub about: Option<RunsAbout>,
    pub updown: Option<RunsUpDown>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct RunChartResult {
    pub plot: String,
    pub rows: Vec<RunChartRow>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ParetoBar {
    pub label: Option<String>,
    pub count: f64,
    pub percent: Option<f64>,
    pub cumulative: Option<f64>,
    pub combined: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ParetoGroup {
    pub name: Option<String>,
    pub total: f64,
    pub missing: f64,
    pub bars: Vec<ParetoBar>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParetoResult {
    pub defects: String,
    pub frequencies: Option<String>,
    pub by: Option<String>,
    pub combine: Option<f64>,
    pub decimals: f64,
    pub missing_by: f64,
    pub groups: Vec<ParetoGroup>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CauseEffectBranch {
    pub label: String,
    pub causes: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CauseEffectResult {
    pub effect: String,
    pub branches: Vec<CauseEffectBranch>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ChunkyLimits {
    pub n: f64,
    pub ranges: f64,
    pub zeros: f64,
    pub ucl: Option<f64>,
    pub lcl: Option<f64>,
    pub values: f64,
    pub verdict: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ChunkyRow {
    pub name: String,
    pub decimals: f64,
    pub n: f64,
    pub missing: f64,
    pub individual: bool,
    pub increment: Option<f64>,
    pub given: bool,
    pub distinct: f64,
    pub sigma: Option<f64>,
    pub labels: Option<Vec<String>>,
    pub rows: Vec<(f64, f64)>,
    pub ranges: Vec<Option<f64>>,
    pub center: Vec<Option<f64>>,
    pub ucl: Vec<Option<f64>>,
    pub lcl: Vec<Option<f64>>,
    pub limits: Vec<ChunkyLimits>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ChunkyResult {
    pub rows: Vec<ChunkyRow>,
}

// ---- Probability plot, distribution plot ----

#[derive(Clone, Debug, Deserialize)]
pub struct FittedPercentile {
    pub percent: f64,
    pub value: f64,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PlotLine {
    pub percent: Vec<f64>,
    pub fit: Vec<f64>,
    pub lower: Vec<Option<f64>>,
    pub upper: Vec<Option<f64>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ProbabilityPlotColumn {
    pub name: String,
    pub decimals: f64,
    pub n: f64,
    pub missing: f64,
    pub problem: Option<String>,
    pub params: Vec<f64>,
    pub ad: Option<f64>,
    pub p: Option<PValue>,
    pub sorted: Vec<f64>,
    pub percent: Vec<f64>,
    pub line: Option<PlotLine>,
    pub percentiles: Vec<FittedPercentile>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ProbabilityPlotResult {
    pub distribution: String,
    pub level: Option<f64>,
    pub columns: Vec<ProbabilityPlotColumn>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DistributionCurve {
    pub id: String,
    pub values: Vec<f64>,
    pub discrete: bool,
    pub x: Vec<f64>,
    pub y: Vec<Option<f64>>,
    pub mean: Option<f64>,
    pub sd: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DistributionShade {
    pub by: String,
    pub area: String,
    pub values: Vec<f64>,
    pub cuts: Vec<f64>,
    pub probability: f64,
    pub pieces: Vec<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DistributionPlotResult {
    pub curves: Vec<DistributionCurve>,
    pub shade: Option<DistributionShade>,
}

// ---- Dotplot, interval plot ----

#[derive(Clone, Debug, Deserialize)]
pub struct DotRow {
    pub variable: String,
    pub group: Option<String>,
    pub decimals: f64,
    pub n: f64,
    pub missing: f64,
    pub mean: Option<f64>,
    pub stdev: Option<f64>,
    pub minimum: Option<f64>,
    pub median: Option<f64>,
    pub maximum: Option<f64>,
    pub centers: Vec<f64>,
    pub counts: Vec<f64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DotplotResult {
    pub group_name: Option<String>,
    pub width: f64,
    pub rows: Vec<DotRow>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct IntervalRow {
    pub variable: String,
    pub group: Option<String>,
    pub decimals: f64,
    pub n: f64,
    pub missing: f64,
    pub mean: Option<f64>,
    pub stdev: Option<f64>,
    pub se: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub values: Option<Vec<f64>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PooledStdev {
    pub variable: String,
    pub stdev: Option<f64>,
    pub df: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntervalPlotResult {
    pub group_name: Option<String>,
    pub bars: String,
    pub level: Option<f64>,
    pub pooled: Option<Vec<PooledStdev>>,
    pub show_data: bool,
    pub rows: Vec<IntervalRow>,
}

// ---- Scatterplot, matrix plot, bubble plot ----

#[derive(Clone, Debug, Deserialize)]
pub struct LineFit {
    pub r: Option<f64>,
    pub intercept: Option<f64>,
    pub slope: Option<f64>,
    pub s: Option<f64>,
    pub rsq: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PlottedVariable {
    pub name: String,
    pub decimals: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ScatterGroup {
    pub group: Option<String>,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub fit: LineFit,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ScatterPair {
    pub y: PlottedVariable,
    pub x: PlottedVariable,
    pub missing: f64,
    pub groups: Vec<ScatterGroup>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScatterplotResult {
    pub group_name: Option<String>,
    pub line: String,
    pub pairs: Vec<ScatterPair>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MatrixVariable {
    pub name: String,
    pub decimals: f64,
    pub values: Vec<Option<f64>>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatrixPlotResult {
    pub layout: String,
    pub line: bool,
    pub group_name: Option<String>,
    pub group_names: Vec<String>,
    pub groups: Option<Vec<usize>>,
    pub variables: Vec<MatrixVariable>,
    pub r: Vec<Vec<Option<f64>>>,
    pub n: Vec<Vec<f64>>,
    pub fits: Option<Vec<Vec<Option<Vec<LineFit>>>>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BubblePoint {
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub group: Option<usize>,
    pub label: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BubbleStats {
    pub name: String,
    pub decimals: f64,
    pub mean: Option<f64>,
    pub stdev: Option<f64>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BubblePlotResult {
    pub y: BubbleStats,
    pub x: BubbleStats,
    pub size: BubbleStats,
    pub group_name: Option<String>,
    pub group_names: Vec<String>,
    pub points: Vec<BubblePoint>,
    pub missing: f64,
    pub negative: f64,
    pub r: Option<f64>,
}

// ---- Bar chart, pie chart ----

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BarChartResult {
    pub bars: String,
    pub stat: Option<String>,
    pub y_names: Vec<String>,
    pub category_names: Vec<String>,
    pub layout: String,
    pub percent: String,
    pub labels: bool,
    pub decimals: f64,
    pub outer: Vec<String>,
    pub inner: Option<Vec<String>>,
    pub values: Vec<Vec<Option<f64>>>,
    pub percents: Option<Vec<Vec<Option<f64>>>>,
    pub n: Option<Vec<Vec<f64>>>,
    pub missing: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PieCategory {
    pub label: String,
    pub count: f64,
    pub percent: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PieSlice {
    pub label: Option<String>,
    pub count: f64,
    pub percent: Option<f64>,
    pub combined: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Pie {
    pub variable: String,
    pub group: Option<String>,
    pub total: f64,
    pub missing: f64,
    pub categories: Vec<PieCategory>,
    pub slices: Vec<PieSlice>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PieChartResult {
    pub pies: String,
    pub category_name: Option<String>,
    pub by_name: Option<String>,
    pub labels: String,
    pub decimals: f64,
    pub charts: Vec<Pie>,
    pub missing_by: f64,
}
