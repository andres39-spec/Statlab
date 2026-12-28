//! Stat › Regression › Fitted line plot: the Show-code Python that fits the same polynomial by
//! least squares exactly, in Python's fractions, and rounds each result once (statlab-engine's
//! `regression.rs` fits it in double-double arithmetic), the same data for the engine, and the
//! reader that turns the engine's output into a "test" result: the equation, the coefficients, the
//! model summary, the analysis of variance, the predictions and the unusual observations, the
//! fitted line with its bands, and the four plots of the residuals.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, values_of};
use crate::views::plain::regression::{equation, term};

/// The settings of a fitted line plot as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct FittedLineSettings {
    pub response: usize,
    pub predictor: usize,
    /// "linear", "quadratic" or "cubic".
    pub model: String,
    /// The confidence level of the bands and the predictions, a fraction.
    pub level: f64,
    /// Values of the predictor to predict the response at.
    pub predict: Vec<f64>,
    /// Draw the confidence band of the fit, and the prediction band.
    pub show_ci: bool,
    pub show_pi: bool,
    /// Draw the four plots of the residuals.
    pub residuals: bool,
}

/// The degree of a model's polynomial.
pub fn degree_of(model: &str) -> Option<u32> {
    match model {
        "linear" => Some(1),
        "quadratic" => Some(2),
        "cubic" => Some(3),
        _ => None,
    }
}

const SCRIPT: &str = r#"
EPS = Fraction(1, 2**52)


def to_float(v):
    """A fraction rounded once to the nearest double, or None past the largest."""
    try:
        f = float(v)
    except OverflowError:
        return None
    return f if math.isfinite(f) else None


def root(v):
    """The square root of a fraction (at least 0), to the doubles' last bits, or None past the largest."""
    if v == 0:
        return 0.0
    e = (v.numerator.bit_length() - v.denominator.bit_length()) // 2
    try:
        f = math.ldexp(math.sqrt(float(v / Fraction(4) ** e)), e)
    except OverflowError:
        return None
    return f if math.isfinite(f) else None


def signed_root(sign, v):
    r = root(v)
    return None if r is None else r if sign > 0 else -r if sign < 0 else 0.0


def unit_shift(values):
    """Values past 2^128 or below 2^-128 are worked in units of a power of two (exact)."""
    largest = max((abs(v) for v in values), default=0.0)
    return 0 if largest == 0 or 2.0**-128 <= largest <= 2.0**128 else -math.floor(math.log2(largest))


def solve(a, b):
    """a·c = b by Gauss-Jordan elimination in exact fractions; with b the identity's columns, the inverse."""
    k = len(a)
    rows = [list(a[i]) + list(b[i]) for i in range(k)]
    for col in range(k):
        pivot = next(r for r in range(col, k) if rows[r][col] != 0)
        rows[col], rows[pivot] = rows[pivot], rows[col]
        lead = rows[col][col]
        rows[col] = [v / lead for v in rows[col]]
        for r in range(k):
            if r != col and rows[r][col] != 0:
                factor = rows[r][col]
                rows[r] = [v - factor * w for v, w in zip(rows[r], rows[col])]
    return [row[k:] for row in rows]


def fit_polynomial(degree):
    """The least-squares coefficients of 1, x, ..., x^degree, (X'X)^-1 and the error sum of squares."""
    k = degree + 1
    xtx = [[power_sums[i + j] for j in range(k)] for i in range(k)]
    identity = [[Fraction(int(i == j)) for j in range(k)] for i in range(k)]
    inverse = solve(xtx, identity)
    b = [sum(inverse[i][j] * cross_sums[j] for j in range(k)) for i in range(k)]
    fits = [sum(b[j] * row[j] for j in range(k)) for row in powers]
    sse = sum((v - f) ** 2 for v, f in zip(Y, fits))
    return b, inverse, fits, sse


n = len(x)
p = degree + 1
if degree not in (1, 2, 3):
    raise ValueError("The fitted line must be linear, quadratic or cubic.")
if len(y) != n or len(rows) != n:
    raise ValueError("The response and the predictor must have the same number of values.")
if not 0 < confidence < 1:
    raise ValueError("The confidence level must be between 0 and 100 percent.")
if not all(math.isfinite(v) for v in [*x, *y, *predict]):
    raise ValueError("The values must be numbers.")
if n < p + 1:
    raise ValueError(f"A fit of degree {degree} needs at least {p + 1} observations.")
if len(set(x)) < p:
    raise ValueError(f"A fit of degree {degree} needs at least {p} different values of the predictor.")

# Every value exactly as the double it is.
X = [Fraction(v) for v in x]
Y = [Fraction(v) for v in y]
powers = [[v**j for j in range(p)] for v in X]
power_sums = [sum(v**m for v in X) for m in range(2 * degree + 1)]
cross_sums = [sum(v**j * w for v, w in zip(X, Y)) for j in range(p)]
b, inverse, fits, sse_raw = fit_polynomial(degree)
ybar = sum(Y) / n
sst = sum((v - ybar) ** 2 for v in Y)


def on_curve(sse):
    """An error within (8 eps)^2 of the total is the doubles' rounding of points on the curve, and 0."""
    return Fraction(0) if sse <= 64 * EPS * EPS * sst else sse


sse = on_curve(sse_raw)
df_error = n - p
mse = sse / df_error
s = root(mse)

# The coefficients, each with its standard error, t and two-sided p-value.
coefficients = []
for k in range(p):
    variance = mse * inverse[k][k]
    t = signed_root(b[k], b[k] * b[k] / variance) if variance > 0 else None
    coefficients.append({
        "power": k, "coef": to_float(b[k]), "se": root(variance),
        "t": t, "p": None if t is None else 2 * stats.t.sf(abs(t), df_error),
    })

# The analysis of variance, and each power's sequential test: the extra sum of squares of adding
# x^k to the polynomial of degree k - 1, against the error of the polynomial up to x^k.
ss_regression = sst - sse_raw
ms_regression = ss_regression / degree
F = to_float(ms_regression / mse) if mse > 0 else None
regression = {"df": degree, "ss": to_float(ss_regression), "ms": to_float(ms_regression), "f": F, "p": None if F is None else stats.f.sf(F, degree, df_error)}
error = {"df": df_error, "ss": to_float(sse), "ms": to_float(mse), "f": None, "p": None}
total = {"df": n - 1, "ss": to_float(sst), "ms": None, "f": None, "p": None}
previous = sst
sequential = []
for k in range(1, degree + 1):
    sse_k = sse_raw if k == degree else fit_polynomial(k)[3]
    ss = previous - sse_k
    previous = sse_k
    sse_k = on_curve(sse_k)
    f_k = to_float(ss / (sse_k / (n - k - 1))) if sse_k > 0 else None
    sequential.append({"df": 1, "ss": to_float(ss), "ms": to_float(ss), "f": f_k, "p": None if f_k is None else stats.f.sf(f_k, 1, n - k - 1)})

# R-squared, adjusted, and predicted by PRESS (none when an observation's leverage is 1).
leverage = [sum(row[i] * inverse[i][j] * row[j] for i in range(p) for j in range(p)) for row in powers]
residuals = [v - f for v, f in zip(Y, fits)]
fixed = any(1 - h <= Fraction(1, 10**12) for h in leverage)
press = None if fixed else Fraction(0) if sse == 0 else sum((e / (1 - h)) ** 2 for e, h in zip(residuals, leverage))
r_squared = to_float(1 - sse / sst) if sst > 0 else None
r_squared_adj = to_float(1 - mse / (sst / (n - 1))) if sst > 0 else None
r_squared_pred = to_float(1 - press / sst) if press is not None and sst > 0 else None

# The bands at 101 points across the data's x, and at the values to predict.
t_value = -stats.t.ppf((1 - confidence) / 2, df_error)


def fit_at(x0, extrapolated):
    row = [Fraction(x0) ** j for j in range(p)]
    value = sum(b[j] * row[j] for j in range(p))
    h = sum(row[i] * inverse[i][j] * row[j] for i in range(p) for j in range(p))
    se_fit = root(mse * h)
    se_new = root(mse * (1 + h))
    fit = to_float(value)

    def end(half, sign):
        return None if half is None else to_float(value + sign * Fraction(t_value) * Fraction(half))

    return {
        "x": x0, "fit": fit, "seFit": se_fit,
        "ciLower": end(se_fit, -1), "ciUpper": end(se_fit, 1),
        "piLower": end(se_new, -1), "piUpper": end(se_new, 1),
        "extrapolated": extrapolated,
    }


shift = unit_shift(x)
z_min, z_max = math.ldexp(min(x), shift), math.ldexp(max(x), shift)
curve = [fit_at(math.ldexp(z_min + (z_max - z_min) * k / 100, -shift), False) for k in range(101)]
x_min, x_max = min(x), max(x)
predictions = [fit_at(x0, x0 < x_min or x0 > x_max) for x0 in predict]

# Each observation's standardized residual, and the unusual observations.
standardized = [
    signed_root(e, e * e / (mse * (1 - h))) if mse > 0 and 1 - h > Fraction(1, 10**12) else None
    for e, h in zip(residuals, leverage)
]
high_leverage = min(3 * p / n, 0.99)
unusual = []
for i in range(n):
    large = standardized[i] is not None and abs(standardized[i]) > 2
    far = float(leverage[i]) > high_leverage
    if large or far:
        unusual.append({
            "row": rows[i], "x": x[i], "y": y[i], "fit": to_float(fits[i]), "residual": to_float(residuals[i]),
            "standardized": standardized[i], "largeResidual": large, "unusualX": far,
        })

result = {
    "n": n, "degree": degree, "confidence": confidence, "tValue": t_value,
    "coefficients": coefficients, "s": s,
    "rSquared": r_squared, "rSquaredAdj": r_squared_adj, "rSquaredPred": r_squared_pred, "press": None if press is None else to_float(press),
    "regression": regression, "error": error, "total": total, "sequential": sequential,
    "xMin": x_min, "xMax": x_max, "curve": curve, "predictions": predictions,
    "fits": [to_float(f) for f in fits], "residuals": [to_float(e) for e in residuals],
    "standardized": standardized, "leverage": [float(h) for h in leverage], "unusual": unusual,
}

terms = " + ".join(("*" if c["coef"] is None else f"{c['coef']:.6g}") + ("" if c["power"] == 0 else " x" if c["power"] == 1 else f" x^{c['power']}") for c in coefficients)
print(f"y = {terms}")
if s is not None and r_squared is not None:
    print(f"S = {s:.6g}, R-sq = {100 * r_squared:.2f}%")
if regression["p"] is not None:
    print(f"Regression: F = {F:.6g}, p = {regression['p']:.4g}")
"#;

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

/// The rows where both the response and the predictor are numbers: (x, y, row number).
fn observations(worksheet: &Worksheet, settings: &FittedLineSettings) -> (Vec<f64>, Vec<f64>, Vec<usize>, Vec<CellValue>) {
    let (xs_cells, ys_cells) = (values_of(worksheet, settings.predictor), values_of(worksheet, settings.response));
    let (mut xs, mut ys, mut rows, mut cells) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (i, (x, y)) in xs_cells.iter().zip(ys_cells).enumerate() {
        if let (Some(xv), Some(yv)) = (finite(x), finite(y)) {
            xs.push(xv);
            ys.push(yv);
            rows.push(i + 1);
            cells.push(y.clone());
        }
    }
    (xs, ys, rows, cells)
}

/// The run of a fitted line plot: its Python, its meta and the engine's input.
pub fn fitted_line_script(worksheet: &Worksheet, settings: &FittedLineSettings) -> Result<Built, String> {
    let degree = degree_of(&settings.model).ok_or("The model must be linear, quadratic or cubic.")?;
    let (x, y, rows, cells) = observations(worksheet, settings);
    let (response, predictor) = (variable_name(worksheet, settings.response), variable_name(worksheet, settings.predictor));
    let mut code = format!(
        "# Fitted line plot of {response} against {predictor}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport math\nfrom fractions import Fraction\n\nfrom scipy import stats\n\n# The predictor ({predictor}) and the response ({response}), in the rows where both are numbers.\nx = {}\ny = {}\nrows = [{}]  # each observation's row in the worksheet\ndegree = {degree}  # 1 linear, 2 quadratic, 3 cubic\nconfidence = {}  # of the bands and the predictions\npredict = {}  # values of the predictor to predict at\n",
        py_list(&x),
        py_list(&y),
        rows.iter().map(usize::to_string).collect::<Vec<_>>().join(", "),
        js::number_to_string(settings.level),
        py_list(&settings.predict),
    );
    code.push_str(SCRIPT);
    let meta = json!({
        "response": response,
        "predictor": predictor,
        "model": settings.model,
        "level": settings.level,
        "showCi": settings.show_ci,
        "showPi": settings.show_pi,
        "residuals": settings.residuals,
        "x": x,
        "y": y,
        "decimals": data_decimals(cells.iter()),
    });
    let input = json!({ "x": x, "y": y, "rows": rows, "degree": degree, "confidence": settings.level, "predict": settings.predict });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

fn finish(result: Value) -> Option<statlab_data::json::Js> {
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// Normal scores for n sorted values, Blom's (i − 3/8)/(n + 1/4).
fn normal_scores(n: usize) -> Vec<f64> {
    (1..=n).map(|i| statlab_core::pymath::normal_inv_cdf((i as f64 - 0.375) / (n as f64 + 0.25))).collect()
}

/// A histogram's edges and counts: ⌈log₂ n⌉ + 1 bins of equal width from the smallest to the largest.
fn histogram(values: &[f64]) -> Option<(Vec<f64>, Vec<f64>)> {
    let (lo, hi) = values.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
    if values.len() < 2 || lo >= hi || !(hi - lo).is_finite() {
        return None;
    }
    let bins = ((values.len() as f64).log2().ceil() as usize + 1).max(2);
    let width = (hi - lo) / bins as f64;
    let mut edges: Vec<f64> = (0..=bins).map(|k| lo + width * k as f64).collect();
    edges[bins] = hi;
    if edges.windows(2).any(|pair| pair[0] >= pair[1]) {
        return None;
    }
    let mut counts = vec![0.0; bins];
    for v in values {
        let k = (((v - lo) / width).floor() as usize).min(bins - 1);
        counts[k] += 1.0;
    }
    Some((edges, counts))
}

/// The four plots of a regression's residuals, from its `fits` and `residuals`: a normal
/// probability plot, against the fits, in the data's order, and a histogram.
pub(crate) fn residual_plots(value: &Value) -> (Vec<Value>, Vec<Value>) {
    let mut curves = Vec::new();
    let mut histograms = Vec::new();
    let residuals: Vec<Option<f64>> = value["residuals"].as_array().map(|r| r.iter().map(Value::as_f64).collect()).unwrap_or_default();
    let fits: Vec<Option<f64>> = value["fits"].as_array().map(|r| r.iter().map(Value::as_f64).collect()).unwrap_or_default();
    let present: Vec<f64> = residuals.iter().flatten().copied().collect();
    if present.len() >= 2 {
        // The normal probability plot, with the line of a normal distribution of the residuals' mean and spread.
        let mut sorted = present.clone();
        sorted.sort_by(f64::total_cmp);
        let scores = normal_scores(sorted.len());
        let count = sorted.len() as f64;
        let mean = sorted.iter().sum::<f64>() / count;
        let sd = (sorted.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / (count - 1.0)).sqrt();
        let normal_marks: Vec<Value> = sorted.iter().zip(&scores).map(|(r, z)| json!([r, z])).collect();
        let mut normal = json!({
            "title": p("regNormalTitle"),
            "xTitle": p("regResid"),
            "yTitle": p("regScore"),
            "series": [],
            "marks": normal_marks,
            "fitY": true,
            "key": p("regNormalKey"),
        });
        if sd > 0.0 && sd.is_finite() {
            let (lo, hi) = (sorted[0], sorted[sorted.len() - 1]);
            normal["series"] = json!([{ "name": "", "xs": [lo, hi], "ys": [(lo - mean) / sd, (hi - mean) / sd], "color": 1 }]);
        }
        curves.push(normal);
        // Against the fits.
        let versus: Vec<Value> = fits.iter().zip(&residuals).filter_map(|(f, r)| Some(json!([(*f)?, (*r)?]))).collect();
        curves.push(json!({
            "title": p("regVersusFitsTitle"),
            "xTitle": p("regFittedValue"),
            "yTitle": p("regResid"),
            "series": [],
            "marks": versus,
            "fitY": true,
            "reference": 0,
            "key": p("regVersusFitsKey"),
        }));
        // In the order of the data.
        let order: Vec<(f64, f64)> = residuals.iter().enumerate().filter_map(|(i, r)| Some(((i + 1) as f64, (*r)?))).collect();
        curves.push(json!({
            "title": p("regOrderTitle"),
            "xTitle": p("regOrder"),
            "yTitle": p("regResid"),
            "series": [{ "name": "", "xs": order.iter().map(|(i, _)| *i).collect::<Vec<_>>(), "ys": order.iter().map(|(_, r)| *r).collect::<Vec<_>>() }],
            "marks": order.iter().map(|(i, r)| json!([i, r])).collect::<Vec<_>>(),
            "fitY": true,
            "reference": 0,
            "key": p("regOrderKey"),
        }));
        if let Some((edges, counts)) = histogram(&present) {
            histograms.push(json!({ "title": p("regHistogramTitle"), "xTitle": p("regResid"), "yTitle": p("regFrequency"), "edges": edges, "counts": counts, "lines": [], "key": p("regHistogramKey") }));
        }
    }
    (curves, histograms)
}

/// A fitted line plot's result, from the engine's output and the builder's meta.
pub fn read_fitted_line(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    use crate::views::plain::regression::ALPHA;
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let coefficients = value["coefficients"].as_array()?;
    let curve_points = value["curve"].as_array()?;
    let (xs, ys) = (meta["x"].as_array()?, meta["y"].as_array()?);
    if coefficients.is_empty() || curve_points.is_empty() || xs.len() != ys.len() {
        return None;
    }
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let predictor = json!(meta["predictor"].as_str().unwrap_or_default());
    let degree = value["degree"].as_u64().unwrap_or(1);
    let level = meta["level"].as_f64().unwrap_or(0.95);
    let percent = num("number", &json!(statlab_data::js::number(&statlab_data::js::to_precision(100.0 * level, 12))));
    let mut tables = Vec::new();
    // The coefficients.
    tables.push(table(
        p("regCoefCaption"),
        &[(p("regTerm"), "text"), (p("regCoef"), "sig6"), (p("regSeCoef"), "sig4"), (p("regT"), "fixed2"), (p("regP"), "p")],
        coefficients
            .iter()
            .map(|c| {
                vec![term(&predictor, c["power"].as_u64().unwrap_or(0)), c["coef"].clone(), c["se"].clone(), c["t"].clone(), c["p"].clone()]
            })
            .collect(),
    ));
    // The model summary.
    let pct = |key: &str| value[key].as_f64().map_or(Value::Null, |r| json!(100.0 * r));
    tables.push(table(
        p("regSummaryCaption"),
        &[(p("regS"), "sig6"), (p("regRsq"), "fixed2"), (p("regRsqAdj"), "fixed2"), (p("regRsqPred"), "fixed2"), (p("regPress"), "sig6")],
        vec![vec![value["s"].clone(), pct("rSquared"), pct("rSquaredAdj"), pct("rSquaredPred"), value["press"].clone()]],
    ));
    // The analysis of variance.
    let line = |name: Value, line: &Value| {
        vec![name, line["df"].clone(), line["ss"].clone(), line["ms"].clone(), line["f"].clone(), line["p"].clone()]
    };
    let anova_columns = [
        (p("regSource"), "text"),
        (p("regDf"), "count"),
        (p("regSs"), "sig6"),
        (p("regMs"), "sig6"),
        (p("regF"), "fixed2"),
        (p("regP"), "p"),
    ];
    tables.push(table(
        p("regAnovaCaption"),
        &anova_columns,
        vec![line(p("regRegression"), &value["regression"]), line(p("regError"), &value["error"]), line(p("regTotal"), &value["total"])],
    ));
    // The sequential analysis of variance, when there is more than one power.
    let sequential = value["sequential"].as_array().cloned().unwrap_or_default();
    if degree > 1 {
        let names = ["regLinear", "regQuadratic", "regCubic"];
        tables.push(table(
            p("regSequentialCaption"),
            &[(p("regSource"), "text"), (p("regDf"), "count"), (p("regSeqSs"), "sig6"), (p("regF"), "fixed2"), (p("regP"), "p")],
            sequential
                .iter()
                .zip(names)
                .map(|(line, name)| vec![p(name), line["df"].clone(), line["ss"].clone(), line["f"].clone(), line["p"].clone()])
                .collect(),
        ));
    }
    // The predictions.
    let predictions = value["predictions"].as_array().cloned().unwrap_or_default();
    if !predictions.is_empty() {
        tables.push(table(
            m("regPredictCaption", &[("percent", percent.clone())]),
            &[
                (m("regName", &[("name", predictor.clone())]), "sig6"),
                (p("regFit"), "sig6"),
                (p("regSeFit"), "sig4"),
                (p("regCiLower"), "sig6"),
                (p("regCiUpper"), "sig6"),
                (p("regPiLower"), "sig6"),
                (p("regPiUpper"), "sig6"),
                (p("regNote"), "text"),
            ],
            predictions
                .iter()
                .map(|at| {
                    vec![
                        at["x"].clone(),
                        at["fit"].clone(),
                        at["seFit"].clone(),
                        at["ciLower"].clone(),
                        at["ciUpper"].clone(),
                        at["piLower"].clone(),
                        at["piUpper"].clone(),
                        if at["extrapolated"].as_bool() == Some(true) { p("regBeyond") } else { p("regEmpty") },
                    ]
                })
                .collect(),
        ));
    }
    // The unusual observations.
    let unusual = value["unusual"].as_array().cloned().unwrap_or_default();
    if !unusual.is_empty() {
        tables.push(table(
            p("regUnusualCaption"),
            &[
                (p("regObs"), "count"),
                (m("regName", &[("name", predictor.clone())]), "sig6"),
                (m("regName", &[("name", response.clone())]), "sig6"),
                (p("regFit"), "sig6"),
                (p("regResid"), "sig4"),
                (p("regStdResid"), "fixed2"),
                (p("regNote"), "text"),
            ],
            unusual
                .iter()
                .map(|u| {
                    let note = match (u["largeResidual"].as_bool() == Some(true), u["unusualX"].as_bool() == Some(true)) {
                        (true, true) => "regNoteBoth",
                        (true, false) => "regNoteR",
                        _ => "regNoteX",
                    };
                    vec![
                        u["row"].clone(),
                        u["x"].clone(),
                        u["y"].clone(),
                        u["fit"].clone(),
                        u["residual"].clone(),
                        u["standardized"].clone(),
                        p(note),
                    ]
                })
                .collect(),
        ));
    }
    // The readings.
    let mut readings = vec![equation(&response, &predictor, coefficients)];
    if let Some(p_value) = value["regression"]["p"].as_f64() {
        readings.push(m(
            if p_value < ALPHA { "regModelShown" } else { "regModelNone" },
            &[("p", num("p", &json!(p_value))), ("response", response.clone()), ("predictor", predictor.clone())],
        ));
    }
    if degree > 1
        && let Some(p_value) = sequential.last().and_then(|line| line["p"].as_f64())
    {
        readings.push(m(
            if p_value < ALPHA { "regTopShown" } else { "regTopNone" },
            &[("p", num("p", &json!(p_value))), ("term", p(if degree == 2 { "regQuadratic" } else { "regCubic" }))],
        ));
    }
    if let Some(r2) = value["rSquared"].as_f64() {
        readings.push(m("regRsqReading", &[("rsq", num("fixed2", &json!(100.0 * r2))), ("response", response.clone())]));
    }
    if !unusual.is_empty() {
        readings.push(m("regUnusualReading", &[("count", num("count", &json!(unusual.len())))]));
    }
    // The fitted line with its bands, and the data.
    let along = |key: &str| -> Vec<Value> { curve_points.iter().map(|point| point[key].clone()).collect() };
    let curve_xs = along("x");
    let mut series = vec![json!({ "name": p("regFitted"), "xs": curve_xs, "ys": along("fit") })];
    if meta["showCi"].as_bool() != Some(false) {
        series.push(json!({ "name": m("regCi", &[("percent", percent.clone())]), "xs": curve_xs, "ys": along("ciLower"), "dashed": true, "color": 1 }));
        series.push(json!({ "name": "", "xs": curve_xs, "ys": along("ciUpper"), "dashed": true, "color": 1 }));
    }
    if meta["showPi"].as_bool() != Some(false) {
        series.push(json!({ "name": m("regPi", &[("percent", percent.clone())]), "xs": curve_xs, "ys": along("piLower"), "dashed": true, "color": 2 }));
        series.push(json!({ "name": "", "xs": curve_xs, "ys": along("piUpper"), "dashed": true, "color": 2 }));
    }
    let marks: Vec<Value> = xs.iter().zip(ys).map(|(x, y)| json!([x, y])).collect();
    let mut curves = vec![json!({
        "title": m("regTitle", &[("response", response.clone()), ("predictor", predictor.clone())]),
        "xTitle": m("regName", &[("name", predictor.clone())]),
        "yTitle": m("regName", &[("name", response.clone())]),
        "series": series,
        "marks": marks,
        "fitY": true,
        "key": m("regKey", &[("percent", percent)]),
    })];
    // The four plots of the residuals.
    let mut histograms = Vec::new();
    if meta["residuals"].as_bool() != Some(false) {
        let (more, bars) = residual_plots(&value);
        curves.extend(more);
        histograms.extend(bars);
    }
    let (plain, details) = crate::views::plain::regression::fitted_line_story(&meta, &value);
    finish(json!({
        "kind": "test",
        "command": "stat.regression.fitted-line",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "curves": curves,
        "histograms": histograms,
        "readings": readings,
        "glossary": glossary(&[("regRsqTerm", "glossaryRegRsq"), ("regSTerm", "glossaryRegS"), ("regCiTerm", "glossaryRegCi"), ("regPiTerm", "glossaryRegPi"), ("regResidTerm", "glossaryRegResid")]),
    }))
}
