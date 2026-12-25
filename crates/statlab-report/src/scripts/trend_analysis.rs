//! Stat › Time Series › Trend analysis (P9): the Show-code Python that computes it step for step as
//! the Rust engine does (statlab-engine's `trend_analysis.rs`), the same data for the engine, and
//! the reader that turns the engine's output into a "test" result: the fitted trend's equation, the
//! accuracy measures, the forecasts, each value's fit and error, and the plot of the data, the fits
//! and the forecasts against time.

use serde_json::{Value, json};
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, values_of};

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct TrendSettings {
    pub column: usize,
    /// "linear", "quadratic", "exponential" or "scurve".
    pub model: String,
    pub forecasts: f64,
    /// The last row fitted, counted from 1; all the rows when none.
    pub origin: Option<f64>,
}

const CODE: &str = r#"
MOST_VALUES, MOST_FORECASTS = 100000, 1000
FEWEST = {"linear": 3, "quadratic": 4, "exponential": 3, "scurve": 4}
# The S-curve's starts: ceilings this many times the largest value.
CEILINGS = [1.0001, 1.001, 1.01, 1.05, 1.1, 1.3, 1.6, 2.0, 3.0, 5.0, 10.0]

if model not in FEWEST:
    raise ValueError("The model is linear, quadratic, exponential growth or an S-curve.")
if not (math.isfinite(forecasts) and forecasts >= 0 and forecasts == int(forecasts)):
    raise ValueError("The number of forecasts is a whole number, 0 or more.")
forecasts = int(forecasts)
if forecasts > MOST_FORECASTS:
    raise ValueError(f"Ask for at most {MOST_FORECASTS} forecasts.")
values = [None if v is None or not math.isfinite(v) else float(v) for v in values]
while values and values[-1] is None:
    values.pop()
if len(values) > MOST_VALUES:
    raise ValueError(f"Trend analysis takes at most {MOST_VALUES} values.")
if origin is None:
    end = len(values)
else:
    if not (math.isfinite(origin) and origin >= 1 and origin == int(origin)) or origin > len(values):
        raise ValueError(f"The forecast origin is a row from 1 to {len(values)}, the last value.")
    end = int(origin)
used = values[:end]
ts = [i + 1 for i, v in enumerate(used) if v is not None]
ys = [v for v in used if v is not None]
need = FEWEST[model]
if len(ys) < need:
    raise ValueError(f"This model needs at least {need} values before the forecast origin.")
if model in ("exponential", "scurve") and any(y <= 0 for y in ys):
    raise ValueError("Exponential growth and the S-curve need every value above 0.")


def exponent(x):
    """k with 2^k <= |x| < 2^(k+1)."""
    return 0 if x == 0 else math.frexp(abs(x))[1] - 1


# A fit still creeping after this many Gauss-Newton steps slides toward parameters that run off to
# infinity; the work a fit may do is counted in points (each curve and each step n, each Newton
# step 4n), so a long series takes fewer steps.
MOST_STEPS, MOST_WORK = 100, 4000000


def fit_curve(y, theta, scales, curve, found=()):
    """Nonlinear least squares: Gauss-Newton steps, each halved while the sum of squares does not
    fall, until a step is a millionth of the parameters' size; then Newton's method on the
    gradient's equations until a step is rounding or stops shrinking. Gives the parameters and
    True when they settled, False when they did not (after MOST_STEPS steps or MOST_WORK), or
    "known" when Gauss-Newton ends within a millionth of one of `found`; None where the data do
    not identify them."""
    p, n = len(theta), len(y)
    work = 0

    def sse(fits):
        return math.fsum((a - b) ** 2 for a, b in zip(y, fits))

    def size(step, theta):
        return max(abs(d) / max(abs(t), s) for d, t, s in zip(step, theta, scales))

    got = curve(theta)
    work += n
    if got is None:
        return None
    fits, jac, _ = got
    current = sse(fits)
    close = False
    for _ in range(MOST_STEPS):
        r = np.array([a - b for a, b in zip(y, fits)])
        J = np.array(jac).T
        work += n
        step, _, rank, _ = np.linalg.lstsq(J, r, rcond=None)
        if rank < p or not np.all(np.isfinite(step)):
            return None
        if size(step, theta) <= 1e-6:
            close = True
            break
        factor, taken = 1.0, False
        for _ in range(60):
            if work > MOST_WORK:
                return theta, False
            trial = [t + factor * d for t, d in zip(theta, step)]
            got = curve(trial)
            work += n
            if got is not None:
                s = sse(got[0])
                if math.isfinite(s) and s < current:
                    theta, fits, jac, current, taken = trial, got[0], got[1], s, True
                    break
            factor /= 2
        if not taken:
            close = True  # no step lowers the sum of squares: Newton's method takes it from here
            break
    if not close:
        return theta, False
    if any(size([k - t for k, t in zip(known, theta)], theta) <= 1e-6 for known in found):
        return theta, "known"  # an earlier start's minimum, which Newton's method would only find again
    last = math.inf
    for _ in range(100):
        if work > MOST_WORK:
            return theta, False
        got = curve(theta)
        work += 4 * n
        if got is None:
            return None
        fits, jac, hess = got
        r = [a - b for a, b in zip(y, fits)]
        g = [math.fsum(ri * ji for ri, ji in zip(r, jac[i])) for i in range(p)]
        H = [[0.0] * p for _ in range(p)]
        for i in range(p):
            for k in range(i, p):  # symmetric: each entry below the diagonal is the one above it
                H[i][k] = H[k][i] = math.fsum(jac[i][m] * jac[k][m] - r[m] * hess[m][i * p + k] for m in range(n))
        try:
            step = np.linalg.solve(np.array(H), np.array(g))
        except np.linalg.LinAlgError:
            return None
        if not np.all(np.isfinite(step)):
            return None
        now = size(step, theta)
        nxt = [t + d for t, d in zip(theta, step)]
        work += n
        if curve(nxt) is None:
            return None
        theta = nxt
        if now <= 1e-15 or (now < 1e-9 and now > last / 2):
            return theta, True
        if now > 1e-3:
            return theta, False  # Newton's method has left the neighbourhood of a minimum
        last = now
    return theta, False


def line(xs, zs):
    """The least-squares line through (x, z): its intercept and slope."""
    mx, mz = math.fsum(xs) / len(xs), math.fsum(zs) / len(zs)
    slope = math.fsum((x - mx) * (z - mz) for x, z in zip(xs, zs)) / math.fsum((x - mx) ** 2 for x in xs)
    return mz - slope * mx, slope


power, extra = None, {}
if model in ("linear", "quadratic"):
    # Exact least squares in fractions, on the departures from the first value.
    degree = 1 if model == "linear" else 2
    k = degree + 1
    base = Fraction(ys[0])
    d = [Fraction(y) - base for y in ys]
    A = [[sum(Fraction(t) ** (i + j) for t in ts) for j in range(k)] for i in range(k)]
    b = [sum(Fraction(t) ** i * di for t, di in zip(ts, d)) for i in range(k)]
    for col in range(k):
        pivot = next(r for r in range(col, k) if A[r][col] != 0)
        A[col], A[pivot], b[col], b[pivot] = A[pivot], A[col], b[pivot], b[col]
        for r in range(col + 1, k):
            f = A[r][col] / A[col][col]
            A[r] = [x - f * y for x, y in zip(A[r], A[col])]
            b[r] -= f * b[col]
    c = [Fraction(0)] * k
    for col in reversed(range(k)):
        c[col] = (b[col] - sum(A[col][j] * c[j] for j in range(col + 1, k))) / A[col][col]
    coefficients = [float(base + c[0])] + [float(x) for x in c[1:]]

    def exact(t):
        return base + sum(ci * Fraction(t) ** i for i, ci in enumerate(c))

    def at(t):
        return float(exact(t))

    def error(t, y):
        return float(Fraction(y) - exact(t))

else:
    # The values scaled by a power of two and time centred, so the curves are well conditioned.
    tmean = math.fsum(ts) / len(ts)
    tc = [t - tmean for t in ts]
    span = ts[-1] - ts[0]
    if model == "exponential":
        shift = exponent(max(abs(y) for y in ys))
        u = [math.ldexp(y, -shift) for y in ys]

        def curve(th):
            a, c = th
            try:
                g = [math.exp(c * t) for t in tc]
            except OverflowError:
                return None
            f = [a * x for x in g]
            if not all(math.isfinite(x) for x in f):
                return None
            return f, [g, [t * x for t, x in zip(tc, f)]], [[0.0, t * x, t * x, a * t * t * x] for t, x in zip(tc, g)]

        i0, s0 = line(tc, [math.log(v) for v in u])
        got = fit_curve(u, [math.exp(i0), s0], [1e-300, 1 / max(span, 1)], curve)
        if got is None or got[1] is not True:
            raise ValueError("The exponential growth has no best fit to these data.")
        a, c = got[0]
        b1, b0 = math.exp(c), math.ldexp(a * math.exp(-c * tmean), shift)
        if not (math.isfinite(b0) and math.isfinite(b1)):
            raise ValueError("The exponential growth has no best fit to these data.")
        coefficients = [b0, b1]
        extra = {"growth": math.expm1(c)}

        def at(t):
            return math.ldexp(a * math.exp(c * (t - tmean)), shift)

    else:
        top = max(ys)
        shift = exponent(top)
        u = [math.ldexp(y, -shift) for y in ys]
        peak = math.ldexp(top, -shift)

        def curve(th):
            p, q, c = th
            fits, dp, dq, dc, hess = [], [], [], [], []
            for t in tc:
                try:
                    g = math.exp(c * t)
                except OverflowError:
                    return None
                den = p + q * g
                if not (den > 0 and math.isfinite(1 / den)):
                    return None
                f = 1 / den
                f2 = f * f
                grad = [1.0, g, q * t * g]
                second = [[0.0, 0.0, 0.0], [0.0, 0.0, t * g], [0.0, t * g, q * t * t * g]]
                hess.append([2 * f2 * f * grad[i] * grad[j] - f2 * second[i][j] for i in range(3) for j in range(3)])
                fits.append(f)
                dp.append(-f2)
                dq.append(-f2 * g)
                dc.append(-f2 * q * t * g)
            return fits, [dp, dq, dc], hess

        best, seen = None, []  # seen: every minimum found, so a later start reaching one is not refined twice
        for k in CEILINGS:
            ceiling = k * peak
            if any(ceiling / v - 1 <= 0 for v in u):
                continue
            i0, s0 = line(tc, [math.log(ceiling / v - 1) for v in u])
            got = fit_curve(u, [1 / ceiling, math.exp(i0) / ceiling, s0], [1e-300, 1e-300, 1 / max(span, 1)], curve, seen)
            if got is None or got[1] is not True:
                continue
            seen.append(got[0])
            s = math.fsum((a - b) ** 2 for a, b in zip(u, curve(got[0])[0]))
            if best is None or s < best[1]:
                best = (got[0], s)
        if best is None:
            raise ValueError(
                "The S-curve has no best fit to these data: they do not rise or fall toward a level. Try the exponential growth or the quadratic model."
            )
        p, q, c = best[0]
        # a: the smallest whole number with 10^a at or above the largest value (exactly).
        power = math.ceil(math.log10(top))
        while Fraction(10) ** (power - 1) >= Fraction(top):
            power -= 1
        while Fraction(10) ** power < Fraction(top):
            power += 1
        scale = float(Fraction(10) ** power / Fraction(2) ** shift)
        b0, b1, b2 = scale * p, scale * q * math.exp(-c * tmean), math.exp(c)
        if not all(math.isfinite(v) for v in (b0, b1, b2)) or b1 == 0:
            raise ValueError("The S-curve has no best fit to these data: they do not rise or fall toward a level.")
        coefficients = [b0, b1, b2]

        def at(t):
            den = p + q * math.exp(c * (t - tmean))
            return math.ldexp(1 / den, shift) if den > 0 else math.nan

        extra = {
            "intercept": at(0),
            "asymptote": math.ldexp(1 / p, shift) if p > 0 else None,
            "rate": b2,
            "ceiling": p > 0,
        }

    def error(t, y):
        return y - at(t)


fits = [at(t) for t in range(1, end + 1)]
if not all(math.isfinite(f) for f in fits):
    raise ValueError("The fitted trend is too large to work with.")
residuals = [None if y is None else error(t, y) for t, y in enumerate(used, 1)]
pairs = [(y, e) for y, e in zip(used, residuals) if y is not None]
percents = [abs(e / y) for y, e in pairs if y != 0]
periods = list(range(end + 1, end + forecasts + 1))
result = {
    "model": model,
    "coefficients": coefficients,
    "power": power,
    "length": end,
    "n": len(ys),
    "missing": end - len(ys),
    "values": used,
    "fits": fits,
    "residuals": residuals,
    "mape": 100 * math.fsum(percents) / len(percents) if percents else None,
    "mad": math.fsum(abs(e) for _, e in pairs) / len(pairs),
    "msd": math.fsum(e * e for _, e in pairs) / len(pairs),
    "forecastPeriods": periods,
    "forecasts": [at(t) for t in periods],
    "actual": [values[t - 1] if t <= len(values) else None for t in periods],
    **extra,
}
print("Coefficients:", coefficients)
print(f"MAPE = {result['mape']}, MAD = {result['mad']:.6g}, MSD = {result['msd']:.6g}")
for t, f in zip(periods, result["forecasts"]):
    print(f"Forecast for period {t}: {f:.6g}")
"#;

fn py_value(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), statlab_data::js::number_to_string)
}

/// The column's cells as numbers, missing where not a number, without the empty cells after the
/// last number.
pub(crate) fn series(worksheet: &Worksheet, column: usize) -> Vec<Option<f64>> {
    let mut values: Vec<Option<f64>> = values_of(worksheet, column).iter().map(finite).collect();
    while values.last().is_some_and(Option::is_none) {
        values.pop();
    }
    values
}

/// A list of numbers (None where missing) in Python, ten to a line.
pub(crate) fn py_list(values: &[Option<f64>]) -> String {
    values
        .chunks(10)
        .map(|chunk| format!("    {},", chunk.iter().map(|v| py_value(*v)).collect::<Vec<_>>().join(", ")))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The run of a trend analysis: its Python, its meta and the engine's input.
pub fn trend_script(worksheet: &Worksheet, settings: &TrendSettings) -> Result<Built, String> {
    let values = series(worksheet, settings.column);
    let name = variable_name(worksheet, settings.column);
    let mut code = String::from(
        "# Trend analysis, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and NumPy.\nimport math\nfrom fractions import Fraction\n\nimport numpy as np\n",
    );
    code.push_str(&format!(
        "\n# {name}, in time order (None where a value is missing).\nvalues = [\n{}\n]\nmodel = {}  # \"linear\", \"quadratic\", \"exponential\" (growth) or \"scurve\"\nforecasts = {}  # periods to forecast\norigin = {}  # the last row fitted (None: every row)\n",
        py_list(&values),
        json!(settings.model),
        statlab_data::js::number_to_string(settings.forecasts),
        py_value(settings.origin),
    ));
    code.push_str(CODE);
    let mut input = json!({ "values": values, "model": settings.model, "forecasts": settings.forecasts });
    if let Some(origin) = settings.origin {
        input["origin"] = json!(origin);
    }
    let meta = json!({ "column": name, "rows": values.len(), "decimals": data_decimals(values_of(worksheet, settings.column).iter()) });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn f(value: &Value) -> Option<f64> {
    value.as_f64()
}

/// The equation of the fitted trend, in words a message fills in.
pub(crate) fn equation(value: &Value) -> Value {
    let b = |i: usize| num("sig6", &value["coefficients"][i]);
    match value["model"].as_str() {
        Some("quadratic") => m("trEqQuadratic", &[("b0", b(0)), ("b1", b(1)), ("b2", b(2))]),
        Some("exponential") => m("trEqExponential", &[("b0", b(0)), ("b1", b(1))]),
        Some("scurve") => m("trEqScurve", &[("power", num("number", &value["power"])), ("b0", b(0)), ("b1", b(1)), ("b2", b(2))]),
        _ => m("trEqLinear", &[("b0", b(0)), ("b1", b(1))]),
    }
}

/// The model's name.
pub(crate) fn model_name(model: &str) -> Value {
    p(match model {
        "quadratic" => "trQuadratic",
        "exponential" => "trExponential",
        "scurve" => "trScurve",
        _ => "trLinear",
    })
}

/// The accuracy measures' table.
pub(crate) fn accuracy_table(value: &Value) -> Value {
    table(
        p("trAccuracy"),
        &[(p("trMape"), "sig6"), (p("trMad"), "sig6"), (p("trMsd"), "sig6")],
        vec![vec![value["mape"].clone(), value["mad"].clone(), value["msd"].clone()]],
    )
}

/// The forecasts' table, with the values already in the worksheet after the origin.
pub(crate) fn forecast_table(value: &Value) -> Option<Value> {
    let periods = value["forecastPeriods"].as_array().filter(|p| !p.is_empty())?;
    let actual = value["actual"].as_array().cloned().unwrap_or_default();
    let any_actual = actual.iter().any(Value::is_number);
    let mut columns = vec![(p("trPeriod"), "count"), (p("trForecast"), "sig6")];
    if any_actual {
        columns.push((p("trActual"), "sig6"));
    }
    let rows = periods
        .iter()
        .enumerate()
        .map(|(i, period)| {
            let mut row = vec![period.clone(), value["forecasts"][i].clone()];
            if any_actual {
                row.push(actual.get(i).cloned().unwrap_or(Value::Null));
            }
            row
        })
        .collect();
    Some(table(p("trForecasts"), &columns, rows))
}

/// The plot of the data, the fits and the forecasts against time.
pub(crate) fn time_plot(title: Value, y_title: Value, data: &[Option<f64>], fits: &[(Value, Vec<Value>)], forecasts: &Value) -> Value {
    let marks: Vec<[f64; 2]> = data.iter().enumerate().filter_map(|(i, v)| v.map(|y| [(i + 1) as f64, y])).collect();
    let n = data.len();
    let xs: Vec<f64> = (1..=n).map(|t| t as f64).collect();
    let mut series = vec![json!({ "name": p("trData"), "xs": xs, "ys": data, "color": 0 })];
    for (i, (name, ys)) in fits.iter().enumerate() {
        series.push(json!({ "name": name, "xs": xs, "ys": ys, "color": i + 1 }));
    }
    if let Some(ahead) = forecasts["forecasts"].as_array().filter(|a| !a.is_empty()) {
        // From the last fit, so the forecasts carry on from the fitted line.
        let mut fx = vec![json!(n)];
        let mut fy = vec![fits.first().and_then(|(_, ys)| ys.last().cloned()).unwrap_or(Value::Null)];
        for (period, y) in forecasts["forecastPeriods"].as_array().into_iter().flatten().zip(ahead) {
            fx.push(period.clone());
            fy.push(y.clone());
        }
        series.push(json!({ "name": p("trForecast"), "xs": fx, "ys": fy, "color": 3, "dashed": true }));
    }
    json!({
        "title": title,
        "xTitle": p("trTime"),
        "yTitle": y_title,
        "series": series,
        "marks": marks,
        "fitY": true,
        "key": p("trKey"),
    })
}

/// A trend analysis result, from the engine's output and the builder's meta.
pub fn read_trend(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    if !value.is_object() || !value["n"].is_u64() || !value["coefficients"].is_array() {
        return None;
    }
    let name = json!(meta["column"].as_str().unwrap_or_default());
    let model = value["model"].as_str().unwrap_or("linear").to_owned();
    // The equation's coefficients.
    let terms: &[&str] = match model.as_str() {
        "quadratic" => &["trB0", "trB1", "trB2"],
        "exponential" => &["trB0", "trB1"],
        "scurve" => &["trB0", "trB1", "trB2"],
        _ => &["trB0", "trB1"],
    };
    let coefficients = value["coefficients"].as_array().cloned().unwrap_or_default();
    let mut model_table = table(
        m("trModelTable", &[("model", model_name(&model))]),
        &[(p("trTerm"), "text"), (p("trCoefficient"), "sig6")],
        terms.iter().zip(&coefficients).map(|(term, b)| vec![p(term), b.clone()]).collect(),
    );
    if model == "scurve" {
        let rows = model_table["rows"].as_array_mut()?;
        rows.push(vec![p("trPower"), value["power"].clone()].into());
        rows.push(vec![p("trIntercept"), value["intercept"].clone()].into());
        // With b₂ > 1, 10ᵃ/b₀ is the level the curve leaves as t runs back, not one it nears.
        let starting = value["rate"].as_f64().is_some_and(|rate| rate > 1.0);
        rows.push(vec![p(if starting { "trStartLevel" } else { "trAsymptote" }), value["asymptote"].clone()].into());
    }
    let mut tables = vec![model_table, accuracy_table(&value)];
    tables.extend(forecast_table(&value));
    // Each value: its time, the value, its fit and its error (the detrended value).
    let data: Vec<Option<f64>> = value["values"].as_array().map(|v| v.iter().map(f).collect()).unwrap_or_default();
    if data.len() <= 2000 {
        let rows =
            (0..data.len()).map(|i| vec![json!(i + 1), json!(data[i]), value["fits"][i].clone(), value["residuals"][i].clone()]).collect();
        tables.push(table(
            p("trEach"),
            &[(p("trTime"), "count"), (m("anomName", &[("name", name.clone())]), "sig6"), (p("trFit"), "sig6"), (p("trDetrended"), "sig6")],
            rows,
        ));
    }
    let fits: Vec<Value> = value["fits"].as_array().cloned().unwrap_or_default();
    let curve = time_plot(
        m("trPlotTitle", &[("name", name.clone())]),
        m("anomName", &[("name", name.clone())]),
        &data,
        &[(p("trFits"), fits)],
        &value,
    );
    let mut readings = vec![m("trReadEquation", &[("model", model_name(&model)), ("equation", equation(&value))])];
    readings.push(m(
        "trReadAccuracy",
        &[("mape", num("sig4", &value["mape"])), ("mad", num("sig4", &value["mad"])), ("msd", num("sig4", &value["msd"]))],
    ));
    if model == "scurve" && value["ceiling"].as_bool() == Some(false) {
        let falling = value["rate"].as_f64().is_some_and(|rate| rate > 1.0);
        readings.push(p(if falling { "trReadNoStart" } else { "trReadNoCeiling" }));
    }
    if value["missing"].as_u64().is_some_and(|n| n > 0) {
        readings.push(m("trReadMissing", &[("count", num("count", &value["missing"]))]));
    }
    let (plain, details) = crate::views::plain::trend_analysis::trend_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.time-series.trend",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "curves": [curve],
        "readings": readings,
        "glossary": glossary(&[("trMapeTerm", "glossaryTrMape"), ("trMadTerm", "glossaryTrMad"), ("trMsdTerm", "glossaryTrMsd")]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
