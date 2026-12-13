"""
Reference values for StatLab's distribution functions (crates/statlab-core/src/distributions.rs).

Each value is computed with mpmath at 40 significant digits, from the
definitions (incomplete gamma and beta functions, exact sums for the discrete
distributions), and must agree with SciPy to 1e-12 before it is written.
The output is src/data/references/distributions.json, which the tests read.

Run from the repository root, outside the app's own dependencies:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/distributions.py > src/data/references/distributions.json
"""
import json, sys
import mpmath as mp
from scipy import stats, special
mp.mp.dps = 40

def ncdf(x, m=0, s=1): return mp.ncdf(x, m, s)
def npdf(x, m=0, s=1): return mp.npdf(x, m, s)
def ninv(p, m=0, s=1): return m + s * mp.sqrt(2) * mp.erfinv(2 * mp.mpf(p) - 1)
def tcdf(x, df):
    x, df = mp.mpf(x), mp.mpf(df)
    tail = mp.betainc(df / 2, mp.mpf(1) / 2, 0, df / (df + x * x), regularized=True) / 2
    return 1 - tail if x > 0 else tail
def tpdf(x, df):
    x, df = mp.mpf(x), mp.mpf(df)
    return mp.gamma((df + 1) / 2) / (mp.sqrt(df * mp.pi) * mp.gamma(df / 2)) * (1 + x * x / df) ** (-(df + 1) / 2)
def ccdf(x, df): return mp.gammainc(mp.mpf(df) / 2, 0, mp.mpf(x) / 2, regularized=True)
def cpdf(x, df):
    x, k = mp.mpf(x), mp.mpf(df)
    return x ** (k / 2 - 1) * mp.exp(-x / 2) / (2 ** (k / 2) * mp.gamma(k / 2))
def fcdf(x, a, b):
    x, a, b = mp.mpf(x), mp.mpf(a), mp.mpf(b)
    return mp.betainc(a / 2, b / 2, 0, a * x / (a * x + b), regularized=True)
def fpdf(x, a, b):
    x, a, b = mp.mpf(x), mp.mpf(a), mp.mpf(b)
    return mp.sqrt((a * x) ** a * b ** b / (a * x + b) ** (a + b)) / (x * mp.beta(a / 2, b / 2))
def inv(cdf, p, lo, hi, *args):
    return mp.findroot(lambda x: cdf(x, *args) - mp.mpf(p), (mp.mpf(lo), mp.mpf(hi)), solver='anderson', tol=mp.mpf(10) ** -35)
def bpdf(k, n, p): return mp.binomial(n, k) * mp.mpf(p) ** k * (1 - mp.mpf(p)) ** (n - k)
def bcdf(k, n, p): return mp.fsum(bpdf(i, n, p) for i in range(0, k + 1))
def ppdf(k, m): return mp.exp(-mp.mpf(m)) * mp.mpf(m) ** k / mp.factorial(k)
def pcdf(k, m): return mp.fsum(ppdf(i, m) for i in range(0, k + 1))
def lncdf(x, mu, sigma, theta=0): return ncdf((mp.log(mp.mpf(x) - theta) - mu) / mp.mpf(sigma))
def lnpdf(x, mu, sigma, theta=0):
    y = mp.mpf(x) - theta
    return npdf((mp.log(y) - mu) / mp.mpf(sigma)) / (mp.mpf(sigma) * y)
def lninv(p, mu, sigma, theta=0): return theta + mp.exp(mu + sigma * ninv(p))
def ecdf(x, scale, theta=0): return -mp.expm1(-(mp.mpf(x) - theta) / mp.mpf(scale))
def epdf(x, scale, theta=0): return mp.exp(-(mp.mpf(x) - theta) / mp.mpf(scale)) / scale
def einv(p, scale, theta=0): return theta - scale * mp.log1p(-mp.mpf(p))
def wcdf(x, shape, scale, theta=0): return -mp.expm1(-((mp.mpf(x) - theta) / mp.mpf(scale)) ** shape)
def wpdf(x, shape, scale, theta=0):
    z = (mp.mpf(x) - theta) / mp.mpf(scale)
    return mp.mpf(shape) / scale * z ** (shape - 1) * mp.exp(-z ** shape)
def winv(p, shape, scale, theta=0): return theta + scale * (-mp.log1p(-mp.mpf(p))) ** (mp.mpf(1) / shape)
def gcdf(x, shape, scale, theta=0): return mp.gammainc(mp.mpf(shape), 0, (mp.mpf(x) - theta) / mp.mpf(scale), regularized=True)
def gpdf(x, shape, scale, theta=0):
    z, a = (mp.mpf(x) - theta) / mp.mpf(scale), mp.mpf(shape)
    return z ** (a - 1) * mp.exp(-z) / (mp.gamma(a) * scale)
def becdf(x, a, b): return mp.betainc(mp.mpf(a), mp.mpf(b), 0, mp.mpf(x), regularized=True)
def bepdf(x, a, b):
    x, a, b = mp.mpf(x), mp.mpf(a), mp.mpf(b)
    return x ** (a - 1) * (1 - x) ** (b - 1) / mp.beta(a, b)
def first_at_least(cdf, p):
    """The smallest whole k with cdf(k) >= p, for the discrete inverses."""
    k = 0
    while cdf(k) < mp.mpf(p): k += 1
    return k

cases = []
def add(name, args, value, check):
    v = float(value)
    c = float(check)
    rel = abs(v - c) / max(abs(v), 1e-300)
    assert rel < 1e-12, (name, args, v, c, rel)
    cases.append([name, args, v])

for x in [-6, -3, -1.96, 0, 0.5, 1.96, 3]: add('NORMCDF', [x], ncdf(x), stats.norm.cdf(x))
add('NORMCDF', [10.05, 10.01, 0.012], ncdf(10.05, 10.01, 0.012), stats.norm.cdf(10.05, 10.01, 0.012))
for x in [0, 1, -2.5]: add('NORMPDF', [x], npdf(x), stats.norm.pdf(x))
add('NORMPDF', [10, 9.5, 0.4], npdf(10, 9.5, 0.4), stats.norm.pdf(10, 9.5, 0.4))
for p in [1e-9, 0.00135, 0.025, 0.5, 0.95, 0.975, 0.999, 0.999999]: add('NORMINV', [p], ninv(p), stats.norm.ppf(p))
add('NORMINV', [0.9, 50, 2.5], ninv(0.9, 50, 2.5), stats.norm.ppf(0.9, 50, 2.5))

for x, df in [(2, 5), (-1.5, 3), (0.5, 30), (2.5, 1), (1, 100), (-4, 2.5)]: add('TCDF', [x, df], tcdf(x, df), stats.t.cdf(x, df))
for x, df in [(0, 10), (1.5, 4), (-2, 1)]: add('TPDF', [x, df], tpdf(x, df), stats.t.pdf(x, df))
for p, df in [(0.975, 1), (0.975, 10), (0.95, 5), (0.995, 20), (0.025, 4), (0.999, 2.5), (0.6, 7)]:
    v = mp.findroot(lambda x: tcdf(x, df) - mp.mpf(p), stats.t.ppf(p, df), tol=mp.mpf(10) ** -35)
    add('TINV', [p, df], v, stats.t.ppf(p, df))

for x, df in [(3.84, 1), (18.307, 10), (0.5, 2), (100, 80), (0.001, 3), (7, 4.5)]: add('CHISQCDF', [x, df], ccdf(x, df), stats.chi2.cdf(x, df))
for x, df in [(2, 3), (1, 1), (10, 12)]: add('CHISQPDF', [x, df], cpdf(x, df), stats.chi2.pdf(x, df))
for p, df in [(0.95, 1), (0.95, 10), (0.05, 10), (0.99, 50), (0.001, 2), (0.5, 0.5), (0.975, 24)]:
    v = mp.findroot(lambda x: ccdf(x, df) - mp.mpf(p), stats.chi2.ppf(p, df), tol=mp.mpf(10) ** -35)
    add('CHISQINV', [p, df], v, stats.chi2.ppf(p, df))

for x, a, b in [(3.708, 3, 10), (1, 1, 1), (0.5, 5, 20), (4.5, 2, 7), (2, 12, 3.5)]: add('FCDF', [x, a, b], fcdf(x, a, b), stats.f.cdf(x, a, b))
for x, a, b in [(1, 5, 10), (0.3, 2, 2), (2.5, 8, 30)]: add('FPDF', [x, a, b], fpdf(x, a, b), stats.f.pdf(x, a, b))
for p, a, b in [(0.95, 3, 10), (0.99, 5, 20), (0.05, 4, 12), (0.5, 1, 1), (0.975, 2, 60)]:
    v = mp.findroot(lambda x: fcdf(x, a, b) - mp.mpf(p), stats.f.ppf(p, a, b), tol=mp.mpf(10) ** -35)
    add('FINV', [p, a, b], v, stats.f.ppf(p, a, b))

for k, n, p in [(2, 10, 0.1), (0, 20, 0.05), (15, 50, 0.3)]: add('BINOMPDF', [k, n, p], bpdf(k, n, p), stats.binom.pmf(k, n, p))
for k, n, p in [(2, 10, 0.1), (5, 50, 0.08), (30, 100, 0.3), (0, 20, 0.05)]: add('BINOMCDF', [k, n, p], bcdf(k, n, p), stats.binom.cdf(k, n, p))
for k, m in [(3, 2), (0, 0.5), (12, 12.5)]: add('POISSONPDF', [k, m], ppdf(k, m), stats.poisson.pmf(k, m))
for k, m in [(3, 2), (10, 12.5), (0, 4), (40, 30)]: add('POISSONCDF', [k, m], pcdf(k, m), stats.poisson.cdf(k, m))

for x, m, s_ in [(2, 0, 1), (0.25, 0, 0.5), (150, 4.5, 0.6), (20, 2, 0.25)]: add('LOGNORMCDF', [x, m, s_], lncdf(x, m, s_), stats.lognorm.cdf(x, s_, scale=mp.e ** m))
add('LOGNORMCDF', [12, 1, 0.8, 5], lncdf(12, 1, 0.8, 5), stats.lognorm.cdf(12, 0.8, loc=5, scale=float(mp.e)))
for x, m, s_ in [(1, 0, 1), (150, 4.5, 0.6)]: add('LOGNORMPDF', [x, m, s_], lnpdf(x, m, s_), stats.lognorm.pdf(x, s_, scale=float(mp.exp(m))))
add('LOGNORMPDF', [12, 1, 0.8, 5], lnpdf(12, 1, 0.8, 5), stats.lognorm.pdf(12, 0.8, loc=5, scale=float(mp.e)))
for p, m, s_ in [(0.5, 0, 1), (0.001, 4.5, 0.6), (0.99, 2, 0.25)]: add('LOGNORMINV', [p, m, s_], lninv(p, m, s_), stats.lognorm.ppf(p, s_, scale=float(mp.exp(m))))
add('LOGNORMINV', [0.9, 1, 0.8, 5], lninv(0.9, 1, 0.8, 5), stats.lognorm.ppf(0.9, 0.8, loc=5, scale=float(mp.e)))

for x, b in [(1, 1), (0.001, 2), (250, 100), (40, 3.5)]: add('EXPONCDF', [x, b], ecdf(x, b), stats.expon.cdf(x, scale=b))
add('EXPONCDF', [7, 2, 4], ecdf(7, 2, 4), stats.expon.cdf(7, loc=4, scale=2))
for x, b in [(1, 1), (250, 100)]: add('EXPONPDF', [x, b], epdf(x, b), stats.expon.pdf(x, scale=b))
add('EXPONPDF', [7, 2, 4], epdf(7, 2, 4), stats.expon.pdf(7, loc=4, scale=2))
for p, b in [(0.5, 1), (1e-6, 100), (0.999, 3.5)]: add('EXPONINV', [p, b], einv(p, b), stats.expon.ppf(p, scale=b))
add('EXPONINV', [0.25, 2, 4], einv(0.25, 2, 4), stats.expon.ppf(0.25, loc=4, scale=2))

for x, k, l in [(1, 1, 1), (900, 2.5, 1000), (0.2, 0.7, 3), (5.1, 12, 5)]: add('WEIBULLCDF', [x, k, l], wcdf(x, k, l), stats.weibull_min.cdf(x, k, scale=l))
add('WEIBULLCDF', [30, 1.8, 20, 10], wcdf(30, 1.8, 20, 10), stats.weibull_min.cdf(30, 1.8, loc=10, scale=20))
for x, k, l in [(900, 2.5, 1000), (0.2, 0.7, 3)]: add('WEIBULLPDF', [x, k, l], wpdf(x, k, l), stats.weibull_min.pdf(x, k, scale=l))
add('WEIBULLPDF', [30, 1.8, 20, 10], wpdf(30, 1.8, 20, 10), stats.weibull_min.pdf(30, 1.8, loc=10, scale=20))
for p, k, l in [(0.1, 2.5, 1000), (0.632, 1, 1), (0.999, 0.7, 3)]: add('WEIBULLINV', [p, k, l], winv(p, k, l), stats.weibull_min.ppf(p, k, scale=l))
add('WEIBULLINV', [0.5, 1.8, 20, 10], winv(0.5, 1.8, 20, 10), stats.weibull_min.ppf(0.5, 1.8, loc=10, scale=20))

for x, a, sc in [(2, 2, 1), (0.01, 0.5, 2), (150, 30, 4), (3, 1, 1.5)]: add('GAMMACDF', [x, a, sc], gcdf(x, a, sc), stats.gamma.cdf(x, a, scale=sc))
add('GAMMACDF', [12, 3, 2, 5], gcdf(12, 3, 2, 5), stats.gamma.cdf(12, 3, loc=5, scale=2))
for x, a, sc in [(2, 2, 1), (150, 30, 4)]: add('GAMMAPDF', [x, a, sc], gpdf(x, a, sc), stats.gamma.pdf(x, a, scale=sc))
add('GAMMAPDF', [12, 3, 2, 5], gpdf(12, 3, 2, 5), stats.gamma.pdf(12, 3, loc=5, scale=2))
for p, a, sc in [(0.5, 2, 1), (0.001, 0.5, 2), (0.99, 30, 4), (0.95, 1, 1.5)]:
    v = mp.findroot(lambda x: gcdf(x, a, sc) - mp.mpf(p), stats.gamma.ppf(p, a, scale=sc), tol=mp.mpf(10) ** -35)
    add('GAMMAINV', [p, a, sc], v, stats.gamma.ppf(p, a, scale=sc))
add('GAMMAINV', [0.25, 3, 2, 5], 5 + mp.findroot(lambda x: gcdf(x, 3, 2) - mp.mpf(0.25), 3.4, tol=mp.mpf(10) ** -35), stats.gamma.ppf(0.25, 3, loc=5, scale=2))

for x, a, b in [(0.3, 2, 5), (0.5, 0.5, 0.5), (0.99, 8, 1.5), (0.001, 1, 3)]: add('BETACDF', [x, a, b], becdf(x, a, b), stats.beta.cdf(x, a, b))
for x, a, b in [(0.3, 2, 5), (0.25, 0.5, 0.5)]: add('BETAPDF', [x, a, b], bepdf(x, a, b), stats.beta.pdf(x, a, b))
for p, a, b in [(0.5, 2, 5), (0.05, 0.5, 0.5), (0.999, 8, 1.5), (0.01, 1, 3)]:
    v = mp.findroot(lambda x: becdf(x, a, b) - mp.mpf(p), (mp.mpf(0), mp.mpf(1)), solver='anderson', tol=mp.mpf(10) ** -35)
    add('BETAINV', [p, a, b], v, stats.beta.ppf(p, a, b))

for x, lo, hi in [(0.25, 0, 1), (7.5, 5, 15)]: add('UNIFCDF', [x, lo, hi], (mp.mpf(x) - lo) / (mp.mpf(hi) - lo), stats.uniform.cdf(x, lo, hi - lo))
add('UNIFPDF', [7.5, 5, 15], mp.mpf(1) / 10, stats.uniform.pdf(7.5, 5, 10))
add('UNIFINV', [0.3, 5, 15], 5 + mp.mpf('0.3') * 10, stats.uniform.ppf(0.3, 5, 10))

for p, n, q in [(0.5, 10, 0.3), (0.95, 50, 0.08), (0.001, 100, 0.4), (0.99, 20, 0.05)]:
    add('BINOMINV', [p, n, q], first_at_least(lambda k: bcdf(k, n, q), p), stats.binom.ppf(p, n, q))
for p, m in [(0.5, 4), (0.95, 2.5), (0.001, 30), (0.999, 0.1)]:
    add('POISSONINV', [p, m], first_at_least(lambda k: pcdf(k, m), p), stats.poisson.ppf(p, m))

import scipy
source = f"mpmath {mp.__version__} at {mp.mp.dps} digits, checked against SciPy {scipy.__version__} to 1e-12"
lines = ",\n".join("    " + json.dumps(case) for case in cases)
sys.stdout.write('{\n  "source": %s,\n  "generator": "scripts/references/distributions.py",\n  "cases": [\n%s\n  ]\n}\n' % (json.dumps(source), lines))
