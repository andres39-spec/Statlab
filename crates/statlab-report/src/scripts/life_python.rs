//! The Python of the reliability commands that relate life or strength to a stress (P11):
//! accelerated life testing, regression with life data and probit analysis, for Show code. Each is
//! an independent route to the engine's numbers: where the engine finds a maximum of the
//! likelihood on the scale's logarithm in double-double arithmetic, this climbs on μ/σ and 1/σ in
//! NumPy, with every sum by `math.fsum`; `cargo xtask referee` holds the two together.

/// The standard distributions behind every life: ln S, ln F and ln f with their slopes, quantiles
/// from each tail's own side, estimates with their intervals and chi-square tests. The script's
/// head gives `family` and `level`.
pub(crate) const DISTRIBUTIONS: &str = r#"np.seterr(all="ignore")  # logarithms of 0 far out in the tails are minus infinity

# Each distribution: whether it is one of ln(time), and the standard distribution of the residuals.
FAMILIES = {
    "weibull": (True, "smallest"), "exponential": (True, "smallest"), "lognormal": (True, "normal"),
    "loglogistic": (True, "logistic"), "normal": (False, "normal"), "logistic": (False, "logistic"),
    "smallest-extreme": (False, "smallest"), "largest-extreme": (False, "largest"),
}
log_times, base = FAMILIES[family]
wide = float(special.ndtri(0.5 + level / 2))  # the normal quantile behind every interval


def finite(v):
    return float(v) if v is not None and math.isfinite(v) else None


def total(values):
    return math.fsum(np.asarray(values, float).ravel().tolist())


def smallest(z):
    """ln S and ln F of the smallest extreme value distribution, each with its first and second
    derivatives."""
    w = np.exp(z)
    e = np.minimum(w, 700.0)
    r = np.where(w > 0, e / np.where(w > 0, np.expm1(e), 1.0), 1.0)
    r = np.where(w > 700, 0.0, r)
    ln_f = np.where(w > 0.7, np.log1p(-np.exp(-w)), np.log(np.where(w > 0, -np.expm1(-e), 1.0)))
    ln_f = np.where(w > 0, ln_f, z)
    return (-w, -w, -w), (ln_f, r, r * np.where(w > 700, 0.0, 1 - e - r))


def mirrored(v):
    return v[0], -v[1], v[2]


def normal_hazard(z):
    """The normal's f/S and its slope, neither by a difference: f and S both vanish far in the tail."""
    h = math.sqrt(2 / math.pi) / special.erfcx(z / math.sqrt(2))
    x = np.maximum(z, 10.0)
    past = x  # h - z, by the continued fraction 1/(z + 2/(z + 3/(z + ...))) far out
    for k in range(40, 0, -1):
        past = k / (x + past)
    return h, h * np.where(z > 10, past, h - z)


def tails(z):
    """ln S(z) and ln F(z) of the standard distribution, each with its first and second derivatives."""
    if base == "smallest":
        return smallest(z)
    if base == "largest":
        below, above = smallest(-z)
        return mirrored(above), mirrored(below)
    if base == "normal":
        (h, up), (r, down) = normal_hazard(z), normal_hazard(-z)
        return (special.log_ndtr(-z), -h, -up), (special.log_ndtr(z), r, -down)
    above, below = -np.logaddexp(0.0, z), -np.logaddexp(0.0, -z)
    s, f = np.exp(above), np.exp(below)
    return (above, -f, -s * f), (below, s, -s * f)


def density(z):
    """ln f(z) of the standard distribution with its first and second derivatives."""
    if base == "smallest":
        w = np.exp(z)
        return z - w, 1 - w, -w
    if base == "largest":
        w = np.exp(-z)
        return -z - w, w - 1, -w
    if base == "normal":
        return -0.5 * z * z - 0.5 * math.log(2 * math.pi), -z, np.full_like(z, -1.0)
    s, f = special.expit(-z), special.expit(z)
    return -np.abs(z) - 2 * np.log1p(np.exp(-np.abs(z))), s - f, -2 * s * f


def quantile(p, q):
    """The standard distribution's quantile at p = 1 - q, each tail from its own side."""
    if base == "smallest":
        return math.log(-math.log1p(-p) if p < 0.5 else -math.log(q))
    if base == "largest":
        return -math.log(-math.log(p) if p < 0.5 else -math.log1p(-q))
    if base == "normal":
        return float(special.ndtri(p)) if p < 0.5 else -float(special.ndtri(q))
    return math.log(p / q)


def survival(z):
    return math.exp(float(tails(np.array([z]))[0][0][0]))


def failure(z):
    return math.exp(float(tails(np.array([z]))[1][0][0]))


def grow(v):
    return math.exp(v) if v < 709.78 else math.inf


def estimate(value, se, lower, upper):
    return {"estimate": finite(value), "se": finite(se), "lower": finite(lower), "upper": finite(upper)}


def plain(value, se):
    return estimate(value, se, value - wide * se, value + wide * se)


def ratio_of(value, se):
    """e^value with its interval, from ln."""
    return estimate(grow(value), grow(value) * se, grow(value - wide * se), grow(value + wide * se))


def chi_square(chi, df):
    chi = max(chi, 0.0)
    return {"chi": finite(chi), "df": df, "p": finite(float(special.chdtrc(df, chi))) if df else None}
"#;

/// Maximum likelihood of y = μ + σε on any censoring, by Newton's method on (μ/σ, 1/σ), where the
/// likelihood is concave, with percentiles, chances, coefficients and the likelihood-ratio checks;
/// median ranks and Turnbull's estimate for probability plots. The head also gives `start`, `end`,
/// `units` (each record's), and `given`.
pub(crate) const LIFE_FIT: &str = r#"BOLTZMANN = 1.380649e-23 / 1.602176634e-19  # electronvolts a kelvin (exact since 2019)
KELVIN = 273.15  # 0 degrees Celsius
MOST_CHECKED = 60  # the most conditions the likelihood-ratio checks give a location each
MOST_POINTS = 5000
# The scale sigma held: 1 for the exponential, else from the shape or scale given (a Weibull's shape is 1/sigma).
held = 1.0 if family == "exponential" else None if given is None else 1.0 / given if family == "weibull" else given


def records(rows):
    """The records that say something, as (start, end) with None for no end; and the refusals."""
    kept = []
    for i in rows:
        a, b = start[i], end[i]
        if log_times and b is not None and b <= 0:
            raise ValueError("This distribution takes times above 0.")
        if log_times and a is not None and a <= 0:
            a = None  # first inspected at time 0, or running at time 0: nothing learned from the start
        if a is None and b is None:
            continue
        kept.append((i, a, b))
    return kept


class Aliased(ValueError):
    """A predictor that is constant or a combination of the others, by its place."""

    def __init__(self, place):
        super().__init__("A predictor is constant or a combination of the others.")
        self.place = place


def orthogonal(columns, w):
    """X - means = Q R by Gram and Schmidt, twice, Q's columns of mean square 1 after one of 1s."""
    k, weight = len(columns), total(w)
    means, R, Q = [], np.zeros((k, k)), [np.ones(len(w))]
    for j, column in enumerate(columns):
        means.append(column[0] + total(w * (column - column[0])) / weight)
        v = column - means[j]
        size = float(np.max(np.abs(v)))
        if size <= 1e-14 * abs(means[j]):
            raise Aliased(j)
        length = lambda v: size * math.sqrt(total(w * (v / size) ** 2) / weight)
        before = length(v)
        for _ in range(2):
            for i in range(j):
                along = total(w * v * Q[i + 1]) / weight
                R[i, j] += along
                v = v - along * Q[i + 1]
        R[j, j] = length(v)
        if R[j, j] <= 1e-9 * before:
            raise Aliased(j)
        Q.append(v / R[j, j])
    return means, R, np.array(Q).T


class Fit:
    """y = mu + sigma e by maximum likelihood, y = ln(time) or the time, with any censoring.

    With phi = 1/sigma and mu/sigma = q'g, each residual z = phi y - q'g is linear in (g, phi), and
    the log-likelihood is concave in them, so Newton's method (halved when a step goes too far)
    finds its one maximum. y is taken from its mean in units of its spread, and the columns of X are
    made orthogonal first, so that no digits are lost.
    """

    def __init__(self, rows, X, held=held):
        kept = records(rows)
        if not any(b is not None for _, _, b in kept):
            raise ValueError("No unit failed.")
        place = [i for i, _, _ in kept]
        self.w = np.array([units[i] for i in place], float)
        n = len(kept)
        exact = np.array([a is not None and a == b for _, a, b in kept])
        right = np.array([b is None for _, _, b in kept])
        left = np.array([a is None for _, a, _ in kept])
        self.exact, self.right, self.left, self.between = exact, right, left, ~(exact | right | left)
        # A power of two brings the times near 1, exactly.
        largest = max(abs(v) for _, a, b in kept for v in (a, b) if v is not None)
        unit = 2.0 ** math.frexp(largest)[1] if largest > 0 else 1.0

        def scaled(v):
            v = v / unit
            return math.log(v) if log_times else v

        A = np.array([scaled(b if a is None else a) for _, a, b in kept])
        B = np.array([scaled(a if b is None else b) for _, a, b in kept])
        weight = total(self.w)
        middle = 0.5 * (A + B)
        self.center = total(self.w * middle) / weight
        spread = math.sqrt(total(self.w * (middle - self.center) ** 2) / weight)
        self.unit = spread if spread > 1e-14 * abs(self.center) else 1.0
        self.A, self.B = (A - self.center) / self.unit, (B - self.center) / self.unit
        self.log_unit = math.log(unit)
        self.time_unit = unit
        self.k = len(X)
        self.means, self.R, self.Q = orthogonal([np.array([c[i] for i in place], float) for c in X], self.w)
        self.phi = None if held is None else self.unit * (1.0 if log_times else unit) / held
        self.free = self.phi is None
        if self.free and self.k == 0:
            self.check(A, B)
        self.maximize()
        failures = total(self.w[exact])
        ln_t = failures * self.log_unit + (total(self.w[exact] * A[exact]) if log_times else 0.0)
        self.log_likelihood = self.value + failures * ((0.0 if self.free else math.log(self.phi)) - math.log(self.unit)) - ln_t

    def check(self, A, B):
        """One moment that explains every record leaves no spread to estimate; failures found no
        later than the units still running leave no life distribution."""
        lows = np.where(self.left, -np.inf, A)
        highs = np.where(self.right, np.inf, B)
        if not self.right.any() and not (self.exact | self.between).any():
            raise ValueError("Every unit had failed by its first inspection.")
        if lows.max() <= highs.min():
            raise ValueError("Every record agrees with one single failure time.")
        if not (self.exact | self.between).any():
            mean = lambda kind: total(self.w[kind] * A[kind]) / total(self.w[kind])
            if mean(self.left) <= mean(self.right):
                raise ValueError("The units found failed were no older than the units still running.")

    def parts(self, theta):
        phi = theta[-1] if self.free else self.phi
        at = self.Q @ theta[: self.k + 1]
        return phi, phi * self.A - at, phi * self.B - at

    def log_l(self, theta):
        """The log-likelihood but for constants: exact times' ln f and ln phi, chances for the rest."""
        phi, a, b = self.parts(theta)
        if phi <= 0 and (self.exact.any() or self.between.any()):
            return -math.inf
        out = np.empty_like(a)
        e, r, l, m = self.exact, self.right, self.left, self.between
        with np.errstate(all="ignore"):
            out[e] = density(a[e])[0] + (math.log(phi) if self.free else 0.0)
            out[r] = tails(a[r])[0][0]
            out[l] = tails(b[l])[1][0]
            out[m] = self.interval(a[m], b[m])[0]
            value = total(self.w * out)
        return value if math.isfinite(value) else -math.inf

    @staticmethod
    def interval(a, b):
        """ln[S(a) - S(b)] from the smaller tail, and the slopes f(a)/P and f(b)/P."""
        (sa, _, _), (fa, _, _) = tails(a)
        (sb, _, _), (fb, _, _) = tails(b)
        upper = sa < fb
        with np.errstate(all="ignore"):
            value = np.where(upper, sa + np.log(-np.expm1(sb - sa)), fb + np.log(-np.expm1(fa - fb)))
            da, db = density(a), density(b)
            return value, np.exp(da[0] - value), np.exp(db[0] - value), da[1], db[1]

    def slopes(self, theta):
        """The gradient and the information (minus the Hessian)."""
        phi, a, b = self.parts(theta)
        k = self.k + 1
        p = k + (1 if self.free else 0)
        e, r, l, m = self.exact, self.right, self.left, self.between
        d1a, d2a, d1b, d2b, cross = (np.zeros_like(a) for _ in range(5))
        with np.errstate(all="ignore"):
            _, d1a[e], d2a[e] = density(a[e])
            _, d1a[r], d2a[r] = tails(a[r])[0]
            _, d1b[l], d2b[l] = tails(b[l])[1]
            _, ha, hb, ga, gb = self.interval(a[m], b[m])
            d1a[m], d1b[m] = -ha, hb
            d2a[m], d2b[m] = -ha * ga - ha * ha, hb * gb - hb * hb
            cross[m] = ha * hb
        # dz/dtheta = (-q, y) at each end.
        ZA = np.hstack([-self.Q, self.A[:, None]])[:, :p]
        ZB = np.hstack([-self.Q, self.B[:, None]])[:, :p]
        g = np.array([total(self.w * (d1a * ZA[:, i] + d1b * ZB[:, i])) for i in range(p)])
        H = np.empty((p, p))
        for i in range(p):
            for j in range(i + 1):
                H[i, j] = H[j, i] = -total(self.w * (d2a * ZA[:, i] * ZA[:, j] + d2b * ZB[:, i] * ZB[:, j]
                                                     + cross * (ZA[:, i] * ZB[:, j] + ZB[:, i] * ZA[:, j])))
        if self.free:
            failures = total(self.w[e])
            g[-1] += failures / phi
            H[-1, -1] += failures / phi**2
        return g, H

    def maximize(self):
        middle = 0.5 * (self.A + self.B)
        weight = total(self.w)
        g = np.array([total(self.w * middle * self.Q[:, j]) / weight for j in range(self.k + 1)])
        left_over = math.sqrt(total(self.w * (middle - self.Q @ g) ** 2) / weight)
        phi = self.phi if not self.free else 1.0 / max(left_over, 1e-3)
        theta = np.append(g * phi, phi) if self.free else g * phi
        value = self.log_l(theta)
        last = math.inf
        for _ in range(300):
            gradient, H = self.slopes(theta)
            try:
                scale = 1.0 / np.sqrt(np.diag(H))
                step = scale * np.linalg.solve(H * np.outer(scale, scale), gradient * scale)
            except np.linalg.LinAlgError:
                break
            if not np.all(np.isfinite(step)):
                break
            t = 1.0
            for _ in range(60):
                following = theta + t * step
                trial = self.log_l(following)
                if trial >= value - 1e-13 * max(abs(value), 1.0):
                    break
                t *= 0.5
            else:
                break
            theta, value = following, trial
            size = float(np.max(np.abs(t * step)) / (1.0 + np.max(np.abs(theta))))
            if t == 1.0 and (size <= 1e-15 or size <= 1e-9 and size > 0.3 * last):
                phi = theta[-1] if self.free else self.phi
                if phi <= 1e-9 or phi > 1e11 or np.max(np.abs(theta)) > 1e13:
                    break
                self.theta, self.value = theta, value
                scale = 1.0 / np.sqrt(np.diag(H))
                self.V = np.linalg.inv(H * np.outer(scale, scale)) * np.outer(scale, scale)
                if not np.all(np.diag(self.V) > 0):
                    break
                self.phi = phi
                self.g = theta[: self.k + 1]
                return
            last = size
        raise ValueError("The likelihood has no maximum: the predictors explain the records perfectly.")

    def error(self, gradient):
        """The standard error of a function of (g, phi) with this gradient."""
        d = np.asarray(gradient, float)[: len(self.V)]
        return math.sqrt(max(float(d @ self.V @ d), 0.0))

    def standardized_row(self, x):
        q = [1.0]
        for j in range(self.k):
            q.append((x[j] - self.means[j] - sum(self.R[i, j] * q[i + 1] for i in range(j))) / self.R[j, j])
        return np.array(q)

    def linear(self, c, z=0.0):
        """(c'g + z)/phi and its standard error, in units of y's spread."""
        value = (float(c @ self.g) + z) / self.phi
        return value, self.error(np.append(c / self.phi, -value / self.phi))

    def sigma(self):
        return self.unit / self.phi * (1.0 if log_times else self.time_unit)

    def time(self, x, z=0.0):
        """The time whose residual is z at this row: exp or the value itself, with its interval."""
        value, se = self.linear(self.standardized_row(x), z)
        y, se = self.center + self.unit * value, self.unit * se
        if log_times:
            t = self.time_unit * grow(y)
            return estimate(t, t * se, self.time_unit * grow(y - wide * se), self.time_unit * grow(y + wide * se))
        return plain(y * self.time_unit, se * self.time_unit)

    def location(self, x):
        value, se = self.linear(self.standardized_row(x))
        y, se = self.center + self.unit * value, self.unit * se
        return plain(y + self.log_unit, se) if log_times else plain(y * self.time_unit, se * self.time_unit)

    def spread(self):
        """The shape 1/sigma of a Weibull, the scale sigma of the others, its interval on ln."""
        se = self.error(np.append(np.zeros(self.k + 1), 1.0 / self.phi)) if self.free else 0.0
        v = 1.0 / self.sigma() if family == "weibull" else self.sigma()
        return estimate(v, v * se, v * math.exp(-wide * se), v * math.exp(wide * se))

    def parameters(self, x):
        out = []
        if family == "weibull":
            out.append({"name": "shape", **self.spread(), "fixed": not self.free})
        if base == "smallest" and log_times:
            return out + [{"name": "scale", **self.time(x), "fixed": False}]
        return [{"name": "location", **self.location(x), "fixed": False}, {"name": "scale", **self.spread(), "fixed": not self.free}]

    def residual(self, t, x):
        """z = (y - mu)/sigma of a time, and dz/d(g, phi)."""
        y = (math.log(t / self.time_unit) if log_times else t / self.time_unit) - self.center
        y /= self.unit
        q = self.standardized_row(x)
        return self.phi * y - float(q @ self.g), np.append(-q, y)

    def chances(self, t, x):
        z, gradient = self.residual(t, x)
        se = self.error(gradient)
        f = math.exp(float(density(np.array([z]))[0][0]))
        return {
            "survival": estimate(survival(z), f * se, survival(z + wide * se), survival(z - wide * se)),
            "failure": estimate(failure(z), f * se, failure(z - wide * se), failure(z + wide * se)),
        }

    def rows_of_coefficients(self):
        """Each coefficient as a combination c'g/phi: the constant at x = 0, then R^-1's rows."""
        k = self.k
        back = np.linalg.inv(self.R) if k else np.zeros((0, 0))
        return [self.standardized_row([0.0] * k)] + [np.append(0.0, back[j]) for j in range(k)]

    def coefficients(self):
        out = []
        for j, c in enumerate(self.rows_of_coefficients()):
            if j == 0:
                point = self.location([0.0] * self.k)
            else:
                value, se = self.linear(c)
                by = self.unit * (1.0 if log_times else self.time_unit)
                point = plain(value * by, se * by)
            z = point["estimate"] / point["se"] if point["se"] else math.nan
            out.append({**point, "z": finite(z), "p": finite(2 * float(special.ndtr(-abs(z))))})
        return out

    def difference(self, c):
        """c'g/phi of ln(time) with its standard error: a difference of two locations."""
        value, se = self.linear(c)
        return self.unit * value, self.unit * se


def counts(rows):
    weigh = lambda test: total([units[i] for i in rows if test(start[i], end[i])])
    whole = total([units[i] for i in rows])
    right = weigh(lambda a, b: b is None)
    left = weigh(lambda a, b: b is not None and (a is None or log_times and a <= 0))
    exact = weigh(lambda a, b: a is not None and a == b and not (log_times and a <= 0))
    return {"units": whole, "failures": whole - right, "exact": exact, "right": right, "left": left, "interval": whole - right - left - exact}


def positions(lows, highs, w):
    """The points of a probability plot. With exact and still-running units, each failure at its
    median rank (i - 0.3)/(n + 0.4), i Johnson's adjusted rank; else Turnbull's estimate."""
    simple = all(b is None or a is not None and a == b for a, b in zip(lows, highs))
    failures = total([wi for wi, b in zip(w, highs) if b is not None])
    if not simple or failures > max(MOST_POINTS, len(w)):
        found = turnbull(lows, highs, w)
    else:
        found, rank, before, n = [], 0.0, 0.0, total(w)
        for t in sorted(set(lows)):
            failed = total([wi for wi, a, b in zip(w, lows, highs) if a == t and b is not None])
            for i in range(int(failed)):
                left = n - (before + i)
                rank = (left * rank + n + 1) / (left + 1)
                found.append((t, (rank - 0.3) / (n + 0.4)))
            before += total([wi for wi, a in zip(w, lows) if a == t])
    # Where the likelihood is as high with no unit at a time, its chance can end as a trace or as 0.
    found = [(t, p) for t, p in found if math.isfinite(t) and 0 < p < 1]
    found = [(t, p) for (_, last), (t, p) in zip([(0, 0.0)] + found, found) if p > last + 1e-9]
    return {"times": [float(t) for t, _ in found], "p": [float(p) for _, p in found]}


def turnbull(lows, highs, w):
    """Turnbull's (1976) estimate: the chances of the innermost intervals that maximize the
    likelihood of any censoring, by his self-consistent steps and Newton's method."""
    spans = []
    for a, b in zip(lows, highs):
        if a is not None and a == b:
            spans.append(((a, 0), (b, 1)))
        else:
            spans.append(((-math.inf, 0) if a is None else (a, 2), (math.inf if b is None else b, 1)))
    ends = sorted([(s, True) for s, _ in spans] + [(e, False) for _, e in spans], key=lambda v: (v[0], v[1]))
    inner = [(x[0], y[0]) for x, y in zip(ends, ends[1:]) if x[1] and not y[1]]
    firsts, lasts = [s for s, _ in inner], [e for _, e in inner]
    runs = {}
    for (s, e), wi in zip(spans, w):
        key = (bisect.bisect_left(firsts, s), bisect.bisect_right(lasts, e))
        runs[key] = runs.get(key, 0.0) + wi
    at = sorted(runs)
    C = np.array([[1.0 if a <= j < b else 0.0 for j in range(len(inner))] for a, b in at])
    W = np.array([runs[key] for key in at])
    n, m = W.sum(), len(inner)
    p = np.full(m, 1.0 / m)
    slopes = lambda p: C.T @ (W / (C @ p))
    value = lambda p: float(W @ np.log(C @ p))
    for turn in range(400):
        d = slopes(p)
        if np.all(np.where(p > 0, np.abs(d / n - 1) < 1e-12, d <= n * (1 + 1e-9))):
            break
        for _ in range(50 if turn == 0 else 5):
            p = p * slopes(p) / n
        d = slopes(p)
        p = np.where((p < 1e-3 / m) & (d < n * (1 - 1e-6)), 0.0, np.where((p == 0) & (d > n * (1 + 1e-9)), 1e-3 / m, p))
        p = p / p.sum()
        free = np.flatnonzero(p > 0)
        for _ in range(30):
            Cf = C[:, free]
            d = slopes(p)[free]
            H = Cf.T @ (Cf * (W / (C @ p) ** 2)[:, None])
            H = H + np.eye(len(free)) * 1e-12 * H.diagonal().max()
            x, y = np.linalg.solve(H, d - n), np.linalg.solve(H, np.ones(len(free)))
            step = x - x.sum() / y.sum() * y
            t = min([1.0] + [-p[j] / s for j, s in zip(free, step) if s < 0])
            following = p.copy()
            following[free] = np.maximum(p[free] + t * step, 0.0)
            following /= following.sum()
            small = np.max(np.abs(following - p)) < 1e-15
            if not value(following) >= value(p) - 1e-13 * abs(value(p)):
                break
            p = following
            if t < 1 or small:
                break
    found, total_p = [], 0.0
    for (_, (e, _)), v in zip(inner, p):
        if v > 0:
            total_p += float(v)
            if math.isfinite(e) and total_p < 1 - 1e-12:
                found.append((e, total_p))
    return found


def residual_points(fit, rows, row_of):
    """Each record's residual z = (y - mu)/sigma, keeping its censoring, and -ln S(z), which follow
    the exponential distribution of mean 1 when the model holds."""
    lows, highs, w = [], [], []
    for i, a, b in records(rows):
        x = row_of(i)
        z = [None if v is None else fit.residual(v, x)[0] for v in (a, b)]
        if a is not None and a == b:
            z[1] = z[0]
        lows.append(z[0])
        highs.append(z[1])
        w.append(units[i])
    points = positions(lows, highs, w)
    cox_snell = [-float(tails(np.array([z]))[0][0][0]) for z in points["times"]]
    return {"standardized": points["times"], "coxSnell": cox_snell, "p": points["p"]}


def log_likelihood_apart(rows, cell, cells):
    """ln L with a location for each condition and one scale."""
    dummies = [{i: 1.0 if cell[i] == c else 0.0 for i in rows} for c in cells[1:]]
    return Fit(rows, dummies).log_likelihood


def relation_check(rows, X, cell, count):
    """Whether the locations follow the predictors: a location for each condition with a failure
    against the model, when those conditions have five failures or more on average."""
    failed = [total([units[i] for i in rows if cell[i] == c and end[i] is not None]) for c in range(count)]
    kept = [c for c in range(count) if failed[c] > 0]
    if len(kept) < 2 or len(kept) > MOST_CHECKED or total(failed) < 5 * len(kept):
        return None
    some = [i for i in rows if cell[i] in kept]
    place = [i for i, _, _ in records(some)]
    w = np.array([units[i] for i in place], float)
    columns = list(X)
    try:
        # A predictor that no longer varies over these conditions is left out.
        while True:
            try:
                orthogonal([np.array([c[i] for i in place], float) for c in columns], w)
                break
            except Aliased as refused:
                columns.pop(refused.place)
        df = len(kept) - len(columns) - 1
        if df <= 0:
            return None
        model = Fit(some, columns).log_likelihood
        apart = log_likelihood_apart(some, cell, kept)
    except ValueError:
        return None
    return {**chi_square(2 * (apart - model), df), "conditions": kept}


def shape_check(own, rows, cell):
    """Whether the conditions share one scale: a scale for each against one, on the conditions that
    can be fitted alone, when they have five failures or more on (harmonic) average."""
    kept = [c for c, f in enumerate(own) if f is not None]
    if held is not None or len(own) > MOST_CHECKED or len(kept) < 2:
        return None
    failed = [total([units[i] for i in rows if cell[i] == c and end[i] is not None]) for c in kept]
    if 5 * total([1 / n for n in failed]) > len(kept) * (1 + 1e-9):
        return None
    some = [i for i in rows if cell[i] in kept]
    try:
        common = log_likelihood_apart(some, cell, kept)
    except ValueError:
        return None
    return {**chi_square(2 * (total([own[c].log_likelihood for c in kept]) - common), len(kept) - 1), "conditions": kept}


def alone(rows):
    """The fit of one condition alone, or why there is none."""
    try:
        return Fit(rows, []), None
    except ValueError as refused:
        return None, str(refused)
"#;

/// Accelerated life testing, after `DISTRIBUTIONS` and `LIFE_FIT`.
pub(crate) const ACCELERATED_LIFE: &str = r#"rows = [i for i in range(len(start)) if units[i] > 0]
two = len(stresses) == 2
if any(s["relation"] in ("arrhenius", "inverse") and v <= -KELVIN for s in stresses for v in s["values"] + s["design"]):
    raise ValueError("A temperature lies below absolute zero.")
if not any(end[i] is not None for i in rows):
    raise ValueError("No unit failed.")


def relate(relation, v):
    """A stress as it enters the model."""
    if relation == "arrhenius":
        return 1.0 / (BOLTZMANN * (v + KELVIN))
    if relation == "inverse":
        return 1.0 / (v + KELVIN)
    return math.log(v) if relation == "power" else v


def back(relation, x):
    """A stress from its place in the model."""
    if relation == "arrhenius":
        return 1.0 / (BOLTZMANN * x) - KELVIN
    if relation == "inverse":
        return 1.0 / x - KELVIN
    return math.exp(x) if relation == "power" else x


def row(stress):
    x = [relate(s["relation"], v) for s, v in zip(stresses, stress)]
    return x + [x[0] * x[1]] if two and interaction else x


# The tested conditions, from the lowest stress up, and the condition of each record.
stress_of = [tuple(s["values"][i] + 0.0 for s in stresses) for i in range(len(start))]
conditions = sorted({stress_of[i] for i in rows})
if len(conditions) < 2:
    raise ValueError("The units were all tested at the same stress.")
cell = [conditions.index(s) if s in conditions else -1 for s in stress_of]
at_condition = [row(c) for c in conditions]
width = len(at_condition[0])
X = [[at_condition[c][j] if c >= 0 else math.nan for c in cell] for j in range(width)]

fit = Fit(rows, X)
try:
    none = Fit(rows, []).log_likelihood
except ValueError:
    none = None
members = [[i for i in rows if cell[i] == c] for c in range(len(conditions))]
own = [alone(some) for some in members]
shapes = shape_check([f for f, _ in own], rows, cell)
relation = relation_check(rows, X, cell, len(conditions))
chances = [(p / 100, (100 - p) / 100) for p in percents]


def at(stress):
    """What the model says at a condition."""
    x = row(stress)
    return {
        "stress": list(stress), "location": fit.location(x)["estimate"], "parameters": fit.parameters(x),
        "percentiles": [fit.time(x, quantile(p, q)) for p, q in chances],
        "survival": [fit.chances(t, x) for t in times],
    }


tested = []
for c, some in enumerate(members):
    alone_fit, refused = own[c]
    kept = [(start[i], end[i]) for i in some]
    lows = [None if a is None or b is not None and log_times and a <= 0 else a for a, b in kept]
    tested.append({
        **at(conditions[c]), "counts": counts(some),
        "longest": max(v for a, (_, b) in zip(lows, kept) for v in (a, b) if v is not None),
        "own": [] if alone_fit is None else alone_fit.parameters([]),
        "ownLocation": None if alone_fit is None else alone_fit.location([])["estimate"],
        "ownSigma": None if alone_fit is None else alone_fit.sigma(),
        "ownRefused": refused,
        "points": positions(lows, [b for _, b in kept], [units[i] for i in some]),
    })
design = [at(tuple(s["design"][d] for s in stresses)) for d in range(len(stresses[0]["design"]))]

# How many times longer life lasts at a condition of use than at each tested one: e^(difference of locations).
factors = []
if log_times:
    for d, use in enumerate(design):
        for c, x in enumerate(at_condition):
            apart = fit.standardized_row(row(use["stress"])) - fit.standardized_row(x)
            factors.append({"design": d, "tested": c, **ratio_of(*fit.difference(apart))})

# Each stress's relation plot: the percentiles from the lowest to the highest stress, the other stress held.
plots = []
for k, s in enumerate(stresses):
    other = None
    if two:
        use = stresses[1 - k]["design"]
        other = use[0] if use else conditions[len(conditions) // 2][1 - k]
    span = [c[k] for c in conditions] + list(s["design"])
    low, high = min(span), max(span)
    a, b = relate(s["relation"], low), relate(s["relation"], high)
    grid = [low] + [back(s["relation"], a + (b - a) * i / 40) for i in range(1, 40)] + [high]
    lines = []
    for percent, (p, q) in zip(percents, chances):
        points = [fit.time(row((v,) if other is None else (v, other) if k == 0 else (other, v)), quantile(p, q)) for v in grid]
        lines.append({"percent": percent, **{key: [point[key] for point in points] for key in ("estimate", "lower", "upper")}})
    plots.append({"stress": k, "other": other, "x": grid, "lines": lines})

free = width + 1 + (1 if held is None else 0)
result = {
    "counts": counts(rows), "logLikelihood": finite(fit.log_likelihood), "aic": finite(2 * free - 2 * fit.log_likelihood),
    "coefficients": fit.coefficients(),
    "spread": None if family == "exponential" else {"name": "shape" if family == "weibull" else "scale", **fit.spread(), "fixed": held is not None},
    "sigma": fit.sigma(),
    "stressTest": None if none is None else chi_square(2 * (fit.log_likelihood - none), width),
    "shapes": shapes, "relation": relation, "tested": tested, "design": design, "factors": factors, "plots": plots,
    "residuals": residual_points(fit, rows, lambda i: at_condition[cell[i]]),
}
"#;

/// Regression with life data, after `DISTRIBUTIONS` and `LIFE_FIT`.
pub(crate) const LIFE_REGRESSION: &str = r#"MOST_EQUATIONS = 64
c = len(continuous)
used = [i for i in range(len(start)) if units[i] > 0]
if not any(end[i] is not None for i in used):
    raise ValueError("No unit failed.")


def columns_of(model, values, codes):
    """Each term's columns: a categorical predictor's levels past its first as (1, 0) indicators,
    times the term's continuous values. values and codes hold a row's predictors in lists."""
    out = []
    for t in model:
        conts, cats = [f for f in terms[t] if f < c], [f - c for f in terms[t] if f >= c]
        for levels in itertools.product(*[range(1, len(categorical[g]["levels"])) for g in cats]):
            column = [
                math.prod(values[f][i] for f in conts) if all(codes[g][i] == lv for g, lv in zip(cats, levels)) else 0.0
                for i in range(len((values + codes)[0]))
            ]
            out.append((t, list(levels), conts, cats, column))
    return out


values = [v["values"] for v in continuous]
codes = [v["codes"] for v in categorical]


def model_fit(model):
    """The fit of these terms, their columns, and the columns kept (none a combination of others)."""
    columns = columns_of(model, values, codes)
    kept = list(range(len(columns)))
    w = np.array([units[i] for i in used], float)
    while True:
        try:
            orthogonal([np.array([columns[j][4][i] for i in used], float) for j in kept], w)
            break
        except Aliased as refused:
            kept.pop(refused.place)
    if model and not kept:
        raise ValueError("None of the terms can be estimated from these data.")
    return Fit(used, [columns[j][4] for j in kept]), columns, kept


model = list(range(len(terms)))
fit, columns, kept = model_fit(model)
X = [columns[j][4] for j in kept]
try:
    none = Fit(used, []).log_likelihood
except ValueError:
    none = None
combinations = fit.rows_of_coefficients()  # each kept coefficient as a combination of the fit's parameters
points = fit.coefficients()
coefficients = [{"term": None, "levels": [], "aliased": False, **points[0]}]
for j, (t, levels, _, _, _) in enumerate(columns):
    entry = {"term": t, "levels": levels, "aliased": j not in kept}
    coefficients.append({**entry, **(points[1 + kept.index(j)] if j in kept else {})})


def wald(own):
    """b'V^-1 b over these kept coefficients, each in units of its standard error."""
    gradients = []
    b = []
    for a in own:
        value, se = fit.linear(combinations[1 + a])
        gradient = np.append(combinations[1 + a] / fit.phi, -value / fit.phi)[: len(fit.V)]
        gradients.append(gradient / se)
        b.append(value / se)
    G = np.array(gradients)
    b = np.array(b)
    return float(b @ np.linalg.solve(G @ fit.V @ G.T, b))


term_tests = []
for t in model:
    own = [a for a, j in enumerate(kept) if columns[j][0] == t]
    if not own:
        term_tests.append({"df": 0, "wald": {"chi": None, "df": 0, "p": None}, "lr": None})
        continue
    rest = [u for u in model if u != t]
    try:
        without = model_fit(rest)[0].log_likelihood if rest else none
    except ValueError:
        without = None
    term_tests.append({
        "df": len(own), "wald": chi_square(wald(own), len(own)),
        "lr": None if without is None else chi_square(2 * (fit.log_likelihood - without), len(own)),
    })

# How many times longer life lasts: e^coefficient, for the predictors in one term of their own.
ratios = []
if log_times:
    for f in range(c + len(categorical)):
        holding = [t for t in model if f in terms[t]]
        if len(holding) != 1 or len(terms[holding[0]]) != 1:
            continue
        own = {(columns[j][1] or [0])[0]: combinations[1 + a] for a, j in enumerate(kept) if columns[j][0] == holding[0]}
        if f < c:
            if own:
                ratios.append({"predictor": f, **ratio_of(*fit.difference(own[0]))})
            continue
        for la in range(1, len(categorical[f - c]["levels"])):
            for lb in range(la):
                if la in own and (lb == 0 or lb in own):
                    apart = own[la] - own[lb] if lb else own[la]
                    ratios.append({"predictor": f, "levelA": la, "levelB": lb, **ratio_of(*fit.difference(apart))})
    for ratio in ratios:
        ratio["ratio"] = ratio.pop("estimate")
        del ratio["se"]

# The equation at each combination of the levels of the categorical predictors in the model.
in_model = sorted({f for t in terms for f in t})
present = [f - c for f in in_model if f >= c]
equations = []
if math.prod(len(categorical[g]["levels"]) for g in present) <= MOST_EQUATIONS:
    monomials = [[]]
    for _, _, conts, _, _ in columns:
        if sorted(conts) not in monomials:
            monomials.append(sorted(conts))
    for combination in itertools.product(*[range(len(categorical[g]["levels"])) for g in present]):
        at = [None] * len(categorical)
        for g, lv in zip(present, combination):
            at[g] = lv
        parts = [[] for _ in monomials]
        parts[0].append(points[0]["estimate"])
        for a, j in enumerate(kept):
            _, levels, conts, cats, _ = columns[j]
            if all(at[g] == lv for g, lv in zip(cats, levels)):
                parts[monomials.index(sorted(conts))].append(points[1 + a]["estimate"])
        equations.append({"levels": at, "terms": [{"monomial": mono, "coef": math.fsum(part)} for mono, part in zip(monomials, parts)]})

# The checks where rows repeat their settings.
settings = {}
cell = [-1] * len(start)
for i in used:
    key = tuple(values[f][i] + 0.0 if f < c else codes[f - c][i] for f in in_model)
    cell[i] = settings.setdefault(key, len(settings))
lack_of_fit = shapes = None
if 1 < len(settings) <= MOST_CHECKED:
    lack_of_fit = relation_check(used, X, cell, len(settings))
    shapes = shape_check([alone([i for i in used if cell[i] == s])[0] for s in range(len(settings))], used, cell)

# What the model says at the new rows, each marked when it lies farther from the data than any row fitted.
predictions = []
if predict is not None and predict["rows"]:
    new = columns_of(model, predict["continuous"], predict["categorical"])
    ones = np.ones(len(used))
    means, R, Q = orthogonal([np.array([x[i] for i in used], float) for x in X], ones)

    def reach(x):
        q = [1.0]
        for j in range(len(X)):
            q.append((x[j] - means[j] - sum(R[i, j] * q[i + 1] for i in range(j))) / R[j, j])
        return sum(v * v for v in q)

    farthest = max(float(q @ q) for q in Q)
    for r, place in enumerate(predict["rows"]):
        x = [new[j][4][r] for j in kept]
        predictions.append({
            "row": place, "percentiles": [fit.time(x, quantile(p / 100, (100 - p) / 100)) for p in percents],
            "survival": [fit.chances(t, x) for t in times], "beyond": reach(x) > farthest * (1 + 1e-9),
        })

free = len(kept) + 1 + (1 if held is None else 0)
result = {
    "counts": counts(used), "rows": len(used), "logLikelihood": finite(fit.log_likelihood),
    "nullLogLikelihood": finite(none), "aic": finite(2 * free - 2 * fit.log_likelihood), "coefficients": coefficients,
    "spread": None if family == "exponential" else {"name": "shape" if family == "weibull" else "scale", **fit.spread(), "fixed": held is not None},
    "sigma": fit.sigma(), "regression": None if none is None else chi_square(2 * (fit.log_likelihood - none), len(kept)),
    "terms": term_tests, "ratios": ratios, "equations": equations, "settings": len(settings), "lackOfFit": lack_of_fit,
    "shapes": shapes, "residuals": residual_points(fit, used, lambda i: [x[i] for x in X]), "predictions": predictions,
}
"#;

/// Probit analysis, after `DISTRIBUTIONS` and Loader's terms (`glm::loader`).
pub(crate) const PROBIT: &str = r#"GRID = 80


def place_of(s):
    """A stress as the model takes it: its logarithm (minus infinity at 0) or itself."""
    return (math.log(s) if s > 0 else -math.inf) if log_times else s


# The units of a group at one stress, together, from the lowest stress up.
together = {}
for i in range(len(stress)):
    if trials[i] > 0:
        key = (groups[i] if groups else 0, stress[i] + 0.0)
        r, n = together.get(key, (0.0, 0.0))
        together[key] = (r + events[i], n + trials[i])
cells = [(g, s, *together[g, s]) for g, s in sorted(together)]


def chance_at(eta, C):
    """P = C + (1 - C)F(eta), 1 - P, dP/deta and dP/dC."""
    if eta == -math.inf:
        return C, 1 - C, 0.0, 1.0
    (ls, _, _), (lf, _, _) = tails(np.array([eta]))
    s, f = math.exp(ls[0]), math.exp(lf[0])
    return C + (1 - C) * f, (1 - C) * s, (1 - C) * math.exp(density(np.array([eta]))[0][0]), s


class Line:
    """F^-1 = a (one for each group) + b u by maximum likelihood on events and trials, u the stress
    less its middle in units of its spread, with one slope b or one for each group (separate), and
    the share C that gives way whatever the stress given, or estimated (None)."""

    def __init__(self, cells, count, separate=False, C=0.0):
        self.g = np.array([c[0] for c in cells])
        self.x = np.array([place_of(c[1]) for c in cells])
        self.r = np.array([c[2] for c in cells], float)
        self.n = np.array([c[3] for c in cells], float)
        self.count, self.separate = count, separate
        real = np.isfinite(self.x)
        if self.r.sum() in (0, self.n.sum()):
            raise ValueError("Every unit gave way, or none did.")
        if not real.any() or self.x[real].min() == self.x[real].max():
            raise ValueError("The units were all tried at the same stress.")
        for g in range(count):
            own = set(self.x[real & (self.g == g)])
            if len(own) < (2 if separate else 1):
                raise ValueError("A group has too few stresses.")
        self.scale(real)
        self.free, self.at_zero = False, False
        if C == 0.0:
            theta, value = self.at_nothing()
        elif C is not None:
            found = [f for d in (0.0, 0.5 * C, 0.9 * C, C) if (f := self.climb(self.start(d), C))]
            if not found or max(f[1] for f in found) <= self.step(C):
                raise ValueError("The fit runs off.")
            theta, value = max(found, key=lambda f: f[1])
        else:
            theta, C, value = self.estimate_share()
        self.C = C
        b = theta[count : count + (count if separate else 1)]
        if not separate and b[0] <= 0:
            raise ValueError("The units do not give way more often as the stress rises.")
        self.a, self.b, self.log_likelihood = theta[:count], b, value
        self.V = self.invert(self.slopes(theta, C, self.free)[2])

    def scale(self, real):
        """The units of u, from the lowest event to the highest unit that held when that is a stretch."""
        first = self.x[real & (self.r > 0)].min(initial=math.inf)
        last = self.x[real & (self.r < self.n)].max(initial=-math.inf)
        some = real & (self.x >= first) & (self.x <= last) if first < last else real
        w = self.n[some] / total(self.n[some])
        low = self.x[some].min()
        self.center = low + total(w * (self.x[some] - low))
        self.spread = math.sqrt(total(w * (self.x[some] - self.center) ** 2))
        self.u = (self.x - self.center) / self.spread

    def at_nothing(self):
        """With C = 0 the likelihood has a maximum unless the events and the units that held are apart."""
        real = np.isfinite(self.x)
        if (self.r[~real] > 0).any():
            raise ValueError("Some units gave way at no stress at all.")
        apart = {1: [], -1: []}
        for g in range(self.count):
            own = real & (self.g == g)
            if self.r[own].sum() in (0, self.n[own].sum()):
                raise ValueError("In one of the groups every unit gave way, or none did.")
            for sign, found in apart.items():
                x = sign * self.x
                found.append(x[own & (self.r < self.n)].max() <= x[own & (self.r > 0)].min())
        for found in apart.values():
            if any(found) if self.separate else all(found):
                raise ValueError("The stresses separate the units that gave way from those that held.")
        found = self.climb(self.start(0.0), 0.0)
        if not found:
            raise ValueError("The fit did not settle.")
        return found

    def step(self, C):
        """What the likelihood nears as the slope grows without end (and a little past it, for
        rounding), for a share C given or the best one: in each group a step from C to 1 at the
        highest stress a unit held at, whose own chance is free from C up."""
        below, at = np.zeros(2), []
        for g in range(self.count):
            own = self.g == g
            held = self.x[own & (self.r < self.n)].max(initial=-math.inf)
            under = own & ((self.x < held) | np.isinf(self.x))
            below += self.r[under].sum(), self.n[under].sum()
            if held > -math.inf:
                at.append((self.r[own & (self.x == held)].sum(), self.n[own & (self.x == held)].sum()))
        if C is None:
            at.sort(key=lambda t: t[0] / t[1])
            sums = np.cumsum([below] + at, axis=0)
            C = float(np.min(sums[:, 0] / sums[:, 1])) if below[1] > 0 else 0.0
        value = sum(special.xlogy(r, p) + special.xlog1py(n - r, -p) for r, n, p in [(*below, C)] + [(r, n, max(C, r / n)) for r, n in at])
        return float(value + 1e-9 * max(abs(value), 1.0))

    def estimate_share(self):
        try:
            edge = self.at_nothing()
        except ValueError:
            edge = None
        most = min(float(np.max((self.r + 0.5) / (self.n + 1))), 0.98)
        best = None
        for i in range(1, 25):
            C = most * (i / 25) ** 2
            for start in (self.start(C), self.start(0.0)):
                line = self.climb(start, C)
                full = line and self.climb(np.append(line[0], C), None)
                if full and (best is None or full[1] > best[1]):
                    best = full
        if max(f[1] for f in (edge, best, (None, -math.inf)) if f) <= self.step(None):
            raise ValueError("A sudden step fits better than any curve.")
        if edge and (best is None or edge[1] >= best[1] - 1e-12 * abs(best[1])):
            self.at_zero = True
            return edge[0], 0.0, edge[1]
        if best is None:
            raise ValueError("The fit did not settle.")
        self.free = True
        return best[0][:-1], float(best[0][-1]), best[1]

    def eta(self, theta):
        slope = theta[self.count + self.g] if self.separate else theta[self.count]
        with np.errstate(invalid="ignore"):
            return np.where(np.isfinite(self.u), theta[self.g] + slope * self.u, -math.inf)

    def pieces(self, theta, C):
        eta = self.eta(theta)
        z = np.where(np.isfinite(eta), eta, 0.0)
        with np.errstate(all="ignore"):
            (ls, _, _), (lf, _, _) = tails(z)
            ld, slope, _ = density(z)
            nothing = ~np.isfinite(eta)
            ls, lf = np.where(nothing, 0.0, ls), np.where(nothing, -math.inf, lf)
            f = np.where(nothing, 0.0, np.exp(ld))
            P = C + (1 - C) * np.exp(lf)
            return P, (1 - C) * np.exp(ls), lf if C == 0 else np.log(P), ls + math.log1p(-C), (1 - C) * f, (1 - C) * f * slope, np.exp(ls), f

    def log_l(self, theta, C):
        if not 0 <= C < 1:
            return -math.inf
        _, _, ln_p, ln_q, *_ = self.pieces(theta, C)
        with np.errstate(all="ignore"):
            terms = np.where(self.r > 0, self.r * ln_p, 0.0) + np.where(self.n > self.r, (self.n - self.r) * ln_q, 0.0)
        return total(terms) if np.all(np.isfinite(terms)) else -math.inf

    def slopes(self, theta, C, free):
        """The gradient, the observed information and the expected, over (a, b) and C if free."""
        P, Q, _, _, d, dd, s, f = self.pieces(theta, C)
        r, h = self.r, self.n - self.r
        u = np.where(np.isfinite(self.u), self.u, 0.0)
        columns = [(self.g == g) * 1.0 for g in range(self.count)]
        columns += [(self.g == g) * u for g in range(self.count)] if self.separate else [u]
        with np.errstate(all="ignore"):
            over_p, over_q = np.where(r > 0, r / P, 0.0), np.where(h > 0, h / Q, 0.0)
            score = over_p - over_q
            curve = np.where(r > 0, r / P**2, 0.0) + np.where(h > 0, h / Q**2, 0.0)
            weight = np.where((P > 0) & (Q > 0), self.n / (P * Q), 0.0)
            first = [c * d for c in columns] + ([s] if free else [])
            p = len(first)
            gradient = np.array([total(np.nan_to_num(score * v)) for v in first])
            observed, expected = np.empty((p, p)), np.empty((p, p))
            for i in range(p):
                for j in range(i + 1):
                    second = columns[i] * columns[j] * dd if i < len(columns) else 0.0 if j == i else -columns[j] * f
                    observed[i, j] = observed[j, i] = total(np.nan_to_num(curve * first[i] * first[j] - score * second))
                    expected[i, j] = expected[j, i] = total(np.nan_to_num(weight * first[i] * first[j]))
        return gradient, observed, expected

    @staticmethod
    def invert(H):
        scale = 1 / np.sqrt(np.diag(H))
        return np.linalg.inv(H * np.outer(scale, scale)) * np.outer(scale, scale)

    def climb(self, theta, C):
        """Newton's steps (Fisher's where the curvature is wrong), halved until the likelihood rises;
        with C None the last parameter is C. None when they do not end at a maximum."""
        free = C is None
        split = lambda t: (t[:-1], float(t[-1])) if free else (t, C)
        value = self.log_l(*split(theta))
        last = math.inf
        gaps = np.diff(np.unique(self.u[np.isfinite(self.u)]))
        for _ in range(300):
            if not math.isfinite(value):
                return None
            gradient, observed, expected = self.slopes(*split(theta), free)
            step, definite = None, False
            for H in (observed, expected):
                try:
                    scale = 1 / np.sqrt(np.diag(H))
                    np.linalg.cholesky(H * np.outer(scale, scale))
                    step, definite = scale * np.linalg.solve(H * np.outer(scale, scale), gradient * scale), H is observed
                    break
                except (np.linalg.LinAlgError, ValueError, FloatingPointError):
                    continue
            if step is None or not np.all(np.isfinite(step)):
                return None
            size = float(np.max(np.abs(step) * np.sqrt(np.maximum(np.diag(expected), 0.0))))
            t = 1.0
            if free:
                room = 0.5 * float(theta[-1] if step[-1] < 0 else 1 - theta[-1])
                t = min(1.0, room / abs(step[-1])) if step[-1] else 1.0
            while True:
                following = theta + t * step
                trial = self.log_l(*split(following))
                if trial >= value - (1e-13 * max(abs(value), 1.0) if size < 1e-3 else 0.0):
                    break
                t *= 0.5
                if t < 1e-12:
                    return None
            theta, value = following, trial
            if definite and (size < 1e-14 or size < 1e-9 and size > 0.25 * last):
                slopes = split(theta)[0][self.count :]
                return None if np.max(np.abs(slopes)) * gaps.min() > 60 else (theta, value)
            if free and theta[-1] < 1e-14:
                return None
            last = size
        return None

    def start(self, C):
        """A weighted line through the scores of the shares that gave way, less what C leaves."""
        real = np.isfinite(self.u)
        share = np.clip(((self.r + 0.5) / (self.n + 1) - C) / (1 - C), 0.01, 0.99)
        y = np.array([quantile(p, 1 - p) for p in share])
        w = np.where(real, self.n * share * (1 - share), 0.0)
        u = np.clip(np.where(real, self.u, 0.0), -5, 5)
        means = [(float(w @ (own * u) / (w @ own)), float(w @ (own * y) / (w @ own))) for own in ((self.g == g) * 1.0 for g in range(self.count))]
        du, dy = u - np.array([m[0] for m in means])[self.g], y - np.array([m[1] for m in means])[self.g]
        parts = [self.g == g for g in range(self.count)] if self.separate else [self.g >= 0]
        b = [float((w * du * dy)[o].sum() / (w * du * du)[o].sum()) if (w * du * du)[o].sum() > 0 else 0.0 for o in parts]
        a = [my - b[g if self.separate else 0] * mx for g, (mx, my) in enumerate(means)]
        return np.array(a + b)

    # What the fit says, with one slope for all.

    def fieller(self, top, vaa, vab):
        """top/b with its delta-method error and Fieller's interval (no ends when g reaches 1)."""
        b, vbb = float(self.b[0]), float(self.V[self.count, self.count])
        m = top / b
        v = max(vaa + 2 * m * vab + m * m * vbb, 0.0)
        g = wide * wide * vbb / (b * b)
        if g >= 1:
            return m, math.sqrt(v) / b, -math.inf, math.inf
        middle = m + g / (1 - g) * (m + vab / vbb)
        half = wide / (b * (1 - g)) * math.sqrt(max(v - g * (vaa - vab * vab / vbb), 0.0))
        return m, math.sqrt(v) / b, middle - half, middle + half

    def stress_at(self, p, q, g):
        k = self.count
        m, se, low, high = self.fieller(quantile(p, q) - float(self.a[g]), self.V[g, g], self.V[g, k])
        own = lambda v: self.center + self.spread * v
        return own(m), self.spread * se, own(low), own(high)

    def shift(self, a, b):
        k, V = self.count, self.V
        found = self.fieller(float(self.a[b] - self.a[a]), V[a, a] + V[b, b] - 2 * V[a, b], V[a, k] - V[b, k])
        return tuple(self.spread * v for v in found)

    def line(self, x, g):
        u, k, V = (x - self.center) / self.spread, self.count, self.V
        return float(self.a[g] + self.b[0] * u), math.sqrt(max(V[g, g] + 2 * u * V[g, k] + u * u * V[k, k], 0.0)), u

    def chance(self, x, g):
        """The chance of giving way at a stress and of holding, with their intervals."""
        eta, se, u = self.line(x, g) if x > -math.inf else (-math.inf, 0.0, 0.0)
        P, Q, d, s = chance_at(eta, self.C)
        if not self.free:
            low, high = chance_at(eta - wide * se, self.C), chance_at(eta + wide * se, self.C)
            return estimate(P, d * se, low[0], high[0]), estimate(Q, d * se, high[1], low[1])
        gradient = np.zeros(len(self.V))
        gradient[g], gradient[self.count], gradient[-1] = d, d * u, s
        se = math.sqrt(max(float(gradient @ self.V @ gradient), 0.0))
        apart, odds = math.exp(wide * se / (P * Q)), P / Q
        low, high = odds / apart, odds * apart
        return estimate(P, se, low / (1 + low), high / (1 + high)), estimate(Q, se, 1 / (1 + high), 1 / (1 + low))


def own_scale(value, se, low, high):
    """A stress of the model back on the reader's own scale."""
    if not log_times:
        return estimate(value, se, low, high)
    v = grow(value)
    return estimate(v, v * se, grow(low) if math.isfinite(low) else None, grow(high) if math.isfinite(high) else None)


count = names and len(names) or 1
fit = Line(cells, count, C=natural)
k = count
b = float(fit.b[0]) / fit.spread

# The constants (each group's score at a stress of 0 as the model takes it) and the slope.
to_raw = np.zeros((k + 1, len(fit.V)))
to_raw[k, k] = 1 / fit.spread
for g in range(k):
    to_raw[g, g], to_raw[g, k] = 1.0, -fit.center / fit.spread
V = to_raw @ fit.V @ to_raw.T
coefficients = []
for j, value in enumerate([float(a) - b * fit.center for a in fit.a] + [b]):
    se = math.sqrt(max(float(V[j, j]), 0.0))
    coefficients.append({"group": j if j < k else None, "estimate": finite(value), "se": finite(se), "z": finite(value / se),
                         "p": finite(2 * float(special.ndtr(-abs(value / se))))})

# The groups against one line for all, and one slope against each group's own.
slopes = group_test = None
own_slopes = [None] * count
if count > 1:
    try:
        apart = Line(cells, count, separate=True, C=natural)
        slopes = chi_square(2 * (apart.log_likelihood - fit.log_likelihood), count - 1)
        for g in range(count):
            se = math.sqrt(apart.V[count + g, count + g]) / apart.spread
            own_slopes[g] = plain(float(apart.b[g]) / apart.spread, se)
    except ValueError:
        pass
    pooled = {}
    for _, s, r, n in cells:
        pooled[s] = tuple(a + b for a, b in zip(pooled.get(s, (0.0, 0.0)), (r, n)))
    try:
        one = Line([(0, s, *pooled[s]) for s in sorted(pooled)], 1, C=natural)
        group_test = chi_square(2 * (fit.log_likelihood - one.log_likelihood), count - 1)
    except ValueError:
        pass

# Each stress against the fit, and the goodness-of-fit tests.
rows, pearson, deviance, log_l = [], [], [], []
for g, s, r, n in cells:
    x = place_of(s)
    P, Q, _, _ = chance_at(fit.line(x, g)[0] if x > -math.inf else -math.inf, fit.C)
    d = r - n * P if P < Q else n * Q - (n - r)
    rows.append({"group": g, "stress": s, "trials": n, "events": r, "chance": finite(P), "expected": finite(n * P),
                 "residual": finite(d / math.sqrt(n * P * Q)) if P * Q > 0 else None})
    log_l.append(binomial_log_pmf(r, n, P, Q))
    if x > -math.inf or fit.C > 0:
        pearson.append(d / (n * P) * (d / (n * Q)) * n)
        deviance.append(2 * (deviance_term(r, n * P) + deviance_term(n - r, n * Q)))
df = max(len(pearson) - count - 1 - fit.free, 0)

# Each group's line, drawn over the stresses tried and out to where 1% and 99% give way.
real = [x for x in map(place_of, stress) if x > -math.inf]
ends = [fit.stress_at(p, 1 - p, g)[0] for g in range(count) for p in (0.01, 0.99)]
low, high = min(real + ends), max(real + ends)
of_groups = []
for g in range(count):
    xs = [low + (high - low) * i / GRID for i in range(GRID + 1)]
    curve = [fit.chance(x, g)[0] for x in xs]
    m = -float(fit.a[g] / fit.b[0])
    se = math.sqrt(max(fit.V[g, g] + 2 * m * fit.V[g, k] + m * m * fit.V[k, k], 0.0)) / float(fit.b[0]) * fit.spread
    mu = fit.center + fit.spread * m
    of_groups.append({
        "location": own_scale(mu, se, mu - wide * se, mu + wide * se) if family == "weibull" else plain(mu, se),
        "percentiles": [own_scale(*fit.stress_at(p / 100, (100 - p) / 100, g)) for p in percents],
        "survival": [fit.chance(place_of(s), g)[1] for s in stresses],
        "curve": {"x": [grow(x) if log_times else x for x in xs], **{to: [c[at] for c in curve] for to, at in (("chance", "estimate"), ("lower", "lower"), ("upper", "upper"))}},
        "ownSlope": own_slopes[g],
    })
share = {"estimate": fit.C, "se": None, "lower": None, "upper": None}
if fit.free:
    se = math.sqrt(fit.V[-1, -1])
    odds, by = fit.C / (1 - fit.C), math.exp(wide * se / (fit.C * (1 - fit.C)))
    share = estimate(fit.C, se, odds / by / (1 + odds / by), odds * by / (1 + odds * by))
sigma, relative = 1 / b, math.sqrt(fit.V[k, k]) / float(fit.b[0])
spread = b if family == "weibull" else sigma
result = {
    "trials": total([c[3] for c in cells]), "events": total([c[2] for c in cells]), "coefficients": coefficients,
    "natural": share, "naturalAtZero": fit.at_zero, "logLikelihood": finite(math.fsum(log_l)),
    "spread": estimate(spread, spread * relative, spread * math.exp(-wide * relative), spread * math.exp(wide * relative)),
    "sigma": sigma, "groups": of_groups,
    "strengths": [{"a": a, "b": g, **own_scale(*fit.shift(a, g))} for a in range(1, count) for g in range(a)],
    "groupTest": group_test, "slopes": slopes,
    "pearson": chi_square(math.fsum(pearson), df), "deviance": chi_square(math.fsum(deviance), df),
    "thin": sum(r["expected"] is not None and (r["expected"] < 5 or r["trials"] - r["expected"] < 5) for r in rows),
    "cells": len(rows), "g": finite(wide * wide * float(fit.V[k, k] / fit.b[0] ** 2)), "rows": rows if len(rows) <= 200 else [],
}
"#;
