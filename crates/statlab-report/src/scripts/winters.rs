//! Stat › Time Series › Winters' method (P9). The builder writes Show-code Python that smooths the
//! series as the Rust engine does (statlab-engine's `winters.rs`): the starting values, the level,
//! trend and seasonal components, the one-step fits, MAPE, MAD and MSD, and the forecasts with their
//! prediction limits, with the optional search for the weights step for step. Also the engine's
//! input, and the reader that turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, json_text, values_of};

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct WintersSettings {
    pub column: usize,
    pub length: usize,
    /// "multiplicative" or "additive".
    pub model: String,
    pub level: f64,
    pub trend: f64,
    pub seasonal: f64,
    /// Search for the weights with the least squared one-step errors instead.
    pub optimize: bool,
    pub forecasts: usize,
    /// The last row the forecasts start from, from 1; the last value if none.
    pub origin: Option<usize>,
    /// As a fraction (0.95).
    pub confidence: f64,
}

const CODE: &str = r#"
MOST_VALUES, MOST_FORECASTS = 100_000, 10_000

if model not in ("multiplicative", "additive"):
    raise ValueError("The model is multiplicative or additive.")
multiplicative = model == "multiplicative"
p = length
if p < 2:
    raise ValueError("The seasonal length must be a whole number of 2 or more.")
if not optimize and not all(0.0 <= w <= 1.0 for w in (level, trend, seasonal)):
    raise ValueError("Each weight must lie between 0 and 1.")
if not 0.0 < confidence < 1.0:
    raise ValueError("The confidence level must lie between 0 and 100%.")
if forecasts > MOST_FORECASTS:
    raise ValueError(f"Give at most {MOST_FORECASTS} forecasts.")
# The series runs to its last value; a gap before it is refused.
values = [v if v is not None and math.isfinite(v) else None for v in values]
while values and values[-1] is None:
    values.pop()
if None in values:
    raise ValueError(f"Winters' method needs a value in every row up to the last one; row {values.index(None) + 1} is empty.")
ys = values
n = len(ys)
if n > MOST_VALUES:
    raise ValueError(f"Winters' method takes at most {MOST_VALUES} values.")
if n < 2 * p:
    raise ValueError(f"Winters' method needs at least two full seasons: {2 * p} values for a seasonal length of {p}, and the column has {n}.")
if multiplicative and any(y <= 0 for y in ys):
    at = next(i for i, y in enumerate(ys) if y <= 0)
    raise ValueError(f"The multiplicative model needs every value above 0, and row {at + 1} is not; use the additive model.")
if origin is None:
    origin = n
if not 1 <= origin <= n:
    raise ValueError(f"The origin must be a row from 1 to {n}.")


def scale(x, e):
    """x·2^e, infinite where it leaves the doubles (Python's ldexp raises there)."""
    try:
        return math.ldexp(x, e)
    except OverflowError:
        return math.copysign(math.inf, x)


def div(a, b):
    """a/b as the doubles divide, ±inf or nan where b is 0 (Python raises there)."""
    if b != 0:
        return a / b
    if a == 0 or math.isnan(a):
        return math.nan
    return math.copysign(math.inf, a) * math.copysign(1.0, b)


# The work is done on (y - c)/2^k: c the first value for the additive model, 0 for the
# multiplicative one, and 2^k near the largest departure, so the digits that differ are kept.
shift = 0.0 if multiplicative else ys[0]
spread = max(abs(y - shift) for y in ys)
k = math.frexp(spread)[1] if spread != 0 and math.isfinite(spread) else 0
us = [math.ldexp(y - shift, -k) for y in ys]


def up(x):
    return scale(x, k)


def line(values):
    """The least-squares line of values on 1, ..., len: (intercept, slope)."""
    count = len(values)
    xbar = (count + 1) / 2
    ybar = math.fsum(values) / count
    sxy = math.fsum((i + 1 - xbar) * (y - ybar) for i, y in enumerate(values))
    sxx = math.fsum((i + 1 - xbar) * (i + 1 - xbar) for i in range(count))
    slope = sxy / sxx
    return ybar - slope * xbar, slope


# The starting values: the level and trend from the line through the first season, and each
# season's index the mean of the data detrended by the line through the whole series.
level0, trend0 = line(us[:p])
a0, b0 = line(us)
seasonal0 = []
for j in range(p):
    parts = []
    for t in range(j, n, p):
        fit = a0 + b0 * (t + 1)
        if multiplicative:
            if fit <= 0:
                raise ValueError("The trend line through the data falls to 0 or below, so the multiplicative "
                                 "model has no seasonal ratios; use the additive model.")
            parts.append(us[t] / fit)
        else:
            parts.append(us[t] - fit)
    seasonal0.append(math.fsum(parts) / len(parts))


def smooth(w):
    """The level, trend and seasonal components through the series, its fits and its errors in
    deseasonalized units, in the working units."""
    a, g, d = w
    lv, tr = level0, trend0
    seasonals = list(seasonal0)
    levels, trends, fits, off = [], [], [], []
    for i, y in enumerate(us):
        s = seasonals[i]
        if multiplicative:
            fit = (lv + tr) * s
            miss = abs(div(y, s) - (lv + tr))
            new_l = div(a * y, s) + (1.0 - a) * (lv + tr)
            new_s = div(d * y, new_l) + (1.0 - d) * s
        else:
            fit = lv + tr + s
            miss = abs(y - fit)
            new_l = a * (y - s) + (1.0 - a) * (lv + tr)
            new_s = d * (y - new_l) + (1.0 - d) * s
        new_t = g * (new_l - lv) + (1.0 - g) * tr
        lv, tr = new_l, new_t
        seasonals.append(new_s)
        levels.append(lv)
        trends.append(tr)
        fits.append(fit)
        off.append(miss)
    return levels, trends, seasonals, fits, off


def sse(w):
    """The sum of squared one-step errors, infinite where the smoothing runs off the doubles."""
    a, g, d = w
    lv, tr = level0, trend0
    seasonals = list(seasonal0)  # the latest component of each season, S_{t-p} at slot t mod p
    slot = 0
    total = 0.0
    for y in us:
        s = seasonals[slot]
        if multiplicative:
            fit = (lv + tr) * s
            new_l = div(a * y, s) + (1.0 - a) * (lv + tr)
            new_s = div(d * y, new_l) + (1.0 - d) * s
        else:
            fit = lv + tr + s
            new_l = a * (y - s) + (1.0 - a) * (lv + tr)
            new_s = d * (y - new_l) + (1.0 - d) * s
        tr = g * (new_l - lv) + (1.0 - g) * tr
        lv = new_l
        seasonals[slot] = new_s
        slot = 0 if slot + 1 == p else slot + 1
        e = y - fit
        total += e * e
    return total if math.isfinite(total) else math.inf


# A value with its gradient and Hessian in the three weights (alpha, gamma, delta): a tuple
# (v, [g0, g1, g2], [h00, h01, h02, h11, h12, h22]), the Hessian's upper triangle.
PAIRS = [(0, 0), (0, 1), (0, 2), (1, 1), (1, 2), (2, 2)]


def d_const(v):
    return (v, [0.0, 0.0, 0.0], [0.0] * 6)


def d_var(v, i):
    g = [0.0, 0.0, 0.0]
    g[i] = 1.0
    return (v, g, [0.0] * 6)


def d_add(x, o):
    return (x[0] + o[0], [x[1][i] + o[1][i] for i in range(3)], [x[2][k] + o[2][k] for k in range(6)])


def d_sub(x, o):
    return (x[0] - o[0], [x[1][i] - o[1][i] for i in range(3)], [x[2][k] - o[2][k] for k in range(6)])


def d_from(x, c):
    """The number c less x."""
    return (c - x[0], [-v for v in x[1]], [-v for v in x[2]])


def d_mul(x, o):
    h = [x[2][k] * o[0] + x[1][i] * o[1][j] + x[1][j] * o[1][i] + x[0] * o[2][k] for k, (i, j) in enumerate(PAIRS)]
    return (x[0] * o[0], [x[1][i] * o[0] + x[0] * o[1][i] for i in range(3)], h)


def d_times(x, c):
    return (x[0] * c, [v * c for v in x[1]], [v * c for v in x[2]])


def d_recip(x):
    r = div(1.0, x[0])
    r2 = r * r
    r3 = r2 * r
    h = [2.0 * x[1][i] * x[1][j] * r3 - x[2][k] * r2 for k, (i, j) in enumerate(PAIRS)]
    return (r, [-v * r2 for v in x[1]], h)


def sse_derivatives(w):
    """The sum of squared one-step errors with its gradient and Hessian in the weights, None where
    the smoothing runs off the doubles."""
    a, g, d = d_var(w[0], 0), d_var(w[1], 1), d_var(w[2], 2)
    one_a, one_g, one_d = d_from(a, 1.0), d_from(g, 1.0), d_from(d, 1.0)
    lv, tr = d_const(level0), d_const(trend0)
    seasonals = [d_const(x) for x in seasonal0]
    total = d_const(0.0)
    slot = 0
    for y in us:
        s = seasonals[slot]
        lt = d_add(lv, tr)
        if multiplicative:
            fit = d_mul(lt, s)
            new_l = d_add(d_mul(d_times(a, y), d_recip(s)), d_mul(one_a, lt))
            new_s = d_add(d_mul(d_times(d, y), d_recip(new_l)), d_mul(one_d, s))
        else:
            fit = d_add(lt, s)
            new_l = d_add(d_mul(a, d_from(s, y)), d_mul(one_a, lt))
            new_s = d_add(d_mul(d, d_from(new_l, y)), d_mul(one_d, s))
        tr = d_add(d_mul(g, d_sub(new_l, lv)), d_mul(one_g, tr))
        lv = new_l
        seasonals[slot] = new_s
        slot = 0 if slot + 1 == p else slot + 1
        e = d_from(fit, y)
        total = d_add(total, d_mul(e, e))
    if all(math.isfinite(v) for v in [total[0]] + total[1] + total[2]):
        return total
    return None


def free_mask(x, g):
    """The weights a step may move: one at 0 with the sum rising inward, or at 1 with the sum
    falling outward, is held there."""
    return [not ((x[i] <= 0.0 and g[i] > 0.0) or (x[i] >= 1.0 and g[i] < 0.0)) for i in range(3)]


def free_norm(x, g):
    free = free_mask(x, g)
    return math.sqrt(sum(g[i] * g[i] for i in range(3) if free[i]))


def cholesky(index, h, mu):
    """The Cholesky factor of the free weights' Hessian plus mu on its diagonal; None where that
    matrix is not positive definite."""
    def at(i, j):
        i, j = min(i, j), max(i, j)
        v = h[PAIRS.index((i, j))]
        return v + mu if i == j else v

    c = [[0.0] * 3 for _ in range(3)]
    for r in range(len(index)):
        for q in range(r + 1):
            total = at(index[r], index[q])
            for m in range(q):
                total -= c[r][m] * c[q][m]
            if r == q:
                if not (total > 0.0 and math.isfinite(total)):
                    return None
                c[r][r] = math.sqrt(total)
            else:
                c[r][q] = total / c[q][q]
    return c


def newton_step(free, g, h):
    """Newton's step over the free weights, -(H + mu I)^-1 g, mu 0 where their Hessian H is
    positive definite, else the smallest of 1e-8, 1e-7, ... times its largest entry that makes it so."""
    index = [i for i in range(3) if free[i]]
    if not index or all(g[i] == 0.0 for i in index):
        return None
    top = max([0.0] + [abs(v) for v in h])
    c = cholesky(index, h, 0.0)
    mu = 1e-8 * top
    while c is None and mu > 0.0 and mu <= 1e8 * top:
        c = cholesky(index, h, mu)
        mu *= 10.0
    if c is None:
        return None
    k = len(index)
    z = [0.0] * 3
    for r in range(k):
        total = -g[index[r]]
        for m in range(r):
            total -= c[r][m] * z[m]
        z[r] = total / c[r][r]
    sol = [0.0] * 3
    for r in reversed(range(k)):
        total = z[r]
        for m in range(r + 1, k):
            total -= c[m][r] * sol[m]
        sol[r] = total / c[r][r]
    step = [0.0] * 3
    for r, i in enumerate(index):
        step[i] = sol[r]
    return step if all(math.isfinite(v) for v in step) else None


def gradient_step(free, g):
    """A step down the gradient over the free weights, a quarter of the cube long."""
    gf = [g[i] if free[i] else 0.0 for i in range(3)]
    top = max(abs(gf[0]), abs(gf[1]), abs(gf[2]))
    if top > 0.0 and math.isfinite(top):
        return [-0.25 * v / top for v in gf]
    return None


def newton_box(x):
    """Newton's method within [0, 1]^3 from x: Newton's step over the weights free to move, or down
    the gradient, halved until the sum falls; it stops where neither lowers it."""
    x = list(x)
    f = sse(x)
    d = sse_derivatives(x)
    if d is None:
        return x, f
    for _ in range(100):
        free = free_mask(x, d[1])
        norm = free_norm(x, d[1])
        moved = None
        for direction in (newton_step(free, d[1], d[2]), gradient_step(free, d[1])):
            if direction is None:
                continue
            step = 1.0
            for _ in range(40):
                xn = [min(max(x[i] + step * direction[i], 0.0), 1.0) for i in range(3)]
                if xn == x:
                    break
                fn = sse(xn)
                # A step is taken when the sum falls, or when it holds within rounding and the
                # gradient shrinks, so the last steps of Newton's method still land on the least.
                if fn < f:
                    dn = sse_derivatives(xn)
                    if dn is not None:
                        moved = (xn, fn, dn)
                        break
                elif fn <= f + 8.0 * EPS * abs(f):
                    dn = sse_derivatives(xn)
                    if dn is not None and free_norm(xn, dn[1]) < norm:
                        moved = (xn, fn, dn)
                        break
                step /= 2.0
            if moved is not None:
                break
        if moved is None:
            break
        xn, fn, dn = moved
        change = max(abs(xn[i] - x[i]) for i in range(3))
        x, f, d = xn, fn, dn
        if change <= 1e-15:
            break
    return x, f


EPS = 2.0 ** -52

if optimize:
    # A grid of step 0.1, then Newton's method from its two best points and the best on each face.
    grid = [[a / 10, g / 10, d / 10] for a in range(11) for g in range(11) for d in range(11)]
    grid = sorted(((w, sse(w)) for w in grid), key=lambda item: item[1])
    starts = [w for w, _ in grid[:2]]
    for i in range(3):
        for end in (0.0, 1.0):
            w = next((w for w, _ in grid if w[i] == end), None)
            if w is not None and w not in starts:
                starts.append(w)
    found = None
    for start in starts:
        trial = newton_box(start)
        if found is None or trial[1] < found[1]:
            found = trial
    weights = found[0]
    # With alpha at 0 the level never follows the data and the trend never changes: gamma has no effect.
    if weights[0] == 0.0:
        weights[1] = 0.0
else:
    weights = [level, trend, seasonal]

levels, trends, seasonals, fits, off = smooth(weights)
errors = [y - f for y, f in zip(us, fits)]
if not all(math.isfinite(x) for x in levels + trends + seasonals + fits):
    raise ValueError("The smoothing ran past the numbers a computer can hold; check the data or use the additive model.")


def finite(x):
    return x if math.isfinite(x) else None


def seasonal_out(x):
    return x if multiplicative else up(x)


residuals = [up(e) for e in errors]
ratios = [abs(e / y) for e, y in zip(residuals, ys) if y != 0]
mape = finite(100.0 * math.fsum(ratios) / len(ratios)) if ratios else None
mad = up(math.fsum(abs(e) for e in errors) / n)
msd = scale(math.fsum(e * e for e in errors) / n, 2 * k)

# The forecasts from the origin, within Brown's prediction limits.
level_o, trend_o = levels[origin - 1], trends[origin - 1]
latest = [seasonals[origin + j] for j in range(p)]
delta_w = math.fsum(off[:origin]) / origin
theta = max(0.0, *weights)
z = NormalDist().inv_cdf(1 - (1 - confidence) / 2)


def d_m(m):
    nu = 1.0 - theta
    c = theta / ((1.0 + nu) * (1.0 + nu) * (1.0 + nu))
    base = 1.0 + 4.0 * nu + 5.0 * nu * nu
    top = 1.0 + c * (base + 2.0 * theta * (1.0 + 3.0 * nu) * m + 2.0 * theta * theta * m * m)
    bottom = 1.0 + c * (base + 2.0 * theta * (1.0 + 3.0 * nu) + 2.0 * theta * theta)
    return 1.25 * math.sqrt(top / bottom)


forecast_rows = []
for m in range(1, forecasts + 1):
    season = latest[(m - 1) % p]
    ahead = level_o + m * trend_o
    f = up(ahead * season) if multiplicative else up(ahead + season) + shift
    e = z * d_m(m) * up(delta_w)
    forecast_rows.append({"period": origin + m, "forecast": finite(f), "lower": finite(f - e), "upper": finite(f + e)})
final_seasonal = [0.0] * p
for j, x in enumerate(latest):
    final_seasonal[(origin + j) % p] = seasonal_out(x)

result = {
    "n": n, "length": p, "model": model, "optimized": optimize,
    "weights": {"level": weights[0], "trend": weights[1], "seasonal": weights[2]},
    "initial": {"level": up(level0) + shift, "trend": up(trend0), "seasonal": [seasonal_out(x) for x in seasonal0]},
    "level": [up(x) + shift for x in levels],
    "trend": [up(x) for x in trends],
    "seasonal": [seasonal_out(x) for x in seasonals[p:]],
    "smooth": [finite(up(levels[i] * seasonals[p + i]) if multiplicative else up(levels[i] + seasonals[p + i]) + shift)
               for i in range(n)],
    "fits": [up(x) + shift for x in fits],
    "residuals": residuals,
    "accuracy": {"mape": mape, "mad": finite(mad), "msd": finite(msd)},
    "origin": origin, "deltaW": finite(up(delta_w)), "z": z, "confidence": confidence,
    "final": {"level": up(level_o) + shift, "trend": up(trend_o), "seasonal": final_seasonal},
    "forecasts": forecast_rows,
}


def shown(x):
    return "none" if x is None else f"{x:.6g}"


print(f"Weights {shown(weights[0])}, {shown(weights[1])}, {shown(weights[2])}; "
      f"MAPE {shown(mape)}, MAD {shown(finite(mad))}, MSD {shown(finite(msd))}")
for row in forecast_rows:
    print(f"Period {row['period']}: {shown(row['forecast'])} ({shown(row['lower'])} to {shown(row['upper'])})")
"#;

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

/// The run of Winters' method: its Python, its meta and the engine's input.
pub fn winters_script(worksheet: &Worksheet, settings: &WintersSettings) -> Result<Built, String> {
    let cells = values_of(worksheet, settings.column);
    let values: Vec<Option<f64>> = cells.iter().map(finite).collect();
    let name = variable_name(worksheet, settings.column);
    let lines: Vec<String> =
        values.chunks(10).map(|chunk| chunk.iter().map(|v| number_or_none(*v)).collect::<Vec<_>>().join(", ")).collect();
    let mut code = format!(
        "# Winters' method, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3.\nimport math\nfrom statistics import NormalDist\n\n# {name}, in time order (None where a value is missing).\nvalues = [\n    {}\n]\n",
        lines.join(",\n    "),
    );
    code.push_str(&format!(
        "length = {}  # the seasonal length\nmodel = {}\nlevel, trend, seasonal = {}, {}, {}  # the weights\noptimize = {}  # search for the weights with the least squared one-step errors instead\nforecasts = {}\norigin = {}  # the last row the forecasts start from (None: the last value)\nconfidence = {}\n",
        settings.length,
        json_text(&settings.model),
        js::number_to_string(settings.level),
        js::number_to_string(settings.trend),
        js::number_to_string(settings.seasonal),
        if settings.optimize { "True" } else { "False" },
        settings.forecasts,
        settings.origin.map_or_else(|| "None".to_owned(), |o| o.to_string()),
        js::number_to_string(settings.confidence),
    ));
    code.push_str(CODE);
    let input = json!({
        "values": values,
        "length": settings.length,
        "model": settings.model,
        "level": settings.level,
        "trend": settings.trend,
        "seasonal": settings.seasonal,
        "optimize": settings.optimize,
        "forecasts": settings.forecasts,
        "origin": settings.origin,
        "confidence": settings.confidence,
    });
    let meta = json!({ "name": name, "decimals": data_decimals(cells.iter()) });
    Ok(Built { script: PythonScript { code, packages: Vec::new() }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn numbers(value: &Value) -> Vec<Value> {
    value.as_array().cloned().unwrap_or_default()
}

/// Winters' method's result, from the engine's output and the builder's meta.
pub fn read_winters(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let n = value["n"].as_u64()? as usize;
    value["weights"]["level"].as_f64()?;
    let multiplicative = value["model"] == json!("multiplicative");
    let name = m("testText", &[("text", json!(meta["name"].as_str().unwrap_or("")))]);
    let (level, trend, seasonal) = (numbers(&value["level"]), numbers(&value["trend"]), numbers(&value["seasonal"]));
    let (smooth, fits, residuals) = (numbers(&value["smooth"]), numbers(&value["fits"]), numbers(&value["residuals"]));
    if [&level, &trend, &seasonal, &smooth, &fits, &residuals].iter().any(|list| list.len() != n) {
        return None;
    }
    let data: Vec<Value> = fits.iter().zip(&residuals).map(|(f, e)| Some(json!(f.as_f64()? + e.as_f64()?))).collect::<Option<Vec<_>>>()?;
    let w = &value["weights"];
    let acc = &value["accuracy"];
    let mut tables = Vec::new();
    tables.push(table(
        p(if value["optimized"] == json!(true) { "winWeightsOptimized" } else { "winWeights" }),
        &[(p("winItem"), "text"), (p("winValue"), "sig6")],
        vec![
            vec![p("winLevel"), w["level"].clone()],
            vec![p("winTrend"), w["trend"].clone()],
            vec![p("winSeasonal"), w["seasonal"].clone()],
        ],
    ));
    tables.push(table(
        p("winAccuracy"),
        &[(p("winMeasure"), "text"), (p("winValue"), "sig6")],
        vec![
            vec![m("testText", &[("text", json!("MAPE"))]), acc["mape"].clone()],
            vec![m("testText", &[("text", json!("MAD"))]), acc["mad"].clone()],
            vec![m("testText", &[("text", json!("MSD"))]), acc["msd"].clone()],
        ],
    ));
    let initial = &value["initial"];
    let mut start = vec![vec![p("winStartLevel"), initial["level"].clone()], vec![p("winStartTrend"), initial["trend"].clone()]];
    for (j, s) in numbers(&initial["seasonal"]).into_iter().enumerate() {
        start.push(vec![m("winStartSeason", &[("season", crate::views::plain::num("count", (j + 1) as f64))]), s]);
    }
    tables.push(table(
        p(if multiplicative { "winStartMult" } else { "winStartAdd" }),
        &[(p("winItem"), "text"), (p("winValue"), "sig6")],
        start,
    ));
    let forecasts = numbers(&value["forecasts"]);
    if !forecasts.is_empty() {
        let rows =
            forecasts.iter().map(|f| vec![f["period"].clone(), f["forecast"].clone(), f["lower"].clone(), f["upper"].clone()]).collect();
        tables.push(table(
            m(
                "winForecasts",
                &[
                    ("origin", crate::views::plain::num("count", value["origin"].as_f64().unwrap_or(0.0))),
                    ("level", crate::views::plain::num("percent", value["confidence"].as_f64().unwrap_or(0.95))),
                ],
            ),
            &[(p("winPeriod"), "count"), (p("winForecast"), "stat"), (p("winLower"), "stat"), (p("winUpper"), "stat")],
            rows,
        ));
    }
    let rows = (0..n)
        .map(|i| {
            vec![
                json!(i + 1),
                data[i].clone(),
                smooth[i].clone(),
                level[i].clone(),
                trend[i].clone(),
                seasonal[i].clone(),
                fits[i].clone(),
                residuals[i].clone(),
            ]
        })
        .collect();
    tables.push(table(
        p("winPeriods"),
        &[
            (p("winPeriod"), "count"),
            (name.clone(), "data"),
            (p("winSmooth"), "stat"),
            (p("winLevel"), "stat"),
            (p("winTrend"), "stat"),
            (p("winSeasonal"), "stat"),
            (p("winFit"), "stat"),
            (p("winError"), "stat"),
        ],
        rows,
    ));

    // The data, the fits and the forecasts with their limits.
    let xs: Vec<Value> = (1..=n).map(|t| json!(t)).collect();
    let mut series = vec![
        json!({ "name": name.clone(), "xs": xs, "ys": data, "color": 0 }),
        json!({ "name": p("winFits"), "xs": xs, "ys": fits, "dashed": true, "color": 1 }),
    ];
    if !forecasts.is_empty() {
        let periods: Vec<Value> = forecasts.iter().map(|f| f["period"].clone()).collect();
        let column = |key: &str| forecasts.iter().map(|f| f[key].clone()).collect::<Vec<_>>();
        series.push(json!({ "name": p("winForecastsLine"), "xs": periods, "ys": column("forecast"), "color": 2 }));
        series.push(json!({ "name": p("winLowerLine"), "xs": periods, "ys": column("lower"), "dashed": true, "color": 3 }));
        series.push(json!({ "name": p("winUpperLine"), "xs": periods, "ys": column("upper"), "dashed": true, "color": 3 }));
    }
    let curve = json!({
        "title": m("winPlotTitle", &[("name", name.clone())]),
        "xTitle": p("winPeriod"),
        "yTitle": name,
        "series": series,
        "marks": [],
        "fitY": true,
        "key": p("winPlotKey"),
    });

    let readings = crate::views::plain::winters::winters_readings(&meta, &value);
    let (plain, details) = crate::views::plain::winters::winters_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.time-series.winters",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"].as_u64().unwrap_or(2),
        "tables": tables,
        "curves": [curve],
        "readings": readings,
        "glossary": glossary(&[
            ("winTermMethod", "glossaryWinMethod"),
            ("winTermWeight", "glossaryWinWeight"),
            ("winTermSeasonal", "glossaryWinSeasonal"),
            ("winTermAccuracy", "glossaryWinAccuracy"),
            ("winTermLimits", "glossaryWinLimits"),
        ]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
