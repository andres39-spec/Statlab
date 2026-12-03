"""
Reference values for StatLab's distribution functions (src/data/distributions.ts).

Each value is computed with mpmath at 40 significant digits, from the
definitions (incomplete gamma and beta functions, exact sums for the discrete
distributions), and must agree with SciPy to 1e-12 before it is written.
The output is src/data/references/distributions.json, which the tests read.

Run from the repository root, outside the app's own dependencies:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install mpmath scipy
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

import scipy
source = f"mpmath {mp.__version__} at {mp.mp.dps} digits, checked against SciPy {scipy.__version__} to 1e-12"
lines = ",\n".join("    " + json.dumps(case) for case in cases)
sys.stdout.write('{\n  "source": %s,\n  "generator": "scripts/references/distributions.py",\n  "cases": [\n%s\n  ]\n}\n' % (json.dumps(source), lines))
