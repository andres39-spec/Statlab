//! Stat › Regression › Fit regression model: the Show-code Python that fits the same model by
//! least squares exactly, in Python's fractions, and rounds each result once (statlab-engine's
//! `fit_regression.rs` fits it in double-double arithmetic), the same data for the engine, and the
//! reader that turns the engine's output into a "test" result: the categorical predictors' levels,
//! the coefficients, the model summary, the analysis of variance with its lack of fit, the
//! equations, the unusual observations and the four plots of the residuals.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::anova::{DUNNETT_CODE, DunnettShown, read_dunnett};
use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::graphs::group_index;
use super::regression::residual_plots;
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, values_of};

/// The settings of Fit regression model as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct FitRegressionSettings {
    pub response: usize,
    pub continuous: Vec<usize>,
    pub categorical: Vec<usize>,
    /// "linear" (the predictors), "interactions" (and every two-way product) or "quadratic" (and
    /// the continuous predictors' squares).
    pub model: String,
    pub weights: Option<usize>,
    /// Draw the four plots of the residuals.
    pub residuals: bool,
    /// "none", or how the terms are chosen: "stepwise", "forward", "backward", "forwardAicc" or
    /// "forwardBic".
    pub selection: String,
    /// The p-values to enter and to remove; none for the method's default (0.15 and 0.15 stepwise,
    /// 0.25 to enter forward, 0.1 to remove backward).
    pub alpha_enter: Option<f64>,
    pub alpha_remove: Option<f64>,
    /// Keep every step's model hierarchical.
    pub hierarchical: bool,
    /// Predict the response at the rows that have every predictor but no response.
    pub predict: bool,
    /// The confidence level of the predictions' intervals, a fraction.
    pub level: f64,
    /// The general linear model (Stat › ANOVA): its (1, 0, −1) coding, `model` one of
    /// `GLM_MODELS`, the sequential sums of squares, and the fitted means and Tukey's comparisons
    /// when asked for.
    pub effects: bool,
    pub means: bool,
    pub comparisons: bool,
    /// Dunnett's comparisons of one factor's fitted means with a control's, when asked for.
    pub control: Option<ControlSettings>,
}

/// What Dunnett's comparisons of the general linear model compare.
#[derive(Clone, Debug, PartialEq)]
pub struct ControlSettings {
    /// The factor's column, one of `categorical`.
    pub factor: usize,
    /// The control level's name; none for the first.
    pub level: Option<String>,
    /// "not-equal", "greater" or "less".
    pub alternative: String,
}

/// The general linear model's models: the predictors alone, the factors' two-way interactions
/// too, or every interaction of the factors up to four at a time (a full factorial).
pub const GLM_MODELS: [&str; 3] = ["main", "twoWay", "full"];

/// The general linear model's terms: the covariates (the continuous predictors), then the factors,
/// then, for "twoWay", each pair of factors, or, for "full", every set of two to four factors, the
/// smaller sets first.
pub fn glm_terms(model: &str, covariates: usize, factors: usize) -> Option<Vec<Vec<usize>>> {
    let mut terms: Vec<Vec<usize>> = (0..covariates + factors).map(|f| vec![f]).collect();
    let most = match model {
        "main" => 1,
        "twoWay" => 2,
        // statlab-engine's MOST_ORDER: a term crosses at most four factors.
        "full" => 4,
        _ => return None,
    };
    for size in 2..=most.min(factors) {
        // Every set of `size` factors, in lexicographic order.
        let mut set: Vec<usize> = (0..size).collect();
        loop {
            terms.push(set.iter().map(|&g| covariates + g).collect());
            let Some(i) = (0..size).rev().find(|&i| set[i] < factors - size + i) else { break };
            set[i] += 1;
            for j in i + 1..size {
                set[j] = set[j - 1] + 1;
            }
        }
    }
    Some(terms)
}

/// The selection's alphas, the method's defaults where none is given: to enter (stepwise and
/// forward) and to remove (stepwise and backward).
pub fn selection_alphas(settings: &FitRegressionSettings) -> (Option<f64>, Option<f64>) {
    let (enter, remove) = match settings.selection.as_str() {
        "stepwise" => (Some(0.15), Some(0.15)),
        "forward" => (Some(0.25), None),
        "backward" => (None, Some(0.1)),
        _ => (None, None),
    };
    (enter.map(|d| settings.alpha_enter.unwrap_or(d)), remove.map(|d| settings.alpha_remove.unwrap_or(d)))
}

/// The most levels a categorical predictor may have.
pub const MOST_LEVELS: usize = 50;

/// The model's terms, as lists of predictors (the continuous ones first, then the categorical):
/// the predictors; then, for a quadratic model, the continuous ones' squares; then, for an
/// interaction or quadratic model, every pair's product.
pub fn model_terms(model: &str, continuous: usize, categorical: usize) -> Option<Vec<Vec<usize>>> {
    let k = continuous + categorical;
    let mut terms: Vec<Vec<usize>> = (0..k).map(|f| vec![f]).collect();
    match model {
        "linear" => {}
        "interactions" => terms.extend((0..k).flat_map(|a| (a + 1..k).map(move |b| vec![a, b]))),
        "quadratic" => {
            terms.extend((0..continuous).map(|f| vec![f, f]));
            terms.extend((0..k).flat_map(|a| (a + 1..k).map(move |b| vec![a, b])));
        }
        _ => return None,
    }
    Some(terms)
}

const SCRIPT: &str = r#"
EPS = Fraction(1, 2**52)
ROUNDING = (8 * EPS) ** 2
ALIAS = Fraction(1, 10**18)  # (1e-9)^2: a column is aliased when what is left of it is this share of its spread
MOST_EQUATIONS = 64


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


def ln(v):
    """The natural logarithm of a positive fraction, of any size."""
    return math.log(v.numerator) - math.log(v.denominator)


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


def coded(count, level, column):
    """A categorical predictor's value in the column of one of its levels: 1 at that level; with
    the general linear model's coding, -1 at the last level; else 0."""
    if level == column:
        return 1
    return -1 if effects and level == count - 1 else 0


def spread(values, w):
    """The weighted sum of squares about the weighted mean, Σw(v - v̄)²."""
    total = sum(w)
    mean = sum(wi * v for wi, v in zip(w, values)) / total
    return sum(wi * (v - mean) ** 2 for wi, v in zip(w, values))


def fit(X, keep, target):
    """Weighted least squares of target on the kept columns: the coefficients, (X'WX)^-1 and the residuals."""
    if not keep:
        return [], [], list(target)
    k = len(keep)
    xtx = [[sum(wi * X[a][i] * X[b][i] for i, wi in enumerate(W)) for b in keep] for a in keep]
    xty = [[sum(wi * X[a][i] * target[i] for i, wi in enumerate(W))] for a in keep]
    inverse = solve(xtx, [[Fraction(int(i == j)) for j in range(k)] for i in range(k)])
    b = [sum(inverse[i][j] * xty[j][0] for j in range(k)) for i in range(k)]
    e = [target[i] - sum(b[a] * X[keep[a]][i] for a in range(k)) for i in range(len(target))]
    return b, inverse, e


if not terms:
    raise ValueError("The model needs at least one term.")
c, k = len(continuous), len(categorical)
# The rows of weight above 0, every value exactly as the double it is.
use = [i for i in range(len(y)) if weights is None or weights[i] > 0]
if weights is not None and any(not (math.isfinite(v) and v >= 0) for v in weights):
    raise ValueError("The weights must be numbers of at least 0.")
if weights is not None and any(v > 0 and not 1e-150 <= v <= 1e150 for v in weights):
    raise ValueError("Each weight above 0 must lie between 1e-150 and 1e150: multiply them all by the same number to bring them there.")
n = len(use)
Y = [Fraction(y[i]) for i in use]
W = [Fraction(1) if weights is None else Fraction(weights[i]) for i in use]
values = [[Fraction(col["values"][i]) for i in use] for col in continuous]
codes = [[cat["codes"][i] for i in use] for cat in categorical]
sst = spread(Y, W)


def design(model):
    """The design matrix of the model's terms: the constant, then each term's columns (a categorical
    predictor's levels past its first as (1, 0) indicators, or, with the general linear model's
    coding, its levels but the last coded (1, 0, -1); times the term's continuous values)."""
    X = [[Fraction(1)] * n]
    meta = [(None, [], [], [])]  # each column's term, levels, continuous and categorical predictors
    for t in model:
        term = terms[t]
        conts = [f for f in term if f < c]
        cats = [f - c for f in term if f >= c]
        ranges = [range(len(categorical[g]["levels"]) - 1) if effects else range(1, len(categorical[g]["levels"])) for g in cats]
        for levels in itertools.product(*ranges):
            column = []
            for i in range(n):
                v = Fraction(1)
                for f in conts:
                    v *= values[f][i]
                for g, level in zip(cats, levels):
                    v *= coded(len(categorical[g]["levels"]), codes[g][i], level)
                column.append(v)
            X.append(column)
            meta.append((t, list(levels), conts, cats))
    return X, meta


def fit_model(model, full=True):
    """The model of these terms (by their places in terms): everything the analysis reports, or,
    when not full, what a step of the selection needs."""
    X, meta = design(model)
    # Aliased columns, in order: what is left of each after the ones kept before it.
    keep, aliased = [], []
    for j, column in enumerate(X):
        size = sum(W) if j == 0 else spread(column, W)
        if len(keep) >= n or size == 0:
            aliased.append(True)
            continue
        left = fit(X, keep, column)[2]
        if sum(wi * v * v for wi, v in zip(W, left)) <= ALIAS * size:
            aliased.append(True)
            continue
        aliased.append(False)
        keep.append(j)
    p = len(keep)
    if p <= 1 and model:
        raise ValueError("None of the terms can be estimated from these data.")
    if n <= p:
        raise ValueError(f"A model with {p} coefficients needs at least {p + 1} rows.")

    b, inverse, e = fit(X, keep, Y)
    sse_raw = sum(wi * v * v for wi, v in zip(W, e))
    sse = Fraction(0) if sse_raw <= ROUNDING * sst or sst == 0 else sse_raw
    df = n - p
    mse = sse / df
    s = root(mse)

    def line(df_, ss):
        return {"df": df_, "ss": None if ss is None else to_float(ss), "ms": None if ss is None or df_ == 0 else to_float(ss / df_), "f": None, "p": None}

    def test(df_, ss):
        if df_ == 0:
            return line(0, None)
        out = line(df_, ss)
        if mse > 0:
            out["f"] = to_float(ss / df_ / mse)
            out["p"] = None if out["f"] is None else stats.f.sf(out["f"], df_, df)
        return out

    # Each term's adjusted sum of squares is what the error grows by without its columns.
    term_tests = []
    for t in model:
        own = [j for j in keep if meta[j][0] == t]
        if not own:
            term_tests.append(line(0, None))
            continue
        reduced = fit(X, [j for j in keep if meta[j][0] != t], Y)[2]
        term_tests.append(test(len(own), sum(wi * v * v for wi, v in zip(W, reduced)) - sse_raw))

    # Leverages, PRESS, R-squared and the information criteria.
    rows_x = [[X[j][i] for j in keep] for i in range(n)]
    leverage = [W[i] * sum(rows_x[i][a] * inverse[a][bb] * rows_x[i][bb] for a in range(p) for bb in range(p)) for i in range(n)]
    fixed = any(1 - h <= Fraction(1, 10**12) for h in leverage)
    press = None if fixed else Fraction(0) if sse == 0 else sum(wi * (ei / (1 - h)) ** 2 for wi, ei, h in zip(W, e, leverage))
    if sse > 0:
        minus_two_ln_l = n * (ln(sse) - math.log(n)) + n + n * math.log(2 * math.pi) - sum(ln(v) for v in W)
        aicc = minus_two_ln_l + 2 * (p + 1) + 2 * (p + 1) * (p + 2) / (n - p - 2) if n - p - 2 > 0 else None
        bic = minus_two_ln_l + (p + 1) * math.log(n)
    else:
        aicc = bic = None
    summary = {
        "s": s,
        "rSquared": to_float(1 - sse / sst) if sst > 0 else None,
        "rSquaredAdj": to_float(1 - mse / (sst / (n - 1))) if sst > 0 else None,
        "rSquaredPred": to_float(1 - press / sst) if press is not None and sst > 0 else None,
        "aicc": aicc, "bic": bic,
    }
    if not full:
        return {"p": p, "sse": sse, "tests": [line_["p"] for line_ in term_tests], **summary}

    # The coefficients, with their standard errors, t, two-sided p and VIF.
    coefficients = []
    for j, (t, levels, conts, cats) in enumerate(meta):
        entry = {"term": t, "levels": levels}
        if aliased[j]:
            entry.update({"coef": None, "se": None, "t": None, "p": None, "vif": None, "aliased": True})
        else:
            a = keep.index(j)
            variance = mse * inverse[a][a]
            tv = signed_root(b[a], b[a] * b[a] / variance) if variance > 0 else None
            entry.update({
                "coef": to_float(b[a]), "se": root(variance), "t": tv, "p": None if tv is None else 2 * stats.t.sf(abs(tv), df),
                "vif": None if j == 0 else to_float(inverse[a][a] * spread(X[j], W)), "aliased": False,
            })
        coefficients.append(entry)

    # Lack of fit, from the rows that share every predictor's value.
    in_model = sorted({f for t in model for f in terms[t]})
    settings = {}
    for i in range(n):
        settings.setdefault(tuple(values[f][i] if f < c else codes[f - c][i] for f in in_model), []).append(i)
    m = len(settings)
    lack_of_fit = pure_error = None
    if n > m > p:
        sspe = sum(spread([Y[i] for i in g], [W[i] for i in g]) for g in settings.values() if len(g) > 1)
        if sspe <= ROUNDING * sst or sst == 0:
            sspe = Fraction(0)
        sslof = max(sse - sspe, Fraction(0))
        lack_of_fit = line(m - p, sslof)
        if sspe > 0:
            lack_of_fit["f"] = to_float((sslof / (m - p)) / (sspe / (n - m)))
            lack_of_fit["p"] = None if lack_of_fit["f"] is None else stats.f.sf(lack_of_fit["f"], m - p, n - m)
        pure_error = line(n - m, sspe)

    # The equation at each combination of the levels of the categorical predictors in the model.
    present = [g for g in range(k) if c + g in in_model]
    equations = []
    if math.prod(len(categorical[g]["levels"]) for g in present) <= MOST_EQUATIONS:
        monomials = []
        for t, levels, conts, cats in meta:
            if sorted(conts) not in monomials:
                monomials.append(sorted(conts))
        for combo in itertools.product(*[range(len(categorical[g]["levels"])) for g in present]):
            at = [None] * k
            for g, level in zip(present, combo):
                at[g] = level
            parts = [Fraction(0)] * len(monomials)
            for j, (t, levels, conts, cats) in enumerate(meta):
                sign = math.prod(coded(len(categorical[g]["levels"]), at[g], level) for g, level in zip(cats, levels))
                if not aliased[j] and sign:
                    parts[monomials.index(sorted(conts))] += sign * b[keep.index(j)]
            equations.append({"levels": at, "terms": [{"monomial": mono, "coef": to_float(v)} for mono, v in zip(monomials, parts)]})

    # Each row's standardized residual, and the unusual rows.
    standardized = [
        signed_root(ei, wi * ei * ei / (mse * (1 - h))) if mse > 0 and 1 - h > Fraction(1, 10**12) else None
        for wi, ei, h in zip(W, e, leverage)
    ]
    high_leverage = min(3 * p / n, 0.99)
    unusual = []
    for i in range(n):
        large = standardized[i] is not None and abs(standardized[i]) > 2
        far = float(leverage[i]) > high_leverage
        if large or far:
            unusual.append({
                "row": rows[use[i]], "y": y[use[i]], "fit": to_float(Y[i] - e[i]), "residual": to_float(e[i]),
                "standardized": standardized[i], "largeResidual": large, "unusualX": far,
            })

    # Predictions at the new settings: the fit x0'b, its standard error S*sqrt(h0) with
    # h0 = x0'(X'WX)^-1 x0, and the intervals for the mean there and for one new value (weight 1).
    predictions = None
    if predict is not None:
        tq = Fraction(stats.t.ppf(1 - (1 - confidence) / 2, df))
        if weights is None:
            plain = inverse
        else:
            plain = solve([[sum(X[a][i] * X[bb][i] for i in range(n)) for bb in keep] for a in keep],
                          [[Fraction(int(i == j)) for j in range(p)] for i in range(p)])

        def quadratic(v, x):
            return sum(x[a] * v[a][bb] * x[bb] for a in range(p) for bb in range(p))

        most = max(quadratic(plain, rows_x[i]) for i in range(n))
        predictions = []
        for r, row in enumerate(predict["rows"]):
            x0 = []
            for j in keep:
                t, levels, conts, cats = meta[j]
                v = Fraction(1)
                for f in conts:
                    v *= Fraction(predict["continuous"][f][r])
                for g, lv in zip(cats, levels):
                    v *= coded(len(categorical[g]["levels"]), predict["categorical"][g][r], lv)
                x0.append(v)
            h0 = quadratic(inverse, x0)
            value = sum(b[a] * x0[a] for a in range(p))
            se, wide = root(mse * h0), root(mse * (1 + h0))
            entry = {
                "row": row, "fit": to_float(value), "se": se,
                "lower": None if se is None else to_float(value - tq * Fraction(se)),
                "upper": None if se is None else to_float(value + tq * Fraction(se)),
                "piLower": None if wide is None else to_float(value - tq * Fraction(wide)),
                "piUpper": None if wide is None else to_float(value + tq * Fraction(wide)),
                "beyond": quadratic(plain, x0) > most * (1 + Fraction(1, 10**9)),
            }
            # As the engine writes it, a bound past the doubles leaves the prediction interval out.
            predictions.append({key: v for key, v in entry.items() if v is not None or key not in ("piLower", "piUpper")})

    out = {
        "n": n, "rank": p, "model": list(model), "coefficients": coefficients,
        "s": s, "rSquared": summary["rSquared"], "rSquaredAdj": summary["rSquaredAdj"], "rSquaredPred": summary["rSquaredPred"],
        "press": None if press is None else to_float(press), "aicc": aicc, "bic": bic,
        "regression": test(p - 1, sst - sse_raw), "terms": term_tests, "error": line(df, sse),
        "lackOfFit": lack_of_fit, "pureError": pure_error, "total": {"df": n - 1, "ss": to_float(sst), "ms": None, "f": None, "p": None},
        "equations": equations,
        "fits": [to_float(v - ei) for v, ei in zip(Y, e)], "residuals": [to_float(ei) for ei in e],
        "standardized": standardized, "leverage": [float(h) for h in leverage], "unusual": unusual,
        "selection": None,
    }
    if predictions is not None:
        out["predictions"] = predictions
    if effects:
        general_linear_model(out, model, X, meta, keep, aliased, b, inverse, mse, df)
    return out


def general_linear_model(out, model, X, meta, keep, aliased, b, inverse, mse, df):
    """The general linear model's sequential sums of squares, fitted means and Tukey's comparisons."""
    p = len(keep)
    # Each term's sequential sum of squares: what its columns lower the error by after the terms before it.
    sequential = []
    before = [j for j in keep if meta[j][0] is None]
    error_before = sum(wi * v * v for wi, v in zip(W, fit(X, before, Y)[2]))
    for t in model:
        own = [j for j in keep if meta[j][0] == t]
        before += own
        error_now = sum(wi * v * v for wi, v in zip(W, fit(X, before, Y)[2]))
        if own and mse > 0:
            f = to_float((error_before - error_now) / len(own) / mse)
            sequential.append({"df": len(own), "ss": to_float(error_before - error_now), "ms": to_float((error_before - error_now) / len(own)),
                               "f": f, "p": None if f is None else stats.f.sf(f, len(own), df)})
        elif own:
            sequential.append({"df": len(own), "ss": to_float(error_before - error_now), "ms": to_float((error_before - error_now) / len(own)), "f": None, "p": None})
        else:
            sequential.append({"df": 0, "ss": None, "ms": None, "f": None, "p": None})
        error_before = error_now
    out["sequential"] = sequential
    # The fitted means and their comparisons are estimable only when no column is aliased.
    if not (want_means or want_comparisons) or any(aliased):
        return
    centers = [sum(col) / n for col in values]
    tq = stats.t.ppf(1 - (1 - confidence) / 2, df)
    s = root(mse)

    def mean_row(factors, levels):
        """The row of the fitted mean at these levels of these categorical predictors: the others'
        columns 0 (their levels weighed alike) and each continuous predictor at its mean."""
        row = []
        for j in keep:
            t, column_levels, conts, cats = meta[j]
            v = Fraction(1)
            for g, lv in zip(cats, column_levels):
                v *= coded(len(categorical[g]["levels"]), levels[factors.index(g)], lv) if g in factors else 0
            for f in conts:
                v *= centers[f]
            row.append(v)
        return row

    def estimate(row):
        value = sum(b[a] * row[a] for a in range(p))
        h = sum(row[a] * inverse[a][bb] * row[bb] for a in range(p) for bb in range(p))
        return value, root(mse * h)

    means, rows_of = [], []
    for t in model:
        if any(f < c for f in terms[t]):
            continue
        factors = [f - c for f in terms[t]]
        counts = [len(categorical[g]["levels"]) for g in factors]
        if math.prod(counts) > MOST_COLUMNS:
            continue
        entries, term_rows = [], []
        for levels in itertools.product(*[range(count) for count in counts]):
            row = mean_row(factors, list(levels))
            value, se = estimate(row)
            entries.append({"levels": list(levels), "mean": to_float(value), "se": se,
                            "lower": to_float(value) - tq * se, "upper": to_float(value) + tq * se})
            term_rows.append(row)
        means.append({"term": t, "means": entries})
        rows_of.append(term_rows)
    if want_means:
        out["means"] = means
    if not want_comparisons:
        return
    alpha = 1 - confidence
    comparisons = []
    for entry, term_rows in zip(means, rows_of):
        if len(terms[entry["term"]]) != 1:
            continue
        k = len(term_rows)
        usable = mse > 0 and df > 0
        q = range_isf(alpha, k, df) if usable else math.nan
        confidence_each = 1 - 2 * stats.t.sf(q / root2, df) if usable else None
        pairs = []
        for a in range(k):
            for bb in range(a + 1, k):
                diff, se = estimate([x - z for x, z in zip(term_rows[bb], term_rows[a])])
                diff = to_float(diff)
                tv = diff / se if usable and se else None
                pairs.append({"i": a, "j": bb, "diff": diff, "se": se,
                              "lower": diff - q * se / root2 if usable else None, "upper": diff + q * se / root2 if usable else None,
                              "t": tv, "p": None if tv is None else range_sf(abs(tv) * root2, k, df)})
        tested = [(pair["i"], pair["j"], pair["p"]) for pair in pairs if pair["p"] is not None]
        centers_k = [m["mean"] for m in entry["means"]]
        letters_k = grouping(centers_k, tested, alpha) if len(tested) == len(pairs) and all(v is not None for v in centers_k) else None
        comparisons.append({"term": entry["term"], "factor": terms[entry["term"]][0] - c, "confidence": confidence_each,
                            "pairs": pairs, "grouping": letters_k})
    out["comparisons"] = comparisons


root2 = math.sqrt(2)
MOST_COLUMNS = 300


def range_tail(w, k):
    """P(R > w) for the range of k standard normal values, its upper tail integrated directly."""
    if w <= 0:
        return 1.0

    def f(z):
        up = special.ndtr(-z)
        if up == 0:
            return 0.0
        r = special.ndtr(-z - w) / up
        spread = 1.0 if r >= 1 else -math.expm1((k - 1) * math.log1p(-r))
        return math.exp(-z * z / 2) / math.sqrt(2 * math.pi) * up ** (k - 1) * spread

    c = -w / 2
    edges = [-math.inf, c - 8, c, c + 8, math.inf]
    return k * math.fsum(integrate.quad(f, a, b, epsabs=0, epsrel=2e-14, limit=200, full_output=1)[0] for a, b in zip(edges, edges[1:]))


def range_sf(q, k, df):
    """P(Q > q) for the studentized range of k means; with 2 means Q is |T|*sqrt(2) exactly. Integrated
    over the scale's density here, since SciPy's studentized_range.sf, 1 minus its distribution function,
    loses digits in the far tail (4% at 4e-10 with 6 degrees of freedom)."""
    if k == 2:
        return 2 * stats.t.sf(q / root2, df)
    if q <= 0:
        return 1.0
    half = df / 2
    log_c = math.log(2) + half * math.log(half) - special.gammaln(half)

    def g(s):
        if s <= 0:
            return 0.0
        return math.exp(log_c + (df - 1) * math.log(s) - half * s * s) * range_tail(q * s, k)

    sd = 1 / math.sqrt(2 * df)
    points = sorted({m / q for m in (1, 2, 4, 8, 16)} | {1 + j * sd for j in (-6, -3, -1, 0, 1, 3, 6, 12) if 1 + j * sd > 0})
    edges = [0.0] + points + [math.inf]
    return math.fsum(integrate.quad(g, a, b, epsabs=0, epsrel=2e-14, limit=200, full_output=1)[0] for a, b in zip(edges, edges[1:]))


def range_isf(tail, k, df):
    """Tukey's critical value: the q with P(Q > q) = tail."""
    if k == 2:
        return root2 * -stats.t.ppf(tail / 2, df)
    return stats.studentized_range.ppf(1 - tail, k, df)


def letters(index):
    """A, B, ..., Z, AA, AB, ... as a spreadsheet's columns."""
    out = ""
    index += 1
    while index:
        index, rest = divmod(index - 1, 26)
        out = chr(65 + rest) + out
    return out


def grouping(means, pairs, alpha):
    """Each level's letters (Piepho's insert-and-absorb algorithm): two levels share a letter
    exactly when their difference is not significant at alpha. None past 200 columns of letters."""
    order = sorted(range(len(means)), key=lambda i: (-means[i], i))
    rank = {level: r for r, level in enumerate(order)}
    significant = sorted((min(rank[i], rank[j]), max(rank[i], rank[j])) for i, j, pv in pairs if pv < alpha)
    columns = [list(range(len(means)))]
    for a, bb in significant:
        split = []
        for column in columns:
            if a in column and bb in column:
                split += [[x for x in column if x != bb], [x for x in column if x != a]]
            else:
                split.append(column)
        columns = [col for i, col in enumerate(split)
                   if not any(set(col) <= set(o) and (len(col) < len(o) or j < i) for j, o in enumerate(split) if j != i)]
        if len(columns) > 200:
            return None
    columns.sort()
    separator = " " if len(columns) > 26 else ""
    return [separator.join(letters(col) for col, column in enumerate(columns) if rank[level] in column) for level in range(len(means))]


TIED = 1e-10  # p-values this close are the same but for rounding: the first term in order wins


def select(chosen):
    """The steps of the selection and the model it keeps. Each step removes the term in the model
    whose adjusted F test has the largest p-value when that is above alpha to remove, or else adds
    the term whose F test, in the model with it, has the smallest p-value when that is at most alpha
    to enter (forward by AICc or BIC adds it whatever its p-value, and keeps the step with the
    smallest criterion). With the hierarchy, a square or product enters only after its predictors,
    and a predictor leaves only after every square and product of it."""
    method, alpha_enter, alpha_remove, hierarchy = chosen["method"], chosen["alphaEnter"], chosen["alphaRemove"], chosen["hierarchical"]
    information = method in ("forwardAicc", "forwardBic")
    criterion = "aicc" if method == "forwardAicc" else "bic"
    ordered = [sorted(t) for t in terms]
    held = []
    for a in ordered:
        pieces = [] if len(a) < 2 else [[a[0]]] if a[0] == a[1] else [[a[0]], [a[1]]]
        held.append([ordered.index(q) for q in pieces if q in ordered])
    try:
        full = fit_model(list(range(len(terms))), full=False)
        mse_full = full["sse"] / (n - full["p"]) if full["sse"] > 0 else None
    except ValueError:
        mse_full = None

    def step(action, term, pv, model, fitted):
        return {
            "action": action, "term": term, "p": pv, "model": list(model), "tests": fitted["tests"], "s": fitted["s"],
            "rSquared": fitted["rSquared"], "rSquaredAdj": fitted["rSquaredAdj"], "rSquaredPred": fitted["rSquaredPred"],
            "cp": None if mse_full is None else to_float(fitted["sse"] / mse_full - n + 2 * fitted["p"]),
            "aicc": fitted["aicc"], "bic": fitted["bic"],
        }

    model = list(range(len(terms))) if method == "backward" else []
    current = fit_model(model, full=False)
    steps = []
    if method == "backward":
        if all(pv is None for pv in current["tests"]):
            raise ValueError("Backward elimination needs the model of every term to leave an error to test them against.")
        steps.append(step(None, None, None, model, current))
    seen = [list(model)]
    best, stale = math.inf, 0
    while len(steps) <= 4 * len(terms) + 4:
        if alpha_remove is not None:
            worst = None
            for place, t in enumerate(model):
                pv = current["tests"][place]
                if pv is None or (hierarchy and any(t in held[u] for u in model)):
                    continue
                if worst is None or pv > worst[1] * (1 + TIED):
                    worst = (t, pv)
            if worst is not None and worst[1] > alpha_remove:
                model = [u for u in model if u != worst[0]]
                current = fit_model(model, full=False)
                seen.append(list(model))
                steps.append(step("remove", worst[0], worst[1], model, current))
                continue
        if method == "backward":
            break
        strongest = None
        for t in range(len(terms)):
            if t in model or (hierarchy and not all(u in model for u in held[t])):
                continue
            trial = sorted(model + [t])
            try:
                fitted = fit_model(trial, full=False)
            except ValueError:
                continue
            if fitted["p"] <= current["p"]:
                continue  # aliased: it would add nothing
            pv = fitted["tests"][trial.index(t)]
            # A term that leaves no error at all explains everything left: its p-value is 0.
            if pv is None and fitted["sse"] == 0 and current["sse"] > 0:
                pv = 0.0
            if pv is not None and (strongest is None or pv < strongest[1] * (1 - TIED)):
                strongest = (t, pv, trial, fitted)
        if strongest is None:
            break
        t, pv, trial, fitted = strongest
        if not (information or pv <= alpha_enter) or trial in seen:
            break
        model, current = trial, fitted
        seen.append(list(model))
        steps.append(step("enter", t, pv, model, current))
        if information:
            if current[criterion] is not None and current[criterion] < best:
                best, stale = current[criterion], 0
            else:
                stale += 1
            if not hierarchy and stale >= 8:
                break  # without the hierarchy, 8 steps that do not improve the criterion end the search
    if information:
        values = [(entry[criterion], i) for i, entry in enumerate(steps) if entry[criterion] is not None]
        if not values:
            raise ValueError("No step's model leaves enough rows for AICc." if method == "forwardAicc" else "No step's model leaves an error for BIC.")
        index = min(values)[1]
        model = steps[index]["model"]
    else:
        index = len(steps) - 1 if steps else None
    return {**chosen, "steps": steps, "chosen": index}, model


if selection is None:
    result = fit_model(list(range(len(terms))))
else:
    chosen, model = select(selection)
    result = fit_model(model)
    result["selection"] = chosen
    every = [col["name"] for col in continuous] + [cat["name"] for cat in categorical]
    for number, entry in enumerate(chosen["steps"], 1):
        shown = {"enter": "enters", "remove": "leaves", None: "starts with every term"}[entry["action"]]
        name = "" if entry["term"] is None else "*".join(every[f] for f in terms[entry["term"]]) + " "
        print(f"Step {number}: {name}{shown}" + ("" if entry["p"] is None else f" (p = {entry['p']:.4g})"))
coefficients, s, regression = result["coefficients"], result["s"], result["regression"]
names = [col["name"] for col in continuous] + [cat["name"] for cat in categorical]
for entry in coefficients:
    label = "Constant" if entry["term"] is None else "*".join(names[f] for f in terms[entry["term"]])
    if entry["levels"]:
        cats = [f - c for f in terms[entry["term"]] if f >= c]
        label += " (" + ", ".join(categorical[g]["levels"][lv] for g, lv in zip(cats, entry["levels"])) + ")"
    shown = "aliased" if entry["aliased"] else "beyond the doubles" if entry["coef"] is None else format(entry["coef"], ".6g")
    print(f"{label}: {shown}")
if s is not None and result["rSquared"] is not None:
    print(f"S = {s:.6g}, R-sq = {100 * result['rSquared']:.2f}%")
if regression["p"] is not None:
    print(f"Regression: F = {regression['f']:.6g}, p = {regression['p']:.4g}")
for at in result.get("predictions", []):
    shown = "beyond the doubles" if at["fit"] is None else format(at["fit"], ".6g")
    print(f"Row {at['row']}: fit {shown}" + (" (beyond the data)" if at["beyond"] else ""))
"#;

/// What Dunnett's comparisons add to the general linear model's script: Student's quantile,
/// one-way ANOVA's `DUNNETT_CODE`, and the comparisons themselves.
const T_ISF: &str = r#"
def t_isf(tail, df):
    """The t with P(T > t) = tail on df degrees of freedom."""
    return -stats.t.ppf(tail, df)


"#;

const CONTROL_CODE: &str = r#"def product_sizes(cov, two):
    """What the comparisons' covariances (in exact fractions, over the error's variance) give Dunnett's
    distribution, which holds when their correlations are products l_i*l_j: each l^2/(1 - l^2), a level's
    size against a control of one, with l_i^2 = r_ij*r_ik/r_jk. None when they are no such products."""
    m = len(cov)
    if m == 1:
        return [1.0]
    r2 = [[cov[i][j] ** 2 / (cov[i][i] * cov[j][j]) for j in range(m)] for i in range(m)]
    r = [[signed_root(cov[i][j], r2[i][j]) for j in range(m)] for i in range(m)]
    if not two and any(v < 0 for row in r for v in row):
        return None
    if m == 2:
        rest = float(1 - r2[0][1]) / (1 + abs(r[0][1]))  # 1 - |r|, its digits kept
        return [abs(r[0][1]) / rest] * 2 if rest > 1e-12 else None
    squares = []
    for i in range(m):
        # From the two others most correlated with each other.
        j, k = max(((j, k) for j in range(m) for k in range(j) if i not in (j, k)), key=lambda pair: abs(r[pair[0]][pair[1]]))
        square = cov[i][j] * cov[i][k] / (cov[j][k] * cov[i][i]) if cov[j][k] else Fraction(-1)
        if not 0 <= square < 1 - Fraction(1, 10**12):
            return None
        squares.append(square)
    first = max(range(m), key=lambda i: squares[i])
    signs = [-1 if i != first and cov[i][first] < 0 else 1 for i in range(m)]
    if any(abs(r[i][j] - signs[i] * signs[j] * root(squares[i] * squares[j])) > 1e-12 for i in range(m) for j in range(i)):
        return None
    return [float(square / (1 - square)) for square in squares]


def with_control(others, cov, gaps, df, usable):
    """Dunnett's comparisons of these levels' fitted means with the control's, each difference with its
    standard error in gaps; none (exact False) when their correlations give no exact answer."""
    two, tail = alternative == "not-equal", 1 - confidence
    sizes = product_sizes(cov, two)
    if sizes is None:
        return {"critical": None, "confidence": None, "exact": False, "pairs": []}
    d = dunnett_isf(tail, sizes, 1.0, df, two) if usable else None
    pairs = []
    for level, (diff, se) in zip(others, gaps):
        diff = to_float(diff)
        tv = diff / se if usable and se else None
        toward = None if tv is None else {"not-equal": abs(tv), "greater": tv, "less": -tv}[alternative]
        pairs.append({"i": control, "j": level, "diff": diff, "se": se,
                      "lower": diff - d * se if usable and alternative != "less" else None,
                      "upper": diff + d * se if usable and alternative != "greater" else None,
                      "t": tv, "p": None if tv is None else dunnett_sf(toward, sizes, 1.0, df, two)})
    each = 1 - (2 if two else 1) * stats.t.sf(d, df) if usable else None
    return {"critical": d, "confidence": each, "exact": True, "pairs": pairs}


"#;

const CONTROL_IN_MODEL: &str = r#"    # Dunnett's comparisons of one factor's fitted means with its control level's.
    for entry, term_rows in zip(means, rows_of):
        if list(terms[entry["term"]]) != [c + compared]:
            continue
        others = [level for level in range(len(term_rows)) if level != control]
        apart = [[x - z for x, z in zip(term_rows[level], term_rows[control])] for level in others]
        half = [[sum(inverse[a][bb] * x[bb] for bb in range(p)) for a in range(p)] for x in apart]
        cov = [[sum(z * v for z, v in zip(x, column)) for column in half] for x in apart]
        out["dunnett"] = {"term": entry["term"], "factor": compared,
                          **with_control(others, cov, [estimate(x) for x in apart], df, mse > 0 and df > 0)}
    if not want_comparisons:
        return
"#;

const CONTROL_PRINTED: &str = r#"for pair in result.get("dunnett", {}).get("pairs", []):
    names = categorical[compared]["levels"]
    if pair["p"] is not None:
        print(f"Dunnett: {names[pair['j']]} - {names[pair['i']]} = {pair['diff']:.6g}, T = {pair['t']:.4g}, adjusted p = {pair['p']:.4g}")
for at in result.get("predictions", []):
"#;

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

/// A categorical predictor's levels in the rows used, in the column's natural order, and each
/// row's level.
struct Factor {
    name: String,
    levels: Vec<String>,
    codes: Vec<usize>,
}

/// The rows to predict at: each continuous predictor's values, each categorical predictor's level
/// (by its place among the levels fitted) and each row's number.
pub(crate) struct NewRows {
    pub x: Vec<Vec<f64>>,
    pub codes: Vec<Vec<usize>>,
    pub rows: Vec<usize>,
}

/// The rows where the response, every predictor and the weight have a value: the response, the
/// continuous predictors, the categorical ones, the weights and the rows' numbers; and, when asked
/// for, the rows to predict at.
struct Observations {
    y: Vec<f64>,
    x: Vec<Vec<f64>>,
    factors: Vec<Factor>,
    weights: Option<Vec<f64>>,
    rows: Vec<usize>,
    new: Option<NewRows>,
}

/// The rows with every predictor but no response (a blank, text, or past the response column's
/// end) and for which `also` holds: their continuous values and the levels of their categorical
/// predictors among the levels fitted (`levels`, by group index), which each must be.
pub(crate) fn new_rows(
    response_present: impl Fn(usize) -> bool,
    continuous: &[&[super::CellValue]],
    groups: &[super::graphs::GroupIndex],
    levels: &[Vec<usize>],
    also: impl Fn(usize) -> bool,
) -> Result<NewRows, String> {
    let end = continuous.iter().map(|c| c.len()).chain(groups.iter().map(|g| g.of.len())).max().unwrap_or(0);
    let mut new = NewRows { x: vec![Vec::new(); continuous.len()], codes: vec![Vec::new(); groups.len()], rows: Vec::new() };
    'rows: for i in 0..end {
        if response_present(i) || !also(i) {
            continue;
        }
        let mut values = Vec::new();
        for column in continuous {
            let Some(v) = column.get(i).and_then(finite) else { continue 'rows };
            values.push(v);
        }
        let mut codes = Vec::new();
        for (group, present) in groups.iter().zip(levels) {
            let Some(g) = group.of.get(i).copied().flatten() else { continue 'rows };
            let Some(code) = present.iter().position(|&q| q == g) else {
                return Err(format!(
                    "Row {} has {} = {}, a level not in the rows fitted, so the model cannot predict there.",
                    i + 1,
                    group.name,
                    group.labels[g]
                ));
            };
            codes.push(code);
        }
        for (column, v) in new.x.iter_mut().zip(values) {
            column.push(v);
        }
        for (column, code) in new.codes.iter_mut().zip(codes) {
            column.push(code);
        }
        new.rows.push(i + 1);
    }
    Ok(new)
}

/// The new rows as Python's dictionary of lists, or None.
pub(crate) fn new_rows_py(new: Option<&NewRows>) -> String {
    let Some(new) = new else { return "None".to_owned() };
    let codes = |codes: &Vec<usize>| format!("[{}]", codes.iter().map(usize::to_string).collect::<Vec<_>>().join(", "));
    format!(
        "{{\"continuous\": [{}], \"categorical\": [{}], \"rows\": [{}]}}",
        new.x.iter().map(|values| py_list(values)).collect::<Vec<_>>().join(", "),
        new.codes.iter().map(codes).collect::<Vec<_>>().join(", "),
        new.rows.iter().map(usize::to_string).collect::<Vec<_>>().join(", "),
    )
}

/// The new rows as the engine's `predict`, and as the meta keeps them to show their settings.
pub(crate) fn new_rows_json(new: &NewRows, levels: &[Vec<String>]) -> (Value, Value) {
    let input = json!({ "continuous": new.x, "categorical": new.codes, "rows": new.rows });
    let shown = json!({
        "rows": new.rows,
        "continuous": new.x,
        "categorical": new
            .codes
            .iter()
            .zip(levels)
            .map(|(codes, levels)| codes.iter().map(|&c| levels[c].clone()).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
    });
    (input, shown)
}

fn observations(
    worksheet: &Worksheet,
    settings: &FitRegressionSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Observations, String> {
    let response = values_of(worksheet, settings.response);
    let continuous: Vec<_> = settings.continuous.iter().map(|&column| values_of(worksheet, column)).collect();
    let groups: Vec<_> = settings
        .categorical
        .iter()
        .map(|&column| group_index(worksheet, Some(column), regional, natural).ok_or("A categorical predictor is not in the worksheet."))
        .collect::<Result<_, _>>()?;
    let weights = settings.weights.map(|column| values_of(worksheet, column));
    let rows_in = response.len();
    let mut used = Vec::new();
    'rows: for i in 0..rows_in {
        if response.get(i).and_then(finite).is_none() || weights.is_some_and(|w| w.get(i).and_then(finite).is_none()) {
            continue;
        }
        for column in &continuous {
            if column.get(i).and_then(finite).is_none() {
                continue 'rows;
            }
        }
        for group in &groups {
            if group.of.get(i).copied().flatten().is_none() {
                continue 'rows;
            }
        }
        used.push(i);
    }
    let y = used.iter().filter_map(|&i| finite(&response[i])).collect();
    let x = continuous.iter().map(|column| used.iter().filter_map(|&i| finite(&column[i])).collect()).collect();
    // The levels seen in the rows used, in the column's order.
    let present: Vec<Vec<usize>> = groups
        .iter()
        .map(|group| {
            let mut present: Vec<usize> = used.iter().filter_map(|&i| group.of[i]).collect();
            present.sort_unstable();
            present.dedup();
            present
        })
        .collect();
    if present.iter().any(|levels| levels.len() > MOST_LEVELS) {
        return Err(format!("A categorical predictor may have at most {MOST_LEVELS} levels."));
    }
    let factors = groups
        .iter()
        .zip(&present)
        .map(|(group, present)| Factor {
            name: group.name.clone(),
            levels: present.iter().map(|&g| group.labels[g].clone()).collect(),
            codes: used.iter().filter_map(|&i| group.of[i]).map(|g| present.iter().position(|&q| q == g).unwrap_or(0)).collect(),
        })
        .collect();
    let w = weights.map(|column| used.iter().filter_map(|&i| finite(&column[i])).collect());
    let new = if settings.predict {
        Some(new_rows(|i| response.get(i).and_then(finite).is_some(), &continuous, &groups, &present, |_| true)?)
    } else {
        None
    };
    Ok(Observations { y, x, factors, weights: w, rows: used.iter().map(|i| i + 1).collect(), new })
}

/// The run of Fit regression model: its Python, its meta and the engine's input.
pub fn fit_regression_script(
    worksheet: &Worksheet,
    settings: &FitRegressionSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let terms = if settings.effects {
        glm_terms(&settings.model, settings.continuous.len(), settings.categorical.len())
            .ok_or("The model must be the main effects, two-way interactions or a full factorial.")?
    } else {
        model_terms(&settings.model, settings.continuous.len(), settings.categorical.len())
            .ok_or("The model must be linear, with interactions or quadratic.")?
    };
    let Observations { y, x, factors, weights, rows, new } = observations(worksheet, settings, regional, natural)?;
    let response = variable_name(worksheet, settings.response);
    let continuous_names: Vec<String> = settings.continuous.iter().map(|&column| variable_name(worksheet, column)).collect();
    let weights_name = settings.weights.map(|column| variable_name(worksheet, column));
    let continuous_py: Vec<String> = continuous_names
        .iter()
        .zip(&x)
        .map(|(name, values)| format!("    {{\"name\": {}, \"values\": {}}},", json_text(name), py_list(values)))
        .collect();
    let categorical_py: Vec<String> = factors
        .iter()
        .map(|f| {
            format!(
                "    {{\"name\": {}, \"levels\": {}, \"codes\": [{}]}},",
                json_text(&f.name),
                json_texts(&f.levels),
                f.codes.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")
            )
        })
        .collect();
    let selection = (settings.selection != "none").then(|| {
        let (enter, remove) = selection_alphas(settings);
        json!({"method": settings.selection, "alphaEnter": enter, "alphaRemove": remove, "hierarchical": settings.hierarchical})
    });
    let py_alpha = |a: Option<f64>| a.map_or_else(|| "None".to_owned(), js::number_to_string);
    let selection_py = selection.as_ref().map_or_else(
        || "None".to_owned(),
        |_| {
            let (enter, remove) = selection_alphas(settings);
            format!(
                "{{\"method\": {}, \"alphaEnter\": {}, \"alphaRemove\": {}, \"hierarchical\": {}}}",
                json_text(&settings.selection),
                py_alpha(enter),
                py_alpha(remove),
                if settings.hierarchical { "True" } else { "False" }
            )
        },
    );
    // Dunnett's factor and its control level by their places, with the alternative.
    let control = match &settings.control {
        None => None,
        Some(asked) => {
            let factor = settings
                .categorical
                .iter()
                .position(|&column| column == asked.factor)
                .ok_or("Dunnett's comparisons are of one of the factors.")?;
            let level = match &asked.level {
                None => 0,
                Some(name) => factors[factor]
                    .levels
                    .iter()
                    .position(|level| level == name)
                    .ok_or_else(|| format!("Dunnett's comparisons need a control that is one of the levels; {name} is not."))?,
            };
            Some((factor, level, asked.alternative.as_str()))
        }
    };
    let title = if settings.effects { "General linear model" } else { "Fit regression model" };
    let py_bool = |b: bool| if b { "True" } else { "False" };
    let mut code = format!(
        "# {title} of {response}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport itertools\nimport math\nfrom fractions import Fraction\n\nfrom scipy import integrate, special, stats\n\n# The response ({response}) in the rows where every value is present.\ny = {}\n# The continuous predictors.\ncontinuous = [\n{}\n]\n# The categorical predictors: their levels (the first the reference) and each row's level.\ncategorical = [\n{}\n]\n# The terms: each a list of predictors, the continuous first (0, 1, ...), then the categorical.\nterms = {}\nweights = {}\nrows = [{}]  # each row's place in the worksheet\n# How the terms are chosen (None: every term is in the model).\nselection = {}\n# The rows to predict at (None: none): each continuous predictor's values and each categorical one's level.\npredict = {}\nconfidence = {}  # the confidence level of the intervals\n# The general linear model's (1, 0, -1) coding of the categorical predictors (False: (1, 0) against the first level),\n# and whether to give its fitted means and Tukey's comparisons of them.\neffects = {}\nwant_means = {}\nwant_comparisons = {}\n",
        py_list(&y),
        continuous_py.join("\n"),
        categorical_py.join("\n"),
        serde_json::to_string(&terms).unwrap_or_default(),
        weights.as_ref().map_or_else(|| "None".to_owned(), |w| py_list(w)),
        rows.iter().map(usize::to_string).collect::<Vec<_>>().join(", "),
        selection_py,
        new_rows_py(new.as_ref()),
        js::number_to_string(settings.level),
        py_bool(settings.effects),
        py_bool(settings.means),
        py_bool(settings.comparisons),
    );
    match control {
        None => code.push_str(SCRIPT),
        Some((factor, level, alternative)) => {
            code = code.replacen(
                "from scipy import integrate, special, stats",
                "import numpy as np\nfrom scipy import integrate, optimize, special, stats",
                1,
            );
            code.push_str(&format!(
                "# Dunnett's comparisons with a control: the factor, by its place in categorical, its control level, by its\n# place among the levels, and the differences from it looked for: \"not-equal\", \"greater\" or \"less\".\ncompared = {factor}\ncontrol = {level}\nalternative = \"{alternative}\"\n"
            ));
            let mut script = SCRIPT.to_owned();
            for (plain, more) in [
                ("    if not (want_means or want_comparisons) or any(aliased):\n", "    if any(aliased):\n"),
                ("    if not want_comparisons:\n        return\n", CONTROL_IN_MODEL),
                ("\nroot2 = math.sqrt(2)\n", &format!("\n{T_ISF}{DUNNETT_CODE}{CONTROL_CODE}root2 = math.sqrt(2)\n")),
                ("for at in result.get(\"predictions\", []):\n", CONTROL_PRINTED),
            ] {
                script = script.replacen(plain, more, 1);
            }
            code.push_str(&script);
        }
    }
    let levels: Vec<Vec<String>> = factors.iter().map(|f| f.levels.clone()).collect();
    let predicted = new.as_ref().map(|new| new_rows_json(new, &levels));
    let meta = json!({
        "response": response,
        "continuous": continuous_names,
        // Each continuous predictor's smallest and largest value, for the step plain words take.
        "ranges": x.iter().map(|values: &Vec<f64>| {
            let low = values.iter().copied().fold(f64::INFINITY, f64::min);
            let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            json!([low, high])
        }).collect::<Vec<_>>(),
        "categorical": factors.iter().map(|f| json!({ "name": f.name, "levels": f.levels })).collect::<Vec<_>>(),
        "terms": terms,
        "model": settings.model,
        "weights": weights_name,
        "residuals": settings.residuals,
        "selection": selection,
        "decimals": data_decimals(values_of(worksheet, settings.response).iter()),
        "predict": predicted.as_ref().map(|(_, shown)| shown.clone()),
        "level": js::number(&js::to_precision(100.0 * settings.level, 12)),
    });
    let mut meta = meta;
    if settings.effects {
        meta["effects"] = json!(true);
        meta["means"] = json!(settings.means);
        meta["comparisons"] = json!(settings.comparisons);
        if let Some((factor, level, alternative)) = control {
            meta["control"] = json!({ "factor": factor, "level": level, "alternative": alternative });
        }
    }
    let mut input = json!({
        "y": y,
        "continuous": x,
        "categorical": factors.iter().map(|f| json!({ "levels": f.levels, "codes": f.codes })).collect::<Vec<_>>(),
        "terms": terms,
        "weights": weights,
        "rows": rows,
        "selection": selection,
        "level": settings.level,
    });
    if let Some((predict, _)) = predicted {
        input["predict"] = predict;
    }
    if settings.effects {
        input["effects"] = json!(true);
        input["means"] = json!(settings.means);
        input["comparisons"] = json!(settings.comparisons);
        if let Some((factor, level, alternative)) = control {
            input["control"] = json!({ "factor": factor, "level": level, "alternative": alternative });
        }
    }
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

fn finish(result: Value) -> Option<statlab_data::json::Js> {
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// The names of the predictors (the continuous first) from the meta.
pub fn predictor_names(meta: &Value) -> Vec<String> {
    let continuous = meta["continuous"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_owned));
    let categorical = meta["categorical"].as_array().into_iter().flatten().filter_map(|v| v["name"].as_str().map(str::to_owned));
    continuous.chain(categorical).collect()
}

/// A term's name: its predictors joined by "*", as "Conc*Ratio" or "Temp*Temp".
pub fn term_name(names: &[String], term: &[usize]) -> String {
    term.iter().map(|&f| names.get(f).cloned().unwrap_or_default()).collect::<Vec<_>>().join("*")
}

/// A coefficient's name: its term, with the levels of its categorical predictors.
pub fn coefficient_name(meta: &Value, coefficient: &Value) -> Value {
    let Some(t) = coefficient["term"].as_u64() else { return p("regConstant") };
    let names = predictor_names(meta);
    let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
    let term: Vec<usize> =
        meta["terms"][t as usize].as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect();
    let mut name = term_name(&names, &term);
    let levels: Vec<String> = term
        .iter()
        .filter(|&&f| f >= continuous)
        .zip(coefficient["levels"].as_array().into_iter().flatten())
        .map(|(&f, level)| {
            meta["categorical"][f - continuous]["levels"][level.as_u64().unwrap_or(0) as usize].as_str().unwrap_or_default().to_owned()
        })
        .collect();
    if !levels.is_empty() {
        name = format!("{name} ({})", levels.join(", "));
    }
    json!(name)
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// The terms fitted, by their places among the candidates: every one when no selection ran.
pub fn fitted_terms(value: &Value, candidates: usize) -> Vec<usize> {
    if value["model"].is_array() { indices(&value["model"]) } else { (0..candidates).collect() }
}

/// The predictions' table: each new row's number and settings, the fit, its standard error, the
/// confidence interval, the prediction interval (`intervals`: least squares) and whether the
/// setting is beyond the data.
pub(crate) fn predictions_table(meta: &Value, value: &Value, intervals: bool) -> Option<Value> {
    let predictions = value["predictions"].as_array().filter(|list| !list.is_empty())?;
    let shown = &meta["predict"];
    let names = predictor_names(meta);
    let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
    let mut columns = vec![(p("regObs"), "count")];
    for (f, name) in names.iter().enumerate() {
        columns.push((m("regName", &[("name", json!(name))]), if f < continuous { "sig6" } else { "text" }));
    }
    let exposure = &shown["exposure"];
    if let Some(name) = meta["exposure"].as_str().filter(|_| exposure.is_array()) {
        columns.push((m("regName", &[("name", json!(name))]), "sig6"));
    }
    columns.extend([(p("regFit"), "sig6"), (p("regSeFit"), "sig4"), (p("regCiLower"), "sig6"), (p("regCiUpper"), "sig6")]);
    if intervals {
        columns.extend([(p("regPiLower"), "sig6"), (p("regPiUpper"), "sig6")]);
    }
    columns.push((p("regNote"), "text"));
    let rows = predictions
        .iter()
        .enumerate()
        .map(|(i, at)| {
            let mut row = vec![at["row"].clone()];
            for f in 0..names.len() {
                row.push(if f < continuous { shown["continuous"][f][i].clone() } else { shown["categorical"][f - continuous][i].clone() });
            }
            if exposure.is_array() && meta["exposure"].is_string() {
                row.push(exposure[i].clone());
            }
            row.extend([at["fit"].clone(), at["se"].clone(), at["lower"].clone(), at["upper"].clone()]);
            if intervals {
                row.extend([at["piLower"].clone(), at["piUpper"].clone()]);
            }
            row.push(if at["beyond"].as_bool() == Some(true) { p("regBeyond") } else { p("regEmpty") });
            row
        })
        .collect();
    let percent = num("number", &meta["level"]);
    Some(table(m("regPredictCaption", &[("percent", percent)]), &columns, rows))
}

/// The general linear model's tables: the sequential sums of squares, each term's fitted means and
/// each factor's Tukey comparisons with their grouping; and their readings.
fn glm_tables(meta: &Value, value: &Value, tables: &mut Vec<Value>, readings: &mut Vec<Value>) {
    let names = predictor_names(meta);
    let candidates = meta["terms"].as_array().cloned().unwrap_or_default();
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let line = |name: Value, line: &Value| {
        vec![name, line["df"].clone(), line["ss"].clone(), line["ms"].clone(), line["f"].clone(), line["p"].clone()]
    };
    if let Some(sequential) = value["sequential"].as_array() {
        readings.push(p("glmAdjustedNote"));
        let mut rows: Vec<Vec<Value>> =
            sequential.iter().zip(&candidates).map(|(test, term)| line(json!(term_name(&names, &indices(term))), test)).collect();
        rows.push(line(p("regError"), &value["error"]));
        rows.push(line(p("regTotal"), &value["total"]));
        tables.push(table(
            p("glmSeqCaption"),
            &[
                (p("regSource"), "text"),
                (p("regDf"), "count"),
                (p("glmSeqSs"), "sig6"),
                (p("glmSeqMs"), "sig6"),
                (p("regF"), "fixed2"),
                (p("regP"), "p"),
            ],
            rows,
        ));
    }
    let level = num("number", &meta["level"]);
    let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
    let level_name =
        |factor: usize, level: &Value| -> Value { meta["categorical"][factor]["levels"][level.as_u64().unwrap_or(0) as usize].clone() };
    let means = value["means"].as_array();
    if let Some(means) = means {
        for entry in means {
            let Some(term) = entry["term"].as_u64().and_then(|t| candidates.get(t as usize)) else { continue };
            let term = indices(term);
            let mut columns: Vec<(Value, &str)> =
                term.iter().map(|&f| (m("regName", &[("name", json!(names.get(f).cloned().unwrap_or_default()))]), "text")).collect();
            columns.extend([
                (p("glmMean"), "sig6"),
                (p("glmSeMean"), "sig4"),
                (m("glmCiHead", &[("level", level.clone())]), "interval:sig6"),
            ]);
            let rows = entry["means"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|at| {
                    let mut row: Vec<Value> = term
                        .iter()
                        .zip(at["levels"].as_array().into_iter().flatten())
                        .map(|(&f, l)| level_name(f - continuous, l))
                        .collect();
                    row.extend([at["mean"].clone(), at["se"].clone(), json!([at["lower"], at["upper"]])]);
                    row
                })
                .collect();
            tables.push(table(
                m("glmMeansCaption", &[("response", response.clone()), ("term", json!(term_name(&names, &term)))]),
                &columns,
                rows,
            ));
        }
        readings.push(p("glmMeansNote"));
    } else if !value["dunnett"].is_object()
        && (meta["means"].as_bool() == Some(true) || meta["comparisons"].as_bool() == Some(true) || meta["control"].is_object())
    {
        readings.push(p("glmNoMeans"));
    }
    let level_value = meta["level"].as_f64().unwrap_or(95.0) / 100.0;
    let alpha = crate::views::plain::alpha_of(level_value);
    let mut grouped = false;
    for comparison in value["comparisons"].as_array().into_iter().flatten() {
        let factor = comparison["factor"].as_u64().unwrap_or(0) as usize;
        let factor_name = json!(names.get(continuous + factor).cloned().unwrap_or_default());
        let pairs = comparison["pairs"].as_array().cloned().unwrap_or_default();
        let fitted = means
            .into_iter()
            .flatten()
            .find(|entry| entry["term"] == comparison["term"])
            .and_then(|entry| entry["means"].as_array().cloned())
            .unwrap_or_default();
        if let Some(groups) = comparison["grouping"].as_array().filter(|groups| groups.len() == fitted.len()) {
            let mean_of = |i: usize| fitted[i]["mean"].as_f64().unwrap_or(f64::NAN);
            let mut order: Vec<usize> = (0..fitted.len()).collect();
            order.sort_by(|&a, &b| mean_of(b).total_cmp(&mean_of(a)).then(a.cmp(&b)));
            tables.push(table(
                m("glmGroupingCaption", &[("factor", factor_name.clone()), ("level", level.clone())]),
                &[(p("anovaLevel"), "text"), (p("glmMean"), "sig6"), (p("anovaGrouping"), "text")],
                order.iter().map(|&i| vec![level_name(factor, &json!(i)), fitted[i]["mean"].clone(), groups[i].clone()]).collect(),
            ));
        }
        let rows = pairs
            .iter()
            .map(|pair| {
                vec![
                    m("anovaPairName", &[("first", level_name(factor, &pair["j"])), ("second", level_name(factor, &pair["i"]))]),
                    pair["diff"].clone(),
                    pair["se"].clone(),
                    json!([pair["lower"], pair["upper"]]),
                    pair["t"].clone(),
                    pair["p"].clone(),
                ]
            })
            .collect();
        tables.push(table(
            m("glmTukeyCaption", &[("factor", factor_name.clone())]),
            &[
                (p("anovaPairs"), "text"),
                (p("anovaDifference"), "sig6"),
                (p("anovaSeDifference"), "sig4"),
                (m("glmSimultaneousHead", &[("level", level.clone())]), "interval:sig6"),
                (p("anovaTValue"), "fixed2"),
                (p("anovaAdjustedP"), "p"),
            ],
            rows,
        ));
        let tested = pairs.iter().filter(|pair| pair["p"].is_number()).count();
        let Some(individual) = comparison["confidence"].as_f64().filter(|_| tested > 0) else {
            readings.push(m("anovaNoComparison", &[("method", p("anovaTukey"))]));
            continue;
        };
        let significant = pairs.iter().filter(|pair| pair["p"].as_f64().is_some_and(|pv| pv < alpha)).count();
        let mut values = vec![
            ("factor", factor_name),
            ("alpha", num("number", &json!(alpha))),
            ("level", num("percent", &json!(level_value))),
            ("individual", num("percent", &json!(js::number(&js::to_precision(individual, 4))))),
        ];
        if significant > 0 {
            values.extend([("count", json!(significant.to_string())), ("pairs", json!(pairs.len().to_string()))]);
        }
        let key = match (significant, pairs.len()) {
            (0, _) => "glmTukeyNone",
            (_, 1) => "glmTukeyDifferOne",
            _ => "glmTukeyDiffer",
        };
        readings.push(m(key, &values));
        grouped |= comparison["grouping"].is_array();
    }
    if grouped {
        readings.push(p("anovaGroupingNote"));
    }
    // Dunnett's comparisons with a control.
    let comparison = &value["dunnett"];
    if let Some(factor) = comparison["factor"].as_u64().map(|factor| factor as usize) {
        let levels = &meta["categorical"][factor]["levels"];
        let asked = &meta["control"];
        let factor_name = json!(names.get(continuous + factor).cloned().unwrap_or_default());
        let control = asked["level"].as_u64().map_or(Value::Null, |level| levels[level as usize].clone());
        if comparison["exact"].as_bool() == Some(true) {
            let shown = DunnettShown {
                caption: m("glmDunnettCaption", &[("factor", factor_name), ("control", control)]),
                formats: ["sig6", "sig4", "interval:sig6"],
            };
            let given = json!({
                "names": levels,
                "level": level_value,
                "control": asked["level"],
                "alternative": asked["alternative"],
            });
            read_dunnett(&given, comparison, shown, tables, readings);
        } else {
            readings.push(m("glmDunnettNone", &[("factor", factor_name), ("control", control)]));
        }
    }
}

/// The steps of a selection as a table, if it took any; `name` names a candidate by its place.
pub(crate) fn steps_table(selection: &Value, name: &dyn Fn(usize) -> Value) -> Option<Value> {
    let steps = selection["steps"].as_array().filter(|steps| !steps.is_empty())?;
    let chosen = selection["chosen"].as_u64().map(|c| c as usize);
    Some(table(
        p("fitStepsCaption"),
        &[
            (p("fitStep"), "count"),
            (p("fitChange"), "text"),
            (p("regP"), "p"),
            (p("regS"), "sig6"),
            (p("regRsq"), "fixed2"),
            (p("regRsqAdj"), "fixed2"),
            (p("regRsqPred"), "fixed2"),
            (p("fitCp"), "fixed2"),
            (p("fitAicc"), "fixed2"),
            (p("fitBic"), "fixed2"),
        ],
        steps
            .iter()
            .enumerate()
            .map(|(i, step)| {
                let name = step["term"].as_u64().map(|t| name(t as usize)).unwrap_or_default();
                let mut change = match step["action"].as_str() {
                    Some("enter") => m("fitEnter", &[("term", name)]),
                    Some("remove") => m("fitRemove", &[("term", name)]),
                    _ => p("fitStart"),
                };
                if chosen == Some(i) && steps.len() > 1 {
                    change = m("fitKept", &[("change", change)]);
                }
                let pct = |key: &str| step[key].as_f64().map_or(Value::Null, |r| json!(100.0 * r));
                vec![
                    json!(i + 1),
                    change,
                    step["p"].clone(),
                    step["s"].clone(),
                    pct("rSquared"),
                    pct("rSquaredAdj"),
                    pct("rSquaredPred"),
                    step["cp"].clone(),
                    step["aicc"].clone(),
                    step["bic"].clone(),
                ]
            })
            .collect(),
    ))
}

/// Fit regression model's result, from the engine's output and the builder's meta.
pub fn read_fit_regression(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    use crate::views::plain::fit_regression as words;
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let coefficients = value["coefficients"].as_array()?;
    let term_tests = value["terms"].as_array()?;
    let candidates = meta["terms"].as_array()?;
    let model = fitted_terms(&value, candidates.len());
    if coefficients.is_empty() || term_tests.len() != model.len() || model.iter().any(|&t| t >= candidates.len()) {
        return None;
    }
    let terms: Vec<&Value> = model.iter().map(|&t| &candidates[t]).collect();
    let names = predictor_names(&meta);
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let mut tables = Vec::new();
    // The categorical predictors' levels.
    let factors = meta["categorical"].as_array().cloned().unwrap_or_default();
    if !factors.is_empty() {
        tables.push(table(
            p("fitFactorCaption"),
            &[(p("fitFactor"), "text"), (p("fitLevels"), "count"), (p("fitValues"), "text")],
            factors
                .iter()
                .map(|f| {
                    let levels: Vec<String> =
                        f["levels"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_owned)).collect();
                    vec![f["name"].clone(), json!(levels.len()), json!(levels.join(", "))]
                })
                .collect(),
        ));
    }
    // The coefficients.
    tables.push(table(
        p("regCoefCaption"),
        &[
            (p("regTerm"), "text"),
            (p("regCoef"), "sig6"),
            (p("regSeCoef"), "sig4"),
            (p("regT"), "fixed2"),
            (p("regP"), "p"),
            (p("fitVif"), "fixed2"),
        ],
        coefficients
            .iter()
            .map(|c| vec![coefficient_name(&meta, c), c["coef"].clone(), c["se"].clone(), c["t"].clone(), c["p"].clone(), c["vif"].clone()])
            .collect(),
    ));
    // The model summary.
    let pct = |key: &str| value[key].as_f64().map_or(Value::Null, |r| json!(100.0 * r));
    tables.push(table(
        p("regSummaryCaption"),
        &[
            (p("regS"), "sig6"),
            (p("regRsq"), "fixed2"),
            (p("regRsqAdj"), "fixed2"),
            (p("regRsqPred"), "fixed2"),
            (p("fitAicc"), "fixed2"),
            (p("fitBic"), "fixed2"),
        ],
        vec![vec![
            value["s"].clone(),
            pct("rSquared"),
            pct("rSquaredAdj"),
            pct("rSquaredPred"),
            value["aicc"].clone(),
            value["bic"].clone(),
        ]],
    ));
    // The steps of the selection.
    let step_name = |t: usize| candidates.get(t).map(|term| json!(term_name(&names, &indices(term)))).unwrap_or_default();
    tables.extend(steps_table(&value["selection"], &step_name));
    // The analysis of variance, each term's line its adjusted sums of squares.
    let line = |name: Value, line: &Value| {
        vec![name, line["df"].clone(), line["ss"].clone(), line["ms"].clone(), line["f"].clone(), line["p"].clone()]
    };
    let mut anova = vec![line(p("regRegression"), &value["regression"])];
    for (term, test) in terms.iter().zip(term_tests) {
        anova.push(line(m("fitIndent", &[("name", json!(term_name(&names, &indices(term))))]), test));
    }
    anova.push(line(p("regError"), &value["error"]));
    if value["lackOfFit"].is_object() && value["pureError"].is_object() {
        anova.push(line(p("fitLackOfFit"), &value["lackOfFit"]));
        anova.push(line(p("fitPureError"), &value["pureError"]));
    }
    anova.push(line(p("regTotal"), &value["total"]));
    tables.push(table(
        p("regAnovaCaption"),
        &[
            (p("regSource"), "text"),
            (p("regDf"), "count"),
            (p("fitAdjSs"), "sig6"),
            (p("fitAdjMs"), "sig6"),
            (p("regF"), "fixed2"),
            (p("regP"), "p"),
        ],
        anova,
    ));
    let effects = meta["effects"].as_bool() == Some(true);
    let mut glm_readings = Vec::new();
    if effects {
        glm_tables(&meta, &value, &mut tables, &mut glm_readings);
    }
    // The predictions at the rows with no response.
    if let Some(table) = predictions_table(&meta, &value, true) {
        tables.push(table);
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
    // The readings: the selection, the equations, the model's and the terms' tests, R-sq and what was left out.
    let mut readings = words::selection_readings(&meta, &value);
    if effects {
        readings.push(p("glmCodingNote"));
    }
    readings.extend(words::equations(&meta, &value));
    if let Some(p_value) = value["regression"]["p"].as_f64() {
        readings.push(m(
            if p_value < words::ALPHA { "fitModelShown" } else { "fitModelNone" },
            &[("p", num("p", &json!(p_value))), ("response", response.clone())],
        ));
    }
    let significant: Vec<Value> = terms
        .iter()
        .zip(term_tests)
        .filter(|(_, test)| test["p"].as_f64().is_some_and(|p_value| p_value < words::ALPHA))
        .map(|(term, _)| json!(term_name(&names, &indices(term))))
        .collect();
    if value["regression"]["p"].is_number() {
        readings.push(if significant.is_empty() {
            p("fitTermsNone")
        } else {
            m("fitTermsShown", &[("terms", crate::views::plain::list(significant))])
        });
    }
    if let Some(r2) = value["rSquared"].as_f64() {
        readings.push(m("regRsqReading", &[("rsq", num("fixed2", &json!(100.0 * r2))), ("response", response.clone())]));
    }
    if let Some(p_value) = value["lackOfFit"]["p"].as_f64() {
        readings.push(m(if p_value < words::ALPHA { "fitLackShown" } else { "fitLackNone" }, &[("p", num("p", &json!(p_value)))]));
    }
    let aliased: Vec<Value> =
        coefficients.iter().filter(|c| c["aliased"].as_bool() == Some(true)).map(|c| coefficient_name(&meta, c)).collect();
    if !aliased.is_empty() {
        readings.push(m("fitAliasedReading", &[("terms", crate::views::plain::list(aliased))]));
    }
    if !unusual.is_empty() {
        readings.push(m("regUnusualReading", &[("count", num("count", &json!(unusual.len())))]));
    }
    readings.extend(glm_readings);
    // The four plots of the residuals.
    let (curves, histograms) = if meta["residuals"].as_bool() != Some(false) { residual_plots(&value) } else { (Vec::new(), Vec::new()) };
    let (plain, details) = if effects {
        crate::views::plain::general_linear_model::glm_story(&meta, &value)
    } else {
        words::fit_regression_story(&meta, &value)
    };
    let mut entries = vec![
        ("regRsqTerm", "glossaryRegRsq"),
        ("regSTerm", "glossaryRegS"),
        ("fitVifTerm", "glossaryFitVif"),
        ("fitLackTerm", "glossaryFitLack"),
        ("regResidTerm", "glossaryRegResid"),
    ];
    if value["selection"]["method"].is_string() {
        entries.extend([("fitStepwiseTerm", "glossaryFitStepwise"), ("fitCpTerm", "glossaryFitCp")]);
    }
    if value["means"].is_array() {
        entries.push(("glmTermsMeans", "glossaryGlmMean"));
    }
    if value["dunnett"]["exact"].as_bool() == Some(true) {
        entries.push(("anovaDunnett", "glossaryAnovaDunnett"));
    }
    finish(json!({
        "kind": "test",
        "command": if effects { "stat.anova.glm" } else { "stat.regression.fit" },
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "curves": curves,
        "histograms": histograms,
        "readings": readings,
        "glossary": glossary(&entries),
    }))
}
