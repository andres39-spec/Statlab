"""Reference values for the augmented Dickey-Fuller test (P11), worked out by mpmath at 60 digits.

The regression of each change on the level before it, the lagged changes and the terms asked for (no
constant, a constant, a trend, a quadratic trend with t counted from the first value) is solved by
its normal equations at 60 digits from the doubles themselves; the number of lagged changes is chosen
by AIC or BIC on the rows every number shares, or by the last one's t test from the most down. The
critical values and the p-value take MacKinnon's published response surfaces:

- J. G. MacKinnon, "Critical Values for Cointegration Tests", Queen's Economics Department Working
  Paper 1227 (2010), table 2, for one variable: b0 + b1/T + b2/T^2 + b3/T^3 at 1, 5 and 10%.
- J. G. MacKinnon, "Approximate Asymptotic Distribution Functions for Unit-Root and Cointegration
  Tests", Journal of Business & Economic Statistics 12 (1994), tables 3 and 4.

Every case is also run through statsmodels' `adfuller`, which carries the same surfaces: its
statistic, its number of lags, its p-value and its critical values must agree with these.

Run from the repository root:

    python3 scripts/references/dickeyFuller.py > src/analyses/references/dickey-fuller.json
"""
import json, math, os, random, sys, warnings

import mpmath as mpm
from statsmodels.tsa.stattools import adfuller

# The referee runs each script from elsewhere, so the module beside this one is found by its folder.
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arima import BRIGHTENER, COFFEE, SERIES_G, TANK

mpm.mp.dps = 60
mpf = mpm.mpf

CRITICAL = {
    'none': [[-2.56574, -2.2358, -3.627, 0], [-1.94100, -0.2686, -3.365, 31.223], [-1.61682, 0.2656, -2.714, 25.364]],
    'constant': [[-3.43035, -6.5393, -16.786, -79.433], [-2.86154, -2.8903, -4.234, -40.040], [-2.56677, -1.5384, -2.809, 0]],
    'trend': [[-3.95877, -9.0531, -28.428, -134.155], [-3.41049, -4.3904, -9.036, -45.374], [-3.12705, -2.5856, -3.925, -22.380]],
    'quadratic': [[-4.37113, -11.5882, -35.819, -334.047], [-3.83239, -5.9057, -12.490, -118.284], [-3.55326, -3.6596, -5.293, -63.559]],
}
# The statistic where the two surfaces meet, their ends, and their coefficients.
SURFACE = {
    'none': (-1.04, -19.04, math.inf, [0.6344, 1.2378, 3.2496e-2], [0.4797, 9.3557e-1, -0.6999e-1, 3.3066e-2]),
    'constant': (-1.61, -18.83, 2.74, [2.1659, 1.4412, 3.8269e-2], [1.7339, 9.3202e-1, -1.2745e-1, -1.0368e-2]),
    'trend': (-2.89, -16.18, 0.7, [3.2512, 1.6047, 4.9588e-2], [2.5261, 6.1654e-1, -3.7956e-1, -6.0285e-2]),
    'quadratic': (-3.21, -17.17, 0.54, [4.0003, 1.658, 4.8288e-2], [3.0778, 4.9529e-1, -4.1477e-1, -5.9359e-2]),
}
TERMS = {'none': ('n', 0), 'constant': ('c', 1), 'trend': ('ct', 2), 'quadratic': ('ctt', 3)}


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def two_sided(t, df):
    return mpm.betainc(mpf(df) / 2, mpf(1) / 2, 0, df / (df + t * t), regularized=True)


def regress(y, k, start, count):
    """The regression over rows start..n-1: coefficients, standard errors, RSS and its freedom."""
    change = [None] + [b - a for a, b in zip(y, y[1:])]
    X, z = [], []
    for t in range(start, len(y)):
        X.append([mpf(t + 1) ** i for i in range(count)] + [y[t - 1]] + [change[t - j] for j in range(1, k + 1)])
        z.append(change[t])
    p = count + 1 + k
    A = mpm.matrix(p, p)
    b = mpm.matrix(p, 1)
    for i in range(p):
        for j in range(p):
            A[i, j] = mpm.fsum(r[i] * r[j] for r in X)
        b[i] = mpm.fsum(r[i] * v for r, v in zip(X, z))
    inverse = A ** -1
    beta = inverse * b
    rss = mpm.fsum((v - mpm.fsum(r[i] * beta[i] for i in range(p))) ** 2 for r, v in zip(X, z))
    df = len(X) - p
    s2 = rss / df
    return list(beta), [mpm.sqrt(s2 * inverse[i, i]) for i in range(p)], rss, df


def number(x):
    x = float(x)
    return x if math.isfinite(x) else None


def test(values, terms='constant', choice='aic', lags=None, difference=0, alpha=0.05):
    first = next(i for i, v in enumerate(values) if v is not None)
    last = max(i for i, v in enumerate(values) if v is not None)
    y = [mpf(v) for v in values[first:last + 1]]
    for _ in range(difference):
        y = [b - a for a, b in zip(y, y[1:])]
    # The work is on values near 1; the terms' coefficients go back into the column's units.
    size = max(abs(v) for v in y)
    y = [v / size for v in y]
    n = len(y)
    letter, count = TERMS[terms]
    top = lags
    if top is None:
        top = min(math.floor(12 * (n / 100) ** 0.25), n // 2 - 3)
        while top > 0 and n - 1 - top - (count + 1 + top) < 2:
            top -= 1
    table, k = [], top
    if choice != 'given':
        for j in range(top + 1):
            m = n - 1 - top
            _, _, rss, _ = regress(y, j, top + 1, count)
            c = count + 1 + j
            base = m * mpm.log(rss / m) + 2 * m * mpm.log(size) + m * (1 + mpm.log(2 * mpm.pi))
            beta, se, _, df = regress(y, j, j + 1, count)
            t = beta[-1] / se[-1] if j else None
            table.append({'lags': j, 'aic': base + 2 * (c + 1), 'bic': base + (c + 1) * mpm.log(m), 'tau': beta[count] / se[count],
                          'used': n - 1 - j, 't': t, 'p': two_sided(t, df) if j else None})
        if choice == 't':
            k = next((r['lags'] for r in reversed(table) if r['p'] is not None and r['p'] < 0.05), 0)
        else:
            k = min(table, key=lambda r: r[choice])['lags']
    beta, se, rss, df = regress(y, k, k + 1, count)
    used = n - 1 - k
    tau = beta[count] / se[count]
    star, least, most, small, large = SURFACE[terms]
    at = min(max(tau, least), most)
    p = mpm.ncdf(mpm.polyval((small if at <= star else large)[::-1], at))
    critical = [float(mpm.polyval(c[::-1], mpf(1) / used)) for c in CRITICAL[terms]]
    units = [size] * count + [mpf(1)] * (1 + k)
    out = {'n': n, 'most': top, 'lags': k, 'used': used, 'df': df, 'sigma': number(mpm.sqrt(rss / df) * size), 'tau': number(tau), 'p': number(p),
           'bound': 'less' if tau < least else 'more' if tau > most else None, 'critical': critical,
           'estimates': [number(b * u) for b, u in zip(beta, units)], 'se': [number(s * u) for s, u in zip(se, units)],
           't': [number(b / s) for b, s in zip(beta, se)],
           'table': [{key: None if v is None else v if isinstance(v, int) else number(v) for key, v in r.items()} for r in table]}
    with warnings.catch_warnings():
        warnings.simplefilter('ignore')
        if choice in ('aic', 'bic'):
            got = adfuller([float(v) for v in y], maxlag=top, regression=letter, autolag=choice.upper())
        else:
            got = adfuller([float(v) for v in y], maxlag=k, regression=letter, autolag=None)
    check(abs(got[0] - out['tau']) < 1e-5 * max(1, abs(out['tau'])), f'statsmodels gives tau {got[0]} against {out["tau"]}')
    check(got[2] == k, f'statsmodels takes {got[2]} lags against {k}')
    if out['bound'] is None:
        check(abs(got[1] - out['p']) < 1e-5, f'statsmodels gives p {got[1]} against {out["p"]}')
    check(all(abs(got[4][name] - v) < 1e-9 for name, v in zip(('1%', '5%', '10%'), critical)), 'the critical values')
    return out


def main():
    cases = []

    def case(name, **settings):
        cases.append({'name': name, 'input': settings, 'output': test(**settings)})
        print(name, cases[-1]['output']['lags'], cases[-1]['output']['tau'], cases[-1]['output']['p'], file=sys.stderr, flush=True)

    case('The Learn article: quench tank', values=TANK)
    case('The Learn article: quench tank with a trend', values=TANK, terms='trend')
    case('The Learn article: quench tank, one difference', values=TANK, difference=1)
    case('The Learn article: up to 4 lagged changes', values=TANK, lags=4)
    case('One lagged change given', values=TANK, choice='given', lags=1, alpha=0.1)
    case('No lagged change', values=TANK, choice='given', lags=0, terms='none')
    case('The brightener', values=BRIGHTENER)
    case('The brightener by BIC with a quadratic trend', values=BRIGHTENER, choice='bic', terms='quadratic')
    case('The brightener by the last t test', values=BRIGHTENER, choice='t')
    logs = [math.log(v) for v in SERIES_G]
    case('Airline passengers in logarithms with a trend', values=logs, terms='trend')
    case('Airline passengers in logarithms, differenced', values=logs, difference=1, choice='t', alpha=0.01)
    case('The coffee roastery', values=COFFEE, terms='trend', choice='bic')
    case('Empty cells at both ends', values=[None] + TANK[:30] + [None, None], choice='bic')
    case('A billion off', values=[1e9 + v for v in TANK])
    case('A billion off with a trend', values=[1e9 + v for v in TANK], terms='trend', lags=3)
    case('Near 1e150', values=[v * 1e150 for v in BRIGHTENER], choice='bic')
    case('Near 1e-150', values=[v * 1e-150 for v in BRIGHTENER], choice='t', terms='none')
    case('The fewest values', values=[3.1, 4.0, 2.2, 5.3, 3.3, 4.4, 3.9, 2.7, 3.6, 4.1])
    case('Two differences', values=COFFEE, difference=2, terms='none')
    rng = random.Random(1979)
    case('Growing without end', values=[round(1.2 ** t + rng.gauss(0, 0.1), 3) for t in range(40)], choice='bic')
    case('Swinging back at once', values=[round((-1) ** t * 5 + rng.gauss(0, 0.05), 3) for t in range(60)], choice='given', lags=0)
    for i in range(12):
        n, phi = rng.randint(12, 140), rng.choice([0.5, 0.8, 0.95, 1.0, 1.0])
        x, y, slope = 0.0, [], rng.choice([0, 0, 0.05, -0.2])
        for t in range(n):
            x = phi * x + rng.gauss(0, 1)
            y.append(round(rng.choice([1, 1, 1]) * (x + slope * t + 30), 2))
        case(f'Random series {i + 1}', values=y, terms=rng.choice(list(TERMS)), choice=rng.choice(['aic', 'bic', 't']), alpha=rng.choice([0.01, 0.05, 0.1, 0.025]))
    json.dump({'source': 'scripts/references/dickeyFuller.py (mpmath at 60 digits, statsmodels as a check)', 'cases': cases}, sys.stdout, indent=1)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
