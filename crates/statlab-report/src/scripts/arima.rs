//! Stat › Time Series › ARIMA and Forecast with best ARIMA (P11). The builders write Show-code Python
//! that fits the series as the Rust engine does (statlab-engine's `arima.rs` on statlab-core's
//! `arma.rs`), by its own numerics: the exact likelihood of a batch of models at once by a Kalman
//! filter in NumPy, slopes by a complex step, curvatures by differences of them, Newton's method from
//! many starts and the filter's own forecasts. Also the engine's inputs, and the reader that turns
//! the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::regression::residual_plots;
use super::{Built, PythonScript, finite, json_text, values_of};
use crate::views::plain::arima::{arima_readings, arima_story, criterion_name, model_name, term_name};
use crate::views::plain::num;

/// ARIMA's settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct ArimaSettings {
    pub column: usize,
    /// p, d and q.
    pub ar: usize,
    pub difference: usize,
    pub ma: usize,
    /// P, D and Q, with the length of the season (1 without one).
    pub seasonal_ar: usize,
    pub seasonal_difference: usize,
    pub seasonal_ma: usize,
    pub period: usize,
    pub constant: bool,
    /// "likelihood" or "leastSquares".
    pub method: String,
    /// Starting values, one a term: φ, Φ, θ, Θ in that order.
    pub start: Option<Vec<f64>>,
    pub forecasts: usize,
    /// The last row the forecasts start from, from 1; the last value if none.
    pub origin: Option<usize>,
    /// As a fraction (0.95).
    pub confidence: f64,
    /// Whether to draw the residual plots.
    pub residuals: bool,
}

/// Forecast with best ARIMA's settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct BestArimaSettings {
    pub column: usize,
    pub difference: usize,
    pub seasonal_difference: usize,
    pub period: usize,
    /// The most terms of each kind, and of all together.
    pub most_ar: usize,
    pub most_ma: usize,
    pub most_seasonal_ar: usize,
    pub most_seasonal_ma: usize,
    pub most_terms: usize,
    /// "with", "without" or "both".
    pub constant: String,
    /// "aicc", "aic" or "bic".
    pub criterion: String,
    pub forecasts: usize,
    pub origin: Option<usize>,
    pub confidence: f64,
    pub residuals: bool,
}

/// What both scripts share: the series made ready, a model and its report.
const CORE: &str = r#"
if not 0.0 < confidence < 1.0:
    raise ValueError("The confidence level must lie between 0 and 100%.")
MOST_VALUES = 10_000

# The series between its first and its last value; a gap inside is refused.
rows = [i for i, v in enumerate(values) if v is not None]
if not rows:
    raise ValueError("The series has no values.")
first, last = rows[0], rows[-1]
ys = values[first:last + 1]
if None in ys:
    raise ValueError(f"ARIMA needs a value in every row between the first and the last; row {first + ys.index(None) + 1} is empty.")
if len(ys) > MOST_VALUES:
    raise ValueError(f"ARIMA takes at most {MOST_VALUES} values.")

# (1 - B)^d (1 - B^s)^D as the list of its coefficients of B^0, B^1, ...
delta = [1.0]
for lag in [1] * d + [s] * D:
    longer = delta + [0.0] * lag
    for i, c in enumerate(delta):
        longer[i + lag] -= c
    delta = longer
lost = len(delta) - 1
if len(ys) < lost + 2:
    raise ValueError(f"These differences use up {lost} values and the series has {len(ys)}; take fewer differences.")
size = 2.0 ** math.frexp(max(abs(v) for v in ys))[1]  # the largest value near 1, exactly
y = [v / size for v in ys]
differences = [math.fsum(c * y[t - i] for i, c in enumerate(delta) if c) for t in range(lost, len(y))]
n = len(differences)


def prepared(constant):
    """The differences to work on, near 1; with a mean to take out and none taken, less the first."""
    origin = differences[0] if constant and lost == 0 else 0.0
    w = [v - origin for v in differences]
    inner = 2.0 ** math.frexp(max(abs(v) for v in w))[1]
    return np.array([v / inner for v in w]), origin, inner


def step_up(r):
    """A polynomial's coefficients from its partial autocorrelations (Durbin and Levinson), for a
    batch of them: each row of r is one point."""
    c = np.zeros_like(r)
    for k in range(r.shape[1]):
        c[:, :k] = c[:, :k] - r[:, k:k + 1] * c[:, :k][:, ::-1]
        c[:, k] = r[:, k]
    return c


def expand(plain, seasonal, m):
    """(1 - a1 B - ...)(1 - b1 B^s - ...) as 1 - c1 B - ... - cm B^m, for a batch."""
    c = np.zeros((len(plain), m + 1), plain.dtype)
    for i in range(plain.shape[1]):
        c[:, i + 1] += plain[:, i]
    for j in range(seasonal.shape[1]):
        c[:, s * (j + 1)] += seasonal[:, j]
        for i in range(plain.shape[1]):
            c[:, s * (j + 1) + i + 1] -= plain[:, i] * seasonal[:, j]
    return c[:, 1:]


class Model:
    """An ARMA(p, q)(P, Q)s of the differenced series, with a mean or without."""

    def __init__(self, p, q, P, Q, constant, method="likelihood"):
        self.p, self.q, self.P, self.Q, self.constant, self.method = p, q, P, Q, constant, method
        self.k = p + P + q + Q
        self.w, self.origin, self.inner = prepared(constant)
        self.ar_lag, self.ma_lag = p + s * P, q + s * Q
        self.m = max(self.ar_lag, self.ma_lag)
        # Where phi, Phi, theta and Theta lie among the parameters.
        ends = np.cumsum([0, p, P, q, Q])
        self.parts = [slice(int(a), int(b)) for a, b in zip(ends, ends[1:])]
        self.averages = np.arange(self.k) >= p + P

    def polynomials(self, u):
        """The parameters are angles: each polynomial's partial autocorrelations are sin(u), so every
        point is a stationary and invertible model (Barndorff-Nielsen and Schou, 1973)."""
        r = np.sin(u)
        blocks = [step_up(r[:, part]) for part in self.parts]
        return np.concatenate(blocks, axis=1), expand(blocks[0], blocks[1], self.m), expand(blocks[2], blocks[3], self.m)

    def start(self, a, b):
        """gamma(0)/sigma^2 and the covariances of the first state with the first value, from the
        equations of Brockwell and Davis, Time Series: Theory and Methods, section 3.3."""
        count, p, q = len(a), self.ar_lag, self.ma_lag
        phi = np.concatenate([np.ones((count, 1)), -a[:, :p]], axis=1)
        theta = np.concatenate([np.ones((count, 1)), -b[:, :q]], axis=1)
        psi = np.zeros((count, q + 1), a.dtype)
        for j in range(q + 1):
            psi[:, j] = theta[:, j]
            for i in range(1, min(j, p) + 1):
                psi[:, j] -= phi[:, i] * psi[:, j - i]
        right = np.zeros((count, p + 1), a.dtype)
        for k in range(min(p, q) + 1):
            right[:, k] = np.sum(theta[:, k:] * psi[:, :q + 1 - k], axis=1)
        system = np.zeros((count, p + 1, p + 1), a.dtype)
        for k in range(p + 1):
            for i in range(p + 1):
                system[:, k, abs(k - i)] += phi[:, i]
        gamma = np.linalg.solve(system, right[:, :, None])[:, :, 0]
        gain = np.zeros((count, self.m), a.dtype)
        for i in range(1, self.m + 1):
            if i <= p:
                gain[:, i - 1] += np.sum(a[:, i - 1:p] * gamma[:, :p - i + 1], axis=1)
            if i <= q:
                gain[:, i - 1] -= np.sum(b[:, i - 1:q] * psi[:, :q - i + 1], axis=1)
        return gamma[:, 0], gain

    def run(self, u, keep=False, known=None):
        """The Kalman filter in Morf, Sidhu and Kailath's (1974) form, for a batch of points: Sum
        e^2/V of the series, of it with a column of ones, and of the ones; Sum ln V; and, to keep,
        every error with its variance and the filter's last state."""
        coefficients, a, b = self.polynomials(u)
        v, g = self.start(a, b)
        last, m, count = g.copy(), self.m, len(u)
        state = np.zeros((count, 2, m), a.dtype)
        sums, log_det = np.zeros((count, 3), a.dtype), np.zeros(count, a.dtype)
        steps, settled = [], m == 0
        for z in self.w[:known]:
            e = np.array([z, 1.0]) - state[:, :, 0] if m else np.broadcast_to(np.array([z, 1.0], a.dtype), (count, 2))
            scaled = e / v[:, None]
            sums[:, 0] += e[:, 0] * scaled[:, 0]
            sums[:, 1] += e[:, 1] * scaled[:, 0]
            sums[:, 2] += e[:, 1] * scaled[:, 1]
            log_det += np.log(v)
            if keep:
                steps.append((e[0].copy(), v[0]))
            if m == 0:
                continue
            head = state[:, :, :1].copy()
            state[:, :, :-1] = state[:, :, 1:]
            state[:, :, -1] = 0
            state += head * a[:, None, :] + scaled[:, :, None] * g[:, None, :]
            if not settled:
                v, g, last = self.next_gain(a, v, g, last)
                if np.max(np.abs(last)) < 3e-11:
                    v, g, settled = np.ones_like(v), a - b, True
        if keep:
            return steps, state[0], v, g, last, a, b, settled
        return coefficients, sums, log_det

    @staticmethod
    def next_gain(a, v, g, last):
        """The gain's and the variance's own step."""
        h = last[:, :1]
        ratio = -h / v[:, None]
        moved = h * a
        moved[:, :-1] += last[:, 1:]
        return v + (h * ratio)[:, 0], g + moved * ratio, moved + g * ratio

    def criterion(self, u):
        """n ln S + Sum ln V (-2 ln L but for a constant), or n ln S for least squares."""
        # An autoregressive root on the unit circle has no likelihood.
        off = (np.abs(np.sin(u.real)) > 1 - 1e-9)[:, ~self.averages].any(axis=1)
        with np.errstate(all="ignore"):
            _, sums, log_det = self.run(np.where(off[:, None], 0, u))
            total = sums[:, 0] - sums[:, 1] ** 2 / sums[:, 2] if self.constant else sums[:, 0]
            f = n * np.log(total) + (log_det if self.method == "likelihood" else 0)
        bad = off | ~np.isfinite(f) | (total.real <= 0)
        return np.where(bad, np.inf, f)

    def gradient(self, u):
        """The slopes by a complex step (Squire and Trapp, 1998): exact to rounding."""
        count, k = u.shape
        points = np.repeat(u, k, axis=0) + 1e-40j * np.tile(np.eye(k), (count, 1))
        return self.criterion(points).imag.reshape(count, k) / 1e-40

    def hessian(self, u, h=1e-4, careful=False):
        """The curvatures by differences of the slopes, their first two errors taken out (Richardson)."""
        count, k = u.shape
        out = 0
        h = np.broadcast_to(h, k)
        for step, weight in ((h, 1 / 45), (h / 2, -20 / 45), (h / 4, 64 / 45)) if careful else ((h, 1.0),):
            moves = np.concatenate([np.diag(step), -np.diag(step)])
            g = self.gradient((u[:, None, :] + moves).reshape(-1, k)).reshape(count, 2, k, k)
            out = out + weight * (g[:, 0] - g[:, 1]) / (2 * step[:, None])
        return (out + out.transpose(0, 2, 1)) / 2

    def beside(self, u, near=1e-8):
        """Points where an autoregressive root (or for least squares any root) reached the unit
        circle: the criterion has no peak there, only an edge where parts of the model cancel."""
        edge = np.abs(np.sin(u)) > 1 - near
        return (edge if self.method == "leastSquares" else edge & ~self.averages).any(axis=1)

    def descend(self, u, rounds=60):
        """Newton's method from every start at once, uphill curvatures turned round."""
        f = self.criterion(u)
        live = np.isfinite(f)
        shares = np.array([1.0, 0.5, 0.25, 0.1, 0.02, 0.002])
        for _ in range(rounds):
            at = np.flatnonzero(live)
            if not len(at):
                break
            g, hess = self.gradient(u[at]), self.hessian(u[at])
            good = np.isfinite(g).all(axis=1) & np.isfinite(hess).all(axis=(1, 2))
            live[at[~good]] = False
            at, g, hess = at[good], g[good], hess[good]
            if not len(at):
                break
            values, vectors = np.linalg.eigh(hess)
            floor = 1e-7 * np.abs(values).max(axis=1, keepdims=True) + 1e-300
            pushed = np.einsum("nij,ni->nj", vectors, g) / np.maximum(np.abs(values), floor)
            step = -np.einsum("nij,nj->ni", vectors, pushed)
            step *= np.minimum(1.0, 0.6 / np.maximum(np.abs(step).max(axis=1), 1e-300))[:, None]
            tries = u[at][:, None, :] + shares[None, :, None] * step[:, None, :]
            ft = self.criterion(tries.reshape(-1, self.k)).reshape(len(at), -1)
            best = np.argmin(ft, axis=1)
            low = ft[np.arange(len(at)), best]
            better = low < f[at] - 1e-13 * np.abs(f[at])
            u[at[better]] = tries[np.arange(len(at)), best][better]
            f[at[better]] = low[better]
            live[at[~better]] = False
        f[self.beside(u)] = np.inf
        return u, f

    def polish(self, u):
        """Newton's last steps, a moving average root on the unit circle held there."""
        u = np.arcsin(np.sin(u))
        free = ~(self.averages & (np.abs(np.sin(u)) > 1 - 1e-9))
        for _ in range(12):
            if not free.any():
                break
            g, h = self.gradient(u[None])[0][free], self.hessian(u[None])[0][np.ix_(free, free)]
            step = np.linalg.solve(h, -g)
            if np.linalg.eigvalsh(h)[0] <= 0 or not np.isfinite(step).all():
                return None
            u[free] += step
            if np.abs(step).max() < 1e-11:
                break
        # Beside the unit circle only a peak that Newton's steps settle on is one, and at it only
        # one from which no way back inside is better.
        settled = not free.any() or np.abs(step).max() < 1e-7
        if self.beside(u[None])[0] or (self.beside(u[None], 1e-4)[0] and not settled):
            return None
        if not free.all() and (np.diag(self.hessian(u[None])[0])[~free] < 0).any():
            return None
        return u, free, self.criterion(u[None])[0]

    def fit(self, starts=(), many=16):
        """The best peak: Newton's method from the best of many points and from the starts given."""
        if self.k == 0:
            return np.zeros(0), np.zeros(0, bool), self.criterion(np.zeros((1, 0)))[0]
        rng = np.random.default_rng(1)
        points = rng.uniform(-1.5, 1.5, (40 * many, self.k))
        if self.method == "leastSquares":
            # The sum of squares can fall away to the unit circle past a low place in the middle, where the
            # lowest starts do not lead: a few points in the middle do.
            points[3:3 + many] *= 0.6
        else:
            # A third of them start with a moving average root beside the unit circle, where peaks hide.
            pushed = self.averages & (rng.random(points[::3].shape) < 0.6)
            points[::3] = np.where(pushed, np.sign(points[::3]) * 1.5, points[::3])
            # Another third with a cycle in both plain parts that nearly cancels, a narrow peak of its own.
            if min(self.p, self.q) > 1:
                wave, ma = np.sin(points[1::3, 0]), self.parts[2].start
                points[1::3, 1] = -np.abs(points[1::3, 1])
                points[1::3, 2:self.p] = points[1::3, ma + 2:self.parts[2].stop] = 0
                points[1::3, 0], points[1::3, ma], points[1::3, ma + 1] = np.arcsin(0.99 * wave), np.arcsin(wave), -1.5
        points[:3] = [[c] * self.k for c in (0.0, 0.3, -0.3)]
        f = self.criterion(points)
        chosen = []
        for i in np.argsort(f):
            if np.isfinite(f[i]) and all(np.abs(points[i] - points[j]).max() > 0.2 for j in chosen):
                chosen.append(i)
            if len(chosen) == many:
                break
        if self.method == "leastSquares":
            chosen += range(3, 3 + many)
        u = np.concatenate([np.array(starts, float).reshape(-1, self.k), points[chosen]])
        u, f = self.descend(u)
        # A moving average's angle near a right one is tried there exactly.
        if self.method == "likelihood":
            for close in (0.999, 1 - 1e-6):
                near = self.averages & (np.abs(np.sin(u)) > close)
                held = np.where(near, np.sign(np.sin(u)) * np.pi / 2, u)[near.any(axis=1)]
                if len(held):
                    u, f = np.concatenate([held, u]), np.concatenate([self.criterion(held) - 1e-8, f])
        best, seen = None, []
        for i in np.argsort(f):
            if not np.isfinite(f[i]) or (best is not None and f[i] > best[2] + 0.5):
                break
            if any(np.abs(np.sin(u[i]) - r).max() < 1e-3 for r in seen):
                continue
            seen.append(np.sin(u[i]))
            try:
                found = self.polish(u[i].copy())
            except np.linalg.LinAlgError:
                found = None
            if found and np.isfinite(found[2]) and (best is None or found[2] < best[2] - 1e-9):
                best = found
        return best

    def minus_two(self, f):
        """-2 ln L of the differences in the column's units."""
        return float(f) + n * (1 + math.log(2 * math.pi / n)) + 2 * n * math.log(self.inner * size)

    def weigh(self, f):
        """The log-likelihood with AIC, AICc and BIC, sigma^2 counted among the numbers estimated."""
        minus_two, c = self.minus_two(f), self.k + int(self.constant) + 1
        aic = minus_two + 2 * c
        return {"logLikelihood": -minus_two / 2, "aic": aic, "aicc": aic + 2 * c * (c + 1) / (n - c - 1) if n - c - 1 > 0 else None,
                "bic": minus_two + c * math.log(n)}

    def report(self, found, forecasts, origin):
        """Everything StatLab reports of the model at its peak."""
        u, free, f = found
        unit = self.inner * size
        df = n - self.k - int(self.constant)

        def outputs(u):
            """phi, Phi, theta, Theta, the constant and the mean, with S and the ones' sum."""
            beta, sums, _ = self.run(u)
            mean = sums[:, 1] / sums[:, 2] if self.constant else np.zeros(len(u))
            total = sums[:, 0] - (sums[:, 1] * mean if self.constant else 0)
            ends = (1 - beta[:, self.parts[0]].sum(axis=1)) * (1 - beta[:, self.parts[1]].sum(axis=1))
            level = mean + self.origin / self.inner
            columns = [beta] + ([(level * ends)[:, None], level[:, None]] if self.constant else [])
            return np.concatenate(columns, axis=1), total, sums[:, 2], ends, mean

        point, total, ones, ends, mean = (x[0] for x in outputs(u[None]))
        ss = float(total)
        at = np.flatnonzero(free)
        width = len(point)
        covariance = np.zeros((width, width))
        if len(at):
            # Steps short beside the distance to the unit circle and to where the likelihood drops off.
            drop = 1 / np.sqrt(np.maximum(np.diag(self.hessian(u[None])[0]), 1e-300))
            reach = np.where(free, np.minimum(1e-2, np.minimum(np.abs(np.abs(u) - np.pi / 2), drop) / 10), 1e-2)
            curve = self.hessian(u[None], reach, careful=True)[0][np.ix_(at, at)]
            slopes = outputs(u + 1e-40j * np.eye(self.k)[at])[0].imag / 1e-40
            scale = 2.0 if self.method == "likelihood" else 2.0 * n / df
            covariance = scale * slopes.T @ np.linalg.solve(curve, slopes)
        if self.constant:
            own = np.zeros(width)
            own[self.k], own[self.k + 1] = ends, 1.0
            covariance = covariance + ss / (n if self.method == "likelihood" else df) / float(ones) * np.outer(own, own)
        units = np.array([1.0] * self.k + [unit, unit][:width - self.k])
        spread = np.sqrt(np.maximum(np.diag(covariance), 0.0))
        spread = [float(x) if x > 1e-14 else None for x in spread]
        kinds = [(kind, step * (i + 1)) for kind, step, count in (("ar", 1, self.p), ("sar", s, self.P), ("ma", 1, self.q), ("sma", s, self.Q))
                 for i in range(count)] + [("constant", 0), ("mean", 0)][:width - self.k]
        estimates = []
        for (kind, lag), value, se, scale in zip(kinds, point, spread, units):
            row = {"kind": kind, "lag": lag, "estimate": float(value * scale), "se": None if se is None else se * float(scale)}
            if kind != "mean":
                t = None if se is None else float(value) / se
                row |= {"t": t, "p": None if t is None else float(2 * special.stdtr(df, -abs(t)))}
            estimates.append(row)
        tested = self.k + int(self.constant)
        correlations = [[None if spread[i] is None or spread[j] is None else float(covariance[i, j] / spread[i] / spread[j])
                         for j in range(i)] for i in range(tested)]

        # The way through the series: the one-step fits and the residuals of one spread.
        steps, state, v, g, tail, a, b, settled = self.run(u[None], keep=True)
        errors = [float(e[0] - mean * e[1]) for e, _ in steps]
        roots = [math.sqrt(float(v)) for _, v in steps]
        fits = [None] * lost + [(y[lost + i] - e * self.inner) * size for i, e in enumerate(errors)]
        plain = [e / r for e, r in zip(errors, roots)]
        residuals = [None] * lost + [e * unit for e in plain]

        # Ljung and Box's Q, and the residuals' autocorrelations.
        middle = math.fsum(plain) / n
        dev = np.array([e - middle for e in plain])
        whole = math.fsum(dev * dev)
        r = [math.fsum(dev[lag:] * dev[:n - lag]) / whole for lag in range(1, min(n - 1, 366) + 1)]
        looked = max(1, n // 4) if n <= 240 else int(math.sqrt(n)) + 45
        partial, row = [], []  # the partial autocorrelations, by Durbin and Levinson's step
        for k in range(looked):
            step = (r[k] - math.fsum(c * r[k - 1 - j] for j, c in enumerate(row))) / (1 - math.fsum(c * r[j] for j, c in enumerate(row)))
            row = [c - step * other for c, other in zip(row, row[::-1])] + [step]
            partial.append(step)
        checks, running = [], 0.0
        for lag, value in enumerate(r[:48], 1):
            running += value * value / (n - lag)
            if lag % 12 == 0 and lag > self.k:
                q = n * (n + 2) * running
                checks.append({"lag": lag, "q": q, "df": lag - self.k, "p": float(special.gammaincc((lag - self.k) / 2, q / 2))})

        # The forecasts, known up to the origin: the filter's state, and what each shock to come will
        # do, summed back through the differences.
        origin = last + 1 if origin is None else origin
        if not first + lost + 1 <= origin <= last + 1:
            raise ValueError(f"The forecasts can start from row {first + lost + 1} to row {last + 1}.")
        known = origin - first
        if known < len(y):
            _, state, v, g, tail, a, b, settled = self.run(u[None], keep=True, known=known - lost)
        z = NormalDist().inv_cdf(1 - (1 - confidence) / 2)
        out, past, shocks, rows = [], y[:known], np.zeros((forecasts, self.m)), []
        ahead = state[0] - mean * state[1] if self.m else np.zeros(1)
        variances = np.zeros(forecasts)
        for h in range(forecasts):
            step = float(ahead[0] + mean) * self.inner + self.origin
            past.append(math.fsum([step] + [-c * past[len(past) - i] for i, c in enumerate(delta) if c and i]))
            row = shocks[:, 0].copy() if self.m else np.zeros(forecasts)
            row[h] = 1.0
            variances[h] = float(v[0])
            for i, c in enumerate(delta):
                if c and 0 < i <= h:
                    row = row - c * rows[h - i]
            rows.append(row)
            if self.m:
                for x in (ahead[None], shocks):
                    head = x[:, :1].copy()
                    x[:, :-1] = x[:, 1:]
                    x[:, -1] = 0
                    x += head * a[0]
                shocks[h] = g[0] / v[0]
                if not settled:
                    v, g, tail = self.next_gain(a, v, g, tail)
            se = math.sqrt(ss / df * math.fsum(row * row * variances)) * unit
            value = past[-1] * size
            out.append({"period": origin + h + 1, "forecast": value, "se": se, "lower": value - z * se, "upper": value + z * se})

        blocks = [point[part] for part in self.parts]
        largest = []
        for c in blocks:
            held = np.trim_zeros(c, "b")
            largest.append(float(np.abs(np.roots(np.concatenate([[1.0], -held]))).max()) if len(held) else None)
        likelihood = self.method == "likelihood"
        return {
            "n": len(y), "first": first, "used": n, "ar": self.p, "difference": d, "ma": self.q, "seasonalAr": self.P,
            "seasonalDifference": D, "seasonalMa": self.Q, "period": s, "constant": self.constant, "method": self.method,
            "estimates": estimates, "correlations": correlations, "ss": ss * unit ** 2, "df": df, "ms": ss / df * unit ** 2,
            "sigma": math.sqrt(ss / df) * unit,
            "variance": ss / n * unit ** 2 if likelihood else None,
            **(self.weigh(f) if likelihood else {"logLikelihood": None, "aic": None, "aicc": None, "bic": None}), "ljungBox": checks, "fits": fits,
            "residuals": residuals, "acf": r[:looked], "pacf": partial, "roots": dict(zip(("ar", "sar", "ma", "sma"), largest)),
            "held": [kind for kind, part in zip(("ar", "sar", "ma", "sma"), self.parts) if not free[part].all()],
            "origin": origin, "confidence": confidence, "z": z, "forecasts": out,
        }


def shown(x):
    return "none" if x is None else f"{x:.6g}"


def tell(result):
    for row in result["estimates"]:
        print(f"{row['kind']} {row['lag'] or ''}: {shown(row['estimate'])} (standard error {shown(row['se'])}, p {shown(row.get('p'))})")
    print(f"MS {shown(result['ms'])}, log-likelihood {shown(result.get('logLikelihood'))}, AICc {shown(result.get('aicc'))}")
    for row in result["ljungBox"]:
        print(f"Ljung-Box Q({row['lag']}) = {row['q']:.2f}, p {row['p']:.3f}")
    for row in result["forecasts"]:
        print(f"Period {row['period']}: {shown(row['forecast'])} ({shown(row['lower'])} to {shown(row['upper'])})")
"#;

/// ARIMA's own last lines.
const ONE: &str = r#"

def angles(c):
    """The angles whose sines are the partial autocorrelations of 1 - c1 B - ..., stepped down."""
    c, r = list(c), []
    while c:
        k = c.pop()
        if not abs(k) < 1:
            raise ValueError("These starting values describe a series that would grow without end.")
        r.insert(0, math.asin(k))
        c = [(x + k * other) / (1 - k * k) for x, other in zip(c, c[::-1])]
    return r


model = Model(p, q, P, Q, constant, method)
if n < model.k + int(constant) + 2 or model.m >= n:
    raise ValueError("The series is too short for this model.")
if start is not None and len(start) != model.k:
    raise ValueError(f"Give {model.k} starting values, one for each term, or none.")
found = model.fit([] if start is None else [sum((angles(start[part]) for part in model.parts), [])], many=32)
if found is None:
    raise ValueError("No model of these orders fits best; ask for fewer terms or fewer differences.")
result = model.report(found, forecasts, origin)
tell(result)
"#;

/// Forecast with best ARIMA's.
const BEST: &str = r#"

# Every model within the limits, the smaller first, so each larger one also starts from their peaks.
orders = [(p, q, P, Q) for p in range(most_p + 1) for q in range(most_q + 1) for P in range(most_P + 1) for Q in range(most_Q + 1)
          if p + q + P + Q <= most_terms]
orders.sort(key=lambda o: (sum(o), o[2] + o[3], o[0] + o[2]))
if d + D >= 2:
    constants = [False]
models, best = [], None
for constant in constants:
    peaks = {}
    for p, q, P, Q in orders:
        model = Model(p, q, P, Q, constant)
        if n < model.k + int(constant) + 2 or model.m >= n:
            continue
        starts = []
        for place, smaller in enumerate([(p - 1, q, P, Q), (p, q, P - 1, Q), (p, q - 1, P, Q), (p, q, P, Q - 1)]):
            if smaller in peaks:
                # The term left out comes last among its kind, tried at a few values.
                end = model.parts[place].stop - 1
                starts += [np.insert(peaks[smaller], end, x) for x in (0.0, 0.6, -0.6)]
        found = model.fit(starts, many=10)
        row = {"ar": p, "ma": q, "seasonalAr": P, "seasonalMa": Q, "constant": constant,
               **(model.weigh(found[2]) if found else {"logLikelihood": None, "aic": None, "aicc": None, "bic": None}),
               "held": bool(found and not found[1].all())}
        models.append(row)
        if found:
            peaks[p, q, P, Q] = found[0]
            if row[criterion] is not None and (best is None or row[criterion] < best[0] - 1e-9):
                best = (row[criterion], model, found, len(models) - 1)
if best is None:
    raise ValueError("None of the models could be fitted; use a longer series or fewer differences.")
result = {**best[1].report(best[2], forecasts, origin), "criterion": criterion, "models": models, "best": best[3]}
for row in sorted(models, key=lambda row: math.inf if row[criterion] is None else row[criterion])[:10]:
    print(f"({row['ar']}, {d}, {row['ma']})({row['seasonalAr']}, {D}, {row['seasonalMa']}) "
          f"{'with' if row['constant'] else 'without'} a constant: {criterion} {shown(row[criterion])}")
tell(result)
"#;

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

fn yes_no(value: bool) -> &'static str {
    if value { "True" } else { "False" }
}

/// The column as numbers, and the script's head: what it is and the values.
fn head(title: &str, worksheet: &Worksheet, column: usize) -> (String, Vec<Option<f64>>, Value) {
    let cells = values_of(worksheet, column);
    let values: Vec<Option<f64>> = cells.iter().map(finite).collect();
    let name = variable_name(worksheet, column);
    let lines: Vec<String> =
        values.chunks(10).map(|chunk| chunk.iter().map(|v| number_or_none(*v)).collect::<Vec<_>>().join(", ")).collect();
    let code = format!(
        "# {title}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\nfrom statistics import NormalDist\n\nimport numpy as np\nfrom scipy import special\n\n# {name}, in time order (None where a value is missing).\nvalues = [\n    {}\n]\n",
        lines.join(",\n    "),
    );
    let meta = json!({ "name": name, "decimals": data_decimals(cells.iter()) });
    (code, values, meta)
}

fn forecast_lines(forecasts: usize, origin: Option<usize>, confidence: f64) -> String {
    format!(
        "forecasts = {forecasts}\norigin = {}  # the last row the forecasts know (None: the last value)\nconfidence = {}  # of the limits\n",
        origin.map_or_else(|| "None".to_owned(), |o| o.to_string()),
        js::number_to_string(confidence),
    )
}

/// The run of ARIMA: its Python, its meta and the engine's input.
pub fn arima_script(worksheet: &Worksheet, settings: &ArimaSettings) -> Result<Built, String> {
    let s = settings;
    let seasonal = s.seasonal_ar + s.seasonal_difference + s.seasonal_ma > 0;
    let period = if seasonal { s.period } else { 1 };
    let (mut code, values, mut meta) = head("ARIMA", worksheet, s.column);
    code.push_str(&format!(
        "p, d, q = {}, {}, {}  # autoregressive terms, differences and moving average terms\nP, D, Q, s = {}, {}, {}, {period}  # the same for the season, and its length\nconstant = {}\nmethod = {}  # exact likelihood, or leastSquares\nstart = {}  # starting values for phi, Phi, theta and Theta, if any\n",
        s.ar,
        s.difference,
        s.ma,
        s.seasonal_ar,
        s.seasonal_difference,
        s.seasonal_ma,
        yes_no(s.constant),
        json_text(&s.method),
        s.start.as_ref().map_or_else(
            || "None".to_owned(),
            |start| format!("[{}]", start.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
        ),
    ));
    code.push_str(&forecast_lines(s.forecasts, s.origin, s.confidence));
    code.push_str(CORE);
    code.push_str(ONE);
    let input = json!({
        "values": values,
        "ar": s.ar, "difference": s.difference, "ma": s.ma,
        "seasonalAr": s.seasonal_ar, "seasonalDifference": s.seasonal_difference, "seasonalMa": s.seasonal_ma,
        "period": period,
        "constant": s.constant,
        "method": s.method,
        "start": s.start,
        "forecasts": s.forecasts,
        "origin": s.origin,
        "confidence": s.confidence,
    });
    meta["values"] = json!(values);
    meta["residuals"] = json!(s.residuals);
    Ok(Built { script: PythonScript { code, packages: packages() }, meta, input })
}

/// The run of Forecast with best ARIMA.
pub fn best_arima_script(worksheet: &Worksheet, settings: &BestArimaSettings) -> Result<Built, String> {
    let s = settings;
    let seasonal = s.most_seasonal_ar + s.seasonal_difference + s.most_seasonal_ma > 0;
    let period = if seasonal { s.period } else { 1 };
    let (mut code, values, mut meta) = head("Forecast with the best ARIMA model", worksheet, s.column);
    code.push_str(&format!(
        "d, D, s = {}, {}, {period}  # differences, seasonal differences and the length of the season\nmost_p, most_q, most_P, most_Q = {}, {}, {}, {}  # the most terms of each kind to try\nmost_terms = {}  # and of all together\nconstants = {}  # models with a constant, without one, or both\ncriterion = {}  # aicc, aic or bic\n",
        s.difference,
        s.seasonal_difference,
        s.most_ar,
        s.most_ma,
        s.most_seasonal_ar,
        s.most_seasonal_ma,
        s.most_terms,
        match s.constant.as_str() {
            "with" => "[True]",
            "without" => "[False]",
            _ => "[False, True]",
        },
        json_text(&s.criterion),
    ));
    code.push_str(&forecast_lines(s.forecasts, s.origin, s.confidence));
    code.push_str(CORE);
    code.push_str(BEST);
    let input = json!({
        "values": values,
        "difference": s.difference,
        "seasonalDifference": s.seasonal_difference,
        "period": period,
        "mostAr": s.most_ar, "mostMa": s.most_ma, "mostSeasonalAr": s.most_seasonal_ar, "mostSeasonalMa": s.most_seasonal_ma,
        "mostTerms": s.most_terms,
        "constant": s.constant,
        "criterion": s.criterion,
        "forecasts": s.forecasts,
        "origin": s.origin,
        "confidence": s.confidence,
    });
    meta["values"] = json!(values);
    meta["residuals"] = json!(s.residuals);
    Ok(Built { script: PythonScript { code, packages: packages() }, meta, input })
}

fn packages() -> Vec<&'static str> {
    vec!["numpy", "scipy"]
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn list(value: &Value) -> Vec<Value> {
    value.as_array().cloned().unwrap_or_default()
}

/// A word that is the same in both languages, as a message.
fn word(text: &str) -> Value {
    m("testText", &[("text", json!(text))])
}

fn count(value: &Value) -> Value {
    num("count", value.as_f64().unwrap_or(f64::NAN))
}

/// The models tried, the best first by the criterion, those that could not be fitted at the end.
fn models_table(value: &Value) -> Option<Value> {
    let models = value["models"].as_array()?;
    let criterion = value["criterion"].as_str()?;
    let best = value["best"].as_u64()? as usize;
    let mut order: Vec<usize> = (0..models.len()).collect();
    let height = |i: usize| models[i][criterion].as_f64().unwrap_or(f64::INFINITY);
    order.sort_by(|&a, &b| height(a).total_cmp(&height(b)).then((b == best).cmp(&(a == best))));
    let rows = order
        .into_iter()
        .map(|i| {
            let row = &models[i];
            let (held, edge) = (row["held"] == json!(true), row["edge"] == json!(true));
            let note = match (i == best, held, edge) {
                _ if !row["logLikelihood"].is_number() => p("ariNotFitted"),
                (true, true, _) => p("ariChosenHeld"),
                (true, _, true) => p("ariChosenEdge"),
                (true, ..) => p("ariChosen"),
                (_, true, _) => p("ariHeldNote"),
                (_, _, true) => p("ariEdgeNote"),
                _ => json!(""),
            };
            vec![
                model_name(row, value),
                p(if row["constant"] == json!(true) { "ariYes" } else { "ariNo" }),
                row["logLikelihood"].clone(),
                row["aicc"].clone(),
                row["aic"].clone(),
                row["bic"].clone(),
                note,
            ]
        })
        .collect();
    Some(table(
        m("ariModels", &[("criterion", criterion_name(criterion))]),
        &[
            (p("ariModel"), "text"),
            (p("ariConstant"), "text"),
            (p("ariLogLikelihood"), "fixed3"),
            (word("AICc"), "fixed3"),
            (word("AIC"), "fixed3"),
            (word("BIC"), "fixed3"),
            (p("ariNote"), "text"),
        ],
        rows,
    ))
}

/// The result of either command, from the engine's output and the builder's meta.
pub fn read_arima(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let (n, first) = (value["n"].as_u64()? as usize, value["first"].as_u64()? as usize);
    let (fits, residuals) = (list(&value["fits"]), list(&value["residuals"]));
    let data: Vec<Value> = list(&meta["values"]).into_iter().skip(first).take(n).collect();
    if [&fits, &residuals, &data].iter().any(|list| list.len() != n) {
        return None;
    }
    let name = m("testText", &[("text", json!(meta["name"].as_str().unwrap_or("")))]);
    let model = model_name(&value, &value);
    let differenced = value["difference"].as_f64()? + value["seasonalDifference"].as_f64()? > 0.0;
    let actual = |row: usize| data.get(row.checked_sub(first + 1)?).and_then(Value::as_f64);

    let mut tables = Vec::new();
    tables.extend(models_table(&value));
    let estimates = list(&value["estimates"]);
    if !estimates.is_empty() {
        tables.push(table(
            m("ariEstimates", &[("model", model.clone())]),
            &[(p("ariTerm"), "text"), (p("ariCoef"), "sig6"), (p("ariSe"), "sig6"), (p("ariT"), "fixed2"), (p("ariP"), "p")],
            estimates
                .iter()
                .map(|row| {
                    let optional = |key: &str| row.get(key).cloned().unwrap_or(Value::Null);
                    vec![term_name(row, differenced), row["estimate"].clone(), optional("se"), optional("t"), optional("p")]
                })
                .collect(),
        ));
    }
    let mut fit = vec![
        vec![p("ariValues"), value["n"].clone()],
        vec![p("ariUsed"), value["used"].clone()],
        vec![p("ariSs"), value["ss"].clone()],
        vec![p("ariDf"), value["df"].clone()],
        vec![p("ariMs"), value["ms"].clone()],
        vec![p("ariSigma"), value["sigma"].clone()],
    ];
    if value["logLikelihood"].is_number() {
        fit.push(vec![p("ariLogLikelihood"), value["logLikelihood"].clone()]);
        for (word, key) in [("AIC", "aic"), ("AICc", "aicc"), ("BIC", "bic")] {
            fit.push(vec![json!(word), value[key].clone()]);
        }
    }
    tables.push(table(p("ariFit"), &[(p("ariItem"), "text"), (p("ariValue"), "sig6")], fit));
    let checks = list(&value["ljungBox"]);
    if !checks.is_empty() {
        tables.push(table(
            p("ariBox"),
            &[(p("ariLag"), "count"), (p("ariChiSquare"), "fixed2"), (p("ariFreedom"), "count"), (p("ariP"), "p")],
            checks.iter().map(|row| vec![row["lag"].clone(), row["q"].clone(), row["df"].clone(), row["p"].clone()]).collect(),
        ));
    }
    let correlations = list(&value["correlations"]);
    let size = correlations.len().min(estimates.len());
    if size > 1 {
        let names: Vec<Value> = estimates.iter().map(|row| term_name(row, differenced)).collect();
        let width = size - 1;
        let mut columns = vec![(p("ariTerm"), "text")];
        columns.extend(names.iter().take(width).map(|name| (name.clone(), "fixed3")));
        let rows = (1..=width)
            .map(|i| {
                let mut row = vec![names[i].clone()];
                row.extend((0..width).map(|j| correlations[i].get(j).cloned().unwrap_or(Value::Null)));
                row
            })
            .collect();
        tables.push(table(p("ariCorrelations"), &columns, rows));
    }
    let forecasts = list(&value["forecasts"]);
    if !forecasts.is_empty() {
        let known = forecasts.iter().any(|f| f["period"].as_u64().is_some_and(|row| actual(row as usize).is_some()));
        let mut columns = vec![(p("ariPeriod"), "count"), (p("ariForecast"), "stat"), (p("ariLower"), "stat"), (p("ariUpper"), "stat")];
        if known {
            columns.push((p("ariActual"), "data"));
        }
        let rows = forecasts
            .iter()
            .map(|f| {
                let mut row = vec![f["period"].clone(), f["forecast"].clone(), f["lower"].clone(), f["upper"].clone()];
                if known {
                    row.push(json!(f["period"].as_u64().and_then(|at| actual(at as usize))));
                }
                row
            })
            .collect();
        let level = num("percent", value["confidence"].as_f64().unwrap_or(0.95));
        tables.push(table(m("ariForecasts", &[("origin", count(&value["origin"])), ("level", level)]), &columns, rows));
    }
    tables.push(table(
        p("ariPeriods"),
        &[(p("ariPeriod"), "count"), (name.clone(), "data"), (p("ariFitted"), "stat"), (p("ariResidual"), "stat")],
        (0..n).map(|i| vec![json!(first + i + 1), data[i].clone(), fits[i].clone(), residuals[i].clone()]).collect(),
    ));

    // The data, the one-step fits and the forecasts with their limits.
    let xs: Vec<Value> = (1..=n).map(|t| json!(first + t)).collect();
    let mut series = vec![
        json!({ "name": name.clone(), "xs": xs, "ys": data, "color": 0 }),
        json!({ "name": p("ariFitsLine"), "xs": xs, "ys": fits, "dashed": true, "color": 1 }),
    ];
    if !forecasts.is_empty() {
        let periods: Vec<Value> = forecasts.iter().map(|f| f["period"].clone()).collect();
        let column = |key: &str| forecasts.iter().map(|f| f[key].clone()).collect::<Vec<_>>();
        series.push(json!({ "name": p("ariForecastsLine"), "xs": periods, "ys": column("forecast"), "color": 2 }));
        series.push(json!({ "name": p("ariLowerLine"), "xs": periods, "ys": column("lower"), "dashed": true, "color": 3 }));
        series.push(json!({ "name": p("ariUpperLine"), "xs": periods, "ys": column("upper"), "dashed": true, "color": 3 }));
    }
    let mut curves = vec![json!({
        "title": m("ariPlotTitle", &[("model", model), ("name", name.clone())]),
        "xTitle": p("ariPeriod"),
        "yTitle": name.clone(),
        "series": series,
        "marks": [],
        "fitY": true,
        "key": p("ariPlotKey"),
    })];
    let mut histograms = Vec::new();
    if meta["residuals"] != json!(false) {
        let (plots, bars) = residual_plots(&value);
        curves.extend(plots);
        histograms = bars;
    }
    let mut correlograms = Vec::new();
    for (title, y_title, key, rows, field) in [
        ("ariAcfTitle", "cgAcfAxis", "cgAcfKey", list(&value["acf"]), "r"),
        ("ariPacfTitle", "cgPacfAxis", "cgPacfKey", list(&value["pacf"]["rows"]), "phi"),
    ] {
        if rows.is_empty() {
            continue;
        }
        let limit = |row: &Value| if field == "r" { row["limit"].clone() } else { value["pacf"]["limit"].clone() };
        correlograms.push(json!({
            "title": p(title),
            "xTitle": p("cgLagAxis"),
            "yTitle": p(y_title),
            "key": p(key),
            "limitLine": p("cgLimitLine"),
            "lags": rows.iter().map(|r| r["lag"].clone()).collect::<Vec<_>>(),
            "values": rows.iter().map(|r| r[field].clone()).collect::<Vec<_>>(),
            "limits": rows.iter().map(limit).collect::<Vec<_>>(),
        }));
    }

    let best = value["models"].is_array();
    let (plain, details) = arima_story(&name, &value, &actual);
    let mut words = vec![
        ("ariTermModel", "glossaryAriModel"),
        ("ariTermAr", "glossaryAriAr"),
        ("ariTermMa", "glossaryAriMa"),
        ("ariTermBox", "glossaryAriBox"),
    ];
    if value["method"] == json!("likelihood") {
        words.push(("ariTermCriteria", "glossaryAriCriteria"));
    }
    let result = json!({
        "kind": "test",
        "command": if best { "stat.time-series.best-arima" } else { "stat.time-series.arima" },
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"].as_u64().unwrap_or(2),
        "tables": tables,
        "curves": curves,
        "correlograms": correlograms,
        "histograms": histograms,
        "readings": arima_readings(&value),
        "glossary": glossary(&words),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
