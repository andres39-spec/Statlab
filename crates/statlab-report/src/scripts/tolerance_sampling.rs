//! Stat › Quality Tools › Tolerance intervals and Acceptance sampling (P8e). The builders write
//! Show-code Python that works each result out as the Rust engine does (statlab-engine's
//! `tolerance_sampling.rs`): the normal method's factor by Odeh, Chou and Owen's integral or the
//! noncentral t, solved by brentq as the engine solves it, the nonparametric method's order
//! statistics from the incomplete beta function, and the Anderson-Darling test; and an
//! acceptance plan's chance of acceptance from the binomial (by the incomplete beta function in
//! p itself), the hypergeometric (as a ratio of binomial probabilities, which keeps its digits in
//! large lots) or the Poisson distribution, the plan searched as the engine searches it, and the
//! AOQL where the slope of p·Pa(p) is 0. Also the engine's input, and the readers that turn the
//! engine's output into "test" results.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::power::NCT;
use super::python_parts::{BINS_CODE, anderson_darling_code};
use super::{Built, PythonScript, finite, json_text, values_of};

/// The settings of Tolerance intervals as the builder takes them; the shares as fractions.
#[derive(Clone, Debug, PartialEq)]
pub struct ToleranceIntervalSettings {
    pub columns: Vec<usize>,
    /// n, mean and standard deviation, in place of the columns.
    pub summary: Option<(f64, f64, f64)>,
    pub coverage: f64,
    pub confidence: f64,
    /// "two-sided", "lower" or "upper".
    pub interval: String,
}

/// The settings of Acceptance sampling as the builder takes them; the AQL and RQL as fractions.
#[derive(Clone, Debug, PartialEq)]
pub struct AcceptanceSettings {
    pub kind: String,
    pub mode: String,
    pub distribution: String,
    pub sigma: String,
    pub aql: f64,
    pub rql: f64,
    pub alpha: f64,
    pub beta: f64,
    pub lot: Option<f64>,
    pub sizes: Vec<f64>,
    pub acceptance: Vec<f64>,
}

const MOST_VALUES: usize = 1_000_000;

fn number(value: f64) -> String {
    js::number_to_string(value)
}

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), number)
}

const TOLERANCE_HEAD: &str = r#"EPS = np.finfo(float).eps


def upper_z(share):
    return -NormalDist().inv_cdf(share)


def ln(x):
    """ln x, −∞ at 0 (where a chance underflows), as the engine takes it."""
    return math.log(x) if x > 0 else -math.inf


def root(g, lo, hi):
    return optimize.brentq(g, lo, hi, xtol=1e-300, rtol=4 * EPS, maxiter=300)


def bracketed(gap, guess, step):
    """The root of a falling gap, stepping out from the guess by doubling steps, then brentq."""
    lo, hi, width = guess - step, guess + step, step
    for _ in range(200):
        at_lo, at_hi = gap(lo), gap(hi)
        if math.isnan(at_lo) or math.isnan(at_hi):
            return math.nan
        if at_lo >= 0 >= at_hi:
            return root(gap, lo, hi)
        width *= 2
        if at_lo < 0:
            lo, hi = lo - width, lo
        else:
            lo, hi = hi, hi + width
    return math.nan


# The normal method, two-sided: x̄ ± k·s covers at least 1 − q of the population when
# k·s/σ ≥ r(z), r the half-width with Φ(z + r) − Φ(z − r) = 1 − q, z the mean's error in σ, so
# P(coverage < 1 − q) = √(2/π) ∫₀^∞ P_χ²ν(ν r(u/√n)²/k²) e^(−u²/2) du (Odeh, Chou and Owen).
def half_width(z, share):
    ln_q = math.log(share)
    gap = lambda r: np.logaddexp(special.log_ndtr(-(r + z)), special.log_ndtr(-(r - z))) - ln_q
    lo, hi = max(z + upper_z(share), 0.0), z + upper_z(share / 2)
    if gap(lo) <= 0:
        return lo
    if gap(hi) >= 0:
        return hi
    return optimize.brentq(gap, lo, hi, xtol=1e-300, rtol=4 * EPS, maxiter=200)


def two_sided_less(k, n, share):
    """P(x̄ ± k·s from n values covers less than 1 − share)."""
    nu = n - 1
    g = lambda u: special.gammainc(nu / 2, nu * (half_width(u / math.sqrt(n), share) / k) ** 2 / 2) * math.exp(-u * u / 2)
    total = integrate.quad(g, 0, 13, epsabs=0, epsrel=2e-14, limit=200)[0]
    return min(max(total * math.sqrt(2 / math.pi), 0.0), 1.0)


def two_sided_factor(n, q, a):
    """k₂ where P(coverage < 1 − q) = a, by brentq on ln k from Howe's approximation."""
    gap = lambda ln_k: ln(two_sided_less(math.exp(ln_k), n, q)) - math.log(a)
    nu = n - 1
    guess = math.log(upper_z(q / 2) * math.sqrt(nu * (1 + 1 / n) / (2 * special.gammaincinv(nu / 2, a))))
    return math.exp(bracketed(gap, guess, 0.25))


# The normal method, a bound: x̄ + k₁·s covers at least 1 − q when the noncentral t with
# ν = n − 1 and δ = z_{1−q}·√n is at most k₁·√n.
"#;

const TOLERANCE_BODY: &str = r#"

def one_sided_factor(n, q, a):
    """k₁: the noncentral t's upper a quantile over √n."""
    nu, delta = n - 1, upper_z(q) * math.sqrt(n)
    gap = lambda t: ln(nct_tail(t, nu, delta, True)) - math.log(a)
    guess = delta + upper_z(a) * math.sqrt(1 + delta * delta / (2 * nu))
    return bracketed(gap, guess, 0.1 * (1 + abs(guess))) / math.sqrt(n)


# The nonparametric method: order statistics j spacings apart cover a share distributed as
# Beta(j, n − j + 1), whatever the population, so they cover at least 1 − q with chance
# I_q(n − j + 1, j).
def spacings_coverage(j, n, q, at_least):
    if j >= n + 1:
        return 1.0 if at_least else 0.0
    return special.betainc(n - j + 1, j, q) if at_least else special.betaincc(n - j + 1, j, q)


def fewest_spacings(n, q, a, most):
    """The fewest spacings whose chance of covering less than 1 − q is at most a."""
    if spacings_coverage(most, n, q, False) > a:
        return most, False
    lo, hi = 0, most
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if spacings_coverage(mid, n, q, False) <= a:
            hi = mid
        else:
            lo = mid
    return hi, True


def moments(values):
    """The mean and s, from the deviations about the first value, so values a billion off keep
    the digits that differ."""
    origin = values[0]
    d = [v - origin for v in values]
    m = math.fsum(d) / len(d)
    return origin + m, math.sqrt(math.fsum((v - m) * (v - m) for v in d) / (len(d) - 1))


if not (0.01 <= coverage < 1 and 0 < confidence < 1):
    raise ValueError("The coverage and the confidence level are between 0 and 100.")
two = interval == "two-sided"
lower_side, upper_side = interval != "upper", interval != "lower"
q, a = 1 - coverage, 1 - confidence


def factor(n):
    return two_sided_factor(n, q, a) if two else one_sided_factor(n, q, a)


rows = []
if summary is not None:
    n, mean, sd = summary
    k = factor(n)
    rows.append({"name": None, "n": n, "mean": mean, "sd": sd, "k": k,
                 "lower": mean - k * sd if lower_side else None, "upper": mean + k * sd if upper_side else None})
for name, column in samples.items():
    values = sorted(v for v in column if v is not None)
    if len(values) < 2:
        raise ValueError(f"{name} needs at least 2 values.")
    n = len(values)
    mean, sd = moments(values)
    k = factor(n)
    j, _ = fewest_spacings(n, q, a, n + 1)
    if two:
        r = max((n + 1 - j) // 2, 1)
        achieved = spacings_coverage(n + 1 - 2 * r, n, q, True)
    else:
        r = max(n + 1 - j, 1)
        achieved = spacings_coverage(n + 1 - r, n, q, True)
    if sd > 0 and values[-1] > values[0]:
        x = np.array(values)
        ad = anderson_darling(x, mean, sd)
        p_value, bound = anderson_darling_p(ad, n)
        ad_p = {"value": p_value, "bound": bound}
    else:
        ad, ad_p = None, None
    bins = histogram(np.array(values), 0.0)
    rows.append({
        "name": name, "n": n, "mean": mean, "sd": sd, "k": k,
        "lower": mean - k * sd if lower_side else None, "upper": mean + k * sd if upper_side else None,
        "nonparametric": {"lower": values[r - 1] if lower_side else None, "upper": values[n - r] if upper_side else None,
                          "rank": r, "achieved": achieved, "reached": achieved >= confidence},
        "ad": ad, "adP": ad_p,
        "histogram": {"edges": bins["edges"].tolist(), "counts": bins["counts"].tolist()},
    })
result = {"samples": rows, "coverage": coverage, "confidence": confidence, "interval": interval}
for row in rows:
    lo = "" if row["lower"] is None else f"{row['lower']:.6g}"
    hi = "" if row["upper"] is None else f"{row['upper']:.6g}"
    print(f"{row['name'] or 'Summary'}: N {row['n']}, mean {row['mean']:.6g}, s {row['sd']:.6g}, k {row['k']:.6g}, "
          f"normal interval {lo} to {hi}")
"#;

/// Tolerance intervals: their Python, their meta and the engine's input.
pub fn tolerance_interval_script(worksheet: &Worksheet, settings: &ToleranceIntervalSettings) -> Result<Built, String> {
    let mut names = Vec::new();
    let mut samples: Vec<Vec<Option<f64>>> = Vec::new();
    for &index in &settings.columns {
        let values: Vec<Option<f64>> = values_of(worksheet, index).iter().map(finite).collect();
        if values.len() > MOST_VALUES {
            return Err(format!("A sample takes at most {MOST_VALUES} values."));
        }
        names.push(variable_name(worksheet, index));
        samples.push(values);
    }
    if samples.is_empty() && settings.summary.is_none() {
        return Err("Choose a column, or give the sample size, mean and standard deviation.".to_owned());
    }
    let list = |values: &[Option<f64>]| format!("[{}]", values.iter().map(|v| number_or_none(*v)).collect::<Vec<_>>().join(", "));
    let samples_code = names
        .iter()
        .zip(&samples)
        .map(|(name, values)| format!("    {}: {},", json_text(name), list(values)))
        .collect::<Vec<_>>()
        .join("\n");
    let summary_code =
        settings.summary.map_or_else(|| "None".to_owned(), |(n, mean, sd)| format!("({}, {}, {})", number(n), number(mean), number(sd)));
    let mut code = format!(
        "# Tolerance intervals, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\nfrom statistics import NormalDist\n\nimport numpy as np\nfrom scipy import integrate, optimize, special\n\n# Each sample's values, None where a value is missing.\nsamples = {{\n{samples_code}\n}}\nsummary = {summary_code}  # (n, mean, standard deviation) in place of the samples\ncoverage = {}  # the share of the population to cover\nconfidence = {}\ninterval = {}  # \"two-sided\", \"lower\" or \"upper\" (a bound)\n\n",
        number(settings.coverage),
        number(settings.confidence),
        json_text(&settings.interval),
    );
    code.push_str(BINS_CODE);
    code.push_str("\n\n");
    code.push_str(&anderson_darling_code());
    code.push_str("\n\n");
    code.push_str(TOLERANCE_HEAD);
    code.push_str(NCT);
    code.push_str(TOLERANCE_BODY);
    let mut input = json!({
        "samples": samples, "names": names, "coverage": settings.coverage, "confidence": settings.confidence,
        "interval": settings.interval,
    });
    if let Some((n, mean, sd)) = settings.summary {
        input["n"] = json!(n);
        input["mean"] = json!(mean);
        input["sd"] = json!(sd);
    }
    let decimals = settings.columns.iter().map(|&c| data_decimals(values_of(worksheet, c).iter())).max().unwrap_or(2);
    let meta = json!({
        "names": names, "decimals": decimals, "coverage": settings.coverage, "confidence": settings.confidence,
        "interval": settings.interval, "summary": settings.summary.is_some(),
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

const SAMPLING_BODY: &str = r#"EPS = np.finfo(float).eps


def z_upper(p):
    return -NormalDist().inv_cdf(p)


def lot_defectives(p):
    """The defectives a lot holds at a fraction p: round(pN)."""
    return math.floor(p * lot + 0.5)


def hypergeometric(k, n1, n2, events):
    """C(n1, k)·C(n2, events − k)/C(n1 + n2, events), as binomial probabilities' ratio."""
    share = events / (n1 + n2)
    return stats.binom.pmf(k, n1, share) * stats.binom.pmf(events - k, n2, share) / stats.binom.pmf(events, n1 + n2, share)


def pa_attributes(n, c, p, size):
    """Pa(p) = P(D ≤ c) for a sample of n."""
    if p <= 0 or (c >= n and distribution != "poisson"):
        return 1.0
    if distribution == "poisson":
        return special.gammaincc(c + 1, n * p)
    if distribution == "hypergeometric":
        big_d = lot_defectives(p)
        # Pa = P(d ≤ c), summed from the mode's side of c both ways with the ratios of neighbouring
        # terms until they fall away; a c far above the mode, whose own term underflows, starts at
        # the mode.
        top = min(c, big_d)
        low = max(n + big_d - size, 0)
        if top < low:
            return 0.0
        start = max(min(top, math.floor((n + 1) * (big_d + 1) / (size + 2))), low)
        first = hypergeometric(start, n, size - n, big_d)
        terms, total = [first], first
        d, term = start, first
        while d > 0:  # P(d − 1) = P(d)·d·(N − D − n + d)/((D − d + 1)(n − d + 1))
            nxt = term * d * (size - big_d - n + d) / ((big_d - d + 1) * (n - d + 1))
            if not nxt > 0 or (nxt < term and nxt < total * 1e-17):
                break
            term = nxt
            terms.append(term)
            total += term
            d -= 1
        d, term = start, first
        while d < top:  # P(d + 1) = P(d)·(D − d)(n − d)/((d + 1)(N − D − n + d + 1))
            nxt = term * (big_d - d) * (n - d) / ((d + 1) * (size - big_d - n + d + 1))
            if not nxt > 0 or (nxt < term and nxt < total * 1e-17):
                break
            term = nxt
            terms.append(term)
            total += term
            d += 1
        return min(math.fsum(terms), 1.0)
    if p >= 1:
        return 0.0
    return special.betaincc(c + 1, n - c, p)  # I_(1−p)(n − c, c + 1), from p itself


def smallest_n(c, size):
    """The smallest n with Pa(RQL) ≤ β for an acceptance number c, if any."""
    limit = size if distribution == "hypergeometric" else 1e9
    lo, hi = c, c + 1
    while pa_attributes(hi, c, rql, size) > beta:
        if hi >= limit:
            return None
        lo, hi = hi, min(hi * 2, limit)
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if pa_attributes(mid, c, rql, size) <= beta:
            hi = mid
        else:
            lo = mid
    return hi


def aoql(n, c):
    """The largest AOQ, p·Pa(p)·(N − n)/N, and the p where it falls."""
    share = (lot - n) / lot
    if distribution == "hypergeometric":
        best = (0.0, 0.0)
        for d in range(int(lot) + 1):
            p = d / lot
            v = p * pa_attributes(n, c, p, lot) * share
            if v > best[0]:
                best = (v, p)
            elif v < best[0]:
                break  # p·Pa(p) rises to one peak and falls after it
        return best

    # Elsewhere the peak is where Pa(p) − p·n·f(p) = 0, f the binomial probability of c in n − 1
    # or the Poisson probability of c at np.
    def h(p):
        density = stats.poisson.pmf(c, n * p) if distribution == "poisson" else stats.binom.pmf(c, n - 1, p)
        return pa_attributes(n, c, p, lot) - p * n * density

    # A binomial fraction stays below 1, where h(1) = 0 would be taken for the root.
    below_one = 1 - EPS / 2
    top = (c + 2) / n
    if distribution == "binomial":
        top = min(top, below_one)
    while h(top) > 0 and top < 1e300:
        top *= 2
        if distribution == "binomial" and top >= below_one:
            top = below_one
            break
    p = optimize.brentq(h, 0.0, top, xtol=1e-300, rtol=4 * EPS, maxiter=500)
    return p * pa_attributes(n, c, p, lot) * share, p


def grid(poisson):
    top = 2 * rql if poisson else min(2 * rql, 1.0)
    return [top * i / 100 for i in range(101)]


if not (0 < aql < rql and (distribution == "poisson" and kind == "attributes" or rql < 1)):
    raise ValueError("The AQL is above 0 and below the RQL, and the RQL below 100%.")
if not (0 < alpha < 0.5 and 0 < beta < 0.5):
    raise ValueError("The producer's and consumer's risks are between 0 and 0.5.")

if kind == "attributes":
    size = math.inf if lot is None else lot
    plan = None
    if mode == "create":
        found = None
        for c in range(5000):
            n = smallest_n(c, size)
            if n is None:
                break
            if pa_attributes(n, c, aql, size) >= 1 - alpha:
                found = (n, c)
                break
        if found is None:
            raise ValueError("No plan meets both risks; widen the gap between the AQL and the RQL, or raise a risk.")
        plan = {"n": found[0], "c": found[1]}
        plans = [found]
    ps = grid(distribution == "poisson")
    rows = []
    for n, c in plans:
        oc = [pa_attributes(n, c, p, size) for p in ps]
        row = {"n": n, "c": c, "paAql": pa_attributes(n, c, aql, size), "paRql": pa_attributes(n, c, rql, size), "oc": oc}
        if lot is not None:
            at = (lambda p: lot_defectives(p) / lot) if distribution == "hypergeometric" else (lambda p: p)
            for key, p in (("Aql", aql), ("Rql", rql)):
                pa = pa_attributes(n, c, p, size)
                row["aoq" + key] = at(p) * pa * (lot - n) / lot
                row["ati" + key] = n + (1 - pa) * (lot - n)
            row["aoql"], row["aoqlAt"] = aoql(n, c)
            row["aoq"] = [at(p) * pa * (lot - n) / lot for p, pa in zip(ps, oc)]
            row["ati"] = [n + (1 - pa) * (lot - n) for pa in oc]
        rows.append(row)
    result = {"plan": plan, "plans": rows, "grid": ps, "distribution": distribution}
else:
    known = sigma == "known"
    za, zb, z1, z2 = z_upper(alpha), z_upper(beta), z_upper(aql), z_upper(rql)
    plan = None

    def pa_of(n, k, p):
        # σ known: Φ(√n (z_p − k)); estimated: P(T′ > k√n), T′ noncentral t (n − 1, z_p√n).
        if known:
            return special.ndtr(math.sqrt(n) * (z_upper(p) - k))
        return nct_tail(k * math.sqrt(n), n - 1, z_upper(p) * math.sqrt(n), True)

    def k_accepting(n):
        # The k with Pa(AQL) = 1 − α, Pa falling in k.
        g = lambda k: pa_of(n, k, aql) - (1 - alpha)
        lo, hi, step = z1 - 1, z1 + 1, 1.0
        while g(lo) < 0 and step < 1e6:
            lo -= step
            step *= 2
        step = 1.0
        while g(hi) > 0 and step < 1e6:
            hi += step
            step *= 2
        return optimize.brentq(g, lo, hi, xtol=1e-300, rtol=4 * EPS, maxiter=300)

    if mode == "create":
        k = (z1 * zb + z2 * za) / (za + zb)
        base = ((za + zb) / (z1 - z2)) ** 2
        # With σ estimated, Wallis's n·(1 + k²/2) is where the search starts.
        exact = base if known else base * (1 + k * k / 2)
        n = max(math.ceil(exact * (1 - 4 * EPS)), 2)
        if not known:
            passes = lambda n: pa_of(n, k_accepting(n), rql) <= beta
            if passes(n):
                while n > 2 and passes(n - 1):
                    n -= 1
            else:
                while not passes(n):
                    n += 1
            k = k_accepting(n)
        plan = {"n": n, "k": k, "exact": exact}
        plans = [(n, k)]
    ps = grid(False)[1:]
    rows = []
    for n, k in plans:
        pa = lambda p: pa_of(n, k, p)
        rows.append({"n": n, "k": k, "paAql": pa(aql), "paRql": pa(rql), "oc": [pa(p) for p in ps]})
    result = {"plan": plan, "plans": rows, "grid": ps}
result.update({"kind": kind, "mode": mode, "aql": aql, "rql": rql, "alpha": alpha, "beta": beta, "lot": lot, "sigma": sigma})
for row in rows:
    print(f"n {row['n']}, {'c' if kind == 'attributes' else 'k'} {row['c' if kind == 'attributes' else 'k']:.6g}: "
          f"Pa(AQL) {row['paAql']:.6g}, Pa(RQL) {row['paRql']:.6g}")
"#;

/// Acceptance sampling: its Python, its meta and the engine's input.
pub fn acceptance_script(settings: &AcceptanceSettings) -> Result<Built, String> {
    let attributes = settings.kind == "attributes";
    let compare = settings.mode == "compare";
    if compare && (settings.sizes.is_empty() || settings.sizes.len() != settings.acceptance.len()) {
        return Err("Give each plan's sample size and acceptance number.".to_owned());
    }
    let plans: Vec<[f64; 2]> =
        if compare { settings.sizes.iter().zip(&settings.acceptance).map(|(n, c)| [*n, *c]).collect() } else { Vec::new() };
    let plans_code = format!("[{}]", plans.iter().map(|[n, c]| format!("({}, {})", number(*n), number(*c))).collect::<Vec<_>>().join(", "));
    let mut code = format!(
        "# Acceptance sampling, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\nfrom statistics import NormalDist\n\nimport numpy as np\nfrom scipy import integrate, optimize, special, stats\n\nkind = {}  # \"attributes\" (count the defectives) or \"variables\" (measure, against one limit)\nmode = {}  # \"create\" a plan, or \"compare\" plans\ndistribution = {}  # by attributes: \"binomial\", \"hypergeometric\" or \"poisson\"\nsigma = {}  # by variables: the standard deviation \"known\" or \"unknown\"\naql, rql = {}, {}  # the acceptable and the rejectable quality level, as fractions\nalpha, beta = {}, {}  # the producer's and the consumer's risk\nlot = {}  # the lot size, None if not given\nplans = {}  # to compare: (n, c) by attributes, (n, k) by variables\n\n",
        json_text(&settings.kind),
        json_text(&settings.mode),
        if attributes { json_text(&settings.distribution) } else { "None".to_owned() },
        if attributes { "None".to_owned() } else { json_text(&settings.sigma) },
        number(settings.aql),
        number(settings.rql),
        number(settings.alpha),
        number(settings.beta),
        number_or_none(if attributes { settings.lot } else { None }),
        plans_code,
    );
    if !attributes {
        code.push_str(NCT);
        code.push('\n');
    }
    code.push_str(SAMPLING_BODY);
    let input = json!({
        "kind": settings.kind, "mode": settings.mode,
        "distribution": if attributes { json!(settings.distribution) } else { Value::Null },
        "sigma": if attributes { Value::Null } else { json!(settings.sigma) },
        "aql": settings.aql, "rql": settings.rql, "alpha": settings.alpha, "beta": settings.beta,
        "lot": if attributes { json!(settings.lot) } else { Value::Null },
        "plans": plans,
    });
    let meta = json!({ "kind": settings.kind, "mode": settings.mode });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

fn finish(
    command: &str,
    decimals: Value,
    tables: Vec<Value>,
    extra: Vec<(&str, Vec<Value>)>,
    readings: Vec<Value>,
    terms: &[(&str, &str)],
    story: (Vec<Value>, Vec<Value>),
) -> Option<statlab_data::json::Js> {
    let mut result = json!({
        "kind": "test",
        "command": command,
        "decimals": decimals,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(terms),
        "plain": story.0,
        "details": story.1,
    });
    for (key, items) in extra {
        if !items.is_empty() {
            result[key] = json!(items);
        }
    }
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// A tolerance intervals result, from the engine's output and the builder's meta.
pub fn read_tolerance_intervals(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let samples = value["samples"].as_array()?;
    let interval = value["interval"].as_str()?;
    let (lower_side, upper_side) = (interval != "upper", interval != "lower");
    let summarized = samples.first().is_some_and(|row| row["name"].is_null());
    let name = |row: &Value| if row["name"].is_null() { p("tlSummaryName") } else { json!(row["name"]) };
    let mut columns = vec![(p("tlVariable"), "text"), (p("tlN"), "count"), (p("tlMean"), "sig6"), (p("tlSd"), "sig6")];
    columns.push((p("tlFactor"), "sig6"));
    if lower_side {
        columns.push((p("tlNormalLower"), "sig6"));
    }
    if upper_side {
        columns.push((p("tlNormalUpper"), "sig6"));
    }
    let rows: Vec<Vec<Value>> = samples
        .iter()
        .map(|row| {
            let mut cells = vec![name(row), row["n"].clone(), row["mean"].clone(), row["sd"].clone(), row["k"].clone()];
            if lower_side {
                cells.push(row["lower"].clone());
            }
            if upper_side {
                cells.push(row["upper"].clone());
            }
            cells
        })
        .collect();
    let mut tables = vec![table(p("tlNormalCaption"), &columns, rows)];
    if !summarized {
        let mut columns = vec![(p("tlVariable"), "text")];
        if lower_side {
            columns.push((p("tlNpLower"), "sig6"));
        }
        if upper_side {
            columns.push((p("tlNpUpper"), "sig6"));
        }
        columns.extend([(p("tlRank"), "count"), (p("tlAchieved"), "percent")]);
        let rows = samples
            .iter()
            .map(|row| {
                let np = &row["nonparametric"];
                let mut cells = vec![name(row)];
                if lower_side {
                    cells.push(np["lower"].clone());
                }
                if upper_side {
                    cells.push(np["upper"].clone());
                }
                cells.extend([np["rank"].clone(), np["achieved"].clone()]);
                cells
            })
            .collect();
        tables.push(table(p("tlNpCaption"), &columns, rows));
        let rows = samples
            .iter()
            .map(|row| {
                let below = row["adP"]["bound"].as_str() == Some("<");
                // A text cell, "< 0.005" or the p-value in its format: a "p" cell takes only a number,
                // so clearly non-normal data made the whole result unreadable (M4 review).
                let shown = if below { p("detailsCmPBelow") } else { m("tlAdPValue", &[("p", num("p", &row["adP"]["value"]))]) };
                vec![name(row), row["ad"].clone(), shown]
            })
            .collect();
        tables.push(table(p("tlAdCaption"), &[(p("tlVariable"), "text"), (p("tlAd"), "sig4"), (p("tlAdP"), "text")], rows));
    }
    let mut histograms = Vec::new();
    for row in samples.iter().filter(|row| !row["name"].is_null()) {
        let mut lines = Vec::new();
        for (key, side, words) in [("lower", lower_side, "tlNormalLine"), ("upper", upper_side, "tlNormalLine")] {
            if side && let Some(at) = row[key].as_f64() {
                lines.push(json!({ "at": at, "name": p(words) }));
            }
        }
        for (key, side) in [("lower", lower_side), ("upper", upper_side)] {
            if side && let Some(at) = row["nonparametric"][key].as_f64() {
                lines.push(json!({ "at": at, "name": p("tlNpLine") }));
            }
        }
        histograms.push(json!({
            "title": m("tlHistogram", &[("name", row["name"].clone())]),
            "xTitle": json!({ "key": "cmValueOf", "values": { "name": row["name"] } }),
            "yTitle": p("cmCount"),
            "edges": row["histogram"]["edges"],
            "counts": row["histogram"]["counts"],
            "lines": lines,
            "key": p("tlHistogramKey"),
        }));
    }
    let coverage = num("percent", &value["coverage"]);
    let level = num("percent", &value["confidence"]);
    let mut readings = vec![m(
        match interval {
            "two-sided" => "tlReadTwo",
            "lower" => "tlReadLower",
            _ => "tlReadUpper",
        },
        &[("coverage", coverage), ("level", level)],
    )];
    readings.push(p(if interval == "two-sided" { "tlMethodTwo" } else { "tlMethodOne" }));
    if !summarized {
        readings.push(p("tlMethodNp"));
        if samples.iter().any(|row| row["nonparametric"]["reached"].as_bool() == Some(false)) {
            readings.push(p("tlNpShort"));
        }
    }
    let story = crate::views::plain::tolerance_sampling::tolerance_story(&meta, &value);
    finish(
        "stat.quality.tolerance-intervals",
        meta["decimals"].clone(),
        tables,
        vec![("histograms", histograms)],
        readings,
        &[("tlTerm", "glossaryTlInterval"), ("tlCoverageTerm", "glossaryTlCoverage"), ("tlNpTerm", "glossaryTlNp")],
        story,
    )
}

/// An acceptance sampling result, from the engine's output and the builder's meta.
pub fn read_acceptance(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let attributes = value["kind"].as_str()? == "attributes";
    let plans = value["plans"].as_array()?;
    let lot = value["lot"].as_f64();
    let pct = |v: &Value| v.as_f64().map_or(Value::Null, |v| json!(v * 100.0));
    let mut tables = Vec::new();
    if value["plan"].is_object() {
        let plan = &value["plan"];
        let rows = if attributes {
            vec![vec![p("asSampleSize"), plan["n"].clone()], vec![p("asAcceptanceNumber"), plan["c"].clone()]]
        } else {
            vec![
                vec![p("asSampleSize"), plan["n"].clone()],
                vec![p("asCriticalDistance"), plan["k"].clone()],
                vec![p("asExactSize"), plan["exact"].clone()],
            ]
        };
        tables.push(table(p("asPlanCaption"), &[(p("cmItem"), "text"), (p("cmValue"), "sig6")], rows));
    }
    let second = if attributes { (p("asC"), "count") } else { (p("asK"), "sig6") };
    let mut columns = vec![
        (p("asN"), "count"),
        second,
        (p("asPaAql"), "sig4"),
        (p("asPaRql"), "sig4"),
        (p("asAlphaActual"), "sig4"),
        (p("asBetaActual"), "sig4"),
    ];
    let rows: Vec<Vec<Value>> = plans
        .iter()
        .map(|row| {
            let (a, b) = (row["paAql"].as_f64().unwrap_or(f64::NAN), row["paRql"].as_f64().unwrap_or(f64::NAN));
            vec![row["n"].clone(), row[if attributes { "c" } else { "k" }].clone(), json!(a), json!(b), json!(1.0 - a), json!(b)]
        })
        .collect();
    let _ = &mut columns;
    tables.push(table(p("asRisksCaption"), &columns, rows));
    if attributes && lot.is_some() {
        let columns = [
            (p("asN"), "count"),
            (p("asC"), "count"),
            (p("asAoqAql"), "sig4"),
            (p("asAoqRql"), "sig4"),
            (p("asAtiAql"), "sig6"),
            (p("asAtiRql"), "sig6"),
            (p("asAoql"), "sig4"),
            (p("asAoqlAt"), "sig4"),
        ];
        let rows = plans
            .iter()
            .map(|row| {
                vec![
                    row["n"].clone(),
                    row["c"].clone(),
                    pct(&row["aoqAql"]),
                    pct(&row["aoqRql"]),
                    row["atiAql"].clone(),
                    row["atiRql"].clone(),
                    pct(&row["aoql"]),
                    pct(&row["aoqlAt"]),
                ]
            })
            .collect();
        tables.push(table(p("asOutgoingCaption"), &columns, rows));
    }
    let grid: Vec<f64> = value["grid"].as_array()?.iter().filter_map(Value::as_f64).map(|v| v * 100.0).collect();
    let label = |row: &Value| {
        let n = js::number_to_string(row["n"].as_f64().unwrap_or(f64::NAN));
        if attributes {
            format!("n = {n}, c = {}", js::number_to_string(row["c"].as_f64().unwrap_or(f64::NAN)))
        } else {
            format!("n = {n}, k = {}", js::to_precision(row["k"].as_f64().unwrap_or(f64::NAN), 4))
        }
    };
    let series = |key: &str, scale: f64| -> Vec<Value> {
        plans
            .iter()
            .map(|row| {
                let ys: Vec<Value> = row[key]
                    .as_array()
                    .map(|ys| ys.iter().map(|y| y.as_f64().map_or(Value::Null, |y| json!(y * scale))).collect())
                    .unwrap_or_default();
                json!({ "name": label(row), "xs": grid, "ys": ys })
            })
            .collect()
    };
    let aql = value["aql"].as_f64()? * 100.0;
    let rql = value["rql"].as_f64()? * 100.0;
    let marks: Vec<Value> = plans
        .iter()
        .flat_map(|row| [row["paAql"].as_f64().map(|y| json!([aql, y])), row["paRql"].as_f64().map(|y| json!([rql, y]))])
        .flatten()
        .collect();
    let x_title = p(if value["distribution"].as_str() == Some("poisson") { "asDefectsAxis" } else { "asFractionAxis" });
    let mut curves = vec![json!({
        "title": p("asOcTitle"), "xTitle": x_title, "yTitle": p("asPaAxis"), "series": series("oc", 1.0), "marks": marks,
        "key": p("asOcKey"),
    })];
    if attributes && lot.is_some() {
        curves.push(json!({
            "title": p("asAoqTitle"), "xTitle": x_title, "yTitle": p("asAoqAxis"), "series": series("aoq", 100.0), "marks": [],
            "fitY": true, "key": p("asAoqKey"),
        }));
        curves.push(json!({
            "title": p("asAtiTitle"), "xTitle": x_title, "yTitle": p("asAtiAxis"), "series": series("ati", 1.0), "marks": [],
            "fitY": true, "key": p("asAtiKey"),
        }));
    }
    let mut readings = vec![m(
        "asReadLevels",
        &[
            ("aql", num("sig6", &json!(aql))),
            ("rql", num("sig6", &json!(rql))),
            ("alpha", num("number", &value["alpha"])),
            ("beta", num("number", &value["beta"])),
        ],
    )];
    readings.push(p(if attributes {
        match value["distribution"].as_str() {
            Some("hypergeometric") => "asMethodHyper",
            Some("poisson") => "asMethodPoisson",
            _ => "asMethodBinomial",
        }
    } else if value["sigma"].as_str() == Some("known") {
        "asMethodKnown"
    } else {
        "asMethodUnknown"
    }));
    if attributes && lot.is_some() {
        readings.push(p("asMethodOutgoing"));
    }
    let story = crate::views::plain::tolerance_sampling::acceptance_story(&meta, &value);
    finish(
        "stat.quality.acceptance-sampling",
        json!(4),
        tables,
        vec![("curves", curves)],
        readings,
        &[("asAqlTerm", "glossaryAsAql"), ("asRqlTerm", "glossaryAsRql"), ("asOcTerm", "glossaryAsOc"), ("asAoqlTerm", "glossaryAsAoql")],
        story,
    )
}
