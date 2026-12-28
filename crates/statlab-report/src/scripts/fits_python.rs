//! The Python that Show code gives for distribution identification, the Johnson transformation and
//! automated capability (P11): each fit worked out from its likelihood with NumPy and SciPy, as the
//! Rust engine works it out (statlab-engine's `distribution_id.rs`, `johnson.rs` and
//! `capability_automated.rs`).

/// The mean, the standard deviation, the Anderson-Darling statistic of a normal with its p-value,
/// and the values a plot draws, as the engine's `johnson.rs` takes them.
pub(super) const BASE: &str = r#"EPS = 2.0 ** -52


def mean(v):
    """The mean corrected once, so values far from 0 keep their digits."""
    m = math.fsum(v) / len(v)
    return m + math.fsum(x - m for x in v) / len(v)


def sd(v):
    m = mean(v)
    big = max(abs(x - m) for x in v)
    if big == 0.0:
        return 0.0
    scale = 2.0 ** math.frexp(big)[1]  # squares stay within range
    return scale * math.sqrt(math.fsum(((x - m) / scale) ** 2 for x in v) / (len(v) - 1))


def number(v):
    """A number that is one, else None."""
    return float(v) if v is not None and math.isfinite(v) else None


def normal_quantile(p, q):
    """The normal score with a share p below it and q = 1 - p above."""
    return float(special.ndtri(p)) if p <= 0.5 else -float(special.ndtri(q))


def statistic(ln_f, ln_s):
    """The Anderson-Darling statistic from ln F and ln(1 - F) of the values in order."""
    n = len(ln_f)
    return -n - math.fsum((2 * i + 1) * (ln_f[i] + ln_s[n - 1 - i]) for i in range(n)) / n


def normal_statistic(y):
    """Of values in order against a normal with their own mean and standard deviation."""
    m, s = mean(y), sd(y)
    z = [(v - m) / s for v in y]
    return statistic([float(special.log_ndtr(v)) for v in z], [float(special.log_ndtr(-v)) for v in z])


def normal_p(a2, n):
    """Its p-value (D'Agostino and Stephens, 1986)."""
    a = a2 * (1.0 + 0.75 / n + 2.25 / n**2)
    if a >= 10.0:
        return 0.005, "<"
    if a >= 0.6:
        p = math.exp(1.2937 - 5.709 * a + 0.0186 * a * a)
    elif a > 0.34:
        p = math.exp(0.9177 - 4.279 * a - 1.38 * a * a)
    elif a > 0.2:
        p = 1.0 - math.exp(-8.318 + 42.796 * a - 59.938 * a * a)
    else:
        p = 1.0 - math.exp(-13.436 + 101.14 * a - 223.73 * a * a)
    return (0.005, "<") if p < 0.005 else (min(p, 1.0), None)


def p_value(pair):
    return None if pair is None else {"value": number(pair[0]), "bound": pair[1]}


def drawn(n):
    """The places a probability plot draws: all, or 25 at each end and 100 between."""
    if n <= 150:
        return list(range(n))
    score = lambda i: float(special.ndtri((i + 0.7) / (n + 0.4)))
    start, end = score(25), score(n - 26)
    kept = list(range(25))
    for k in range(100):
        place = float(special.ndtr(start + (end - start) * k / 99.0)) * (n + 0.4) - 0.7
        kept.append(min(max(math.floor(place + 0.5), 25), n - 26))
    kept += range(n - 25, n)
    return [i for k, i in enumerate(kept) if k == 0 or kept[k - 1] != i]


def shares(n):
    """The percent each value drawn stands for."""
    return [100.0 * (i + 0.7) / (n + 0.4) for i in drawn(n)]


def normal_plot(x):
    n = len(x)
    return {"xs": [x[i] for i in drawn(n)], "scores": [float(special.ndtri((i + 0.7) / (n + 0.4))) for i in drawn(n)]}


def in_order(values, most, few):
    """The values there are, checked, in order."""
    x = sorted(float(v) for v in values if v is not None)
    if len(x) > most:
        raise ValueError(f"The analysis takes at most {most} values.")
    if any(not abs(v) <= 1e200 for v in x):
        raise ValueError("A value is too large to analyze.")
    if len(x) < 5:
        raise ValueError(few)
    if x[0] == x[-1]:
        raise ValueError("The values do not vary, so there is no distribution to fit.")
    if x[-1] - x[0] < 1e-150:
        raise ValueError("The values are too close together to analyze; record them in smaller units.")
    return x


"#;

/// Johnson's curves by the quantile ratio and the search over z (the engine's `johnson.rs`).
pub(super) const JOHNSON: &str = r#"class Johnson:
    """Johnson's curve through the quantiles at -3z, -z, z and 3z (Slifker and Shapiro, 1980)."""

    def __init__(self, z, quantiles, origin, unit):
        self.origin, self.unit = origin, unit  # x = origin + unit * d
        far_low, low, high, far_high = quantiles
        m, n, p = far_high - high, low - far_low, high - low
        middle, self.ratio, self.lam = 0.5 * (low + high), m * n / (p * p), None
        if abs(self.ratio - 1.0) <= 1e-9:
            r = m / p
            if r <= 1.0 + 1e-9:
                raise ArithmeticError("no curve")
            self.curve, self.eta = "SL", 2.0 * z / math.log(r)
            self.gamma = self.eta * math.log((r - 1.0) / (p * math.sqrt(r)))
            self.epsilon = middle - 0.5 * p * (r + 1.0) / (r - 1.0)
        elif self.ratio < 1.0:
            a, b, d = p / m, p / n, (p * p - m * n) / (m * n)
            u = d + (a + b - 2.0)
            self.curve, self.eta = "SB", z / math.asinh(0.5 * math.sqrt(u))
            self.gamma = self.eta * math.asinh((b - a) * math.sqrt(u) / (2.0 * d))
            self.lam = p * math.sqrt(u * (u + 4.0)) / d
            self.epsilon = middle - 0.5 * self.lam + p * (b - a) / (2.0 * d)
        else:
            a, b, d = m / p, n / p, (m * n - p * p) / (p * p)
            w = a + b - 2.0
            self.curve, self.eta = "SU", z / math.asinh(0.5 * math.sqrt(w))
            self.gamma = self.eta * math.asinh((b - a) / (2.0 * math.sqrt(d)))
            self.lam = 2.0 * p * math.sqrt(d) / (w * math.sqrt(w + 4.0))
            self.epsilon = middle + p * (b - a) / (2.0 * w)

    def of(self, d):
        """The transformed value of d = (x - origin)/unit; None below the curve's range, True above."""
        past = d - self.epsilon
        if self.curve == "SU":
            return self.gamma + self.eta * math.asinh(past / self.lam)
        if past <= 0.0:
            return None
        if self.curve == "SL":
            return self.gamma + self.eta * math.log(past)
        return self.gamma + self.eta * math.log(past / (self.lam - past)) if past < self.lam else True

    def transform(self, x):
        return self.of((x - self.origin) / self.unit)

    def past(self, y):
        """The value whose transform is y, less the smallest value."""
        u = (y - self.gamma) / self.eta
        if self.curve == "SU":
            past = self.lam * math.sinh(u)
        else:
            past = math.exp(u) if self.curve == "SL" else self.lam / (1.0 + math.exp(-u))
        return (self.epsilon + past) * self.unit

    def back(self, y):
        return self.origin + self.past(y)

    def constants(self):
        """Gamma, eta, epsilon and lambda in the data's own units."""
        gamma = self.gamma - self.eta * math.log(self.unit) if self.curve == "SL" else self.gamma
        return gamma, self.eta, self.origin + self.epsilon * self.unit, None if self.lam is None else self.lam * self.unit


def johnson_search(x):
    """Each z from 0.25 to 1.25, and the curve whose transformed values have the smallest A^2."""
    n, origin = len(x), x[0]
    unit = 2.0 ** round(math.log2(x[-1] - x[0]))
    d = [(v - origin) / unit for v in x]

    def quantile(u, top):
        rank = n * float(special.ndtr(-u)) + 0.5
        i = math.floor(rank)
        if i < 1 or i >= n:
            return None
        at = (lambda k: d[n - k]) if top else (lambda k: d[k - 1])
        return at(i) + (rank - i) * (at(i + 1) - at(i))

    points, best = [], None
    for k in range(101):
        z = (25 + k) / 100
        q = [quantile(3.0 * z, False), quantile(z, False), quantile(z, True), quantile(3.0 * z, True)]
        points.append({"z": z, "curve": None, "ad": None, "p": None})
        if None in q or min(q[1] - q[0], q[2] - q[1], q[3] - q[2]) <= 0.0:
            continue
        try:
            curve = Johnson(z, q, origin, unit)
        except (ArithmeticError, ValueError):
            continue
        y = [curve.of(v) for v in d]
        if any(v is None or v is True or not math.isfinite(v) for v in y) or not sd(y) > 0.0:
            continue
        a2 = normal_statistic(y)
        points[-1] = {"z": z, "curve": curve.curve, "ad": a2, "p": p_value(normal_p(a2, n))}
        if best is None or a2 < best[1]:
            best = (curve, a2, y, z, [origin + v * unit for v in q])
    return points, best


"#;

/// The 14 distributions and the two transformations, fitted as the engine's `distribution_id.rs`
/// fits them (statlab-core's `life`), with their statistics and p-values.
pub(super) const FITS: &str = r#"def ln_less_exp(a):
    """ln(1 - e^-a) for a > 0."""
    a = np.maximum(a, 5e-324)
    with np.errstate(divide="ignore"):
        return np.where(a < 0.693, np.log(-np.expm1(-np.minimum(a, 1.0))), np.log1p(-np.exp(-a)))


# The standard distributions of z = (y - mu)/sigma: ln f, its slope and curvature, ln F, ln(1 - F)
# and the quantile of a share p (q = 1 - p). A Weibull is a smallest extreme value of ln x.
BASES = {
    "normal": (
        lambda z: -0.5 * z * z - 0.5 * math.log(2.0 * math.pi), lambda z: -z, lambda z: -np.ones_like(z),
        special.log_ndtr, lambda z: special.log_ndtr(-z), normal_quantile),
    "smallest": (
        lambda z: z - np.exp(z), lambda z: -np.expm1(z), lambda z: -np.exp(z),
        lambda z: ln_less_exp(np.exp(z)), lambda z: -np.exp(z),
        lambda p, q: math.log(-math.log1p(-p)) if p < 0.5 else math.log(-math.log(q))),
    "largest": (
        lambda z: -z - np.exp(-z), lambda z: np.expm1(-z), lambda z: -np.exp(-z),
        lambda z: -np.exp(-z), lambda z: ln_less_exp(np.exp(-z)),
        lambda p, q: -math.log(-math.log(p)) if p < 0.5 else -math.log(-math.log1p(-q))),
    "logistic": (
        lambda z: -np.abs(z) - 2.0 * np.log1p(np.exp(-np.abs(z))), lambda z: -np.tanh(0.5 * z),
        lambda z: -2.0 * special.expit(z) * special.expit(-z),
        lambda z: -np.logaddexp(0.0, -z), lambda z: -np.logaddexp(0.0, z), lambda p, q: math.log(p / q)),
}
# Each distribution: its base, whether it is of ln x, and whether it has a threshold.
FAMILIES = {
    "exponential": ("smallest", True, False), "exponential2": ("smallest", True, True), "weibull": ("smallest", True, False),
    "weibull3": ("smallest", True, True), "lognormal3": ("normal", True, True), "smallest-extreme": ("smallest", False, False),
    "largest-extreme": ("largest", False, False), "logistic": ("logistic", False, False), "loglogistic": ("logistic", True, False),
    "loglogistic3": ("logistic", True, True), "normal": ("normal", False, False), "lognormal": ("normal", True, False),
}


def largest_likelihood(base, y):
    """mu, sigma and ln L with the greatest sum of ln f((y - mu)/sigma) - ln sigma, by Newton's
    method on 1/sigma and mu/sigma, in which it is concave."""
    ln_f, slope, bend = BASES[base][:3]
    n, middle, unit = len(y), mean(y), sd(y)
    u = (np.asarray(y) - middle) / unit
    value = lambda a, b: n * math.log(a) + math.fsum(ln_f(a * u - b))
    a, b = 1.0, 0.0
    top = value(a, b)
    last = math.inf
    for _ in range(200):
        z = a * u - b
        g, h = slope(z), bend(z)
        ga, gb = n / a + math.fsum(g * u), -math.fsum(g)
        haa, hab, hbb = -n / a**2 + math.fsum(h * u * u), -math.fsum(h * u), math.fsum(h)
        det = haa * hbb - hab * hab
        da, db = -(hbb * ga - hab * gb) / det, -(haa * gb - hab * ga) / det
        size = abs(da) / a + abs(db)
        if size < 1e-9 and size >= 0.5 * last:
            break  # the steps are rounding
        last = size
        step = 1.0
        while step > 1e-12:
            trial = (a + step * da, b + step * db)
            if trial[0] > 0.0 and value(*trial) >= top - 1e-9 * (1.0 + abs(top)):
                break
            step *= 0.5
        a, b = trial
        top = value(a, b)
        if size == 0.0:
            break
    return middle + unit * b / a, unit / a, value(a, b) - n * math.log(unit)


def solve(matrix):
    """The inverse of a small symmetric matrix, scaled by its diagonal."""
    d = np.sqrt(np.diag(matrix))
    return np.linalg.inv(matrix / np.outer(d, d)) / np.outer(d, d)


class LocationScale:
    """One of the families above, fitted by maximum likelihood to x in order."""

    def __init__(self, family, x):
        self.base, self.logs, self.threshold = FAMILIES[family]
        self.family, self.n, self.first = family, len(x), x[0]
        self.d = np.array([v - x[0] for v in x])  # the values past the smallest
        self.s, self.held = x[0] if self.logs else 0.0, False  # x[0] - threshold
        if family.startswith("exponential"):
            if self.threshold:
                self.s, self.held = math.fsum(self.d) / self.n / (self.n - 1), True
            middle = math.fsum(self.d) / self.n
            self.mu, self.sigma, self.ln_l = math.log(middle + self.s) if self.threshold else math.log1p(middle / self.s), 1.0, None
            self.covariance = np.array([[1.0 / self.n, 0.0], [0.0, 0.0]])
            return
        if not self.threshold:
            # A logarithm less the smallest value's, which keeps the digits of values a billion off.
            self.finish(np.log1p(self.d / self.s) if self.logs else np.array(self.d))
            return
        self.scan()

    def at(self, s):
        """The best mu and sigma for a threshold s below the smallest value, ln L there, and its
        slope in the threshold."""
        r = self.d + s
        mu, sigma, top = largest_likelihood(self.base, np.log(r))
        z = (np.log(r) - mu) / sigma
        return mu, sigma, top - math.fsum(np.log(r)), math.fsum((1.0 - BASES[self.base][1](z) / sigma) * (s / r))

    def scan(self):
        """The threshold: the highest of the likelihood's own maxima. Where it only rises toward the
        smallest value, the threshold whose fit expects the smallest of n values where it was."""
        spread = float(self.d[-1])
        above = sorted(v for v in self.d if v > 0.0)
        near = above[len(above) // 2]
        peaks, before, far, falls = [], None, -math.inf, False
        for i in range(math.ceil(2.0 * math.log(spread / near * 1e13)) + 1):
            s = spread * 1e4 * math.exp(-0.5 * i)
            _, _, ln_l, slope = self.at(s)
            if i == 0:
                far, falls = ln_l, slope < 0.0
            if before is not None and before[1] > 0.0 >= slope:
                peaks.append(math.exp(optimize.brentq(lambda u: self.at(math.exp(u))[3], math.log(s), math.log(before[0]), xtol=1e-15, rtol=4.0 * EPS)))
            before = (s, slope)
        best = max(((self.at(s)[2], s) for s in peaks), default=(-math.inf, None))
        if best[0] > far:
            self.s = best[1]
            for _ in range(3):  # Newton's method in all three
                step = self.newton()
                self.s -= step
            self.finish(np.log(self.d + self.s))
            return
        if falls:
            raise ArithmeticError("runs-off")
        gap = lambda u: u - self.ln_first(math.exp(u))
        before = None
        for i in range(math.ceil(2.0 * math.log(spread / near * 1e10)) + 1):
            s = near * 1e-6 * math.exp(0.5 * i)
            g = gap(math.log(s))
            if before is not None and before[1] < 0.0 <= g:
                self.s, self.held = math.exp(optimize.brentq(gap, before[0], math.log(s), xtol=1e-15, rtol=4.0 * EPS)), True
                self.finish(np.log(self.d + self.s))
                return
            before = (math.log(s), g)
        raise ArithmeticError("no-fit")

    def ln_first(self, s):
        """ln of how far past the threshold the smallest of n values is expected."""
        mu, sigma = self.at(s)[:2]
        n = self.n
        if self.base == "smallest":
            return mu + math.lgamma(1.0 + sigma) - sigma * math.log(n)
        if self.base == "logistic":
            return mu + (math.lgamma(1.0 + sigma) + math.lgamma(n - sigma) - math.lgamma(n) if sigma < n else math.inf)
        z = np.arange(-40.0 - sigma, 40.0 + sigma, 1.0 / 64.0)
        g = math.log(n) + BASES["normal"][0](z) + (n - 1) * special.log_ndtr(-z) + sigma * z
        return mu + g.max() + math.log(math.fsum(np.exp(g - g.max())) / 64.0)

    def information(self, r, mu, sigma):
        """Of mu, ln sigma and the threshold, the slopes counted too."""
        z = (np.log(r) - mu) / sigma
        g, h = BASES[self.base][1](z), BASES[self.base][2](z)
        q = 1.0 / (sigma * r)
        cross = math.fsum(h * z + g) / sigma
        return np.array([
            [-math.fsum(h) / sigma**2, -cross, -math.fsum(h * q) / sigma],
            [-cross, -math.fsum(h * z * z + g * z), -math.fsum((h * z + g) * q)],
            [-math.fsum(h * q) / sigma, -math.fsum((h * z + g) * q), -math.fsum(1.0 / r**2 + h * q * q - g * q / r)]])

    def newton(self):
        """How far the threshold still has to move."""
        r = self.d + self.s
        mu, sigma, _, slope = self.at(self.s)
        i = self.information(r, mu, sigma)
        bend = i[2, 2] - i[2, :2] @ np.linalg.solve(i[:2, :2], i[:2, 2])
        return slope / self.s / bend

    def finish(self, y):
        self.mu, self.sigma, self.ln_l = largest_likelihood(self.base, y)
        z = (y - self.mu) / self.sigma
        g, h = BASES[self.base][1](z), BASES[self.base][2](z)
        if self.logs:
            self.ln_l -= math.fsum(y) + (0.0 if self.threshold else self.n * math.log(self.s))
        if self.threshold and not self.held:
            self.covariance = solve(self.information(self.d + self.s, self.mu, self.sigma))
        else:
            cross = math.fsum(h * z) / self.sigma
            self.covariance = solve(np.array([[-math.fsum(h) / self.sigma**2, -cross], [-cross, self.n - math.fsum(h * z * z)]]))

    def parameters(self):
        where = self.first - self.s  # the threshold
        if self.family.startswith("exponential"):
            return [["scale", math.exp(self.mu)], ["threshold", where]] if self.threshold else [["scale", self.s * math.exp(self.mu)]]
        if not self.logs:
            return [["location", self.first + self.mu], ["scale", self.sigma]]
        unit = 1.0 if self.threshold else self.s  # mu is the logarithm's place past that of this
        if self.base == "smallest":
            both = [["shape", 1.0 / self.sigma], ["scale", unit * math.exp(self.mu)]]
        else:
            both = [["location", math.log(unit) + self.mu], ["scale", self.sigma]]
        return both + ([["threshold", where]] if self.threshold else [])

    def z(self, x):
        d = np.asarray([v - self.first for v in x])
        if not self.logs:
            return (d - self.mu) / self.sigma
        with np.errstate(divide="ignore", invalid="ignore"):
            if self.threshold:
                return np.where(d + self.s > 0.0, (np.log(d + self.s) - self.mu) / self.sigma, -np.inf)
            v = np.asarray(x, dtype=float)
            y = np.where(v > 0.5 * self.s, np.log1p(np.maximum(d / self.s, -0.5)), np.log(np.maximum(v, 0.0) / self.s))
            return (y - self.mu) / self.sigma

    def ln_tails(self, x):
        z = self.z(x)
        with np.errstate(over="ignore"):
            # Nothing lies below the threshold.
            return np.where(z == -math.inf, -math.inf, BASES[self.base][3](z)), BASES[self.base][4](z)

    def percentile(self, p, q, z):
        """The value, its standard error and its interval, and how far it is past the threshold."""
        at = self.sigma * BASES[self.base][5](p, q)
        error = lambda g: math.sqrt(max(float(np.array(g) @ self.covariance @ np.array(g)), 0.0))
        if not self.logs:
            se = error([1.0, at])
            v = self.first + (self.mu + at)
            return v, se, v - z * se, v + z * se
        past = (1.0 if self.threshold else self.s) * math.exp(self.mu + at)
        if self.threshold and not self.held:
            se = error([past, past * at, 1.0])
            v = self.first + (past - self.s)
            return (v, se, v * math.exp(-z * se / v), v * math.exp(z * se / v)) if v > 0.0 else (v, se, v - z * se, v + z * se)
        se, where = error([1.0, at]), self.first - self.s if self.threshold else 0.0
        return where + past, past * se, where + past * math.exp(-z * se), where + past * math.exp(z * se)

    def beyond(self, p, q, z):
        """The same past the threshold, whose differences keep their digits a billion off."""
        v, se, low, high = self.percentile(p, q, z)
        past = math.exp(self.mu + self.sigma * BASES[self.base][5](p, q))
        if self.held:
            return past, se, past * math.exp(-z * se / past), past * math.exp(z * se / past)
        bound = lambda u: past + (v * math.expm1(u * se / v) if v > 0.0 else u * se)
        return past, se, bound(-z), bound(z)

    def height(self, p, q):
        return BASES[self.base][5](p, q)


def less_ln(u):
    """u - ln(1 + u), by its series near 0."""
    u = np.asarray(u, dtype=float)
    series = np.zeros_like(u)
    near = np.abs(u) <= 0.1
    v = np.where(near, u, 0.0)
    for k in range(24, 1, -1):
        series = (-1.0) ** k / k + v * series
    with np.errstate(divide="ignore", invalid="ignore"):
        return np.where(near, v * v * series, u - np.log1p(u))


def ln_less_digamma(k):
    """ln k - psi(k)."""
    if k < 20.0:
        return math.log(k) - float(special.digamma(k))
    r = 1.0 / (k * k)
    return 0.5 / k + r * (1 / 12 - r * (1 / 120 - r * (1 / 252 - r * (1 / 240 - r / 132))))


def trigamma_excess(k):
    """k psi'(k) - 1."""
    if k < 20.0:
        return k * float(special.polygamma(1, k)) - 1.0
    r = 1.0 / (k * k)
    return 0.5 / k + r * (1 / 6 - r * (1 / 30 - r * (1 / 42 - r * (1 / 30 - r * 5 / 66))))


def gamma_peak(k):
    """k ln k - k - ln Gamma(k)."""
    if k < 20.0:
        return k * math.log(k) - k - math.lgamma(k)
    r = 1.0 / (k * k)
    return 0.5 * math.log(k / (2.0 * math.pi)) - (1 / 12 - r * (1 / 360 - r * (1 / 1260 - r / 1680))) / k


class Gamma:
    """The gamma, with or without a threshold, by maximum likelihood. For a threshold, the best
    shape k solves ln k - psi(k) = mean(u - ln(1 + u)), u = (x - mean)/m, m the mean past it."""

    threshold_names = ("shape", "scale", "threshold")

    def __init__(self, x, threshold):
        self.n, self.first, self.threshold, self.held = len(x), x[0], threshold, False
        self.d = np.array([v - x[0] for v in x])
        self.rest = mean(self.d)
        self.u = self.d - self.rest
        if not threshold:
            self.settle(x[0])
            return
        spread = float(self.d[-1])
        above = sorted(v for v in self.d if v > 0.0)
        near = above[len(above) // 2]
        peaks, before, far, falls = [], None, -math.inf, False
        for i in range(math.ceil(2.0 * math.log(spread / near * 1e13)) + 1):
            s = spread * 1e4 * math.exp(-0.5 * i)
            slope = self.slope(s)
            if not math.isfinite(slope):
                continue
            if i == 0:
                self.settle(s)
                far, falls = self.ln_l, slope < 0.0
            if before is not None and before[1] > 0.0 >= slope:
                peaks.append(math.exp(optimize.brentq(lambda u: self.slope(math.exp(u)), math.log(s), math.log(before[0]), xtol=1e-15, rtol=4.0 * EPS)))
            before = (s, slope)
        best = -math.inf, None
        for s in peaks:
            self.settle(s)
            best = max(best, (self.ln_l, s))
        if best[0] > far:
            self.settle(best[1])
            return
        if falls:
            raise ArithmeticError("runs-off")
        self.held = True
        gap = lambda u: u - self.ln_first(math.exp(u))
        before = None
        for i in range(math.ceil(2.0 * math.log(spread / near * 1e10)) + 1):
            s = near * 1e-6 * math.exp(0.5 * i)
            g = gap(math.log(s))
            if before is not None and before[1] < 0.0 <= g:
                self.settle(math.exp(optimize.brentq(gap, before[0], math.log(s), xtol=1e-15, rtol=4.0 * EPS)))
                return
            if math.isfinite(g):
                before = (math.log(s), g)
        raise ArithmeticError("no-fit")

    def shape_at(self, m):
        a = math.fsum(less_ln(self.u / m)) / self.n
        k = (3.0 - a + math.sqrt((a - 3.0) ** 2 + 24.0 * a)) / (12.0 * a)
        for _ in range(60):
            step = (ln_less_digamma(k) - a) / trigamma_excess(k)
            k *= math.exp(min(max(step, -1.0), 1.0))
            if abs(step) < 1e-15:
                break
        return k, a

    def slope(self, s):
        """Of ln L in the threshold, by the mean past it."""
        m = self.rest + s
        t = self.u / m
        return 1.0 - (self.shape_at(m)[0] - 1.0) * math.fsum(t * t / (1.0 + t)) / self.n

    def ln_first(self, s):
        """ln of how far past the threshold the smallest of n values is expected."""
        m = self.rest + s
        k = self.shape_at(m)[0]
        y = np.arange(-60.0 - 60.0 / min(k, 1.0), math.log(k + 50.0 * math.sqrt(k) + 50.0), 1.0 / 64.0)
        with np.errstate(divide="ignore"):
            g = y + self.n * np.log(special.gammaincc(k, np.exp(y)))
        return math.log(m / k) + g.max() + math.log(math.fsum(np.exp(g - g.max())) / 64.0)

    def settle(self, s):
        self.s, n = s, self.n
        m = self.rest + s
        k, a = self.shape_at(m)
        self.k, self.theta = k, m / k
        self.ln_l = n * (gamma_peak(k) - (k - 1.0) * a - math.log(m))
        information = np.array([[k * trigamma_excess(k) * n, 0.0], [0.0, k * n]])
        if self.threshold and not self.held:
            t = self.u / m
            v, w = math.fsum(t * t / (1.0 + t)) / n, math.fsum(1.0 / (1.0 + t) ** 2) / n
            information = n * np.array([[information[0, 0] / n, 0.0, k * v], [0.0, k, k], [k * v, k, (k - 1.0) * w]])
        self.covariance = solve(information) if np.all(np.diag(information) > 0.0) else None

    def parameters(self):
        return [["shape", self.k], ["scale", self.theta]] + ([["threshold", self.first - self.s]] if self.threshold else [])

    def ln_tails(self, x):
        t = np.maximum(np.array([v - self.first for v in x]) + self.s, 0.0) / self.theta
        with np.errstate(divide="ignore"):
            return np.log(special.gammainc(self.k, t)), np.log(special.gammaincc(self.k, t))

    def quantile(self, k, p, q):
        return float(special.gammaincinv(k, p)) if p < q else float(special.gammainccinv(k, q))

    def height(self, p, q):
        return self.quantile(self.k, p, q)

    def percentile(self, p, q, z):
        h = 0.02
        v = self.quantile(self.k, p, q)
        ends = lambda i: math.log(self.quantile(self.k * math.exp(i * h), p, q) / self.quantile(self.k * math.exp(-i * h), p, q))
        slope = sum(c * ends(i) / h for i, c in ((1, 4 / 5), (2, -1 / 5), (3, 4 / 105), (4, -1 / 280)))
        past = v * self.theta
        error = lambda g: math.sqrt(max(float(np.array(g) @ self.covariance @ np.array(g)), 0.0))
        if self.threshold and not self.held:
            # The covariance is of ln k, ln m and the threshold over m.
            m = self.k * self.theta
            se, v = error([past * (slope - 1.0), past, m]), self.first + (past - self.s)
            return (v, se, v * math.exp(-z * se / v), v * math.exp(z * se / v)) if v > 0.0 else (v, se, v - z * se, v + z * se)
        se, where = error([slope - 1.0, 1.0]), self.first - self.s if self.threshold else 0.0
        return where + past, past * se, where + past * math.exp(-z * se), where + past * math.exp(z * se)


def box_cox_lambda(x):
    """The power whose transformed values, on the scale the likelihood keeps, vary least."""
    ln = [math.log(v) for v in x]
    middle = mean(ln)
    w = np.array([v - middle for v in ln])

    def parts(power):
        t = power * w
        near = np.abs(t) < 1.0
        v, series, slopes = np.where(near, t, 0.0), 0.0, 0.0
        for k in range(24, -1, -1):  # (e^t - 1)/t and its slope
            series = 1.0 / math.factorial(k + 1) + v * series
            slopes = (k + 1) / math.factorial(k + 2) + v * slopes
        far = np.where(near, 1.0, t)
        size = np.where(near, series, np.expm1(far) / far)
        slope = np.where(near, slopes, (np.exp(far) * (far - 1.0) + 1.0) / far**2)
        return w * size, w * w * slope

    def variance(power):
        v = parts(power)[0]
        return math.fsum((v - math.fsum(v) / len(x)) ** 2)

    def score(power):
        v, slope = parts(power)
        return math.fsum((v - math.fsum(v) / len(x)) * slope)

    grid = [i / 100 for i in range(-500, 501)]
    best = min(range(1001), key=lambda i: variance(grid[i]))
    if best in (0, 1000) or not (score(grid[best - 1]) < 0.0 < score(grid[best + 1])):
        return grid[best]
    return optimize.brentq(score, grid[best - 1], grid[best + 1], xtol=1e-300, rtol=4.0 * EPS)


class Normal:
    """A normal, with the n - 1 standard deviation, of x, ln x, x^lambda or Johnson's transform."""

    held = False

    def __init__(self, x, kind, power=None, curve=None):
        self.n, self.kind, self.power, self.curve = len(x), kind, power, curve
        y = [self.of(v) for v in x]
        self.m, self.s = mean(y), sd(y)
        if not self.s > 0.0 or any(not math.isfinite(v) for v in y):
            raise ArithmeticError("no-fit")
        self.sign = -1.0 if kind == "box-cox" and power < 0.0 else 1.0

    def of(self, x):
        if self.kind == "normal":
            return x
        if self.kind == "johnson":
            return self.curve.transform(x)
        return math.log(x) if self.kind == "lognormal" or self.power == 0.0 else x**self.power

    def back(self, y):
        if self.kind == "normal":
            return y
        if self.kind == "johnson":
            return self.curve.back(y)
        if self.kind == "lognormal" or self.power == 0.0:
            return math.exp(y)
        return y ** (1.0 / self.power) if y > 0.0 else None

    def parameters(self):
        both = [["location", self.m], ["scale", self.s]]
        if self.kind == "box-cox":
            return [["lambda", self.power]] + both
        if self.kind == "johnson":
            names = zip(("gamma", "eta", "epsilon", "width"), self.curve.constants())
            return [[name, v] for name, v in names if v is not None] + both
        return both

    def ln_tails(self, x):
        z = []
        for v in x:
            if self.kind in ("lognormal", "box-cox") and v <= 0.0:
                z.append(-math.inf)
                continue
            y = self.of(v)
            z.append(-math.inf if y is None else math.inf if y is True else self.sign * (y - self.m) / self.s)
        return special.log_ndtr(np.array(z)), special.log_ndtr(-np.array(z))

    def along(self, u, z):
        """The mean and u standard deviations, its standard error and its interval."""
        se, at = self.s * math.sqrt(1.0 / self.n + u * u / (2.0 * self.n)), self.m + self.s * u
        return at, se, at - z * se, at + z * se

    def percentile(self, p, q, z):
        at, se, low, high = self.along(self.sign * normal_quantile(p, q), z)
        if self.sign < 0.0:
            low, high = high, low
        v = self.back(at)
        return v, {"normal": se, "lognormal": v and v * se}.get(self.kind), self.back(low), self.back(high)

    def height(self, p, q):
        return normal_quantile(p, q)


# Points of the Anderson-Darling statistic (p, A^2): D'Agostino and Stephens (1986), and Lockhart and
# Stephens (1994) for the 3-parameter Weibull by 1/shape = 0, 0.05, ..., 0.5.
EXPONENTIAL = [(0.25, 0.736), (0.20, 0.816), (0.15, 0.916), (0.10, 1.062), (0.05, 1.321), (0.025, 1.591), (0.01, 1.959), (0.005, 2.244), (0.0025, 2.534)]
EXTREME = [(0.25, 0.474), (0.10, 0.637), (0.05, 0.757), (0.025, 0.877), (0.01, 1.038)]
LOGISTIC = [(0.25, 0.426), (0.10, 0.563), (0.05, 0.660), (0.025, 0.769), (0.01, 0.906), (0.005, 1.010)]
GAMMA = {
    0.05: [0.628, 0.900, 1.116, 1.340, 1.647, 1.885], 0.1: [0.585, 0.829, 1.022, 1.221, 1.493, 1.704],
    0.2: [0.543, 0.756, 0.923, 1.094, 1.328, 1.508], 0.3: [0.522, 0.720, 0.873, 1.029, 1.242, 1.406],
    0.5: [0.502, 0.685, 0.825, 0.967, 1.159, 1.306], 0.75: [0.491, 0.666, 0.799, 0.933, 1.114, 1.253],
    1.0: [0.486, 0.657, 0.786, 0.917, 1.092, 1.227], 2.0: [0.477, 0.643, 0.768, 0.894, 1.062, 1.190],
    3.0: [0.475, 0.639, 0.762, 0.886, 1.052, 1.178], 4.0: [0.473, 0.637, 0.759, 0.883, 1.048, 1.173],
    5.0: [0.472, 0.635, 0.758, 0.881, 1.045, 1.170], 6.0: [0.472, 0.635, 0.757, 0.880, 1.043, 1.168],
    8.0: [0.471, 0.634, 0.755, 0.878, 1.041, 1.165], 10.0: [0.471, 0.633, 0.754, 0.877, 1.040, 1.164],
    12.0: [0.471, 0.633, 0.754, 0.876, 1.038, 1.162], 15.0: [0.470, 0.632, 0.754, 0.876, 1.038, 1.162],
    20.0: [0.470, 0.632, 0.753, 0.875, 1.037, 1.161], math.inf: [0.470, 0.631, 0.752, 0.873, 1.035, 1.159],
}
WEIBULL3 = [
    [0.292, 0.395, 0.467, 0.522, 0.617, 0.711, 0.836, 0.931], [0.295, 0.399, 0.471, 0.527, 0.623, 0.719, 0.845, 0.941],
    [0.298, 0.403, 0.476, 0.534, 0.631, 0.728, 0.856, 0.954], [0.301, 0.408, 0.483, 0.541, 0.640, 0.738, 0.869, 0.969],
    [0.305, 0.414, 0.490, 0.549, 0.650, 0.751, 0.885, 0.986], [0.309, 0.421, 0.498, 0.559, 0.662, 0.765, 0.902, 1.007],
    [0.314, 0.429, 0.508, 0.570, 0.676, 0.782, 0.923, 1.030], [0.320, 0.438, 0.519, 0.583, 0.692, 0.802, 0.947, 1.057],
    [0.327, 0.448, 0.532, 0.598, 0.711, 0.824, 0.974, 1.089], [0.334, 0.459, 0.547, 0.615, 0.732, 0.850, 1.006, 1.125],
    [0.342, 0.472, 0.563, 0.636, 0.757, 0.879, 1.043, 1.167]]


def between(a, points):
    """The p-value of a between two points, or a bound beyond them."""
    if a < points[0][1]:
        return points[0][0], ">"
    for (p0, a0), (p1, a1) in zip(points, points[1:]):
        if a < a1:
            return p0 + (p1 - p0) * (a - a0) / (a1 - a0), None
    return points[-1][0], None if a == points[-1][1] else "<"


def table_p(family, a2, n, shape):
    mixed = lambda low, high, share: [a + (b - a) * share for a, b in zip(low, high)]
    if family == "exponential":
        return between(a2 * (1.0 + 0.6 / n), EXPONENTIAL)
    if family == "exponential2":
        return between(a2 * (1.0 + 5.4 / n - 11.0 / n**2), EXPONENTIAL[:7])
    if family in ("weibull", "smallest-extreme", "largest-extreme"):
        return between(a2 * (1.0 + 0.2 / math.sqrt(n)), EXTREME)
    if family in ("logistic", "loglogistic"):
        return between(a2 * (1.0 + 0.25 / n), LOGISTIC)
    if family == "gamma":
        shapes = list(GAMMA)
        above = next((i for i, k in enumerate(shapes) if shape <= k), len(shapes) - 1)
        if above == 0:
            row = GAMMA[shapes[0]]
        else:
            low, high = shapes[above - 1], shapes[above]
            row = mixed(GAMMA[low], GAMMA[high], 1.0 - low / shape if high == math.inf else (shape - low) / (high - low))
        return between(a2, list(zip((0.25, 0.10, 0.05, 0.025, 0.01, 0.005), row)))
    if family == "weibull3":
        place = min(1.0 / shape, 0.5) * 20.0
        i = min(math.floor(place), 9)
        return between(a2, list(zip((0.5, 0.25, 0.15, 0.10, 0.05, 0.025, 0.01, 0.005), mixed(WEIBULL3[i], WEIBULL3[i + 1], place - i))))
    return None


def powers(x, power):
    """ln x (a power of 0) or (x^power - 1)/power, less what the smallest value gives and in its units, so
    values close together beside their size keep the digits that differ."""
    ln = [math.log1p((v - x[0]) / x[0]) if v <= 2.0 * x[0] else math.log(v) - math.log(x[0]) for v in x]
    return ln if power == 0.0 else [math.expm1(power * v) / power for v in ln]


def fit_family(family, x, lambda_choice, criterion, cache):
    """A distribution or transformation fitted to x in order, or why it was left out."""
    if family in ("lognormal", "exponential", "weibull", "gamma", "loglogistic", "box-cox") and x[0] <= 0.0:
        return "positive"
    try:
        if family in ("normal", "lognormal"):
            fit = Normal(x, family)
        elif family == "box-cox":
            power = box_cox_lambda(x)
            fit = Normal(x, family, power=power if lambda_choice == "optimal" else round(power * 2.0) / 2.0)
        elif family == "johnson":
            best = johnson_search(x)[1]
            if best is None or normal_p(best[1], len(x))[0] <= criterion:
                return "no-curve"
            fit = Normal(x, family, curve=best[0])
        else:
            fit = Gamma(x, family == "gamma3") if family.startswith("gamma") else LocationScale(family, x)
            if isinstance(fit, Gamma) and fit.k > 1e10:
                # Its skewness is below 0.00002: the normal, to every digit a sample could tell apart.
                return "runs-off" if fit.threshold else "like-normal"
    except ArithmeticError as error:
        return "runs-off" if str(error) == "runs-off" else "no-fit"
    # A normal about the smallest value, so values a billion off keep the digits that differ.
    if family == "normal":
        fit.ad = normal_statistic([v - x[0] for v in x])
    elif family == "lognormal" or family == "box-cox" and fit.power * math.log(x[-1] / x[0]) < 350.0:
        past = powers(x, fit.power or 0.0)
        fit.ad = normal_statistic(past)
        fit.s = sd(past) if family == "lognormal" else fit.s
    else:
        fit.ad = statistic(*(v.tolist() for v in fit.ln_tails(x)))
    fit.p = normal_p(fit.ad, len(x)) if isinstance(fit, Normal) else table_p(family, fit.ad, len(x), fit.parameters()[0][1])
    fit.test = None
    if family == "exponential2" and x[0] > 0.0:
        share = math.log(mean([v - x[0] for v in x]) / mean(x))
        fit.test = [-2.0 * len(x) * share, math.exp((len(x) - 1) * share)]
    elif family.endswith("3") and not fit.held and x[0] > 0.0:
        # Whether the threshold earns its place: twice the rise in ln L, on 1 degree of freedom.
        without = family[:-1]
        plain = Gamma(x, False) if without == "gamma" else LocationScale(without, x)
        rise = max(2.0 * (fit.ln_l - plain.ln_l), 0.0)
        fit.test = [rise, math.erfc(math.sqrt(rise / 2.0))]
    return fit


"#;

/// A fit's probability plot: the values, the fit's line and its bounds.
pub(super) const PLOT: &str = r#"def probability_plot(fit, x, z):
    """The values against the distribution's own scale, with the fit's line and its bounds."""
    n = len(x)
    transformed = isinstance(fit, Normal) and fit.kind in ("box-cox", "johnson")
    past = isinstance(fit, LocationScale) and fit.threshold
    log = isinstance(fit, LocationScale) and fit.logs or isinstance(fit, Normal) and fit.kind == "lognormal"
    share = lambda i: ((i + 0.7) / (n + 0.4), (n - i - 0.3) / (n + 0.4))
    falls = transformed and fit.sign < 0.0
    values = [x[n - 1 - i] if falls else x[i] for i in drawn(n)]
    end = -float(special.ndtri(share(0)[0])) + 0.25
    lines = {"heights": [], "line": [], "lower": [], "upper": []}
    for k in range(41):
        u = end * (k - 20) / 20.0
        p, q = float(special.ndtr(u)), float(special.ndtr(-u))
        if transformed:
            at = fit.along(u, z)
        else:
            at = [None if v is None or log and v <= 0.0 else v for v in (fit.beyond if past else fit.percentile)(p, q, z)]
        lines["heights"].append(fit.height(p, q))
        for name, i in (("line", 0), ("lower", 2), ("upper", 3)):
            lines[name].append(number(at[i]))
    return {
        "axis": "past" if past else "log" if log else "transformed" if transformed else "plain",
        "xs": [fit.of(v) if transformed else v - fit.first + fit.s if past else v for v in values],
        "scores": [fit.height(*share(i)) for i in drawn(n)],
        **lines,
        "ticks": [[t, fit.height(t / 100.0, (100.0 - t) / 100.0)] for t in (0.1, 1, 5, 10, 25, 50, 75, 90, 95, 99, 99.9)],
    }


"#;

/// Distribution identification's own part: the percentiles and the result.
pub(super) const IDENTIFY: &str = r#"FITS = ["normal", "box-cox", "lognormal", "lognormal3", "exponential", "exponential2", "weibull", "weibull3", "smallest-extreme",
        "largest-extreme", "gamma", "gamma3", "logistic", "loglogistic", "loglogistic3", "johnson"]

x = in_order(values, 20000, "Identifying a distribution needs at least five values.")
z = normal_quantile(0.5 + confidence / 2.0, 0.5 - confidence / 2.0)
fits = []
for family in [f for f in FITS if f in families]:
    fit = fit_family(family, x, lambda_choice, criterion, {})
    if isinstance(fit, str):
        fits.append({"id": family, "left": fit})
        continue
    fits.append({
        "id": family, "parameters": fit.parameters(), "ad": fit.ad, "p": p_value(fit.p), "held": fit.held, "test": fit.test,
        "curve": fit.curve.curve if family == "johnson" else None,
        "percentiles": [[number(v) for v in fit.percentile(p / 100.0, (100.0 - p) / 100.0, z)] for p in percents],
        "plot": probability_plot(fit, x, z),
    })

# The shape of the data, on values near 1.
n, m = len(x), mean(x)
near = [math.ldexp(v - x[0], -round(math.log2(x[-1] - x[0]))) for v in x]
c = mean(near)
m2, m3, m4 = (math.fsum((v - c) ** k for v in near) / n for k in (2, 3, 4))
result = {
    "n": n, "missing": len(values) - n, "mean": m, "sd": sd(x),
    "median": x[n // 2] if n % 2 else (x[n // 2 - 1] + x[n // 2]) / 2.0, "min": x[0], "max": x[-1],
    "skewness": math.sqrt(n * (n - 1)) / (n - 2) * m3 / m2**1.5,
    "kurtosis": (n - 1) / ((n - 2) * (n - 3)) * ((n + 1) * (m4 / m2**2 - 3.0) + 6.0),
    "confidence": confidence, "percents": percents, "shares": shares(n), "fits": fits,
}
"#;

/// The Johnson transformation's own part: the result.
pub(super) const TRANSFORM: &str = r#"x = in_order(values, 100000, "The Johnson transformation needs at least five values.")
n = len(x)
before = normal_statistic([v - x[0] for v in x])
before_p = normal_p(before, n)
points, best = johnson_search(x)
result = {
    "n": n, "missing": len(values) - n, "criterion": criterion, "shares": shares(n),
    "before": {"mean": mean(x), "sd": sd(x), "ad": before, "p": p_value(before_p), "plot": normal_plot(x)},
    "points": points, "status": "not-needed" if before_p[0] > criterion else "none", "best": None,
}
if best is not None:
    curve, a2, y, z, quantiles = best
    p = normal_p(a2, n)
    if result["status"] == "none" and p[0] > criterion:
        result["status"] = "found"
    gamma, eta, epsilon, lam = curve.constants()
    result["best"] = {
        "z": z, "curve": curve.curve, "ratio": curve.ratio, "quantiles": quantiles, "gamma": gamma, "eta": eta,
        "epsilon": epsilon, "lambda": lam, "low": None if curve.curve == "SU" else epsilon,
        "high": x[0] + (curve.epsilon + curve.lam) * curve.unit if curve.curve == "SB" else None,
        "mean": mean(y), "sd": sd(y), "ad": a2, "p": p_value(p), "plot": normal_plot(y),
    }
    if result["status"] == "found":
        result["values"] = [None if v is None else curve.transform(float(v)) for v in values]
"#;

/// Automated capability's first part: every method fitted, in order, and the one chosen.
pub(super) const METHODS: &str = r#"# The methods in the order they are tried; the first whose p-value is above alpha is used.
ORDER = ["normal", "weibull", "lognormal", "smallest-extreme", "largest-extreme", "gamma", "logistic", "loglogistic", "exponential",
         "weibull3", "exponential2", "box-cox", "johnson"]


def density(fit, v):
    """A fit's density at v."""
    if isinstance(fit, LocationScale):
        r = (v - fit.first + fit.s if fit.threshold else v) if fit.logs else 1.0
        if r <= 0.0:
            return 0.0
        return math.exp(float(BASES[fit.base][0](fit.z([v]))[0])) / (fit.sigma * r)
    bell = lambda z: math.exp(-0.5 * z * z) / math.sqrt(2.0 * math.pi) / fit.s
    if fit.kind == "normal":
        return bell((v - fit.m) / fit.s)
    if fit.kind == "box-cox":
        slope = 0.0 if v <= 0.0 else 1.0 / v if fit.power == 0.0 else abs(fit.power) * v ** (fit.power - 1.0)
        return bell((fit.of(v) - fit.m) / fit.s) * slope if v > 0.0 else 0.0
    y, c = fit.of(v), fit.curve
    if y is None or y is True:
        return 0.0
    past = (v - c.origin) / c.unit - c.epsilon
    slope = {"SU": lambda: 1.0 / math.hypot(past, c.lam), "SL": lambda: 1.0 / past, "SB": lambda: c.lam / (past * (c.lam - past))}[c.curve]()
    return bell((y - fit.m) / fit.s) * c.eta * slope / c.unit


def normal_score(fit, v):
    """The value's place as the standard normal's that leaves as much below it."""
    if isinstance(fit, Normal):
        y = fit.of(v)
        if y is not None and y is not True:
            return fit.sign * (y - fit.m) / fit.s
    below, above = (float(t[0]) for t in fit.ln_tails([v]))
    score = normal_quantile(math.exp(below), 1.0) if below <= above else normal_quantile(1.0, math.exp(above))
    return min(max(score, -38.0), 38.0)


values = [v for group in subgroups for v in group]
x = in_order(values, 20000, "A capability analysis that chooses its method needs at least five values.")
z = normal_quantile(0.5 + confidence / 2.0, 0.5 - confidence / 2.0)
fitted = {}
for family in ORDER:
    # Box-Cox takes limits above 0 as well as values.
    limited = family == "box-cox" and x[0] > 0.0 and any(limit is not None and limit <= 0.0 for limit in (lsl, usl))
    fitted[family] = "limit" if limited else fit_family(family, x, "rounded", alpha, {})


def on_steps(counts, first):
    """The mean, standard deviation and A² against the normal of counts on whole numbers from first on."""
    k, counts = np.arange(first, first + len(counts)), np.asarray(counts, dtype=np.int64)
    n, total = int(counts.sum()), int((counts * k).sum())
    center, spread = total / n, math.sqrt((n * int((counts * k * k).sum()) - total * total) / (n * (n - 1)))
    if spread == 0.0:
        return center, spread, math.inf
    held = counts > 0
    k, counts = k[held], counts[held]
    z, below = (k - center) / spread, np.cumsum(counts) - counts
    terms = (counts * (2 * below + counts) * special.log_ndtr(z), counts * (2 * (n - below) - counts) * special.log_ndtr(-z))
    return center, spread, -n - math.fsum(np.concatenate(terms)) / n


def recorded_in_steps(x):
    """Whether a normal recorded in the data's own steps explains them: ties push A² up until every
    continuous distribution fails, so its p-value is the share of 999 seeded samples of that normal,
    rounded the same way (and the data themselves), as far from the normal as the data are."""
    step = increment_of([float(v) for v in x])
    if step is None or not math.isfinite(step):
        return None
    places = (np.asarray(x) - x[0]) / step
    whole = np.rint(places)
    if whole[-1] > 4000 or np.any(np.abs(places - whole) > 0.01):
        return None
    center, spread, far = on_steps(np.bincount(whole.astype(np.int64)), 0)
    if spread < 0.5:
        return None
    sigma = math.sqrt(spread * spread - 1.0 / 12.0)  # rounding adds a twelfth of a step squared
    first, end = min(math.floor(center - 9.0 * sigma), 0), max(math.ceil(center + 9.0 * sigma), int(whole[-1]))
    if end - first > 4000:
        return None
    edges = special.ndtr((np.arange(first, end) + 0.5 - center) / sigma)
    rng, as_far = np.random.default_rng(1), 1
    for _ in range(999):
        drawn = np.bincount(np.searchsorted(edges, rng.random(len(x))), minlength=end - first + 1)
        as_far += on_steps(drawn, first)[2] >= far * (1.0 - 1e-9)
    return {"step": step, "p": as_far / 1000, "passes": as_far / 1000 > alpha}


passing = [family for family, fit in fitted.items() if not isinstance(fit, str) and fit.p[0] > alpha]
rounded = None
if not isinstance(fitted["normal"], str) and "normal" not in passing:
    rounded = recorded_in_steps(x)
    if rounded and rounded["passes"]:
        passing.insert(0, "normal")
chosen = passing[0] if passing else "nonparametric"
plots = [{"id": family, "plot": probability_plot(fitted[family], x, z)}
         for family in ORDER if not isinstance(fitted[family], str) and family in ("normal", chosen)]
rows = {family: {"id": family, "parameters": fit.parameters(), "ad": fit.ad, "p": p_value(fit.p), "held": fit.held, "test": fit.test,
                 "curve": fit.curve.curve if family == "johnson" else None}
        for family, fit in fitted.items() if not isinstance(fit, str)}
points_shown = shares(len(x))


"#;

/// Automated capability's last part, after the capability functions of `capability_python.rs` and
/// `capability_more.rs`: each method's capability, the chart in time order and the result.
pub(super) const AUTOMATED: &str = r#"

def from_fit(name, fit):
    """The capability of a fitted distribution by the percentile method and by Z."""
    share = float(special.ndtr(-3.0))
    q = [fit.percentile(p, r, 0.0)[0] for p, r in ((share, 1.0 - share), (0.5, 0.5), (1.0 - share, share))]
    if isinstance(fit, LocationScale) and not fit.logs:  # differences that keep their digits far from 0
        steps = [0.0] + [fit.sigma * (BASES[fit.base][5](p, r) - BASES[fit.base][5](share, 1.0 - share)) for p, r in ((0.5, 0.5), (1.0 - share, share))]
    else:
        steps = [v - q[0] for v in q]
    below = None if lsl is None else math.exp(float(fit.ln_tails([lsl])[0][0]))
    above = None if usl is None else math.exp(float(fit.ln_tails([usl])[1][0]))
    side = lambda p: None if p is None or inv(p) is None else -inv(p) / 3.0
    zl, zu = side(below), side(above)
    out = {
        "n": len(x), "mean": mean(x), "sd": sd(x), "distribution": name, "parameters": dict(fit.parameters()), "percentiles": q,
        "below": below, "above": above, "zl": zl, "zu": zu, "zk": min((v for v in (zl, zu) if v is not None), default=None),
        "zbench": None if inv((below or 0.0) + (above or 0.0)) is None else -inv((below or 0.0) + (above or 0.0)),
        "ad": fit.ad, "adP": p_of(fit.p), "bins": bars(x, lsl, usl),
    }
    out.update(percentile_indices(q[0], steps))
    out["curve"] = density_curve(out["bins"], lambda v: density(fit, v), len(x))
    return out


def from_johnson(fit):
    """The capability of the transformed values; or, with a limit beyond the curve's range, from the
    values that their mean and the mean less and plus 3 standard deviations come from."""
    at = lambda limit: None if limit is None else fit.of(limit)
    inside = lambda t: t is not None and t is not True
    tl, tu = at(lsl), at(usl)
    covered = (lsl is None or inside(tl)) and (usl is None or inside(tu))
    if covered:
        both = sides(None if tl is None else fit.m - tl, None if tu is None else tu - fit.m, fit.s)
        indices = {"pp": both["spread"], "ppl": both["lower"], "ppu": both["upper"], "ppk": both["k"]}
    else:
        q = [fit.curve.past(fit.m + u * fit.s) for u in (-3.0, 0.0, 3.0)]
        indices = percentile_indices(x[0] + q[0], [0.0, q[1] - q[0], q[2] - q[0]])
    gamma, eta, epsilon, lam = fit.curve.constants()
    out = {
        "n": len(x), "curveId": fit.curve.curve, "gamma": gamma, "eta": eta, "epsilon": epsilon, "lambda": lam,
        "low": None if fit.curve.curve == "SU" else epsilon,
        "high": x[0] + (fit.curve.epsilon + fit.curve.lam) * fit.curve.unit if fit.curve.curve == "SB" else None,
        "mean": fit.m, "sd": fit.s, "ad": fit.ad, "adP": p_of(fit.p), "tl": tl if inside(tl) else None, "tu": tu if inside(tu) else None,
        "covered": covered, "below": None if lsl is None else math.exp(float(fit.ln_tails([lsl])[0][0])),
        "above": None if usl is None else math.exp(float(fit.ln_tails([usl])[1][0])), "bins": bars(x, lsl, usl),
    }
    out.update(indices)
    out["curve"] = density_curve(out["bins"], lambda v: density(fit, v), len(x))
    return out


def p_of(pair):
    return None if pair is None else {"value": pair[0], "bound": pair[1]}


def normal_capability():
    """The normal analysis: the spread within from the average moving range of single values or from
    the pooled subgroups, the overall spread, and the indices with their intervals."""
    s_within, dof_within = sigma_within_and_dof(groups, singles)
    m, s, n = mean(x), sd(x), len(x)

    def side(sigma):
        k, ppm, scores = capability(m, sigma)
        return {"spread": k["spread"], "lower": k["lower"], "upper": k["upper"], "k": k["k"],
                "below": ppm["below"] / 1e6, "above": ppm["above"] / 1e6, "bench": scores["bench"]}

    def spread(value, dof):
        """Chi-square ends for Cp and Pp."""
        if math.isnan(value) or not dof > 0:
            return None
        return [value * math.sqrt(2.0 * float(special.gammaincinv(dof / 2.0, p)) / dof) for p in (tail_share, 1.0 - tail_share)]

    def nearer(value, dof):
        """Bissell's (1990) ends for Cpk and Ppk."""
        if math.isnan(value) or not dof > 0:
            return None
        e = z * math.sqrt(1.0 / (9.0 * n) + value * value / (2.0 * dof))
        return [value - e, value + e]

    tail_share = (1.0 - confidence) / 2.0
    inside, whole = side(s_within), side(s)
    return {
        "n": n, "subgroups": len(groups), "individuals": single, "mean": m, "sigmaWithin": s_within, "sigmaOverall": s,
        "within": inside, "overall": whole,
        "intervals": {"cp": spread(inside["spread"], dof_within), "cpk": nearer(inside["k"], dof_within),
                      "pp": spread(whole["spread"], n - 1), "ppk": nearer(whole["k"], n - 1)},
    }


def with_counts(out, fit=None):
    """The values seen beyond each limit, and the bars with the method's curve."""
    out.update({"observedBelow": 0 if lsl is None else sum(v < lsl for v in x), "observedAbove": 0 if usl is None else sum(v > usl for v in x),
                "bins": bars(x, lsl, usl)})
    if fit is not None:
        out["curve"] = density_curve(out["bins"], lambda v: density(fit, v), len(x))
    return out


# The capability of every method that was fitted (`fit` is the capability functions' own).
results = {}
for family, found in fitted.items():
    if isinstance(found, str) or family == "normal":
        continue
    if family == "johnson":
        results[family] = with_counts(from_johnson(found))
    elif family == "box-cox":
        results[family] = with_counts(box_cox(), found)
    elif family in ("weibull", "lognormal", "smallest-extreme", "largest-extreme", "gamma", "exponential"):
        distribution = family
        results[family] = nonnormal()
    else:
        results[family] = with_counts(from_fit(family, found))
results["nonparametric"] = nonparametric()
bell = sides(None if lsl is None else mean(x) - lsl, None if usl is None else usl - mean(x), sd(x))
results["normal"] = {"ppk": bell["k"], "zk": bell["k"], "below": bell["below"], "above": bell["above"]}
methods = []
for family, found in fitted.items():
    if isinstance(found, str):
        methods.append({"id": family, "left": found})
    else:
        methods.append({**rows[family], "passes": family in passing, **{key: results[family].get(key) for key in ("ppk", "below", "above", "zk")}})
last = results["nonparametric"]
methods.append({"id": "nonparametric", "passes": not passing, "ppk": last["ppk"], "parameters": [], "ad": None, "p": None,
                "below": None if lsl is None else last["observedBelow"] / len(x), "above": None if usl is None else last["observedAbove"] / len(x)})

# The chart in time order: single values on an I-MR chart (as normal scores when another method is
# chosen, since the chart's limits assume normal values), subgroups on an Xbar-R or Xbar-S chart.
groups = [np.array([v for v in g if v is not None]) for g in subgroups]
single = all(g.size <= 1 for g in groups)
singles = np.array([g[0] if g.size else nan for g in groups])
within_method, unbiased, tolerance = "average-mr" if single else "pooled", True, 6.0
stability = None
if sum(g.size > 0 for g in groups) >= 2:
    largest, scores = max(g.size for g in groups), single and chosen not in ("normal", "nonparametric")
    size = np.array([g.size for g in groups])
    if single:
        chart = "i-mr"
        shown = np.array([normal_score(fitted[chosen], v) if scores and not math.isnan(v) else v for v in singles])
        ranges = np.concatenate([[nan], np.abs(np.diff(shown))])
        average = np.nanmean(ranges) if np.any(~np.isnan(ranges)) else nan
        d2, d3 = range_constants(2)
        main = {"values": shown, "center": np.full(len(groups), np.nanmean(shown)), "sd": np.full(len(groups), average / d2)}
        spread = {"values": ranges, "center": np.full(len(groups), average), "sd": np.full(len(groups), d3 * average / d2)}
    else:
        chart = "xbar-r" if largest <= 8 else "xbar-s"
        sigma = within_sigma(groups, "rbar" if largest <= 8 else "sbar")
        means = np.array([g.mean() if g.size else nan for g in groups])
        grand = float(np.nansum(size * np.nan_to_num(means)) / size.sum())
        with np.errstate(divide="ignore"):
            main = {"values": means, "center": np.full(len(groups), grand), "sd": sigma / np.sqrt(size)}
        if largest <= 8:
            each = [range_constants(k) if k >= 2 else (nan, nan) for k in size]
            spread = {"values": np.array([np.ptp(g) if g.size >= 2 else nan for g in groups]),
                      "center": sigma * np.array([d2 for d2, _ in each]), "sd": sigma * np.array([d3 for _, d3 in each])}
        else:
            each = np.array([c4(int(k)) if k >= 2 else nan for k in size])
            spread = {"values": np.array([g.std(ddof=1) if g.size >= 2 else nan for g in groups]),
                      "center": sigma * each, "sd": sigma * np.sqrt(1.0 - each**2)}
    signals = special_causes(main, [0], {1: 3, 2: 9})
    stability = {
        "chart": chart, "scores": scores, "points": int(sum(g.size > 0 for g in groups)), "beyond": signals[1], "runs": signals[2],
        "spreadBeyond": special_causes(spread, [0], {1: 3})[1], "values": main["values"], "center": main["center"],
        "upper": main["center"] + 3.0 * main["sd"], "lower": main["center"] - 3.0 * main["sd"],
    }

result = {
    "n": len(x), "missing": len(values) - len(x), "mean": mean(x), "sd": sd(x), "lsl": lsl, "usl": usl, "alpha": alpha,
    "confidence": confidence, "stability": stability, "methods": methods, "plots": plots, "shares": points_shown, "rounded": rounded, "chosen": chosen,
    "kind": chosen if chosen in ("normal", "box-cox", "johnson", "nonparametric") else "nonnormal",
    "result": with_counts(normal_capability(), fitted["normal"]) if chosen == "normal" else results[chosen],
}
"#;
