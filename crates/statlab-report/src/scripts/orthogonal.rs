//! Stat › Regression › Orthogonal regression (P11): the readings of two instruments, one or more
//! columns each, as the engine takes them (statlab-engine's `orthogonal.rs`); the Show-code Python
//! that works the same line out in decimal at 50 digits, with SciPy's normal and Student's t; and
//! the reader that turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, values_of};
use crate::views::plain::orthogonal::orthogonal_story;

/// The most columns of repeated readings an instrument may have.
pub const MOST_REPEATS: usize = 10;

/// The settings of an orthogonal regression as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct OrthogonalSettings {
    /// Y's readings and X's, a column for each repeat of the same parts.
    pub response: Vec<usize>,
    pub predictor: Vec<usize>,
    /// The variance of one reading's error in Y over X's; `None` to estimate it from the repeats.
    pub ratio: Option<f64>,
    /// Both measure the same thing in the same units, so the line is held against equal readings.
    pub compare: bool,
    /// Values of X to read the line at.
    pub at: Vec<f64>,
    /// The confidence level, a fraction.
    pub level: f64,
    pub least_squares: bool,
    pub residuals: bool,
}

const SCRIPT: &str = r#"
getcontext().prec = 50
x, y = ([[Decimal(repr(v)) for v in column] for column in columns] for columns in (x, y))
n, k_x, k_y = len(x[0]), len(x), len(y)
if n < 3:
    raise ValueError("An orthogonal regression needs at least 3 rows with a value in every column.")
largest = [max(abs(v) for column in columns for v in column) for columns in (x, y)]
if max(largest) > Decimal("1e150") or any(0 < v < Decimal("1e-150") for v in largest):
    raise ValueError("The values are too large or too small to fit a line to: record them in other units.")


def averages(columns):
    """Each part's average, and the pooled variance of its readings with its degrees of freedom."""
    k = len(columns)
    means = [sum(own) / k for own in zip(*columns)]
    within = sum((v - mean) ** 2 for own, mean in zip(zip(*columns), means) for v in own)
    return means, within / (n * (k - 1)) if k > 1 else None, n * (k - 1)


(x, of_x, df_x), (y, of_y, df_y) = averages(x), averages(y)
mean_x, mean_y = sum(x) / n, sum(y) / n
u, v = [a - mean_x for a in x], [b - mean_y for b in y]
xx, yy, xy = sum(a * a for a in u), sum(b * b for b in v), sum(a * b for a, b in zip(u, v))
if any(s <= Decimal("1e-40") * n * top**2 for s, top in zip((xx, yy), largest)):
    raise ValueError("X or Y is the same in every row: a line needs parts of different sizes.")

# The ratio of the errors' variances, Y's over X's: of one reading, and of the averages.
if ratio is None:
    if not of_x or not of_y:
        raise ValueError("The ratio needs repeated readings by both instruments that differ.")
    ratio = of_y / of_x
else:
    ratio = Decimal(repr(ratio))
    if not Decimal("1e-300") <= ratio <= Decimal("1e300"):
        raise ValueError("The error variance ratio must be a positive number.")
delta = ratio * k_x / k_y


def slope_of(xx, yy, xy):
    """Deming's slope, in the form that does not cancel; None for points that lean no way."""
    tilt = yy - delta * xx
    if tilt >= 0 and xy**2 <= Decimal("1e-28") * xx * yy:
        return None
    root = (tilt**2 + 4 * delta * xy**2).sqrt()
    return (tilt + root) / (2 * xy) if tilt > 0 else 2 * delta * xy / (root - tilt)


tilt = yy - delta * xx
root = (tilt**2 + 4 * delta * xy**2).sqrt()
slope = slope_of(xx, yy, xy)
if slope is None:
    raise ValueError("X and Y do not move together in these rows, so no line can be told from another.")
constant = mean_y - slope * mean_x

# The errors' variance about the line and the true values', and the standard errors (Fuller, 1987).
apart = xx * yy - xy**2
far = sum((n * mean**2 / s).sqrt() for mean, s in ((mean_x, xx), (mean_y, yy)))
exact = apart <= Decimal("1e-29") * (1 + far) * xx * yy
error = Decimal(0) if exact else 2 * apart / (yy + delta * xx + root) / (n - 1)
true = (2 * xy**2 / (root + tilt) if tilt > 0 else (root - tilt) / (2 * delta)) / (n - 1)
about = (n - 1) * (delta + slope**2) * error / (n - 2)
slope_variance = max((true * about + error * about - slope**2 * error**2) / ((n - 1) * true**2), Decimal(0))
t = Decimal(stats.t.ppf((1 + confidence) / 2, n - 2))


def two_sided(value, se):
    return None if se == 0 else 2 * stats.t.sf(float(abs(value) / se), n - 2)


def estimate(value, variance, alike):
    se = variance.sqrt()
    return {
        "estimate": value, "se": se, "z": value / se if se else None, "p": two_sided(value, se),
        "lower": value - t * se, "upper": value + t * se,
        "alike": alike, "alikeZ": (value - alike) / se if se else None, "alikeP": two_sided(value - alike, se),
    }


# The jackknife: the line refitted without each part in turn.
without = []
if n > 3 and not exact:
    for a, b in zip(u, v):
        share = Decimal(n) / (n - 1)
        rest = xx - share * a * a, yy - share * b * b, xy - share * a * b
        alike = rest[0] <= Decimal("1e-20") * xx or rest[1] <= Decimal("1e-20") * yy  # but for this part
        own = None if alike else slope_of(*rest)
        if own is None:
            without = []
            break
        without.append((mean_y - b / (n - 1) - own * (mean_x - a / (n - 1)), own))


def jackknife(whole, k):
    if not without:
        return None
    own = [line[k] - whole for line in without]
    mean = sum(own) / n
    se = (sum((d - mean) ** 2 for d in own) * (n - 1) / n).sqrt()
    return {"corrected": whole - (n - 1) * mean, "se": se, "lower": whole - t * se, "upper": whole + t * se}


def read(value):
    """The line at a value of X, and how far it is from Y = X there."""
    fit = mean_y + slope * (value - mean_x)
    se = (about / n + (value - mean_x) ** 2 * slope_variance).sqrt()
    low, high = fit - t * se, fit + t * se
    return {
        "x": value, "fit": fit, "se": se, "lower": low, "upper": high,
        "gap": fit - value, "gapLower": low - value, "gapUpper": high - value, "gapP": two_sided(fit - value, se),
        "extrapolated": value < min(x) or value > max(x),
    }


line = [read(min(x) + (max(x) - min(x)) * k / 40) for k in range(41)]
at = [read(value) for value in [min(x), mean_x, max(x)] + [Decimal(repr(value)) for value in at]]

# Each part's distance from the line, and its true sizes as the line has them.
scatter = ((delta + slope**2) * error).sqrt()
residuals = [b - slope * a for a, b in zip(u, v)]
moved = [a + slope * r / (slope**2 + delta) for a, r in zip(u, residuals)]
standardized = [None if exact else r / scatter for r in residuals]


def plain(value):
    """The result as Python's own numbers and lists."""
    if isinstance(value, dict):
        return {key: plain(own) for key, own in value.items()}
    if isinstance(value, (list, tuple)):
        return [plain(own) for own in value]
    return value if value is None or isinstance(value, (bool, int, str)) else float(value)


result = plain({
    "n": n, "x": x, "y": y, "ratio": ratio, "ratioOfAverages": delta, "estimated": ESTIMATED,
    "repeatX": None if of_x is None else {"readings": k_x, "sd": of_x.sqrt(), "df": df_x},
    "repeatY": None if of_y is None else {"readings": k_y, "sd": of_y.sqrt(), "df": df_y},
    "constant": estimate(constant, about / n + mean_x**2 * slope_variance, 0),
    "slope": estimate(slope, slope_variance, 1),
    "critical": t, "jackknifeConstant": jackknife(constant, 0), "jackknifeSlope": jackknife(slope, 1),
    "jackknifeDf": n - 2, "jackknifeCritical": t if without else None,
    "errorVarianceX": error, "errorVarianceY": delta * error, "trueVarianceX": true, "meanX": mean_x, "meanY": mean_y,
    "correlation": xy / (xx * yy).sqrt(), "leastSquaresConstant": mean_y - xy / xx * mean_x, "leastSquaresSlope": xy / xx,
    "at": at, "line": line, "fittedX": [mean_x + a for a in moved], "fits": [mean_y + slope * a for a in moved],
    "residuals": [Decimal(0) if exact else r for r in residuals], "standardized": standardized, "rows": rows,
    "unusual": [{"row": rows[i], "x": x[i], "y": y[i], "fit": mean_y + slope * moved[i], "residual": residuals[i], "standardized": r}
                for i, r in enumerate(standardized) if r is not None and abs(r) > 2],
})

for name, own in (("Constant", result["constant"]), ("Slope", result["slope"])):
    print(f"{name} {own['estimate']:.6g}  SE {own['se']:.4g}  {100 * confidence:g}% interval {own['lower']:.6g} to {own['upper']:.6g}")
"#;

fn py_columns(columns: &[Vec<f64>]) -> String {
    let list = |column: &Vec<f64>| format!("[{}]", column.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "));
    format!("[{}]", columns.iter().map(list).collect::<Vec<_>>().join(", "))
}

/// What an instrument is called: its column's name, or what the names of its repeats share
/// ("Caliper" for "Caliper 1" and "Caliper 2").
fn instrument(worksheet: &Worksheet, columns: &[usize]) -> String {
    let names: Vec<String> = columns.iter().map(|&column| variable_name(worksheet, column)).collect();
    let first: Vec<char> = names[0].chars().collect();
    if names.len() == 1 {
        return names[0].clone();
    }
    let shared =
        names[1..].iter().fold(first.len(), |most, name| first[..most].iter().zip(name.chars()).take_while(|(a, b)| **a == *b).count());
    let text: String = first[..shared].iter().collect();
    let text = text.trim_end_matches(|c: char| c.is_whitespace() || c.is_ascii_digit() || "([#-_.,".contains(c)).to_owned();
    if text.chars().count() >= 2 { text } else { names.join(", ") }
}

/// The run of an orthogonal regression: its Python, its meta and the engine's input.
pub fn orthogonal_script(worksheet: &Worksheet, settings: &OrthogonalSettings) -> Result<Built, String> {
    let (ys, xs) = (&settings.response, &settings.predictor);
    if [ys, xs].iter().any(|own| own.is_empty() || own.len() > MOST_REPEATS) {
        return Err(format!("Choose from 1 to {MOST_REPEATS} columns for each instrument."));
    }
    let mut used: Vec<usize> = ys.iter().chain(xs).copied().collect();
    used.sort_unstable();
    used.dedup();
    if used.len() < ys.len() + xs.len() {
        return Err("A column cannot hold the readings of both instruments.".to_owned());
    }
    match settings.ratio {
        Some(ratio) if ratio <= 0.0 => return Err("The error variance ratio must be above 0.".to_owned()),
        None if ys.len() < 2 || xs.len() < 2 => {
            return Err("To estimate the error variance ratio, each instrument needs at least two columns of repeated readings; else give the ratio.".to_owned());
        }
        _ => {}
    }
    let columns: Vec<&[CellValue]> = ys.iter().chain(xs).map(|&column| values_of(worksheet, column)).collect();
    let length = columns.iter().map(|column| column.len()).max().unwrap_or(0);
    let (mut y, mut x) = (vec![Vec::new(); ys.len()], vec![Vec::new(); xs.len()]);
    let (mut rows, mut cells) = (Vec::new(), Vec::new());
    for i in 0..length {
        let Some(row) = columns.iter().map(|column| column.get(i).and_then(finite)).collect::<Option<Vec<f64>>>() else { continue };
        for (k, value) in row.into_iter().enumerate() {
            if k < ys.len() { y[k].push(value) } else { x[k - ys.len()].push(value) }
        }
        rows.push(i + 1);
        cells.extend(columns.iter().map(|column| column[i].clone()));
    }
    if rows.is_empty() {
        return Err("No row has a reading by both instruments.".to_owned());
    }
    let (name_x, name_y) = (instrument(worksheet, xs), instrument(worksheet, ys));
    let mut code = format!(
        "# Orthogonal (Deming) regression of {name_y} on {name_x}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nfrom decimal import Decimal, getcontext\n\nfrom scipy import stats\n\n"
    );
    code.push_str(&format!(
        "# The readings of Y ({name_y}) and X ({name_x}), a list for each repeat of the same parts, and each part's row.\ny = {}\nx = {}\nrows = [{}]\n\n",
        py_columns(&y),
        py_columns(&x),
        rows.iter().map(usize::to_string).collect::<Vec<_>>().join(", "),
    ));
    code.push_str(&format!(
        "# The variance of one reading's error in Y over X's (None: from the repeats), the confidence level and\n# the values of X to read the line at.\nratio = {}\nconfidence = {}\nat = [{}]\n",
        settings.ratio.map_or("None".to_owned(), js::number_to_string),
        js::number_to_string(settings.level),
        settings.at.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "),
    ));
    code.push_str(&SCRIPT.replace("ESTIMATED", super::py_bool(settings.ratio.is_none())));
    let meta = json!({
        "x": name_x,
        "y": name_y,
        "readingsX": xs.len(),
        "readingsY": ys.len(),
        "compare": settings.compare,
        "level": settings.level,
        "leastSquares": settings.least_squares,
        "residuals": settings.residuals,
        "decimals": data_decimals(cells.iter()),
    });
    let input = json!({ "y": y, "x": x, "rows": rows, "ratio": settings.ratio, "confidence": settings.level, "at": settings.at });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

/// An orthogonal regression's result, from the engine's output and the builder's meta.
pub fn read_orthogonal(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let (x, y) = (meta["x"].clone(), meta["y"].clone());
    let (constant, slope) = (&value["constant"], &value["slope"]);
    let b1 = slope["estimate"].as_f64()?;
    let level = meta["level"].as_f64().unwrap_or(0.95);
    let percent = num("number", &json!(js::number(&js::to_precision(100.0 * level, 12))));
    let compare = meta["compare"].as_bool() != Some(false);
    let exact = slope["z"].is_null();
    let differs = |p: &Value| p.as_f64().is_some_and(|p| p < 1.0 - level);
    let both = |more: Vec<(&'static str, Value)>| {
        let mut all = vec![("x", x.clone()), ("y", y.clone())];
        all.extend(more);
        all
    };
    let mut tables = Vec::new();
    // The line.
    let terms =
        [(p("orConstant"), constant, &value["jackknifeConstant"]), (m("orSlope", &[("x", x.clone())]), slope, &value["jackknifeSlope"])];
    let ends = |own: &Value| if exact { [Value::Null, Value::Null] } else { [own["lower"].clone(), own["upper"].clone()] };
    tables.push(table(
        m("orCoefficientsCaption", &both(vec![("percent", percent.clone())])),
        &[
            (p("orTerm"), "text"),
            (p("orCoef"), "sig6"),
            (p("orSe"), "sig4"),
            (p("orZ"), "fixed2"),
            (p("regP"), "p"),
            (p("orLower"), "sig6"),
            (p("orUpper"), "sig6"),
        ],
        terms
            .iter()
            .map(|(name, own, _)| {
                let [lower, upper] = ends(own);
                let se = if exact { Value::Null } else { own["se"].clone() };
                vec![name.clone(), own["estimate"].clone(), se, own["z"].clone(), own["p"].clone(), lower, upper]
            })
            .collect(),
    ));
    if compare && !exact {
        tables.push(table(
            p("orAlikeCaption"),
            &[(p("orTerm"), "text"), (p("orAlikeValue"), "count"), (p("orZ"), "fixed2"), (p("regP"), "p"), (p("regNote"), "text")],
            terms
                .iter()
                .map(|(name, own, _)| {
                    let note = p(if differs(&own["alikeP"]) { "orDiffers" } else { "orNoSign" });
                    vec![name.clone(), own["alike"].clone(), own["alikeZ"].clone(), own["alikeP"].clone(), note]
                })
                .collect(),
        ));
    }
    if value["jackknifeSlope"].is_object() && value["jackknifeConstant"].is_object() {
        tables.push(table(
            m("orJackCaption", &[("percent", percent.clone())]),
            &[(p("orTerm"), "text"), (p("orCoef"), "sig6"), (p("orJackSe"), "sig4"), (p("orLower"), "sig6"), (p("orUpper"), "sig6")],
            terms
                .iter()
                .map(|(name, own, jack)| {
                    vec![name.clone(), own["estimate"].clone(), jack["se"].clone(), jack["lower"].clone(), jack["upper"].clone()]
                })
                .collect(),
        ));
    }
    // The errors.
    let root = |variance: &Value| variance.as_f64().map_or(Value::Null, |v| json!(v.sqrt()));
    let source = |name: &Value, readings: &Value| match readings.as_u64() {
        Some(k) if k > 1 => m("orErrorOfAverage", &[("name", name.clone()), ("k", num("count", &json!(k)))]),
        _ => m("orErrorOf", &[("name", name.clone())]),
    };
    tables.push(table(
        p("orErrorsCaption"),
        &[(p("orSource"), "text"), (p("orVariance"), "sig6"), (p("orSd"), "sig6")],
        [
            (source(&y, &meta["readingsY"]), &value["errorVarianceY"]),
            (source(&x, &meta["readingsX"]), &value["errorVarianceX"]),
            (m("orTrue", &[("x", x.clone())]), &value["trueVarianceX"]),
        ]
        .into_iter()
        .map(|(name, variance)| vec![name, variance.clone(), root(variance)])
        .collect(),
    ));
    let repeats: Vec<Vec<Value>> = [(&y, &value["repeatY"]), (&x, &value["repeatX"])]
        .into_iter()
        .filter(|(_, own)| own.is_object())
        .map(|(name, own)| vec![name.clone(), own["readings"].clone(), own["sd"].clone(), own["df"].clone()])
        .collect();
    if !repeats.is_empty() {
        tables.push(table(
            p("orRepeatsCaption"),
            &[(p("orInstrument"), "text"), (p("orReadings"), "count"), (p("orSd"), "sig6"), (p("orDf"), "count")],
            repeats,
        ));
    }
    tables.push(table(
        p("orSummaryCaption"),
        &[
            (p("orParts"), "count"),
            (m("orRatio", &both(vec![])), "sig6"),
            (p("orCorrelation"), "fixed4"),
            (p("orLsConstant"), "sig6"),
            (p("orLsSlope"), "sig6"),
        ],
        vec![vec![
            value["n"].clone(),
            value["ratio"].clone(),
            value["correlation"].clone(),
            value["leastSquaresConstant"].clone(),
            value["leastSquaresSlope"].clone(),
        ]],
    ));
    // The line where it is read.
    let mut heads = vec![(m("regName", &[("name", x.clone())]), "sig6"), (p("orLine"), "sig6")];
    if !exact {
        heads.extend([(p("orSeLine"), "sig4"), (p("orLower"), "sig6"), (p("orUpper"), "sig6")]);
    }
    if compare {
        heads.push((m("orGap", &both(vec![])), "sig6"));
        if !exact {
            heads.extend([(p("orLower"), "sig6"), (p("orUpper"), "sig6"), (p("regP"), "p")]);
        }
    }
    heads.push((p("regNote"), "text"));
    let read = value["at"].as_array()?;
    tables.push(table(
        m("orAtCaption", &both(vec![("percent", percent.clone())])),
        &heads,
        read.iter()
            .enumerate()
            .map(|(k, at)| {
                let mut row = vec![at["x"].clone(), at["fit"].clone()];
                if !exact {
                    row.extend(["se", "lower", "upper"].map(|key| at[key].clone()));
                }
                if compare {
                    row.push(at["gap"].clone());
                    if !exact {
                        row.extend(["gapLower", "gapUpper", "gapP"].map(|key| at[key].clone()));
                    }
                }
                row.push(p(match k {
                    0 => "orSmallest",
                    1 => "orMiddle",
                    2 => "orLargest",
                    _ if at["extrapolated"].as_bool() == Some(true) => "regBeyond",
                    _ => "regEmpty",
                }));
                row
            })
            .collect(),
    ));
    // The parts far from the line.
    let unusual = value["unusual"].as_array().cloned().unwrap_or_default();
    if !unusual.is_empty() {
        tables.push(table(
            p("regUnusualCaption"),
            &[
                (p("regObs"), "count"),
                (m("regName", &[("name", x.clone())]), "sig6"),
                (m("regName", &[("name", y.clone())]), "sig6"),
                (p("regFit"), "sig6"),
                (p("regResid"), "sig4"),
                (p("regStdResid"), "fixed2"),
            ],
            unusual.iter().map(|u| ["row", "x", "y", "fit", "residual", "standardized"].map(|key| u[key].clone()).to_vec()).collect(),
        ));
    }

    // The readings.
    let falls = b1 < 0.0;
    let mut readings = vec![m(
        if falls { "orEquationMinus" } else { "orEquation" },
        &both(vec![("constant", num("sig6", &constant["estimate"])), ("slope", num("sig6", &json!(b1.abs())))]),
    )];
    let mean = &read.get(1)?;
    if exact {
        readings.push(p("orReadExact"));
    } else {
        let limits = |own: &Value| {
            both(vec![("percent", percent.clone()), ("lower", num("sig6", &own["lower"])), ("upper", num("sig6", &own["upper"]))])
        };
        if !differs(&slope["p"]) {
            readings.push(m("orReadWeak", &limits(slope)));
        } else if compare {
            readings.push(m(if differs(&slope["alikeP"]) { "orReadSlopeDiffers" } else { "orReadSlopeAlike" }, &limits(slope)));
            readings.push(m(if differs(&constant["alikeP"]) { "orReadConstantDiffers" } else { "orReadConstantAlike" }, &limits(constant)));
            readings.push(m(
                if differs(&mean["gapP"]) { "orReadGapDiffers" } else { "orReadGapAlike" },
                &both(vec![
                    ("mean", num("sig6", &mean["x"])),
                    ("gap", num("sig6", &mean["gap"])),
                    ("lower", num("sig6", &mean["gapLower"])),
                    ("upper", num("sig6", &mean["gapUpper"])),
                ]),
            ));
        } else {
            readings.push(m("orReadSlope", &limits(slope)));
        }
    }
    if !unusual.is_empty() {
        readings.push(m("regUnusualReading", &[("count", num("count", &json!(unusual.len())))]));
    }

    // The line with its band, the least-squares line and equal readings, over the parts.
    let points = value["line"].as_array()?;
    let along = |key: &str| -> Vec<Value> { points.iter().map(|point| point[key].clone()).collect() };
    let xs = along("x");
    let mut series = vec![json!({ "name": p("orFitted"), "xs": xs, "ys": along("fit") })];
    if !exact {
        series.push(
            json!({ "name": m("regCi", &[("percent", percent.clone())]), "xs": xs, "ys": along("lower"), "dashed": true, "color": 0 }),
        );
        series.push(json!({ "name": "", "xs": xs, "ys": along("upper"), "dashed": true, "color": 0 }));
    }
    let (low, high) = (&xs[0], &xs[xs.len() - 1]);
    if meta["leastSquares"].as_bool() != Some(false) {
        let (a, b) = (value["leastSquaresConstant"].as_f64()?, value["leastSquaresSlope"].as_f64()?);
        let ys = [low, high].map(|v| json!(a + b * v.as_f64().unwrap_or(f64::NAN)));
        series.push(json!({ "name": p("orLeastSquares"), "xs": [low, high], "ys": ys, "color": 1 }));
    }
    if compare {
        series.push(json!({ "name": p("orEqual"), "xs": [low, high], "ys": [low, high], "dashed": true, "color": 2 }));
    }
    let marks: Vec<Value> = value["x"].as_array()?.iter().zip(value["y"].as_array()?).map(|(x, y)| json!([x, y])).collect();
    let mut curves = vec![json!({
        "title": m("orTitle", &both(vec![])),
        "xTitle": m("regName", &[("name", x.clone())]),
        "yTitle": m("regName", &[("name", y.clone())]),
        "series": series,
        "marks": marks,
        "fitY": true,
        "key": m("orKey", &[("percent", percent)]),
    })];
    let mut histograms = Vec::new();
    if meta["residuals"].as_bool() != Some(false) && !exact {
        let (more, bars) = super::regression::residual_plots(&value);
        curves.extend(more);
        histograms.extend(bars);
    }
    let (plain, details) = orthogonal_story(&meta, &value);
    let mut words = vec![("orRatioTerm", "glossaryOrRatio"), ("orSlopeTerm", "glossaryOrSlope"), ("orConstantTerm", "glossaryOrConstant")];
    if !exact {
        words.push(("orJackTerm", "glossaryOrJack"));
    }
    let result = statlab_data::json::from_serde(&json!({
        "kind": "test",
        "command": "stat.regression.orthogonal",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "curves": curves,
        "histograms": histograms,
        "readings": readings,
        "glossary": glossary(&words),
    }));
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
