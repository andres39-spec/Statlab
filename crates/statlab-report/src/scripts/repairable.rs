//! Stat › Reliability/Survival › Repairable systems (P11): its Python, its input to the engine and
//! its result.
//!
//! The Python keeps the mean cumulative function and its variance in exact fractions, finds the
//! power law's shape by Brent's method and Newton's, and works the exact limits and the
//! Anderson-Darling tail by quadrature in NumPy, so that it reproduces the engine to 12 digits.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, label, m, num, p, table};
use super::cox::{RUNNING, running_value};
use super::descriptive::{data_decimals, variable_name};
use super::graphs::{GroupIndex, group_index};
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, values_of};
use crate::views::plain::repairable as words;

/// The most groups, as the engine's.
pub const MOST_GROUPS: usize = 10;

/// The most rows of the mean cumulative function's tables, and the most systems whose lives are drawn.
const MOST_ROWS: usize = 100;
const MOST_LIVES: usize = 60;

/// The settings of an analysis of repairable systems, by column.
#[derive(Debug, Clone)]
pub struct RepairableSettings {
    /// The age of the system at each repair, and at the end of its watch.
    pub time: usize,
    /// The column that tells a repair from the end of a watch (none: every row is a repair).
    pub status: Option<usize>,
    /// Its value for the end of a watch (none: read from the values).
    pub ended: Option<String>,
    /// Which system each row is about (none: all the rows are one system's).
    pub system: Option<usize>,
    pub group: Option<usize>,
    pub cost: Option<usize>,
    pub model: String,
    pub method: String,
    pub level: f64,
    pub at: Vec<f64>,
    pub ahead: Option<f64>,
}

/// More words that say a watch ended, in either language.
const ENDED: &[&str] = &[
    "end",
    "ended",
    "end of watch",
    "end of observation",
    "last seen",
    "e",
    "fin",
    "final",
    "terminó",
    "fin de la observación",
    "última lectura",
    "f",
];

/// The value of a status column that means the end of a watch, when the settings name none: as Cox
/// regression reads still running, or the one word for an end.
pub fn ended_value(labels: &[Option<String>]) -> Option<String> {
    running_value(labels).or_else(|| {
        let mut seen: Vec<&String> = labels.iter().flatten().collect();
        seen.sort();
        seen.dedup();
        let mut known = seen.into_iter().filter(|text| {
            let text = text.to_lowercase();
            ENDED.contains(&text.as_str()) || RUNNING.contains(&text.as_str())
        });
        let first = known.next()?;
        known.next().is_none().then(|| first.clone())
    })
}

const SCRIPT: &str = r#"
MOST_STEPS = 400


def finite(v):
    return float(v) if v is not None and math.isfinite(v) else None


def to_float(v):
    """A fraction rounded once to the nearest double, or None past the largest."""
    try:
        return finite(float(v))
    except OverflowError:
        return None


def root(v):
    """The square root of a fraction (at least 0)."""
    if v <= 0:
        return 0.0
    e = (v.numerator.bit_length() - v.denominator.bit_length()) // 2
    try:
        return math.ldexp(math.sqrt(float(v / Fraction(4) ** e)), e)
    except OverflowError:
        return math.inf


def exp(v):
    try:
        return math.exp(v)
    except OverflowError:
        return math.inf


def ln_ratio(b, a):
    """ln(b/a) for a <= b, from their exact difference when they are close."""
    return math.log1p((b - a) / a) if a >= b / 2 else math.log(b) - math.log(a) if b / a == math.inf else math.log(b / a)


def chi_square(chi, df):
    chi = finite(max(chi, 0.0))
    return {"df": df, "chi": chi, "p": None if chi is None else float(stats.chi2.sf(chi, df))}


for s in systems:
    if s["end"] <= 0 or any(not 0 < t <= s["end"] for t in s["times"]):
        raise ValueError("Each age must be above 0, and no repair past the end of its system's watch.")
z = -NormalDist().inv_cdf((1 - level) / 2)
alpha = 1 - level


# The mean cumulative function: at each age, the mean cost of the repairs then over the systems still
# watched, summed; its variance the sum over the systems of the square of their own part of it.
def cumulative(own):
    n = len(own)
    repairs = sorted((t, i, Fraction(c)) for i, s in enumerate(own) for t, c in zip(s["times"], s["costs"] or [1] * len(s["times"])))
    ends = sorted((s["end"], i) for i, s in enumerate(own))
    part = [Fraction(0)] * n
    total = means = sums = squares = left = Fraction(0)
    gone = 0
    out = {key: [] for key in ("time", "atRisk", "repairs", "mcf", "se", "lower", "upper")}
    steps = []
    for age, group in itertools.groupby(repairs, key=lambda r: r[0]):
        group = list(group)
        # A system that is no longer watched keeps the part it had.
        while ends[gone][0] < age:
            i = ends[gone][1]
            left += (part[i] - means) ** 2
            squares -= part[i] ** 2
            sums -= part[i]
            gone += 1
        risk = n - gone
        mean = sum(c for _, _, c in group) / risk
        total += mean
        for _, i, c in group:
            squares += c / risk * (2 * part[i] + c / risk)
            sums += c / risk
            part[i] += c / risk
        means += mean / risk
        variance = squares - 2 * means * sums + risk * means**2 + left
        steps.append((age, total, variance))
        se = root(variance) if n > 1 else None
        out["time"].append(age)
        out["atRisk"].append(risk)
        out["repairs"].append(len(group))
        out["mcf"].append(to_float(total))
        out["se"].append(finite(se))
        share = z * float(Fraction(se) / total) if se is not None and math.isfinite(se) and total > 0 else None
        for key, sign in (("lower", -1), ("upper", 1)):
            factor = exp(sign * share) if share is not None else math.inf
            out[key].append(to_float(total * Fraction(factor)) if math.isfinite(factor) else None)
    return out, steps


def compare(own, steps):
    """The first group's function less the second's while both are watched, and Cook and Lawless's test
    that the two are one: U = sum w (mean1 - mean2) with w = n1 n2/(n1 + n2) over its robust variance."""
    last = min(max(s["end"] for s in g) for g in own)
    known = min(len(g) for g in own) > 1
    ages = sorted({t for g in steps for t, _, _ in g if t <= last})
    out = {key: [] for key in ("time", "difference", "se", "lower", "upper")}
    at, now = [0, 0], [(Fraction(0), Fraction(0))] * 2
    ends = [sorted((s["end"], i) for i, s in enumerate(g)) for g in own]
    repairs = [sorted((t, i, Fraction(c)) for i, s in enumerate(g) for t, c in zip(s["times"], s["costs"] or [1] * len(s["times"]))) for g in own]
    gone, done = [0, 0], [0, 0]
    part, run = [[Fraction(0)] * len(g) for g in own], [Fraction(0)] * 2
    score = variance = Fraction(0)
    for age in ages:
        for g in (0, 1):
            while at[g] < len(steps[g]) and steps[g][at[g]][0] <= age:
                now[g] = steps[g][at[g]][1:]
                at[g] += 1
            while ends[g][gone[g]][0] < age:
                variance += (part[g][ends[g][gone[g]][1]] - run[g]) ** 2
                gone[g] += 1
        d, v = now[0][0] - now[1][0], now[0][1] + now[1][1]
        se = root(v)
        gap = Fraction(z * se) if math.isfinite(z * se) else None
        out["time"].append(age)
        out["difference"].append(to_float(d))
        out["se"].append(finite(se) if known else None)
        out["lower"].append(to_float(d - gap) if known and gap is not None else None)
        out["upper"].append(to_float(d + gap) if known and gap is not None else None)
        risk = [len(own[g]) - gone[g] for g in (0, 1)]
        w = Fraction(risk[0] * risk[1], risk[0] + risk[1])
        for g in (0, 1):
            cost = Fraction(0)
            while done[g] < len(repairs[g]) and repairs[g][done[g]][0] <= age:
                _, i, c = repairs[g][done[g]]
                part[g][i] += w / risk[g] * c
                cost += c
                done[g] += 1
            run[g] += w / risk[g] * (cost / risk[g])
            score += (1 if g == 0 else -1) * w * cost / risk[g]
    for g in (0, 1):
        variance += sum((part[g][i] - run[g]) ** 2 for _, i in ends[g][gone[g]:])
    out["test"] = chi_square(to_float(score**2 / variance), 1) if known and variance > 0 else None
    return out


def crossing(f, start, step):
    """Where a function that rises with ln x crosses 0, from `start` outward."""
    lo, hi, wide = start - step, start + step, step
    for _ in range(MOST_STEPS):
        if f(lo) <= 0 <= f(hi):
            return math.exp(optimize.brentq(f, lo, hi, xtol=1e-15, rtol=1e-15))
        wide *= 1.5
        lo, hi = (lo - wide, lo) if f(lo) > 0 else (hi, hi + wide)
    raise ValueError("No limit was found.")


def current(n, failure, s, end):
    """One system's exact limits of its rate of repair at the end of its watch (Crow, 1982)."""
    if failure:
        # Twice psi s times 2 is a product of chi-squares on 2n and 2(n - 1) degrees of freedom.
        if n < 2:
            return None
        width = 1 / math.sqrt(n - 1)
        middle = math.log(n - 1)
        nodes, weights = np.polynomial.legendre.leggauss(16)
        edges = np.linspace(middle - max(45 * width, 9 * width + 40 / (n - 1)), middle + min(11 * width, 6), 49)
        half = np.diff(edges) / 2
        v = (edges[:-1] + half + half * nodes[:, None]).ravel()
        weight = (half * weights[:, None]).ravel() * np.exp((n - 1) * (v - middle - np.expm1(v - middle)) + ((n - 1) * middle - (n - 1) - special.gammaln(n - 1)))
        weight /= weight.sum()  # the whole is 1

        def tails(ln):
            x = math.exp(ln) * np.exp(-v)
            return float((weight * special.gammainc(n, x)).sum()), float((weight * special.gammaincc(n, x)).sum())

        below, above = (lambda ln: tails(ln)[0] / (alpha / 2) - 1), (lambda ln: 1 - tails(ln)[1] / (alpha / 2))
    else:
        # Given s, k repairs have the chance (psi s)^k/(k! (k - 1)!) over its sum.
        def tails(ln):
            """The chances of at most n and of at least n repairs."""
            w = math.exp(ln)
            down, term, k = [1.0], 1.0, n
            while k > 1 and term > 1e-20:
                term *= k * (k - 1) / w
                down.append(term)
                k -= 1
            up, term, k = [1.0], 1.0, n
            while term > 1e-20 * max(1, up[-1]) or w > k * (k - 1):
                k += 1
                term *= w / (k * (k - 1))
                up.append(term)
            most, least = math.fsum(down), math.fsum(up)
            whole = most + least - 1
            return most / whole, least / whole

        below, above = (lambda ln: tails(ln)[1] / (alpha / 2) - 1), (lambda ln: 1 - tails(ln)[0] / (alpha / 2))
    start, step = 2 * math.log(n), (2 if failure else 1) / math.sqrt(max(n - failure, 1))
    lower = crossing(below, start, step) if n > 1 else 0.0
    return {"lower": finite(lower / s / end), "upper": finite(crossing(above, start, step) / s / end)}


def power_law(own):
    """u(t) = (beta/theta)(t/theta)^(beta - 1), worked against the longest watch L: beta, and phi, the ln of
    the repairs a system is expected to have by L."""
    longest = max(s["end"] for s in own)
    n = sum(len(s["times"]) for s in own)
    if n == 0:
        raise ValueError("No system in one of the groups was repaired, so no pattern can be fitted.")
    m = n - sum(s["failure"] for s in own)
    a = [ln_ratio(longest, s["end"]) for s in own]
    from_longest = math.fsum(ln_ratio(longest, t) for s in own for t in s["times"])
    from_own = math.fsum(ln_ratio(s["end"], t) for s in own for t in s["times"])

    def weighed(beta):
        w = [math.exp(-beta * v) for v in a]
        total = math.fsum(w)
        mean = math.fsum(p * q for p, q in zip(w, a)) / total
        return total, mean, math.fsum(p * (q - mean) ** 2 for p, q in zip(w, a)) / total

    fit = {}
    if method == "least-squares":
        points = []
        for s in own:
            ages = np.sort(s["times"])
            counts = np.searchsorted(ages, ages, side="right")
            points += [(-ln_ratio(longest, float(t)), math.log(int(k)) + ln_ratio(longest, float(t))) for t, k in zip(ages, counts)]
        if len({x for x, _ in points}) < 2:
            raise ValueError("Least squares needs repairs at two ages or more.")
        mx, my = math.fsum(x for x, _ in points) / n, math.fsum(y for _, y in points) / n
        slope = math.fsum((x - mx) * (y - my) for x, y in points) / math.fsum((x - mx) ** 2 for x, _ in points)
        beta, phi, cov = 1 + slope, my - slope * mx, None
    elif method == "conditional":
        if m == 0 or from_own <= 0:
            raise ValueError("The conditional estimate has no repair left before the end.")
        beta = m / from_own
        total, mean, _ = weighed(beta)
        phi, var = math.log(n / total), beta**2 / m
        cov = (var, mean * var, 1 / n + mean**2 * var)
    else:
        s = from_longest / n
        if s <= 0:
            raise ValueError("Every repair came at the very end of the longest watch.")

        def score(beta):
            return 1 / beta - (s - weighed(beta)[1])

        lo, hi = 1 / s, 2 / s
        while score(hi) > 0:
            lo, hi = hi, 2 * hi
        beta = optimize.brentq(score, lo, hi, xtol=1e-300, rtol=1e-15) if score(lo) > 0 else lo
        for _ in range(3):  # Newton's method, to the last digits
            beta += score(beta) / (1 / beta**2 + weighed(beta)[2])
        total, mean, spread = weighed(beta)
        phi, var = math.log(n / total), 1 / (n * (1 / beta**2 + spread))
        cov = (var, mean * var, 1 / n + mean**2 * var)
        fit["logLikelihood"] = finite(n * (math.log(beta) + phi - math.log(longest)) - (beta - 1) * from_longest - n)

    def point(ln, db, dp):
        """exp(ln), its standard error from ln's slopes on beta and phi, and its limits."""
        if cov is None:
            return {"estimate": finite(exp(ln)), "se": None, "lower": None, "upper": None}
        se = math.sqrt(max(db**2 * cov[0] + 2 * db * dp * cov[1] + dp**2 * cov[2], 0))
        return {"estimate": finite(exp(ln)), "se": finite(exp(ln) * se), "lower": finite(exp(ln - z * se)), "upper": finite(exp(ln + z * se))}

    fit.setdefault("logLikelihood", None)
    fit["shape"] = point(math.log(beta), 1 / beta, 0)
    fit["scale"] = point(math.log(longest) - phi / beta, phi / beta**2, -1 / beta)
    fit["lambda"] = finite(exp(phi - beta * math.log(longest)))
    if cov is not None and m > 0 and from_own > 0:
        fit["exactShape"] = {"lower": float(special.gammaincinv(m, alpha / 2)) / from_own, "upper": float(special.gammainccinv(m, alpha / 2)) / from_own}
        if method == "conditional":
            fit["shape"].update(fit["exactShape"])
        if m > 1:
            fit["unbiased"] = (m - 1) / from_own
        if len(own) == 1:
            exact = current(n, own[0]["failure"], from_own, own[0]["end"])
            if exact:
                fit["current"] = exact
    fit["at"] = []
    for t in at or [longest]:
        ln = -ln_ratio(longest, t) if t <= longest else ln_ratio(t, longest)
        rate = math.log(beta) + phi + beta * ln - math.log(t)
        fit["at"].append({"time": t, "expected": point(phi + beta * ln, ln, 1), "intensity": point(rate, 1 / beta + ln, 1), "mtbf": point(-rate, -1 / beta - ln, -1)})
    if ahead is not None:
        more, slope = [], []
        for s, v in zip(own, a):
            start, rise = math.exp(-beta * v), math.log1p(ahead / s["end"])
            more.append(start * math.expm1(beta * rise))
            slope.append((start + more[-1]) * (rise - v) + start * v)
        fit["ahead"] = point(phi + math.log(math.fsum(more)), math.fsum(slope) / math.fsum(more), 1)
    # Bartlett's test that the systems share one shape.
    each = [(len(s["times"]) - s["failure"], math.fsum(ln_ratio(s["end"], t) for t in s["times"])) for s in own]
    each = [(k, v) for k, v in each if k > 0 and v > 0]
    if len(each) > 1:
        k_all, v_all = sum(k for k, _ in each), math.fsum(v for _, v in each)
        lr = 2 * math.fsum(k * math.log(k / k_all * (v_all / v)) for k, v in each)
        fit["equal"] = chi_square(lr / (1 + (math.fsum(1 / k for k, _ in each) - 1 / k_all) / (6 * (len(each) - 1))), len(each) - 1)
    return fit


def constant_rate(own):
    longest = max(s["end"] for s in own)
    n = sum(len(s["times"]) for s in own)
    observed = math.fsum(s["end"] / longest for s in own)
    # Half a chi-square on 2n degrees of freedom, and on two more when a watch ended without a repair.
    low = float(special.gammaincinv(n, alpha / 2)) if n else 0.0
    high = float(special.gammainccinv(n if all(s["failure"] for s in own) else n + 1, alpha / 2))

    def expect(length):
        k = [finite(v / observed * (length / longest)) for v in (n, math.sqrt(n), low, high)]
        return dict(zip(("estimate", "se", "lower", "upper"), k))

    k = [finite(v / observed / longest) for v in (n, math.sqrt(n), low, high)]
    rate = dict(zip(("estimate", "se", "lower", "upper"), k))
    k = [finite(observed / v * longest) if v > 0 else None for v in (n, n * math.sqrt(n), high, low)]
    mtbf = dict(zip(("estimate", "se", "lower", "upper"), k))
    fit = {"rate": rate, "mtbf": mtbf, "logLikelihood": finite(n * (math.log(n / observed) - math.log(longest)) - n) if n else 0.0}
    fit["at"] = [{"time": t, "expected": expect(t), "intensity": rate, "mtbf": mtbf} for t in at or [longest]]
    if ahead is not None:
        fit["ahead"] = {key: None if v is None else finite(v * len(own)) for key, v in expect(ahead).items()}
    if len(own) > 1 and n:
        g = 2 * math.fsum(len(s["times"]) * math.log(len(s["times"]) / n * (observed / (s["end"] / longest))) for s in own if s["times"])
        fit["equal"] = chi_square(g, len(own) - 1)
    return fit


def anderson_darling_tail(x):
    """P(A^2 > x) in the limit: Smirnov's formula for a sum of weighted chi-squares, the integral
    between each pair of zeros of its characteristic function by Gauss and Chebyshev's rule."""
    if x < 0.01:
        return 1.0
    nodes = 40 + int(3 * x)
    angle = math.pi * (2 * np.arange(nodes) + 1) / (2 * nodes)
    edge = 2 * np.sin(np.minimum(angle, math.pi - angle) / 2) ** 2
    ratio = np.sin(angle) / np.sqrt(np.sin(math.pi * edge / 2))
    total = 0.0
    for k in range(1, 400):
        r = 4 * k + np.cos(angle)
        u = (r**2 - 1) / 4
        part = float(np.mean(np.exp(-x * u / 2) * np.sqrt(math.pi / u) * r / 2 * ratio))
        total += part if k % 2 else -part
        if part <= 1e-18 * abs(total):
            break
    return min(max(total, 0.0), 1.0)


def trend(own):
    """Tests against repairs that come at a steady rate: each repair's share of its watch (pooled), and its
    share of the total time on test."""
    if not any(s["times"] for s in own):
        return None
    longest = max(s["end"] for s in own)

    def tests(shares, scale):
        chi, df = 2 * math.fsum(log for _, log, _ in shares), 2 * len(shares)
        v = math.fsum((u - 0.5) * w for u, _, w in shares) / math.sqrt(scale / 12)
        p = 2 * min(float(stats.chi2.cdf(chi, df)), float(stats.chi2.sf(chi, df)))
        return {"mil": {"df": df, "chi": finite(chi), "p": min(p, 1.0)}, "laplace": {"z": finite(v), "p": min(2 * float(special.ndtr(-abs(v))), 1.0)}}

    pooled = []
    for s in own:
        ages = sorted(s["times"])
        pooled += [(t / s["end"], ln_ratio(s["end"], t), s["end"] / longest) for t in (ages[:-1] if s["failure"] else ages)]
    out = {"pooled": tests(pooled, math.fsum(w * w for _, _, w in pooled)) if pooled else None}
    # The time on test of every system together at each repair, and what is left of it, exactly.
    ends = sorted(Fraction(s["end"]) for s in own)
    before = [Fraction(0), *itertools.accumulate(ends)]
    total = before[-1]
    shares = []
    for t in sorted(t for s in own for t in s["times"]):
        k = bisect.bisect_right(ends, t)
        shares.append((before[k] + (len(ends) - k) * Fraction(t)) / total)
    out["totalTime"] = [float(u) for u in shares]
    if any(s["failure"] and s["end"] == longest for s in own):
        shares.pop()
    out["ttt"] = None
    if shares:
        logs = [-math.log1p(-float(1 - u)) if u > Fraction(1, 2) else -math.log(float(u)) for u in shares]
        out["ttt"] = tests([(float(u), log, 1.0) for u, log in zip(shares, logs)], len(shares))
        if shares[-1] < 1:
            n = len(shares)
            left = [math.log1p(-float(u)) if u <= Fraction(1, 2) else math.log(float(1 - u)) for u in shares]
            a2 = -n - math.fsum((2 * k + 1) * (left[n - 1 - k] - logs[k]) for k in range(n)) / n
            out["ttt"]["ad"] = {"a2": a2, "p": anderson_darling_tail(a2)}
    return out


grouped = [[s for s in systems if s["group"] == g] for g in range(len(groups))]
curves = [cumulative(own) for own in grouped]
result = {"groups": []}
for own, (table, _) in zip(grouped, curves):
    longest = max(s["end"] for s in own)
    result["groups"].append({
        "systems": len(own), "repairs": sum(len(s["times"]) for s in own), "failureTruncated": sum(s["failure"] for s in own),
        "observed": finite(math.fsum(s["end"] / longest for s in own) * longest), "longest": longest, "mcf": table,
        "fit": constant_rate(own) if model == "poisson" else power_law(own), "trend": trend(own),
    })
if len(groups) == 2:
    result["difference"] = compare(grouped, [steps for _, steps in curves])
for name, group in zip(groups, result["groups"]):
    fit = group["fit"]
    label = f"{name}: " if name else ""
    if model == "poisson":
        mean = fit["mtbf"]["estimate"]
        print(f"{label}{group['repairs']} repairs of {group['systems']} systems, " + (f"one every {mean:.6g} on average" if mean else "none seen"))
    else:
        print(f"{label}{group['repairs']} repairs of {group['systems']} systems, shape {fit['shape']['estimate']:.6g}, scale {fit['scale']['estimate'] or math.nan:.6g}")
"#;

/// One system: its name, its group, and the ages at its repairs with their costs, in order.
struct System {
    name: String,
    group: usize,
    times: Vec<f64>,
    costs: Vec<f64>,
    end: f64,
    failure: bool,
}

struct Observations {
    systems: Vec<System>,
    /// The groups' name and levels.
    groups: Option<(String, Vec<String>)>,
    /// The status that means the end of a watch, as read.
    ended: Option<String>,
}

fn observations(
    worksheet: &Worksheet,
    settings: &RepairableSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Observations, String> {
    let time = values_of(worksheet, settings.time);
    let status: Option<Vec<Option<String>>> = settings.status.map(|column| values_of(worksheet, column).iter().map(label).collect());
    let cost = settings.cost.map(|column| values_of(worksheet, column));
    let of = |column: usize| group_index(worksheet, Some(column), regional, natural);
    let systems = match settings.system {
        Some(column) => Some(of(column).ok_or("The column of systems is not in the worksheet.")?),
        None => None,
    };
    let groups = match settings.group {
        Some(column) => Some(of(column).ok_or("The column of groups is not in the worksheet.")?),
        None => None,
    };
    let present = |group: &Option<GroupIndex>, i: usize| group.as_ref().is_none_or(|g| g.of.get(i).copied().flatten().is_some());
    let used: Vec<usize> = (0..time.len())
        .filter(|&i| {
            finite(&time[i]).is_some()
                && status.as_ref().is_none_or(|s| s.get(i).is_some_and(Option::is_some))
                && present(&systems, i)
                && present(&groups, i)
        })
        .collect();
    if used.is_empty() {
        return Err("There are no rows to follow.".to_owned());
    }
    let labels: Option<Vec<Option<String>>> = status.map(|s| used.iter().map(|&i| s[i].clone()).collect());
    let ended = match &labels {
        None => None,
        Some(labels) => {
            let mut seen: Vec<&String> = labels.iter().flatten().collect();
            seen.sort();
            seen.dedup();
            if seen.len() > 2 {
                return Err(format!(
                    "The status column has {} different values; it needs two, one for a repair and one for the end of a system's watch.",
                    seen.len()
                ));
            }
            let given = settings.ended.as_deref().map(js::trim).filter(|text| !text.is_empty()).map(str::to_owned);
            Some(given.or_else(|| ended_value(labels)).ok_or("Say which value of the status column means the end of a system's watch.")?)
        }
    };
    let code = |group: &Option<GroupIndex>, i: usize| group.as_ref().and_then(|g| g.of[i]).unwrap_or(0);
    // The groups that rows have, in their own order.
    let mut kept: Vec<usize> = used.iter().map(|&i| code(&groups, i)).collect();
    kept.sort_unstable();
    kept.dedup();
    if kept.len() > MOST_GROUPS {
        return Err(format!("There may be at most {MOST_GROUPS} groups."));
    }
    // A system is told by its own name within its group; the systems follow the names' order.
    let mut keys: Vec<(usize, usize)> = used.iter().map(|&i| (code(&groups, i), code(&systems, i))).collect();
    keys.sort_unstable();
    keys.dedup();
    let mut made: Vec<System> = keys
        .iter()
        .map(|&(group, system)| System {
            name: systems.as_ref().map(|g| g.labels[system].clone()).unwrap_or_default(),
            group: kept.binary_search(&group).unwrap_or(0),
            times: Vec::new(),
            costs: Vec::new(),
            end: f64::NAN,
            failure: false,
        })
        .collect();
    for (row, &i) in used.iter().enumerate() {
        let place = keys.binary_search(&(code(&groups, i), code(&systems, i))).unwrap_or(0);
        let system = &mut made[place];
        let age = finite(&time[i]).unwrap_or(f64::NAN);
        let over = labels.as_ref().is_some_and(|labels| labels[row] == ended);
        if over {
            if !system.end.is_nan() {
                return Err(if system.name.is_empty() {
                    "There are two ends of watch: with more than one system, choose the column that tells them apart.".to_owned()
                } else {
                    format!("System {} has two ends of watch.", system.name)
                });
            }
            system.end = age;
            continue;
        }
        let price = match cost {
            Some(cost) => match cost.get(i).and_then(finite) {
                Some(price) if price >= 0.0 => price,
                Some(_) => return Err(format!("The cost in row {} is below 0.", i + 1)),
                None => return Err(format!("Row {} has a repair without its cost.", i + 1)),
            },
            None => 1.0,
        };
        system.times.push(age);
        system.costs.push(price);
    }
    for system in &mut made {
        let mut order: Vec<usize> = (0..system.times.len()).collect();
        order.sort_by(|&a, &b| system.times[a].total_cmp(&system.times[b]));
        system.costs = order.iter().map(|&k| system.costs[k]).collect();
        system.times = order.iter().map(|&k| system.times[k]).collect();
        if system.end.is_nan() {
            system.failure = true;
            system.end = system.times.last().copied().unwrap_or(f64::NAN);
        }
        if system.times.last().is_some_and(|&last| last > system.end) {
            return Err(if system.name.is_empty() {
                "A repair comes after the end of the system's watch.".to_owned()
            } else {
                format!("System {} has a repair after the end of its watch.", system.name)
            });
        }
    }
    Ok(Observations { systems: made, groups: groups.map(|g| (g.name.clone(), kept.iter().map(|&k| g.labels[k].clone()).collect())), ended })
}

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

/// The run of an analysis of repairable systems: its Python, its meta and the engine's input.
pub fn repairable_script(
    worksheet: &Worksheet,
    settings: &RepairableSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let obs = observations(worksheet, settings, regional, natural)?;
    let time_name = variable_name(worksheet, settings.time);
    let name_of = |column: Option<usize>| column.map(|column| variable_name(worksheet, column));
    let levels = obs.groups.as_ref().map_or_else(|| vec![String::new()], |(_, levels)| levels.clone());
    let truth = |flag: bool| if flag { "True" } else { "False" };
    let systems_py: Vec<String> = obs
        .systems
        .iter()
        .map(|s| {
            format!(
                "    {{\"name\": {}, \"group\": {}, \"times\": {}, \"costs\": {}, \"end\": {}, \"failure\": {}}},",
                json_text(&s.name),
                s.group,
                py_list(&s.times),
                if settings.cost.is_some() { py_list(&s.costs) } else { "None".to_owned() },
                js::number_to_string(s.end),
                truth(s.failure),
            )
        })
        .collect();
    let mut code = format!(
        "# Repairable systems by {time_name}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport bisect\nimport itertools\nimport math\nfrom fractions import Fraction\nfrom statistics import NormalDist\n\nimport numpy as np\nfrom scipy import optimize, special, stats\n\n# Each system: its group, its age at each repair, what each cost (None: they are counted), the age at which\n# its watch ended, and whether that was its last repair.\nsystems = [\n{}\n]\ngroups = {}\nmodel = {}  # power-law, or poisson for a constant rate\nmethod = {}  # of the power law: ml, conditional or least-squares\nlevel = {}  # the confidence level of the intervals\nat = {}  # the ages to give the estimates at (none: each group's longest watch)\nahead = {}  # how far ahead to expect repairs (None: not asked)\n",
        systems_py.join("\n"),
        json_texts(&levels),
        json_text(&settings.model),
        json_text(&settings.method),
        js::number_to_string(settings.level),
        py_list(&settings.at),
        settings.ahead.map_or_else(|| "None".to_owned(), js::number_to_string),
    );
    code.push_str(SCRIPT);
    let meta = json!({
        "time": time_name,
        "status": name_of(settings.status),
        "ended": obs.ended,
        "system": name_of(settings.system),
        "groups": obs.groups.as_ref().map(|(name, levels)| json!({ "name": name, "levels": levels })),
        "cost": name_of(settings.cost),
        "model": settings.model,
        "method": settings.method,
        "level": js::number(&js::to_precision(100.0 * settings.level, 12)),
        "ahead": settings.ahead,
        "decimals": data_decimals(values_of(worksheet, settings.time).iter()),
        // The lives to draw.
        "count": obs.systems.len(),
        "lives": obs.systems.iter().take(MOST_LIVES).map(|s| json!([s.end, s.times, s.group])).collect::<Vec<_>>(),
    });
    let input = json!({
        "systems": obs
            .systems
            .iter()
            .map(|s| {
                let mut system = json!({ "times": s.times, "end": s.end, "failure": s.failure, "group": s.group });
                if settings.cost.is_some() {
                    system["costs"] = json!(s.costs);
                }
                system
            })
            .collect::<Vec<_>>(),
        "model": settings.model,
        "method": settings.method,
        "level": settings.level,
        "at": settings.at,
        "ahead": settings.ahead,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().into_iter().flatten().filter_map(Value::as_f64).collect()
}

/// A step function from 0, by its ages and its values after each, drawn to `end`; an age at which
/// the value is missing breaks the line.
fn stairs(times: &[f64], values: &Value, end: f64) -> (Vec<f64>, Vec<Value>) {
    let (mut xs, mut ys) = (vec![0.0], vec![json!(0.0)]);
    let mut last = json!(0.0);
    for (&t, v) in times.iter().zip(values.as_array().into_iter().flatten()) {
        xs.extend([t, t]);
        ys.extend([last, v.clone()]);
        last = v.clone();
    }
    if end > xs[xs.len() - 1] {
        xs.push(end);
        ys.push(last);
    }
    (xs, ys)
}

/// The fitted model's expected repairs of one system from 0 to `end`.
fn fitted(fit: &Value, end: f64) -> Option<(Vec<f64>, Vec<f64>)> {
    const POINTS: usize = 80;
    let xs: Vec<f64> = (0..=POINTS).map(|i| end * i as f64 / POINTS as f64).collect();
    let ys: Vec<f64> = if let Some(rate) = fit["rate"]["estimate"].as_f64() {
        xs.iter().map(|x| rate * x).collect()
    } else {
        let (shape, scale) = (fit["shape"]["estimate"].as_f64()?, fit["scale"]["estimate"].as_f64()?);
        xs.iter().map(|x| (x / scale).powf(shape)).collect()
    };
    ys.iter().all(|y| y.is_finite()).then_some((xs, ys))
}

/// The graphs: the mean cumulative function with the model, the difference of two groups, the
/// systems' lives and the total time on test.
fn graphs(meta: &Value, value: &Value) -> Vec<Value> {
    let time = m("regName", &[("name", meta["time"].clone())]);
    let names = words::group_names(meta);
    let groups: Vec<&Value> = value["groups"].as_array().into_iter().flatten().collect();
    let level = num("number", &meta["level"]);
    let cost = meta["cost"].is_string();
    let mut curves = Vec::new();
    let mut lines = Vec::new();
    for (g, group) in groups.iter().enumerate() {
        let mcf = &group["mcf"];
        let times = numbers(&mcf["time"]);
        let end = group["longest"].as_f64().unwrap_or(0.0);
        let name = names.as_ref().map_or_else(|| p("repairObservedLine"), |names| names[g].clone());
        let (xs, ys) = stairs(&times, &mcf["mcf"], end);
        lines.push(json!({ "name": name, "xs": xs, "ys": ys, "color": g }));
        if !cost && let Some((xs, ys)) = fitted(&group["fit"], end) {
            let (name, color) = match &names {
                Some(names) => (m("repairModelOf", &[("group", names[g].clone())]), g),
                None => (p("repairModelLine"), 1),
            };
            lines.push(json!({ "name": name, "xs": xs, "ys": ys, "color": color, "dashed": true }));
        }
        if groups.len() == 1 && mcf["lower"].as_array().is_some_and(|limits| limits.iter().any(|v| !v.is_null())) {
            for (k, key) in ["lower", "upper"].into_iter().enumerate() {
                let (xs, ys) = stairs(&times, &mcf[key], end);
                let name = if k == 0 { m("repairLimitsLine", &[("level", level.clone())]) } else { json!("") };
                lines.push(json!({ "name": name, "xs": xs, "ys": ys, "color": 0, "dashed": true }));
            }
        }
    }
    curves.push(json!({
        "title": if cost { m("repairCostTitle", &[("name", meta["cost"].clone())]) } else { p("repairMcfTitle") },
        "xTitle": time,
        "yTitle": if cost { m("regName", &[("name", meta["cost"].clone())]) } else { p("repairMcfAxis") },
        "series": lines,
        "marks": [],
        "fitY": true,
        "key": p("repairMcfKey"),
    }));
    let difference = &value["difference"];
    let times = numbers(&difference["time"]);
    if let (Some([a, b]), Some(&end)) = (names.as_deref(), times.last()) {
        let mut lines = Vec::new();
        for key in ["difference", "lower", "upper"] {
            if key != "difference" && difference[key].as_array().is_none_or(|limits| limits.iter().all(Value::is_null)) {
                continue;
            }
            let (xs, ys) = stairs(&times, &difference[key], end);
            let name = match key {
                "difference" => p("repairDifference"),
                "lower" => m("repairLimitsLine", &[("level", level.clone())]),
                _ => json!(""),
            };
            lines.push(json!({ "name": name, "xs": xs, "ys": ys, "color": 0, "dashed": key != "difference" }));
        }
        curves.push(json!({
            "title": m("repairDifferenceTitle", &[("a", a.clone()), ("b", b.clone())]),
            "xTitle": time,
            "yTitle": p("repairDifferenceAxis"),
            "series": lines,
            "marks": [],
            "fitY": true,
            "reference": 0,
            "key": p("repairDifferenceKey"),
        }));
    }
    let lives = meta["lives"].as_array().cloned().unwrap_or_default();
    let count = meta["count"].as_u64().unwrap_or(0) as usize;
    if lives.len() > 1 {
        let (mut lines, mut marks) = (Vec::new(), Vec::new());
        for (i, life) in lives.iter().enumerate() {
            // A group's lives have its color, and the first of them its name.
            let group = life[2].as_u64().unwrap_or(0) as usize;
            let first = i == 0 || lives[i - 1][2] != life[2];
            let name = names.as_ref().and_then(|names| names.get(group)).filter(|_| first).cloned().unwrap_or_else(|| json!(""));
            lines.push(json!({ "name": name, "xs": [0.0, life[0]], "ys": [i + 1, i + 1], "color": group }));
            marks.extend(numbers(&life[1]).into_iter().map(|t| json!([t, i + 1])));
        }
        curves.push(json!({
            "title": p("repairEventsTitle"),
            "xTitle": time,
            "yTitle": p(if names.is_some() { "repairEventsGroupsAxis" } else { "repairEventsAxis" }),
            "series": lines,
            "marks": marks,
            "fitY": true,
            "key": if lives.len() < count {
                m("repairEventsCut", &[("shown", num("count", &json!(lives.len()))), ("count", num("count", &json!(count)))])
            } else {
                p("repairEventsKey")
            },
        }));
    }
    let mut lines = vec![json!({ "name": p("repairSteadyLine"), "xs": [0.0, 1.0], "ys": [0.0, 1.0], "color": 7, "dashed": true })];
    for (g, group) in groups.iter().enumerate() {
        let shares = numbers(&group["trend"]["totalTime"]);
        if shares.is_empty() {
            continue;
        }
        let n = shares.len() as f64;
        let xs: Vec<f64> = (0..=shares.len()).map(|i| i as f64 / n).collect();
        let ys: Vec<f64> = std::iter::once(0.0).chain(shares).collect();
        let name = names.as_ref().map_or_else(|| p("repairRepairs"), |names| names[g].clone());
        lines.push(json!({ "name": name, "xs": xs, "ys": ys, "color": g }));
    }
    if lines.len() > 1 {
        curves.push(json!({
            "title": p("repairTttTitle"),
            "xTitle": p("repairTttX"),
            "yTitle": p("repairTttY"),
            "series": lines,
            "marks": [],
            "key": p("repairTttKey"),
        }));
    }
    curves
}

/// The places to show of `n`, at most `most` of them, evenly spread with the first and the last.
fn spread(n: usize, most: usize) -> Vec<usize> {
    if n <= most {
        return (0..n).collect();
    }
    (0..most).map(|i| i * (n - 1) / (most - 1)).collect()
}

/// Repairable systems' result, from the engine's output and the builder's meta.
pub fn read_repairable(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let groups = value["groups"].as_array()?;
    let names = words::group_names(&meta);
    if groups.is_empty() || names.as_ref().is_some_and(|names| names.len() != groups.len()) {
        return None;
    }
    let level = num("number", &meta["level"]);
    let power = meta["model"].as_str() == Some("power-law");
    let limits = [(m("glmLower", &[("level", level.clone())]), "sig4"), (m("glmUpper", &[("level", level.clone())]), "sig4")];
    // A table's columns, with the group's in front when there are groups.
    let with_group = |columns: Vec<(Value, &'static str)>| {
        let mut all = Vec::new();
        if names.is_some() {
            all.push((m("regName", &[("name", meta["groups"]["name"].clone())]), "text"));
        }
        all.extend(columns);
        all
    };
    let row_of = |g: usize, cells: Vec<Value>| {
        let mut row: Vec<Value> = names.iter().map(|names| names[g].clone()).collect();
        row.extend(cells);
        row
    };
    let point = |v: &Value| [v["estimate"].clone(), v["se"].clone(), v["lower"].clone(), v["upper"].clone()];
    let mut tables = Vec::new();
    tables.push(table(
        m("repairSystemsCaption", &[("name", meta["time"].clone())]),
        &with_group(vec![
            (p("repairSystems"), "count"),
            (p("repairRepairs"), "count"),
            (p("repairObserved"), "sig6"),
            (p("repairLongest"), "sig6"),
            (p("repairToRepair"), "count"),
        ]),
        groups
            .iter()
            .enumerate()
            .map(|(g, group)| {
                row_of(g, ["systems", "repairs", "observed", "longest", "failureTruncated"].map(|key| group[key].clone()).to_vec())
            })
            .collect(),
    ));
    // The model's own estimates.
    let mut columns = vec![(p("repairQuantity"), "text"), (p("repairEstimate"), "sig6"), (p("repairSe"), "sig4")];
    columns.extend(limits.clone());
    columns.push((p("repairLogL"), "fixed2"));
    let rows = groups
        .iter()
        .enumerate()
        .flat_map(|(g, group)| {
            let fit = &group["fit"];
            let two =
                if power { [("repairShape", "shape"), ("repairScale", "scale")] } else { [("repairMtbf", "mtbf"), ("repairRate", "rate")] };
            two.into_iter()
                .enumerate()
                .map(|(i, (name, key))| {
                    let mut cells = vec![p(name)];
                    cells.extend(point(&fit[key]));
                    cells.push(if i == 0 { fit["logLikelihood"].clone() } else { Value::Null });
                    row_of(g, cells)
                })
                .collect::<Vec<_>>()
        })
        .collect();
    let caption = if power { m("repairPowerCaption", &[("method", words::method_words(&meta))]) } else { p("repairPoissonCaption") };
    tables.push(table(caption, &with_group(columns), rows));
    // The estimates at an age.
    let mut columns = vec![(p("repairAge"), "sig6"), (p("repairExpected"), "sig4")];
    columns.extend(limits.clone());
    columns.push((p("repairRate"), "sig4"));
    columns.push((p("repairMtbf"), "sig4"));
    columns.extend(limits.clone());
    let rows = groups
        .iter()
        .enumerate()
        .flat_map(|(g, group)| {
            let ages: Vec<Value> = group["fit"]["at"].as_array().cloned().unwrap_or_default();
            ages.into_iter()
                .map(|at| {
                    let (expected, mtbf) = (point(&at["expected"]), point(&at["mtbf"]));
                    row_of(
                        g,
                        vec![
                            at["time"].clone(),
                            expected[0].clone(),
                            expected[2].clone(),
                            expected[3].clone(),
                            at["intensity"]["estimate"].clone(),
                            mtbf[0].clone(),
                            mtbf[2].clone(),
                            mtbf[3].clone(),
                        ],
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect();
    tables.push(table(p("repairAtCaption"), &with_group(columns), rows));
    if meta["ahead"].is_number() {
        let mut columns = vec![(p("repairRepairs"), "sig4"), (p("repairSe"), "sig4")];
        columns.extend(limits.clone());
        tables.push(table(
            m("repairAheadCaption", &[("ahead", num("sig6", &meta["ahead"]))]),
            &with_group(columns),
            groups.iter().enumerate().map(|(g, group)| row_of(g, point(&group["fit"]["ahead"]).to_vec())).collect(),
        ));
    }
    // The limits known exactly.
    let mut rows = Vec::new();
    for (g, group) in groups.iter().enumerate() {
        let fit = &group["fit"];
        if fit["exactShape"].is_object() {
            rows.push(row_of(g, vec![p("repairShape"), fit["exactShape"]["lower"].clone(), fit["exactShape"]["upper"].clone()]));
        }
        if fit["current"].is_object() {
            let (low, high) = (&fit["current"]["lower"], &fit["current"]["upper"]);
            rows.push(row_of(g, vec![p("repairCurrentRate"), low.clone(), high.clone()]));
            let over =
                |v: &Value| v.as_f64().filter(|&v| v > 0.0).map(|v| 1.0 / v).filter(|v| v.is_finite()).map_or(Value::Null, |v| json!(v));
            rows.push(row_of(g, vec![p("repairCurrentMtbf"), over(high), over(low)]));
        }
    }
    if !rows.is_empty() {
        let mut columns = vec![(p("repairQuantity"), "text")];
        columns.extend(limits.clone());
        tables.push(table(p("repairExactCaption"), &with_group(columns), rows));
    }
    // The tests of trend.
    let mut rows = Vec::new();
    for (g, group) in groups.iter().enumerate() {
        let trend = &group["trend"];
        for (tests, mil, laplace) in
            [(&trend["pooled"], "repairMilPooled", "repairLaplacePooled"), (&trend["ttt"], "repairMilTtt", "repairLaplaceTtt")]
        {
            if !tests.is_object() {
                continue;
            }
            rows.push(row_of(g, vec![p(mil), tests["mil"]["chi"].clone(), tests["mil"]["df"].clone(), tests["mil"]["p"].clone()]));
            rows.push(row_of(g, vec![p(laplace), tests["laplace"]["z"].clone(), Value::Null, tests["laplace"]["p"].clone()]));
            if tests["ad"].is_object() {
                rows.push(row_of(g, vec![p("repairAdTtt"), tests["ad"]["a2"].clone(), Value::Null, tests["ad"]["p"].clone()]));
            }
        }
    }
    let tests = |first: &str| vec![(p(first), "text"), (p("repairStatistic"), "fixed2"), (p("regDf"), "count"), (p("regP"), "p")];
    if !rows.is_empty() {
        tables.push(table(p("repairTrendCaption"), &with_group(tests("repairTest")), rows));
    }
    let rows: Vec<Vec<Value>> = groups
        .iter()
        .enumerate()
        .filter(|(_, group)| group["fit"]["equal"].is_object())
        .map(|(g, group)| {
            let equal = &group["fit"]["equal"];
            let name = p(if power { "repairEqualShapes" } else { "repairEqualRates" });
            row_of(g, vec![name, equal["chi"].clone(), equal["df"].clone(), equal["p"].clone()])
        })
        .collect();
    if !rows.is_empty() {
        tables.push(table(p("repairAlikeCaption"), &with_group(tests("repairTest")), rows));
    }
    // The mean cumulative function.
    let most = MOST_ROWS / groups.len();
    let mut rows = Vec::new();
    for (g, group) in groups.iter().enumerate() {
        let mcf = &group["mcf"];
        for i in spread(mcf["time"].as_array().map_or(0, Vec::len), most) {
            rows.push(row_of(g, ["time", "atRisk", "repairs", "mcf", "se", "lower", "upper"].map(|key| mcf[key][i].clone()).to_vec()));
        }
    }
    let shown = rows.len();
    if shown > 0 {
        let mut columns = vec![
            (p("repairAge"), "data"),
            (p("repairWatched"), "count"),
            (p("repairRepairs"), "count"),
            (p("repairMean"), "sig4"),
            (p("repairSe"), "sig4"),
        ];
        columns.extend(limits.clone());
        let caption =
            if meta["cost"].is_string() { m("repairCostCaption", &[("name", meta["cost"].clone())]) } else { p("repairMcfCaption") };
        tables.push(table(caption, &with_group(columns), rows));
    }
    // The two groups against each other.
    let difference = &value["difference"];
    if let (Some([a, b]), true) = (names.as_deref(), difference.is_object()) {
        let both = [("a", a.clone()), ("b", b.clone())];
        let times = difference["time"].as_array().map_or(0, Vec::len);
        if times > 0 {
            let mut columns = vec![(p("repairAge"), "data"), (p("repairDifference"), "sig4"), (p("repairSe"), "sig4")];
            columns.extend(limits);
            tables.push(table(
                m("repairDifferenceCaption", &both),
                &columns,
                spread(times, words::MOST_DIFFERENCES)
                    .into_iter()
                    .map(|i| ["time", "difference", "se", "lower", "upper"].map(|key| difference[key][i].clone()).to_vec())
                    .collect(),
            ));
        }
        let test = &difference["test"];
        if test.is_object() {
            tables.push(table(
                m("repairSameCaption", &both),
                &tests("repairTest"),
                vec![vec![p("repairSame"), test["chi"].clone(), test["df"].clone(), test["p"].clone()]],
            ));
        }
    }
    let readings = words::readings(&meta, &value, shown);
    let (plain, details) = words::repairable_story(&meta, &value);
    let mut entries = vec![("repairMcfTerm", "glossaryRepairMcf"), ("repairMtbfTerm", "glossaryRepairMtbf")];
    if power {
        entries.push(("repairPowerTerm", "glossaryRepairPower"));
    }
    entries.push(("repairTttTerm", "glossaryRepairTtt"));
    let result = statlab_data::json::from_serde(&json!({
        "kind": "test",
        "command": "stat.reliability.repairable",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "curves": graphs(&meta, &value),
        "readings": readings,
        "glossary": glossary(&entries),
    }));
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_status_that_means_the_end_of_a_watch() {
        let of = |values: &[&str]| ended_value(&values.iter().map(|v| Some((*v).to_owned())).collect::<Vec<_>>());
        assert_eq!(of(&["1", "0", "1"]).as_deref(), Some("0"));
        assert_eq!(of(&["Repair", "End"]).as_deref(), Some("End"));
        assert_eq!(of(&["Reparación", "Fin"]).as_deref(), Some("Fin"));
        assert_eq!(of(&["Repair", "Running"]).as_deref(), Some("Running"));
        assert_eq!(of(&["Yes", "No"]), None);
    }

    #[test]
    fn spreads_the_rows_it_shows() {
        assert_eq!(spread(3, 100), [0, 1, 2]);
        let shown = spread(1000, 100);
        assert_eq!((shown.len(), shown[0], shown[99]), (100, 0, 999));
        assert!(shown.windows(2).all(|pair| pair[0] < pair[1]));
    }
}
