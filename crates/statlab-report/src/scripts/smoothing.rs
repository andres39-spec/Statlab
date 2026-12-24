//! Stat › Time Series › Moving average, Single exponential smoothing and Double exponential
//! smoothing (P9). The builder writes Show-code Python that fits and forecasts the series as the
//! Rust engine does (statlab-engine's `smoothing.rs`): the moving averages, the smoothed level and
//! trend, the fits one period ahead with their errors, MAPE, MAD and MSD, the optimal weights by the
//! same search, and the forecasts with their 95% limits. Also the engine's input, and the reader
//! that turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, json_text, py_bool, values_of};

/// The most values a series takes, as the engine's `MOST_VALUES`.
pub const MOST_VALUES: usize = 100_000;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct SmoothingSettings {
    /// "moving-average", "single" or "double".
    pub method: String,
    pub column: usize,
    /// The moving average's length.
    pub length: usize,
    pub centered: bool,
    /// Whether the weights are chosen to make the squared one-step errors smallest.
    pub optimal: bool,
    pub alpha: f64,
    pub gamma: f64,
    pub forecasts: usize,
    /// The forecasts' origin, a period; the last if none.
    pub origin: Option<usize>,
}

/// The command of each method.
pub fn smoothing_command(method: &str) -> &'static str {
    match method {
        "moving-average" => "stat.time-series.moving-average",
        "double" => "stat.time-series.double-exponential",
        _ => "stat.time-series.single-exponential",
    }
}

const CODE: &str = r#"
MOST_VALUES = 100_000
MOST_FORECASTS = 1000
START_VALUES = 6
EPS = 2.0 ** -52

if method not in ("moving-average", "single", "double"):
    raise ValueError("The method is moving-average, single or double.")
n = len(values)
if n > MOST_VALUES:
    raise ValueError(f"A series takes at most {MOST_VALUES} values.")
if any(v is None or not math.isfinite(v) for v in values):
    raise ValueError("A time series needs a value in every period: fill in or remove the missing values.")
fewest = {"moving-average": max(length or 0, 1) + 1, "single": 3, "double": 4}[method]
if n < fewest:
    raise ValueError({"single": "Single exponential smoothing needs at least 3 values.",
                      "double": "Double exponential smoothing needs at least 4 values."}.get(
        method, "A moving average needs more values than its length."))
if forecasts > MOST_FORECASTS:
    raise ValueError(f"Ask for at most {MOST_FORECASTS} forecasts.")

# The work is done on the values less the first, so values far from 0 keep the digits that differ.
first = values[0]
d = [v - first for v in values]
spread = max(abs(v) for v in d)
if not math.isfinite(spread) or spread > 1e150 or 0 < spread < 1e-150:
    raise ValueError("The values are too far apart, or too close together, to work with: record them in other units.")


def back(v):
    return v + first


def time_line(x):
    """The intercept and slope of the least-squares line of x on the periods 1, 2, ..."""
    m = len(x)
    mean_t = (m + 1) / 2
    mean_x = math.fsum(x) / m
    sxy = math.fsum((i + 1 - mean_t) * (v - mean_x) for i, v in enumerate(x))
    sxx = math.fsum((i + 1 - mean_t) * (i + 1 - mean_t) for i in range(m))
    slope = sxy / sxx
    return mean_x - slope * mean_t, slope


def single_sse(a, s0):
    """The single smoothing's squared errors and their first and second derivatives in the weight."""
    s, ds, d2s = s0, 0.0, 0.0
    f = g = h = 0.0
    for y in d:
        e = y - s
        de, d2e = -ds, -d2s
        f += e * e
        g += 2 * e * de
        h += 2 * (de * de + e * d2e)
        next_d2s = d2s + 2 * de + a * d2e
        ds = ds + e + a * de
        d2s = next_d2s
        s += a * e
    return f, g, h


def optimal_single(s0):
    """The weight in [0, 1] with the least squared errors: Brent's method on the derivative."""
    steps = 200
    grid = [i / steps for i in range(steps + 1)]
    slopes = [single_sse(a, s0)[1] for a in grid]
    candidates = [0.0] if slopes[0] >= 0 else []
    for i in range(steps):
        if slopes[i] < 0 < slopes[i + 1]:
            try:
                candidates.append(brentq(lambda a: single_sse(a, s0)[1], grid[i], grid[i + 1], xtol=1e-15, rtol=4 * EPS, maxiter=200))
            except (RuntimeError, ValueError):
                candidates.append((grid[i] + grid[i + 1]) / 2)
        elif i > 0 and slopes[i] == 0:
            candidates.append(grid[i])
    if slopes[steps] <= 0:
        candidates.append(1.0)
    best = (math.inf, 1.0)
    for a in candidates:
        f = single_sse(a, s0)[0]
        if f < best[0]:
            best = (f, a)
    return best[1]


def mul(x, y):
    """Values with their derivatives in the two weights: (v, a, g, aa, ag, gg)."""
    v, a, g, aa, ag, gg = x
    w, b, c, bb, bc, cc = y
    return (v * w, a * w + v * b, g * w + v * c, aa * w + 2 * a * b + v * bb, ag * w + a * c + g * b + v * bc, gg * w + 2 * g * c + v * cc)


def add(x, y):
    return tuple(p + q for p, q in zip(x, y))


def sub(x, y):
    return tuple(p - q for p, q in zip(x, y))


def double_sse(a, g, l0, t0):
    """Holt's squared errors with their gradient and Hessian in the two weights."""
    wa = (a, 1.0, 0.0, 0.0, 0.0, 0.0)
    wg = (g, 0.0, 1.0, 0.0, 0.0, 0.0)
    ag = mul(wa, wg)
    level, trend = (l0, 0.0, 0.0, 0.0, 0.0, 0.0), (t0, 0.0, 0.0, 0.0, 0.0, 0.0)
    total = (0.0,) * 6
    for y in d:
        fit = add(level, trend)
        e = sub((y, 0.0, 0.0, 0.0, 0.0, 0.0), fit)
        total = add(total, mul(e, e))
        level = add(fit, mul(wa, e))
        trend = add(trend, mul(ag, e))
    return total[0], [total[1], total[2]], [total[3], total[4], total[5]]


def free_mask(x, g):
    return [not ((x[i] <= 0 and g[i] > 0) or (x[i] >= 1 and g[i] < 0)) for i in range(2)]


def free_norm(x, g):
    free = free_mask(x, g)
    return math.sqrt(sum(g[i] * g[i] for i in range(2) if free[i]))


def newton_box(l0, t0, a, g):
    """Newton's method within the unit square, a weight held at 0 or 1 while the sum falls outward."""
    x = [a, g]
    f, grad, hess = double_sse(x[0], x[1], l0, t0)
    for _ in range(200):
        free = free_mask(x, grad)
        step_dir = [0.0, 0.0]
        if free[0] and free[1]:
            det = hess[0] * hess[2] - hess[1] * hess[1]
            if hess[0] > 0 and det > 0:
                step_dir = [-(hess[2] * grad[0] - hess[1] * grad[1]) / det, -(hess[0] * grad[1] - hess[1] * grad[0]) / det]
        else:
            for i in range(2):
                hii = hess[0] if i == 0 else hess[2]
                if free[i] and hii > 0:
                    step_dir[i] = -grad[i] / hii
        if step_dir == [0.0, 0.0]:
            gf = [grad[i] if free[i] else 0.0 for i in range(2)]
            top = max(abs(gf[0]), abs(gf[1]))
            if top == 0 or not math.isfinite(top):
                break
            step_dir = [-0.25 * gf[0] / top, -0.25 * gf[1] / top]
        norm = free_norm(x, grad)
        step, moved = 1.0, None
        for _ in range(60):
            xn = [min(max(x[0] + step * step_dir[0], 0.0), 1.0), min(max(x[1] + step * step_dir[1], 0.0), 1.0)]
            if xn == x:
                break
            fn, gn, hn = double_sse(xn[0], xn[1], l0, t0)
            if fn < f or (fn <= f + 8 * EPS * abs(f) and free_norm(xn, gn) < norm):
                moved = (xn, fn, gn, hn)
                break
            step /= 2
        if moved is None:
            break
        xn, fn, gn, hn = moved
        change = max(abs(xn[0] - x[0]), abs(xn[1] - x[1]))
        x, f, grad, hess = xn, fn, gn, hn
        if change <= 1e-15:
            break
    return x[0], x[1]


def optimal_double(l0, t0):
    """The weights in the unit square with the least squared errors, from the 4 best of a 21 × 21 scan."""
    scan = sorted(((double_sse(i / 20, j / 20, l0, t0)[0], i / 20, j / 20) for i in range(21) for j in range(21)), key=lambda r: r[0])
    best = (math.inf, 1.0, 1.0)
    for _, a, g in scan[:4]:
        a, g = newton_box(l0, t0, a, g)
        f = double_sse(a, g, l0, t0)[0]
        if f < best[0]:
            best = (f, a, g)
    return (0.0, 0.0) if best[1] == 0 else (best[1], best[2])


def double_factor(a, g, m):
    """The double smoothing's factor for the limits m periods ahead."""
    beta = max(a, g)
    delta = 1 - beta

    def c2(tau):
        return 1 + beta / (1 + delta) ** 3 * ((1 + 4 * delta + 5 * delta * delta) + 2 * beta * (1 + 3 * delta) * tau + 2 * beta * beta * tau * tau)
    return 1.25 * math.sqrt(c2(m) / c2(1))


k = length or 0
alpha = gamma_out = initial = initial_trend = averages = smoothed = trend = None
fits_d = [None] * n
if method == "moving-average":
    if k < 1:
        raise ValueError("The length of the moving average must be a whole number of 1 or more.")
    plain = [math.fsum(d[t - k + 1:t + 1]) / k if t + 1 >= k else None for t in range(n)]
    for t in range(k, n):
        fits_d[t] = plain[t - 1]
    if centered:
        if k % 2:
            shown = [plain[t + (k - 1) // 2] if t + (k - 1) // 2 < n else None for t in range(n)]
        else:
            shown = []
            for t in range(n):
                a_ = plain[t + k // 2 - 1] if t + k // 2 - 1 < n else None
                b_ = plain[t + k // 2] if t + k // 2 < n else None
                shown.append((a_ + b_) / 2 if a_ is not None and b_ is not None else None)
    else:
        shown = plain
    averages = [back(v) if v is not None else None for v in shown]
    origin_min = k

    def last(o):
        return plain[o - 1], 0.0
elif method == "single":
    s0 = math.fsum(d[:START_VALUES]) / min(n, START_VALUES)
    if optimal:
        if all(v == d[0] for v in d):
            raise ValueError("Every value is the same, so every weight fits them exactly: give a weight.")
        a = optimal_single(s0)
    else:
        if alpha_given is None or not 0 < alpha_given <= 1:
            raise ValueError("The weight must be above 0 and at most 1.")
        a = alpha_given
    s, sm = s0, []
    for y in d:
        s += a * (y - s)
        sm.append(s)
    for t in range(n):
        fits_d[t] = s0 if t == 0 else sm[t - 1]
    alpha, initial = a, back(s0)
    smoothed = [back(v) for v in sm]
    origin_min = 1

    def last(o):
        return sm[o - 1], 0.0
else:
    # Given weights start from the line through every value; optimal ones from the line through the
    # first six, since a start fitted to every value would make never updating it the best fit.
    l0, t0 = time_line(d[:START_VALUES] if optimal else d)
    if optimal:
        flat = max(abs(v - (l0 + t0 * (i + 1))) for i, v in enumerate(d))
        if flat <= 64 * EPS * spread:
            raise ValueError("The values lie on a straight line, so every pair of weights fits them exactly: give the weights.")
        a, g = optimal_double(l0, t0)
    else:
        if alpha_given is None or gamma_given is None or not (0 < alpha_given <= 1 and 0 < gamma_given <= 1):
            raise ValueError("The weights must be above 0 and at most 1.")
        a, g = alpha_given, gamma_given
    level, slope_, levels, trends = l0, t0, [], []
    for y in d:
        fit = level + slope_
        e = y - fit
        level = fit + a * e
        slope_ += a * g * e
        levels.append(level)
        trends.append(slope_)
    for t in range(n):
        fits_d[t] = l0 + t0 if t == 0 else levels[t - 1] + trends[t - 1]
    alpha, gamma_out, initial, initial_trend = a, g, back(l0), t0
    smoothed, trend = [back(v) for v in levels], trends
    origin_min = 1

    def last(o):
        return levels[o - 1], trends[o - 1]

# The errors one step ahead, and the accuracy over the periods with a fit.
residuals = [d[t] - fits_d[t] if fits_d[t] is not None else None for t in range(n)]
errors = [e for e in residuals if e is not None]
fitted = len(errors)
sse = math.fsum(e * e for e in errors)
mad = math.fsum(abs(e) for e in errors) / fitted
msd = sse / fitted
shares = [abs(residuals[t] / values[t]) for t in range(n) if residuals[t] is not None and values[t] != 0]
mape = 100 * math.fsum(shares) / len(shares) if shares else None

o = origin if origin is not None else n
if not origin_min <= o <= n:
    raise ValueError("The forecasts' origin must be a period from the moving average's length to the last." if method == "moving-average"
                     else "The forecasts' origin must be a period from 1 to the last.")
lev, slp = last(o)
out = []
for m in range(1, forecasts + 1):
    f = back(lev + m * slp)
    if method == "moving-average":
        half = 1.96 * math.sqrt(msd)
    elif method == "single":
        half = 1.96 * 1.25 * mad
    else:
        half = 1.96 * double_factor(alpha, gamma_out, m) * mad
    out.append({"period": o + m, "forecast": f, "lower": f - half, "upper": f + half})

result = {
    "method": method, "n": n, "length": k if method == "moving-average" else None,
    "centered": method == "moving-average" and centered, "optimal": method != "moving-average" and optimal,
    "alpha": alpha, "gamma": gamma_out, "initial": initial, "initialTrend": initial_trend,
    "averages": averages, "smoothed": smoothed, "trend": trend,
    "fits": [back(f) if f is not None else None for f in fits_d], "residuals": residuals,
    "fitted": fitted, "sse": sse, "mape": mape, "mad": mad, "msd": msd, "origin": o, "forecasts": out,
}
print(f"MAPE {mape:.6g}, MAD {mad:.6g}, MSD {msd:.6g}" if mape is not None else f"MAD {mad:.6g}, MSD {msd:.6g}")
for row in out:
    print(f"Period {row['period']}: forecast {row['forecast']:.6g}, 95% limits {row['lower']:.6g} to {row['upper']:.6g}")
"#;

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

/// The run of a smoothing command: its Python, its meta and the engine's input. Empty cells after
/// the last value are not periods and are left off; any other missing value the engine refuses.
pub fn smoothing_script(worksheet: &Worksheet, settings: &SmoothingSettings) -> Result<Built, String> {
    let cells = values_of(worksheet, settings.column);
    let mut values: Vec<Option<f64>> = cells.iter().map(finite).collect();
    let filled = cells.iter().rposition(Option::is_some).map_or(0, |at| at + 1);
    values.truncate(filled);
    if values.len() > MOST_VALUES {
        return Err(format!("A series takes at most {MOST_VALUES} values."));
    }
    let name = variable_name(worksheet, settings.column);
    let method = settings.method.as_str();
    let title = match method {
        "moving-average" => "Moving average",
        "double" => "Double exponential smoothing",
        _ => "Single exponential smoothing",
    };
    let mut code = format!(
        "# {title}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport math\nfrom scipy.optimize import brentq\n\n"
    );
    code.push_str(&format!(
        "# {}: one value a period, in time order.\nvalues = [{}]\nmethod = {}\nlength = {}  # of the moving average\ncentered = {}\noptimal = {}  # choose the weights that make the squared one-step errors smallest\nalpha_given, gamma_given = {}, {}  # the weights for the level and the trend, when given\nforecasts = {}\norigin = {}  # the period the forecasts start from; the last if None\n",
        name.replace('\n', " "),
        values.iter().map(|v| number_or_none(*v)).collect::<Vec<_>>().join(", "),
        json_text(method),
        if method == "moving-average" { settings.length.to_string() } else { "None".to_owned() },
        py_bool(method == "moving-average" && settings.centered),
        py_bool(method != "moving-average" && settings.optimal),
        number_or_none((method != "moving-average").then_some(settings.alpha)),
        number_or_none((method == "double").then_some(settings.gamma)),
        settings.forecasts,
        settings.origin.map_or_else(|| "None".to_owned(), |o| o.to_string()),
    ));
    code.push_str(CODE);
    let mut input = json!({ "method": method, "values": values, "forecasts": settings.forecasts, "origin": settings.origin });
    match method {
        "moving-average" => {
            input["length"] = json!(settings.length);
            input["centered"] = json!(settings.centered);
        }
        "double" => {
            input["optimal"] = json!(settings.optimal);
            input["alpha"] = json!(settings.alpha);
            input["gamma"] = json!(settings.gamma);
        }
        _ => {
            input["optimal"] = json!(settings.optimal);
            input["alpha"] = json!(settings.alpha);
        }
    }
    let meta = json!({ "name": name, "values": values, "decimals": data_decimals(cells.iter()) });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A result of moving average, single or double exponential smoothing, from the engine's output and
/// the builder's meta.
pub fn read_smoothing(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let method = value["method"].as_str()?;
    if !matches!(method, "moving-average" | "single" | "double") {
        return None;
    }
    let n = value["n"].as_u64()? as usize;
    let fits = value["fits"].as_array()?;
    let residuals = value["residuals"].as_array()?;
    value["mad"].as_f64()?;
    if n == 0 || fits.len() != n || residuals.len() != n {
        return None;
    }
    let name = meta["name"].as_str().unwrap_or("").to_owned();
    // The series as given, or else each fit plus its error.
    let values: Vec<Value> = match meta["values"].as_array() {
        Some(given) if given.len() == n => given.clone(),
        _ => (0..n).map(|t| fits[t].as_f64().zip(residuals[t].as_f64()).map_or(Value::Null, |(fit, e)| json!(fit + e))).collect(),
    };

    // The settings.
    let mut settings = Vec::new();
    if method == "moving-average" {
        settings.push(vec![p("smLength"), value["length"].clone()]);
    } else {
        settings.push(vec![p("smAlpha"), value["alpha"].clone()]);
        if method == "double" {
            settings.push(vec![p("smGamma"), value["gamma"].clone()]);
        }
        settings.push(vec![p("smInitial"), value["initial"].clone()]);
        if method == "double" {
            settings.push(vec![p("smInitialTrend"), value["initialTrend"].clone()]);
        }
    }
    let mut tables = vec![table(p("smSettings"), &[(p("smItem"), "text"), (p("smValue"), "sig6")], settings)];
    tables.push(table(
        p("smAccuracy"),
        &[(p("smItem"), "text"), (p("smValue"), "sig6")],
        vec![vec![p("smMape"), value["mape"].clone()], vec![p("smMad"), value["mad"].clone()], vec![p("smMsd"), value["msd"].clone()]],
    ));
    let forecasts = value["forecasts"].as_array().cloned().unwrap_or_default();
    if !forecasts.is_empty() {
        tables.push(table(
            m("smForecasts", &[("origin", json!({ "f": "count", "v": value["origin"] }))]),
            &[(p("smPeriod"), "count"), (p("smForecast"), "stat"), (p("smLower"), "stat"), (p("smUpper"), "stat")],
            forecasts.iter().map(|f| vec![f["period"].clone(), f["forecast"].clone(), f["lower"].clone(), f["upper"].clone()]).collect(),
        ));
    }
    let mut columns = vec![(p("smPeriod"), "count"), (m("smName", &[("name", json!(name))]), "data")];
    match method {
        "moving-average" => columns.push((p("smAverage"), "stat")),
        "double" => {
            columns.push((p("smLevel"), "stat"));
            columns.push((p("smTrend"), "stat"));
        }
        _ => columns.push((p("smSmoothed"), "stat")),
    }
    columns.push((p("smFit"), "stat"));
    columns.push((p("smResidual"), "stat"));
    let rows: Vec<Vec<Value>> = (0..n)
        .map(|t| {
            let mut row = vec![json!(t + 1), values[t].clone()];
            match method {
                "moving-average" => row.push(value["averages"][t].clone()),
                "double" => {
                    row.push(value["smoothed"][t].clone());
                    row.push(value["trend"][t].clone());
                }
                _ => row.push(value["smoothed"][t].clone()),
            }
            row.push(fits[t].clone());
            row.push(residuals[t].clone());
            row
        })
        .collect();
    tables.push(table(p("smPeriods"), &columns, rows));

    // The chart: the actual values, the fits, the centered averages, the forecasts and their limits.
    let xs: Vec<f64> = (1..=n).map(|t| t as f64).collect();
    let mut series = vec![
        json!({ "name": p("smActual"), "xs": xs, "ys": values, "color": 0 }),
        json!({ "name": p("smFits"), "xs": xs, "ys": fits, "color": 1 }),
    ];
    if method == "moving-average" && value["centered"] == json!(true) {
        series.push(json!({ "name": p("smAverage"), "xs": xs, "ys": value["averages"], "color": 3 }));
    }
    let mut marks = Vec::new();
    if !forecasts.is_empty() {
        let origin = value["origin"].as_f64().unwrap_or(n as f64);
        // The forecasts' line starts from the level at the origin, which the forecasts carry on.
        let level = match method {
            "moving-average" => forecasts[0]["forecast"].as_f64(),
            _ => value["smoothed"][origin as usize - 1].as_f64(),
        };
        let mut fx = vec![origin];
        let mut fy = vec![level.map_or(Value::Null, |l| json!(l))];
        let (mut lx, mut lo, mut hi) = (Vec::new(), Vec::new(), Vec::new());
        for f in &forecasts {
            fx.push(f["period"].as_f64().unwrap_or(f64::NAN));
            fy.push(f["forecast"].clone());
            lx.push(f["period"].as_f64().unwrap_or(f64::NAN));
            lo.push(f["lower"].clone());
            hi.push(f["upper"].clone());
            if let (Some(x), Some(y)) = (f["period"].as_f64(), f["forecast"].as_f64()) {
                marks.push(json!([x, y]));
            }
            if forecasts.len() == 1 {
                for bound in ["lower", "upper"] {
                    if let (Some(x), Some(y)) = (f["period"].as_f64(), f[bound].as_f64()) {
                        marks.push(json!([x, y]));
                    }
                }
            }
        }
        series.push(json!({ "name": p("smForecastLine"), "xs": fx, "ys": fy, "color": 2 }));
        series.push(json!({ "name": p("smLimits"), "xs": lx, "ys": lo, "color": 2, "dashed": true }));
        series.push(json!({ "name": "", "xs": lx, "ys": hi, "color": 2, "dashed": true }));
    }
    let title_key = match method {
        "moving-average" => "smChartMa",
        "double" => "smChartDouble",
        _ => "smChartSingle",
    };
    let mut curve = json!({
        "title": m(title_key, &[("name", json!(name))]),
        "xTitle": p("smPeriod"),
        "yTitle": m("smName", &[("name", json!(name))]),
        "series": series,
        "fitY": true,
        "key": p("smChartKey"),
    });
    if !marks.is_empty() {
        curve["marks"] = json!(marks);
    }

    let readings = crate::views::plain::smoothing::smoothing_readings(&value);
    let (plain, details) = crate::views::plain::smoothing::smoothing_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": smoothing_command(method),
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "curves": [curve],
        "readings": readings,
        "glossary": glossary(&[
            ("smGlossFit", "glossarySmFit"),
            ("smGlossMape", "glossarySmMape"),
            ("smGlossMad", "glossarySmMad"),
            ("smGlossMsd", "glossarySmMsd"),
        ]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
