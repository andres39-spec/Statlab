//! The settings half of v1's `src/analyses/commands.ts`: each Stat and Graph command's shape of
//! settings and the checks its dialog makes that the shape alone cannot (`valid`), so a result's
//! saved settings and a recipe's steps are read as v1 reads them: columns found by name, every
//! problem named by its path, and whatever a dialog would refuse refused. Building each command's
//! run stays in the TypeScript with its dialogs until R10.

use statlab_core::distribution_catalog::{DistributionId, valid_parameters};

use crate::json::Js;
use crate::results::distribution::{DISTRIBUTION_IDS, PLOT_DISTRIBUTIONS, SHADE_AREAS};
use crate::results::means_test::ALTERNATIVES;
use crate::shape::{Problem, Shape, choice, columns, list, literal, nullable, num, num_from, whole};
use crate::source::{column_ref, find_column};
use crate::worksheet::Worksheet;

// P11: accelerated life testing, regression with life data and probit analysis.
pub(crate) mod life_stress;

/// The most variables a bar chart summarizes or plots at once, one color each.
pub const MAX_BAR_VARIABLES: usize = 7;
/// The most columns a pie chart draws a pie for.
pub const MAX_PIES: usize = 10;
/// The most columns in a matrix plot.
pub const MAX_MATRIX: usize = 10;
/// Lists this long count as having no limit.
const MANY: usize = 1000;

pub const NORMALITY_TESTS: &[&str] = &["ad", "rj", "ks"];
pub const SIGMA_METHODS: &[&str] = &["rbar", "sbar", "pooled"];
pub const SUBGROUP_METHODS: &[&str] = &["pooled", "rbar", "sbar"];
pub const INDIVIDUAL_METHODS: &[&str] = &["average-mr", "median-mr", "mssd"];
pub const BAR_SOURCES: &[&str] = &["counts", "function", "table"];
pub const BAR_STATS: &[&str] = &["sum", "mean", "median", "minimum", "maximum", "stdev", "count", "missing"];
pub const ADDITIVE_STATS: &[&str] = &["sum", "count", "missing"];
pub const BAR_LAYOUTS: &[&str] = &["cluster", "stack"];
pub const BAR_PERCENTS: &[&str] = &["none", "total", "category"];
pub const CATEGORY_ORDERS: &[&str] = &["alphabetical", "worksheet", "increasing", "decreasing"];
pub const PIE_SOURCES: &[&str] = &["counts", "table"];
pub const PIE_LABELS: &[&str] = &["percent", "count", "both"];
pub const CORRELATION_METHODS: &[&str] = &["pearson", "spearman"];
pub const OUTLIER_METHODS: &[&str] = &["grubbs", "r10", "r11", "r12", "r20", "r21", "r22"];
pub const OUTLIER_SIDES: &[&str] = &["either", "smallest", "largest"];
pub const ANOVA_COMPARISONS: &[&str] = &["tukey", "fisher", "games-howell", "dunnett", "hsu"];
/// Which mean is the best for Hsu's comparisons.
pub const ANOVA_BEST: &[&str] = &["largest", "smallest"];
pub const ANOM_DISTRIBUTIONS: &[&str] = &["normal", "binomial", "poisson"];
/// What a cross tabulation's percents are of.
pub const TABLE_PERCENTS: &[&str] = &["none", "row", "column", "total"];
/// The test proportions of a chi-square goodness-of-fit test.
pub const FIT_TESTS: &[&str] = &["equal", "specific", "historical"];
/// Tabulated statistics' statistics, in the order its tables take them.
pub const TABULATED_STATISTICS: &[&str] = &[
    "count",
    "missing",
    "sum",
    "mean",
    "stdev",
    "variance",
    "minimum",
    "q1",
    "median",
    "q3",
    "maximum",
    "rowPercent",
    "columnPercent",
    "totalPercent",
];
/// What a heatmap's cells hold, the orders of its lines and its scales.
pub const HEATMAP_STATISTICS: &[&str] = &["mean", "median", "sum", "count", "minimum", "maximum", "stdev"];
pub const HEATMAP_ORDERS: &[&str] = &["data", "natural", "mean", "cluster"];
pub const HEATMAP_SCALES: &[&str] = &["sequential", "diverging"];
/// The Graph builder's kinds of picture, those that show a statistic of each group, and the most
/// columns it takes for Y.
pub const BUILDER_KINDS: &[&str] =
    &["histogram", "dotplot", "boxplot", "individual", "interval", "bar", "scatter", "series", "means", "map"];
pub const BUILDER_SUMMARIES: &[&str] = &["bar", "means", "map"];
pub const MOST_BUILDER_COLUMNS: usize = 12;
/// Gage R&R's methods of analysis.
pub const GAGE_METHODS: &[&str] = &["anova", "xbarR"];
/// How gage linearity and bias estimates the repeatability behind its bias tests.
pub const LINEARITY_METHODS: &[&str] = &["range", "sd"];
/// The terms of a regression model: the predictors, with every two-way interaction, and with the
/// continuous predictors' squares too.
/// The most free predictors Best subsets takes: every subset of 15 is 32,767 models.
pub const MOST_FREE_PREDICTORS: usize = 15;
pub const REGRESSION_MODELS: &[&str] = &["linear", "interactions", "quadratic"];
/// The Response optimizer's goals, and its most responses and continuous predictors.
pub const OPTIMIZER_GOALS: &[&str] = &["maximize", "minimize", "target"];
pub const MOST_OPTIMIZER_RESPONSES: usize = 25;
pub const MOST_OPTIMIZER_CONTINUOUS: usize = 10;
/// Nonlinear regression's curves: `statlab_core::curves`' and the user's own formula; its methods;
/// and the most predictors and parameters it takes.
pub const NONLINEAR_CURVES: &[&str] = &[
    "rise",
    "asymptotic",
    "decay",
    "double-decay",
    "michaelis-menten",
    "power",
    "shifted-power",
    "logistic",
    "logistic4",
    "gompertz",
    "weibull",
    "hill",
    "gaussian",
    "lorentzian",
    "own",
];
pub const NONLINEAR_METHODS: &[&str] = &["gauss-newton", "levenberg-marquardt"];
pub const MOST_NONLINEAR_PREDICTORS: usize = 10;
/// The most columns of repeated readings an instrument has in an orthogonal regression.
pub const MOST_REPEATED_READINGS: usize = 10;
/// The most responses and components of a partial least squares regression.
pub const MOST_PLS_RESPONSES: usize = 10;
pub const MOST_PLS_COMPONENTS: usize = 50;
pub const MOST_NONLINEAR_PARAMETERS: usize = 20;
/// The general linear model's models: main effects, the factors' two-way interactions, or every
/// interaction of up to four factors.
pub const GLM_MODELS: &[&str] = &["main", "twoWay", "full"];
/// The most factors Analyze factorial design takes, as many as a 2-level design has.
pub const MOST_DESIGN_FACTORS: usize = 15;
/// The most factors Analyze screening design takes, as many as a 48-run Plackett-Burman design has.
pub const MOST_SCREENED_FACTORS: usize = 47;
/// The links of binary logistic regression.
pub const GLM_LINKS: &[&str] = &["logit", "normit", "gompit"];

// ---- Reading settings, as the TypeScript holds them --------------------------------------

fn field<'a>(s: &'a Js, key: &str) -> &'a Js {
    s.get(key).unwrap_or(&Js::Null)
}

/// Whether an optional column is given.
fn is_column(s: &Js, key: &str) -> bool {
    n(s, key) >= 0.0
}

fn n(s: &Js, key: &str) -> f64 {
    match field(s, key) {
        Js::Number(x) => *x,
        _ => f64::NAN,
    }
}

fn word<'a>(s: &'a Js, key: &str) -> &'a str {
    match field(s, key) {
        Js::String(text) => text,
        _ => "",
    }
}

fn items<'a>(s: &'a Js, key: &str) -> &'a [Js] {
    match field(s, key) {
        Js::Array(items) => items,
        _ => &[],
    }
}

/// A number that may be null.
fn maybe(value: &Js) -> Option<f64> {
    match value {
        Js::Number(x) => Some(*x),
        _ => None,
    }
}

// ---- Shared pieces -------------------------------------------------------------------------

fn layout() -> Shape {
    choice(&["column", "rows"])
}

fn subgroup() -> Shape {
    Shape::Tagged {
        key: "kind",
        variants: vec![
            ("number", Shape::Obj(vec![("kind", literal("number")), ("value", num_from(0.0, 1e9))])),
            ("column", Shape::Obj(vec![("kind", literal("column")), ("column", Shape::Column)])),
        ],
    }
}

fn tests() -> Shape {
    list(whole(1.0, 8.0), 0, 8)
}

fn level() -> Shape {
    num_from(1.0, 99.99)
}

fn obj(fields: Vec<(&'static str, Shape)>) -> Shape {
    Shape::Obj(fields)
}

/// A confidence level as the dialogs take it, in percent.
fn dialog_level(value: f64) -> bool {
    (50.0..=99.9).contains(&value)
}

fn whole_at_least(value: f64, min: f64) -> bool {
    value.is_finite() && value.fract() == 0.0 && value >= min
}

/// A percent for Other, strictly between 0 and 100, or none.
fn combine_ok(value: &Js) -> bool {
    match maybe(value) {
        None => true,
        Some(value) => value > 0.0 && value < 100.0,
    }
}

/// Columns and subgroups as the run chart, chunky-data check and capability dialogs take them:
/// one subgroup per row across 2 columns or more, or whole subgroup sizes.
fn subgroups_ok(s: &Js, one_column: bool) -> bool {
    if word(s, "layout") == "rows" {
        return items(s, "columns").len() >= 2;
    }
    if one_column && items(s, "columns").len() != 1 {
        return false;
    }
    let subgroup = field(s, "subgroup");
    word(subgroup, "kind") == "column" || whole_at_least(n(subgroup, "value"), 1.0)
}

fn family_of(kind: &str) -> &'static str {
    match kind {
        "i-mr" | "i" | "mr" => "individuals",
        "p" | "np" | "c" | "u" => "attributes",
        _ => "subgroups",
    }
}

/// What the control chart dialog lets through for a chart of this kind.
fn chart_valid(kind: &str, s: &Js) -> bool {
    let family = family_of(kind);
    let layout = word(s, "layout");
    if family != "subgroups" && layout != "column" {
        return false;
    }
    if family == "subgroups" && layout == "rows" && items(s, "columns").len() < 2 {
        return false;
    }
    let subgroup = field(s, "subgroup");
    if word(subgroup, "kind") == "number" {
        let size = n(subgroup, "value");
        if family == "subgroups" && layout == "column" && !whole_at_least(size, 2.0) {
            return false;
        }
        if (kind == "p" || kind == "np") && !whole_at_least(size, 1.0) {
            return false;
        }
        if kind == "u" && size <= 0.0 {
            return false;
        }
    }
    let mean_ok = |value: f64| {
        if kind == "p" || kind == "np" {
            value > 0.0 && value < 1.0
        } else if family == "attributes" {
            value > 0.0
        } else {
            true
        }
    };
    let historical = field(s, "historical");
    items(historical, "mean").iter().all(|value| maybe(value).is_none_or(mean_ok))
        && items(historical, "sigma").iter().all(|value| maybe(value).is_none_or(|value| value > 0.0))
}

/// What a bar chart's settings must hold together: the columns each kind of bar needs, and
/// percents only of values that add up.
fn valid_builder(s: &Js) -> bool {
    let kind = word(s, "type");
    let ys = items(s, "ys").len();
    let summary = BUILDER_SUMMARIES.contains(&kind);
    let x = is_column(s, "x");
    // A column has one role.
    let mut used: Vec<f64> = items(s, "ys").iter().filter_map(maybe).collect();
    used.extend(["x", "color", "panel", "size"].iter().filter(|role| is_column(s, role)).map(|role| n(s, role)));
    let count = used.len();
    used.sort_by(f64::total_cmp);
    used.dedup();
    let filter = field(s, "filter");
    let one = |key| maybe(field(filter, key)).is_some();
    used.len() == count
        && (ys > 0 || (summary && word(s, "statistic") == "count"))
        && (x || !(summary || kind == "scatter"))
        && (kind != "histogram" || !x)
        && (kind != "map" || is_column(s, "color"))
        && (kind == "scatter" || !is_column(s, "size"))
        && !(ys > 1 && matches!(field(s, "overlay"), Js::Bool(true)) && (is_column(s, "color") || kind == "map"))
        && (matches!(filter, Js::Null)
            || (!items(filter, "levels").is_empty() != (one("low") || one("high"))
                && !matches!((maybe(field(filter, "low")), maybe(field(filter, "high"))), (Some(low), Some(high)) if low > high)))
}

fn valid_bar_chart(s: &Js) -> bool {
    let bars = word(s, "bars");
    let (ys, categories) = (items(s, "ys").len(), items(s, "categories").len());
    if if bars == "counts" { ys > 0 || categories == 0 } else { ys == 0 } {
        return false;
    }
    if ys > 1 && categories > 1 {
        return false;
    }
    let adds = bars != "function" || ADDITIVE_STATS.contains(&word(s, "stat"));
    let two_levels = categories == 2 || (ys > 1 && (categories == 1 || bars == "table"));
    let percent = word(s, "percent");
    if percent != "none" && !adds {
        return false;
    }
    percent != "category" || two_levels
}

/// v1's `validPlot`: the distributions' parameters, and a shaded area that one distribution can show.
fn valid_plot(s: &Js) -> bool {
    let distributions = items(s, "distributions");
    if distributions.is_empty() || distributions.len() > 4 {
        return false;
    }
    let parameters_ok = distributions.iter().all(|distribution| {
        let values: Vec<f64> = items(distribution, "values").iter().map(|value| maybe(value).unwrap_or(f64::NAN)).collect();
        DistributionId::parse(word(distribution, "id")).is_some_and(|id| valid_parameters(id.spec(), &values))
    });
    if !parameters_ok {
        return false;
    }
    let shade = field(s, "shade");
    if matches!(shade, Js::Null) {
        return true;
    }
    if distributions.len() != 1 {
        return false;
    }
    let by_x = word(shade, "by") == "x";
    let area = word(shade, "area");
    let two = by_x && (area == "both" || area == "middle");
    let values: Vec<f64> = items(shade, "values").iter().map(|value| maybe(value).unwrap_or(f64::NAN)).collect();
    if values.len() != if two { 2 } else { 1 } || !values.iter().all(|value| value.is_finite()) {
        return false;
    }
    if two {
        return values[0] < values[1];
    }
    by_x || (values[0] > 0.0 && values[0] < 1.0)
}

fn chart_shape() -> Shape {
    obj(vec![
        ("columns", columns(1, MANY)),
        ("layout", layout()),
        ("subgroup", subgroup()),
        ("stage", Shape::OptionalColumn),
        ("tests", tests()),
        ("sigma", choice(SIGMA_METHODS)),
        (
            "historical",
            obj(vec![("mean", list(nullable(num()), 0, 10_000)), ("sigma", list(nullable(num_from(0.0, f64::INFINITY)), 0, 10_000))]),
        ),
    ])
}

fn capability_shape() -> Shape {
    obj(vec![
        ("layout", layout()),
        ("columns", columns(1, MANY)),
        ("subgroup", subgroup()),
        ("lsl", nullable(num())),
        ("usl", nullable(num())),
        ("target", nullable(num())),
        ("subgroupMethod", choice(SUBGROUP_METHODS)),
        ("individualMethod", choice(INDIVIDUAL_METHODS)),
        ("unbiased", Shape::Bool),
        ("historical", obj(vec![("mean", nullable(num())), ("sigma", nullable(num_from(0.0, f64::INFINITY)))])),
        ("tolerance", num_from(0.01, 100.0)),
        ("confidence", nullable(obj(vec![("level", Shape::Percent { min: 50.0, max: 99.9 }), ("sides", choice(&["two", "lower"]))]))),
        ("zValues", Shape::Bool),
        ("tests", tests()),
    ])
}

/// Tolerance intervals (P8e): columns of samples, or a sample's size, mean and standard deviation.
fn tolerance_interval_shape() -> Shape {
    obj(vec![
        ("columns", columns(0, MANY)),
        ("summary", nullable(obj(vec![("n", whole(2.0, 1e6)), ("mean", num()), ("stdev", num_from(0.0, f64::INFINITY))]))),
        ("coverage", Shape::Percent { min: 50.0, max: 99.999 }),
        ("confidence", Shape::Percent { min: 50.0, max: 99.999 }),
        ("interval", choice(&["two-sided", "lower", "upper"])),
    ])
}

/// Whether tolerance intervals have columns or a summary but not both.
fn tolerance_interval_ok(s: &Js) -> bool {
    let summarized = !matches!(field(s, "summary"), Js::Null);
    let below = |key: &str| n(s, key) > 0.0 && n(s, key) < 1.0;
    summarized == items(s, "columns").is_empty() && below("coverage") && below("confidence")
}

/// The most plans Acceptance sampling compares.
pub const MOST_PLANS: usize = 10;

/// Acceptance sampling (P8e): a plan to create from the AQL, RQL and risks, or plans to compare.
fn acceptance_shape() -> Shape {
    obj(vec![
        ("kind", choice(&["attributes", "variables"])),
        ("mode", choice(&["create", "compare"])),
        ("distribution", choice(&["binomial", "hypergeometric", "poisson"])),
        ("sigma", choice(&["unknown", "known"])),
        ("aql", Shape::Percent { min: 0.0001, max: 99.9 }),
        ("rql", Shape::Percent { min: 0.0001, max: 99.9 }),
        ("alpha", num_from(0.0, 0.5)),
        ("beta", num_from(0.0, 0.5)),
        ("lot", nullable(whole(2.0, 1e7))),
        ("sizes", list(whole(1.0, 1e9), 0, MOST_PLANS)),
        ("acceptance", list(num_from(0.0, 1e9), 0, MOST_PLANS)),
    ])
}

/// Whether an acceptance sampling plan's levels and risks are in order and, to compare, each plan
/// has its size and acceptance number (a whole number below the size by attributes, a critical
/// distance by variables), within the lot.
fn acceptance_ok(s: &Js) -> bool {
    let (aql, rql, alpha, beta) = (n(s, "aql"), n(s, "rql"), n(s, "alpha"), n(s, "beta"));
    let attributes = word(s, "kind") == "attributes";
    let lot = maybe(field(s, "lot"));
    let levels = aql > 0.0 && rql > aql && alpha > 0.0 && alpha < 0.5 && beta > 0.0 && beta < 0.5;
    let lot_ok = !(attributes && word(s, "distribution") == "hypergeometric") || lot.is_some();
    let plans = if word(s, "mode") == "compare" {
        let (sizes, acceptance) = (items(s, "sizes"), items(s, "acceptance"));
        !sizes.is_empty()
            && sizes.len() == acceptance.len()
            && sizes.iter().zip(acceptance).all(|(size, c)| match (maybe(size), maybe(c)) {
                (Some(size), Some(c)) if attributes => c.fract() == 0.0 && c < size && lot.is_none_or(|lot| size <= lot),
                (Some(size), Some(_)) => size >= 2.0,
                _ => false,
            })
    } else {
        true
    };
    levels && lot_ok && plans
}

/// The most components a VDA 5 budget takes, as the engine's `MOST_COMPONENTS`.
pub const MOST_VDA5_COMPONENTS: usize = 50;
/// How a VDA 5 component's standard uncertainty is found.
pub const VDA5_KINDS: &[&str] = &["standard", "expanded", "rectangular", "resolution", "repeatability"];

/// The VDA 5 study (P8f): an uncertainty budget's components, readings of a reference standard if
/// any, the specification and the largest capability ratios that pass.
fn vda5_shape() -> Shape {
    obj(vec![
        (
            "components",
            list(
                obj(vec![
                    ("name", Shape::Text(60)),
                    ("stage", choice(&["ms", "mp"])),
                    ("kind", choice(VDA5_KINDS)),
                    ("value", num_from(0.0, f64::INFINITY)),
                    ("k", nullable(num_from(0.0, 100.0))),
                ]),
                0,
                MOST_VDA5_COMPONENTS,
            ),
        ),
        ("readings", Shape::OptionalColumn),
        ("reference", nullable(num())),
        ("lsl", nullable(num())),
        ("usl", nullable(num())),
        ("tolerance", nullable(num_from(0.0, f64::INFINITY))),
        ("k", num_from(0.5, 10.0)),
        ("qMsLimit", Shape::Percent { min: 0.1, max: 99.9 }),
        ("qMpLimit", Shape::Percent { min: 0.1, max: 99.9 }),
        ("resolutionLimit", Shape::Percent { min: 0.1, max: 99.9 }),
    ])
}

/// A component of the measurement system or readings of a reference with its value; both limits in
/// order or a tolerance above 0; each expanded uncertainty's k above 0.
fn vda5_ok(s: &Js) -> bool {
    let components = items(s, "components");
    // An absent optional column reads as -1, so "readings" is there only when it names a column
    // (M4 review: every plain budget, the dialog's default, was refused).
    let readings = is_column(s, "readings");
    let ms = components.iter().any(|c| word(c, "stage") == "ms") || readings;
    let reference_ok = !readings || maybe(field(s, "reference")).is_some();
    let spec_ok = match (maybe(field(s, "lsl")), maybe(field(s, "usl"))) {
        (Some(l), Some(u)) => l < u,
        _ => maybe(field(s, "tolerance")).is_some_and(|t| t > 0.0),
    };
    let k_ok = components.iter().all(|c| word(c, "kind") != "expanded" || maybe(field(c, "k")).is_none_or(|k| k > 0.0));
    ms && reference_ok && spec_ok && k_ok
}

/// The most factors a multi-vari or variability chart takes (P5).
pub const MOST_VARIATION_FACTORS: usize = 4;

/// Whether a multi-vari or variability chart's factors are distinct and none is the response.
fn variation_ok(s: &Js) -> bool {
    let factors: Vec<Option<f64>> = items(s, "factors").iter().map(maybe).collect();
    let response = Some(n(s, "response"));
    factors.iter().enumerate().all(|(i, factor)| !factors[..i].contains(factor) && *factor != response)
}

/// Whether a realistic tolerance parallelogram has a cause apart from its output and at least one
/// specification limit, the lower below the upper.
fn parallelogram_ok(s: &Js) -> bool {
    let limits = match (maybe(field(s, "lsl")), maybe(field(s, "usl"))) {
        (Some(l), Some(u)) => l < u,
        (None, None) => false,
        _ => true,
    };
    n(s, "x") != n(s, "y") && limits && n(s, "level") < 1.0
}

/// The acceptance control chart (P8f): the data as a control chart's, the specification, σ if known
/// and how it is estimated, the acceptable fraction and α, and a rejectable fraction and β if any.
fn acceptance_chart_shape() -> Shape {
    obj(vec![
        ("columns", columns(1, MANY)),
        ("layout", layout()),
        ("subgroup", subgroup()),
        ("lsl", nullable(num())),
        ("usl", nullable(num())),
        ("sigma", nullable(num_from(0.0, f64::INFINITY))),
        ("sigmaMethod", choice(SIGMA_METHODS)),
        ("p1", Shape::Percent { min: 0.0001, max: 49.9 }),
        ("alpha", num_from(0.0, 0.5)),
        ("p2", nullable(Shape::Percent { min: 0.0001, max: 49.9 })),
        ("beta", num_from(0.0, 0.5)),
    ])
}

/// Components search and variables search (P5): the columns of each run's stage, what was swapped
/// and the two results.
fn dominant_search_shape() -> Shape {
    obj(vec![("stage", Shape::Column), ("name", Shape::Column), ("best", Shape::Column), ("worst", Shape::Column)])
}

/// The four columns told apart.
fn dominant_search_ok(s: &Js) -> bool {
    let columns = [n(s, "stage"), n(s, "name"), n(s, "best"), n(s, "worst")];
    columns.iter().enumerate().all(|(i, a)| columns[i + 1..].iter().all(|b| a != b))
}

/// The concentration chart (P5): zones, or x and y on a grid of columns × rows over the part's
/// extent, with optional counts and zone areas, and the seed and simulations of the small-count p-value.
fn concentration_shape() -> Shape {
    obj(vec![
        ("layout", choice(&["zones", "grid"])),
        ("zones", Shape::OptionalColumn),
        ("x", Shape::OptionalColumn),
        ("y", Shape::OptionalColumn),
        ("counts", Shape::OptionalColumn),
        ("areas", Shape::OptionalColumn),
        ("columns", whole(1.0, 100.0)),
        ("rows", whole(1.0, 100.0)),
        ("xFrom", nullable(num())),
        ("xTo", nullable(num())),
        ("yFrom", nullable(num())),
        ("yTo", nullable(num())),
        ("seed", whole(0.0, 9_007_199_254_740_991.0)),
        ("simulations", whole(100.0, 1_000_000.0)),
    ])
}

/// The columns each layout needs, told apart from the counts and areas; each extent given in full
/// and in order; at least 2 cells.
fn concentration_ok(s: &Js) -> bool {
    let given = |key: &str| n(s, key) >= 0.0;
    let extent = |from: &str, to: &str| match (maybe(field(s, from)), maybe(field(s, to))) {
        (Some(a), Some(b)) => a < b,
        (None, None) => true,
        _ => false,
    };
    let counts = n(s, "counts");
    match word(s, "layout") {
        "zones" => {
            let zones = n(s, "zones");
            given("zones") && counts != zones && (!given("areas") || (n(s, "areas") != zones && n(s, "areas") != counts))
        }
        _ => {
            let (x, y) = (n(s, "x"), n(s, "y"));
            given("x")
                && given("y")
                && x != y
                && counts != x
                && counts != y
                && n(s, "columns") * n(s, "rows") >= 2.0
                && extent("xFrom", "xTo")
                && extent("yFrom", "yTo")
        }
    }
}

/// The data as the time-weighted charts take them; a limit, both in order; σ, α and β above 0; a
/// rejectable fraction above the acceptable one.
fn acceptance_chart_ok(s: &Js) -> bool {
    let limits = match (maybe(field(s, "lsl")), maybe(field(s, "usl"))) {
        (Some(l), Some(u)) => l < u,
        (None, None) => false,
        _ => true,
    };
    let p1 = n(s, "p1");
    let p2_ok = maybe(field(s, "p2")).is_none_or(|p2| p2 > p1 && p2 < 0.5);
    time_weighted_ok(s) && limits && p1 > 0.0 && p1 < 0.5 && n(s, "alpha") > 0.0 && n(s, "beta") > 0.0 && p2_ok
}

/// Pre-Control (P5): a column of readings in production order, the specification limits and, with
/// one limit, the target.
fn pre_control_shape() -> Shape {
    obj(vec![("column", Shape::Column), ("lsl", nullable(num())), ("usl", nullable(num())), ("target", nullable(num()))])
}

/// A limit at least; both in order, with no target; an upper limit alone above the target (0 if
/// none); a lower limit alone below a target.
fn pre_control_ok(s: &Js) -> bool {
    let target = maybe(field(s, "target"));
    match (maybe(field(s, "lsl")), maybe(field(s, "usl"))) {
        (Some(l), Some(u)) => l < u && target.is_none(),
        (None, Some(u)) => target.unwrap_or(0.0) < u,
        (Some(l), None) => target.is_some_and(|t| t > l),
        (None, None) => false,
    }
}

/// Winters' method's models.
pub const WINTERS_MODELS: &[&str] = &["multiplicative", "additive"];

/// Winters' method (P9): a column in time order, the seasonal length, the model, the level, trend
/// and seasonal weights or a search for the best ones, the forecasts, their origin (null for the
/// last value) and the confidence level of their limits.
fn winters_shape() -> Shape {
    obj(vec![
        ("column", Shape::Column),
        ("length", whole(2.0, 50_000.0)),
        ("model", choice(WINTERS_MODELS)),
        ("level", num_from(0.0, 1.0)),
        ("trend", num_from(0.0, 1.0)),
        ("seasonal", num_from(0.0, 1.0)),
        ("optimize", Shape::Bool),
        ("forecasts", whole(0.0, 10_000.0)),
        ("origin", nullable(whole(1.0, 100_000.0))),
        ("confidence", Shape::Percent { min: 50.0, max: 99.99 }),
    ])
}

/// A confidence level below 100%.
fn winters_ok(s: &Js) -> bool {
    n(s, "confidence") < 1.0
}

/// The mixed effects model's (P11) terms: the factors alone, their two-way interactions too, every
/// interaction up to four factors, or the ones chosen.
pub const MIXED_MODELS: &[&str] = &["main", "twoWay", "full", "chosen"];

/// A mixed effects model (P11): the response, the fixed factors, the random ones and the
/// covariates, which factor is nested in which, the terms (each one's columns, when chosen), how the
/// variances are estimated and the fixed terms tested, and what to report.
fn mixed_shape() -> Shape {
    obj(vec![
        ("response", Shape::Column),
        ("fixed", columns(0, MANY)),
        ("random", columns(1, MANY)),
        ("covariates", columns(0, MANY)),
        ("nested", list(obj(vec![("factor", Shape::Column), ("within", Shape::Column)]), 0, 40)),
        ("model", choice(MIXED_MODELS)),
        ("terms", list(columns(1, 4), 0, 60)),
        ("method", choice(&["reml", "ml"])),
        ("test", choice(&["kenwardRoger", "satterthwaite"])),
        ("means", Shape::Bool),
        ("comparisons", Shape::Bool),
        ("residuals", Shape::Bool),
        ("predict", Shape::Bool),
        ("level", means_level()),
    ])
}

/// Each column given once, the nesting among the factors, and terms of the model's own columns when
/// they are chosen.
fn mixed_ok(s: &Js) -> bool {
    let of = |key: &str| -> Vec<f64> { items(s, key).iter().filter_map(maybe).collect() };
    let factors: Vec<f64> = of("fixed").into_iter().chain(of("random")).collect();
    let all: Vec<f64> = factors.iter().copied().chain(of("covariates")).chain([n(s, "response")]).collect();
    let distinct = |all: &[f64]| all.iter().enumerate().all(|(i, a)| !all[..i].contains(a));
    let nested = items(s, "nested").iter().all(|pair| {
        let (factor, within) = (n(pair, "factor"), n(pair, "within"));
        factor != within && factors.contains(&factor) && factors.contains(&within)
    });
    let terms: Vec<Vec<f64>> = items(s, "terms")
        .iter()
        .map(|term| if let Js::Array(columns) = term { columns.iter().filter_map(maybe).collect() } else { Vec::new() })
        .collect();
    let predictors = &all[..all.len() - 1];
    let chosen = word(s, "model") != "chosen"
        || (!terms.is_empty() && terms.iter().all(|term| distinct(term) && term.iter().all(|c| predictors.contains(c))));
    distinct(&all) && nested && chosen
}

/// An expanded gage R&R study (P11): the parts, the operators (if any) and up to eight more factors,
/// which are fixed, which besides the parts are the process's own, which is nested in which, the
/// terms, and the crossed study's α, study variation and specification.
fn expanded_gage_shape() -> Shape {
    obj(vec![
        ("part", Shape::Column),
        ("operator", Shape::OptionalColumn),
        ("factors", columns(0, 8)),
        ("column", Shape::Column),
        ("fixed", columns(0, 10)),
        ("process", columns(0, 8)),
        ("nested", list(obj(vec![("factor", Shape::Column), ("within", Shape::Column)]), 0, 40)),
        ("model", choice(MIXED_MODELS)),
        ("terms", list(columns(1, 4), 0, 60)),
        ("alpha", num_from(0.0, 1.0)),
        ("multiplier", num_from(0.0, 100.0)),
        ("lower", nullable(num())),
        ("upper", nullable(num())),
        ("tolerance", nullable(num_from(0.0, f64::INFINITY))),
        ("historical", nullable(num_from(0.0, f64::INFINITY))),
    ])
}

/// The crossed study's rules, each column given once, the fixed factors, the process's and the
/// nesting among the study's own, and terms of them, the parts' among them, when they are chosen.
fn expanded_gage_ok(s: &Js) -> bool {
    let of = |key: &str| -> Vec<f64> { items(s, key).iter().filter_map(maybe).collect() };
    let distinct = |all: &[f64]| all.iter().enumerate().all(|(i, a)| !all[..i].contains(a));
    let (part, operator, more) = (n(s, "part"), n(s, "operator"), of("factors"));
    let factors: Vec<f64> = [part].into_iter().chain((operator >= 0.0).then_some(operator)).chain(more.iter().copied()).collect();
    let all: Vec<f64> = factors.iter().copied().chain([n(s, "column")]).collect();
    let (fixed, process) = (of("fixed"), of("process"));
    let nested = items(s, "nested").iter().all(|pair| {
        let (factor, within) = (n(pair, "factor"), n(pair, "within"));
        factor != within && factors.contains(&factor) && factors.contains(&within)
    });
    let terms: Vec<Vec<f64>> = items(s, "terms")
        .iter()
        .map(|term| if let Js::Array(columns) = term { columns.iter().filter_map(maybe).collect() } else { Vec::new() })
        .collect();
    let chosen = word(s, "model") != "chosen"
        || (terms.contains(&vec![part]) && terms.iter().all(|term| distinct(term) && term.iter().all(|c| factors.contains(c))));
    distinct(&all)
        && distinct(&fixed)
        && fixed.iter().all(|c| factors.contains(c))
        && distinct(&process)
        && process.iter().all(|c| more.contains(c))
        && nested
        && chosen
        && n(s, "alpha") > 0.0
        && gage_ok(s, true)
}

/// ARIMA's methods and constants, the best ARIMA's criteria, and the Dickey-Fuller test's terms and
/// ways to choose its lagged changes (P11).
pub const ARIMA_METHODS: &[&str] = &["likelihood", "leastSquares"];
pub const ARIMA_CONSTANTS: &[&str] = &["with", "without", "both"];
pub const ARIMA_CRITERIA: &[&str] = &["aicc", "aic", "bic"];
pub const DICKEY_FULLER_TERMS: &[&str] = &["none", "constant", "trend", "quadratic"];
pub const DICKEY_FULLER_CHOICES: &[&str] = &["aic", "bic", "t", "given"];

/// ARIMA (P11): a column in time order; p, d and q; P, D and Q with the length of the season (1
/// without one); a constant; maximum likelihood or least squares; starting values, one a term, or
/// null; the forecasts, their origin (null for the last value) and the confidence level of their
/// limits; and whether to draw the residuals.
fn arima_shape() -> Shape {
    obj(vec![
        ("column", Shape::Column),
        ("ar", whole(0.0, 5.0)),
        ("difference", whole(0.0, 3.0)),
        ("ma", whole(0.0, 5.0)),
        ("seasonalAr", whole(0.0, 3.0)),
        ("seasonalDifference", whole(0.0, 2.0)),
        ("seasonalMa", whole(0.0, 3.0)),
        ("period", whole(1.0, 366.0)),
        ("constant", Shape::Bool),
        ("method", choice(ARIMA_METHODS)),
        ("start", nullable(Shape::List { item: Box::new(num()), min: 1, max: 16 })),
        ("forecasts", whole(0.0, 1000.0)),
        ("origin", nullable(whole(1.0, 100_000.0))),
        ("confidence", Shape::Percent { min: 50.0, max: 99.99 }),
        ("residuals", Shape::Bool),
    ])
}

/// Forecast with best ARIMA (P11): the differences, the season's length (1 without one), the most
/// terms of each kind and in all, the constant, the criterion, and the forecasts as in ARIMA.
fn best_arima_shape() -> Shape {
    obj(vec![
        ("column", Shape::Column),
        ("difference", whole(0.0, 3.0)),
        ("seasonalDifference", whole(0.0, 2.0)),
        ("period", whole(1.0, 366.0)),
        ("mostAr", whole(0.0, 5.0)),
        ("mostMa", whole(0.0, 5.0)),
        ("mostSeasonalAr", whole(0.0, 3.0)),
        ("mostSeasonalMa", whole(0.0, 3.0)),
        ("mostTerms", whole(0.0, 16.0)),
        ("constant", choice(ARIMA_CONSTANTS)),
        ("criterion", choice(ARIMA_CRITERIA)),
        ("forecasts", whole(0.0, 1000.0)),
        ("origin", nullable(whole(1.0, 100_000.0))),
        ("confidence", Shape::Percent { min: 50.0, max: 99.99 }),
        ("residuals", Shape::Bool),
    ])
}

/// The augmented Dickey-Fuller test (P11): the regression's terms, how its lagged changes are chosen
/// (given: `lags` of them; else `lags` is the most tried, null for the usual rule), the differences
/// taken first and the significance level.
fn dickey_fuller_shape() -> Shape {
    obj(vec![
        ("column", Shape::Column),
        ("terms", choice(DICKEY_FULLER_TERMS)),
        ("choice", choice(DICKEY_FULLER_CHOICES)),
        ("lags", nullable(whole(0.0, 5000.0))),
        ("difference", whole(0.0, 2.0)),
        ("alpha", num_from(0.0, 1.0)),
    ])
}

/// What the three commands' settings must also meet: a season's length where a seasonal part asks
/// for one, as many starting values as terms, a number of lagged changes where it is given.
fn arima_ok(id: &str, s: &Js) -> bool {
    if id == "stat.time-series.dickey-fuller" {
        let alpha = n(s, "alpha");
        return alpha > 0.0 && alpha < 1.0 && (word(s, "choice") != "given" || maybe(field(s, "lags")).is_some());
    }
    let total = |keys: &[&str]| keys.iter().map(|key| n(s, key)).sum::<f64>();
    let seasonal = total(if id == "stat.time-series.arima" {
        &["seasonalAr", "seasonalDifference", "seasonalMa"]
    } else {
        &["mostSeasonalAr", "seasonalDifference", "mostSeasonalMa"]
    });
    let start = matches!(field(s, "start"), Js::Array(start) if start.len() as f64 != total(&["ar", "ma", "seasonalAr", "seasonalMa"]));
    n(s, "confidence") < 1.0 && (seasonal == 0.0 || n(s, "period") >= 2.0) && !start
}

/// How Cox regression handles failures at the same time, and the time scales of its test of
/// proportional hazards (P11).
pub const COX_TIES: &[&str] = &["efron", "breslow", "exact"];
pub const COX_TRANSFORMS: &[&str] = &["km", "identity", "log", "rank"];

/// Cox regression (P11): the times, when each row came under observation, the column that says
/// which units were still running and its value for them (null: read from the values), the
/// predictors and the model on them, up to two columns of strata, a column of clusters, the ties,
/// the level, the proportional hazards test's scale, the times to give the survival at, whether to
/// draw the residuals and whether to predict the rows with no time.
fn cox_shape() -> Shape {
    obj(vec![
        ("time", Shape::Column),
        ("start", Shape::OptionalColumn),
        ("status", Shape::OptionalColumn),
        ("censored", nullable(Shape::Text(200))),
        ("continuous", columns(0, MANY)),
        ("categorical", columns(0, MANY)),
        ("model", choice(REGRESSION_MODELS)),
        ("strata", columns(0, 2)),
        ("cluster", Shape::OptionalColumn),
        ("ties", choice(COX_TIES)),
        ("level", means_level()),
        ("transform", choice(COX_TRANSFORMS)),
        ("times", list(num_from(0.0, f64::MAX), 0, 50)),
        ("residuals", Shape::Bool),
        ("predict", Shape::Bool),
    ])
}

/// The models of repairable systems, and how the power law is fitted (P11).
pub const REPAIR_MODELS: &[&str] = &["power-law", "poisson"];
pub const REPAIR_METHODS: &[&str] = &["ml", "conditional", "least-squares"];

/// Repairable systems (P11): the ages, the column that tells a repair from the end of a watch and
/// its value for the latter (null: read from the values), the systems, their groups, what each
/// repair cost, the model and its method, the level, the ages to give the estimates at and how far
/// ahead to expect repairs.
fn repairable_shape() -> Shape {
    obj(vec![
        ("time", Shape::Column),
        ("status", Shape::OptionalColumn),
        ("ended", nullable(Shape::Text(200))),
        ("system", Shape::OptionalColumn),
        ("group", Shape::OptionalColumn),
        ("cost", Shape::OptionalColumn),
        ("model", choice(REPAIR_MODELS)),
        ("method", choice(REPAIR_METHODS)),
        ("level", means_level()),
        ("at", list(num_from(0.0, f64::MAX), 0, 50)),
        ("ahead", nullable(num_from(0.0, f64::MAX))),
    ])
}

/// Each column has one part to play, and the ages and the time ahead are above 0.
fn repairable_ok(s: &Js) -> bool {
    let mut used = vec![n(s, "time")];
    used.extend(["status", "system", "group", "cost"].into_iter().filter(|key| is_column(s, key)).map(|key| n(s, key)));
    let count = used.len();
    used.sort_by(f64::total_cmp);
    used.dedup();
    used.len() == count
        && items(s, "at").iter().filter_map(maybe).all(|age| age > 0.0)
        && s.get("ahead").and_then(maybe).is_none_or(|ahead| ahead > 0.0)
}

/// At least one predictor, and no column with two parts to play (a column of clusters may also be a
/// stratum or a predictor).
fn cox_ok(s: &Js) -> bool {
    let predictors: Vec<f64> = items(s, "continuous").iter().chain(items(s, "categorical")).filter_map(maybe).collect();
    let mut used = predictors.clone();
    used.extend(items(s, "strata").iter().filter_map(maybe));
    used.push(n(s, "time"));
    used.extend(["start", "status"].into_iter().filter(|key| is_column(s, key)).map(|key| n(s, key)));
    let count = used.len();
    used.sort_by(f64::total_cmp);
    used.dedup();
    !predictors.is_empty() && used.len() == count && (!is_column(s, "cluster") || n(s, "cluster") != n(s, "time"))
}

/// The distributions of life data, those with a threshold after those they come from.
pub const LIFE_DISTRIBUTIONS: &[&str] = &[
    "weibull",
    "lognormal",
    "exponential",
    "loglogistic",
    "weibull3",
    "lognormal3",
    "exponential2",
    "loglogistic3",
    "smallest-extreme",
    "largest-extreme",
    "normal",
    "logistic",
];
/// What the distribution analysis of life data answers: how long units last by one distribution,
/// which distribution fits, how long they last with no distribution, or by each way to fail.
pub const LIFE_ANALYSES: &[&str] = &["fit", "compare", "survival", "modes"];
/// The fitted distribution's method, the points of its plot and the estimate without a distribution.
pub const LIFE_METHODS: &[&str] = &["ml", "ls"];
pub const LIFE_POSITIONS: &[&str] = &["median", "herd-johnson", "modified-km", "km"];
pub const LIFE_ESTIMATES: &[&str] = &["kaplan-meier", "actuarial"];

/// The distribution analysis of life data (P11): the times, or the last time a unit was seen
/// running and the first it was found failed; what says a unit still ran (a column with its word, a
/// time or a number of failures the test stopped at); frequencies, groups and ways to fail; the
/// question with its distributions and options; and the percents and times to report.
fn life_distribution_shape() -> Shape {
    obj(vec![
        ("time", Shape::Column),
        ("end", Shape::OptionalColumn),
        ("status", Shape::OptionalColumn),
        ("censored", nullable(Shape::Text(200))),
        ("stopTime", nullable(num())),
        ("stopFailures", nullable(whole(1.0, 50_000.0))),
        ("frequencies", Shape::OptionalColumn),
        ("group", Shape::OptionalColumn),
        ("mode", Shape::OptionalColumn),
        ("analysis", choice(LIFE_ANALYSES)),
        ("distribution", choice(LIFE_DISTRIBUTIONS)),
        ("distributions", list(choice(LIFE_DISTRIBUTIONS), 1, LIFE_DISTRIBUTIONS.len())),
        ("method", choice(LIFE_METHODS)),
        ("assumed", nullable(num_from(0.001, 1000.0))),
        ("positions", choice(LIFE_POSITIONS)),
        ("estimate", choice(LIFE_ESTIMATES)),
        ("cuts", list(num_from(0.0, f64::INFINITY), 0, 100)),
        ("percents", list(num_from(0.0001, 99.9999), 0, 100)),
        ("times", list(num(), 0, 100)),
        ("confidence", Shape::Percent { min: 50.0, max: 99.99 }),
    ])
}

/// Whether a distribution of life data has a threshold, and one to assume a shape or scale for.
pub fn life_threshold(distribution: &str) -> bool {
    matches!(distribution, "weibull3" | "lognormal3" | "exponential2" | "loglogistic3")
}
pub fn life_assumes(distribution: &str) -> bool {
    !life_threshold(distribution) && distribution != "exponential"
}

/// No column used twice, but the column that says what failed may say what still ran; looks now and
/// then with nothing else that says so; the ways to fail with their column; a distribution once; and
/// a shape or scale assumed only where there is one.
fn life_distribution_ok(s: &Js) -> bool {
    let given = |key: &str| is_column(s, key);
    let used: Vec<f64> = ["time", "end", "status", "frequencies", "group", "mode"]
        .iter()
        .filter(|key| given(key) && !(**key == "status" && n(s, "status") == n(s, "mode")))
        .map(|key| n(s, key))
        .collect();
    let distinct = used.iter().enumerate().all(|(i, c)| !used[..i].contains(c));
    let looks = !given("end")
        || !(given("status") || given("mode") || maybe(field(s, "stopTime")).is_some() || maybe(field(s, "stopFailures")).is_some());
    let word_given = given("status") || matches!(field(s, "censored"), Js::Null);
    let analysis = word(s, "analysis");
    let distribution = word(s, "distribution");
    let modes = if analysis == "modes" { given("mode") && !life_threshold(distribution) } else { !given("mode") };
    let assumed = maybe(field(s, "assumed")).is_none() || (analysis == "fit" && life_assumes(distribution));
    let several = items(s, "distributions");
    let once = several.iter().enumerate().all(|(i, d)| !several[..i].contains(d));
    distinct && looks && word_given && modes && assumed && once && n(s, "confidence") < 1.0
}

/// The OEE calculator's time units.
pub const OEE_UNITS: &[&str] = &["minutes", "hours", "seconds"];
/// Cluster observations and Cluster variables (P9): 2 to 50 columns, for observations a column of
/// labels and whether to standardize, the distance and linkage, and the final partition by a
/// number of clusters or a similarity level.
fn cluster_shape(variables: bool) -> Shape {
    let mut fields = vec![("columns", columns(2, 50))];
    if variables {
        fields.push(("distance", choice(&["correlation", "absolute"])));
    } else {
        fields.push(("labels", Shape::OptionalColumn));
        fields.push(("standardize", Shape::Bool));
        fields.push(("distance", choice(&["euclidean", "squaredEuclidean", "manhattan", "pearson", "squaredPearson"])));
    }
    fields.extend([
        ("linkage", choice(&["single", "complete", "average", "centroid", "median", "mcquitty", "ward"])),
        ("partition", choice(&["clusters", "similarity"])),
        ("clusters", whole(1.0, 2000.0)),
        ("similarity", nullable(num())),
    ]);
    obj(fields)
}

/// No column given twice, the labels not among the measurements, and a similarity level when the
/// partition is by one.
fn cluster_ok(s: &Js) -> bool {
    let chosen: Vec<f64> = items(s, "columns").iter().filter_map(maybe).collect();
    let distinct = chosen.iter().enumerate().all(|(i, c)| !chosen[..i].contains(c));
    let labels_apart = !is_column(s, "labels") || !chosen.contains(&n(s, "labels"));
    let level = word(s, "partition") != "similarity" || maybe(field(s, "similarity")).is_some_and(f64::is_finite);
    distinct && labels_apart && level
}

/// A parallel coordinates plot (P10): each column once and not the groups', each flipped axis one of
/// them, and a group to put on top only when there are groups.
fn parallel_ok(s: &Js) -> bool {
    let of = |key: &str| -> Vec<f64> { items(s, key).iter().filter_map(maybe).collect() };
    let (chosen, flipped) = (of("columns"), of("flipped"));
    let once = |list: &[f64]| list.iter().enumerate().all(|(i, c)| !list[..i].contains(c));
    once(&chosen)
        && once(&flipped)
        && flipped.iter().all(|c| chosen.contains(c))
        && !chosen.contains(&n(s, "group"))
        && (is_column(s, "group") || matches!(field(s, "top"), Js::Null))
}

/// A binned scatterplot (P10): two columns, and the numbers of bins or the widths its rule needs.
fn binned_ok(s: &Js) -> bool {
    let given = |key: &str| maybe(field(s, key)).is_some_and(|v| v > 0.0);
    n(s, "x") != n(s, "y")
        && match word(s, "rule") {
            "count" => given("xBins") && given("yBins"),
            "width" => given("xWidth") && given("yWidth"),
            _ => true,
        }
}

/// A wafer plot (P10): a column for each part, a diameter above twice the edge exclusion, and a
/// target when the colors part from it.
fn wafer_ok(s: &Js) -> bool {
    let mut used = vec![n(s, "x"), n(s, "y"), n(s, "value")];
    if is_column(s, "wafer") {
        used.push(n(s, "wafer"));
    }
    let apart = used.iter().enumerate().all(|(i, c)| !used[..i].contains(c));
    let target = word(s, "measure") == "code" || word(s, "scale") != "diverging" || maybe(field(s, "target")).is_some();
    apart && target && maybe(field(s, "diameter")).is_none_or(|d| d > 2.0 * n(s, "exclusion"))
}

/// The units of its ideal cycle time.
pub const OEE_CYCLE_UNITS: &[&str] = &["seconds", "minutes", "hours"];

/// The OEE calculator (P5): rows of planned time, downtime (or its breakdowns and setups), small
/// stops, the ideal cycle time (a column or one number), total and good counts and startup rejects,
/// or one set of numbers typed in.
fn oee_shape() -> Shape {
    let typed = || nullable(num_from(0.0, f64::INFINITY));
    obj(vec![
        ("entry", choice(&["columns", "numbers"])),
        ("labels", Shape::OptionalColumn),
        ("planned", Shape::OptionalColumn),
        ("downtime", Shape::OptionalColumn),
        ("breakdowns", Shape::OptionalColumn),
        ("setups", Shape::OptionalColumn),
        ("smallStops", Shape::OptionalColumn),
        ("cycle", Shape::OptionalColumn),
        ("cycleValue", typed()),
        ("total", Shape::OptionalColumn),
        ("good", Shape::OptionalColumn),
        ("startupRejects", Shape::OptionalColumn),
        (
            "numbers",
            obj(vec![
                ("planned", typed()),
                ("downtime", typed()),
                ("breakdowns", typed()),
                ("setups", typed()),
                ("smallStops", typed()),
                ("total", typed()),
                ("good", typed()),
                ("startupRejects", typed()),
            ]),
        ),
        ("timeUnit", choice(OEE_UNITS)),
        ("cycleUnit", choice(OEE_CYCLE_UNITS)),
    ])
}

/// With columns: the planned time, total and good counts, and the ideal cycle time as a column or
/// a number above 0, the downtime not given with its breakdowns or setups. With numbers: the
/// planned time, the counts and the cycle time.
fn oee_ok(s: &Js) -> bool {
    let cycle_value = maybe(field(s, "cycleValue")).is_some_and(|c| c > 0.0);
    if word(s, "entry") == "numbers" {
        let typed = field(s, "numbers");
        let has = |key| maybe(field(typed, key)).is_some();
        let split = has("breakdowns") || has("setups");
        return cycle_value && has("planned") && has("total") && has("good") && !(split && has("downtime"));
    }
    let split = is_column(s, "breakdowns") || is_column(s, "setups");
    is_column(s, "planned")
        && is_column(s, "total")
        && is_column(s, "good")
        && (is_column(s, "cycle") || cycle_value)
        && !(split && is_column(s, "downtime"))
}

/// The most values and forecasts a time series takes (P9), as the engine's.
pub const MOST_SERIES_VALUES: f64 = 100_000.0;
pub const MOST_FORECASTS: f64 = 1000.0;

/// Moving average, single and double exponential smoothing (P9): a column in time order, the
/// moving average's length and whether it is centered or the weights (chosen or given), and how
/// many forecasts from which period.
fn smoothing_shape(id: &str) -> Shape {
    let mut fields = vec![("column", Shape::Column)];
    match id {
        "stat.time-series.moving-average" => {
            fields.extend([("length", whole(1.0, MOST_SERIES_VALUES)), ("centered", Shape::Bool)]);
        }
        "stat.time-series.double-exponential" => {
            fields.extend([("optimal", Shape::Bool), ("alpha", num_from(0.0, 1.0)), ("gamma", num_from(0.0, 1.0))]);
        }
        _ => fields.extend([("optimal", Shape::Bool), ("alpha", num_from(0.0, 1.0))]),
    }
    fields.extend([("forecasts", whole(0.0, MOST_FORECASTS)), ("origin", nullable(whole(1.0, MOST_SERIES_VALUES)))]);
    obj(fields)
}

/// The capability analyses beyond the normal (P8d), by their menu id.
fn capability_more_kind(id: &str) -> Option<&str> {
    match id {
        "stat.quality.box-cox" => Some("box-cox"),
        _ => id
            .strip_prefix("stat.quality.capability.")
            .filter(|kind| matches!(*kind, "nonnormal" | "nonparametric" | "between-within" | "batch" | "binomial" | "poisson")),
    }
}

const CAPABILITY_DISTRIBUTIONS: &[&str] = &["lognormal", "weibull", "gamma", "exponential", "smallest-extreme", "largest-extreme"];

fn capability_more_shape(analysis: &str) -> Shape {
    let limits = [("lsl", nullable(num())), ("usl", nullable(num()))];
    let confidence = ("confidence", Shape::Percent { min: 50.0, max: 99.99 });
    let mut fields = match analysis {
        "between-within" | "batch" => vec![("layout", layout()), ("columns", columns(1, MANY)), ("subgroup", subgroup())],
        "binomial" | "poisson" => vec![("columns", columns(1, 1)), ("size", subgroup())],
        _ => vec![("columns", columns(1, 1))],
    };
    if !matches!(analysis, "binomial" | "poisson") {
        fields.extend(limits);
    }
    match analysis {
        "nonnormal" => fields.push(("distribution", choice(CAPABILITY_DISTRIBUTIONS))),
        "nonparametric" => fields.push(confidence),
        "box-cox" => fields.extend([("lambdaChoice", choice(&["optimal", "rounded", "given"])), ("lambda", nullable(num_from(-5.0, 5.0)))]),
        "between-within" => fields.extend([("method", choice(&["pooled", "rbar", "sbar"])), ("unbiased", Shape::Bool)]),
        "binomial" => fields.push(confidence),
        "poisson" => fields.extend([confidence, ("opportunities", nullable(num_from(0.0, 1e15)))]),
        _ => {}
    }
    obj(fields)
}

/// The rules a capability analysis beyond the normal keeps beyond its shape.
fn capability_more_ok(analysis: &str, s: &Js) -> bool {
    let (lsl, usl) = (maybe(field(s, "lsl")), maybe(field(s, "usl")));
    let ordered = match (lsl, usl) {
        (Some(lsl), Some(usl)) => lsl < usl,
        _ => true,
    };
    match analysis {
        "binomial" | "poisson" => {
            let size = field(s, "size");
            let count = items(s, "columns").first().map_or(f64::NAN, |column| match column {
                Js::Number(index) => *index,
                _ => f64::NAN,
            });
            let size_ok = if word(size, "kind") == "column" {
                n(size, "column") != count
            } else {
                let value = n(size, "value");
                if analysis == "binomial" { whole_at_least(value, 1.0) } else { value > 0.0 }
            };
            size_ok && maybe(field(s, "opportunities")).is_none_or(|o| o > 0.0)
        }
        "box-cox" => ordered && (word(s, "lambdaChoice") != "given" || maybe(field(s, "lambda")).is_some()),
        "between-within" | "batch" => {
            subgroups_ok(s, true)
                && (lsl.is_some() || usl.is_some())
                && ordered
                && (word(s, "layout") == "rows" || {
                    let subgroup = field(s, "subgroup");
                    word(subgroup, "kind") == "column" || n(subgroup, "value") >= 2.0
                })
        }
        _ => (lsl.is_some() || usl.is_some()) && ordered,
    }
}

fn grouped_shape() -> Shape {
    obj(vec![("columns", columns(1, MANY)), ("group", Shape::OptionalColumn), ("showMean", Shape::Bool)])
}

/// The kind of control chart a command draws, if it draws one.
fn chart_kind(id: &str) -> Option<&str> {
    id.strip_prefix("stat.control-charts.")
        .and_then(|rest| rest.split_once('.'))
        .filter(|(family, _)| matches!(*family, "subgroups" | "individuals" | "attributes"))
        .map(|(_, kind)| kind)
        .filter(|kind| !SPECIAL_CHARTS.contains(kind))
}

/// The charts of P8b, with settings of their own though they sit among the Shewhart charts.
const SPECIAL_CHARTS: [&str; 5] = ["laney-p", "laney-u", "z-mr", "i-mr-r-s", "zone"];

/// The kind of P8b chart a command draws, if it draws one.
fn special_kind(id: &str) -> Option<&str> {
    id.strip_prefix("stat.control-charts.")
        .and_then(|rest| rest.split_once('.'))
        .map(|(_, kind)| kind)
        .filter(|kind| SPECIAL_CHARTS.contains(kind))
}

/// The P8b charts' settings: Laney's counts and sizes with p̄ or ū and σ_z if known; the Z-MR
/// chart's values by part with known means and standard deviations by row and how σ is estimated;
/// the I-MR-R/S and zone charts' subgroups as a control chart's, the zone chart's μ, σ, weights and
/// whether a signal starts the score afresh.
fn special_shape(kind: &str) -> Shape {
    match kind {
        "laney-p" | "laney-u" => obj(vec![
            ("columns", columns(1, 1)),
            ("subgroup", subgroup()),
            ("tests", tests()),
            ("mean", nullable(num_from(0.0, f64::INFINITY))),
            ("sigma", nullable(num_from(0.0, f64::INFINITY))),
        ]),
        "z-mr" => obj(vec![
            ("columns", columns(1, 1)),
            ("part", Shape::Column),
            ("means", Shape::OptionalColumn),
            ("sigmas", Shape::OptionalColumn),
            ("sigmaBy", choice(&["constant", "relative", "parts", "runs"])),
            ("tests", tests()),
        ]),
        "i-mr-r-s" => obj(vec![
            ("columns", columns(1, MANY)),
            ("layout", layout()),
            ("subgroup", subgroup()),
            ("sigmaMethod", choice(SIGMA_METHODS)),
            ("within", choice(&["r", "s"])),
            ("tests", tests()),
        ]),
        _ => obj(vec![
            ("columns", columns(1, MANY)),
            ("layout", layout()),
            ("subgroup", subgroup()),
            ("sigmaMethod", choice(SIGMA_METHODS)),
            ("mean", nullable(num())),
            ("sigma", nullable(num_from(0.0, f64::INFINITY))),
            ("weights", list(num_from(0.0, 1000.0), 4, 4)),
            ("reset", Shape::Bool),
        ]),
    }
}

/// The data as each P8b chart takes it, a σ or σ_z above 0, a proportion below 1, and zone
/// weights that do not fall from one zone to the next with the last above 0.
fn special_ok(kind: &str, s: &Js) -> bool {
    let count = items(s, "columns").len();
    let first = items(s, "columns").first().and_then(maybe).unwrap_or(f64::NAN);
    let positive = |key: &str| match field(s, key) {
        Js::Number(x) => *x > 0.0,
        _ => true,
    };
    let subgroups_ok = || {
        if word(s, "layout") == "rows" {
            count >= 2
        } else {
            count == 1
                && match field(field(s, "subgroup"), "kind") {
                    Js::String(kind) if kind == "number" => whole_at_least(n(field(s, "subgroup"), "value"), 1.0),
                    _ => n(field(s, "subgroup"), "column") != first,
                }
        }
    };
    match kind {
        "laney-p" | "laney-u" => {
            let sizes_ok = match field(field(s, "subgroup"), "kind") {
                Js::String(k) if k == "number" => n(field(s, "subgroup"), "value") > 0.0,
                _ => n(field(s, "subgroup"), "column") != first,
            };
            let rate_ok = match field(s, "mean") {
                Js::Number(x) => *x > 0.0 && (kind == "laney-u" || *x < 1.0),
                _ => true,
            };
            count == 1 && sizes_ok && rate_ok && positive("sigma")
        }
        "z-mr" => count == 1 && n(s, "part") != first,
        "i-mr-r-s" => subgroups_ok(),
        _ => {
            let weights: Vec<f64> = items(s, "weights").iter().filter_map(maybe).collect();
            subgroups_ok()
                && positive("sigma")
                && weights.len() == 4
                && weights.windows(2).all(|pair| pair[0] <= pair[1])
                && weights[3] > 0.0
        }
    }
}

/// The rare event charts' settings (P8c): the gaps or times in one column, how many of the first
/// set the lines, the T chart's distribution, the parameters if known, the limits' width and test
/// 2's run.
fn rare_shape() -> Shape {
    obj(vec![
        ("columns", columns(1, 1)),
        ("baseline", nullable(whole(2.0, 1e9))),
        ("distribution", choice(&["weibull", "exponential"])),
        ("p", nullable(num_from(0.0, 1.0))),
        ("scale", nullable(num_from(0.0, f64::INFINITY))),
        ("shape", nullable(num_from(0.0, f64::INFINITY))),
        ("k", num_from(0.0, 10.0)),
        ("tests", list(whole(1.0, 2.0), 0, 2)),
        ("run", whole(2.0, 100.0)),
    ])
}

/// A chance between 0 and 1, positive parameters, and a Weibull's shape and scale given together.
fn rare_ok(id: &str, s: &Js) -> bool {
    let inside = |key: &str, high: f64| match field(s, key) {
        Js::Number(x) => *x > 0.0 && *x < high,
        _ => true,
    };
    let given = |key: &str| matches!(field(s, key), Js::Number(_));
    let weibull_pair = id.ends_with(".g") || word(s, "distribution") != "weibull" || given("shape") == given("scale");
    items(s, "columns").len() == 1
        && inside("p", 1.0)
        && inside("scale", f64::INFINITY)
        && inside("shape", f64::INFINITY)
        && n(s, "k") > 0.0
        && weibull_pair
}

/// The multivariate charts' settings (P8c): 2 to 10 columns, a subgroup size, a baseline, the mean
/// and covariance if known, and each chart's own numbers.
fn multivariate_shape(id: &str) -> Shape {
    let mut fields = vec![
        ("columns", columns(2, 10)),
        ("size", whole(1.0, 1000.0)),
        ("baseline", nullable(whole(1.0, 1e9))),
        ("mean", nullable(list(num(), 2, 10))),
        ("covariance", nullable(list(num(), 4, 100))),
    ];
    match id {
        "stat.control-charts.multivariate.t-squared" => {
            fields.push(("estimatedFrom", nullable(whole(2.0, 1e9))));
            fields.push(("alpha", num_from(0.0, 0.5)));
        }
        "stat.control-charts.multivariate.generalized-variance" => {
            fields.push(("determinant", nullable(num_from(0.0, f64::INFINITY))));
            fields.push(("k", num_from(0.0, 10.0)));
        }
        _ => {
            fields.push(("lambda", num_from(0.0, 1.0)));
            fields.push(("h", nullable(num_from(0.0, f64::INFINITY))));
            fields.push(("arl", num_from(2.0, 1e5)));
        }
    }
    obj(fields)
}

/// The mean and covariance given together, p and p² of them; subgroups of the generalized variance
/// chart at least one larger than the variables; λ, α, K and a given h or |Σ| above 0.
fn multivariate_ok(id: &str, s: &Js) -> bool {
    let p = items(s, "columns").len();
    let given_ok = match (field(s, "mean"), field(s, "covariance")) {
        (Js::Array(mean), Js::Array(cov)) => mean.len() == p && cov.len() == p * p,
        (Js::Array(_), _) | (_, Js::Array(_)) => false,
        _ => true,
    };
    let positive = |key: &str| match field(s, key) {
        Js::Number(x) => *x > 0.0,
        _ => true,
    };
    let size_ok = !id.ends_with("generalized-variance") || n(s, "size") >= p as f64 + 1.0;
    (2..=10).contains(&p)
        && given_ok
        && size_ok
        && positive("alpha")
        && positive("k")
        && positive("lambda")
        && positive("h")
        && positive("determinant")
}

/// The time-weighted charts' settings: the data as a control chart's, the target and the standard
/// deviation if known, how σ is estimated within subgroups, and each chart's own numbers.
fn time_weighted_shape(id: &str) -> Shape {
    let mut fields = vec![
        ("columns", columns(1, MANY)),
        ("layout", layout()),
        ("subgroup", subgroup()),
        ("target", nullable(num())),
        ("sigma", nullable(num_from(0.0, f64::INFINITY))),
        ("sigmaMethod", choice(SIGMA_METHODS)),
    ];
    match id {
        "stat.control-charts.time-weighted.moving-average" => {
            fields.push(("span", whole(2.0, 100.0)));
            fields.push(("width", num_from(0.0, 10.0)));
        }
        "stat.control-charts.time-weighted.ewma" => {
            fields.push(("lambda", num_from(0.0, 1.0)));
            fields.push(("width", num_from(0.0, 10.0)));
        }
        _ => {
            fields.push(("k", num_from(0.0, 10.0)));
            fields.push(("h", num_from(0.0, 100.0)));
        }
    }
    obj(fields)
}

/// One column in subgroups of a whole size (1 for individual values) or by an ID column apart from
/// it, or a subgroup per row of at least two columns; a target and σ above 0; λ, L and h above 0.
fn time_weighted_ok(s: &Js) -> bool {
    let count = items(s, "columns").len();
    let data_ok = if word(s, "layout") == "rows" {
        count >= 2
    } else {
        count == 1
            && match field(field(s, "subgroup"), "kind") {
                Js::String(kind) if kind == "number" => whole_at_least(n(field(s, "subgroup"), "value"), 1.0),
                _ => n(field(s, "subgroup"), "column") != items(s, "columns").first().and_then(maybe).unwrap_or(f64::NAN),
            }
    };
    let positive = |key: &str| match field(s, key) {
        Js::Number(x) => *x > 0.0,
        _ => true,
    };
    data_ok && positive("sigma") && positive("lambda") && positive("width") && positive("h")
}

/// A test of means' confidence level, in percent in files and recipes.
/// A designed experiment's factors' low and high levels, each null to take them from the data: the
/// whole list null, or one entry for each factor.
fn design_levels(most: usize) -> Shape {
    nullable(list(nullable(list(num(), 2, 2)), 1, most))
}

/// The levels, when given, one for each factor, each low below high.
fn levels_fit(s: &Js, factors: usize) -> bool {
    match field(s, "levels") {
        Js::Array(levels) => {
            levels.len() == factors
                && levels.iter().all(|pair| match pair {
                    Js::Array(pair) => matches!((maybe(&pair[0]), maybe(&pair[1])), (Some(low), Some(high)) if low < high),
                    _ => true,
                })
        }
        _ => true,
    }
}

fn means_level() -> Shape {
    Shape::Percent { min: 1.0, max: 99.99 }
}

/// A sample's summary for a t test: its size, mean and standard deviation.
fn sample_summary() -> Shape {
    obj(vec![("n", whole(2.0, 1e15)), ("mean", num()), ("stdev", num_from(0.0, f64::INFINITY))])
}

/// Whether a test of means has its data one way only: columns, or a summary whose standard
/// deviations are above 0 (`first` and `second` two different columns where there are two).
fn means_data_ok(id: &str, s: &Js) -> bool {
    let summary = field(s, "summary");
    let summarized = !matches!(summary, Js::Null);
    let positive = |summary: &Js| !matches!(field(summary, "stdev"), Js::Number(x) if *x <= 0.0);
    match id {
        "stat.basic.one-z" | "stat.basic.one-t" => {
            summarized == items(s, "columns").is_empty() && positive(summary) && (id == "stat.basic.one-t" || n(s, "sigma") > 0.0)
        }
        "stat.basic.two-t" if summarized => {
            positive(field(summary, "first"))
                && positive(field(summary, "second"))
                && n(s, "first") < 0.0
                && n(s, "second") < 0.0
                && !is_column(s, "samples")
                && !is_column(s, "groups")
        }
        // Stacked: the samples' column and the groups' column, two different ones, and no other.
        "stat.basic.two-t" if is_column(s, "samples") || is_column(s, "groups") => {
            is_column(s, "samples")
                && is_column(s, "groups")
                && n(s, "samples") != n(s, "groups")
                && n(s, "first") < 0.0
                && n(s, "second") < 0.0
        }
        _ if summarized => positive(summary) && n(s, "first") < 0.0 && n(s, "second") < 0.0,
        _ => n(s, "first") >= 0.0 && n(s, "second") >= 0.0 && n(s, "first") != n(s, "second"),
    }
}

/// The settings of 1 Proportion, 2 Proportions, the Poisson rates and the variances: columns or a
/// summary of each sample.
fn basic_shape(id: &str) -> Option<Shape> {
    let one = id.contains(".one-");
    let sample = match id {
        "stat.basic.one-proportion" | "stat.basic.two-proportions" => obj(vec![("events", whole(0.0, 1e15)), ("trials", whole(1.0, 1e15))]),
        "stat.basic.one-poisson" | "stat.basic.two-poisson" => obj(vec![("total", whole(0.0, 1e15)), ("n", whole(1.0, 1e15))]),
        "stat.basic.one-variance" | "stat.basic.two-variances" => {
            obj(vec![("n", whole(2.0, 1e15)), ("stdev", num_from(0.0, f64::INFINITY))])
        }
        _ => return None,
    };
    let mut fields = if one {
        vec![("columns", columns(0, MANY)), ("summary", nullable(sample))]
    } else {
        vec![
            ("first", Shape::OptionalColumn),
            ("second", Shape::OptionalColumn),
            ("summary", nullable(obj(vec![("first", sample.clone()), ("second", sample)]))),
        ]
    };
    if id.contains("proportion") {
        fields.push(("event", nullable(Shape::Text(200))));
    }
    if id.contains("poisson") {
        fields.push(("length", num_from(0.0, f64::INFINITY)));
    }
    fields.push(("hypothesized", if one { nullable(num()) } else { num() }));
    fields.extend([("alternative", choice(ALTERNATIVES)), ("level", means_level())]);
    match id {
        "stat.basic.one-proportion" => fields.push(("method", choice(&["exact", "wilson", "agresti-coull", "normal"]))),
        "stat.basic.one-poisson" => fields.push(("method", choice(&["exact", "normal"]))),
        "stat.basic.two-proportions" | "stat.basic.two-poisson" => fields.push(("pooled", Shape::Bool)),
        "stat.basic.two-variances" => fields.push(("normal", Shape::Bool)),
        _ => {}
    }
    Some(obj(fields))
}

/// Whether a basic test's data are one way only (columns, or a summary), with counts that fit and
/// a hypothesized value the test can take.
fn basic_ok(id: &str, s: &Js) -> bool {
    let summary = field(s, "summary");
    let summarized = !matches!(summary, Js::Null);
    let one = id.contains(".one-");
    let data_ok = if one {
        summarized == items(s, "columns").is_empty()
    } else if summarized {
        n(s, "first") < 0.0 && n(s, "second") < 0.0
    } else {
        n(s, "first") >= 0.0 && n(s, "second") >= 0.0 && n(s, "first") != n(s, "second")
    };
    let samples: Vec<&Js> = if !summarized {
        Vec::new()
    } else if one {
        vec![summary]
    } else {
        vec![field(summary, "first"), field(summary, "second")]
    };
    let h = field(s, "hypothesized");
    let hv = n(s, "hypothesized");
    let counts_ok = samples.iter().all(|sample| match id {
        _ if id.contains("proportion") => n(sample, "events") <= n(sample, "trials"),
        _ if id.contains("variance") => n(sample, "stdev") > 0.0,
        _ => true,
    });
    let hypothesis_ok = match id {
        "stat.basic.one-proportion" => matches!(h, Js::Null) || (hv > 0.0 && hv < 1.0),
        "stat.basic.two-proportions" => hv > -1.0 && hv < 1.0 && (!matches!(field(s, "pooled"), Js::Bool(true)) || hv == 0.0),
        "stat.basic.two-poisson" => !matches!(field(s, "pooled"), Js::Bool(true)) || hv == 0.0,
        "stat.basic.one-poisson" | "stat.basic.one-variance" => matches!(h, Js::Null) || hv > 0.0,
        _ => hv > 0.0,
    };
    let length_ok = !id.contains("poisson") || n(s, "length") > 0.0;
    data_ok && counts_ok && hypothesis_ok && length_ok
}

/// Whether One-way ANOVA's data are a response with a factor, or two columns or more, one per
/// level, and whether its comparisons are each asked once and fit its assumption on the variances.
fn anova_ok(s: &Js) -> bool {
    let columns = items(s, "columns");
    let factor = n(s, "factor");
    let data_ok = if factor >= 0.0 { columns.len() == 1 && maybe(&columns[0]) != Some(factor) } else { columns.len() >= 2 };
    let equal = matches!(field(s, "equalVariances"), Js::Bool(true));
    let chosen: Vec<&str> =
        items(s, "comparisons").iter().map(|item| if let Js::String(text) = item { text.as_str() } else { "" }).collect();
    let fits = chosen.iter().all(|&method| (method == "games-howell") != equal);
    let once = chosen.iter().enumerate().all(|(i, method)| !chosen[..i].contains(method));
    data_ok && fits && once
}

/// Whether the test for equal variances' data are a response with a factor, or two columns or more,
/// one per level.
fn equal_variances_ok(s: &Js) -> bool {
    let columns = items(s, "columns");
    let factor = n(s, "factor");
    if factor >= 0.0 { columns.len() == 1 && maybe(&columns[0]) != Some(factor) } else { columns.len() >= 2 }
}

/// Whether Gage R&R's part, operator and measurement columns differ, Xbar and R has its operators,
/// α and the multiplier are above 0, the upper limit is above the lower one, the tolerance is given
/// only without the limits, and the tolerance and the historical standard deviation are above 0.
fn gage_ok(s: &Js, nested: bool) -> bool {
    let (part, operator, column) = (n(s, "part"), n(s, "operator"), n(s, "column"));
    let columns_ok = part != column && operator != part && operator != column;
    // The nested study has no method and no α; the crossed one's Xbar and R needs operators.
    let method_ok = nested || word(s, "method") == "anova" || operator >= 0.0;
    let (lower, upper) = (maybe(field(s, "lower")), maybe(field(s, "upper")));
    let limits_ok = match (lower, upper) {
        (Some(lower), Some(upper)) => upper > lower,
        _ => true,
    };
    let tolerance = maybe(field(s, "tolerance"));
    let tolerance_ok = tolerance.is_none_or(|t| t > 0.0 && lower.is_none() && upper.is_none());
    let historical_ok = maybe(field(s, "historical")).is_none_or(|h| h > 0.0);
    let alpha_ok = nested || n(s, "alpha") > 0.0;
    columns_ok && method_ok && alpha_ok && n(s, "multiplier") > 0.0 && limits_ok && tolerance_ok && historical_ok
}

/// Whether a type 1 gage study has its tolerance: a width above 0, or both limits with the upper
/// above the lower, never both; and a share of it and a spread above 0.
fn type1_ok(s: &Js) -> bool {
    let (lower, upper, tolerance) = (maybe(field(s, "lower")), maybe(field(s, "upper")), maybe(field(s, "tolerance")));
    let tolerance_ok = match (lower, upper, tolerance) {
        (None, None, Some(t)) => t > 0.0,
        (Some(lower), Some(upper), None) => upper > lower,
        _ => false,
    };
    let resolution_ok = maybe(field(s, "resolution")).is_none_or(|r| r > 0.0);
    tolerance_ok && resolution_ok && n(s, "percent") > 0.0 && n(s, "multiplier") > 0.0
}

/// Whether the main effects and interaction plots' factors are each named once, none of them a
/// response.
fn factor_plots_ok(s: &Js) -> bool {
    let factors: Vec<Option<f64>> = items(s, "factors").iter().map(maybe).collect();
    let responses: Vec<Option<f64>> = items(s, "columns").iter().map(maybe).collect();
    factors.iter().enumerate().all(|(i, factor)| !factors[..i].contains(factor) && !responses.contains(factor))
}

/// Whether the analysis of means' data fit its distribution: normal data with a factor (and
/// perhaps a second), binomial data with a sample size, and neither for Poisson data.
fn anom_ok(s: &Js) -> bool {
    let (column, factor, second) = (n(s, "column"), n(s, "factor"), n(s, "factor2"));
    let size = maybe(field(s, "size"));
    match word(s, "distribution") {
        "normal" => factor >= 0.0 && factor != column && (second < 0.0 || (second != column && second != factor)) && size.is_none(),
        "binomial" => factor < 0.0 && second < 0.0 && size.is_some(),
        _ => factor < 0.0 && second < 0.0 && size.is_none(),
    }
}

/// An equivalence test's hypotheses.
const EQUIVALENCE_HYPOTHESES: &[&str] = &["between", "greater", "less"];

/// The settings every equivalence test shares: the hypothesis, its limits and the level.
fn equivalence_shape(mut fields: Vec<(&'static str, Shape)>) -> Shape {
    fields.extend([
        ("hypothesis", choice(EQUIVALENCE_HYPOTHESES)),
        ("lower", nullable(num())),
        ("upper", nullable(num())),
        ("level", Shape::Percent { min: 60.0, max: 99.99 }),
    ]);
    obj(fields)
}

/// The most values each of a power calculation's lists takes.
pub const POWER_VALUES: usize = 100;

/// A power calculation's settings: the sample sizes, the effects and the power values (one list
/// left empty, worked out), and what the test adds.
fn power_shape(id: &str) -> Option<Shape> {
    let test = id.strip_prefix("stat.power.")?;
    let values = |item: Shape| list(item, 0, POWER_VALUES);
    let mut fields = vec![("sizes", values(whole(1.0, 1e9)))];
    match test {
        "one-z" | "one-t" | "two-t" | "paired-t" | "one-way" => fields.push(("differences", values(num()))),
        "one-proportion" | "two-proportions" => fields.push(("proportions", values(num_from(0.0, 1.0)))),
        "one-variance" | "two-variances" => fields.push(("ratios", values(num_from(0.0, f64::INFINITY)))),
        _ => return None,
    }
    fields.push(("powers", values(num_from(0.0, 1.0))));
    match test {
        "one-proportion" => fields.push(("hypothesized", num_from(0.0, 1.0))),
        "two-proportions" => fields.push(("baseline", num_from(0.0, 1.0))),
        "one-variance" => fields.push(("scale", choice(&["stdev", "variance"]))),
        "two-variances" => fields.extend([("scale", choice(&["stdev", "variance"])), ("method", choice(&["f", "levene"]))]),
        "one-way" => fields.extend([("levels", whole(2.0, 1000.0)), ("sigma", num_from(0.0, f64::INFINITY))]),
        _ => fields.push(("sigma", num_from(0.0, f64::INFINITY))),
    }
    if test != "one-way" {
        fields.push(("alternative", choice(ALTERNATIVES)));
    }
    fields.push(("alpha", num_from(0.0, 1.0)));
    Some(obj(fields))
}

/// The power of a 2-level factorial or Plackett-Burman design: the design (its factors, corner
/// points and, for a factorial, the model's order), its center points, blocks and center points'
/// term, and two of replicates, effects and power values (the third left empty).
fn design_power_shape(id: &str) -> Shape {
    let values = |item: Shape| list(item, 0, POWER_VALUES);
    let factorial = id == "stat.power.factorial";
    let mut fields = vec![
        ("factors", if factorial { whole(2.0, 15.0) } else { whole(2.0, 47.0) }),
        ("corners", if factorial { whole(4.0, 32768.0) } else { whole(12.0, 48.0) }),
    ];
    if factorial {
        fields.push(("order", whole(1.0, 15.0)));
    }
    fields.extend([
        ("replicates", values(whole(1.0, 1e6))),
        ("effects", values(num_from(0.0, f64::INFINITY))),
        ("powers", values(num_from(0.0, 1.0))),
        ("centers", whole(0.0, 1e6)),
        ("blocks", Shape::Bool),
        ("curvature", Shape::Bool),
        ("sigma", num_from(0.0, f64::INFINITY)),
        ("alpha", num_from(0.0, 1.0)),
    ]);
    obj(fields)
}

/// The statistics the 1-sample bootstrap resamples; the 2-sample bootstrap and the randomization
/// test compare means or medians.
pub const BOOTSTRAP_STATISTICS: &[&str] = &["mean", "median", "stdev", "variance", "sum", "minimum", "maximum"];
pub const COMPARED_STATISTICS: &[&str] = &["mean", "median"];
/// The most resamples a resampling command takes, and the largest seed (2⁵³ − 1, the largest
/// whole number a double holds exactly).
pub const MOST_RESAMPLES: f64 = 1e6;
pub const MOST_SEED: f64 = 9_007_199_254_740_991.0;

/// A resampling command's settings: its samples, then the statistic, the resamples and the seed,
/// and for a bootstrap the interval and its confidence level (a fraction, from 50%), for the
/// randomization test the alternative and whether every split is counted when there are few
/// enough (`auto`) or shuffles are always drawn (`sampled`).
fn resampling_shape(id: &str) -> Shape {
    let mut fields = match id {
        "stat.resampling.bootstrap-one" => vec![("columns", columns(1, MANY)), ("statistic", choice(BOOTSTRAP_STATISTICS))],
        _ => vec![("first", Shape::Column), ("second", Shape::Column), ("statistic", choice(COMPARED_STATISTICS))],
    };
    if id == "stat.resampling.randomization" {
        fields.extend([("alternative", choice(ALTERNATIVES)), ("method", choice(&["auto", "sampled"]))]);
    }
    fields.extend([("resamples", whole(1.0, MOST_RESAMPLES)), ("seed", whole(0.0, MOST_SEED))]);
    if id != "stat.resampling.randomization" {
        fields.extend([("interval", choice(&["two-sided", "lower", "upper"])), ("level", Shape::Percent { min: 50.0, max: 99.99 })]);
    }
    obj(fields)
}

/// What Sample size for estimation estimates, and which bounds its interval has.
pub const ESTIMATION_PARAMETERS: &[&str] = &["mean", "proportion", "rate", "stdev", "variance"];
pub const ESTIMATION_INTERVALS: &[&str] = &["two-sided", "lower", "upper"];
/// The largest sample size Sample size for tolerance intervals looks for or takes.
pub const MOST_TOLERANCE_SIZE: f64 = 1e7;

/// Sample size for estimation: the parameter and its planning value, whether σ is known (a mean),
/// the length of observation (a rate), margins of error or sample sizes (one list empty, worked
/// out), the interval and its confidence level in percent.
fn estimation_shape() -> Shape {
    obj(vec![
        ("parameter", choice(ESTIMATION_PARAMETERS)),
        ("planning", num_from(0.0, f64::INFINITY)),
        ("known", Shape::Bool),
        ("length", num_from(0.0, f64::INFINITY)),
        ("margins", list(num_from(0.0, f64::INFINITY), 0, POWER_VALUES)),
        ("sizes", list(whole(1.0, 1e9), 0, POWER_VALUES)),
        ("interval", choice(ESTIMATION_INTERVALS)),
        ("level", level()),
    ])
}

/// Sample size for tolerance intervals: the minimum percentage of the population covered, the
/// maximum acceptable percentages or sample sizes (one list empty, worked out), two-sided or a
/// bound, the confidence level in percent and the chance of covering more than the maximum.
fn tolerance_shape() -> Shape {
    obj(vec![
        ("coverage", num_from(0.0, 100.0)),
        ("targets", list(num_from(0.0, 100.0), 0, POWER_VALUES)),
        ("sizes", list(whole(2.0, MOST_TOLERANCE_SIZE), 0, POWER_VALUES)),
        ("interval", choice(&["two-sided", "one-sided"])),
        ("level", level()),
        ("probability", num_from(0.0, 1.0)),
    ])
}

/// Whether Sample size for estimation has margins or sizes but not both, margins above 0, sizes
/// from 2 where the interval needs a standard deviation from the data, a planning value above 0
/// (a proportion below 1) and a length above 0.
fn estimation_ok(s: &Js) -> bool {
    let (margins, sizes) = (items(s, "margins"), items(s, "sizes"));
    let parameter = word(s, "parameter");
    let least = match parameter {
        "mean" if !matches!(field(s, "known"), Js::Bool(true)) => 2.0,
        "stdev" | "variance" => 2.0,
        _ => 1.0,
    };
    let planning = n(s, "planning");
    margins.is_empty() != sizes.is_empty()
        && margins.iter().all(|m| maybe(m).is_some_and(|m| m > 0.0))
        && sizes.iter().all(|size| maybe(size).is_some_and(|size| size >= least))
        && planning > 0.0
        && (parameter != "proportion" || planning < 1.0)
        && n(s, "length") > 0.0
}

/// Whether Sample size for tolerance intervals has targets or sizes but not both, a minimum
/// strictly between 0 and 100 with each target above it and below 100, and a chance above 0 and
/// below the confidence.
fn tolerance_ok(s: &Js) -> bool {
    let (targets, sizes) = (items(s, "targets"), items(s, "sizes"));
    let coverage = n(s, "coverage");
    let chance = n(s, "probability");
    targets.is_empty() != sizes.is_empty()
        && coverage > 0.0
        && coverage < 100.0
        && targets.iter().all(|t| maybe(t).is_some_and(|t| t > coverage && t < 100.0))
        && chance > 0.0
        && chance < n(s, "level") / 100.0
}

/// Whether a power calculation has values for exactly two of its lists, each within what its test
/// takes: sizes from 2 for the t tests, the variances and one-way ANOVA, proportions, power values
/// and α strictly between 0 and 1, ratios and σ above 0, and largest differences of 0 or more.
fn power_ok(id: &str, s: &Js) -> bool {
    let test = &id["stat.power.".len()..];
    let effects = match test {
        "one-proportion" | "two-proportions" => "proportions",
        "one-variance" | "two-variances" => "ratios",
        _ => "differences",
    };
    let numbers = |key: &str| items(s, key).iter().map(|item| maybe(item).unwrap_or(f64::NAN)).collect::<Vec<_>>();
    let (sizes, values, powers) = (numbers("sizes"), numbers(effects), numbers("powers"));
    let given = [!sizes.is_empty(), !values.is_empty(), !powers.is_empty()].iter().filter(|&&g| g).count();
    let between = |x: f64| x > 0.0 && x < 1.0;
    let least = if matches!(test, "one-z" | "one-proportion" | "two-proportions") { 1.0 } else { 2.0 };
    let effects_ok = match test {
        "one-proportion" | "two-proportions" => values.iter().all(|&p| between(p)),
        "one-variance" | "two-variances" => values.iter().all(|&r| r > 0.0),
        "one-way" => values.iter().all(|&d| d >= 0.0),
        _ => true,
    };
    let extra = match test {
        "one-proportion" => between(n(s, "hypothesized")),
        "two-proportions" => between(n(s, "baseline")),
        "one-variance" | "two-variances" => true,
        _ => n(s, "sigma") > 0.0,
    };
    given == 2
        && sizes.iter().all(|&size| size >= least)
        && powers.iter().all(|&p| between(p))
        && effects_ok
        && extra
        && between(n(s, "alpha"))
}

/// A design's power: a design that exists (the factorial's corner points one of its run counts
/// with the model's order at most its factors, the Plackett-Burman's runs more than its factors),
/// two of the three lists given, effects and σ above 0, power values and α between 0 and 1.
fn design_power_ok(id: &str, s: &Js) -> bool {
    let numbers = |key: &str| items(s, key).iter().map(|item| maybe(item).unwrap_or(f64::NAN)).collect::<Vec<_>>();
    let (replicates, effects, powers) = (numbers("replicates"), numbers("effects"), numbers("powers"));
    let given = [!replicates.is_empty(), !effects.is_empty(), !powers.is_empty()].iter().filter(|&&g| g).count();
    let between = |x: f64| x > 0.0 && x < 1.0;
    let (k, corners) = (n(s, "factors") as usize, n(s, "corners") as usize);
    let design = if id == "stat.power.factorial" {
        crate::doe_design::TwoLevel::run_choices(k).contains(&corners) && n(s, "order") as usize <= k
    } else {
        crate::doe_design::PB_RUNS.contains(&corners) && corners > k
    };
    design
        && given == 2
        && effects.iter().all(|&e| e > 0.0 && e.is_finite())
        && powers.iter().all(|&p| between(p))
        && n(s, "sigma") > 0.0
        && between(n(s, "alpha"))
}

/// Whether an equivalence test's data are given one way only, and its limits fit its hypothesis:
/// both, the lower below the upper, for "between", and above 0 for a ratio; multiples of the
/// target need a target above 0.
fn equivalence_ok(id: &str, s: &Js) -> bool {
    let absent = |key: &str| maybe(field(s, key)).is_none_or(|column| column < 0.0);
    let summary = field(s, "summary");
    let summarized = !matches!(summary, Js::Null);
    let positive = |summary: &Js| matches!(field(summary, "stdev"), Js::Number(x) if *x > 0.0);
    let form = if matches!(field(s, "form"), Js::String(_)) { word(s, "form") } else { "difference" };
    let multiply = matches!(field(s, "multiply"), Js::Bool(true));
    let data_ok = match id {
        "stat.equivalence.one-sample" => {
            if summarized {
                absent("column") && positive(summary)
            } else {
                !absent("column")
            }
        }
        "stat.equivalence.two-sample" if summarized => {
            absent("test")
                && absent("reference")
                && positive(field(summary, "test"))
                && positive(field(summary, "reference"))
                && form != "log"
        }
        "stat.equivalence.two-sample" | "stat.equivalence.paired" => {
            !absent("test") && !absent("reference") && n(s, "test") != n(s, "reference")
        }
        _ => {
            let columns = [n(s, "column"), n(s, "subject"), n(s, "period"), n(s, "treatment")];
            columns.iter().enumerate().all(|(i, column)| !columns[..i].contains(column))
                && !crate::js::trim(word(s, "testLevel")).is_empty()
        }
    };
    let (lower, upper) = (maybe(field(s, "lower")), maybe(field(s, "upper")));
    let limits_ok = match (word(s, "hypothesis"), lower, upper) {
        ("between", Some(lower), Some(upper)) => lower < upper,
        ("greater", Some(_), _) | ("less", _, Some(_)) => true,
        _ => false,
    };
    let used = match word(s, "hypothesis") {
        "greater" => vec![lower],
        "less" => vec![upper],
        _ => vec![lower, upper],
    };
    let positive_limits = form == "difference" || used.iter().flatten().all(|&limit| limit > 0.0);
    let target_ok = !multiply || n(s, "target") > 0.0;
    data_ok && limits_ok && positive_limits && target_ok
}

/// The shape of a command's settings, by its menu id; none for an id that is not a command.
pub fn shape_of(id: &str) -> Option<Shape> {
    if chart_kind(id).is_some() {
        return Some(chart_shape());
    }
    if id.starts_with("stat.control-charts.time-weighted.") {
        return Some(time_weighted_shape(id));
    }
    if let Some(kind) = special_kind(id) {
        return Some(special_shape(kind));
    }
    if id.starts_with("stat.control-charts.rare-events.") {
        return Some(rare_shape());
    }
    if id.starts_with("stat.control-charts.multivariate.") {
        return Some(multivariate_shape(id));
    }
    if let Some(analysis) = capability_more_kind(id) {
        return Some(capability_more_shape(analysis));
    }
    // P11: distribution identification, the Johnson transformation and automated capability.
    if let Some(shape) = crate::fits::shape(id) {
        return Some(shape);
    }
    Some(match id {
        "stat.quality.tolerance-intervals" => tolerance_interval_shape(),
        "stat.quality.acceptance-sampling" => acceptance_shape(),
        "stat.quality.gage.vda-5" => vda5_shape(),
        "stat.quality.multi-vari" => {
            obj(vec![("response", Shape::Column), ("factors", columns(1, MOST_VARIATION_FACTORS)), ("center", choice(&["mean", "median"]))])
        }
        "stat.quality.variability" => obj(vec![
            ("response", Shape::Column),
            ("factors", columns(1, MOST_VARIATION_FACTORS)),
            ("model", choice(&["nested", "crossed"])),
            ("sdChart", Shape::Bool),
        ]),
        "stat.dominant-cause.measurement-agreement" => obj(vec![
            ("first", Shape::Column),
            ("second", Shape::Column),
            ("band", choice(&["range", "sd"])),
            ("level", Shape::Percent { min: 50.0, max: 99.99 }),
            ("guide", num_from(1.0, 100.0)),
        ]),
        "stat.dominant-cause.tolerance-parallelogram" => obj(vec![
            ("x", Shape::Column),
            ("y", Shape::Column),
            ("lsl", nullable(num())),
            ("usl", nullable(num())),
            ("band", choice(&["sigma", "enclose", "prediction"])),
            ("k", num_from(0.1, 10.0)),
            ("level", Shape::Percent { min: 50.0, max: 99.99 }),
        ]),
        "stat.control-charts.acceptance" => acceptance_chart_shape(),
        // P5's dominant-cause tools.
        "stat.dominant-cause.components-search" | "stat.dominant-cause.variables-search" => dominant_search_shape(),
        "stat.dominant-cause.concentration" => concentration_shape(),
        "stat.dominant-cause.pre-control" => pre_control_shape(),
        "stat.quality.oee" => oee_shape(),
        // P9: trend analysis and decomposition.
        "stat.time-series.trend" => obj(vec![
            ("column", Shape::Column),
            ("model", choice(&["linear", "quadratic", "exponential", "scurve"])),
            ("forecasts", whole(0.0, 1000.0)),
            ("origin", nullable(whole(1.0, 100_000.0))),
        ]),
        "stat.time-series.decomposition" => obj(vec![
            ("column", Shape::Column),
            ("length", whole(2.0, 1000.0)),
            ("model", choice(&["multiplicative", "additive"])),
            ("components", choice(&["trend", "seasonal"])),
            ("first", whole(1.0, 1000.0)),
            ("forecasts", whole(0.0, 1000.0)),
            ("origin", nullable(whole(1.0, 100_000.0))),
        ]),
        // P9: cluster observations and cluster variables.
        "stat.multivariate.cluster-observations" => cluster_shape(false),
        "stat.multivariate.cluster-variables" => cluster_shape(true),
        // P9: the correlograms; lags null for the default (at most 1,000, and n/2, which the engine
        // checks), differences at a lag (0 for none).
        "stat.time-series.autocorrelation" | "stat.time-series.partial-autocorrelation" => {
            obj(vec![("column", Shape::Column), ("lags", nullable(whole(1.0, 1000.0))), ("difference", whole(0.0, 100_000.0))])
        }
        "stat.time-series.cross-correlation" => obj(vec![
            ("x", Shape::Column),
            ("y", Shape::Column),
            ("lags", nullable(whole(1.0, 1000.0))),
            ("difference", whole(0.0, 100_000.0)),
        ]),
        // P11: correspondence analysis: two columns of categories, a typed table of counts or several
        // columns of categories, with the supplementary ones by name or by column.
        "stat.multivariate.correspondence" => obj(vec![
            ("data", choice(&["raw", "table", "multiple"])),
            ("rowVariable", Shape::OptionalColumn),
            ("columnVariable", Shape::OptionalColumn),
            ("frequencies", Shape::OptionalColumn),
            ("counts", columns(0, 100)),
            ("variables", columns(0, 50)),
            ("extraVariables", columns(0, 50)),
            ("extraRows", Shape::Text(5000)),
            ("extraColumns", Shape::Text(5000)),
            ("components", whole(1.0, 10.0)),
            ("map", choice(&["symmetric", "rows", "columns"])),
            ("tables", Shape::Bool),
        ]),
        // P12: the decision tree.
        "stat.predictive.decision-tree" => obj(vec![
            ("response", Shape::Column),
            ("classes", Shape::Bool),
            ("continuous", columns(0, 50)),
            ("categorical", columns(0, 50)),
            ("prior", choice(&["data", "equal", "given"])),
            ("priors", nullable(list(num_from(f64::MIN_POSITIVE, f64::INFINITY), 2, 20))),
            ("maxDepth", nullable(whole(1.0, 100.0))),
            ("minSplit", whole(2.0, 100_000.0)),
            ("minLeaf", whole(1.0, 100_000.0)),
            ("validation", choice(&["folds", "held", "none"])),
            ("folds", whole(2.0, 50.0)),
            ("share", Shape::Num { min: 0.05, max: 0.9, integer: false }),
            ("groups", Shape::OptionalColumn),
            ("seed", whole(0.0, 9_007_199_254_740_991.0)),
            ("size", choice(&["one-se", "smallest", "leaves"])),
            ("leaves", nullable(whole(1.0, 200.0))),
        ]),
        // P11: discriminant analysis.
        "stat.multivariate.discriminant" => obj(vec![
            ("groups", Shape::Column),
            ("predictors", columns(1, 50)),
            ("method", choice(&["linear", "quadratic"])),
            ("prior", choice(&["equal", "proportional", "given"])),
            ("priors", nullable(list(num_from(f64::MIN_POSITIVE, f64::INFINITY), 2, 20))),
            ("cross", Shape::Bool),
            ("every", Shape::Bool),
            ("summary", Shape::Bool),
        ]),
        // P12: the random forest.
        "stat.predictive.random-forest" => obj(vec![
            ("response", Shape::Column),
            ("classes", Shape::Bool),
            ("event", nullable(Shape::Text(200))),
            ("continuous", columns(0, 200)),
            ("categorical", columns(0, 200)),
            ("groups", Shape::OptionalColumn),
            ("trees", whole(1.0, 3000.0)),
            ("tries", nullable(whole(1.0, 200.0))),
            ("minLeaf", nullable(whole(1.0, 100_000.0))),
            ("prior", choice(&["data", "equal"])),
            ("validation", choice(&["oob", "folds", "held"])),
            ("folds", whole(2.0, 50.0)),
            ("share", Shape::Num { min: 0.05, max: 0.9, integer: false }),
            ("seed", whole(0.0, 4_294_967_295.0)),
        ]),
        // P12: gradient boosting.
        "stat.predictive.gradient-boosting" => obj(vec![
            ("response", Shape::Column),
            ("classes", Shape::Bool),
            ("event", nullable(Shape::Text(200))),
            ("continuous", columns(0, 50)),
            ("categorical", columns(0, 50)),
            ("groups", Shape::OptionalColumn),
            ("trees", whole(1.0, 5000.0)),
            ("rate", Shape::Num { min: 0.001, max: 1.0, integer: false }),
            ("limit", choice(&["depth", "leaves"])),
            ("size", whole(1.0, 64.0)),
            ("minLeaf", whole(1.0, 100_000.0)),
            ("sample", Shape::Num { min: 0.1, max: 1.0, integer: false }),
            ("tries", nullable(whole(1.0, 50.0))),
            ("choose", Shape::Bool),
            ("validation", choice(&["auto", "folds", "held", "none"])),
            ("folds", whole(2.0, 20.0)),
            ("share", Shape::Num { min: 0.05, max: 0.8, integer: false }),
            ("prior", choice(&["data", "equal"])),
            ("seed", whole(0.0, 9_007_199_254_740_991.0)),
        ]),
        // P12: model comparison.
        "stat.predictive.model-comparison" => obj(vec![
            ("response", Shape::Column),
            ("classes", Shape::Bool),
            ("event", nullable(Shape::Text(200))),
            ("continuous", columns(0, 50)),
            ("categorical", columns(0, 50)),
            ("groups", Shape::OptionalColumn),
            ("candidates", list(choice(&["linear", "interactions", "quadratic", "tree", "forest", "boosting"]), 1, 6)),
            ("measure", choice(&["loss", "wrong"])),
            ("folds", whole(3.0, 20.0)),
            ("alpha", Shape::Num { min: 0.0001, max: 0.4, integer: false }),
            ("seed", whole(0.0, 4_294_967_295.0)),
        ]),
        // P11: factor analysis: from rows of data or a matrix typed in the columns.
        "stat.multivariate.factor" => obj(vec![
            ("columns", columns(3, 50)),
            ("source", choice(&["data", "matrix"])),
            ("n", nullable(whole(3.0, 1e15))),
            ("matrix", choice(&["correlation", "covariance"])),
            ("method", choice(&["principal", "ml"])),
            ("factors", nullable(whole(1.0, 50.0))),
            ("rotation", choice(&["none", "varimax", "quartimax", "equimax", "orthomax"])),
            ("gamma", nullable(Shape::Num { min: 0.0, max: 10.0, integer: false })),
            ("normalize", Shape::Bool),
            ("sort", Shape::Bool),
            ("residuals", Shape::Bool),
            ("scores", Shape::Bool),
        ]),
        // P9: principal components and item analysis.
        "stat.multivariate.principal-components" => obj(vec![
            ("columns", columns(2, 50)),
            ("matrix", choice(&["correlation", "covariance"])),
            ("components", nullable(whole(1.0, 50.0))),
            ("scores", Shape::Bool),
        ]),
        "stat.multivariate.item" => obj(vec![("columns", columns(2, 50)), ("standardize", Shape::Bool)]),
        "stat.time-series.moving-average" | "stat.time-series.single-exponential" | "stat.time-series.double-exponential" => {
            smoothing_shape(id)
        }
        "stat.dominant-cause.end-count" => obj(vec![
            ("first", Shape::OptionalColumn),
            ("second", Shape::OptionalColumn),
            // Both groups in one column, told apart by a column of two groups.
            ("samples", Shape::OptionalColumn),
            ("groups", Shape::OptionalColumn),
        ]),
        "stat.dominant-cause.b-vs-c" => {
            obj(vec![("better", Shape::Column), ("current", Shape::Column), ("direction", choice(&["higher", "lower"]))])
        }
        "stat.dominant-cause.paired-comparisons" | "stat.dominant-cause.product-process-search" => {
            obj(vec![("columns", columns(1, MANY)), ("status", Shape::Column), ("good", Shape::Text(200))])
        }
        // P9: Winters' method.
        "stat.time-series.winters" => winters_shape(),
        // P11: the mixed effects model and the expanded gage R&R.
        "stat.anova.mixed" => mixed_shape(),
        "stat.quality.gage.expanded" => expanded_gage_shape(),
        // P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
        "stat.time-series.arima" => arima_shape(),
        "stat.time-series.best-arima" => best_arima_shape(),
        "stat.time-series.dickey-fuller" => dickey_fuller_shape(),
        // P11: Cox regression and repairable systems.
        "stat.reliability.cox" => cox_shape(),
        "stat.reliability.repairable" => repairable_shape(),
        // P11: the distribution analysis of life data.
        "stat.reliability.distribution" => life_distribution_shape(),
        // P11: accelerated life testing, regression with life data and probit analysis.
        "stat.reliability.accelerated-life" | "stat.reliability.life-regression" | "stat.reliability.probit" => {
            return life_stress::shape(id);
        }
        // P11: test plans, warranty analysis and the stability study.
        "stat.reliability.test-plans" | "stat.reliability.warranty" | "stat.reliability.stability" => return crate::life_plans::shape(id),
        // P10: the Assistant's report cards.
        id if id.starts_with("assistant.") => return crate::assistant::shape(id),
        "stat.basic.descriptive" => obj(vec![("columns", columns(1, MANY))]),
        "stat.basic.graphical-summary" => obj(vec![("columns", columns(1, MANY)), ("confidence", Shape::Percent { min: 1.0, max: 99.99 })]),
        "stat.basic.normality" => obj(vec![("column", Shape::Column), ("test", choice(NORMALITY_TESTS))]),
        "stat.basic.one-z" | "stat.basic.one-t" => {
            let z = id == "stat.basic.one-z";
            let mut summary = vec![("n", whole(if z { 1.0 } else { 2.0 }, 1e15)), ("mean", num())];
            if !z {
                summary.push(("stdev", num_from(0.0, f64::INFINITY)));
            }
            let mut fields = vec![("columns", columns(0, MANY)), ("summary", nullable(obj(summary)))];
            if z {
                fields.push(("sigma", num_from(0.0, f64::INFINITY)));
            }
            fields.extend([("hypothesized", nullable(num())), ("alternative", choice(ALTERNATIVES)), ("level", means_level())]);
            obj(fields)
        }
        "stat.basic.two-t" => obj(vec![
            ("first", Shape::OptionalColumn),
            ("second", Shape::OptionalColumn),
            // Both samples in one column, told apart by a column of two groups.
            ("samples", Shape::OptionalColumn),
            ("groups", Shape::OptionalColumn),
            ("summary", nullable(obj(vec![("first", sample_summary()), ("second", sample_summary())]))),
            ("hypothesized", num()),
            ("alternative", choice(ALTERNATIVES)),
            ("level", means_level()),
            ("pooled", Shape::Bool),
        ]),
        id if basic_shape(id).is_some() => basic_shape(id)?,
        "stat.basic.correlation" => {
            obj(vec![("columns", columns(2, MANY)), ("method", choice(CORRELATION_METHODS)), ("level", means_level())])
        }
        "stat.basic.covariance" => obj(vec![("columns", columns(1, MANY))]),
        "stat.basic.outlier" => obj(vec![
            ("columns", columns(1, MANY)),
            ("method", choice(OUTLIER_METHODS)),
            ("alternative", choice(OUTLIER_SIDES)),
            ("level", means_level()),
        ]),
        "stat.basic.poisson-fit" => obj(vec![
            ("column", Shape::Column),
            ("frequencies", Shape::OptionalColumn),
            ("historical", nullable(num_from(0.0, f64::INFINITY))),
        ]),
        "stat.anova.one-way" => obj(vec![
            ("columns", columns(1, MANY)),
            ("factor", Shape::OptionalColumn),
            ("equalVariances", Shape::Bool),
            ("level", means_level()),
            ("comparisons", list(choice(ANOVA_COMPARISONS), 0, 5)),
            // Dunnett's control level (null: the first) and alternative, and Hsu's best mean; null in
            // settings saved before those comparisons.
            ("control", nullable(Shape::Text(200))),
            ("alternative", nullable(choice(ALTERNATIVES))),
            ("best", nullable(choice(ANOVA_BEST))),
        ]),
        "stat.anova.means" => obj(vec![
            ("column", Shape::Column),
            ("distribution", choice(ANOM_DISTRIBUTIONS)),
            ("factor", Shape::OptionalColumn),
            ("factor2", Shape::OptionalColumn),
            ("size", nullable(whole(1.0, 1e15))),
            ("alpha", num_from(0.000_001, 0.5)),
        ]),
        "stat.anova.equal-variances" => {
            obj(vec![("columns", columns(1, MANY)), ("factor", Shape::OptionalColumn), ("level", means_level()), ("normal", Shape::Bool)])
        }
        "stat.anova.main-effects" => obj(vec![("columns", columns(1, MANY)), ("factors", columns(1, 9))]),
        "stat.anova.interaction" => obj(vec![("columns", columns(1, MANY)), ("factors", columns(2, 9)), ("full", Shape::Bool)]),
        "stat.tables.tally" => obj(vec![("columns", columns(1, MANY)), ("percents", Shape::Bool), ("cumulative", Shape::Bool)]),
        "stat.tables.cross-tabulation" => obj(vec![
            ("rowVariable", Shape::Column),
            ("columnVariable", Shape::Column),
            ("frequencies", Shape::OptionalColumn),
            ("percents", choice(TABLE_PERCENTS)),
            ("expected", Shape::Bool),
            ("contributions", Shape::Bool),
            ("residuals", Shape::Bool),
        ]),
        "stat.tables.chi-square-fit" => obj(vec![
            ("column", Shape::Column),
            ("summarized", Shape::Bool),
            ("names", Shape::OptionalColumn),
            ("test", choice(FIT_TESTS)),
            ("proportions", Shape::OptionalColumn),
        ]),
        "stat.tables.tabulated" => obj(vec![
            ("rowVariable", Shape::Column),
            ("columnVariable", Shape::OptionalColumn),
            ("layerVariable", Shape::OptionalColumn),
            ("columns", columns(1, 20)),
            ("statistics", list(choice(TABULATED_STATISTICS), 1, TABULATED_STATISTICS.len())),
        ]),
        "stat.nonparametrics.sign" | "stat.nonparametrics.wilcoxon" => obj(vec![
            ("columns", columns(1, MANY)),
            ("hypothesized", nullable(num())),
            ("alternative", choice(ALTERNATIVES)),
            ("level", Shape::Percent { min: 50.0, max: 99.99 }),
        ]),
        "stat.nonparametrics.mann-whitney" => obj(vec![
            ("first", Shape::Column),
            ("second", Shape::Column),
            ("hypothesized", num()),
            ("alternative", choice(ALTERNATIVES)),
            ("level", Shape::Percent { min: 50.0, max: 99.99 }),
        ]),
        "stat.nonparametrics.kruskal-wallis" | "stat.nonparametrics.mood-median" => {
            obj(vec![("column", Shape::Column), ("factor", Shape::Column)])
        }
        "stat.nonparametrics.friedman" => obj(vec![("column", Shape::Column), ("treatment", Shape::Column), ("block", Shape::Column)]),
        "stat.nonparametrics.runs" => obj(vec![("columns", columns(1, MANY)), ("above", nullable(num()))]),
        "stat.power.estimation" => estimation_shape(),
        id if id.starts_with("stat.resampling.") => resampling_shape(id),
        "stat.power.tolerance-intervals" => tolerance_shape(),
        "stat.power.factorial" | "stat.power.plackett-burman" => design_power_shape(id),
        id if id.starts_with("stat.power.") => return power_shape(id),
        "stat.equivalence.one-sample" => equivalence_shape(vec![
            ("column", Shape::OptionalColumn),
            ("summary", nullable(sample_summary())),
            ("target", num()),
            ("multiply", Shape::Bool),
        ]),
        "stat.equivalence.two-sample" => equivalence_shape(vec![
            ("test", Shape::OptionalColumn),
            ("reference", Shape::OptionalColumn),
            ("summary", nullable(obj(vec![("test", sample_summary()), ("reference", sample_summary())]))),
            ("form", choice(&["difference", "ratio", "log"])),
            ("pooled", Shape::Bool),
        ]),
        "stat.equivalence.paired" => equivalence_shape(vec![
            ("test", Shape::Column),
            ("reference", Shape::Column),
            ("form", choice(&["difference", "ratio", "log"])),
        ]),
        "stat.equivalence.crossover" => equivalence_shape(vec![
            ("column", Shape::Column),
            ("subject", Shape::Column),
            ("period", Shape::Column),
            ("treatment", Shape::Column),
            ("testLevel", Shape::Text(200)),
            ("form", choice(&["difference", "log"])),
        ]),
        "stat.basic.paired-t" => obj(vec![
            ("first", Shape::OptionalColumn),
            ("second", Shape::OptionalColumn),
            ("summary", nullable(sample_summary())),
            ("hypothesized", num()),
            ("alternative", choice(ALTERNATIVES)),
            ("level", means_level()),
        ]),
        "graph.histogram" => obj(vec![("columns", columns(1, MANY)), ("fit", Shape::Bool)]),
        "graph.boxplot" | "graph.individual-value" => grouped_shape(),
        "graph.time-series" => obj(vec![("columns", columns(1, MANY)), ("stamp", Shape::OptionalColumn), ("overlay", Shape::Bool)]),
        "graph.probability" => obj(vec![
            ("columns", columns(1, MANY)),
            ("distribution", choice(PLOT_DISTRIBUTIONS)),
            ("level", nullable(num_from(50.0, 99.9))),
        ]),
        "graph.distribution" => obj(vec![
            ("distributions", list(obj(vec![("id", choice(DISTRIBUTION_IDS)), ("values", list(num(), 0, 3))]), 1, 4)),
            (
                "shade",
                nullable(obj(vec![("by", choice(&["x", "probability"])), ("area", choice(SHADE_AREAS)), ("values", list(num(), 1, 2))])),
            ),
        ]),
        "graph.dotplot" => obj(vec![("columns", columns(1, MANY)), ("group", Shape::OptionalColumn)]),
        "graph.interval" => obj(vec![
            ("columns", columns(1, MANY)),
            ("group", Shape::OptionalColumn),
            ("bars", choice(&["ci", "se"])),
            ("level", level()),
            ("pooled", Shape::Bool),
            ("showData", Shape::Bool),
        ]),
        "graph.scatterplot" => obj(vec![
            ("ys", columns(1, MANY)),
            ("x", Shape::Column),
            ("group", Shape::OptionalColumn),
            ("line", choice(&["none", "linear", "connect"])),
        ]),
        "graph.matrix" => obj(vec![
            ("columns", columns(2, MAX_MATRIX)),
            ("group", Shape::OptionalColumn),
            ("layout", choice(&["full", "lower"])),
            ("line", Shape::Bool),
        ]),
        "graph.3d.contour" | "graph.3d.surface" | "graph.3d.wireframe" => obj(vec![
            ("z", Shape::Column),
            ("y", Shape::Column),
            ("x", Shape::Column),
            ("mesh", whole(2.0, 100.0)),
            ("levels", whole(0.0, 6.0)),
        ]),
        "graph.advanced.heatmap" => obj(vec![
            ("rowVariable", Shape::Column),
            ("columnVariable", Shape::Column),
            ("value", Shape::OptionalColumn),
            ("statistic", choice(HEATMAP_STATISTICS)),
            ("rowOrder", choice(HEATMAP_ORDERS)),
            ("columnOrder", choice(HEATMAP_ORDERS)),
            ("scale", choice(HEATMAP_SCALES)),
            ("center", nullable(num())),
            ("low", nullable(num())),
            ("high", nullable(num())),
            ("show", Shape::Bool),
        ]),
        "graph.advanced.correlogram" => obj(vec![
            ("columns", columns(2, 50)),
            ("method", choice(CORRELATION_METHODS)),
            ("level", means_level()),
            ("order", choice(&["given", "cluster"])),
            ("shape", choice(&["triangle", "square"])),
        ]),
        // P10: the parallel coordinates, binned scatter and wafer plots.
        "graph.advanced.parallel" => obj(vec![
            ("columns", columns(2, 20)),
            ("scale", choice(&["range", "z", "common"])),
            ("flipped", columns(0, 20)),
            ("group", Shape::OptionalColumn),
            ("top", nullable(Shape::Text(200))),
        ]),
        "graph.advanced.binned-scatterplot" => {
            let bins = || nullable(whole(1.0, 100.0));
            obj(vec![
                ("y", Shape::Column),
                ("x", Shape::Column),
                ("shape", choice(&["rectangles", "hexagons"])),
                ("rule", choice(&["auto", "count", "width"])),
                ("xBins", bins()),
                ("yBins", bins()),
                ("xWidth", nullable(num())),
                ("yWidth", nullable(num())),
                ("xStart", nullable(num())),
                ("yStart", nullable(num())),
                ("means", Shape::Bool),
                ("scale", choice(&["linear", "log"])),
            ])
        }
        "graph.advanced.wafer" => obj(vec![
            ("x", Shape::Column),
            ("y", Shape::Column),
            ("measure", choice(&["value", "code"])),
            ("value", Shape::Column),
            ("pass", nullable(Shape::Text(500))),
            ("wafer", Shape::OptionalColumn),
            ("layout", choice(&["each", "stack"])),
            ("diameter", nullable(num())),
            ("notch", choice(&["bottom", "top", "left", "right"])),
            ("exclusion", num_from(0.0, 1e6)),
            ("rings", whole(1.0, 10.0)),
            ("scale", choice(&["sequential", "diverging"])),
            ("target", nullable(num())),
            ("smooth", Shape::Bool),
        ]),
        "graph.builder" => obj(vec![
            ("type", choice(BUILDER_KINDS)),
            ("ys", columns(0, MOST_BUILDER_COLUMNS)),
            ("x", Shape::OptionalColumn),
            ("color", Shape::OptionalColumn),
            ("panel", Shape::OptionalColumn),
            ("size", Shape::OptionalColumn),
            ("statistic", choice(HEATMAP_STATISTICS)),
            ("overlay", Shape::Bool),
            ("connect", Shape::Bool),
            ("means", Shape::Bool),
            ("fit", Shape::Bool),
            ("shared", Shape::Bool),
            (
                "filter",
                nullable(obj(vec![
                    ("column", Shape::Column),
                    ("levels", nullable(list(Shape::Text(1000), 1, 200))),
                    ("low", nullable(num())),
                    ("high", nullable(num())),
                ])),
            ),
            ("title", Shape::Text(200)),
        ]),
        "graph.bubble" => obj(vec![
            ("y", Shape::Column),
            ("x", Shape::Column),
            ("size", Shape::Column),
            ("group", Shape::OptionalColumn),
            ("label", Shape::OptionalColumn),
        ]),
        "graph.bar" => obj(vec![
            ("bars", choice(BAR_SOURCES)),
            ("ys", list(Shape::Column, 0, MAX_BAR_VARIABLES)),
            ("stat", choice(BAR_STATS)),
            ("categories", list(Shape::Column, 0, 2)),
            ("layout", choice(BAR_LAYOUTS)),
            ("percent", choice(BAR_PERCENTS)),
            ("order", choice(CATEGORY_ORDERS)),
            ("labels", Shape::Bool),
        ]),
        "graph.pie" => obj(vec![
            ("pies", choice(PIE_SOURCES)),
            ("columns", columns(1, MAX_PIES)),
            ("categories", Shape::OptionalColumn),
            ("by", Shape::OptionalColumn),
            ("order", choice(CATEGORY_ORDERS)),
            ("combine", nullable(num_from(0.01, 100.0))),
            ("labels", choice(PIE_LABELS)),
        ]),
        "stat.quality.run-chart" => {
            obj(vec![("layout", layout()), ("columns", columns(1, MANY)), ("subgroup", subgroup()), ("plot", choice(&["mean", "median"]))])
        }
        "stat.quality.pareto" => obj(vec![
            ("defects", Shape::Column),
            ("frequencies", Shape::OptionalColumn),
            ("by", Shape::OptionalColumn),
            ("combine", nullable(num_from(0.0, 100.0))),
        ]),
        "stat.quality.cause-effect" => obj(vec![
            ("effect", Shape::Text(500)),
            ("branches", list(obj(vec![("label", Shape::Text(200)), ("column", Shape::OptionalColumn)]), 0, 20)),
            ("dropEmpty", Shape::Bool),
        ]),
        "stat.quality.gage.crossed" => obj(vec![
            ("part", Shape::Column),
            ("operator", Shape::OptionalColumn),
            ("column", Shape::Column),
            ("method", choice(GAGE_METHODS)),
            ("alpha", num_from(0.0, 1.0)),
            ("multiplier", num_from(0.0, 100.0)),
            ("lower", nullable(num())),
            ("upper", nullable(num())),
            ("tolerance", nullable(num_from(0.0, f64::INFINITY))),
            ("historical", nullable(num_from(0.0, f64::INFINITY))),
        ]),
        "stat.quality.gage.emp" => obj(vec![
            ("part", Shape::Column),
            ("operator", Shape::Column),
            ("column", Shape::Column),
            ("method", choice(GAGE_METHODS)),
            ("alpha", num_from(0.0, 1.0)),
            ("decision", num_from(0.0, 1.0)),
            ("increment", nullable(num_from(0.0, f64::INFINITY))),
        ]),
        "stat.quality.gage.run-chart" => obj(vec![("part", Shape::Column), ("operator", Shape::OptionalColumn), ("column", Shape::Column)]),
        "stat.quality.gage.linearity-bias" => obj(vec![
            ("reference", Shape::Column),
            ("column", Shape::Column),
            ("variation", nullable(num_from(0.0, f64::INFINITY))),
            ("method", choice(LINEARITY_METHODS)),
        ]),
        "stat.quality.gage.type-1" => obj(vec![
            ("column", Shape::Column),
            ("reference", num()),
            ("lower", nullable(num())),
            ("upper", nullable(num())),
            ("tolerance", nullable(num_from(0.0, f64::INFINITY))),
            ("percent", num_from(0.0, 100.0)),
            ("multiplier", num_from(0.0, 100.0)),
            ("resolution", nullable(num_from(0.0, f64::INFINITY))),
        ]),
        "stat.quality.gage.attribute" => obj(vec![
            ("part", Shape::Column),
            ("reference", Shape::Column),
            ("column", Shape::Column),
            ("data", choice(&["summarized", "raw"])),
            ("trials", nullable(whole(1.0, 1e9))),
            ("accept", Shape::Text(200)),
            ("side", choice(&["lower", "upper"])),
            ("limit", num()),
            ("method", choice(&["aiag", "regression"])),
        ]),
        "stat.regression.fitted-line" => obj(vec![
            ("response", Shape::Column),
            ("predictor", Shape::Column),
            ("model", choice(&["linear", "quadratic", "cubic"])),
            ("level", means_level()),
            ("predict", list(num(), 0, 100)),
            ("showCi", Shape::Bool),
            ("showPi", Shape::Bool),
            ("residuals", Shape::Bool),
        ]),
        "stat.regression.fit" => obj(vec![
            ("response", Shape::Column),
            ("continuous", columns(0, MANY)),
            ("categorical", columns(0, MANY)),
            ("model", choice(REGRESSION_MODELS)),
            ("weights", Shape::OptionalColumn),
            ("residuals", Shape::Bool),
            ("selection", choice(&["none", "stepwise", "forward", "backward", "forwardAicc", "forwardBic"])),
            ("alphaEnter", nullable(num_from(0.0, 1.0))),
            ("alphaRemove", nullable(num_from(0.0, 1.0))),
            ("hierarchical", Shape::Bool),
            ("predict", Shape::Bool),
            ("level", means_level()),
        ]),
        "stat.anova.glm" => obj(vec![
            ("response", Shape::Column),
            ("factors", columns(1, MANY)),
            ("covariates", columns(0, MANY)),
            ("model", choice(GLM_MODELS)),
            ("means", Shape::Bool),
            ("comparisons", Shape::Bool),
            ("residuals", Shape::Bool),
            ("predict", Shape::Bool),
            ("level", means_level()),
            // Dunnett's comparisons: the factor compared with a control (null: none), its control level
            // (null: the first) and the alternative; null in settings saved before them.
            ("controlFactor", Shape::OptionalColumn),
            ("control", nullable(Shape::Text(200))),
            ("alternative", nullable(choice(ALTERNATIVES))),
        ]),
        // P11: MANOVA.
        "stat.anova.manova" => obj(vec![
            ("responses", columns(2, 20)),
            ("factors", columns(1, MANY)),
            ("covariates", columns(0, MANY)),
            ("model", choice(GLM_MODELS)),
            ("means", Shape::Bool),
            ("anovas", Shape::Bool),
            ("matrices", Shape::Bool),
        ]),
        "stat.regression.best-subsets" => obj(vec![
            ("response", Shape::Column),
            ("free", columns(1, MOST_FREE_PREDICTORS)),
            ("always", columns(0, MANY)),
            ("best", whole(1.0, 10.0)),
        ]),
        "stat.regression.binary-logistic" => obj(vec![
            ("response", Shape::Column),
            ("trials", Shape::OptionalColumn),
            ("event", nullable(Shape::Text(200))),
            ("continuous", columns(0, MANY)),
            ("categorical", columns(0, MANY)),
            ("model", choice(REGRESSION_MODELS)),
            ("link", choice(GLM_LINKS)),
            ("level", means_level()),
            ("residuals", Shape::Bool),
            ("predict", Shape::Bool),
        ]),
        // P11: a response of three or more categories, in an order or in none.
        "stat.regression.ordinal-logistic" => obj(vec![
            ("response", Shape::Column),
            ("frequencies", Shape::OptionalColumn),
            ("order", nullable(list(Shape::Text(200), 0, 100))),
            ("continuous", columns(0, MANY)),
            ("categorical", columns(0, MANY)),
            ("model", choice(REGRESSION_MODELS)),
            ("link", choice(GLM_LINKS)),
            ("level", means_level()),
            ("predict", Shape::Bool),
        ]),
        "stat.regression.nominal-logistic" => obj(vec![
            ("response", Shape::Column),
            ("frequencies", Shape::OptionalColumn),
            ("reference", nullable(Shape::Text(200))),
            ("continuous", columns(0, MANY)),
            ("categorical", columns(0, MANY)),
            ("model", choice(REGRESSION_MODELS)),
            ("level", means_level()),
            ("predict", Shape::Bool),
        ]),
        "stat.regression.poisson" => obj(vec![
            ("response", Shape::Column),
            ("exposure", Shape::OptionalColumn),
            ("continuous", columns(0, MANY)),
            ("categorical", columns(0, MANY)),
            ("model", choice(REGRESSION_MODELS)),
            ("level", means_level()),
            ("residuals", Shape::Bool),
            ("predict", Shape::Bool),
        ]),
        "stat.doe.factorial.analyze" => obj(vec![
            ("response", Shape::Column),
            ("factors", columns(1, MOST_DESIGN_FACTORS)),
            ("levels", design_levels(MOST_DESIGN_FACTORS)),
            ("blocks", Shape::OptionalColumn),
            ("order", whole(1.0, MOST_DESIGN_FACTORS as f64)),
            ("curvature", Shape::Bool),
            ("alpha", num_from(0.000_001, 0.5)),
            ("residuals", Shape::Bool),
        ]),
        "stat.doe.factorial.binary" => obj(vec![
            ("response", Shape::Column),
            ("trials", Shape::OptionalColumn),
            ("event", nullable(Shape::Text(200))),
            ("factors", columns(1, MOST_DESIGN_FACTORS)),
            ("levels", design_levels(MOST_DESIGN_FACTORS)),
            ("blocks", Shape::OptionalColumn),
            ("order", whole(1.0, MOST_DESIGN_FACTORS as f64)),
            ("curvature", Shape::Bool),
            ("link", choice(GLM_LINKS)),
            ("alpha", num_from(0.000_001, 0.5)),
            ("residuals", Shape::Bool),
        ]),
        // P11: screening and split-plot designs.
        "stat.doe.screening.analyze" => obj(vec![
            ("response", Shape::Column),
            ("factors", columns(2, MOST_SCREENED_FACTORS)),
            ("levels", design_levels(MOST_SCREENED_FACTORS)),
            ("blocks", Shape::OptionalColumn),
            ("terms", choice(&["linear", "interactions", "squares", "quadratic"])),
            ("selection", choice(&["none", "stepwise", "forward", "backward", "forwardAicc", "forwardBic"])),
            ("alphaEnter", nullable(num_from(0.0, 1.0))),
            ("alphaRemove", nullable(num_from(0.0, 1.0))),
            ("hierarchical", Shape::Bool),
            ("alpha", num_from(0.000_001, 0.5)),
            ("residuals", Shape::Bool),
        ]),
        "stat.doe.factorial.analyze-split-plot" => obj(vec![
            ("response", Shape::Column),
            ("hard", columns(1, 3)),
            ("easy", columns(1, 9)),
            ("plots", Shape::OptionalColumn),
            ("blocks", Shape::OptionalColumn),
            ("order", whole(1.0, 10.0)),
            ("alpha", num_from(0.000_001, 0.5)),
            ("residuals", Shape::Bool),
        ]),
        "stat.doe.response-surface.analyze" => obj(vec![
            ("response", Shape::Column),
            ("factors", columns(2, 10)),
            ("levels", design_levels(10)),
            ("blocks", Shape::OptionalColumn),
            ("model", choice(&["full", "linear", "squares", "interactions"])),
            ("alpha", num_from(0.000_001, 0.5)),
            ("residuals", Shape::Bool),
        ]),
        "stat.doe.mixture.analyze" => obj(vec![
            ("response", Shape::Column),
            ("components", columns(2, 10)),
            ("blocks", Shape::OptionalColumn),
            ("model", choice(&["quadratic", "linear", "specialCubic", "fullCubic"])),
            ("pseudo", Shape::Bool),
            ("alpha", num_from(0.000_001, 0.5)),
            ("trace", Shape::Bool),
            ("residuals", Shape::Bool),
        ]),
        "stat.doe.taguchi.analyze" => obj(vec![
            ("responses", columns(1, 50)),
            ("factors", columns(1, 50)),
            ("signal", choice(&["larger", "smaller", "nominal", "nominalSd"])),
            ("alpha", num_from(0.000_001, 0.5)),
        ]),
        "stat.regression.optimizer" => obj(vec![
            (
                "responses",
                list(
                    obj(vec![
                        ("response", Shape::Column),
                        ("goal", choice(OPTIMIZER_GOALS)),
                        ("lower", nullable(num())),
                        ("target", num()),
                        ("upper", nullable(num())),
                        ("weight", num_from(0.1, 10.0)),
                        ("importance", num_from(0.1, 10.0)),
                    ]),
                    1,
                    MOST_OPTIMIZER_RESPONSES,
                ),
            ),
            ("continuous", columns(0, MOST_OPTIMIZER_CONTINUOUS)),
            ("categorical", columns(0, MANY)),
            ("model", choice(REGRESSION_MODELS)),
            ("level", means_level()),
        ]),
        // P11: nonlinear, orthogonal and partial least squares regression.
        "stat.regression.nonlinear" => obj(vec![
            ("response", Shape::Column),
            ("predictors", columns(1, MOST_NONLINEAR_PREDICTORS)),
            ("curve", choice(NONLINEAR_CURVES)),
            ("formula", Shape::Text(2000)),
            (
                "parameters",
                list(
                    obj(vec![
                        ("name", Shape::Text(200)),
                        ("start", nullable(num())),
                        ("lower", nullable(num())),
                        ("upper", nullable(num())),
                        ("locked", Shape::Bool),
                    ]),
                    0,
                    MOST_NONLINEAR_PARAMETERS,
                ),
            ),
            ("method", choice(NONLINEAR_METHODS)),
            ("predict", list(num(), 0, 100)),
            ("predictRows", Shape::Bool),
            ("level", means_level()),
            ("showCi", Shape::Bool),
            ("showPi", Shape::Bool),
            ("residuals", Shape::Bool),
        ]),
        "stat.regression.pls" => obj(vec![
            ("responses", columns(1, MOST_PLS_RESPONSES)),
            ("continuous", columns(0, MANY)),
            ("categorical", columns(0, MANY)),
            ("components", nullable(whole(1.0, MOST_PLS_COMPONENTS as f64))),
            ("validation", choice(&["one", "runs", "groups", "none"])),
            ("size", whole(1.0, 1e6)),
            ("groups", Shape::OptionalColumn),
            ("predict", Shape::Bool),
            ("level", means_level()),
            ("listed", Shape::Bool),
            ("residuals", Shape::Bool),
        ]),
        "stat.regression.orthogonal" => obj(vec![
            ("response", columns(1, MOST_REPEATED_READINGS)),
            ("predictor", columns(1, MOST_REPEATED_READINGS)),
            ("ratio", nullable(num_from(0.0, f64::INFINITY))),
            ("compare", Shape::Bool),
            ("at", list(num(), 0, 100)),
            ("level", means_level()),
            ("leastSquares", Shape::Bool),
            ("residuals", Shape::Bool),
        ]),
        "stat.quality.attribute-agreement" => obj(vec![
            ("rating", Shape::Column),
            ("sample", Shape::Column),
            ("appraiser", Shape::Column),
            ("standard", Shape::OptionalColumn),
            ("ordered", Shape::Bool),
            ("level", means_level()),
        ]),
        "stat.quality.gage.nested" => obj(vec![
            ("part", Shape::Column),
            ("operator", Shape::Column),
            ("column", Shape::Column),
            ("multiplier", num_from(0.0, 100.0)),
            ("lower", nullable(num())),
            ("upper", nullable(num())),
            ("tolerance", nullable(num_from(0.0, f64::INFINITY))),
            ("historical", nullable(num_from(0.0, f64::INFINITY))),
        ]),
        "stat.quality.chunky-data" => obj(vec![
            ("layout", layout()),
            ("columns", columns(1, MANY)),
            ("subgroup", subgroup()),
            ("increment", nullable(num_from(1e-12, f64::INFINITY))),
        ]),
        "stat.quality.capability.normal" | "stat.quality.capability.summary" => capability_shape(),
        _ => return None,
    })
}

/// The checks a command's dialog makes that its shape cannot, such as a distribution's parameters
/// or a subgroup size of at least 2: whatever the dialog would not let through.
pub fn valid(id: &str, s: &Js) -> bool {
    if let Some(kind) = chart_kind(id) {
        return chart_valid(kind, s);
    }
    if id.starts_with("stat.control-charts.time-weighted.") {
        return time_weighted_ok(s);
    }
    if let Some(kind) = special_kind(id) {
        return special_ok(kind, s);
    }
    if id.starts_with("stat.control-charts.rare-events.") {
        return rare_ok(id, s);
    }
    if id.starts_with("stat.control-charts.multivariate.") {
        return multivariate_ok(id, s);
    }
    if let Some(analysis) = capability_more_kind(id) {
        return capability_more_ok(analysis, s);
    }
    // P11: distribution identification, the Johnson transformation and automated capability.
    if let Some(ok) = crate::fits::ok(id, s) {
        return ok;
    }
    match id {
        id if id.starts_with("assistant.") => crate::assistant::ok(s),
        "stat.quality.tolerance-intervals" => tolerance_interval_ok(s),
        "stat.quality.acceptance-sampling" => acceptance_ok(s),
        "stat.quality.gage.vda-5" => vda5_ok(s),
        "stat.quality.multi-vari" | "stat.quality.variability" => variation_ok(s),
        "stat.dominant-cause.measurement-agreement" => n(s, "first") != n(s, "second") && n(s, "level") < 1.0,
        "stat.dominant-cause.tolerance-parallelogram" => parallelogram_ok(s),
        "stat.control-charts.acceptance" => acceptance_chart_ok(s),
        // P5's dominant-cause tools.
        "stat.dominant-cause.components-search" | "stat.dominant-cause.variables-search" => dominant_search_ok(s),
        "stat.dominant-cause.concentration" => concentration_ok(s),
        "stat.dominant-cause.pre-control" => pre_control_ok(s),
        "stat.quality.oee" => oee_ok(s),
        // P9: decomposition's first value lies within its season.
        "stat.time-series.decomposition" => n(s, "first") <= n(s, "length"),
        // P9: cluster observations and cluster variables.
        "stat.multivariate.cluster-observations" | "stat.multivariate.cluster-variables" => cluster_ok(s),
        // P9: two different series.
        "stat.time-series.cross-correlation" => n(s, "x") != n(s, "y"),
        // P11: the columns each kind of data needs, all different.
        "stat.multivariate.correspondence" => {
            let (rows, columns, weights) = (n(s, "rowVariable"), n(s, "columnVariable"), n(s, "frequencies"));
            let given = |column: f64| column >= 0.0;
            let counts: Vec<f64> = items(s, "counts").iter().filter_map(maybe).collect();
            let mut all: Vec<f64> = ["variables", "extraVariables"].iter().flat_map(|key| items(s, key)).filter_map(maybe).collect();
            match word(s, "data") {
                "raw" => given(rows) && given(columns) && rows != columns && !(given(weights) && (weights == rows || weights == columns)),
                "table" => counts.len() >= 2 && !counts.contains(&rows),
                _ => {
                    let count = all.len();
                    all.sort_by(f64::total_cmp);
                    all.dedup();
                    items(s, "variables").len() >= 2 && all.len() == count && !all.contains(&weights)
                }
            }
        }
        // P12: 1 to 50 predictors, none twice nor the response or the groups; the chances when they are
        // given, and the leaves when their number is.
        "stat.predictive.decision-tree" => {
            let mut all: Vec<f64> = ["continuous", "categorical"].iter().flat_map(|key| items(s, key)).filter_map(maybe).collect();
            let count = all.len();
            all.extend([n(s, "response"), n(s, "groups")]);
            let given = all.len();
            all.sort_by(f64::total_cmp);
            all.dedup();
            (1..=50).contains(&count)
                && all.len() == given
                && (word(s, "prior") != "given" || !items(s, "priors").is_empty())
                // Two folds leave one to choose the size on, which none could judge.
                && (word(s, "validation") == "none" || n(s, "folds") >= 3.0)
                && (word(s, "size") != "leaves" || maybe(field(s, "leaves")).is_some())
        }
        // P11: the group column not among the predictors, none twice, and the priors when they are given.
        "stat.multivariate.discriminant" => {
            let mut all: Vec<f64> = items(s, "predictors").iter().filter_map(maybe).collect();
            let count = all.len();
            all.sort_by(f64::total_cmp);
            all.dedup();
            all.len() == count && !all.contains(&n(s, "groups")) && (word(s, "prior") != "given" || !items(s, "priors").is_empty())
        }
        // P12: 1 to 200 predictors, none twice nor the response or the groups, and no more tried at a
        // split than there are.
        "stat.predictive.random-forest" => {
            let mut all: Vec<f64> = ["continuous", "categorical"].iter().flat_map(|key| items(s, key)).filter_map(maybe).collect();
            let count = all.len();
            all.push(n(s, "response"));
            if n(s, "groups") >= 0.0 {
                all.push(n(s, "groups"));
            }
            let given = all.len();
            all.sort_by(f64::total_cmp);
            all.dedup();
            (1..=200).contains(&count) && all.len() == given && maybe(field(s, "tries")).is_none_or(|tries| tries <= count as f64)
        }
        // P12: at least one predictor, no column twice, a tree's size its limit allows, no more
        // predictors tried than there are, and rows held out to choose the number of trees on.
        "stat.predictive.gradient-boosting" => {
            let mut all: Vec<f64> = ["continuous", "categorical"].iter().flat_map(|key| items(s, key)).filter_map(maybe).collect();
            let count = all.len();
            all.push(n(s, "response"));
            all.extend(maybe(field(s, "groups")).filter(|&column| column >= 0.0));
            let given = all.len();
            all.sort_by(f64::total_cmp);
            all.dedup();
            let size = n(s, "size");
            (1..=50).contains(&count)
                && all.len() == given
                && if word(s, "limit") == "depth" { size <= 10.0 } else { size >= 2.0 }
                && maybe(field(s, "tries")).is_none_or(|tries| tries <= count as f64)
                && (field(s, "choose") != &Js::Bool(true)
                    || match word(s, "validation") {
                        "none" => false,
                        "auto" | "folds" => n(s, "folds") >= 3.0,
                        _ => true,
                    })
        }
        // P12: at least one predictor, no column twice, and no kind of model twice.
        "stat.predictive.model-comparison" => {
            let mut all: Vec<f64> = ["continuous", "categorical"].iter().flat_map(|key| items(s, key)).filter_map(maybe).collect();
            let count = all.len();
            all.push(n(s, "response"));
            all.extend(maybe(field(s, "groups")).filter(|&column| column >= 0.0));
            let given = all.len();
            all.sort_by(f64::total_cmp);
            all.dedup();
            let kinds = items(s, "candidates");
            (1..=50).contains(&count) && all.len() == given && kinds.iter().enumerate().all(|(i, kind)| !kinds[..i].contains(kind))
        }
        // P11: no more factors than columns (nor, by maximum likelihood, than leave the fit degrees
        // of freedom), and the orthomax rotation's gamma.
        "stat.multivariate.factor" => {
            let p = items(s, "columns").len() as f64;
            let fits = |m: f64| if word(s, "method") == "ml" { m < p && (p - m).powi(2) >= p + m } else { m <= p };
            maybe(field(s, "factors")).is_none_or(fits) && (word(s, "rotation") != "orthomax" || maybe(field(s, "gamma")).is_some())
        }
        // P9: no more components than columns.
        "stat.multivariate.principal-components" => maybe(field(s, "components")).is_none_or(|k| k <= items(s, "columns").len() as f64),
        // P9: a moving average's origin from its length on; given smoothing weights may be 0, a
        // part that never moves, as the shape's range allows.
        "stat.time-series.moving-average" => maybe(field(s, "origin")).is_none_or(|o| o >= n(s, "length")),
        "stat.dominant-cause.end-count" => {
            // A column not given is null or −1.
            let given = |key: &str| n(s, key) >= 0.0;
            if given("samples") || given("groups") {
                given("samples") && given("groups") && n(s, "samples") != n(s, "groups") && !given("first") && !given("second")
            } else {
                given("first") && given("second") && n(s, "first") != n(s, "second")
            }
        }
        "stat.dominant-cause.b-vs-c" => n(s, "better") != n(s, "current"),
        "stat.dominant-cause.paired-comparisons" | "stat.dominant-cause.product-process-search" => {
            let status = n(s, "status");
            !items(s, "columns").iter().any(|c| maybe(c) == Some(status)) && !crate::js::trim(word(s, "good")).is_empty()
        }
        // P9: Winters' method.
        "stat.time-series.winters" => winters_ok(s),
        // P11: the mixed effects model and the expanded gage R&R.
        "stat.anova.mixed" => mixed_ok(s),
        "stat.quality.gage.expanded" => expanded_gage_ok(s),
        // P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
        "stat.time-series.arima" | "stat.time-series.best-arima" | "stat.time-series.dickey-fuller" => arima_ok(id, s),
        // P11: Cox regression and repairable systems.
        "stat.reliability.cox" => cox_ok(s),
        "stat.reliability.repairable" => repairable_ok(s),
        // P11: the distribution analysis of life data.
        "stat.reliability.distribution" => life_distribution_ok(s),
        // P11: accelerated life testing, regression with life data and probit analysis.
        "stat.reliability.accelerated-life" | "stat.reliability.life-regression" | "stat.reliability.probit" => life_stress::valid(id, s),
        // P11: test plans, warranty analysis and the stability study.
        "stat.reliability.test-plans" | "stat.reliability.warranty" | "stat.reliability.stability" => crate::life_plans::valid(id, s),
        "stat.basic.one-z" | "stat.basic.one-t" | "stat.basic.two-t" | "stat.basic.paired-t" => means_data_ok(id, s),
        id if basic_shape(id).is_some() => basic_ok(id, s),
        "stat.basic.poisson-fit" => n(s, "frequencies") != n(s, "column") && maybe(field(s, "historical")).is_none_or(|mean| mean > 0.0),
        "stat.anova.one-way" => anova_ok(s),
        "stat.anova.means" => anom_ok(s),
        "stat.anova.equal-variances" => equal_variances_ok(s),
        "stat.anova.main-effects" | "stat.anova.interaction" => factor_plots_ok(s),
        "stat.tables.cross-tabulation" => {
            let (rows, columns, frequencies) = (n(s, "rowVariable"), n(s, "columnVariable"), n(s, "frequencies"));
            rows != columns && frequencies != rows && frequencies != columns
        }
        "stat.tables.chi-square-fit" => {
            let (column, names, proportions) = (n(s, "column"), n(s, "names"), n(s, "proportions"));
            (word(s, "test") == "equal" || proportions >= 0.0)
                && (names.is_nan()
                    || names < 0.0
                    || (matches!(field(s, "summarized"), Js::Bool(true)) && names != column && names != proportions))
                && proportions != column
        }
        "stat.tables.tabulated" => {
            // The factors are different columns, layers only over columns, each statistic once.
            let factors: Vec<f64> = ["rowVariable", "columnVariable", "layerVariable"]
                .into_iter()
                .filter(|key| is_column(s, key))
                .map(|key| n(s, key))
                .collect();
            let words: Vec<&str> = items(s, "statistics").iter().filter_map(|name| crate::json::text(Some(name))).collect();
            (is_column(s, "columnVariable") || !is_column(s, "layerVariable"))
                && factors.iter().enumerate().all(|(i, a)| !factors[..i].contains(a))
                && words.iter().enumerate().all(|(i, a)| !words[..i].contains(a))
        }
        "stat.nonparametrics.mann-whitney" | "stat.resampling.bootstrap-two" | "stat.resampling.randomization" => {
            n(s, "first") != n(s, "second")
        }
        "stat.nonparametrics.kruskal-wallis" | "stat.nonparametrics.mood-median" => n(s, "column") != n(s, "factor"),
        "stat.nonparametrics.friedman" => {
            let (column, treatment, block) = (n(s, "column"), n(s, "treatment"), n(s, "block"));
            column != treatment && column != block && treatment != block
        }
        id if id.starts_with("stat.equivalence.") => equivalence_ok(id, s),
        "stat.power.estimation" => estimation_ok(s),
        "stat.power.tolerance-intervals" => tolerance_ok(s),
        "stat.power.factorial" | "stat.power.plackett-burman" => design_power_ok(id, s),
        id if id.starts_with("stat.power.") => power_ok(id, s),
        "graph.distribution" => valid_plot(s),
        "graph.interval" => word(s, "bars") == "se" || dialog_level(n(s, "level")),
        "graph.bar" => valid_bar_chart(s),
        "graph.pie" => (word(s, "pies") == "table") == (n(s, "categories") >= 0.0) && combine_ok(field(s, "combine")),
        "stat.quality.run-chart" | "stat.quality.chunky-data" => subgroups_ok(s, false),
        "stat.quality.gage.crossed" => gage_ok(s, false),
        "stat.quality.gage.nested" => gage_ok(s, true),
        "stat.quality.gage.emp" => {
            let (part, operator, column) = (n(s, "part"), n(s, "operator"), n(s, "column"));
            part != column
                && operator != part
                && operator != column
                && n(s, "alpha") > 0.0
                && n(s, "decision") > 0.0
                && n(s, "decision") < 1.0
                && maybe(field(s, "increment")).is_none_or(|i| i > 0.0)
        }
        "stat.quality.gage.run-chart" => {
            let (part, operator, column) = (n(s, "part"), n(s, "operator"), n(s, "column"));
            part != column && operator != part && operator != column
        }
        "stat.quality.gage.linearity-bias" => n(s, "reference") != n(s, "column") && maybe(field(s, "variation")).is_none_or(|v| v > 0.0),
        "stat.quality.gage.type-1" => type1_ok(s),
        "stat.quality.gage.attribute" => {
            let (part, reference, column) = (n(s, "part"), n(s, "reference"), n(s, "column"));
            let distinct = part != reference && part != column && reference != column;
            let data_ok = if word(s, "data") == "raw" {
                !crate::js::trim(word(s, "accept")).is_empty()
            } else {
                maybe(field(s, "trials")).is_some_and(|t| t >= 1.0)
            };
            distinct && data_ok
        }
        "stat.regression.fitted-line" => n(s, "response") != n(s, "predictor"),
        "stat.regression.fit" => {
            let mut predictors: Vec<f64> = items(s, "continuous").iter().chain(items(s, "categorical")).filter_map(maybe).collect();
            let count = predictors.len();
            predictors.sort_by(f64::total_cmp);
            predictors.dedup();
            let (response, weights) = (n(s, "response"), n(s, "weights"));
            // An alpha above 0; to enter at most to remove, when stepwise uses both.
            let alpha = |key: &str| maybe(field(s, key));
            let alphas = [alpha("alphaEnter"), alpha("alphaRemove")].iter().flatten().all(|a| *a > 0.0)
                && (word(s, "selection") != "stepwise" || alpha("alphaEnter").unwrap_or(0.15) <= alpha("alphaRemove").unwrap_or(0.15));
            count > 0
                && predictors.len() == count
                && !predictors.contains(&response)
                && weights != response
                && !predictors.contains(&weights)
                && alphas
        }
        "stat.anova.glm" => {
            let mut predictors: Vec<f64> = items(s, "factors").iter().chain(items(s, "covariates")).filter_map(maybe).collect();
            let count = predictors.len();
            predictors.sort_by(f64::total_cmp);
            predictors.dedup();
            // Dunnett's comparisons are of one of the factors.
            let compared = maybe(field(s, "controlFactor"))
                .is_none_or(|factor| factor < 0.0 || items(s, "factors").iter().filter_map(maybe).any(|f| f == factor));
            count > 0 && predictors.len() == count && !predictors.contains(&n(s, "response")) && compared
        }
        // P11: MANOVA: no column twice, whether response, factor or covariate.
        "stat.anova.manova" => {
            let mut all: Vec<f64> =
                items(s, "responses").iter().chain(items(s, "factors")).chain(items(s, "covariates")).filter_map(maybe).collect();
            let count = all.len();
            all.sort_by(f64::total_cmp);
            all.dedup();
            all.len() == count
        }
        "stat.regression.best-subsets" => {
            let mut predictors: Vec<f64> = items(s, "free").iter().chain(items(s, "always")).filter_map(maybe).collect();
            let count = predictors.len();
            predictors.sort_by(f64::total_cmp);
            predictors.dedup();
            predictors.len() == count && !predictors.contains(&n(s, "response"))
        }
        "stat.regression.ordinal-logistic" | "stat.regression.nominal-logistic" => {
            let mut predictors: Vec<f64> = items(s, "continuous").iter().chain(items(s, "categorical")).filter_map(maybe).collect();
            let count = predictors.len();
            predictors.sort_by(f64::total_cmp);
            predictors.dedup();
            let response = n(s, "response");
            let frequencies = n(s, "frequencies");
            count > 0
                && predictors.len() == count
                && !predictors.contains(&response)
                && frequencies != response
                && !predictors.contains(&frequencies)
        }
        "stat.regression.binary-logistic" | "stat.regression.poisson" => {
            let mut predictors: Vec<f64> = items(s, "continuous").iter().chain(items(s, "categorical")).filter_map(maybe).collect();
            let count = predictors.len();
            predictors.sort_by(f64::total_cmp);
            predictors.dedup();
            let response = n(s, "response");
            let extra = n(s, if id == "stat.regression.poisson" { "exposure" } else { "trials" });
            count > 0 && predictors.len() == count && !predictors.contains(&response) && extra != response && !predictors.contains(&extra)
        }
        "stat.quality.attribute-agreement" => {
            let (rating, sample, appraiser, standard) = (n(s, "rating"), n(s, "sample"), n(s, "appraiser"), n(s, "standard"));
            rating != sample
                && rating != appraiser
                && sample != appraiser
                && (!is_column(s, "standard") || ![rating, sample, appraiser].contains(&standard))
        }
        "stat.quality.pareto" => combine_ok(field(s, "combine")),
        // P10: the parallel coordinates, binned scatter and wafer plots.
        "graph.advanced.parallel" => parallel_ok(s),
        "graph.advanced.binned-scatterplot" => binned_ok(s),
        "graph.advanced.wafer" => wafer_ok(s),
        "graph.3d.contour" | "graph.3d.surface" | "graph.3d.wireframe" => {
            let (z, y, x) = (n(s, "z"), n(s, "y"), n(s, "x"));
            z != y && z != x && y != x
        }
        "graph.builder" => valid_builder(s),
        "graph.advanced.heatmap" => {
            let (rows, columns) = (n(s, "rowVariable"), n(s, "columnVariable"));
            let (center, low, high) = (maybe(field(s, "center")), maybe(field(s, "low")), maybe(field(s, "high")));
            rows != columns
                && (!is_column(s, "value") || ![rows, columns].contains(&n(s, "value")))
                && (word(s, "scale") != "diverging" || center.is_some())
                && !matches!((low, high), (Some(low), Some(high)) if low >= high)
        }
        "stat.doe.factorial.analyze" | "stat.doe.response-surface.analyze" => {
            let mut used: Vec<f64> = items(s, "factors").iter().filter_map(maybe).collect();
            let factors = used.len();
            used.push(n(s, "response"));
            if is_column(s, "blocks") {
                used.push(n(s, "blocks"));
            }
            let count = used.len();
            used.sort_by(f64::total_cmp);
            used.dedup();
            used.len() == count && factors > 0 && n(s, "alpha") > 0.0 && levels_fit(s, factors)
        }
        "stat.doe.factorial.binary" => {
            let mut used: Vec<f64> = items(s, "factors").iter().filter_map(maybe).collect();
            let factors = used.len();
            used.push(n(s, "response"));
            for extra in ["trials", "blocks"] {
                if is_column(s, extra) {
                    used.push(n(s, extra));
                }
            }
            let count = used.len();
            used.sort_by(f64::total_cmp);
            used.dedup();
            used.len() == count && factors > 0 && n(s, "alpha") > 0.0 && levels_fit(s, factors)
        }
        // P11: screening and split-plot designs.
        "stat.doe.screening.analyze" => {
            let mut used: Vec<f64> = items(s, "factors").iter().filter_map(maybe).collect();
            let factors = used.len();
            used.push(n(s, "response"));
            if is_column(s, "blocks") {
                used.push(n(s, "blocks"));
            }
            let count = used.len();
            used.sort_by(f64::total_cmp);
            used.dedup();
            let alpha = |key: &str| maybe(field(s, key));
            let alphas = [alpha("alphaEnter"), alpha("alphaRemove")].iter().flatten().all(|a| *a > 0.0)
                && (word(s, "selection") != "stepwise" || alpha("alphaEnter").unwrap_or(0.15) <= alpha("alphaRemove").unwrap_or(0.15));
            used.len() == count && factors > 1 && n(s, "alpha") > 0.0 && alphas && levels_fit(s, factors)
        }
        "stat.doe.factorial.analyze-split-plot" => {
            let mut used: Vec<f64> = items(s, "hard").iter().chain(items(s, "easy")).filter_map(maybe).collect();
            let factors = used.len();
            used.push(n(s, "response"));
            for extra in ["plots", "blocks"] {
                if is_column(s, extra) {
                    used.push(n(s, extra));
                }
            }
            let count = used.len();
            used.sort_by(f64::total_cmp);
            used.dedup();
            used.len() == count && (2..=10).contains(&factors) && n(s, "alpha") > 0.0
        }
        "stat.doe.mixture.analyze" => {
            let mut used: Vec<f64> = items(s, "components").iter().filter_map(maybe).collect();
            let components = used.len();
            used.push(n(s, "response"));
            if is_column(s, "blocks") {
                used.push(n(s, "blocks"));
            }
            let count = used.len();
            used.sort_by(f64::total_cmp);
            used.dedup();
            used.len() == count && components >= 2 && !(components < 3 && word(s, "model") == "specialCubic") && n(s, "alpha") > 0.0
        }
        "stat.doe.taguchi.analyze" => {
            let mut used: Vec<f64> = items(s, "responses").iter().filter_map(maybe).collect();
            let responses = used.len();
            used.extend(items(s, "factors").iter().filter_map(maybe));
            let count = used.len();
            used.sort_by(f64::total_cmp);
            used.dedup();
            used.len() == count && count > responses && !(responses < 2 && word(s, "signal").starts_with("nominal")) && n(s, "alpha") > 0.0
        }
        "stat.regression.optimizer" => {
            let goals = items(s, "responses");
            let mut used: Vec<f64> = goals.iter().map(|goal| n(goal, "response")).collect();
            let responses = used.len();
            let predictors: Vec<f64> = items(s, "continuous").iter().chain(items(s, "categorical")).filter_map(maybe).collect();
            used.extend(&predictors);
            let count = used.len();
            used.sort_by(f64::total_cmp);
            used.dedup();
            let in_order = |goal: &Js| {
                let (lower, target, upper) = (maybe(field(goal, "lower")), n(goal, "target"), maybe(field(goal, "upper")));
                match word(goal, "goal") {
                    "maximize" => lower.is_some_and(|lower| lower < target),
                    "minimize" => upper.is_some_and(|upper| target < upper),
                    _ => lower.is_some_and(|lower| lower < target) && upper.is_some_and(|upper| target < upper),
                }
            };
            responses > 0 && !predictors.is_empty() && used.len() == count && goals.iter().all(in_order)
        }
        // P11: nonlinear, orthogonal and partial least squares regression.
        "stat.regression.nonlinear" => {
            let mut used: Vec<f64> = items(s, "predictors").iter().filter_map(maybe).collect();
            let predictors = used.len();
            used.push(n(s, "response"));
            used.sort_by(f64::total_cmp);
            used.dedup();
            let own = word(s, "curve") == "own";
            // Its least value below its largest, and a locked parameter with the value it is locked at.
            let sound = |parameter: &Js| {
                let (start, lower, upper) =
                    (maybe(field(parameter, "start")), maybe(field(parameter, "lower")), maybe(field(parameter, "upper")));
                let locked = matches!(field(parameter, "locked"), Js::Bool(true));
                !matches!((lower, upper), (Some(lower), Some(upper)) if lower >= upper) && !(locked && start.is_none())
            };
            used.len() == predictors + 1
                && if own { !crate::js::trim(word(s, "formula")).is_empty() } else { predictors == 1 }
                && items(s, "parameters").iter().all(sound)
                && (predictors == 1 || items(s, "predict").is_empty())
        }
        "stat.regression.pls" => {
            let predictors: Vec<f64> = items(s, "continuous").iter().chain(items(s, "categorical")).filter_map(maybe).collect();
            let mut used: Vec<f64> = items(s, "responses").iter().filter_map(maybe).chain(predictors.iter().copied()).collect();
            let count = used.len();
            used.sort_by(f64::total_cmp);
            used.dedup();
            // Each column once, a predictor at least, and a column of groups when they are left out.
            !predictors.is_empty() && used.len() == count && (word(s, "validation") != "groups" || n(s, "groups") >= 0.0)
        }
        "stat.regression.orthogonal" => {
            let (response, predictor) = (items(s, "response"), items(s, "predictor"));
            let mut used: Vec<f64> = response.iter().chain(predictor).filter_map(maybe).collect();
            used.sort_by(f64::total_cmp);
            used.dedup();
            // No column on both sides, and repeats on both to estimate the ratio from.
            used.len() == response.len() + predictor.len()
                && maybe(field(s, "ratio")).map_or(response.len() > 1 && predictor.len() > 1, |ratio| ratio > 0.0)
        }
        "stat.quality.cause-effect" => {
            let filled = |text: &str| !crate::js::trim(text).is_empty();
            filled(word(s, "effect"))
                || items(s, "branches").iter().any(|branch| filled(word(branch, "label")) || n(branch, "column") >= 0.0)
        }
        "stat.quality.capability.normal" | "stat.quality.capability.summary" => {
            let (lsl, usl) = (maybe(field(s, "lsl")), maybe(field(s, "usl")));
            subgroups_ok(s, true)
                && (lsl.is_some() || usl.is_some())
                && match (lsl, usl) {
                    (Some(lsl), Some(usl)) => lsl < usl,
                    _ => true,
                }
                && maybe(field(field(s, "historical"), "sigma")).is_none_or(|sigma| sigma > 0.0)
                // Cpm's target lies between the limits it has.
                && maybe(field(s, "target")).is_none_or(|t| lsl.is_none_or(|l| t >= l) && usl.is_none_or(|u| t <= u))
        }
        _ => true,
    }
}

/// Settings read from JSON against the worksheet as it is now, columns found by name; or all that
/// is wrong with them: the columns the worksheet lacks, where the JSON is not of the command's
/// shape, and whether, though of its shape, they break the command's other rules (`invalid`).
#[derive(Debug, PartialEq)]
pub enum Reading {
    Settings(Js),
    Wrong { missing: Vec<String>, problems: Vec<Problem>, invalid: bool },
}

/// `readSettings`: a command's settings from JSON. `id` must be a command's.
pub fn read_settings(id: &str, json: &Js, worksheet: &Worksheet) -> Reading {
    let Some(shape) = shape_of(id) else {
        return Reading::Wrong { missing: Vec::new(), problems: Vec::new(), invalid: true };
    };
    let mut missing: Vec<String> = Vec::new();
    let mut problems = Vec::new();
    let mut find = |reference: &str| match find_column(worksheet, reference) {
        Some(index) => index as f64,
        None => {
            if !missing.iter().any(|name| name == reference) {
                missing.push(reference.to_owned());
            }
            -1.0
        }
    };
    let settings = shape.read(json, &mut find, &mut problems, "");
    match settings {
        Some(settings) if missing.is_empty() => {
            if valid(id, &settings) {
                Reading::Settings(settings)
            } else {
                Reading::Wrong { missing, problems, invalid: true }
            }
        }
        _ => Reading::Wrong { missing, problems, invalid: false },
    }
}

/// The settings as JSON, each column by name, and the names of the columns they read, each once,
/// in the order they come.
pub fn write_settings(id: &str, settings: &Js, worksheet: &Worksheet) -> Option<(Js, Vec<String>)> {
    let shape = shape_of(id)?;
    let mut refs: Vec<String> = Vec::new();
    let json = shape.write(settings, &mut |index| {
        let reference = column_ref(worksheet, index);
        if !refs.contains(&reference) {
            refs.push(reference.clone());
        }
        reference
    });
    Some((json, refs))
}
