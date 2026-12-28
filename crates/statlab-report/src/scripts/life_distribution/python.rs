//! The Show-code Python of the distribution analysis of life data (P11), in blocks an analysis puts
//! together: each repeats what statlab-core's `life` does, with SciPy's special functions, root
//! finding and quadrature in place of StatLab's own.

/// The settings' checks, the distributions, the records and what a number looks like in the result.
pub const COMMON: &str = r##"np.seterr(all="ignore")  # far in the tails chances run to 0 or 1
if not 0.0 < confidence < 1.0:
    raise ValueError("The confidence level must lie between 0 and 100%.")
z_level = -float(special.ndtri(0.5 - confidence / 2))
HALF_LN_2PI = 0.5 * math.log(2 * math.pi)

# Each distribution is a standard one of z = (y - location)/scale: the standard one, whether y is
# ln t rather than t, whether a threshold is taken off the time first, and a scale held at 1.
FAMILIES = {
    "weibull": ("smallest", True, False, None), "exponential": ("smallest", True, False, 1.0),
    "lognormal": ("normal", True, False, None), "loglogistic": ("logistic", True, False, None),
    "weibull3": ("smallest", True, True, None), "exponential2": ("smallest", True, True, 1.0),
    "lognormal3": ("normal", True, True, None), "loglogistic3": ("logistic", True, True, None),
    "smallest-extreme": ("smallest", False, False, None), "largest-extreme": ("largest", False, False, None),
    "normal": ("normal", False, False, None), "logistic": ("logistic", False, False, None),
}


class Refused(Exception):
    """Why a sample cannot be fitted."""


def finite(x):
    return float(x) if x is not None and math.isfinite(x) else None


def point(estimate, se=math.nan, lower=math.nan, upper=math.nan):
    return {"estimate": finite(estimate), "se": finite(se), "lower": finite(lower), "upper": finite(upper)}


def plain(v, se):
    return point(v, se, v - z_level * se, v + z_level * se)


def positive(v, relative):
    """An estimate above 0 whose logarithm has this standard error."""
    return point(v, v * relative, v * float(np.exp(-z_level * relative)), v * float(np.exp(z_level * relative)))


def read(sample):
    """The records that count: (start, end, units, what failed)."""
    n = len(sample["start"])
    count = sample.get("count") or [1.0] * n
    mode = sample.get("mode") or [None] * n
    rows = []
    for a, b, w, m in zip(sample["start"], sample["end"], count, mode):
        if a is not None and b is not None and a > b:
            raise ValueError("A unit cannot be found failed before it was last seen running.")
        if w > 0 and not (a is None and b is None):
            rows.append((a, b, float(w), m))
    if not rows:
        raise ValueError("A sample has no times.")
    return rows


def kind(row):
    a, b, *_ = row
    return "left" if a is None else "running" if b is None else "failed" if a == b else "between"


def counts(rows):
    out = {"units": 0.0, "failed": 0.0, "running": 0.0, "left": 0.0, "between": 0.0}
    for row in rows:
        out[kind(row)] += row[2]
        out["units"] += row[2]
    return out


def only_exact(rows):
    """Whether every record is a failure time or a time still running."""
    return all(kind(row) in ("failed", "running") for row in rows)
"##;

/// Kaplan and Meier's staircase and Turnbull's masses.
pub const STEPS: &str = r##"def tied(rows):
    """The distinct times in order: [time, failed, taken off while running]."""
    out = {}
    for row in rows:
        entry = out.setdefault(row[0], [row[0], 0.0, 0.0])
        entry[1 if kind(row) == "failed" else 2] += row[2]
    return [out[t] for t in sorted(out)]


def kaplan_meier(rows):
    """Kaplan and Meier's steps: (time, at risk, failed, survival, Greenwood's standard error)."""
    times = tied(rows)
    at_risk = sum(t[1] + t[2] for t in times)
    survival, total, steps = 1.0, 0.0, []
    for time, failed, removed in times:
        if failed > 0:
            left = at_risk - failed
            survival = survival * left / at_risk
            total += failed / (at_risk * left) if left > 0 else math.inf
            steps.append((time, at_risk, failed, survival, survival * math.sqrt(total) if left > 0 else 0.0))
        at_risk -= failed + removed
    return steps


def turnbull(rows):
    """Turnbull's estimate for units looked at now and then: the chances of the innermost intervals
    that maximize the likelihood, [(start, end, chance)], and its logarithm."""
    inf = math.inf
    # Ends in order, (a, b] open at a and closed at b, an exact time [t, t].
    ends = {"failed": lambda a, b: ((a, 0), (a, 1)), "running": lambda a, b: ((a, 2), (inf, 1)),
            "left": lambda a, b: ((-inf, 0), (b, 1)), "between": lambda a, b: ((a, 2), (b, 1))}
    records = [(*ends[kind(row)](row[0], row[1]), row[2]) for row in rows]
    both = sorted([(r[0], True) for r in records] + [(r[1], False) for r in records])
    inner = [(x[0], y[0]) for x, y in zip(both, both[1:]) if x[1] and not y[1]]
    starts, stops = [i[0] for i in inner], [i[1] for i in inner]
    weights = {}
    for a, b, w in records:
        key = (bisect.bisect_left(starts, a), bisect.bisect_right(stops, b))
        weights[key] = weights.get(key, 0.0) + w
    runs = sorted(weights)
    first, last = np.array([r[0] for r in runs]), np.array([r[1] for r in runs])
    w = np.array([weights[r] for r in runs])
    n, m = w.sum(), len(inner)

    def slopes(p):
        """ln L, each record's chance and the likelihood's slope in each interval's."""
        running = np.concatenate([[0.0], np.cumsum(p)])
        chance = running[last] - running[first]
        step = np.zeros(m + 1)
        np.add.at(step, first, w / chance)
        np.add.at(step, last, -w / chance)
        return float(np.sum(w * np.log(chance))), chance, np.cumsum(step)[:m]

    def settled(p, d):
        return bool(np.all(np.where(p > 0, np.abs(d / n - 1) < 1e-9, d <= n * (1 + 1e-9))))

    def minorant(p):
        """The step of Groeneboom and Wellner's algorithm: the best running sums that never fall,
        for the likelihood's expansion with a diagonal Hessian."""
        running = np.concatenate([[0.0], np.cumsum(p)])
        chance = running[last] - running[first]
        slope, weight = np.zeros(m + 1), np.zeros(m + 1)
        for at, sign in ((last, 1.0), (first, -1.0)):
            np.add.at(slope, at, sign * w / chance)
            np.add.at(weight, at, w / chance**2)
        pools = []
        for j in range(1, m):
            heavy = max(weight[j], 1e-300)
            pools.append([running[j] + slope[j] / heavy, heavy, 1])
            while len(pools) > 1 and pools[-2][0] >= pools[-1][0]:
                value, heavy, size = pools.pop()
                before = pools[-1]
                both = before[1] + heavy
                pools[-1] = [before[0] + (value - before[0]) * heavy / both, both, before[2] + size]
        out, before = [], 0.0
        for value, _, size in pools:
            at = min(max(value, 0.0), 1.0)
            out += [at - before] + [0.0] * (size - 1)
            before = at
        return np.array(out + [1.0 - before])

    p = np.full(m, 1.0 / m)
    value, chance, d = slopes(p)
    for turn in range(200):
        if settled(p, d):
            break
        for _ in range(60 if turn == 0 else 20):
            p = p * d / n
            value, _, d = slopes(p)
            toward, t = minorant(p), 1.0
            for _ in range(20):
                new = p + t * (toward - p)
                new = new / new.sum()
                if np.all(slopes(new)[1] > 0) and slopes(new)[0] > value:
                    p = new
                    break
                t /= 2
            value, chance, d = slopes(p)
            if settled(p, d):
                break
        # Newton's method on the intervals that keep a chance, the chances adding to 1.
        p = np.where((p < 1e-3 / m) & (d < n * (1 - 1e-6)), 0.0, np.where((p == 0) & (d > n * (1 + 1e-9)), 1e-3 / m, p))
        p = p / p.sum()
        value, chance, d = slopes(p)
        free = np.flatnonzero(p > 0)
        if len(free) > 600:
            continue
        for _ in range(30):
            holds = ((first[:, None] <= free) & (free < last[:, None])).astype(float)
            system = np.zeros((len(free) + 1, len(free) + 1))
            system[:-1, :-1] = holds.T @ (holds * (w / chance**2)[:, None])
            system[-1, :-1] = system[:-1, -1] = 1.0
            try:
                step = np.linalg.solve(system, np.concatenate([d[free], [0.0]]))[:-1]
            except np.linalg.LinAlgError:
                break
            t = min([1.0] + [-p[j] / s for j, s in zip(free, step) if s < 0])
            hit, moved = t < 1.0, False
            for _ in range(40):
                new = p.copy()
                new[free] = np.maximum(p[free] + t * step, 0.0)
                new = new / new.sum()
                value_new, chance_new, d_new = slopes(new)
                if value_new >= value - 1e-13 * abs(value):
                    moved = value_new > value
                    p, value, chance, d = new, value_new, chance_new, d_new
                    break
                t /= 2
            if hit or not moved:
                break
    return [(a[0], b[0], float(c)) for (a, b), c in zip(inner, p) if c > 0], value
"##;

/// The points of a probability plot and the straight line through them.
pub const POINTS: &str = r##"def plotted(rows):
    """The points of the probability plot: (time, share failed by it, 1 less that), one for each
    failed unit, or each interval of Turnbull's estimate."""
    if not only_exact(rows):
        total, units, out = 0.0, sum(row[2] for row in rows), []
        for _, end, chance in turnbull(rows)[0]:
            total += chance
            if end < math.inf and total < 1 - 1e-12:
                out.append((end, total, 1 - total))
        return out
    times = tied(rows)
    n = sum(t[1] + t[2] for t in times)
    before, rank, survival, out = 0.0, 0.0, 1.0, []
    for time, failed, removed in times:
        for done in range(int(failed)):
            left = n - (before + done)
            last = survival
            if positions == "median":  # median ranks, by Johnson's adjusted ranks
                rank = (left * rank + n + 1) / (left + 1)
                p = (rank - 0.3) / (n + 0.4)
            elif positions == "herd-johnson":
                survival *= left / (left + 1)
                p = 1 - survival
            elif positions == "modified-km":
                survival *= (left - 1) / left
                p = 1 - 0.5 * (last + survival)
            else:  # Kaplan and Meier's own
                survival *= (left - 1) / left
                p = 1 - 0.1 * last if survival <= 0 else 1 - survival
            out.append((time, p, 1 - p))
        before += failed + removed
    return out


def quantile(base, p, q):
    """The z that a share p lies below; q = 1 - p, given apart so both tails keep their digits."""
    if base == "smallest":
        return math.log(-math.log1p(-p)) if p < 0.5 else math.log(-math.log(q))
    if base == "largest":
        return -quantile("smallest", q, p)
    if base == "normal":
        return float(special.ndtri(p)) if p < 0.5 else -float(special.ndtri(q))
    return math.log(p / q)


def ln_ratio(a, b):
    """ln(a/b), by the difference where they are close."""
    return math.log1p((a - b) / b) if 0.5 < a / b < 2 else math.log(a / b)


def cross(a, b):
    """The sum of products about the means."""
    ma, mb = math.fsum(a) / len(a), math.fsum(b) / len(b)
    return math.fsum((x - ma) * (y - mb) for x, y in zip(a, b))


def correlation(a, b):
    return min(1.0, max(-1.0, cross(a, b) / (math.sqrt(cross(a, a)) * math.sqrt(cross(b, b)))))


def reach(times, first, span):
    """The distances of a threshold below the first failure to look at: from 10^4 of the data's
    range to 10^-9 of the way to the middle time, two for each factor of e."""
    past = sorted(t - first for t in times if t > first)
    near = past[len(past) // 2] if past else span
    steps = math.ceil(2 * math.log(span / near * (1e4 / 1e-9)))
    return [span * 1e4 * math.exp(-0.5 * i) for i in range(steps + 1)], near


def straightest(times, z, first, last):
    """The threshold that makes the points of the plot straightest: the best interior maximum of
    their correlation."""
    span = last - first

    def slope(s):
        y = [math.log1p((t - first) / s) for t in times]
        u = [-s / (t - first + s) for t in times]
        return cross(u, z) / cross(y, z) - cross(u, y) / cross(y, y)

    def r(s):
        return correlation([math.log1p((t - first) / s) for t in times], z)

    far, best, before, rises = correlation(times, z), None, None, False
    for s in reach(times, first, span)[0]:
        try:
            d = slope(s)
        except ZeroDivisionError:
            continue
        if before is not None and before[1] > 0 >= d:
            ends = {math.log(s): d, before[0]: before[1]}
            top = math.exp(optimize.brentq(lambda v: ends[v] if v in ends else slope(math.exp(v)), *ends, xtol=1e-14, rtol=1e-14, maxiter=200))
            if r(top) > far and (best is None or r(top) > r(best)):
                best = top
        rises, before = d > 0, (math.log(s), d)
    if best is None:
        raise Refused("threshold-unbounded" if rises else "threshold-runs-off")
    return first - best


def line_fit(family, points, sigma):
    """The least-squares line of the times on the plot's scores, y = location + scale z:
    (origin, location from it, scale, threshold, correlation)."""
    base, log, threshold, held = FAMILIES[family]
    sigma = held if held is not None else sigma
    if not points:
        raise Refused("no-failures")
    times = [t for t, _, _ in points]
    first, last = min(times), max(times)
    if first == last and (sigma is None or threshold):
        raise Refused("one-time")
    if log and not threshold and first <= 0:
        raise Refused("nonpositive")
    if threshold and len(set(times)) < 3:
        raise Refused("threshold-unbounded")  # any threshold puts two different times on a line
    if family == "exponential2":
        # t = threshold + scale (-ln(1 - p)) is a line already.
        e = [-math.log1p(-p) if p < 0.5 else -math.log(q) for _, p, q in points]
        t = [v - first for v in times]
        theta = cross(t, e) / cross(e, e)
        return theta, 0.0, 1.0, first + (math.fsum(t) / len(t) - theta * math.fsum(e) / len(e)), correlation(t, e)
    z = [quantile(base, p, q) for _, p, q in points]
    middle = sorted(times)[len(times) // 2]
    lam = straightest(times, z, first, last) if threshold else 0.0
    origin = middle - lam
    y = [ln_ratio(t - lam, origin) if log else t - origin for t in times]
    s = sigma if sigma is not None else cross(y, z) / cross(z, z)
    if not (s > 0 and math.isfinite(s)):
        raise Refused("one-time")
    r = correlation(y, z) if first < last and len(times) > 1 else math.nan
    return origin, math.fsum(y) / len(y) - s * math.fsum(z) / len(z), s, lam, r
"##;

/// The standard distributions: logs of their chances with two slopes, far into the tails.
pub const BASE: &str = r##"def ln_pdf(base, z):
    """ln f(z) with its first and second derivatives."""
    if base == "smallest":
        e = np.exp(z)
        return z - e, 1 - e, -e
    if base == "largest":
        e = np.exp(-z)
        return -z - e, e - 1, -e
    if base == "normal":
        return -0.5 * z * z - HALF_LN_2PI, -z, -np.ones_like(z)
    return z - 2 * np.logaddexp(0, z), 1 - 2 * special.expit(z), -2 * special.expit(z) * special.expit(-z)


def ln_sf(base, z):
    """ln S(z), the chance of lasting past z, with its derivatives."""
    if base == "smallest":
        e = np.exp(z)
        return -e, -e, -e
    if base == "largest":
        v, a, b = ln_cdf("smallest", -z)
        return v, -a, b
    if base == "normal":
        v = special.log_ndtr(-z)
        far = np.maximum(z, 50.0)  # where the hazard is z and a little, as its series gives it
        over = 1 / far - 2 / far**3 + 10 / far**5
        h = np.where(z > 50, z + over, np.exp(-0.5 * z * z - HALF_LN_2PI - v))
        return v, -h, -h * np.where(z > 50, over, h - z)
    return -np.logaddexp(0, z), -special.expit(z), -special.expit(z) * special.expit(-z)


def ln_cdf(base, z):
    """ln F(z), the chance of having failed by z, with its derivatives."""
    if base == "smallest":
        e = np.exp(z)
        g = np.where(e > 0, e / np.where(e > 0, np.expm1(e), 1), 1.0)
        g = np.where(np.isfinite(g), g, 0.0)
        v = np.where(e > 1, np.log1p(-np.exp(-e)), np.where(e > 1e-300, np.log(-np.expm1(-np.maximum(e, 1e-300))), z))
        rest = np.where(e < 0.01, -e / 2 - e * e / 12 + e**4 / 720, 1 - e - g)
        return v, g, np.where(g > 0, g * rest, 0.0)
    if base == "normal":
        v, a, b = ln_sf("normal", -z)
        return v, -a, b
    if base == "logistic":
        v, a, b = ln_sf("logistic", -z)
        return v, -a, b
    e = np.exp(-z)
    return -e, e, -e


NODES, WEIGHTS = np.polynomial.legendre.leggauss(24)


def ln_between(base, a, d):
    """ln(F(a + d) - F(a)) with its derivatives in a and d: (value, a, d, aa, ad, dd)."""
    b = a + d
    fb, f1b, _ = ln_pdf(base, b)
    fa, f1a, _ = ln_pdf(base, a)
    # On the side where the two chances are small.
    up = a + b > 0
    sa, sb, ca, cb = ln_sf(base, a)[0], ln_sf(base, b)[0], ln_cdf(base, a)[0], ln_cdf(base, b)[0]
    wide = np.where(up, sa + np.log(-np.expm1(np.minimum(sb - sa, -1e-300))), cb + np.log(-np.expm1(np.minimum(ca - cb, -1e-300))))
    pa, pb = np.exp(fa - wide), np.exp(fb - wide)
    slope, bend = pb - pa, pb * f1b - pa * f1a
    # Narrow ones by Gauss and Legendre's rule, where the difference would cancel.
    at = a[:, None] + d[:, None] * (1 + NODES) / 2
    f, f1, f2 = ln_pdf(base, at)
    top = f.max(axis=1)
    part = WEIGHTS / 2 * np.exp(f - top[:, None])
    mass = part.sum(axis=1)
    narrow = d < 0.1
    value = np.where(narrow, np.log(d) + top + np.log(mass), wide)
    pb = np.where(narrow, np.exp(fb - value), pb)
    slope = np.where(narrow, (part * f1).sum(axis=1) / mass, slope)
    bend = np.where(narrow, (part * (f2 + f1 * f1)).sum(axis=1) / mass, bend)
    return value, slope, pb, bend - slope**2, pb * (f1b - slope), pb * (f1b - pb)
"##;

/// Maximum likelihood by Newton's method, and the search for a threshold.
pub const ML: &str = r##"class Likelihood:
    """The log-likelihood of one sample, worked in g = location/scale, h = 1/scale (in which it has
    a single maximum) and the threshold; the times in units of `unit`, a power of two."""

    def __init__(self, family, rows, sigma=None):
        self.family = family
        self.base, self.log, self.threshold, held = FAMILIES[family]
        sigma = held if held is not None else sigma
        times = [t for row in rows for t in row[:2] if t is not None]
        lo, hi = min(times), max(times)
        self.shift = 0.0 if self.log else sorted(times)[len(times) // 2]
        size = max(abs(lo), abs(hi)) if self.log else hi / 2 - lo / 2
        if self.log and not self.threshold and lo > 0:
            size = math.sqrt(lo) * math.sqrt(hi)
        # A threshold far from 0 against the spread: the times less the first, which is exact.
        self.far = lo if self.threshold and (0 < lo < hi <= 2 * lo or 2 * hi <= lo < hi < 0) else 0.0
        if self.far:
            size = hi - lo
        self.unit = 2.0 ** math.floor(math.log2(size)) if size > 0 else 1.0
        self.h = None if sigma is None else 1 / sigma if self.log else self.unit / sigma
        kept = []
        for a, b, w, _ in rows:
            floor = 0.0 if self.log and not self.threshold else -math.inf
            if a is not None and b is not None and a < b and a <= floor:
                a = None
            if b is None and a <= floor:
                continue  # before life can end this says nothing
            if b is not None and b <= floor:
                raise Refused("nonpositive")
            kept.append((a, b, w))
        if not any(b is not None for _, b, _ in kept):
            raise Refused("no-failures")
        self.check(kept, sigma is None or self.threshold)
        u = lambda t: math.nan if t is None else (t - self.shift - self.far) / self.unit
        self.a = np.array([u(a if a is not None else b) for a, b, _ in kept])
        self.b = np.array([u(b if b is not None else a) for a, b, _ in kept])
        self.w = np.array([w for *_, w in kept])
        kinds = [kind((a, b, w, None)) for a, b, w in kept]
        self.at = {k: np.array([i for i, v in enumerate(kinds) if v == k], dtype=int) for k in ("failed", "running", "left", "between")}
        self.exact = float(self.w[self.at["failed"]].sum())

    def check(self, kept, free):
        """Whether a best fit exists (its scale estimated, if `free`)."""
        exact = [a for a, b, _ in kept if a is not None and a == b]
        between = [(a, b) for a, b, _ in kept if a is not None and b is not None and a < b]
        running = [a for a, b, _ in kept if b is None]
        left = [b for a, b, _ in kept if a is None]
        if not exact and not between and not running:
            raise Refused("only-left")
        if not free:
            return
        low = max(running + [a for a, _ in between], default=-math.inf)
        high = min(left + [b for _, b in between], default=math.inf)
        if exact:
            if min(exact) == max(exact) and low <= exact[0] <= high:
                raise Refused("one-time")
        elif low <= high:
            raise Refused("one-time")
        elif not between:
            logs = self.log and not self.threshold
            y = (lambda t: math.log(t)) if logs else (lambda t: t - self.shift)
            mean = lambda pick: math.fsum(w * y(t) for t, w in pick) / sum(w for _, w in pick)
            if mean([(b, w) for a, b, w in kept if a is None]) <= mean([(a, w) for a, b, w in kept if b is None]):
                raise Refused("no-trend")

    def origin(self, lam):
        """The middle time past the threshold, which log times are taken over."""
        if not self.log:
            return 1.0
        times = np.concatenate([self.a, self.b[self.at["between"]]])
        weights = np.concatenate([self.w, self.w[self.at["between"]]])
        keep = times > lam
        order = np.argsort(times[keep], kind="stable")
        running = np.cumsum(weights[keep][order])
        return float(times[keep][order][min(np.searchsorted(running, running[-1] / 2), len(running) - 1)]) - lam

    def place(self, t, lam, c):
        """(y, 1/(t - threshold)) of times past the threshold."""
        if not self.log:
            return t, np.zeros_like(t)
        past = t - lam
        near = np.abs(past / c - 1) < 0.5
        with np.errstate(divide="ignore", invalid="ignore"):
            return np.where(near, np.log1p(np.where(near, (past - c) / c, 0)), np.log(past / c)), 1 / past

    def slopes(self, g, h, lam, c):
        """ln L with its gradient and Hessian in (g, h, threshold)."""
        parts, G, H = [], [[], [], []], {(i, j): [] for i in range(3) for j in range(i, 3)}

        def add(w, value, gradient, hessian):
            parts.append(w * value)
            for i in range(3):
                G[i].append(w * gradient[i])
            for key, v in hessian.items():
                H[key].append(w * v)

        for name, i in self.at.items():
            if len(i) == 0:
                continue
            a, w = self.a[i], self.w[i]
            if self.log and name in ("running", "between"):
                # Below the threshold a unit still running says nothing, and one that failed later
                # had only failed by then.
                past = a > lam
                if name == "running":
                    a, w, i = a[past], w[past], i[past]
                elif not np.all(past):
                    b, wb = self.b[i][~past], w[~past]
                    y, r = self.place(b, lam, c)
                    self.one(ln_cdf, "left", y, r, g, h, wb, add)
                    a, w, i = a[past], w[past], i[past]
                if len(a) == 0:
                    continue
            y, r = self.place(a, lam, c)
            if name != "between":
                self.one({"failed": ln_pdf, "running": ln_sf, "left": ln_cdf}[name], name, y, r, g, h, w, add)
                continue
            b = self.b[i]
            yb, rb = self.place(b, lam, c)
            wide = np.log1p((b - a) / (a - lam)) if self.log else b - a
            rd = rb - r
            v, da, dd, aa, ad, ddd = ln_between(self.base, h * y - g, h * wide)
            # z = h y - g and its width h (y_b - y_a), each with its slopes in (g, h, threshold).
            za, zd = (-1.0, y, -h * r), (0.0, wide, -h * rd)
            second_a, second_d = {(1, 2): -r, (2, 2): -h * r * r}, {(1, 2): -rd, (2, 2): -h * (rb * rb - r * r)}
            hessian = {(p, q): aa * za[p] * za[q] + ad * (za[p] * zd[q] + zd[p] * za[q]) + ddd * zd[p] * zd[q]
                       + da * second_a.get((p, q), 0.0) + dd * second_d.get((p, q), 0.0) for p, q in H}
            add(w, v, [da * za[p] + dd * zd[p] for p in range(3)], hessian)

        def total(pieces):
            values = [float(x) for piece in pieces for x in np.atleast_1d(piece)]
            return math.fsum(values) if all(map(math.isfinite, values)) else math.nan

        hessian = np.zeros((3, 3))
        for (p, q), pieces in H.items():
            hessian[p, q] = hessian[q, p] = total(pieces)
        return total(parts), np.array([total(x) for x in G]), hessian

    def one(self, f, name, y, r, g, h, w, add):
        """Records of one time: f(z) at z = h y - g, and for a failure its density's ln h - y."""
        v, f1, f2 = f(self.base, h * y - g)
        z = (-1.0, y, -h * r)
        hessian = {(p, q): f2 * z[p] * z[q] for p in range(3) for q in range(p, 3)}
        hessian[1, 2] = hessian[1, 2] - f1 * r
        hessian[2, 2] = hessian[2, 2] - f1 * h * r * r
        gradient = [f1 * z[p] for p in range(3)]
        if name == "failed":
            v = v + math.log(h) - (y if self.log else 0.0)
            gradient[1] = gradient[1] + 1 / h
            gradient[2] = gradient[2] + r
            hessian[1, 1] = hessian[1, 1] - 1 / h**2
            hessian[2, 2] = hessian[2, 2] + r * r
        ones = np.ones_like(y)
        add(w, v, [x * ones for x in gradient], {k: x * ones for k, x in hessian.items()})

    def climb(self, free, theta, c):
        """Newton's method from theta in the places of (g, h, threshold) that are free."""
        theta = np.array(theta, dtype=float)
        first = float(self.b[np.concatenate([self.at["failed"], self.at["left"], self.at["between"]])].min())

        def at(theta):
            if not theta[1] > 0 or (self.log and self.threshold and theta[2] >= first):
                return -math.inf, None, None
            value = self.slopes(*theta, c)
            return value if math.isfinite(value[0]) else (-math.inf, None, None)

        value, gradient, hessian = at(theta)
        last = False
        for _ in range(200):
            if gradient is None:
                raise Refused("not-settled")
            part = -hessian[np.ix_(free, free)]
            size = np.sqrt(np.maximum(np.abs(np.diag(part)), 1e-300))
            scaled = part / np.outer(size, size)
            push = 0.0
            while True:
                try:
                    lower = np.linalg.cholesky(scaled + push * np.eye(len(free)))
                    break
                except np.linalg.LinAlgError:
                    push = max(2 * push, 1e-3)
            step = np.linalg.solve(lower.T, np.linalg.solve(lower, gradient[free] / size))
            t, moved = 1.0, False
            for _ in range(60):
                new = theta.copy()
                new[free] = theta[free] + t * step / size
                found = at(new)
                if found[0] >= value - 1e-13 * abs(value):
                    moved = True
                    break
                t /= 2
            if not moved:
                break
            theta, (value, gradient, hessian) = new, found
            if last:
                break
            last = push == 0.0 and t == 1.0 and np.max(np.abs(step)) < 1e-7
        return theta, value, gradient, hessian

    def start(self, lam, c):
        """The failures' middle and a generous spread."""
        t = np.concatenate([self.a, self.b[self.at["between"]]])
        y = self.place(t[t > lam] if self.log else t, lam, c)[0]
        sigma = 1 / self.h if self.h is not None else 0.4 * (y.max() - y.min()) or 1.0
        return [float(y.mean()) / sigma, 1 / sigma, lam]

    def held(self, lam):
        """The best fit at a threshold (0 without one)."""
        c = self.origin(lam)
        free = [0] if self.h is not None else [0, 1]
        return self.climb(free, self.start(lam, c), c), c

    def result(self, theta, value, hessian, free, c, chosen):
        """The fit in (location, ln scale, threshold) with their covariance."""
        g, h, lam = theta
        inverse = np.linalg.inv(-hessian[np.ix_(free, free)] / np.outer(*[np.sqrt(np.abs(np.diag(hessian)[free]))] * 2))
        size = np.sqrt(np.abs(np.diag(hessian)[free]))
        inverse = inverse / np.outer(size, size)
        turn = {0: [1 / h, 0.0, 0.0], 1: [-g / h**2, -1 / h, 0.0], 2: [0.0, 0.0, 1.0]}
        J = np.array([turn[i] for i in free]).T
        return {
            "family": self.family, "unit": self.unit, "shift": self.shift, "origin": c if self.log else 0.0, "location": g / h,
            "scale": 1 / h, "threshold": lam + self.far / self.unit if self.threshold else 0.0, "chosen": chosen, "covariance": J @ inverse @ J.T,
            "free": len(free) + (chosen == "first-failure"), "held": self.h is not None,
            "logLikelihood": value - self.exact * (math.log(self.unit) + (math.log(c) if self.log else 0.0)),
        }

    def fit(self):
        if not self.threshold:
            (theta, value, _, hessian), c = self.held(0.0)
            return self.result(theta, value, hessian, [0] if self.h is not None else [0, 1], c, "none")
        # The highest interior maximum over the threshold (with a threshold near the first failure
        # the likelihood grows without end), from a scan of the likelihood's slope in it.
        failed = np.concatenate([self.at["failed"], self.at["left"], self.at["between"]])
        first = float(self.b[failed].min())
        exact_first = bool(np.any(self.b[self.at["failed"]] == first))
        times = np.concatenate([self.a, self.b[self.at["between"]]])
        distances, near = reach([float(t) for t in times], first, float(times.max() - times.min()))
        free = [0] if self.h is not None else [0, 1]
        total = lambda value, c: value - self.exact * math.log(c)
        before, best, far = None, None, None
        for s in distances:
            if first - s == first:
                break
            try:
                (theta, value, gradient, _), c = self.held(first - s)
            except Refused:
                continue
            if far is None:
                far = (total(value, c), gradient[2])
            if before is not None and before[1] > 0 >= gradient[2]:
                ends = {math.log(s): gradient[2], before[0]: before[1]}
                s = math.exp(optimize.brentq(lambda v: ends[v] if v in ends else self.held(first - math.exp(v))[0][2][2], *ends, xtol=1e-9, maxiter=60))
                (theta, _, _, _), c = self.held(first - s)
                try:
                    top = self.climb(free + [2], theta, c)
                    if total(top[1], c) > far[0] and (best is None or total(top[1], c) > total(best[0][1], best[1])):
                        best = (top, c)
                except Refused:
                    pass
            before = (math.log(s), gradient[2])
        if best is not None:
            (theta, value, _, hessian), c = best
            return self.result(theta, value, hessian, free + [2], c, "estimated")
        if (far is not None and far[1] < 0) or not exact_first:
            raise Refused("threshold-runs-off")
        # It rises all the way to the first failure: the threshold whose own fit expects the first
        # failure when it came, held there.
        on_test = self.w.sum() - self.w[self.at["running"]][self.a[self.at["running"]] < first].sum()

        def gap(u):
            (theta, *_), c = self.held(first - math.exp(u))
            return u - (math.log(c) + theta[0] / theta[1] + ln_mean_first(self.base, 1 / theta[1], on_test))

        before = None
        for i in range(math.ceil(2 * math.log(float(times.max() - times.min()) / near * 1e10)) + 1):
            u = math.log(near * 1e-6) + 0.5 * i
            if first - math.exp(u) == first:
                continue
            try:
                here = gap(u)
            except Refused:
                continue
            if before is not None and before[1] < 0 <= here:
                lam = first - math.exp(optimize.brentq(gap, before[0], u, xtol=1e-14, rtol=1e-14, maxiter=200))
                (theta, value, _, hessian), c = self.held(lam)
                return self.result(theta, value, hessian, free, c, "first-failure")
            before = (u, here)
        raise Refused("threshold-unbounded")


def ln_mean_first(base, sigma, n):
    """ln E[exp(sigma Z)], Z the least of n standard values."""
    if base == "smallest":
        return math.lgamma(1 + sigma) - sigma * math.log(n)
    if base == "logistic":
        return math.inf if sigma >= n else math.lgamma(1 + sigma) + math.lgamma(n - sigma) - math.lgamma(n)
    g = lambda x: math.log(n) - x * x / 2 - HALF_LN_2PI + (n - 1) * float(special.log_ndtr(-x)) + sigma * x
    top = optimize.minimize_scalar(lambda x: -g(x), bounds=(-40 - sigma, 40 + sigma), method="bounded", options={"xatol": 1e-10}).x
    peak = g(top)
    left = right = 0.5
    while g(top - left) > peak - 40:
        left *= 1.25
    while g(top + right) > peak - 40:
        right *= 1.25
    edges = np.linspace(top - left, top + right, 9)
    return peak + math.log(math.fsum(
        integrate.quad(lambda x: math.exp(g(x) - peak), a, b, epsabs=0, epsrel=1e-13, limit=200)[0] for a, b in zip(edges, edges[1:])))
"##;

/// What a fit says: its percentiles, chances, hazard, mean and spread with their limits.
pub const DESCRIBE: &str = r##"def as_fit(family, line, sigma):
    """A line through the points of the plot as a fit: no covariance, so no standard errors."""
    origin, location, scale, lam, _ = line
    base, log, threshold, held = FAMILIES[family]
    return {"family": family, "unit": 1.0, "shift": 0.0 if log else origin, "origin": origin if log else 0.0, "location": location,
            "scale": scale, "threshold": lam, "chosen": "straightest" if threshold else "none", "covariance": None, "free": 0,
            "held": held is not None or sigma is not None, "logLikelihood": math.nan}


def error(fit, at_location, at_scale, at_threshold=0.0):
    """The delta method: the standard error of what has these slopes in the location, ln scale and
    threshold."""
    c = fit["covariance"]
    if c is None:
        return math.nan
    g = np.array([at_location, at_scale, at_threshold])
    terms = [float(g[i] * c[i, j] * g[j]) for i in range(3) for j in range(3)]
    return math.sqrt(max(0.0, math.fsum(terms))) if all(map(math.isfinite, terms)) else math.nan


def time_at(fit, v, at_scale):
    """The time at y = v (from the origin), whose slope in ln scale is at_scale."""
    if not FAMILIES[fit["family"]][1]:
        t, se = fit["shift"] + fit["unit"] * v, fit["unit"] * error(fit, 1.0, at_scale)
        return plain(t, se)
    past, lam, unit = fit["origin"] * exp(v), fit["threshold"], fit["unit"]
    if fit["chosen"] != "estimated":
        p = positive(past * unit, error(fit, 1.0, at_scale))
        if lam == 0:
            return p
        return {k: None if x is None else x if k == "se" else lam * unit + x for k, x in p.items()}
    t = lam + past
    se = error(fit, past, past * at_scale, 1.0)
    return positive(t * unit, se / t) if t > 0 else plain(t * unit, se * unit)


def exp(x):
    return x if math.isnan(x) else math.inf if x > 709.78 else math.exp(x)


def percentile(fit, p, q):
    s = fit["scale"] * quantile(FAMILIES[fit["family"]][0], p, q)
    return time_at(fit, fit["location"] + s, s)


def standardized(fit, t):
    """(y, z, 1/(t - threshold)) of a time, in the fit's units; None at or below the threshold."""
    if FAMILIES[fit["family"]][1]:
        past = t / fit["unit"] - fit["threshold"]
        if past <= 0:
            return None
        y, r = ln_ratio(past, fit["origin"]), 1 / past
    else:
        y, r = (t - fit["shift"]) / fit["unit"], 0.0
    return y, (y - fit["location"]) / fit["scale"], r


def one(f, base, z):
    """A function of the arrays above at one z."""
    return tuple(float(v[0]) for v in f(base, np.array([float(z)])))


def survival(fit, t):
    """The chance of lasting past a time and of failing by it, their intervals by z."""
    at = standardized(fit, t)
    if at is None:
        return point(1.0, 0.0, 1.0, 1.0), point(0.0, 0.0, 0.0, 0.0)
    base = FAMILIES[fit["family"]][0]
    _, z, r = at
    se = error(fit, -1 / fit["scale"], -z, -r / fit["scale"])
    alive = lambda z: math.nan if math.isnan(z) else math.exp(one(ln_sf, base, z)[0])
    gone = lambda z: math.nan if math.isnan(z) else math.exp(one(ln_cdf, base, z)[0])
    step = math.exp(one(ln_pdf, base, z)[0]) * se
    return point(alive(z), step, alive(z + z_level * se), alive(z - z_level * se)), \
        point(gone(z), step, gone(z - z_level * se), gone(z + z_level * se))


def ln_hazard(base, z):
    """ln of the standard distribution's hazard f/S and its slope, with no difference of tails."""
    if base == "smallest":
        return z, 1.0
    if base == "logistic":
        return -float(np.logaddexp(0, -z)), float(special.expit(-z))
    if base == "largest":
        e = exp(-z)
        r = 1.0 if e == 0 else 0.0 if e > 700 else e / math.expm1(e)
        rest = e / 2 + e * e / 12 - e**4 / 720 if e < 0.01 else e + r - 1
        return math.log(r) if e < 1 else -z - e - math.log1p(-math.exp(-e)), rest
    v = float(-0.5 * z * z - HALF_LN_2PI - special.log_ndtr(-z)) if z < 0 else 0.5 * math.log(2 / math.pi) - math.log(special.erfcx(z / math.sqrt(2)))
    return v, 1 / z - 2 / z**3 + 10 / z**5 - 74 / z**7 if z > 100 else math.exp(v) - z


def hazard(fit, t):
    """The rate at which units still running fail at a time."""
    at = standardized(fit, t)
    if at is None:
        return point(0.0, 0.0, 0.0, 0.0)
    base, log, *_ = FAMILIES[fit["family"]]
    y, z, r = at
    (v, slope), h = ln_hazard(base, z), 1 / fit["scale"]
    v += math.log(h) - (y + math.log(fit["origin"]) if log else 0.0)
    se = error(fit, -slope * h, -slope * z - 1, r - slope * r * h)
    v, unit = float(v), fit["unit"]
    if 0 < exp(v) < math.inf:
        return positive(exp(v) / unit, se)
    return point(exp(v) / unit, exp(v) * se / unit, exp(v - z_level * se) / unit, exp(v + z_level * se) / unit)


def ln_moments(base, s):
    """ln E[exp(s Z)] and the logarithm of 1 plus the squared coefficient of variation of exp(s Z),
    each with its slope in ln s; None where infinite."""
    if base == "normal":
        return (s * s / 2, s * s), (s * s, 2 * s * s)
    zeta = [float(special.zeta(k)) for k in range(2, 60)]
    if base == "smallest":
        first = (math.lgamma(1 + s), s * float(special.digamma(1 + s)))
        if s < 0.1:  # by the series of ln Gamma, where the two nearly cancel
            terms = [(-1) ** k * c * (2.0**k - 2) * s**k / k for k, c in enumerate(zeta, 2)]
            return first, (math.fsum(terms), math.fsum(k * t for k, t in enumerate(terms, 2)))
        return first, (math.lgamma(1 + 2 * s) - 2 * math.lgamma(1 + s), 2 * s * float(special.digamma(1 + 2 * s) - special.digamma(1 + s)))
    first = None if s >= 1 else (-math.log(math.sin(math.pi * s) / (math.pi * s)), 1 - math.pi * s / math.tan(math.pi * s) if s > 1e-3
                                 else (math.pi * s) ** 2 / 3 + (math.pi * s) ** 4 / 45)
    if s >= 0.5:
        return first, None
    if s < 0.1:
        terms = [2 * c * (4.0**k - 2) / (2 * k) * s ** (2 * k) for k, c in ((k, zeta[2 * k - 2]) for k in range(1, 25))]
        first = (math.fsum(c * s ** (2 * k) / k for k, c in ((k, zeta[2 * k - 2]) for k in range(1, 25))), first[1])
        return first, (math.fsum(terms), math.fsum(2 * k * t for k, t in enumerate(terms, 1)))
    x = math.pi * s
    return first, (math.log(math.tan(x) / x), 2 * x / math.sin(2 * x) - 1)


def moments(fit):
    """The mean, the standard deviation and the interquartile range."""
    base, log, *_ = FAMILIES[fit["family"]]
    s, unit = fit["scale"], fit["unit"]
    low, high = quantile(base, 0.25, 0.75), quantile(base, 0.75, 0.25)
    width = s * (high - low)
    if not log:
        shift, spread = {"smallest": (-np.euler_gamma, math.pi / math.sqrt(6)), "largest": (np.euler_gamma, math.pi / math.sqrt(6)),
                         "normal": (0.0, 1.0), "logistic": (0.0, math.pi / math.sqrt(3))}[base]
        se = error(fit, 0.0, 1.0)
        return time_at(fit, fit["location"] + s * shift, s * shift), positive(s * spread * unit, se), positive(width * unit, se)
    first, second = ln_moments(base, s)
    mean = None if first is None else time_at(fit, fit["location"] + first[0], first[1])
    spread = None
    if second is not None:
        d = math.expm1(second[0])
        spread = positive(unit * fit["origin"] * exp(fit["location"] + first[0]) * math.sqrt(d),
                          error(fit, 1.0, first[1] + 0.5 * second[1] * (1 + 1 / d)))
    d = math.expm1(width)
    between = positive(unit * fit["origin"] * exp(fit["location"] + s * low) * d, error(fit, 1.0, s * low + width * (1 + 1 / d)))
    return mean, spread, between


def parameters(fit):
    base, log, threshold, held = FAMILIES[fit["family"]]
    s, unit, held = fit["scale"], fit["unit"], fit["held"]
    unknown = fit["covariance"] is None
    se_scale = math.nan if unknown else 0.0 if held else error(fit, 0.0, 1.0)
    given = held and (not unknown or assumed is not None)
    out = []
    if base == "smallest" and log:
        size = positive(unit * fit["origin"] * exp(fit["location"]), error(fit, 1.0, 0.0))
        if fit["family"].startswith("weibull"):
            out.append({"name": "shape", **positive(1 / s, se_scale), "fixed": given})
        out.append({"name": "scale", **size, "fixed": False})
    else:
        at = plain(math.log(unit) + math.log(fit["origin"]) + fit["location"], error(fit, 1.0, 0.0)) if log else time_at(fit, fit["location"], 0.0)
        out += [{"name": "location", **at, "fixed": False}, {"name": "scale", **positive(s * (1 if log else unit), se_scale), "fixed": given}]
    if threshold:
        free = fit["chosen"] == "estimated"
        se = math.nan if unknown else error(fit, 0.0, 0.0, 1.0) if free else 0.0
        out.append({"name": "threshold", **plain(fit["threshold"] * unit, se * unit), "fixed": fit["chosen"] == "first-failure"})
    return out


def anderson_darling(points, fit):
    """How far the fit lies from the points of the plot, weighing the tails (adjusted)."""
    base = FAMILIES[fit["family"]][0]
    chance, ln_z, ln_rest, f, terms = 0.0, 0.0, 0.0, 0.0, []
    for i in range(len(points) + 1):
        if i < len(points):
            at = standardized(fit, points[i][0])
            if at is None:
                return None
            z, rest = one(ln_cdf, base, at[1])[0], one(ln_sf, base, at[1])[0]
            new = math.exp(z)
        else:
            new, z, rest = 1 - 1e-12, math.log1p(-1e-12), math.log(1e-12)
        terms += [chance, -new, -rest, ln_rest, 2 * f * (rest - ln_rest)]
        if f > 0:
            terms.append(f * f * ((z - rest) - (ln_z - ln_rest)))
        chance, ln_z, ln_rest = new, z, rest
        f = points[i][1] if i < len(points) else f
    return finite(len(points) * math.fsum(terms)) if all(map(math.isfinite, terms)) else None


def shares(percent):
    return percent / 100, (100 - percent) / 100


def axis():
    """The times the curves are drawn over."""
    times = [t for sample in samples for row in sample for t in row[:2] if t is not None]
    low, high = min(times), max(times)
    whole = (analysis != "compare" and not FAMILIES[families[0]][1]) or low < 0
    room = 0.25 * (max(high - low, 1e-9 * abs(high)) if whole else high)
    start, end = low - room if whole else 0.0, high + room if high > 0 or whole else 1.0
    return [start + (end - start) * i / 100 for i in range(101)]


def curve(alive, rate):
    """The survival and hazard curves with their limits."""
    s, h = [alive(t) for t in grid], [rate(t) for t in grid]
    return {"time": grid, "survival": [p["estimate"] for p in s], "lower": [p["lower"] for p in s], "upper": [p["upper"] for p in s],
            "hazard": [p["estimate"] for p in h], "hazardLower": [p["lower"] for p in h], "hazardUpper": [p["upper"] for p in h]}


def describe(fit, points, r):
    base = FAMILIES[fit["family"]][0]
    mean, deviation, iqr = moments(fit)
    likely = fit["covariance"] is not None
    scores = [quantile(base, p, q) for _, p, q in points] + [quantile(base, 0.01, 0.99), quantile(base, 0.99, 0.01)]
    low, high = min(scores), max(scores)
    line = []
    for i in range(41):
        at = low + (high - low) * i / 40
        p, q = math.exp(one(ln_cdf, base, at)[0]), math.exp(one(ln_sf, base, at)[0])
        line.append((100 * p, percentile(fit, p, q)))
    alive = [survival(fit, t) for t in times]
    return {
        "family": fit["family"], "threshold": fit["chosen"], "parameters": parameters(fit),
        "logLikelihood": finite(fit["logLikelihood"]) if likely else None,
        "aic": finite(2 * fit["free"] - 2 * fit["logLikelihood"]) if likely else None,
        "mean": mean, "deviation": deviation, "iqr": iqr,
        "q1": percentile(fit, 0.25, 0.75), "median": percentile(fit, 0.5, 0.5), "q3": percentile(fit, 0.75, 0.25), "b10": percentile(fit, 0.1, 0.9),
        "percentiles": [{"percent": p, **percentile(fit, *shares(p))} for p in percents],
        "survival": [{"time": t, "survival": s, "failure": f} for t, (s, f) in zip(times, alive)],
        "andersonDarling": anderson_darling(points, fit), "correlation": finite(r),
        "points": {"time": [t for t, _, _ in points], "percent": [100 * p for _, p, _ in points]},
        "line": {"percent": [p for p, _ in line], "fit": [x["estimate"] for _, x in line],
                 "lower": [x["lower"] for _, x in line], "upper": [x["upper"] for _, x in line]},
        "curve": curve(lambda t: survival(fit, t)[0], lambda t: hazard(fit, t)),
    }


def fitted(family, rows, points, sigma=None):
    """The fit by the method asked and the correlation of the plot's points."""
    if method == "ls":
        line = line_fit(family, points, sigma)
        return as_fit(family, line, sigma), line[4]
    try:
        r = line_fit(family, points, sigma)[4]
    except Refused:
        r = math.nan
    return Likelihood(family, rows, sigma).fit(), r


def staircase(rows):
    """Kaplan and Meier's or Turnbull's survival, to draw beside a fitted curve, and the times at
    which units still running were taken off."""
    running = sorted({a for a, b, *_ in rows if b is None})
    if only_exact(rows):
        steps = kaplan_meier(rows)
        return {"time": [s[0] for s in steps], "survival": [s[3] for s in steps], "running": running}
    left, out, masses = 1.0, [], turnbull(rows)[0]
    for i, (_, end, chance) in enumerate(masses):
        if end < math.inf:
            left = left - chance if i + 1 < len(masses) else 0.0
            out.append((end, max(left, 0.0)))
    return {"time": [t for t, _ in out], "survival": [s for _, s in out], "running": running}


def refuse(code):
    raise ValueError(f"No distribution can be fitted to these times ({code}).")
"##;

/// One distribution for each sample, the least life a test supports, and the samples compared.
pub const FIT: &str = r##"def promise(family, rows):
    """The least life a test supports at the confidence level with the scale (1/shape) assumed,
    even with no failure: the lower confidence bound of the location."""
    base, log, threshold, held = FAMILIES[family]
    sigma = held if held is not None else sigma_assumed
    if sigma is None or threshold or not only_exact(rows):
        return None
    failures = sum(row[2] for row in rows if kind(row) == "failed")
    last = max(row[0] for row in rows)
    if log and last <= 0:
        return None
    y = [(ln_ratio(row[0], last) if log else row[0] - last, row[2]) for row in rows if not log or row[0] > 0]
    if base == "smallest":
        # 2 sum (t/scale)^shape is chi-square on at most 2 (failures + 1) degrees of freedom.
        total = math.fsum(w * math.exp(v / sigma) for v, w in y)
        least = -math.log1p(-confidence) if failures == 0 else float(special.gammaincinv(failures + 1, confidence))
        location = sigma * math.log(total / least)
    elif failures > 0:
        return None
    else:
        def gap(m):
            return math.fsum(w * one(ln_sf, base, (v - m) / sigma)[0] for v, w in y) - math.log1p(-confidence)
        spread = 60 * sigma
        location = optimize.brentq(gap, -spread * 1e3 if gap(-spread) > 0 else -spread, spread * 1e3, xtol=1e-15 * min(1, sigma), rtol=1e-14, maxiter=500)
    fit = {"family": family, "unit": 1.0, "shift": 0.0 if log else last, "origin": last if log else 0.0, "location": location, "scale": sigma,
           "threshold": 0.0, "chosen": "none", "covariance": None, "free": 0, "held": True, "logLikelihood": math.nan}
    least = lambda p: p["estimate"]
    named = [{"name": p["name"], "least": least(p), "fixed": p["name"] == "shape" or (p["name"] == "scale" and len(parameters(fit)) == 2 and base + str(log) != "smallestTrue")}
             for p in parameters(fit)]
    mean = moments(fit)[0]
    return {
        "parameters": named, "b10": least(percentile(fit, 0.1, 0.9)), "median": least(percentile(fit, 0.5, 0.5)), "mean": mean and least(mean),
        "percentiles": [{"percent": p, "least": least(percentile(fit, *shares(p)))} for p in percents],
        "survival": [{"time": t, "least": least(survival(fit, t)[0])} for t in times],
        "curve": {"time": grid, "survival": [least(survival(fit, t)[0]) for t in grid]},
    }


def own_units(fit, which, base):
    """The parameters asked for less those of the first fit, and their covariance, in its units."""
    log = FAMILIES[fit["family"]][1]
    ratio = fit["unit"] / base["unit"]
    values = {
        "location": (ln_ratio(fit["origin"] * ratio, base["origin"]) + fit["location"] - base["location"], 1.0) if log else
        ((fit["shift"] - base["shift"]) / base["unit"] + fit["location"] * ratio - base["location"], ratio),
        "spread": (math.log(fit["scale"]) - math.log(base["scale"]) + (0.0 if log else math.log(ratio)), 1.0),
        "threshold": (fit["threshold"] * ratio - base["threshold"], ratio),
    }
    places = {"location": 0, "spread": 1, "threshold": 2}
    size = np.array([values[w][1] for w in which])
    i = [places[w] for w in which]
    return np.array([values[w][0] for w in which]), fit["covariance"][np.ix_(i, i)] * np.outer(size, size)


def equal(fits, which):
    """Wald's test that the samples share these parameters."""
    parts = [own_units(fit, which, fits[0]) for fit in fits]
    weights = [np.linalg.inv(v) for _, v in parts]
    mean = np.linalg.solve(sum(weights), sum(w @ x for w, (x, _) in zip(weights, parts)))
    chi_square = math.fsum(float((x - mean) @ w @ (x - mean)) for w, (x, _) in zip(weights, parts))
    df = len(which) * (len(fits) - 1)
    return {"chiSquare": chi_square, "df": df, "p": float(special.gammaincc(df / 2, chi_square / 2))}


def between(family, fits):
    """The tests of equal parameters, and each pair's ratios or differences with Bonferroni's
    simultaneous intervals."""
    if len(fits) < 2 or method == "ls":
        return None, []
    _, log, threshold, held = FAMILIES[family]
    kinds = [("location", ["location"])]
    free = held is None and assumed is None
    if free:
        kinds = [("spread", ["spread"])] + kinds + [("both", ["location", "spread"])]
    if threshold:
        kinds.insert(min(2, len(kinds)), ("threshold", ["threshold"]))
        if free:
            kinds[-1][1].append("threshold")
        else:
            kinds.append(("both", ["location", "threshold"]))
    chosen = [fit for _, fit in fits]
    tests = [{"test": name, **equal(chosen, which)} for name, which in kinds
             if "threshold" not in which or all(fit["chosen"] == "estimated" for fit in chosen)]
    share = (1 - confidence) / (len(fits) * (len(fits) - 1))
    z = -float(special.ndtri(share))
    ratio = lambda d, se: {"estimate": finite(exp(d)), "lower": finite(exp(d - z * se)), "upper": finite(exp(d + z * se))}
    gap = lambda d, se: {"estimate": finite(d), "lower": finite(d - z * se), "upper": finite(d + z * se)}
    comparisons = []
    for (i, a), (j, b) in itertools.combinations(fits, 2):
        def apart(which):
            d, v = own_units(b, [which], a)
            return float(d[0]), math.sqrt(v[0, 0] + a["covariance"][("location", "spread").index(which)][("location", "spread").index(which)])
        d, se = apart("location")
        row = {"a": i, "b": j, "location": ratio(d, se) if log else gap(d * a["unit"], se * a["unit"]), "spread": None}
        if free:
            d, se = apart("spread")
            row["spread"] = ratio(-d if family.startswith("weibull") else d, se)
        ma, mb = percentile(a, 0.5, 0.5), percentile(b, 0.5, 0.5)
        if log and ma["estimate"] > 0 and mb["estimate"] > 0:
            row["median"] = ratio(math.log(mb["estimate"] / ma["estimate"]), math.hypot(ma["se"] / ma["estimate"], mb["se"] / mb["estimate"]))
        else:
            row["median"] = gap(mb["estimate"] - ma["estimate"], math.hypot(ma["se"], mb["se"]))
        comparisons.append(row)
    return tests, comparisons


family = families[0]
if assumed is not None and (FAMILIES[family][2] or FAMILIES[family][3] is not None):
    raise ValueError("An assumed shape or scale needs a distribution that has one and has no threshold.")
sigma_assumed = None if assumed is None else 1 / assumed if family == "weibull" else assumed
grid = axis()
out, fits, codes = [], [], []
for i, rows in enumerate(samples):
    points = plotted(rows)
    entry = {"counts": counts(rows), "fit": None, "refused": None, "steps": staircase(rows), "promise": promise(family, rows)}
    try:
        fit, r = fitted(family, rows, points, sigma_assumed)
        entry["fit"] = describe(fit, points, r)
        fits.append((i, fit))
    except Refused as why:
        entry["refused"] = str(why)
        codes.append(str(why))
    out.append(entry)
if all(entry["fit"] is None and entry["promise"] is None for entry in out):
    refuse(codes[0])
tests, comparisons = between(family, fits)
result = {"samples": out, "tests": tests, "comparisons": comparisons}
"##;

/// Several distributions on the same times.
pub const COMPARE: &str = r##"grid = axis()
out, codes, done = [], [], False
for rows in samples:
    points, listed, best = plotted(rows), [], None
    for family in families:
        try:
            fit, r = fitted(family, rows, points)
        except Refused as why:
            listed.append({"family": family, "refused": str(why)})
            codes.append(str(why))
            continue
        entry = describe(fit, points, r)
        for key in ("curve", "survival", "percentiles", "deviation", "q1", "q3", "iqr"):
            del entry[key]
        entry["b1"] = percentile(fit, 0.01, 0.99)
        # The best: the lowest AIC, or by least squares the highest correlation; a threshold set by
        # the first failure is not at a maximum of the likelihood, so its AIC is not compared.
        score = entry["correlation"] if method == "ls" else None if fit["chosen"] == "first-failure" else -entry["aic"]
        if score is not None and (best is None or score > best[1]):
            best = (len(listed), score)
        listed.append(entry)
        done = True
    out.append({"counts": counts(rows), "fits": listed, "best": best and best[0]})
if not done:
    refuse(codes[0])
result = {"samples": out}
"##;

/// Several ways to fail, each with a life of its own, and the unit that has them all.
pub const MODES: &str = r##"def system(fits):
    """A unit that lasts until the first of its ways to fail strikes: their hazards add."""
    base, log, *_ = FAMILIES[fits[0]["family"]]

    def at(v):
        """The cumulative hazard at y = v, its slope in v, its standard error and each way's slopes."""
        total, slope, variance, slopes = 0.0, 0.0, 0.0, []
        for fit in fits:
            y = v - math.log(fit["unit"]) - math.log(fit["origin"]) if log else (v - fit["shift"]) / fit["unit"]
            z = (y - fit["location"]) / fit["scale"]
            s, s1, _ = one(ln_sf, base, z)
            total -= s
            slope -= s1 / fit["scale"] / (1 if log else fit["unit"])
            g = (s1 / fit["scale"], s1 * z)
            se = error(fit, *g)
            variance += se * se
            slopes.append(g)
        return total, slope, math.sqrt(variance), slopes

    def alive(t):
        v = (math.log(t) if t > 0 else -math.inf) if log else t
        h, _, se, _ = at(v) if v > -math.inf else (0.0, 0.0, 0.0, None)
        step = exp(z_level * se / h) if h > 0 else 1.0
        s = math.exp(-h)
        return point(s, s * se, math.exp(-h * step), math.exp(-h / step)), point(-math.expm1(-h), s * se, -math.expm1(-h / step), -math.expm1(-h * step))

    def place(p, q):
        """The y by which a share p has failed."""
        target = -math.log1p(-p) if p < 0.5 else -math.log(q)

        def own(h):
            found = [percentile(fit, -math.expm1(-h), math.exp(-h))["estimate"] for fit in fits]
            return min(math.log(t) if log else t for t in found)
        lo, hi = own(target / len(fits)), own(target)
        if hi - lo <= 1e-14 * max(abs(hi), 1e-300):
            return hi
        pad = 1e-9 * (hi - lo) + 1e-15 * abs(hi)
        return optimize.brentq(lambda v: math.log(at(v)[0] / target), lo - pad, hi + pad, xtol=1e-15, rtol=1e-14, maxiter=200)

    def by(p, q):
        v = place(p, q)
        _, slope, se, _ = at(v)
        return positive(math.exp(v), se / slope) if log else plain(v, se / slope)

    def rate(t):
        parts = [hazard(fit, t) for fit in fits]
        total = math.fsum(p["estimate"] for p in parts)
        se = math.sqrt(math.fsum((p["se"] if p["se"] is not None else math.nan) ** 2 for p in parts))
        return positive(total, se / total) if total > 0 else point(total, se, total, total)

    def average():
        """The mean, the integral of the survival, and its standard error."""
        if base == "logistic" and log and math.fsum(1 / fit["scale"] for fit in fits) <= 1.02:
            return None  # infinite, or as good as
        middle = place(0.5, 0.5)
        scales = [fit["scale"] * (1 if log else fit["unit"]) for fit in fits]
        wide, narrow = max(scales), min(scales)
        # e^(v - middle) and its excess over 1 (or the like without logs), each times the survival e^-h.
        rise = (lambda v, h: math.exp(v - middle - h)) if log else (lambda v, h: math.exp(-h) / wide)
        weigh = (lambda v, h: math.exp(v - middle - h) - math.exp(-h)) if log else (lambda v, h: (v - middle) / wide * math.exp(-h))

        def inside(f):
            """The integral over every y of f(y)."""
            reach_out = lambda sign: next(d for d in (wide * k for k in range(4, 100000)) if abs(f(middle + sign * d)) < 1e-20 and abs(f(middle + sign * (d + wide))) < 1e-20)
            lo, hi = middle - reach_out(-1), middle + reach_out(1)
            edges = np.linspace(lo, hi, max(9, min(400, math.ceil((hi - lo) / narrow) + 1)))
            return math.fsum((b - a) / 2 * w * f(a + (b - a) * (1 + x) / 2) for a, b in zip(edges, edges[1:]) for x, w in zip(NODES, WEIGHTS))

        def density(v):
            h, slope, _, _ = at(v)
            return weigh(v, h) * slope
        m = inside(density)
        variance = 0.0
        for k, fit in enumerate(fits):
            if fit["covariance"] is None:
                variance = math.nan
                break
            g = [inside(lambda v: rise(v, (whole := at(v))[0]) * whole[3][k][j]) for j in (0, 1)]
            variance += error(fit, *g) ** 2
        se = math.sqrt(variance)
        return positive(math.exp(middle) * (1 + m), se / (1 + m)) if log else plain(middle + wide * m, wide * se)

    return {
        "mean": average(), "median": by(0.5, 0.5), "b10": by(0.1, 0.9), "percentiles": [{"percent": p, **by(*shares(p))} for p in percents],
        "survival": [{"time": t, "survival": alive(t)[0], "failure": alive(t)[1]} for t in times], "curve": curve(lambda t: alive(t)[0], rate),
    }


family = families[0]
if FAMILIES[family][2]:
    raise ValueError("Several ways to fail need a distribution without a threshold.")
grid = axis()
out = []
for rows in samples:
    if not only_exact(rows):
        raise ValueError("Several ways to fail need each unit's failure time, or how long it has run.")
    if any(kind(row) == "failed" and row[3] is None for row in rows):
        raise ValueError("Every failed unit needs what failed.")
    listed, fits, refused = [], [], None
    for m in range(modes):
        # What failed otherwise had run that long without failing this way.
        own = [(a, None if b is not None and what != m else b, w, what) for a, b, w, what in rows]
        failed = sum(row[2] for row in own if kind(row) == "failed")
        entry = {"mode": m, "failed": failed, "fit": None}
        if failed > 0:
            points = plotted(own)
            try:
                fit, r = fitted(family, own, points)
                entry["fit"] = describe(fit, points, r)
                fits.append((m, fit))
            except Refused as why:
                entry["refused"] = str(why)
                refused = refused or str(why)
        listed.append(entry)
    whole = refused is None and bool(fits)
    out.append({
        "counts": counts(rows), "modes": listed, "refused": refused if fits or refused else "no-failures",
        "system": system([fit for _, fit in fits]) if whole else None,
        "without": [{"mode": m, **system([fit for k, fit in fits if k != m])} for m, _ in fits] if whole and len(fits) > 1 else [],
        "steps": staircase(rows),
    })
if all(entry["system"] is None for entry in out):
    refuse(out[0]["refused"])
result = {"samples": out}
"##;

/// The share still running with no distribution, and the tests between samples.
pub const SURVIVAL: &str = r##"def share(s, se):
    """A share with its plain normal limits, kept from 0 to 1."""
    return point(s, se, max(0.0, s - z_level * se), min(1.0, s + z_level * se))


def round_cuts(last):
    """Ten or so intervals of a round width."""
    raw = last / 10
    power = 10.0 ** math.floor(math.log10(raw))
    width = next((k * power for k in (1, 2, 2.5, 5, 10) if k * power >= raw * (1 - 1e-9)), 10 * power)
    return [k * width for k in range(12) if k * width <= last]


def life_table(rows, starts):
    """The actuarial estimate: units taken off while running count half in the interval they leave."""
    failed, removed = [0.0] * len(starts), [0.0] * len(starts)
    for row in rows:
        a, b, w, _ = row
        t = {"failed": lambda: a, "running": lambda: a, "left": lambda: starts[0] / 2 + b / 2, "between": lambda: a / 2 + b / 2}[kind(row)]()
        i = max(1, bisect.bisect_right(starts, t)) - 1
        (removed if b is None else failed)[i] += w
    entered, s, total, out = sum(failed) + sum(removed), 1.0, 0.0, []
    for i, start in enumerate(starts):
        end = starts[i + 1] if i + 1 < len(starts) else math.inf
        exposed = entered - removed[i] / 2
        q = failed[i] / exposed if exposed > 0 else math.nan
        p, before, before_total = 1 - q, s, total
        rate = rate_se = density = density_se = math.nan
        if exposed > 0:
            s *= p
            total += q / (exposed * p) if p > 0 else 0.0
            if end < math.inf:
                width = end - start
                rate, density, rate_se, density_se = 2 * q / (width * (1 + p)), before * q / width, 0.0, 0.0
                if q > 0:
                    rate_se = rate * math.sqrt(max(0.0, 1 - (rate * width / 2) ** 2) / (exposed * q))
                    density_se = density * math.sqrt(before_total + p / (exposed * q))
        out.append({"start": start, "end": finite(end), "entered": entered, "failed": failed[i], "removed": removed[i],
                    "chance": finite(q), "chanceSe": math.sqrt(max(0.0, q * p / exposed)) if exposed > 0 else None,
                    "survival": share(s, s * math.sqrt(total) if s > 0 else 0.0), "hazard": finite(rate), "hazardSe": finite(rate_se),
                    "density": finite(density), "densitySe": finite(density_se)})
        entered -= failed[i] + removed[i]
    return out


def compare(name, by_risk):
    """The log-rank test, or Wilcoxon's (each failure time weighted by the units then at risk)."""
    tables = [tied(rows) for rows in samples]
    g = len(tables)
    moments = sorted({t[0] for table in tables for t in table if t[1] > 0})
    if not moments:
        return None
    everyone = sum(t[1] + t[2] for table in tables for t in table)
    excess, expected, spread = [[] for _ in range(g)], [[] for _ in range(g)], [[[] for _ in range(g)] for _ in range(g)]
    observed = [0.0] * g
    at_risk, following = [sum(t[1] + t[2] for t in table) for table in tables], [0] * g
    for time in moments:
        d = [0.0] * g
        for i, table in enumerate(tables):
            while following[i] < len(table) and table[following[i]][0] < time:
                at_risk[i] -= table[following[i]][1] + table[following[i]][2]
                following[i] += 1
            if following[i] < len(table) and table[following[i]][0] == time:
                d[i] = table[following[i]][1]
        n, failed = sum(at_risk), sum(d)
        w = n / everyone if by_risk else 1.0
        for i in range(g):
            observed[i] += d[i]
            expected[i].append(at_risk[i] * failed / n)
            excess[i].append(w * (d[i] * n - at_risk[i] * failed) / n)
            if n > 1:
                for j in range(g):
                    part = n - at_risk[i] if i == j else -at_risk[j]
                    spread[i][j].append(w * w * failed * (n - failed) / (n - 1) * at_risk[i] / n * part / n)
    u = [math.fsum(x) for x in excess]
    a = [[math.fsum(x) for x in row] + [e] for row, e in zip(spread, u)]
    # Gauss and Jordan's elimination, leaving out a sample that adds no information.
    size, left, pivots = [a[i][i] for i in range(g)], list(range(g)), []
    while True:
        usable = [i for i in left if size[i] > 0 and a[i][i] > 1e-12 * size[i]]
        if not usable:
            break
        at = max(usable, key=lambda i: (a[i][i] / size[i], i))
        left.remove(at)
        pivots.append(at)
        a[at] = [x / a[at][at] for x in a[at]]
        for i in range(g):
            if i != at:
                a[i] = [x - a[i][at] * y for x, y in zip(a[i], a[at])]
    chi_square = max(0.0, math.fsum(a[i][g] * u[i] for i in pivots))
    df = len(pivots)
    if df == 0:
        return None
    return {"test": name, "chiSquare": chi_square, "df": df, "p": float(special.gammaincc(df / 2, chi_square / 2)),
            "observed": observed, "expected": [math.fsum(x) for x in expected]}


if any(t is not None and t < 0 for rows in samples for row in rows for t in row[:2]):
    raise ValueError("Times on test cannot be below 0.")
out = []
for rows in samples:
    last_seen = max(t for row in rows for t in row[:2] if t is not None)
    entry = {"counts": counts(rows)}
    if estimate == "actuarial":
        entry["table"] = life_table(rows, sorted({0.0, *cuts}) if cuts else round_cuts(last_seen) if last_seen > 0 else [0.0])
    elif only_exact(rows):
        steps = kaplan_meier(rows)
        entry["steps"] = []
        for time, at_risk, failed, s, se in steps:
            p = share(s, se)
            entry["steps"].append({"time": time, "atRisk": at_risk, "failed": failed, "survival": s, "se": se, "lower": p["lower"], "upper": p["upper"]})
        # The mean: the area under the steps to the last failure.
        entry["mean"] = None
        if steps:
            corners = [(0.0, 1.0)] + [(s[0], s[3]) for s in steps]
            areas = [(b[0] - a[0]) * a[1] for a, b in zip(corners, corners[1:])]
            past = [math.fsum(areas[i + 1:]) for i in range(len(steps))]
            r = sum(s[2] for s in steps)
            variance = math.fsum(a * a * d / (n * (n - d)) for a, (_, n, d, _, _) in zip(past, steps) if n > d)
            limited = steps[-1][3] > 0 or any(b is None and a > steps[-1][0] for a, b, *_ in rows)
            entry["mean"] = {**plain(math.fsum(areas), math.sqrt(r / (r - 1) * variance) if r > 1 else math.nan), "limited": steps[-1][0] if limited else None}
        when = lambda p: next((s[0] for s in steps if s[3] <= 1 - p + 1e-12), None)
        entry.update(q1=when(0.25), median=when(0.5), q3=when(0.75), percentiles=[{"percent": p, "time": when(p / 100)} for p in percents])
        entry["survival"] = []
        for t in times:
            past = [s for s in steps if s[0] <= t]
            beyond = t > last_seen and not (steps and steps[-1][3] <= 0)
            entry["survival"].append({"time": t, "survival": None if beyond else share(past[-1][3], past[-1][4]) if past else share(1.0, 0.0)})
        entry["running"] = sorted({a for a, b, *_ in rows if b is None})
    else:
        masses, value = turnbull(rows)
        n, left, entry["masses"] = sum(row[2] for row in rows), 1.0, []
        for i, (start, end, chance) in enumerate(masses):
            left = left - chance if i + 1 < len(masses) else 0.0
            se = math.sqrt(chance * (1 - chance) / n)
            entry["masses"].append({"start": finite(start), "end": finite(end), "chance": chance, "se": se, "lower": max(0.0, chance - z_level * se),
                                    "upper": min(1.0, chance + z_level * se), "survival": max(left, 0.0)})
        entry["logLikelihood"] = value
    out.append(entry)
tests = []
if len(samples) > 1 and all(only_exact(rows) for rows in samples):
    tests = [t for t in (compare("log-rank", False), compare("wilcoxon", True)) if t is not None]
result = {"samples": out, "tests": tests}
"##;

/// A fit in a few lines.
pub const PRINT_FIT: &str = r##"def shown(p):
    return "*" if p is None or p["estimate"] is None else f"{p['estimate']:.6g}" + (f" ({p['lower']:.6g} to {p['upper']:.6g})" if p["lower"] is not None and p["upper"] is not None else "")


for name, sample in zip(names, result["samples"]):
    c = sample["counts"]
    print(f"{name}: {c['units']:g} units, {c['units'] - c['running']:g} failed, {c['running']:g} still running")
    if sample["fit"]:
        for parameter in sample["fit"]["parameters"]:
            print(f"  {parameter['name']}: {shown(parameter)}")
        for label, key in (("1 in 10 failed by", "b10"), ("half failed by", "median"), ("mean life", "mean")):
            print(f"  {label}: {shown(sample['fit'][key])}")
    elif sample["refused"]:
        print(f"  no fit: {sample['refused']}")
    if sample["promise"]:
        print(f"  with {100 * confidence:g}% confidence, 9 in 10 last at least {sample['promise']['b10']:.6g}")
for test in result["tests"] or []:
    print(f"equal {test['test']}: chi-square {test['chiSquare']:.6g} on {test['df']}, p = {test['p']:.6g}")
"##;

/// The distributions in a few lines.
pub const PRINT_COMPARE: &str = r##"for name, sample in zip(names, result["samples"]):
    print(name)
    for i, fit in enumerate(sample["fits"]):
        if "refused" in fit:
            print(f"  {fit['family']}: no fit ({fit['refused']})")
            continue
        aic, r = ("*" if v is None else f"{v:.6g}" for v in (fit["aic"], fit["correlation"]))
        print(f"  {fit['family']}: AIC {aic}, correlation {r}, 1 in 10 failed by {fit['b10']['estimate']:.6g}" + (" (best)" if i == sample["best"] else ""))
"##;

/// The ways to fail in a few lines.
pub const PRINT_MODES: &str = r##"for name, sample in zip(names, result["samples"]):
    print(name)
    for entry in sample["modes"]:
        fit = entry["fit"]
        print(f"  {mode_names[entry['mode']]}: {entry['failed']:g} failed" + (f", half failed by {fit['median']['estimate']:.6g}" if fit else ""))
    if sample["system"]:
        print(f"  all together: 1 in 10 failed by {sample['system']['b10']['estimate']:.6g}, half by {sample['system']['median']['estimate']:.6g}")
    for entry in sample["without"]:
        print(f"  without {mode_names[entry['mode']]}: 1 in 10 failed by {entry['b10']['estimate']:.6g}, half by {entry['median']['estimate']:.6g}")
"##;

/// The share still running in a few lines.
pub const PRINT_SURVIVAL: &str = r##"for name, sample in zip(names, result["samples"]):
    print(name)
    for row in sample.get("steps", []):
        print(f"  {row['time']:g}: {row['survival']:.6g} still running ({row['lower']:.4g} to {row['upper']:.4g})")
    for row in sample.get("table", []):
        print(f"  from {row['start']:g}: {row['survival']['estimate']:.6g} still running at the start")
    for row in sample.get("masses", []):
        print(f"  {'before' if row['start'] is None else row['start']} to {'after' if row['end'] is None else row['end']}: {row['chance']:.6g} failed")
for test in result["tests"]:
    print(f"{test['test']}: chi-square {test['chiSquare']:.6g} on {test['df']}, p = {test['p']:.6g}")
"##;
