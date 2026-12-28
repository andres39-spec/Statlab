//! The charts on JSON, for the differential tests that held them to v1's TypeScript
//! (`src/charts/charts.differential.test.ts`, in git history until R11) and for the Rust tests. Each command takes a chart's input as the
//! TypeScript takes it, without its functions: every tooltip and label function is the same fixed
//! one on both sides, which writes its arguments with JavaScript's `String` and joins them with
//! spaces. It gives back the drawing (or drawings) as the TypeScript builds them, each with its SVG
//! in the app's colors and in those of files.

use crate::charts::axes::{AxisSpec, Decimal, FrameOptions, Tick, frame, nice_ticks};
use crate::charts::bar_chart::{BarChartInput, BarSeries, bar_chart_drawing};
use crate::charts::capability::{
    CapabilityHistogramInput, CapabilityPlotInput, HistogramNames, LastSubgroupsInput, PlotTexts, SpecLimits, capability_histogram,
    capability_plot, last_subgroups_plot,
};
use crate::charts::control_chart::{ControlChartInput, ControlPanel, LineLabels, Stage, control_chart_panels};
use crate::charts::distribution_plot::{DistributionPlotInput, PlottedCurve, Shade, ShadedArea, distribution_plot_drawing};
use crate::charts::dotplot::{DotStacks, DotplotInput, dotplot_drawing};
use crate::charts::fishbone::{Branch, FishboneInput, fishbone_drawing};
use crate::charts::groups::{
    GroupFrameInput, IntervalMark, PointGroup, VerticalBox, boxplot_drawing, individual_value_drawing, interval_drawing,
};
use crate::charts::histogram::{Bins, BoxValues, HistogramInput, Interval, NormalFit, histogram_drawing, horizontal_box, interval_panel};
use crate::charts::matrix_plot::{MatrixInput, MatrixLayout, PanelFits, matrix_drawing};
use crate::charts::pareto::{ParetoBarInput, ParetoInput, pareto_drawing};
use crate::charts::pie_chart::{PieChartInput, PieSliceInput, pie_chart_drawing};
use crate::charts::probability_plot::{FittedLine, ProbabilityPlotInput, ProbabilityScale, probability_plot_drawing};
use crate::charts::scatter::{Bubbles, Fit, ScatterInput, ScatterSeries, scatter_drawing};
use crate::charts::shapes::{APP_PALETTE, ColorRole, Drawing, PRINT_PALETTE, Shape, drawing_to_svg, stack_drawings};
use crate::charts::summary_plot::{FiveNumbers, summary_plot_drawing};
use crate::charts::time_series::{TimeSeriesInput, TimeSeriesLine, time_series_drawing};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use statlab_data::js;

pub const COMMANDS: &[&str] = &[
    "chart.svg",
    "chart.stack",
    "chart.niceTicks",
    "chart.frame",
    "chart.histogram",
    "chart.horizontalBox",
    "chart.intervalPanel",
    "chart.boxplot",
    "chart.individualValue",
    "chart.interval",
    "chart.dotplot",
    "chart.summaryPlot",
    "chart.timeSeries",
    "chart.scatter",
    "chart.matrix",
    "chart.barChart",
    "chart.pieChart",
    "chart.pareto",
    "chart.controlChart",
    "chart.fishbone",
    "chart.capabilityHistogram",
    "chart.capabilityPlot",
    "chart.lastSubgroups",
    "chart.probabilityPlot",
    "chart.distributionPlot",
];

/// The tooltip of the tests: the arguments as JavaScript's `String` writes them, joined by spaces.
fn tip(values: &[f64]) -> String {
    values.iter().map(|value| js::number_to_string(*value)).collect::<Vec<_>>().join(" ")
}

fn parse<T: DeserializeOwned>(input: &Value) -> Result<T, String> {
    T::deserialize(input).map_err(|error| error.to_string())
}

/// A drawing as JSON, with its SVG in the app's colors and in the colors of files.
fn drawing(drawing: &Drawing) -> Result<Value, String> {
    Ok(json!({
        "drawing": serde_json::to_value(drawing).map_err(|error| error.to_string())?,
        "svg": drawing_to_svg(drawing, &APP_PALETTE),
        "print": drawing_to_svg(drawing, &PRINT_PALETTE),
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SvgInput {
    drawing: Drawing,
    palette: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StackInput {
    drawings: Vec<Drawing>,
    label: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TicksInput {
    lo: f64,
    hi: f64,
    count: f64,
    integer: bool,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum AxisJson {
    Linear {
        lo: f64,
        hi: f64,
        pad: Option<f64>,
        #[serde(default)]
        zero: bool,
        #[serde(default)]
        integer: bool,
    },
    Band {
        labels: Vec<String>,
    },
    Custom {
        lo: f64,
        hi: f64,
        ticks: Vec<Tick>,
    },
}

impl From<AxisJson> for AxisSpec {
    fn from(axis: AxisJson) -> AxisSpec {
        match axis {
            AxisJson::Linear { lo, hi, pad, zero, integer } => AxisSpec::Linear { lo, hi, pad, zero, integer },
            AxisJson::Band { labels } => AxisSpec::Band { labels },
            AxisJson::Custom { lo, hi, ticks } => AxisSpec::Custom { lo, hi, ticks },
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FrameJson {
    width: f64,
    height: f64,
    font_size: f64,
    title: Option<String>,
    subtitle: Option<String>,
    x: AxisJson,
    y: AxisJson,
    x_title: Option<String>,
    y_title: Option<String>,
    decimal: Decimal,
    grid: Option<bool>,
    right_room: Option<f64>,
    left_room: Option<f64>,
    top_room: Option<f64>,
    bottom_room: Option<f64>,
    /// Values to place on each axis, to check its scale.
    probes: Vec<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BinsJson {
    edges: Vec<f64>,
    counts: Vec<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HistogramJson {
    title: String,
    subtitle: Option<String>,
    x_title: Option<String>,
    y_title: String,
    label: String,
    bins: BinsJson,
    fit: Option<FitJson>,
    decimal: Decimal,
    width: Option<f64>,
    height: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FitJson {
    mean: f64,
    stdev: f64,
    n: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HorizontalBoxJson {
    /// The scale of the tests: x(value) = offset + scale · value.
    offset: f64,
    scale: f64,
    y: f64,
    half: f64,
    q1: f64,
    median: f64,
    q3: f64,
    low: f64,
    high: f64,
    mean: Option<f64>,
    outliers: Vec<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IntervalJson {
    label: String,
    center: f64,
    low: f64,
    high: f64,
    tip: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IntervalPanelJson {
    title: String,
    intervals: Vec<IntervalJson>,
    width: f64,
    decimal: Decimal,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GroupJson {
    title: String,
    subtitle: Option<String>,
    x_title: Option<String>,
    y_title: Option<String>,
    label: String,
    labels: Vec<String>,
    lo: f64,
    hi: f64,
    decimal: Decimal,
}

impl From<GroupJson> for GroupFrameInput {
    fn from(group: GroupJson) -> GroupFrameInput {
        GroupFrameInput {
            title: group.title,
            subtitle: group.subtitle,
            x_title: group.x_title,
            y_title: group.y_title,
            label: group.label,
            labels: group.labels,
            lo: group.lo,
            hi: group.hi,
            decimal: group.decimal,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct VerticalBoxJson {
    q1: f64,
    median: f64,
    q3: f64,
    low: f64,
    high: f64,
    mean: Option<f64>,
    outliers: Vec<f64>,
    tip: String,
    mean_tip: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BoxplotJson {
    #[serde(flatten)]
    group: GroupJson,
    boxes: Vec<Option<VerticalBoxJson>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PointGroupJson {
    values: Vec<f64>,
    mean: Option<f64>,
    mean_tip: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IndividualValueJson {
    #[serde(flatten)]
    group: GroupJson,
    groups: Vec<PointGroupJson>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IntervalMarkJson {
    mean: f64,
    lower: Option<f64>,
    upper: Option<f64>,
    values: Option<Vec<f64>>,
    tip: String,
    /// Whether the values get tooltips.
    value_tip: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IntervalPlotJson {
    #[serde(flatten)]
    group: GroupJson,
    marks: Vec<Option<IntervalMarkJson>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DotRowJson {
    name: String,
    centers: Vec<f64>,
    counts: Vec<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DotplotJson {
    title: String,
    x_title: String,
    label: String,
    width: f64,
    rows: Vec<DotRowJson>,
    decimal: Decimal,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SummaryPlotJson {
    min: Option<f64>,
    q1: Option<f64>,
    median: Option<f64>,
    q3: Option<f64>,
    max: Option<f64>,
    mean: Option<f64>,
    name: String,
    label: String,
    decimal: Decimal,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TimeSeriesLineJson {
    name: String,
    values: Vec<Option<f64>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TimeSeriesJson {
    title: String,
    subtitle: Option<String>,
    x_title: String,
    y_title: Option<String>,
    label: String,
    series: Vec<TimeSeriesLineJson>,
    stamps: Option<Vec<String>>,
    decimal: Decimal,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LineJson {
    intercept: f64,
    slope: f64,
    tip: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScatterSeriesJson {
    name: Option<String>,
    x: Vec<f64>,
    y: Vec<f64>,
    sizes: Option<Vec<f64>>,
    labels: Option<Vec<Option<String>>>,
    line: Option<LineJson>,
    #[serde(default)]
    connect: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScatterJson {
    title: String,
    subtitle: Option<String>,
    x_title: String,
    y_title: String,
    label: String,
    series: Vec<ScatterSeriesJson>,
    decimal: Decimal,
    /// The size variable's name, for a bubble plot.
    bubbles: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FitLineJson {
    intercept: f64,
    slope: f64,
}

type PanelFitsJson = Vec<Option<FitLineJson>>;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MatrixJson {
    title: String,
    label: String,
    names: Vec<String>,
    values: Vec<Vec<Option<f64>>>,
    groups: Option<Vec<usize>>,
    group_names: Vec<String>,
    layout: String,
    lines: Option<Vec<Vec<Option<PanelFitsJson>>>>,
    decimal: Decimal,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BarSeriesJson {
    name: String,
    color: ColorRole,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BarChartJson {
    title: String,
    subtitle: Option<String>,
    label: String,
    x_title: Option<String>,
    y_title: String,
    categories: Vec<String>,
    series: Option<Vec<BarSeriesJson>>,
    legend_title: Option<String>,
    stacked: bool,
    values: Vec<Vec<Option<f64>>>,
    tips: Vec<Vec<String>>,
    texts: Option<Vec<Vec<Option<String>>>>,
    integer: bool,
    decimal: Decimal,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PieSliceJson {
    name: String,
    value: f64,
    color: ColorRole,
    text: String,
    tip: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PieChartJson {
    title: String,
    subtitle: Option<String>,
    label: String,
    slices: Vec<PieSliceJson>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParetoBarJson {
    label: String,
    count: f64,
    cumulative: Option<f64>,
    other: bool,
    tip: String,
    cumulative_tip: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParetoJson {
    title: String,
    subtitle: Option<String>,
    label: String,
    y_title: String,
    percent_title: String,
    bars: Vec<ParetoBarJson>,
    total: f64,
    decimal: Decimal,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LabelsJson {
    ucl: Option<String>,
    center: Option<String>,
    lcl: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PanelJson {
    y_title: String,
    values: Vec<Option<f64>>,
    center: Vec<Option<f64>>,
    ucl: Vec<Option<f64>>,
    lcl: Vec<Option<f64>>,
    failures: Vec<Vec<f64>>,
    labels: LabelsJson,
    observations: Option<Vec<Vec<Option<f64>>>>,
    levels: Option<Vec<f64>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StageJson {
    start: usize,
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ControlChartJson {
    title: String,
    subtitle: Option<String>,
    label: String,
    x_title: String,
    panels: Vec<PanelJson>,
    stages: Vec<StageJson>,
    x_labels: Option<Vec<String>>,
    decimal: Decimal,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BranchJson {
    label: String,
    causes: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FishboneJson {
    title: String,
    label: String,
    effect: String,
    placeholder: String,
    branches: Vec<BranchJson>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SpecJson {
    lsl: Option<f64>,
    usl: Option<f64>,
    target: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HistogramNamesJson {
    lsl: String,
    usl: String,
    target: String,
    within: String,
    overall: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CapabilityHistogramJson {
    #[serde(flatten)]
    spec: SpecJson,
    title: String,
    x_title: Option<String>,
    y_title: String,
    label: String,
    bins: BinsJson,
    n: f64,
    mean: Option<f64>,
    within: Option<f64>,
    overall: Option<f64>,
    names: HistogramNamesJson,
    decimal: Decimal,
    width: Option<f64>,
    height: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlotTextsJson {
    within: String,
    overall: String,
    specs: String,
}

impl From<PlotTextsJson> for PlotTexts {
    fn from(texts: PlotTextsJson) -> PlotTexts {
        PlotTexts { within: texts.within, overall: texts.overall, specs: texts.specs }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CapabilityPlotJson {
    #[serde(flatten)]
    spec: SpecJson,
    title: String,
    label: String,
    mean: Option<f64>,
    within: Option<f64>,
    overall: Option<f64>,
    half: f64,
    names: PlotTextsJson,
    tip: PlotTextsJson,
    decimal: Decimal,
    width: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LastSubgroupsJson {
    title: String,
    x_title: String,
    y_title: String,
    label: String,
    first: f64,
    subgroups: Vec<Vec<f64>>,
    individuals: bool,
    center: Option<f64>,
    x_labels: Option<Vec<String>>,
    decimal: Decimal,
    width: Option<f64>,
    height: Option<f64>,
    left_room: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FittedLineJson {
    percent: Vec<f64>,
    fit: Vec<f64>,
    lower: Vec<Option<f64>>,
    upper: Vec<Option<f64>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProbabilityPlotJson {
    title: String,
    subtitle: String,
    x_title: String,
    y_title: String,
    label: String,
    sorted: Vec<f64>,
    percent: Vec<f64>,
    scale: Option<String>,
    #[serde(default)]
    log_x: bool,
    mean: Option<f64>,
    stdev: Option<f64>,
    line: Option<FittedLineJson>,
    #[serde(default)]
    band: bool,
    decimal: Decimal,
    width: Option<f64>,
    height: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CurveJson {
    name: String,
    discrete: bool,
    x: Vec<f64>,
    y: Vec<Option<f64>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ShadeJson {
    area: String,
    cuts: Vec<f64>,
    pieces: Vec<String>,
    cut_labels: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DistributionPlotJson {
    title: String,
    subtitle: Option<String>,
    label: String,
    x_title: String,
    y_title: String,
    curves: Vec<CurveJson>,
    shade: Option<ShadeJson>,
    decimal: Decimal,
    width: Option<f64>,
    height: Option<f64>,
}

fn area(name: &str) -> Result<ShadedArea, String> {
    match name {
        "right" => Ok(ShadedArea::Right),
        "left" => Ok(ShadedArea::Left),
        "both" => Ok(ShadedArea::Both),
        "middle" => Ok(ShadedArea::Middle),
        _ => Err(format!("Unknown area: {name}")),
    }
}

/// Run a chart command on its JSON input, and give back its output as JSON.
/// Run a chart command on its input, or `None` when the command is not a chart's.
pub fn run(command: &str, input: &Value) -> Option<Result<Value, String>> {
    COMMANDS.contains(&command).then(|| run_value(command, input))
}

fn run_value(command: &str, input: &Value) -> Result<Value, String> {
    match command {
        "chart.svg" => {
            let input: SvgInput = parse(input)?;
            let palette = if input.palette == "print" { &PRINT_PALETTE } else { &APP_PALETTE };
            Ok(Value::String(drawing_to_svg(&input.drawing, palette)))
        }
        "chart.stack" => {
            let input: StackInput = parse(input)?;
            match stack_drawings(&input.drawings, &input.label) {
                Some(stacked) => drawing(&stacked),
                None => Ok(Value::Null),
            }
        }
        "chart.niceTicks" => {
            let input: TicksInput = parse(input)?;
            let ticks = nice_ticks(input.lo, input.hi, input.count, input.integer);
            Ok(json!({ "ticks": ticks.ticks, "step": ticks.step, "decimals": ticks.decimals }))
        }
        "chart.frame" => {
            let input: FrameJson = parse(input)?;
            let mut options = FrameOptions::new(input.width, input.height, input.font_size, input.x.into(), input.y.into(), input.decimal);
            options.title = input.title;
            options.subtitle = input.subtitle;
            options.x_title = input.x_title;
            options.y_title = input.y_title;
            options.grid = input.grid.unwrap_or(true);
            options.right_room = input.right_room;
            options.left_room = input.left_room;
            options.top_room = input.top_room;
            options.bottom_room = input.bottom_room;
            let f = frame(&options);
            let xs: Vec<f64> = input.probes.iter().map(|value| f.x(*value)).collect();
            let ys: Vec<f64> = input.probes.iter().map(|value| f.y(*value)).collect();
            Ok(json!({
                "shapes": f.shapes, "xBand": f.x_band, "left": f.left, "right": f.right, "top": f.top, "bottom": f.bottom, "xs": xs, "ys": ys,
            }))
        }
        "chart.histogram" => {
            let input: HistogramJson = parse(input)?;
            let tip = |lo: f64, hi: f64, count: f64| tip(&[lo, hi, count]);
            drawing(&histogram_drawing(&HistogramInput {
                title: input.title,
                subtitle: input.subtitle,
                x_title: input.x_title,
                y_title: input.y_title,
                label: input.label,
                bins: Bins { edges: &input.bins.edges, counts: &input.bins.counts },
                fit: input.fit.map(|fit| NormalFit { mean: fit.mean, stdev: fit.stdev, n: fit.n }),
                curve: None,
                tip: &tip,
                decimal: input.decimal,
                width: input.width,
                height: input.height,
            }))
        }
        "chart.horizontalBox" => {
            let input: HorizontalBoxJson = parse(input)?;
            let x = |value: f64| input.offset + input.scale * value;
            let values = BoxValues {
                q1: input.q1,
                median: input.median,
                q3: input.q3,
                low: input.low,
                high: input.high,
                mean: input.mean,
                outliers: &input.outliers,
            };
            let shapes: Vec<Shape> = horizontal_box(&x, input.y, input.half, &values, &|value| tip(&[value]));
            serde_json::to_value(shapes).map_err(|error| error.to_string())
        }
        "chart.intervalPanel" => {
            let input: IntervalPanelJson = parse(input)?;
            let intervals: Vec<Interval> = input
                .intervals
                .into_iter()
                .map(|interval| Interval {
                    label: interval.label,
                    center: interval.center,
                    low: interval.low,
                    high: interval.high,
                    tip: interval.tip,
                })
                .collect();
            drawing(&interval_panel(&input.title, &intervals, input.width, input.decimal))
        }
        "chart.boxplot" => {
            let input: BoxplotJson = parse(input)?;
            let outlier_tip = |value: f64| tip(&[value]);
            let boxes: Vec<Option<VerticalBox>> = input
                .boxes
                .into_iter()
                .map(|b| {
                    b.map(|b| VerticalBox {
                        q1: b.q1,
                        median: b.median,
                        q3: b.q3,
                        low: b.low,
                        high: b.high,
                        mean: b.mean,
                        outliers: b.outliers,
                        tip: b.tip,
                        outlier_tip: &outlier_tip,
                        mean_tip: b.mean_tip,
                    })
                })
                .collect();
            drawing(&boxplot_drawing(&input.group.into(), &boxes))
        }
        "chart.individualValue" => {
            let input: IndividualValueJson = parse(input)?;
            let point_tip = |value: f64| tip(&[value]);
            let groups: Vec<PointGroup> = input
                .groups
                .into_iter()
                .map(|group| PointGroup { values: group.values, mean: group.mean, tip: &point_tip, mean_tip: group.mean_tip })
                .collect();
            drawing(&individual_value_drawing(&input.group.into(), &groups))
        }
        "chart.interval" => {
            let input: IntervalPlotJson = parse(input)?;
            let value_tip = |value: f64| tip(&[value]);
            let marks: Vec<Option<IntervalMark>> = input
                .marks
                .into_iter()
                .map(|mark| {
                    mark.map(|mark| IntervalMark {
                        mean: mark.mean,
                        lower: mark.lower,
                        upper: mark.upper,
                        values: mark.values,
                        tip: mark.tip,
                        value_tip: if mark.value_tip { Some(&value_tip as &dyn Fn(f64) -> String) } else { None },
                    })
                })
                .collect();
            drawing(&interval_drawing(&input.group.into(), &marks))
        }
        "chart.dotplot" => {
            let input: DotplotJson = parse(input)?;
            let stack_tip = |center: f64, count: f64| tip(&[center, count]);
            let rows: Vec<DotStacks> = input
                .rows
                .into_iter()
                .map(|row| DotStacks { name: row.name, centers: row.centers, counts: row.counts, tip: &stack_tip })
                .collect();
            let (plot, per_dot) = dotplot_drawing(&DotplotInput {
                title: input.title,
                x_title: input.x_title,
                label: input.label,
                width: input.width,
                rows,
                decimal: input.decimal,
            });
            let mut output = drawing(&plot)?;
            output["perDot"] = json!(per_dot);
            Ok(output)
        }
        "chart.summaryPlot" => {
            let input: SummaryPlotJson = parse(input)?;
            let stats = FiveNumbers { min: input.min, q1: input.q1, median: input.median, q3: input.q3, max: input.max, mean: input.mean };
            match summary_plot_drawing(&stats, &input.name, &input.label, input.decimal) {
                Some(plot) => drawing(&plot),
                None => Ok(Value::Null),
            }
        }
        "chart.timeSeries" => {
            let input: TimeSeriesJson = parse(input)?;
            let point_tip = |index: usize, value: f64| tip(&[index as f64, value]);
            let series: Vec<TimeSeriesLine> =
                input.series.into_iter().map(|line| TimeSeriesLine { name: line.name, values: line.values, tip: &point_tip }).collect();
            drawing(&time_series_drawing(&TimeSeriesInput {
                title: input.title,
                subtitle: input.subtitle,
                x_title: input.x_title,
                y_title: input.y_title,
                label: input.label,
                series,
                stamps: input.stamps,
                decimal: input.decimal,
            }))
        }
        "chart.scatter" => {
            let input: ScatterJson = parse(input)?;
            let point_tip = |i: usize| tip(&[i as f64]);
            let format = |value: f64| tip(&[value]);
            let series: Vec<ScatterSeries> = input
                .series
                .into_iter()
                .map(|series| ScatterSeries {
                    name: series.name,
                    x: series.x,
                    y: series.y,
                    sizes: series.sizes,
                    labels: series.labels,
                    tip: &point_tip,
                    line: series.line.map(|line| (Fit { intercept: line.intercept, slope: line.slope }, line.tip)),
                    connect: series.connect,
                })
                .collect();
            drawing(&scatter_drawing(&ScatterInput {
                title: input.title,
                subtitle: input.subtitle,
                x_title: input.x_title,
                y_title: input.y_title,
                label: input.label,
                series,
                decimal: input.decimal,
                bubbles: input.bubbles.map(|name| Bubbles { name, format: &format }),
            }))
        }
        "chart.matrix" => {
            let input: MatrixJson = parse(input)?;
            let point_tip = |i: usize, j: usize, row: usize| tip(&[i as f64, j as f64, row as f64]);
            let lines: Option<Vec<Vec<Option<PanelFits>>>> = input.lines.map(|lines| {
                lines
                    .into_iter()
                    .map(|row| {
                        row.into_iter()
                            .map(|fits| {
                                fits.map(|fits| {
                                    fits.into_iter().map(|fit| fit.map(|fit| Fit { intercept: fit.intercept, slope: fit.slope })).collect()
                                })
                            })
                            .collect()
                    })
                    .collect()
            });
            drawing(&matrix_drawing(&MatrixInput {
                title: input.title,
                label: input.label,
                names: input.names,
                values: input.values,
                groups: input.groups,
                group_names: input.group_names,
                layout: if input.layout == "lower" { MatrixLayout::Lower } else { MatrixLayout::Full },
                lines,
                tip: &point_tip,
                decimal: input.decimal,
            }))
        }
        "chart.barChart" => {
            let input: BarChartJson = parse(input)?;
            drawing(&bar_chart_drawing(&BarChartInput {
                title: input.title,
                subtitle: input.subtitle,
                label: input.label,
                x_title: input.x_title,
                y_title: input.y_title,
                categories: input.categories,
                series: input.series.map(|series| series.into_iter().map(|s| BarSeries { name: s.name, color: s.color }).collect()),
                legend_title: input.legend_title,
                stacked: input.stacked,
                values: input.values,
                tips: input.tips,
                texts: input.texts,
                integer: input.integer,
                decimal: input.decimal,
            }))
        }
        "chart.pieChart" => {
            let input: PieChartJson = parse(input)?;
            drawing(&pie_chart_drawing(&PieChartInput {
                title: input.title,
                subtitle: input.subtitle,
                label: input.label,
                slices: input
                    .slices
                    .into_iter()
                    .map(|slice| PieSliceInput {
                        name: slice.name,
                        value: slice.value,
                        color: slice.color,
                        text: slice.text,
                        tip: slice.tip,
                    })
                    .collect(),
            }))
        }
        "chart.pareto" => {
            let input: ParetoJson = parse(input)?;
            drawing(&pareto_drawing(&ParetoInput {
                title: input.title,
                subtitle: input.subtitle,
                label: input.label,
                y_title: input.y_title,
                percent_title: input.percent_title,
                bars: input
                    .bars
                    .into_iter()
                    .map(|bar| ParetoBarInput {
                        label: bar.label,
                        count: bar.count,
                        cumulative: bar.cumulative,
                        other: bar.other,
                        tip: bar.tip,
                        cumulative_tip: bar.cumulative_tip,
                    })
                    .collect(),
                total: input.total,
                decimal: input.decimal,
            }))
        }
        "chart.controlChart" => {
            let input: ControlChartJson = parse(input)?;
            let point_tip = |index: usize, value: f64| tip(&[index as f64, value]);
            let panels: Vec<ControlPanel> = input
                .panels
                .into_iter()
                .map(|panel| ControlPanel {
                    y_title: panel.y_title,
                    values: panel.values,
                    center: panel.center,
                    ucl: panel.ucl,
                    lcl: panel.lcl,
                    failures: panel.failures,
                    labels: LineLabels { ucl: panel.labels.ucl, center: panel.labels.center, lcl: panel.labels.lcl },
                    tip: &point_tip,
                    observations: panel.observations,
                    levels: panel.levels,
                })
                .collect();
            let drawings = control_chart_panels(&ControlChartInput {
                title: input.title,
                subtitle: input.subtitle,
                label: input.label,
                x_title: input.x_title,
                panels,
                stages: input.stages.into_iter().map(|stage| Stage { start: stage.start, name: stage.name }).collect(),
                x_labels: input.x_labels,
                decimal: input.decimal,
            });
            Ok(Value::Array(drawings.iter().map(drawing).collect::<Result<_, _>>()?))
        }
        "chart.fishbone" => {
            let input: FishboneJson = parse(input)?;
            let more = |count: usize| format!("+{count} more");
            drawing(&fishbone_drawing(&FishboneInput {
                title: input.title,
                label: input.label,
                effect: input.effect,
                placeholder: input.placeholder,
                branches: input.branches.into_iter().map(|branch| Branch { label: branch.label, causes: branch.causes }).collect(),
                more: &more,
            }))
        }
        "chart.capabilityHistogram" => {
            let input: CapabilityHistogramJson = parse(input)?;
            let bar_tip = |lo: f64, hi: f64, count: f64| tip(&[lo, hi, count]);
            drawing(&capability_histogram(&CapabilityHistogramInput {
                spec: SpecLimits { lsl: input.spec.lsl, usl: input.spec.usl, target: input.spec.target },
                title: input.title,
                x_title: input.x_title,
                y_title: input.y_title,
                label: input.label,
                bins: Bins { edges: &input.bins.edges, counts: &input.bins.counts },
                n: input.n,
                mean: input.mean,
                within: input.within,
                overall: input.overall,
                names: HistogramNames {
                    lsl: input.names.lsl,
                    usl: input.names.usl,
                    target: input.names.target,
                    within: input.names.within,
                    overall: input.names.overall,
                },
                tip: &bar_tip,
                decimal: input.decimal,
                width: input.width,
                height: input.height,
            }))
        }
        "chart.capabilityPlot" => {
            let input: CapabilityPlotJson = parse(input)?;
            drawing(&capability_plot(&CapabilityPlotInput {
                spec: SpecLimits { lsl: input.spec.lsl, usl: input.spec.usl, target: input.spec.target },
                title: input.title,
                label: input.label,
                mean: input.mean,
                within: input.within,
                overall: input.overall,
                half: input.half,
                names: input.names.into(),
                tip: input.tip.into(),
                decimal: input.decimal,
                width: input.width,
            }))
        }
        "chart.lastSubgroups" => {
            let input: LastSubgroupsJson = parse(input)?;
            let point_tip = |subgroup: f64, value: f64| tip(&[subgroup, value]);
            drawing(&last_subgroups_plot(&LastSubgroupsInput {
                title: input.title,
                x_title: input.x_title,
                y_title: input.y_title,
                label: input.label,
                first: input.first,
                subgroups: input.subgroups,
                individuals: input.individuals,
                center: input.center,
                x_labels: input.x_labels,
                tip: &point_tip,
                decimal: input.decimal,
                width: input.width,
                height: input.height,
                left_room: input.left_room,
            }))
        }
        "chart.probabilityPlot" => {
            let input: ProbabilityPlotJson = parse(input)?;
            let point_tip = |value: f64, percent: f64| tip(&[value, percent]);
            drawing(&probability_plot_drawing(&ProbabilityPlotInput {
                title: input.title,
                subtitle: input.subtitle,
                x_title: input.x_title,
                y_title: input.y_title,
                label: input.label,
                sorted: input.sorted,
                percent: input.percent,
                scale: if input.scale.as_deref() == Some("weibull") { ProbabilityScale::Weibull } else { ProbabilityScale::Normal },
                log_x: input.log_x,
                mean: input.mean,
                stdev: input.stdev,
                line: input.line.map(|line| FittedLine { percent: line.percent, fit: line.fit, lower: line.lower, upper: line.upper }),
                band: input.band,
                tip: &point_tip,
                decimal: input.decimal,
                width: input.width,
                height: input.height,
            }))
        }
        "chart.distributionPlot" => {
            let input: DistributionPlotJson = parse(input)?;
            let curve_tip = |x: f64, y: f64| tip(&[x, y]);
            let shade = match input.shade {
                Some(shade) => {
                    Some(Shade { area: area(&shade.area)?, cuts: shade.cuts, pieces: shade.pieces, cut_labels: shade.cut_labels })
                }
                None => None,
            };
            drawing(&distribution_plot_drawing(&DistributionPlotInput {
                title: input.title,
                subtitle: input.subtitle,
                label: input.label,
                x_title: input.x_title,
                y_title: input.y_title,
                curves: input
                    .curves
                    .into_iter()
                    .map(|curve| PlottedCurve { name: curve.name, discrete: curve.discrete, x: curve.x, y: curve.y, tip: &curve_tip })
                    .collect(),
                shade,
                decimal: input.decimal,
                width: input.width,
                height: input.height,
            }))
        }
        _ => Err(format!("Unknown command: {command}")),
    }
}
