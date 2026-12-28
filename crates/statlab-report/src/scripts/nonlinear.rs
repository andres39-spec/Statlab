//! Stat › Regression › Nonlinear regression (P11): what a curve's formula names (its predictors and
//! its parameters), starting values found from the data where the user gives none, the Show-code
//! Python that fits the same curve in NumPy with the derivatives written out, the same data for the
//! engine (statlab-engine's `nonlinear.rs`), and the reader that turns the engine's output into a
//! "test" result: the estimates with their intervals and correlations, the model summary, the lack
//! of fit, the predictions, the unusual observations and the fitted curve with its bands.

use serde_json::{Value, json};
use statlab_core::curve_fit::CurveProblem;
use statlab_core::curves::{MOST_SEARCHED, Positive, Role, curve, starting_values};
use statlab_core::expression::{Expression, ExpressionErrorCode, Formula, MOST_PARAMETERS, Style, Term, quoted};
use statlab_data::js;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, json_texts, py_bool, values_of};
use crate::views::plain::nonlinear::{curve_name, meaning, nonlinear_story};

/// The most predictors a curve takes, and the most starting points the engine is given.
pub const MOST_PREDICTORS: usize = 10;
const MOST_STARTS: usize = 4;

/// What the user asks of one parameter; what is left out StatLab finds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurveParameter {
    pub name: String,
    /// Its starting value, or the value it is locked at.
    pub start: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub locked: bool,
}

/// The settings of a nonlinear regression as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct NonlinearSettings {
    pub response: usize,
    pub predictors: Vec<usize>,
    /// A curve of `statlab_core::curves`, or "own" for `formula`.
    pub curve: String,
    pub formula: String,
    pub parameters: Vec<CurveParameter>,
    /// "gauss-newton" or "levenberg-marquardt".
    pub method: String,
    /// Values of the only predictor to predict the response at.
    pub predict: Vec<f64>,
    /// Predict the rows that have every predictor but no response.
    pub predict_rows: bool,
    /// The confidence level, a fraction.
    pub level: f64,
    pub show_ci: bool,
    pub show_pi: bool,
    pub residuals: bool,
}

/// A curve's formula read against the worksheet's columns.
#[derive(Clone, Debug)]
pub struct CurveRead {
    pub formula: String,
    pub expression: Expression,
    /// The names each predictor goes by.
    pub aliases: Vec<Vec<String>>,
    /// What each parameter is like, for a curve of the catalog.
    pub roles: Option<&'static [Role]>,
    pub positive: Positive,
}

/// A formula read, or why it could not be as a sentence.
fn read_formula(text: &str) -> Result<Formula, String> {
    use ExpressionErrorCode::*;
    let error = match Formula::parse(text) {
        Ok(formula) => return Ok(formula),
        Err(error) => error,
    };
    Err(match error.code {
        Empty => "Type the curve's formula, such as a*(1 - exp(-b*x)).".to_owned(),
        Unexpected => format!("The curve's formula cannot be read at character {}: {}.", error.place, error.detail),
        UnexpectedEnd => "The curve's formula stops before it is complete.".to_owned(),
        Unclosed => "A parenthesis of the curve's formula is never closed.".to_owned(),
        Unterminated => "A quoted name in the curve's formula is never closed.".to_owned(),
        UnknownFunction => format!(
            "The curve's formula calls {}, which is not a function it can use: exp, ln, log10, sqrt, abs, sin, cos, tan, asin, acos, atan, sinh, cosh and tanh are.",
            error.detail
        ),
        Arguments => format!("In the curve's formula, {} takes one number.", error.detail),
        TooComplex => "The curve's formula is too long.".to_owned(),
    })
}

/// A formula with the predictors' columns named in it, by their names, by C1, C2… or, for a single
/// predictor, as x; every other name is a parameter.
pub fn read_curve(worksheet: &Worksheet, response: usize, predictors: &[usize], id: &str, formula: &str) -> Result<CurveRead, String> {
    let catalog = curve(id);
    if catalog.is_none() && id != "own" {
        return Err(format!("Unknown curve: {id}."));
    }
    if catalog.is_some() && predictors.len() != 1 {
        return Err("This curve takes exactly one predictor.".to_owned());
    }
    if predictors.is_empty() || predictors.len() > MOST_PREDICTORS {
        return Err(format!("Choose from 1 to {MOST_PREDICTORS} predictors."));
    }
    if predictors.contains(&response) {
        return Err("The response cannot be one of the predictors.".to_owned());
    }
    let aliases: Vec<Vec<String>> = predictors
        .iter()
        .map(|&column| {
            let mut names = vec![variable_name(worksheet, column), format!("C{}", column + 1)];
            if predictors.len() == 1 {
                names.push("x".to_owned());
            }
            names
        })
        .collect();
    let formula = catalog.map_or(formula.trim(), |curve| curve.formula).to_owned();
    let parsed = read_formula(&formula)?;
    let expression = parsed.bind(&aliases);
    if catalog.is_none() {
        // A name that is a column's, but not a predictor's, was meant as one.
        let same = |a: &str, b: &str| a.to_lowercase() == b.to_lowercase();
        for name in &expression.parameters {
            let own = (0..worksheet.columns.len()).find(|&column| {
                same(name, &format!("C{}", column + 1)) || (name.chars().count() > 2 && same(name, &variable_name(worksheet, column)))
            });
            match own {
                Some(column) if column == response => {
                    return Err(format!("The curve's formula names the response, {name}: write only what the response equals."));
                }
                Some(_) => {
                    return Err(format!(
                        "The curve's formula names the column {name}, which is not one of the predictors: choose it as one, or give the parameter another name."
                    ));
                }
                None => {}
            }
        }
        if let Some(unused) = (0..predictors.len()).find(|&k| !expression.uses(k)) {
            return Err(format!(
                "The curve's formula does not use the predictor {}: write it in the formula, or leave it out of the predictors.",
                variable_name(worksheet, predictors[unused])
            ));
        }
    }
    if expression.parameters.is_empty() {
        return Err("The curve's formula has no parameter to fit: any name that is not a predictor is one, such as a in a*x.".to_owned());
    }
    if expression.parameters.len() > MOST_PARAMETERS {
        return Err(format!("A curve takes at most {MOST_PARAMETERS} parameters; this one has {}.", expression.parameters.len()));
    }
    Ok(CurveRead {
        formula,
        expression,
        aliases,
        roles: catalog.map(|curve| curve.roles),
        positive: catalog.map_or(Positive::No, |curve| curve.positive),
    })
}

/// Whether two names are the same parameter: θ1 may be typed theta1.
pub fn same_parameter(a: &str, b: &str) -> bool {
    let plain = |name: &str| name.trim().to_lowercase().replace("theta", "θ");
    plain(a) == plain(b)
}

const SCRIPT: &str = r#"
n, p = len(y), len(names)
lower = np.array([-np.inf if v is None else v for v in lower], float)
upper = np.array([np.inf if v is None else v for v in upper], float)
start = np.array(start, float)
if n <= sum(not own for own in locked):
    raise ValueError("The curve needs more rows than parameters to fit.")
if min(y) == max(y):
    raise ValueError("The response is the same in every row: there is no curve to fit.")
if all(locked):
    raise ValueError("Every parameter is locked: leave at least one free to be fitted.")
if any(low >= high for low, high in zip(lower, upper)):
    raise ValueError("The limits of a parameter leave it no value.")
if max(np.abs(x).max(), np.abs(y).max()) > 1e150 or np.abs(y).max() < 1e-140:
    raise ValueError("The values are too large or too small to fit a curve to.")
lower[locked], upper[locked] = start[locked], start[locked]


def model(t, x=x):
    """The curve and its derivatives (a column each), with 0 times an infinite slope as 0."""
    with np.errstate(all="ignore"):
        f, J = curve(t, x)
        f = f * np.ones(x.shape[1])
        J = np.column_stack([d * np.ones(x.shape[1]) for d in J])
        J = np.where(np.isnan(J) & np.isfinite(f)[:, None], 0.0, J)
    return f, J


def errors(t):
    """The residuals, their sum of squares and the derivatives; None where the curve has no value."""
    f, J = model(t)
    e = y - f
    return (e, e @ e, J) if np.isfinite(e).all() and np.isfinite(J).all() else None


def solve(J, e, damping=0.0):
    """The least-squares step of e on J's columns, each scaled to length 1, with Marquardt's damping."""
    size = np.sqrt((J * J).sum(axis=0))
    if not (size > 0).all():
        return None
    A, b = J / size, e
    if damping > 0:
        A, b = np.vstack([A, math.sqrt(damping) * np.eye(len(size))]), np.concatenate([e, np.zeros(len(size))])
    return np.linalg.lstsq(A, b, rcond=1e-15)[0] / size


def moving(t, e, J):
    """The parameters that may move: not locked, nor at a limit the sum of squares falls beyond."""
    g = J.T @ e
    return np.flatnonzero((lower < upper) & ~((t <= lower) & (g <= 0)) & ~((t >= upper) & (g >= 0)))


def settle(t):
    """The parameters that enter linearly, fitted with the others as they are."""
    own = np.flatnonzero(linear & (lower < upper))
    now = errors(t)
    if now is None or len(own) == 0:
        return t
    step = solve(now[2][:, own], now[0])
    if step is None:
        return t
    t = t.copy()
    t[own] += step
    return np.clip(t, lower, upper)


def search(t, marquardt, project=False, most=None):
    """Gauss and Newton's steps, halved while they do not lower the sum of squares, or Marquardt's,
    damped by each parameter's own curvature; with `project`, the linear parameters fitted anew after each."""
    most = most or min(max(2000000 // (n * (p + 1)), 300), 20000)
    t = np.clip(t, lower, upper)
    t = settle(t) if project else t
    now = errors(t)
    if now is None:
        return None
    damping, steps = 1e-3, 0
    while steps < most:
        e, sse, J = now
        own = moving(t, e, J)
        newton = solve(J[:, own], e) if len(own) else None
        if len(own) == 0 or sse == 0:
            break
        if newton is not None:
            along = ((J[:, own] @ newton) ** 2).sum()
            if along / len(own) <= 1e-18 * max(sse - along, 0) / max(n - len(own), 1):
                break
        steps += 1
        for tries in range(42):
            step = newton * 0.5**tries if not marquardt and newton is not None else solve(J[:, own], e, damping)
            if step is None or tries > 40 or damping > 1e20:
                return t, sse, steps
            trial = t.copy()
            trial[own] += step
            trial = np.clip(trial, lower, upper)
            trial = settle(trial) if project else trial
            if (trial == t).all():
                return t, sse, steps
            there = errors(trial)
            if there is not None and there[1] < sse:
                t, now, damping = trial, there, max(damping / 10, 1e-14)
                break
            damping *= 10
    return t, now[1], steps


def second(t, own):
    """Half the second derivatives of the sum of squares, by central differences of its first."""
    e, sse, J = errors(t)
    size = np.sqrt((J[:, own] ** 2).sum(axis=0))
    H = np.empty((len(own), len(own)))
    for j, k in enumerate(own):
        h = max(1e-4 * math.sqrt(sse / n) / size[j], 1e-9 * abs(t[k]))
        up, down = t.copy(), t.copy()
        up[k] += h
        down[k] -= h
        a, b = errors(up), errors(down)
        if a is None or b is None:
            return None
        H[:, j] = -(a[2][:, own].T @ a[0] - b[2][:, own].T @ b[0]) / (up[k] - down[k])
    return (H + H.T) / 2 / np.outer(size, size), size


def finish(t):
    """Newton's method from a search's end, and whether it is a minimum: flat, and curving up every way."""
    before = math.inf
    for _ in range(60):
        now = errors(t)
        own = moving(t, now[0], now[2]) if now else []
        if now is None or len(own) == 0 or now[1] <= rounding:
            break
        bent = second(t, own)
        if bent is None or np.linalg.eigvalsh(bent[0])[0] <= 0:
            break
        H, size = bent
        step = np.linalg.solve(H, now[2][:, own].T @ now[0] / size)
        far = math.sqrt(step @ step / now[1])
        if far >= before / 2 and far < 1e-6:
            break
        before = far
        trial = t.copy()
        trial[own] += step / size
        if errors(np.clip(trial, lower, upper)) is None:
            break
        t = np.clip(trial, lower, upper)
    now = errors(t)
    if now is None:
        return "undefined"
    e, sse, J = now
    own = moving(t, e, J)
    if len(own):
        # A column nearly a mix of the ones before it cannot be told from them.
        size = np.sqrt((J[:, own] ** 2).sum(axis=0))
        if (size == 0).any() or (np.abs(np.diag(np.linalg.qr(J[:, own] / np.where(size > 0, size, 1))[1])) < 1e-9).any():
            return "aliased"
        if sse > rounding:
            along = ((J[:, own] @ solve(J[:, own], e)) ** 2).sum()
            bent = second(t, own)
            flat = math.sqrt(along / len(own) / (max(sse - along, 0) / max(n - len(own), 1)))
            if flat > 1e-6 or bent is None or np.linalg.eigvalsh(bent[0])[0] <= 0:
                return "unsettled"
    return t, 0.0 if sse <= rounding else sse, own


# From the starting values by the method asked for; else by the other, else with the parameters
# that enter linearly fitted first, else from the other starting points.
rounding = 64 * 2.0**-104 * n * np.abs(y).max() ** 2  # a sum of squares this small is rounding
attempts = [(start, marquardt, False, "start"), (start, not marquardt, False, "other")]
if linear.any():
    attempts += [(start, True, True, "linear"), (start, False, True, "linear")]
attempts += [(np.array(point, float), True, True, "own") for point in others]
fit, why, iterations, last = None, "undefined", 0, None
for point, own, project, route in attempts:
    end = search(point, own, project)
    if end is None:
        continue
    iterations += end[2]
    found = finish(end[0])
    if not isinstance(found, str):
        fit, last = found, (route, "levenberg-marquardt" if own else "gauss-newton")
        break
    why = why if why == "aliased" else found
if fit is None:
    raise ValueError({
        "undefined": "The curve has no value in at least one row at its starting values.",
        "aliased": "The data cannot tell some of these parameters apart.",
        "unsettled": "The search did not settle on a least sum of squares.",
    }[why])

# A lower sum of squares from another starting point is taken, or told.
elsewhere = None
for point in others:
    least = elsewhere[1] if elsewhere else fit[1]
    end = search(np.array(point, float), True, True, most=200)
    if end is not None and end[1] < least * (1 - 1e-6):
        found = finish(end[0])
        if not isinstance(found, str) and found[1] < least * (1 - 1e-6):
            elsewhere = found
if best and elsewhere:
    fit, last, elsewhere = elsewhere, ("own", "levenberg-marquardt"), None

# S, the standard errors and the correlations, from the curve's derivatives at the estimates.
theta, sse, free = fit
e, _, J = errors(theta)
df = n - sum(not own for own in locked)
mse = sse / df
s = math.sqrt(mse)
t_value = stats.t.ppf((1 + confidence) / 2, df)
size = np.sqrt((J[:, free] ** 2).sum(axis=0))
Q, R = np.linalg.qr(J[:, free] / size)
root = np.linalg.solve(R, np.eye(len(free)))  # (J'J)^-1 is root root', in units of the columns' sizes
spread = np.sqrt((root**2).sum(axis=1))
se = s * spread / size
correlations = (root @ root.T) / np.outer(spread, spread)
np.fill_diagonal(correlations, 1.0)


def profile_limit(k, side):
    """Where the least sum of squares with parameter k held there is SSE + t^2 S^2; None if it never is."""
    global lower, upper
    target, kept = sse + t_value**2 * mse, (lower, upper)
    at, half = list(free).index(k), t_value * se[list(free).index(k)]
    drift = correlations[at] * spread / size / (spread[at] / size[at])
    near = {"t": theta}
    edge = lower[k] if side < 0 else upper[k]

    def rise(value):
        """How far the least sum of squares with it held at the value is above the target, as roots."""
        global lower, upper
        lower, upper = kept[0].copy(), kept[1].copy()
        lower[k] = upper[k] = value
        t = near["t"].copy()
        t[free] += drift * (value - t[k])
        t[k] = value
        ends = [end for end in (search(t, True, most=200), search(near["t"], True, most=200)) if end is not None]
        lower, upper = kept
        if not ends:
            return math.inf
        end = min(ends, key=lambda end: end[1])
        near["t"] = end[0]
        return math.sqrt(max(end[1] - sse, 0)) - math.sqrt(target - sse)

    inner, distance = theta[k], half / 8
    while True:
        value = theta[k] + side * distance
        value = max(value, edge) if side < 0 else min(value, edge)
        if rise(value) >= 0:
            break
        if value == edge or distance > 1e6 * (half + abs(theta[k])):
            return None
        inner, distance = value, distance * 1.25
    ends = sorted([inner, value])
    return brentq(rise, *ends, xtol=1e-14 * half, rtol=4 * 2.0**-52, maxiter=200)


parameters = []
for k in range(p):
    own = {"name": names[k], "start": start[k], "estimate": theta[k], "locked": bool(locked[k]),
           "atLimit": 0 if locked[k] or k in free else -1 if theta[k] <= lower[k] else 1}
    if k in free:
        error = se[list(free).index(k)]
        own.update(se=error, waldLower=theta[k] - t_value * error, waldUpper=theta[k] + t_value * error)
        own.update(lower=theta[k] if s == 0 else profile_limit(k, -1), upper=theta[k] if s == 0 else profile_limit(k, 1))
    else:
        own.update(se=None, waldLower=None, waldUpper=None, lower=None, upper=None)
    parameters.append(own)

# The lack of fit against the repeated settings.
settings = {}
for i in range(n):
    settings.setdefault(tuple(x[:, i] + 0.0), []).append(i)
lack_of_fit = pure_error = None
if n - df < len(settings) < n:
    ss_pure = math.fsum(((y[own] - y[own[0]]) - np.mean(y[own] - y[own[0]])) @ ((y[own] - y[own[0]]) - np.mean(y[own] - y[own[0]])) for own in settings.values())
    ss_lack = math.fsum(len(own) * np.mean(e[own]) ** 2 for own in settings.values())
    df_pure, df_lack = n - len(settings), df - (n - len(settings))
    f = (ss_lack / df_lack) / (ss_pure / df_pure) if ss_pure > 0 else None
    lack_of_fit = {"df": df_lack, "ss": ss_lack, "ms": ss_lack / df_lack, "f": f, "p": None if f is None else stats.f.sf(f, df_lack, df_pure)}
    pure_error = {"df": df_pure, "ss": ss_pure, "ms": ss_pure / df_pure, "f": None, "p": None}


def fit_at(row):
    """The curve at a row of the predictors, with its confidence and prediction limits."""
    f, D = model(theta, np.array(row, float)[:, None])
    outside = any(v < own.min() or v > own.max() for v, own in zip(row, x))
    if not (np.isfinite(f).all() and np.isfinite(D).all()):
        return {"x": list(row), **dict.fromkeys(["fit", "seFit", "ciLower", "ciUpper", "piLower", "piUpper"]), "extrapolated": outside}
    h = ((D[0, free] / size @ root) ** 2).sum()
    ci, pi = t_value * s * math.sqrt(h), t_value * s * math.sqrt(1 + h)
    return {"x": list(row), "fit": f[0], "seFit": s * math.sqrt(h), "ciLower": f[0] - ci, "ciUpper": f[0] + ci,
            "piLower": f[0] - pi, "piUpper": f[0] + pi, "extrapolated": outside}


# The curve along one predictor, with the straight line's S to compare, and the predictions.
plotted, line_s = [], None
if len(x) == 1 and x[0].min() < x[0].max():
    low, high = x[0].min(), x[0].max()
    plotted = [fit_at([low * (1 - k / 100) + high * (k / 100)]) for k in range(101)]
    if n > 2:
        u, v = x[0] - low, y - y[0]
        u, v = u - u.mean(), v - v.mean()
        line_s = math.sqrt(((v - u * (u @ v) / (u @ u)) ** 2).sum() / (n - 2))
predictions = [fit_at(row) for row in predict]

# Each observation's leverage and standardized residual, and the unusual ones.
leverage = (Q**2).sum(axis=1)
standardized = [r / (s * math.sqrt(1 - h)) if s > 0 and 1 - h > 1e-12 else None for r, h in zip(e, leverage)]
fits = y - e
unusual = []
for i in range(n):
    large = standardized[i] is not None and abs(standardized[i]) > 2
    far = leverage[i] > min(3 * len(free) / n, 0.99)
    if large or far:
        unusual.append({"row": rows[i], "y": y[i], "fit": fits[i], "residual": e[i], "standardized": standardized[i],
                        "largeResidual": bool(large), "unusualX": bool(far)})


def plain(value):
    """The result as Python's own numbers and lists."""
    if isinstance(value, dict):
        return {key: plain(v) for key, v in value.items()}
    if isinstance(value, (list, tuple, np.ndarray)):
        return [plain(v) for v in value]
    return value.item() if isinstance(value, np.generic) else value


result = plain({
    "n": n, "confidence": confidence, "tValue": t_value, "parameters": parameters, "free": free, "correlations": correlations,
    "algorithm": last[1], "route": last[0], "iterations": iterations, "sse": sse, "dfError": df, "mse": mse, "s": s, "lineS": line_s,
    "lackOfFit": lack_of_fit, "pureError": pure_error, "curve": plotted, "predictions": predictions, "fits": fits, "residuals": e,
    "standardized": standardized, "leverage": leverage, "unusual": unusual,
    "elsewhere": None if elsewhere is None else {"sse": elsewhere[1], "parameters": elsewhere[0]},
})

for own in result["parameters"]:
    ends = [("none" if v is None else f"{v:.6g}") for v in (own["lower"], own["upper"])]
    error = "" if own["se"] is None else f"  SE {own['se']:.4g}  {100 * confidence:g}% interval {ends[0]} to {ends[1]}"
    print(f"{own['name']} = {own['estimate']:.6g}{error}")
print(f"S = {s:.6g} on {df} degrees of freedom")
"#;

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

fn py_rows(rows: &[Vec<f64>]) -> String {
    format!("[{}]", rows.iter().map(|row| py_list(row)).collect::<Vec<_>>().join(", "))
}

fn py_ends(values: &[Option<f64>]) -> String {
    format!("[{}]", values.iter().map(|v| v.map_or("None".to_owned(), js::number_to_string)).collect::<Vec<_>>().join(", "))
}

/// The rows with every predictor: the ones with a response too, and the ones without.
struct Observations {
    x: Vec<Vec<f64>>,
    y: Vec<f64>,
    rows: Vec<usize>,
    cells: Vec<CellValue>,
    new: Vec<Vec<f64>>,
}

fn observations(worksheet: &Worksheet, settings: &NonlinearSettings) -> Observations {
    let mut out = Observations { x: Vec::new(), y: Vec::new(), rows: Vec::new(), cells: Vec::new(), new: Vec::new() };
    let columns: Vec<&[CellValue]> = settings.predictors.iter().map(|&column| values_of(worksheet, column)).collect();
    let response = values_of(worksheet, settings.response);
    let length = columns.iter().map(|column| column.len()).max().unwrap_or(0);
    for i in 0..length {
        let Some(row) = columns.iter().map(|column| column.get(i).and_then(finite)).collect::<Option<Vec<f64>>>() else { continue };
        match response.get(i).and_then(|cell| finite(cell).map(|v| (v, cell))) {
            Some((v, cell)) => {
                out.x.push(row);
                out.y.push(v);
                out.rows.push(i + 1);
                out.cells.push(cell.clone());
            }
            None => out.new.push(row),
        }
    }
    out
}

/// The run of a nonlinear regression: its Python, its meta and the engine's input.
pub fn nonlinear_script(worksheet: &Worksheet, settings: &NonlinearSettings) -> Result<Built, String> {
    let read = read_curve(worksheet, settings.response, &settings.predictors, &settings.curve, &settings.formula)?;
    let expression = &read.expression;
    let names = &expression.parameters;
    // What was asked of each parameter, in the formula's order.
    if let Some(own) = settings.parameters.iter().find(|own| !names.iter().any(|name| same_parameter(name, &own.name))) {
        return Err(format!("The curve has no parameter called {}.", own.name));
    }
    let asked: Vec<CurveParameter> = names
        .iter()
        .map(|name| {
            let own = settings.parameters.iter().find(|own| same_parameter(name, &own.name)).cloned().unwrap_or_default();
            CurveParameter { name: name.clone(), ..own }
        })
        .collect();
    for own in &asked {
        if own.locked && own.start.is_none() {
            return Err(format!("Give the value {} is locked at.", own.name));
        }
        if matches!((own.lower, own.upper), (Some(low), Some(high)) if low >= high) {
            return Err(format!("The least value of {} must be below its largest.", own.name));
        }
    }
    let data = observations(worksheet, settings);
    let predictors: Vec<String> = settings.predictors.iter().map(|&column| variable_name(worksheet, column)).collect();
    let response = variable_name(worksheet, settings.response);
    if data.y.is_empty() {
        return Err("No row has the response and every predictor.".to_owned());
    }
    let bad = |v: f64| match read.positive {
        Positive::No => false,
        Positive::NotNegative => v < 0.0,
        Positive::Above => v <= 0.0,
    };
    if let Some(at) = data.x.iter().position(|row| bad(row[0])) {
        let (row, value) = (data.rows[at], js::number_to_string(data.x[at][0]));
        return Err(if read.positive == Positive::Above {
            format!("This curve needs every {} above 0; row {row} has {value}.", predictors[0])
        } else {
            format!("This curve has no value where {} is below 0; row {row} has {value}.", predictors[0])
        });
    }
    if !settings.predict.is_empty() && predictors.len() != 1 {
        return Err(
            "Values to predict at need a single predictor; with several, type them in rows with no response and predict those rows."
                .to_owned(),
        );
    }

    // The starting values: the user's, or found from the data where any is left out.
    let mut problem = CurveProblem::plain(expression, &data.x, &data.y);
    for (k, own) in asked.iter().enumerate() {
        let locked = own.start.filter(|_| own.locked);
        problem.lower[k] = locked.or(own.lower).unwrap_or(f64::NEG_INFINITY);
        problem.upper[k] = locked.or(own.upper).unwrap_or(f64::INFINITY);
    }
    let best = asked.iter().any(|own| own.start.is_none());
    // With every start given, StatLab's own come after them, for when they lead nowhere.
    let given: Vec<Option<f64>> = asked.iter().map(|own| own.start.filter(|_| best || own.locked)).collect();
    let mut found = starting_values(&problem, read.roles, &given, MOST_STARTS);
    if best && found.is_empty() {
        let linear = expression.linear_parameters();
        let searched = (0..names.len()).filter(|&k| given[k].is_none() && !linear[k]).count();
        return Err(if searched > MOST_SEARCHED {
            format!(
                "StatLab finds starting values for at most {MOST_SEARCHED} parameters of a formula besides those it is linear in; this one leaves {searched}. Give starting values for some of them."
            )
        } else {
            "StatLab found no starting values that give the curve a value in every row: check the formula, or give your own.".to_owned()
        });
    }
    let start: Vec<f64> = if best { found.remove(0) } else { asked.iter().filter_map(|own| own.start).collect() };
    let predict: Vec<Vec<f64>> =
        settings.predict.iter().map(|&v| vec![v]).chain(data.new.iter().filter(|_| settings.predict_rows).cloned()).collect();

    // The curve and its derivatives in NumPy's words.
    let term = |term: Term| match term {
        Term::Predictor(k) => format!("x{}", k + 1),
        Term::Parameter(k) => format!("p{}", k + 1),
    };
    let style = Style { term: &term, python: true };
    let shown = expression.text(&predictors, &names.iter().map(|name| quoted(name)).collect::<Vec<_>>());
    let unpacked = |letter: char, count: usize| {
        (1..=count).map(|k| format!("{letter}{k}")).collect::<Vec<_>>().join(", ") + if count == 1 { "," } else { "" }
    };
    let slopes: Vec<String> = (0..names.len()).map(|k| expression.derivative(k).write(&style)).collect();
    let lower: Vec<Option<f64>> = asked.iter().map(|own| own.lower.filter(|_| !own.locked)).collect();
    let upper: Vec<Option<f64>> = asked.iter().map(|own| own.upper.filter(|_| !own.locked)).collect();
    let linear = expression.linear_parameters();
    let columns: Vec<Vec<f64>> = (0..predictors.len()).map(|k| data.x.iter().map(|row| row[k]).collect()).collect();
    let mut code = format!(
        "# Nonlinear regression of {response} on {}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport math\n\nimport numpy as np\nfrom scipy import stats\nfrom scipy.optimize import brentq\n\n",
        predictors.join(", ")
    );
    code.push_str(&format!(
        "# The response ({response}), the predictors (a list each: {}) and each observation's row in the worksheet.\ny = np.array({}, float)\nx = np.array({}, float)\nrows = [{}]\n\n",
        predictors.join(", "),
        py_list(&data.y),
        py_rows(&columns),
        data.rows.iter().map(usize::to_string).collect::<Vec<_>>().join(", "),
    ));
    code.push_str(&format!(
        "# The parameters: their starting values, their least and largest values if limited, whether each is\n# locked at its start, and whether the curve is linear in it.\nnames = {}\nstart = {}\nlower = {}\nupper = {}\nlocked = [{}]\nlinear = np.array([{}])\n\n",
        json_texts(names),
        py_list(&start),
        py_ends(&lower),
        py_ends(&upper),
        asked.iter().map(|own| py_bool(own.locked)).collect::<Vec<_>>().join(", "),
        linear.iter().map(|&own| py_bool(own)).collect::<Vec<_>>().join(", "),
    ));
    code.push_str(&format!(
        "# Other starting points, found from the data; whether the least sum of squares of them all is the fit;\n# Marquardt's steps first, or Gauss and Newton's; the confidence level; and the rows to predict.\nothers = {}\nbest = {}\nmarquardt = {}\nconfidence = {}\npredict = {}\n\n\n",
        py_rows(&found),
        py_bool(best),
        py_bool(settings.method == "levenberg-marquardt"),
        js::number_to_string(settings.level),
        py_rows(&predict),
    ));
    code.push_str(&format!(
        "def curve(t, x):\n    # {response} = {shown}, and its derivative in each parameter.\n    {} = t\n    {} = x\n    return {}, [\n        {},\n    ]\n",
        unpacked('p', names.len()),
        unpacked('x', predictors.len()),
        expression.tree.write(&style),
        slopes.join(",\n        "),
    ));
    code.push_str(SCRIPT);
    let meta = json!({
        "response": response,
        "predictors": predictors,
        "curve": settings.curve,
        "formula": shown,
        "best": best,
        "method": settings.method,
        "level": settings.level,
        "showCi": settings.show_ci,
        "showPi": settings.show_pi,
        "residuals": settings.residuals,
        "x": columns,
        "y": data.y,
        "decimals": data_decimals(data.cells.iter()),
    });
    let parameters: Vec<Value> = asked
        .iter()
        .zip(&start)
        .map(|(own, start)| {
            let mut out = json!({ "name": own.name, "start": start, "locked": own.locked });
            if !own.locked {
                out["lower"] = json!(own.lower);
                out["upper"] = json!(own.upper);
            }
            out
        })
        .collect();
    let input = json!({
        "formula": read.formula,
        "predictors": read.aliases,
        "x": meta["x"],
        "y": meta["y"],
        "rows": data.rows,
        "parameters": parameters,
        "others": found,
        "best": best,
        "algorithm": settings.method,
        "confidence": settings.level,
        "predict": predict,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

/// A nonlinear regression's result, from the engine's output and the builder's meta.
pub fn read_nonlinear(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let parameters = value["parameters"].as_array()?;
    let ys = meta["y"].as_array()?;
    let predictors: Vec<Value> = meta["predictors"].as_array()?.clone();
    if parameters.is_empty() || predictors.is_empty() {
        return None;
    }
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let id = meta["curve"].as_str().unwrap_or("own");
    let level = meta["level"].as_f64().unwrap_or(0.95);
    let percent = num("number", &json!(js::number(&js::to_precision(100.0 * level, 12))));
    let names: Vec<String> = parameters.iter().map(|own| own["name"].as_str().unwrap_or_default().to_owned()).collect();
    let mut tables = Vec::new();
    // The estimates.
    let catalog = id != "own";
    let mut heads = vec![(p("nlParameter"), "text")];
    if catalog {
        heads.push((p("nlMeaning"), "text"));
    }
    heads.extend([(p("nlEstimate"), "sig6"), (p("nlSe"), "sig4"), (p("nlLower"), "sig6"), (p("nlUpper"), "sig6"), (p("regNote"), "text")]);
    let note = |own: &Value| match (own["locked"].as_bool() == Some(true), own["atLimit"].as_i64()) {
        (true, _) => p("nlLocked"),
        (_, Some(-1)) => p("nlAtLeast"),
        (_, Some(1)) => p("nlAtMost"),
        _ => match (own["se"].is_null(), own["lower"].is_null(), own["upper"].is_null()) {
            (true, ..) => p("regEmpty"),
            (_, true, true) => p("nlNoEnds"),
            (_, true, _) => p("nlNoLower"),
            (_, _, true) => p("nlNoUpper"),
            _ => p("regEmpty"),
        },
    };
    tables.push(table(
        m("nlEstimatesCaption", &[("percent", percent.clone())]),
        &heads,
        parameters
            .iter()
            .enumerate()
            .map(|(k, own)| {
                let mut row = vec![json!(names[k])];
                if catalog {
                    row.push(meaning(id, k, &predictors[0]));
                }
                row.extend([own["estimate"].clone(), own["se"].clone(), own["lower"].clone(), own["upper"].clone(), note(own)]);
                row
            })
            .collect(),
    ));
    // Where the search started, and Wald's intervals.
    tables.push(table(
        m("nlWaldCaption", &[("percent", percent.clone())]),
        &[(p("nlParameter"), "text"), (p("nlStart"), "sig6"), (p("nlLower"), "sig6"), (p("nlUpper"), "sig6")],
        parameters
            .iter()
            .zip(&names)
            .map(|(own, name)| vec![json!(name), own["start"].clone(), own["waldLower"].clone(), own["waldUpper"].clone()])
            .collect(),
    ));
    // The correlations of the estimates.
    let free: Vec<usize> = value["free"].as_array().into_iter().flatten().filter_map(Value::as_u64).map(|k| k as usize).collect();
    let correlations = value["correlations"].as_array().cloned().unwrap_or_default();
    if free.len() > 1 {
        let mut heads = vec![(p("nlParameter"), "text")];
        heads.extend(free[..free.len() - 1].iter().map(|&k| (m("regName", &[("name", json!(names[k]))]), "fixed4")));
        tables.push(table(
            p("nlCorrelationsCaption"),
            &heads,
            (1..free.len())
                .map(|i| {
                    let mut row = vec![json!(names[free[i]])];
                    row.extend((0..free.len() - 1).map(|j| if j < i { correlations[i][j].clone() } else { Value::Null }));
                    row
                })
                .collect(),
        ));
    }
    // The summary.
    let mut heads = vec![
        (p("nlRows"), "count"),
        (p("regS"), "sig6"),
        (p("nlSse"), "sig6"),
        (p("regDf"), "count"),
        (p("nlMse"), "sig6"),
        (p("nlIterations"), "count"),
    ];
    let mut row = vec![
        value["n"].clone(),
        value["s"].clone(),
        value["sse"].clone(),
        value["dfError"].clone(),
        value["mse"].clone(),
        value["iterations"].clone(),
    ];
    if !value["lineS"].is_null() {
        heads.push((p("nlLineS"), "sig6"));
        row.push(value["lineS"].clone());
    }
    tables.push(table(p("regSummaryCaption"), &heads, vec![row]));
    // The lack of fit.
    if value["lackOfFit"].is_object() {
        let line = |name: &str, line: &Value| {
            vec![p(name), line["df"].clone(), line["ss"].clone(), line["ms"].clone(), line["f"].clone(), line["p"].clone()]
        };
        tables.push(table(
            p("nlLackCaption"),
            &[
                (p("regSource"), "text"),
                (p("regDf"), "count"),
                (p("regSs"), "sig6"),
                (p("regMs"), "sig6"),
                (p("regF"), "fixed2"),
                (p("regP"), "p"),
            ],
            vec![
                line("nlLack", &value["lackOfFit"]),
                line("nlPure", &value["pureError"]),
                vec![p("regError"), value["dfError"].clone(), value["sse"].clone(), value["mse"].clone(), Value::Null, Value::Null],
            ],
        ));
    }
    // The predictions.
    let predictions = value["predictions"].as_array().cloned().unwrap_or_default();
    if !predictions.is_empty() {
        let mut heads: Vec<(Value, &str)> = predictors.iter().map(|name| (m("regName", &[("name", name.clone())]), "sig6")).collect();
        heads.extend([
            (p("regFit"), "sig6"),
            (p("regSeFit"), "sig4"),
            (p("regCiLower"), "sig6"),
            (p("regCiUpper"), "sig6"),
            (p("regPiLower"), "sig6"),
            (p("regPiUpper"), "sig6"),
            (p("regNote"), "text"),
        ]);
        tables.push(table(
            m("regPredictCaption", &[("percent", percent.clone())]),
            &heads,
            predictions
                .iter()
                .map(|at| {
                    let mut row: Vec<Value> = at["x"].as_array().cloned().unwrap_or_default();
                    row.extend(["fit", "seFit", "ciLower", "ciUpper", "piLower", "piUpper"].map(|key| at[key].clone()));
                    row.push(p(match (at["fit"].is_null(), at["extrapolated"].as_bool() == Some(true)) {
                        (true, _) => "nlNoValue",
                        (_, true) => "regBeyond",
                        _ => "regEmpty",
                    }));
                    row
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
                    vec![u["row"].clone(), u["y"].clone(), u["fit"].clone(), u["residual"].clone(), u["standardized"].clone(), p(note)]
                })
                .collect(),
        ));
    }

    // The readings.
    let mut readings = vec![m("nlEquation", &[("response", response.clone()), ("formula", meta["formula"].clone())])];
    readings.extend(parameters.iter().zip(&names).map(|(own, name)| {
        let mut values = vec![("name", json!(name)), ("estimate", num("sig6", &own["estimate"]))];
        let key = if own["locked"].as_bool() == Some(true) {
            "nlReadLocked"
        } else if own["se"].is_null() {
            "nlReadAtLimit"
        } else {
            values.extend([("percent", percent.clone()), ("lower", num("sig6", &own["lower"])), ("upper", num("sig6", &own["upper"]))]);
            match (own["lower"].is_null(), own["upper"].is_null()) {
                (false, false) => "nlReadInterval",
                (true, false) => "nlReadNoLower",
                (false, true) => "nlReadNoUpper",
                _ => "nlReadNoEnds",
            }
        };
        m(key, &values)
    }));
    readings
        .push(m("nlReadS", &[("s", num("sig6", &value["s"])), ("df", num("count", &value["dfError"])), ("response", response.clone())]));
    if let Some(p_value) = value["lackOfFit"]["p"].as_f64() {
        readings.push(m(
            if p_value < crate::views::plain::regression::ALPHA { "nlReadLack" } else { "nlReadNoLack" },
            &[("p", num("p", &json!(p_value)))],
        ));
    }
    if value["elsewhere"].is_object() {
        readings.push(m("nlReadElsewhere", &[("sse", num("sig6", &value["elsewhere"]["sse"])), ("own", num("sig6", &value["sse"]))]));
    }
    if !unusual.is_empty() {
        readings.push(m("regUnusualReading", &[("count", num("count", &json!(unusual.len())))]));
    }

    // The fitted curve with its bands, and the data.
    let mut curves = Vec::new();
    let points = value["curve"].as_array().cloned().unwrap_or_default();
    if let [predictor] = &predictors[..]
        && !points.is_empty()
    {
        let along = |key: &str| -> Vec<Value> { points.iter().map(|point| point[key].clone()).collect() };
        let xs: Vec<Value> = points.iter().map(|point| point["x"][0].clone()).collect();
        let mut series = vec![json!({ "name": p("nlFitted"), "xs": xs, "ys": along("fit") })];
        for (shown, name, low, high, color) in [("showCi", "regCi", "ciLower", "ciUpper", 1), ("showPi", "regPi", "piLower", "piUpper", 2)]
        {
            if meta[shown].as_bool() != Some(false) {
                series.push(
                    json!({ "name": m(name, &[("percent", percent.clone())]), "xs": xs, "ys": along(low), "dashed": true, "color": color }),
                );
                series.push(json!({ "name": "", "xs": xs, "ys": along(high), "dashed": true, "color": color }));
            }
        }
        let marks: Vec<Value> = meta["x"][0].as_array().into_iter().flatten().zip(ys).map(|(x, y)| json!([x, y])).collect();
        curves.push(json!({
            "title": m("nlTitle", &[("response", response.clone()), ("predictor", predictor.clone())]),
            "xTitle": m("regName", &[("name", predictor.clone())]),
            "yTitle": m("regName", &[("name", response.clone())]),
            "series": series,
            "marks": marks,
            "fitY": true,
            "key": m("nlKey", &[("percent", percent), ("curve", curve_name(id))]),
        }));
    }
    let mut histograms = Vec::new();
    if meta["residuals"].as_bool() != Some(false) && value["s"].as_f64() != Some(0.0) {
        let (more, bars) = super::regression::residual_plots(&value);
        curves.extend(more);
        histograms.extend(bars);
    }
    let (plain, details) = nonlinear_story(&meta, &value);
    let result = statlab_data::json::from_serde(&json!({
        "kind": "test",
        "command": "stat.regression.nonlinear",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "curves": curves,
        "histograms": histograms,
        "readings": readings,
        "glossary": glossary(&[("nlParameterTerm", "glossaryNlParameter"), ("nlProfileTerm", "glossaryNlProfile"), ("regSTerm", "glossaryNlS"), ("nlCorrelationTerm", "glossaryNlCorrelation"), ("nlLackTerm", "glossaryNlLack")]),
    }));
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
