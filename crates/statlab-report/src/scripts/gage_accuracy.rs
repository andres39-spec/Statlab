//! Stat › Quality Tools › Gage Study › Gage linearity and bias, and Type 1 gage study: the
//! Show-code Python that computes each step for step as the Rust engine does (statlab-engine's
//! `gage_accuracy.rs`), the same data for the engine, and the readers that turn the engine's output
//! into "test" results: tables, readings, and a plot of the biases with the fitted line and its
//! band, or of the readings in order against the reference value and the tolerance's share.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::basic_tests::{glossary, m, num, p, table};
use super::control_python::RANGE_CONSTANTS;
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, values_of};

/// The settings of gage linearity and bias as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct LinearitySettings {
    pub reference: usize,
    pub column: usize,
    /// The process variation (6σ of the process), for %linearity and %bias.
    pub variation: Option<f64>,
    /// "range" (each reference's range over d₂*, the default) or "sd".
    pub method: String,
}

/// The settings of a type 1 gage study as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct Type1Settings {
    pub column: usize,
    pub reference: f64,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub tolerance: Option<f64>,
    pub percent: f64,
    pub multiplier: f64,
    pub resolution: Option<f64>,
}

const HELPERS: &str = r#"

def remainder(data, m):
    """(sum(data) - n*m)/n, the sum taken exactly: what rounding m leaves of the mean."""
    return math.fsum([*data, *[-m] * len(data)]) / len(data)


def centred(data):
    """The mean (rounded, then corrected once) and the sum of squares about it."""
    rough = math.fsum(data) / len(data)
    mean = rough + remainder(data, rough)
    d = [v - mean for v in data]
    s = math.fsum(d)
    return mean, max(math.fsum(e * e for e in d) - s * s / len(data), 0.0)


def unit_shift(values):
    """Values past 2^128 or below 2^-128 are worked in units of a power of two (exact)."""
    largest = max((abs(v) for v in values), default=0.0)
    return 0 if largest == 0 or 2.0**-128 <= largest <= 2.0**128 else -math.floor(math.log2(largest))


def two_sided(t, df):
    """P(|T| > |t|) on df degrees of freedom."""
    return min(2 * stats.t.sf(abs(t), df), 1.0)


def finite(v):
    return v if math.isfinite(v) else None


def difference(a, b):
    """a - b worked in decimal from the values as written, then rounded once: 24.981 - 24.98 is
    0.001, as on paper, where the doubles' own difference is 0.0010000000000012."""
    return float(Fraction(repr(a)) - Fraction(repr(b)))
"#;

/// The range method's constants, for gage linearity and bias.
const RANGE_HELPERS: &str = r#"

def d2_star(g, m):
    """Duncan's d2*: the mean of the average of g ranges of m values, over the standard deviation,
    by Patnaik's approximation sqrt(d2^2 + d3^2/g); d2 itself past 20 ranges."""
    d2, d3 = range_constants(m)
    return d2 if g > 20 else math.sqrt(d2 * d2 + d3 * d3 / g)


def ln_chi_mean_squared(nu):
    """ln of (E[chi_nu]/sqrt(nu))^2; from nu = 20 on by its series in a = nu/2, where the log-gammas cancel."""
    a = nu / 2
    if a < 10:
        return 2 * (math.lgamma(a + 0.5) - math.lgamma(a)) - math.log(a)
    w = 1 / (a * a)
    return 2 * (-1 / 8 + w * (1 / 192 + w * (-1 / 640 + w * (17 / 14336 + w * (-31 / 18432 + w * (691 / 180224)))))) / a


def patnaik(g, m):
    """Patnaik's degrees of freedom for the average of g ranges of m values: the nu with
    (E[chi_nu]/sqrt(nu))^2 = d2^2/(d2^2 + d3^2/g)."""
    d2, d3 = range_constants(m)
    c = d3 * d3 / (g * d2 * d2)
    target = -math.log1p(c)
    return optimize.brentq(lambda nu: ln_chi_mean_squared(nu) - target, 1e-3, 10 / c + 10, xtol=1e-300, rtol=4 * np.finfo(float).eps, maxiter=300)
"#;

const LINEARITY: &str = r#"
if method not in ("range", "sd"):
    raise ValueError('The method must be "range" or "sd".')
n = len(readings)
if len(set(references)) < 2 or n < 3:
    raise ValueError("A gage linearity study needs at least 2 reference values and 3 readings.")
biases = [difference(r, x) for r, x in zip(readings, references)]
if not all(math.isfinite(b) for b in biases):
    raise ValueError("A reading less its reference value is past the largest number.")

sx, sy = unit_shift(references), unit_shift(biases)
x = [math.ldexp(v, sx) for v in references]
y = [math.ldexp(v, sy) for v in biases]

# The biases regressed on the reference values by least squares.
xbar, sxx = centred(x)
ybar, syy = centred(y)
dx = [v - xbar for v in x]
dy = [v - ybar for v in y]
b = (math.fsum(p * q for p, q in zip(dx, dy)) - math.fsum(dx) * math.fsum(dy) / n) / sxx
a = ybar - b * xbar
e = [q - b * p for p, q in zip(dx, dy)]
total = math.fsum(e)
sse = max(math.fsum(v * v for v in e) - total * total / n, 0.0)
if sse <= (8 * sys.float_info.epsilon) ** 2 * syy:
    sse = 0.0  # biases on a line, to the doubles' rounding
df = n - 2
s = math.sqrt(sse / df)
se_b = s / math.sqrt(sxx)
se_a = s * math.sqrt(1 / n + xbar * xbar / sxx)


def test(estimate, se):
    if se > 0:
        t = estimate / se
        return t, two_sided(t, df)
    return None, None


t_a, p_a = test(a, se_a)
t_b, p_b = test(b, se_b)
if not math.isfinite(math.ldexp(b, sx - sy)):
    t_b, p_b = None, None  # no slope in the data's units, so no test of it

# Each reference value's average bias, tested by its own readings: by its range over d2*(1, m) with
# Patnaik's degrees of freedom (method "range"), or by its standard deviation on m - 1 ("sd").
levels, pooled_ss, pooled_df, ranges = [], [], 0, []
for reference in sorted(set(x)):
    group = [q for p, q in zip(x, y) if p == reference]
    k = len(group)
    mean, ss = centred(group)
    level = {"reference": reference, "n": k, "bias": mean, "sd": None, "df": None, "t": None, "p": None, "percentBias": None}
    if k >= 2:
        pooled_ss.append(ss)
        pooled_df += k - 1
        ranges.append(max(group) - min(group))
        if method == "range":
            sd, nu = ranges[-1] / d2_star(1, k), patnaik(1, k)
        else:
            sd, nu = math.sqrt(ss / (k - 1)), k - 1
        level["sd"], level["df"] = sd, nu
        if sd > 0:
            level["t"] = mean / (sd / math.sqrt(k))
            level["p"] = two_sided(level["t"], nu)
    levels.append(level)

# The average bias: R-bar over d2*(g, m) when every reference was read the same m >= 2 times,
# else the pooled standard deviation.
counts = {level["n"] for level in levels}
average = {"bias": ybar, "method": "sd", "sd": None, "df": pooled_df, "t": None, "p": None, "percentBias": None}
estimate = None
if method == "range" and len(counts) == 1 and min(counts) >= 2:
    m = min(counts)
    average["method"] = "range"
    estimate = (math.fsum(ranges) / len(ranges) / d2_star(len(ranges), m), patnaik(len(ranges), m))
elif pooled_df > 0:
    estimate = (math.sqrt(math.fsum(pooled_ss) / pooled_df), pooled_df)
if estimate is not None:
    sr, nu = estimate
    average["sd"], average["df"] = sr, nu
    if sr > 0:
        average["t"] = ybar / (sr / math.sqrt(n))
        average["p"] = two_sided(average["t"], nu)

# The 95% confidence band of the line, at 21 points across the reference values.
q = stats.t.ppf(0.975, df)
lo, hi = min(x), max(x)
band = []
for k in range(21):
    step = (hi - lo) * k / 20
    d = (lo - xbar) + step
    fitted = ybar + b * d
    half = q * s * math.sqrt(1 / n + d * d / sxx)
    band.append({"reference": lo + step, "fit": fitted, "lower": fitted - half, "upper": fitted + half})


# Back to the data's units.
def ys(v):
    return None if v is None else math.ldexp(v, -sy)


def xs(v):
    return math.ldexp(v, -sx)


slope = math.ldexp(b, sx - sy)
result = {
    "n": n,
    "method": method,
    "fit": {
        "intercept": ys(a), "slope": slope, "seIntercept": ys(se_a), "seSlope": math.ldexp(se_b, sx - sy),
        "tIntercept": t_a, "tSlope": t_b, "pIntercept": p_a, "pSlope": p_b,
        "s": ys(s), "rSquared": 1 - sse / syy if syy > 0 else None, "df": df,
    },
    "levels": [{**level, "reference": xs(level["reference"]), "bias": ys(level["bias"]), "sd": ys(level["sd"])} for level in levels],
    "average": {**average, "bias": ys(average["bias"]), "sd": ys(average["sd"])},
    "band": [{"reference": xs(pt["reference"]), "fit": ys(pt["fit"]), "lower": ys(pt["lower"]), "upper": ys(pt["upper"])} for pt in band],
    "linearity": None,
    "percentLinearity": None,
}
if variation is not None:
    result["linearity"] = finite(abs(slope) * variation)
    result["percentLinearity"] = finite(100 * abs(slope))
    for level in result["levels"]:
        level["percentBias"] = finite(100 * abs(level["bias"]) / variation)
    result["average"]["percentBias"] = finite(100 * abs(result["average"]["bias"]) / variation)

fit = result["fit"]
print(f"Bias = {fit['intercept']:.6g} + {fit['slope']:.6g} * reference, S = {fit['s']:.6g}")
if fit["pSlope"] is not None:
    print(f"Slope: t = {fit['tSlope']:.4g}, p = {fit['pSlope']:.4g}")
print(f"Average bias: {result['average']['bias']:.6g}")
"#;

const TYPE1: &str = r#"
n = len(values)
if n < 2:
    raise ValueError("A type 1 gage study needs at least 2 measurements.")
deviations = [difference(v, reference) for v in values]
if not all(math.isfinite(d) for d in deviations):
    raise ValueError("A measurement less the reference value is past the largest number.")
shift = unit_shift(deviations)
mean, ss = centred([math.ldexp(d, shift) for d in deviations])
bias = math.ldexp(mean, -shift)
sd = math.ldexp(math.sqrt(ss / (n - 1)), -shift)
share = percent / 100 * tolerance  # K% of the tolerance
value_shift = unit_shift(values)
own_mean = math.ldexp(centred([math.ldexp(v, value_shift) for v in values])[0], -value_shift)

result = {
    "n": n, "mean": own_mean, "sd": sd, "bias": bias, "df": n - 1,
    "t": None, "p": None, "cg": None, "cgk": None,
    "percentRepeatability": None, "percentRepeatabilityBias": None,
    "lower": reference - share / 2, "upper": reference + share / 2,
    "min": min(values), "max": max(values),
    "percentResolution": None if resolution is None else finite(100 * resolution / tolerance),
}
if sd > 0:
    t = finite(bias / (sd / math.sqrt(n)))
    result["t"] = t
    result["p"] = None if t is None else two_sided(t, n - 1)
    cg = finite(share / (multiplier * sd))
    cgk = finite((share / 2 - abs(bias)) / (multiplier / 2 * sd))
    result["cg"], result["cgk"] = cg, cgk
    result["percentRepeatability"] = None if cg is None else finite(percent / cg)
    result["percentRepeatabilityBias"] = finite(percent / cgk) if cgk is not None and cgk > 0 else None

print(f"Bias = {bias:.6g}, s = {sd:.6g}")
if result["cg"] is not None:
    print(f"Cg = {result['cg']:.4g}, Cgk = {result['cgk']:.4g}")
"#;

fn py_number(value: Option<f64>) -> String {
    value.filter(|v| v.is_finite()).map_or_else(|| "None".to_owned(), js::number_to_string)
}

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

fn header(title: &str) -> String {
    format!(
        "# {title}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\nimport sys\nfrom fractions import Fraction\n\nimport numpy as np\nfrom scipy import optimize, stats\n"
    )
}

/// The rows where both the reference value and the reading are numbers.
fn pairs(worksheet: &Worksheet, settings: &LinearitySettings) -> (Vec<f64>, Vec<f64>, Vec<CellValue>) {
    let (references, readings) = (values_of(worksheet, settings.reference), values_of(worksheet, settings.column));
    let (mut xs, mut ys, mut cells) = (Vec::new(), Vec::new(), Vec::new());
    for (x, y) in references.iter().zip(readings) {
        if let (Some(xv), Some(yv)) = (finite(x), finite(y)) {
            xs.push(xv);
            ys.push(yv);
            cells.push(x.clone());
            cells.push(y.clone());
        }
    }
    (xs, ys, cells)
}

/// The run of a gage linearity and bias study: its Python, its meta and the engine's input.
pub fn linearity_script(worksheet: &Worksheet, settings: &LinearitySettings) -> Built {
    let (references, readings, cells) = pairs(worksheet, settings);
    let mut code = header("Gage linearity and bias");
    code.push_str(&format!(
        "\n# Each row's reference value and reading (rows where both are numbers).\nreferences = {}\nreadings = {}\n# The process variation (6 standard deviations of the process), or None.\nvariation = {}\n# The repeatability behind the bias tests: \"range\" (each range over d2*) or \"sd\".\nmethod = {:?}\n",
        py_list(&references),
        py_list(&readings),
        py_number(settings.variation),
        settings.method
    ));
    code.push_str(HELPERS);
    code.push('\n');
    code.push_str(RANGE_CONSTANTS);
    code.push('\n');
    code.push_str(RANGE_HELPERS);
    code.push_str(LINEARITY);
    let points: Vec<Value> = references.iter().zip(&readings).map(|(x, y)| json!([x, y - x])).collect();
    let meta = json!({
        "reference": variable_name(worksheet, settings.reference),
        "measurement": variable_name(worksheet, settings.column),
        "variation": settings.variation,
        "points": points,
        "decimals": data_decimals(cells.iter()),
    });
    let input = json!({ "references": references, "readings": readings, "variation": settings.variation, "method": settings.method });
    Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input }
}

/// A finite value's shortest digits and their power of ten: x = digits × 10^exponent.
fn written(x: f64) -> (i128, i32) {
    if x == 0.0 {
        return (0, 0);
    }
    let text = format!("{x:e}");
    let (mantissa, power) = text.split_once('e').unwrap_or((&text, "0"));
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits: i128 = format!("{whole}{fraction}").parse().unwrap_or(0);
    (digits, power.parse::<i32>().unwrap_or(0) - fraction.len() as i32)
}

/// a − b worked in decimal from the values as they are written, then rounded once (as the
/// engine's `gage_accuracy::decimal_difference`), so 25.05 − 24.95 is 0.1 rather than the doubles'
/// 0.0999999999999979.
fn decimal_difference(a: f64, b: f64) -> f64 {
    let ((da, ea), (db, eb)) = (written(a), written(b));
    let base = ea.min(eb);
    let (ga, gb) = ((ea - base) as u32, (eb - base) as u32);
    if ga > 20 || gb > 20 {
        return a - b;
    }
    format!("{}e{base}", da * 10i128.pow(ga) - db * 10i128.pow(gb)).parse().unwrap_or(a - b)
}

/// The tolerance a type 1 study's settings give: the tolerance itself, or the limits' width.
pub fn type1_tolerance(settings: &Type1Settings) -> Option<f64> {
    settings.tolerance.or_else(|| Some(decimal_difference(settings.upper?, settings.lower?)))
}

/// The run of a type 1 gage study: its Python, its meta and the engine's input.
pub fn type1_script(worksheet: &Worksheet, settings: &Type1Settings) -> Result<Built, String> {
    let tolerance = type1_tolerance(settings).ok_or("A type 1 gage study needs a tolerance or both specification limits.")?;
    let cells: Vec<CellValue> = values_of(worksheet, settings.column).iter().filter(|cell| finite(cell).is_some()).cloned().collect();
    let values: Vec<f64> = cells.iter().filter_map(finite).collect();
    let mut code = header("Type 1 gage study");
    code.push_str(&format!(
        "\n# The readings of the reference part, in the order taken.\nvalues = {}\nreference = {}  # the part's reference value\ntolerance = {}\npercent = {}  # K: the share of the tolerance, in percent\nmultiplier = {}  # L: standard deviations of the gage's spread\nresolution = {}  # the gage's smallest step, or None\n",
        py_list(&values),
        js::number_to_string(settings.reference),
        js::number_to_string(tolerance),
        js::number_to_string(settings.percent),
        js::number_to_string(settings.multiplier),
        py_number(settings.resolution)
    ));
    code.push_str(HELPERS);
    code.push_str(TYPE1);
    let meta = json!({
        "measurement": variable_name(worksheet, settings.column),
        "values": values,
        "reference": settings.reference,
        "tolerance": tolerance,
        "lower": settings.lower,
        "upper": settings.upper,
        "percent": settings.percent,
        "multiplier": settings.multiplier,
        "resolution": settings.resolution,
        "decimals": data_decimals(cells.iter()),
    });
    let input = json!({
        "values": values,
        "reference": settings.reference,
        "tolerance": tolerance,
        "percent": settings.percent,
        "multiplier": settings.multiplier,
        "resolution": settings.resolution,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

fn finish(result: Value) -> Option<statlab_data::json::Js> {
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

fn below(value: &Value, alpha: f64) -> Option<bool> {
    value.as_f64().map(|p_value| p_value < alpha)
}

/// A gage linearity and bias result, from the engine's output and the builder's meta.
pub fn read_linearity(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    use crate::views::plain::gage_accuracy::ALPHA;
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let levels = value["levels"].as_array()?;
    let band = value["band"].as_array()?;
    let fit = &value["fit"];
    let average = &value["average"];
    if levels.is_empty() || band.is_empty() || !fit.is_object() || !average.is_object() {
        return None;
    }
    let measurement = json!(meta["measurement"].as_str().unwrap_or_default());
    let reference_name = json!(meta["reference"].as_str().unwrap_or_default());
    let with_variation = meta["variation"].as_f64().is_some();
    let mut tables = Vec::new();
    // The regression of the biases on the reference values.
    tables.push(table(
        p("gageLinFitCaption"),
        &[
            (p("gageLinPredictor"), "text"),
            (p("gageLinCoef"), "sig4"),
            (p("gageLinSeCoef"), "sig4"),
            (p("gageLinT"), "fixed2"),
            (p("gageLinP"), "p"),
        ],
        vec![
            vec![
                p("gageLinConstant"),
                fit["intercept"].clone(),
                fit["seIntercept"].clone(),
                fit["tIntercept"].clone(),
                fit["pIntercept"].clone(),
            ],
            vec![p("gageLinSlope"), fit["slope"].clone(), fit["seSlope"].clone(), fit["tSlope"].clone(), fit["pSlope"].clone()],
        ],
    ));
    let r_squared = fit["rSquared"].as_f64().map_or(Value::Null, |r2| json!(100.0 * r2));
    let mut columns = vec![(p("gageLinS"), "sig4"), (p("gageLinRSq"), "fixed1")];
    let mut row = vec![fit["s"].clone(), r_squared];
    if with_variation {
        columns.extend([(p("gageLinLinearity"), "sig4"), (p("gageLinPercentLinearity"), "fixed2")]);
        row.extend([value["linearity"].clone(), value["percentLinearity"].clone()]);
    }
    tables.push(table(p("gageLinSummary"), &columns, vec![row]));
    // The bias at each reference value, and on average.
    let mut columns = vec![
        (m("anomName", &[("name", reference_name.clone())]), "text"),
        (p("gageLinN"), "count"),
        (p("gageLinBias"), "sig4"),
        (p("gageLinSd"), "sig4"),
        (p("gageLinT"), "fixed2"),
        (p("gageLinP"), "p"),
    ];
    if with_variation {
        columns.push((p("gageLinPercentBias"), "fixed2"));
    }
    let bias_row = |name: Value, level: &Value, n: Value| {
        let mut row = vec![name, n, level["bias"].clone(), level["sd"].clone(), level["t"].clone(), level["p"].clone()];
        if with_variation {
            row.push(level["percentBias"].clone());
        }
        row
    };
    let mut rows: Vec<Vec<Value>> = levels
        .iter()
        .map(|level| bias_row(m("gageLinAt", &[("value", num("sig6", &level["reference"]))]), level, level["n"].clone()))
        .collect();
    rows.push(bias_row(p("gageLinAverage"), average, value["n"].clone()));
    tables.push(table(p("gageLinBiasCaption"), &columns, rows));
    // The readings.
    let mut readings = Vec::new();
    if let Some(shown) = below(&fit["pSlope"], ALPHA) {
        readings.push(m(if shown { "gageLinSlopeShown" } else { "gageLinSlopeNone" }, &[("p", num("p", &fit["pSlope"]))]));
    }
    let bias = num("sig4", &average["bias"]);
    readings.push(match below(&average["p"], ALPHA) {
        Some(shown) => m(if shown { "gageLinBiasShown" } else { "gageLinBiasNone" }, &[("bias", bias), ("p", num("p", &average["p"]))]),
        None => m("gageLinBiasUntested", &[("bias", bias)]),
    });
    // The plot: each reading's bias, the fitted line with its band, and each reference's average.
    let along = |key: &str| -> Vec<Value> { band.iter().map(|point| point[key].clone()).collect() };
    let series = vec![
        json!({ "name": p("gageLinFit"), "xs": along("reference"), "ys": along("fit") }),
        json!({ "name": p("gageLinBand"), "xs": along("reference"), "ys": along("lower"), "dashed": true, "color": 0 }),
        json!({ "name": "", "xs": along("reference"), "ys": along("upper"), "dashed": true, "color": 0 }),
        json!({
            "name": p("gageLinAverages"),
            "xs": levels.iter().map(|level| level["reference"].clone()).collect::<Vec<_>>(),
            "ys": levels.iter().map(|level| level["bias"].clone()).collect::<Vec<_>>(),
            "color": 1,
        }),
    ];
    let marks = meta["points"].clone();
    let curve = json!({
        "title": m("gageLinTitle", &[("name", measurement)]),
        "xTitle": m("anomName", &[("name", reference_name)]),
        "yTitle": p("gageLinYTitle"),
        "series": series,
        "marks": marks,
        "fitY": true,
        "reference": 0,
        "referenceName": p("gageLinNoBias"),
        "key": p("gageLinKey"),
    });
    let (plain, details) = crate::views::plain::gage_accuracy::linearity_story(&meta, &value);
    finish(json!({
        "kind": "test",
        "command": "stat.quality.gage.linearity-bias",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "curves": [curve],
        "readings": readings,
        "glossary": glossary(&[("gageLinBiasTerm", "glossaryGageLinBias"), ("gageLinLinearityTerm", "glossaryGageLinLinearity")]),
    }))
}

/// A type 1 gage study result, from the engine's output and the builder's meta.
pub fn read_type1(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    use crate::views::plain::gage_accuracy::{ALPHA, LEAST_CG, MOST_RESOLUTION};
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let values = meta["values"].as_array()?;
    let (reference, multiplier, percent) = (meta["reference"].as_f64()?, meta["multiplier"].as_f64()?, meta["percent"].as_f64()?);
    if values.is_empty() || !value["sd"].is_number() {
        return None;
    }
    let measurement = json!(meta["measurement"].as_str().unwrap_or_default());
    let spread = value["sd"].as_f64().map_or(Value::Null, |sd| json!(multiplier * sd));
    let mut tables = vec![
        table(
            p("gageT1Caption"),
            &[
                (p("gageT1Reference"), "sig8"),
                (p("gageT1Mean"), "sig8"),
                (p("gageT1Sd"), "sig4"),
                (m("gageT1Spread", &[("multiplier", num("number", &json!(multiplier)))]), "sig4"),
                (p("gageT1Tolerance"), "sig6"),
            ],
            vec![vec![json!(reference), value["mean"].clone(), value["sd"].clone(), spread, meta["tolerance"].clone()]],
        ),
        table(
            p("gageT1BiasCaption"),
            &[(p("gageT1Bias"), "sig4"), (p("gageT1T"), "fixed2"), (p("gageT1Df"), "count"), (p("gageT1P"), "p")],
            vec![vec![value["bias"].clone(), value["t"].clone(), value["df"].clone(), value["p"].clone()]],
        ),
    ];
    let mut columns =
        vec![(p("gageT1Cg"), "fixed2"), (p("gageT1Cgk"), "fixed2"), (p("gageT1VarRep"), "fixed1"), (p("gageT1VarRepBias"), "fixed1")];
    let mut row =
        vec![value["cg"].clone(), value["cgk"].clone(), value["percentRepeatability"].clone(), value["percentRepeatabilityBias"].clone()];
    if meta["resolution"].is_number() {
        columns.push((p("gageT1Resolution"), "fixed2"));
        row.push(value["percentResolution"].clone());
    }
    tables.push(table(p("gageT1CapabilityCaption"), &columns, vec![row]));
    // The readings.
    let mut readings = Vec::new();
    match (value["cg"].as_f64(), value["cgk"].as_f64()) {
        (Some(cg), Some(cgk)) => {
            let values = [("cg", num("fixed2", &json!(cg))), ("cgk", num("fixed2", &json!(cgk)))];
            readings.push(m(
                match (cg >= LEAST_CG, cgk >= LEAST_CG) {
                    (true, true) => "gageT1BothPass",
                    (true, false) => "gageT1BiasFails",
                    _ => "gageT1Fails",
                },
                &values,
            ));
        }
        _ => readings.push(p("gageT1NoScatter")),
    }
    if let Some(shown) = below(&value["p"], ALPHA) {
        readings.push(m(
            if shown { "gageT1BiasShown" } else { "gageT1BiasNone" },
            &[("bias", num("sig4", &value["bias"])), ("p", num("p", &value["p"]))],
        ));
    }
    if value["percentResolution"].as_f64().is_some_and(|share| share > MOST_RESOLUTION) {
        readings.push(m("gageT1Coarse", &[("resolution", num("fixed2", &value["percentResolution"]))]));
    }
    // The plot: the readings in order, the reference value and the band of K% of the tolerance.
    let order: Vec<Value> = (1..=values.len()).map(|k| json!(k)).collect();
    let marks: Vec<Value> = values.iter().enumerate().map(|(k, v)| json!([k + 1, v])).collect();
    let ends = vec![json!(1), json!(values.len().max(2))];
    let half = num("number", &json!(percent / 2.0));
    let series = vec![
        json!({ "name": p("gageT1Readings"), "xs": order, "ys": values }),
        json!({ "name": m("gageT1Limits", &[("percent", half.clone())]), "xs": ends, "ys": [value["lower"], value["lower"]], "dashed": true, "color": 1 }),
        json!({ "name": "", "xs": ends, "ys": [value["upper"], value["upper"]], "dashed": true, "color": 1 }),
    ];
    let curve = json!({
        "title": m("gageT1Title", &[("name", measurement.clone())]),
        "xTitle": p("gageT1XTitle"),
        "yTitle": m("anomName", &[("name", measurement)]),
        "series": series,
        "marks": marks,
        "fitY": true,
        "reference": reference,
        "referenceName": p("gageT1RefName"),
        "key": m("gageT1Key", &[("percent", half)]),
    });
    let (plain, details) = crate::views::plain::gage_accuracy::type1_story(&meta, &value);
    finish(json!({
        "kind": "test",
        "command": "stat.quality.gage.type-1",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "curves": [curve],
        "readings": readings,
        "glossary": glossary(&[("gageLinBiasTerm", "glossaryGageLinBias"), ("gageT1CgTerm", "glossaryGageT1Cg"), ("gageT1CgkTerm", "glossaryGageT1Cgk")]),
    }))
}
