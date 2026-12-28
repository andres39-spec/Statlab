"""
Reference values for StatLab's Stat › Regression › Fit regression model
(crates/statlab-engine/src/fit_regression.rs), worked out with mpmath at 100
significant digits from the methods common quality software's help documents:

- The design matrix: a constant, then each term's columns in order. A
  continuous predictor is its values; its square, and a product of two
  predictors, the products of their values; a categorical predictor of k
  levels is k − 1 columns of (1, 0) indicators, its first level the
  reference; a term with categorical predictors has a column for each
  combination of their levels past the first (the first factor's level
  varying slowest), times the term's continuous values.
- Weights wᵢ > 0 (rows of weight 0 are left out): b = (XᵀWX)⁻¹XᵀWy. A column
  is aliased, and left out, when what is left of it after the columns kept
  before it is at most 1e-9 of its weighted spread about its mean (the
  constant's: its weighted length), as statlab-core's least_squares decides.
- SE(bⱼ) = √(MSE·[(XᵀWX)⁻¹]ⱼⱼ), t and its two-sided p on n − p degrees of
  freedom (p the coefficients kept, the constant among them); each column's
  VIF = [(XᵀWX)⁻¹]ⱼⱼ·Σwᵢ(xᵢⱼ − x̄ⱼ)².
- S = √MSE, R² = 1 − SSE/SST, R²(adj) = 1 − MSE/(SST/(n − 1)),
  PRESS = Σwᵢ(eᵢ/(1 − hᵢ))² with hᵢ = wᵢxᵢᵀ(XᵀWX)⁻¹xᵢ (none when a leverage is
  1), R²(pred) = 1 − PRESS/SST; −2 ln L = n ln(SSE/n) + n + n ln 2π − Σ ln wᵢ,
  AICc = −2 ln L + 2(p + 1) + 2(p + 1)(p + 2)/(n − p − 2) (none when
  n − p − 2 ≤ 0) and BIC = −2 ln L + (p + 1) ln n (none when SSE is 0).
- The analysis of variance: the regression's SS = SST − SSE on p − 1; each
  term's adjusted SS, the error the model would have without that term's
  columns less its own, on as many degrees of freedom as columns it keeps;
  F = MS/MSE; the error; and, when some rows share every predictor's value
  (m distinct settings, n − m > 0 and m − p > 0), the pure error
  Σwᵢ(yᵢ − ȳ_setting)² on n − m and the lack of fit SSE − SSPE on m − p,
  F = MS(lack of fit)/MS(pure error).
- An error sum of squares within (8ε)² of SST, ε = 2⁻⁵², is the doubles'
  rounding of an exact fit, and 0; likewise the pure error.
- The regression equation for each combination of the categorical
  predictors' levels (up to 64): the coefficients of each product of
  continuous predictors summed over the columns that apply there.
- Each row's fit, residual, leverage and standardized residual
  √wᵢ·eᵢ/(S√(1 − hᵢ)); unusual when |standardized| > 2 or
  hᵢ > min(3p/n, 0.99).
- Predictions at new settings x₀ (the rows with no response): the fit x₀ᵀb,
  SE = S√h₀ with h₀ = x₀ᵀ(XᵀWX)⁻¹x₀, the confidence interval fit ± t·SE and
  the prediction interval fit ± t·S√(1 + h₀) for one new value of weight 1,
  t the 1 − (1 − level)/2 quantile on n − p degrees of freedom; a setting is
  beyond the data when x₀ᵀ(XᵀX)⁻¹x₀ (unweighted) is above every row's
  xᵢᵀ(XᵀX)⁻¹xᵢ.

The checks: StatLab's own cure study (32 coated panels: hardness on catalyst
concentration, resin ratio, cure temperature and cure time), worked out again
in doubles by statsmodels (each coefficient's SE, T, P and VIF, S, R-sq,
R-sq(adj), R-sq(pred) from the leverages, the analysis of variance with its
lack of fit, the unusual observation's fit, residual and standardized
residual, AICc and BIC from the log-likelihood); and NIST StRD's certified
Longley fit, to 12 of its 15 digits.

Best subsets (Stat › Regression › Best subsets) fits every subset of the free predictors the
same way, keeps the best of each size by their error, and gives each Mallows' Cp from the error of
the model of every predictor; it reproduces Hald's cement as Montgomery, Peck and Vining (Table
10.1) and Draper and Smith (section 15.1) print every subset's R² and Cp.

The output is src/analyses/references/fit-regression.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/fitRegression.py > src/analyses/references/fit-regression.json
"""
import itertools, json, math, sys
import mpmath as mp
import numpy as np
import statsmodels.api as sm
from scipy import stats
from statsmodels.stats.outliers_influence import variance_inflation_factor

mp.mp.dps = 100
NIST = 'src/analyses/references/nist/regression'
ROUNDING = (8 * mp.mpf(2) ** -52) ** 2
ALIAS = mp.mpf('1e-9')
MOST_EQUATIONS = 64


def number(x):
    """A double for JSON, or None when it is past the doubles."""
    if x is None:
        return None
    v = float(x)
    return v if math.isfinite(v) else None


def t_sf(t, df):
    t, df = mp.mpf(t), mp.mpf(df)
    tail = mp.betainc(df / 2, mp.mpf(1) / 2, 0, df / (df + t * t), regularized=True) / 2
    return tail if t >= 0 else 1 - tail


def f_sf(f, d1, d2):
    f, d1, d2 = mp.mpf(f), mp.mpf(d1), mp.mpf(d2)
    return mp.betainc(d2 / 2, d1 / 2, 0, d2 / (d2 + d1 * f), regularized=True)


def t_quantile(q, df):
    """The t with an upper tail of q on df degrees of freedom, by the secant method from SciPy's."""
    from scipy import stats
    start = mp.mpf(float(stats.t.isf(float(q), float(df))))
    return mp.findroot(lambda t: t_sf(t, df) - q, (start, start * (1 + mp.mpf('1e-6'))), solver='secant', tol=mp.mpf(10) ** -90)


def new_row(inp, i, term, levels):
    """A design column's value at new setting i."""
    predict = inp['predict']
    c = len(inp['continuous'])
    v = mp.mpf(1)
    if term is None:
        return v
    factors = inp['terms'][term]
    for f in factors:
        if f < c:
            v *= mp.mpf(predict['continuous'][f][i])
    for f, level in zip([f for f in factors if f >= c], levels):
        if predict['categorical'][f - c][i] != level:
            return mp.mpf(0)
    return v


def design(inp, model):
    """The columns of the design matrix for the model's terms, each with its term and its categorical levels."""
    continuous = inp['continuous']
    categorical = inp['categorical']
    c = len(continuous)
    n = len(inp['y'])
    columns = [([mp.mpf(1)] * n, None, [])]
    for t in model:
        term = inp['terms'][t]
        cats = [f - c for f in term if f >= c]
        conts = [f for f in term if f < c]
        ranges = [range(1, len(categorical[k]['levels'])) for k in cats]
        for levels in itertools.product(*ranges):
            values = []
            for i in range(n):
                v = mp.mpf(1)
                for f in conts:
                    v *= mp.mpf(continuous[f][i])
                for k, level in zip(cats, levels):
                    v *= 1 if categorical[k]['codes'][i] == level else 0
                values.append(v)
            columns.append((values, t, list(levels)))
    return columns


def solve_fit(X, y, w, keep):
    """b, (XᵀWX)⁻¹ and the residuals on the kept columns."""
    n = len(y)
    if not keep:
        return [], None, [mp.mpf(v) for v in y]
    # Each column in units of a power of two near its size, so mpmath's LU sees no tiny pivot when
    # the columns are near 1e±200; then b and the inverse in the columns' own units.
    scale = [mp.mpf(2) ** -mp.mag(max(abs(v) for v in X[a])) for a in keep]
    A = mp.matrix([[mp.fsum(w[i] * X[a][i] * X[b][i] for i in range(n)) * sa * sb for b, sb in zip(keep, scale)] for a, sa in zip(keep, scale)])
    r = mp.matrix([mp.fsum(w[i] * X[a][i] * y[i] for i in range(n)) * sa for a, sa in zip(keep, scale)])
    inverse = A ** -1
    b = inverse * r
    k = len(keep)
    for a in range(k):
        b[a] *= scale[a]
        for c in range(k):
            inverse[a, c] *= scale[a] * scale[c]
    e = [mp.mpf(y[i]) - mp.fsum(b[k] * X[keep[k]][i] for k in range(len(keep))) for i in range(n)]
    return b, inverse, e


def wss(values, w):
    """Σw(v − v̄_w)²."""
    total = mp.fsum(w)
    mean = mp.fsum(wi * v for wi, v in zip(w, values)) / total
    return mp.fsum(wi * (v - mean) ** 2 for wi, v in zip(w, values))


def prepare(inp):
    """The rows of weight above 0, which every model is fitted to."""
    y_all = inp['y']
    weights = inp.get('weights')
    rows_all = inp.get('rows') or list(range(1, len(y_all) + 1))
    use = [i for i in range(len(y_all)) if weights is None or weights[i] > 0]
    sub = {
        'y': [y_all[i] for i in use],
        'continuous': [[col[i] for i in use] for col in inp['continuous']],
        'categorical': [{'levels': cat['levels'], 'codes': [cat['codes'][i] for i in use]} for cat in inp['categorical']],
        'terms': inp['terms'],
    }
    n = len(use)
    return {
        'sub': sub, 'rows': [rows_all[i] for i in use], 'n': n, 'y': [mp.mpf(v) for v in sub['y']],
        'w': [mp.mpf(1)] * n if weights is None else [mp.mpf(weights[i]) for i in use], 'inp': inp,
    }


def fit_model(D, model, full=True):
    """The model of these terms (by their places among the terms given): everything Fit regression
    model reports, or, when not full, what a step of the selection needs; None when it cannot be fitted."""
    inp, sub, n, y, w, rows = D['inp'], D['sub'], D['n'], D['y'], D['w'], D['rows']
    columns = design(sub, model)
    X = [col for col, _, _ in columns]
    P = len(columns)

    # Aliased columns, in order.
    keep = []
    aliased = []
    for j in range(P):
        size = mp.sqrt(mp.fsum(w)) if j == 0 else mp.sqrt(wss(X[j], w))
        if len(keep) >= n or size == 0:
            aliased.append(True)
            continue
        _, _, r = solve_fit(X, X[j], w, keep)
        left = mp.sqrt(mp.fsum(wi * v * v for wi, v in zip(w, r)))
        if left <= ALIAS * size:
            aliased.append(True)
            continue
        aliased.append(False)
        keep.append(j)
    p = len(keep)
    if (p <= 1 and model) or n <= p:
        return None
    b, inverse, e = solve_fit(X, y, w, keep)
    sse_raw = mp.fsum(wi * v * v for wi, v in zip(w, e))
    sst = wss(y, w)
    sse = mp.mpf(0) if sse_raw <= ROUNDING * sst else sse_raw
    df = n - p
    mse = sse / df
    s = mp.sqrt(mse)

    def line(df_, ss, f=None, pv=None):
        return {'df': df_, 'ss': number(ss), 'ms': number(ss / df_) if df_ > 0 and ss is not None else None, 'f': number(f), 'p': number(pv)}

    def test(df_, ss):
        if df_ == 0:
            return line(0, None)
        f = (ss / df_) / mse if mse > 0 else None
        return line(df_, ss, f, f_sf(f, df_, df) if f is not None else None)

    terms = []
    for t in model:
        own = [j for j in keep if columns[j][1] == t]
        if not own:
            terms.append(line(0, None))
            continue
        rest = [j for j in keep if columns[j][1] != t]
        _, _, er = solve_fit(X, y, w, rest)
        terms.append(test(len(own), mp.fsum(wi * v * v for wi, v in zip(w, er)) - sse_raw))

    # Leverages, PRESS and the information criteria.
    keptX = [[X[j][i] for j in keep] for i in range(n)]
    h = [w[i] * mp.fsum(keptX[i][a] * inverse[a, bb] * keptX[i][bb] for a in range(p) for bb in range(p)) for i in range(n)]
    fixed = any(1 - v <= mp.mpf('1e-12') for v in h)
    press = None if fixed else mp.mpf(0) if sse == 0 else mp.fsum(wi * (ei / (1 - hi)) ** 2 for wi, ei, hi in zip(w, e, h))
    if sse > 0:
        lnl2 = n * mp.log(sse / n) + n + n * mp.log(2 * mp.pi) - mp.fsum(mp.log(v) for v in w)
        aicc = lnl2 + 2 * (p + 1) + 2 * (p + 1) * (p + 2) / mp.mpf(n - p - 2) if n - p - 2 > 0 else None
        bic = lnl2 + (p + 1) * mp.log(n)
    else:
        aicc = bic = None
    summary = {
        's': number(s), 'rSquared': number(1 - sse / sst) if sst > 0 else None,
        'rSquaredAdj': number(1 - mse / (sst / (n - 1))) if sst > 0 else None,
        'rSquaredPred': number(1 - press / sst) if press is not None and sst > 0 else None,
        'aicc': number(aicc), 'bic': number(bic),
    }
    if not full:
        return {'p': p, 'sse': sse, 'tests': [line_['p'] for line_ in terms], **summary}

    coefficients = []
    for j, (col, term, levels) in enumerate(columns):
        entry = {'term': term, 'levels': levels}
        if aliased[j]:
            entry.update({'coef': None, 'se': None, 't': None, 'p': None, 'vif': None, 'aliased': True})
        else:
            k = keep.index(j)
            se = mp.sqrt(mse * inverse[k, k])
            t = b[k] / se if se > 0 else None
            vif = None if j == 0 else inverse[k, k] * wss(col, w)
            entry.update({'coef': number(b[k]), 'se': number(se), 't': number(t), 'p': number(2 * t_sf(abs(t), df)) if t is not None else None,
                          'vif': number(vif), 'aliased': False})
        coefficients.append(entry)

    ssr = sst - sse_raw
    regression = test(p - 1, ssr)

    # Lack of fit from rows that share every predictor's value.
    used = sorted({f for t in model for f in inp['terms'][t]})
    c = len(inp['continuous'])

    def key(i):
        return tuple(sub['continuous'][f][i] if f < c else sub['categorical'][f - c]['codes'][i] for f in used)

    settings = {}
    for i in range(n):
        settings.setdefault(key(i), []).append(i)
    m = len(settings)
    lack, pure = None, None
    if n - m > 0 and m - p > 0:
        sspe = mp.fsum(wss([y[i] for i in group], [w[i] for i in group]) for group in settings.values() if len(group) > 1)
        if sspe <= ROUNDING * sst:
            sspe = mp.mpf(0)
        sslof = max(sse - sspe, mp.mpf(0))
        mspe = sspe / (n - m)
        f = (sslof / (m - p)) / mspe if mspe > 0 else None
        lack = line(m - p, sslof, f, f_sf(f, m - p, n - m) if f is not None else None)
        pure = line(n - m, sspe)

    # The equations, one for each combination of the levels of the categorical predictors in the model.
    cats = inp['categorical']
    present = [g for g in range(len(cats)) if c + g in used]
    combos = 1
    for g in present:
        combos *= len(cats[g]['levels'])
    equations = []
    if combos <= MOST_EQUATIONS:
        for chosen in itertools.product(*[range(len(cats[g]['levels'])) for g in present]):
            levels = [None] * len(cats)
            for g, level in zip(present, chosen):
                levels[g] = level
            monomials = {}
            order = []
            for j, (col, term, lv) in enumerate(columns):
                factors = [] if term is None else inp['terms'][term]
                conts = sorted(f for f in factors if f < c)
                applies = all(levels[f - c] == level for f, level in zip([f for f in factors if f >= c], lv))
                mono = tuple(conts)
                if mono not in monomials:
                    monomials[mono] = mp.mpf(0)
                    order.append(mono)
                if applies and not aliased[j]:
                    monomials[mono] += b[keep.index(j)]
            equations.append({'levels': levels, 'terms': [{'monomial': list(mono), 'coef': number(monomials[mono])} for mono in order]})

    standardized = [number(mp.sqrt(wi) * ei / (s * mp.sqrt(1 - hi))) if s > 0 and 1 - hi > mp.mpf('1e-12') else None for wi, ei, hi in zip(w, e, h)]
    limit = min(3 * p / n, 0.99)
    unusual = []
    for i in range(n):
        large = standardized[i] is not None and abs(standardized[i]) > 2
        far = h[i] > limit
        if large or far:
            unusual.append({'row': rows[i], 'y': sub['y'][i], 'fit': number(y[i] - e[i]), 'residual': number(e[i]),
                            'standardized': standardized[i], 'largeResidual': large, 'unusualX': bool(far)})
    # Predictions at the new settings.
    predictions = None
    if inp.get('predict') is not None:
        predict = inp['predict']
        level = mp.mpf(inp.get('level', 0.95))
        tq = t_quantile((1 - level) / 2, df)
        _, plain, _ = solve_fit(X, [mp.mpf(0)] * n, [mp.mpf(1)] * n, keep)
        reach = [mp.fsum(keptX[i][a] * plain[a, bb] * keptX[i][bb] for a in range(p) for bb in range(p)) for i in range(n)]
        most = max(reach)
        count = len(predict['rows'])
        predictions = []
        for i in range(count):
            x0 = [new_row(inp, i, columns[j][1], columns[j][2]) for j in keep]
            h0 = mp.fsum(x0[a] * inverse[a, bb] * x0[bb] for a in range(p) for bb in range(p))
            r0 = mp.fsum(x0[a] * plain[a, bb] * x0[bb] for a in range(p) for bb in range(p))
            value = mp.fsum(b[a] * x0[a] for a in range(p))
            se = s * mp.sqrt(h0)
            wide = s * mp.sqrt(1 + h0)
            predictions.append({
                'row': predict['rows'][i], 'fit': number(value), 'se': number(se),
                'lower': number(value - tq * se), 'upper': number(value + tq * se),
                'piLower': number(value - tq * wide), 'piUpper': number(value + tq * wide),
                'beyond': bool(r0 > most * (1 + mp.mpf('1e-9'))),
            })
    out = {
        'n': n, 'rank': p, 'model': list(model), 'coefficients': coefficients,
        **{key_: summary[key_] for key_ in ('s', 'rSquared', 'rSquaredAdj', 'rSquaredPred')},
        'press': number(press), 'aicc': summary['aicc'], 'bic': summary['bic'],
        'regression': regression, 'terms': terms,
        'error': line(df, sse), 'lackOfFit': lack, 'pureError': pure,
        'total': {'df': n - 1, 'ss': number(sst), 'ms': None, 'f': None, 'p': None},
        'equations': equations,
        'fits': [number(yi - ei) for yi, ei in zip(y, e)], 'residuals': [number(v) for v in e],
        'standardized': standardized, 'leverage': [number(v) for v in h], 'unusual': unusual,
        'selection': None,
    }
    if predictions is not None:
        out['predictions'] = predictions
    return out


DEFAULT_ALPHAS = {'stepwise': (0.15, 0.15), 'forward': (0.25, None), 'backward': (None, 0.1), 'forwardAicc': (None, None), 'forwardBic': (None, None)}


# p-values this close are the same but for rounding: the first term in order enters, or leaves.
TIED = 1e-10


def select(D, selection):
    """The steps of the selection and the model it keeps.

    Stepwise starts from no term and, at each step, first removes the term in the model whose
    adjusted F test has the largest p-value when that is above α to remove, and otherwise adds the
    term not in it whose F test, in the model with it, has the smallest p-value when that is at most
    α to enter. Forward selection only adds, backward elimination starts from every term and only
    removes, and forward by AICc or BIC adds the term with the smallest p-value until none can enter,
    then keeps the step whose model has the smallest criterion. With the hierarchy, a square or
    product enters only when its predictors are in, and a predictor leaves only when no square or
    product of it is in. A p-value that cannot be worked out (no error left) decides nothing."""
    terms = D['inp']['terms']
    method = selection['method']
    enter, remove = DEFAULT_ALPHAS[method]
    alpha_enter = None if enter is None else (selection.get('alphaEnter') or enter)
    alpha_remove = None if remove is None else (selection.get('alphaRemove') or remove)
    hierarchy = selection.get('hierarchical', True)
    information = method in ('forwardAicc', 'forwardBic')
    crit = 'aicc' if method == 'forwardAicc' else 'bic'
    sorted_terms = [sorted(t) for t in terms]

    def parts(t):
        a = sorted_terms[t]
        if len(a) == 2:
            pieces = [[a[0]]] if a[0] == a[1] else [[a[0]], [a[1]]]
            return [sorted_terms.index(q) for q in pieces if q in sorted_terms]
        return []

    held = [parts(t) for t in range(len(terms))]
    n = D['n']
    full = fit_model(D, list(range(len(terms))), full=False)
    mse_full = full['sse'] / (n - full['p']) if full is not None and full['sse'] > 0 else None

    def step(action, term, pv, model, fit):
        return {
            'action': action, 'term': term, 'p': pv, 'model': list(model), 'tests': fit['tests'],
            's': fit['s'], 'rSquared': fit['rSquared'], 'rSquaredAdj': fit['rSquaredAdj'], 'rSquaredPred': fit['rSquaredPred'],
            'cp': number(fit['sse'] / mse_full - n + 2 * fit['p']) if mse_full is not None else None,
            'aicc': fit['aicc'], 'bic': fit['bic'],
        }

    model = list(range(len(terms))) if method == 'backward' else []
    current = fit_model(D, model, full=False)
    steps = []
    if method == 'backward':
        steps.append(step(None, None, None, model, current))
    seen = [list(model)]
    best, stale = math.inf, 0
    while len(steps) <= 4 * len(terms) + 4:
        if alpha_remove is not None:
            worst = None
            for place, t in enumerate(model):
                pv = current['tests'][place]
                if pv is None or (hierarchy and any(t in held[u] for u in model)):
                    continue
                if worst is None or pv > worst[1] * (1 + TIED):
                    worst = (t, pv)
            if worst is not None and worst[1] > alpha_remove:
                model = [u for u in model if u != worst[0]]
                current = fit_model(D, model, full=False)
                seen.append(list(model))
                steps.append(step('remove', worst[0], worst[1], model, current))
                continue
        if method == 'backward':
            break
        strongest = None
        for t in range(len(terms)):
            if t in model or (hierarchy and not all(u in model for u in held[t])):
                continue
            trial = sorted(model + [t])
            fit = fit_model(D, trial, full=False)
            if fit is None or fit['p'] <= current['p']:
                continue
            pv = fit['tests'][trial.index(t)]
            if pv is not None and (strongest is None or pv < strongest[1] * (1 - TIED)):
                strongest = (t, pv, trial, fit)
        if strongest is None:
            break
        t, pv, trial, fit = strongest
        if not (information or pv <= alpha_enter) or trial in seen:
            break
        model, current = trial, fit
        seen.append(list(model))
        steps.append(step('enter', t, pv, model, current))
        if information:
            value = current[crit]
            if value is not None and value < best:
                best, stale = value, 0
            else:
                stale += 1
            if not hierarchy and stale >= 8:
                break
    if information:
        values = [(s_[crit], i) for i, s_ in enumerate(steps) if s_[crit] is not None]
        chosen = min(values)[1] if values else None
        if chosen is None:
            raise ValueError('no step has the criterion')
        model = steps[chosen]['model']
    else:
        chosen = len(steps) - 1 if steps else None
    return {'method': method, 'alphaEnter': alpha_enter, 'alphaRemove': alpha_remove, 'hierarchical': hierarchy,
            'steps': steps, 'chosen': chosen}, model


def fit_regression(inp):
    D = prepare(inp)
    if inp.get('selection') is None:
        return fit_model(D, list(range(len(inp['terms']))))
    selection, model = select(D, inp['selection'])
    out = fit_model(D, model)
    out['selection'] = selection
    return out


CASES = []


def case(name, y, continuous=(), categorical=(), terms=None, weights=None, selection=None, predict=None, level=None):
    continuous = [list(map(float, col)) for col in continuous]
    categorical = [{'levels': list(levels), 'codes': list(codes)} for levels, codes in categorical]
    if terms is None:
        terms = [[f] for f in range(len(continuous) + len(categorical))]
    inp = {'y': [float(v) for v in y], 'continuous': continuous, 'categorical': categorical, 'terms': terms,
           'weights': None if weights is None else [float(v) for v in weights], 'rows': list(range(1, len(y) + 1))}
    if selection is not None:
        inp['selection'] = selection
    if predict is not None:
        news, codes = predict if isinstance(predict, tuple) else (predict, [])
        count = len(news[0]) if news else len(codes[0])
        inp['predict'] = {'continuous': [list(map(float, col)) for col in news], 'categorical': [list(col) for col in codes],
                          'rows': list(range(len(y) + 1, len(y) + count + 1))}
    if level is not None:
        inp['level'] = level
    out = fit_regression(inp)
    CASES.append({'name': name, 'input': inp, 'output': out})
    return out


def printed(value, shown, places):
    return abs(value - shown) <= 10 ** -places / 2 * (1 + 1e-9)


def sig(value, shown, digits):
    """value to `digits` significant digits is `shown`."""
    return float(f'{value:.{digits}g}') == shown


def interactions(k):
    return [[f] for f in range(k)] + [[a, b] for a in range(k) for b in range(a + 1, k)]


def quadratic(c, k=0):
    """Main effects, squares of the c continuous ones, and every two-way interaction."""
    return [[f] for f in range(c + k)] + [[f, f] for f in range(c)] + [[a, b] for a in range(c + k) for b in range(a + 1, c + k)]


# StatLab's own cure study: the hardness of a cured coating on four process settings, catalyst
# concentration, resin ratio, cure temperature and cure time, 30 settings with the last run three
# times; worked out again in doubles by statsmodels' OLS and its influence measures.
CONC = [9, 10, 9, 7, 3, 9, 6, 6, 10, 7, 8, 10, 8, 8, 10, 4, 7, 3, 5, 9, 6, 8, 10, 9, 5, 5, 5, 8, 7, 5, 5, 5]
RATIO = [7, 13, 13, 1, 10, 13, 1, 1, 4, 10, 7, 10, 10, 1, 7, 1, 13, 4, 1, 4, 4, 10, 13, 4, 13, 13, 1, 4, 7, 7, 7, 7]
TEMP = [180, 180, 100, 120, 100, 160, 100, 120, 160, 140, 180, 120, 180, 160, 160, 180, 180, 160, 180, 180, 100, 140, 180, 140, 180, 160, 120, 100, 140, 120, 120, 120]
TIME = [7, 5, 7, 5, 1, 1, 5, 7, 5, 1, 1, 3, 5, 1, 7, 1, 5, 1, 3, 3, 3, 1, 1, 1, 1, 1, 3, 7, 5, 5, 5, 5]
HARDNESS = [4.85, 5.9, 4.75, 1.6, 3.0, 4.85, 2.25, 1.25, 4.6, 4.95, 5.6, 4.45, 6.05, 1.75, 5.05, 1.8, 6.1, 2.3, 2.25, 5.2, 2.7, 4.95, 6.2,
            4.2, 5.15, 5.05, 2.1, 3.9, 5.75, 4.3, 4.35, 4.35]
cure = case('The cure study', HARDNESS, [CONC, RATIO, TEMP, TIME])
X = sm.add_constant(np.array([CONC, RATIO, TEMP, TIME], dtype=float).T)
ols = sm.OLS(np.array(HARDNESS), X).fit()
near = lambda value, against, tolerance=1e-9: abs(value - against) <= tolerance * abs(against)
co = cure['coefficients']
for k in range(5):
    assert near(co[k]['coef'], ols.params[k]) and near(co[k]['se'], ols.bse[k]) and near(co[k]['t'], ols.tvalues[k]), k
    assert near(co[k]['p'], ols.pvalues[k], 1e-7), k
    assert k == 0 or near(co[k]['vif'], variance_inflation_factor(X, k)), k
mse = ols.mse_resid
assert near(cure['s'], math.sqrt(mse)) and near(cure['rSquared'], ols.rsquared) and near(cure['rSquaredAdj'], ols.rsquared_adj)
influence = ols.get_influence()
leverage = influence.hat_matrix_diag
press = float(np.sum((ols.resid / (1 - leverage)) ** 2))
assert near(cure['rSquaredPred'], 1 - press / ols.centered_tss)
assert cure['regression']['df'] == 4 and near(cure['regression']['ss'], ols.ess) and near(cure['regression']['f'], ols.fvalue)
assert near(cure['regression']['p'], ols.f_pvalue, 1e-7)
for k in range(4):
    term = cure['terms'][k]
    assert near(term['ss'], ols.tvalues[k + 1] ** 2 * mse) and near(term['f'], ols.tvalues[k + 1] ** 2) and near(term['p'], ols.pvalues[k + 1], 1e-7), k
assert cure['error']['df'] == 27 and near(cure['error']['ss'], ols.ssr) and cure['total']['df'] == 31 and near(cure['total']['ss'], ols.centered_tss)
settings = {}
for row, setting in enumerate(zip(CONC, RATIO, TEMP, TIME)):
    settings.setdefault(setting, []).append(HARDNESS[row])
pure = sum(float(np.sum((np.array(v) - np.mean(v)) ** 2)) for v in settings.values())
assert len(settings) == 30 and cure['pureError']['df'] == 2 and near(cure['pureError']['ss'], pure, 1e-8)
lack_f = (ols.ssr - pure) / 25 / (pure / 2)
assert cure['lackOfFit']['df'] == 25 and near(cure['lackOfFit']['f'], lack_f, 1e-8)
assert near(cure['lackOfFit']['p'], stats.f.sf(lack_f, 25, 2), 1e-7)
standardized = influence.resid_studentized_internal
flagged = [i + 1 for i in range(32) if abs(standardized[i]) > 2 or leverage[i] > min(15 / 32, 0.99)]
assert flagged == [29] and [u['row'] for u in cure['unusual']] == [29]
row = cure['unusual'][0]
assert near(row['fit'], ols.fittedvalues[28]) and near(row['residual'], ols.resid[28]) and near(row['standardized'], standardized[28])
assert row['largeResidual'] and not row['unusualX']
minus2 = -2 * ols.llf
assert near(cure['aicc'], minus2 + 2 * 6 + 2 * 6 * 7 / (32 - 5 - 2)) and near(cure['bic'], minus2 + 6 * math.log(32))
# Predictions at a setting inside the data and one beyond it.
case('The cure study, predictions', HARDNESS, [CONC, RATIO, TEMP, TIME], predict=[[6, 20], [7, 7], [150, 150], [4, 4]])
case('The cure study with every two-way interaction', HARDNESS, [CONC, RATIO, TEMP, TIME], terms=interactions(4))
case('The cure study, full quadratic', HARDNESS, [CONC, RATIO, TEMP, TIME], terms=quadratic(4))

# NIST StRD's Longley: six predictors, certified to 15 digits.
lines = open(f'{NIST}/Longley.dat').read().splitlines()
certified = {}
for text in lines[:60]:
    words = text.split()
    if len(words) >= 3 and words[0] in {f'B{k}' for k in range(7)}:
        certified[words[0]] = (float(words[1]), float(words[2]))
    elif words[:1] == ['Standard'] and 'Deviation' in words and len(words) == 3:
        certified['s'] = float(words[2])
    elif words[:1] == ['R-Squared']:
        certified['r2'] = float(words[1])
data = [list(map(float, text.split())) for text in lines[60:] if text.split()]
longley = case('NIST Longley', [r[0] for r in data], [[r[k] for r in data] for k in range(1, 7)])
for k in range(7):
    estimate, sd = certified[f'B{k}']
    assert abs(longley['coefficients'][k]['coef'] - estimate) <= 1e-12 * abs(estimate), k
    assert abs(longley['coefficients'][k]['se'] - sd) <= 1e-12 * abs(sd), k
assert abs(longley['s'] - certified['s']) <= 1e-12 * certified['s'] and abs(longley['rSquared'] - certified['r2']) <= 1e-12

# Seeded data with categorical predictors.
rng = np.random.default_rng(20261223)


def seeded(n, levels, spread, decimals):
    x = [round(float(v), 2) for v in rng.uniform(0, 10, n)]
    codes = [int(v) for v in rng.integers(0, len(levels), n)]
    shifts = [0.0, 2.5, -1.2, 4.0, 0.7][: len(levels)]
    slopes = [1.0, 0.6, 1.4, 0.9, 1.1][: len(levels)]
    y = [round(3 + slopes[c] * v + shifts[c] + spread * float(rng.standard_normal()), decimals) for v, c in zip(x, codes)]
    return x, codes, y


x, codes, y = seeded(30, ['A', 'B', 'C'], 0.8, 2)
case('A line for each of three machines', y, [x], [(['A', 'B', 'C'], codes)])
case('Three machines with their own slopes', y, [x], [(['A', 'B', 'C'], codes)], terms=[[0], [1], [0, 1]])
x, codes, y = seeded(60, ['North', 'South', 'East', 'West', 'Central'], 1.5, 1)
x2 = [round(float(v), 1) for v in rng.uniform(-5, 5, 60)]
case('Two predictors and five sites, full quadratic', [v + 0.3 * u * u for v, u in zip(y, x2)], [x, x2], [(['Central', 'East', 'North', 'South', 'West'], codes)],
     terms=quadratic(2, 1))
# Two categorical predictors and their interaction, with replicates (two of each of six cells, and a third in four).
shift_codes = [0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 1]
line_codes = [0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 0, 1, 2, 2]
temp = [20.0, 22.0, 21.0, 23.0, 20.0, 22.0, 21.0, 23.0, 20.0, 22.0, 21.0, 23.0, 20.0, 21.0, 22.0, 23.0]
out = [round(10 + 2 * s + [0, 1.5, -0.5][l] + 0.8 * s * l + 0.1 * t + 0.3 * float(rng.standard_normal()), 2) for s, l, t in zip(shift_codes, line_codes, temp)]
case('Shifts by lines with their interaction', out, [], [(['Day', 'Night'], shift_codes), (['1', '2', '3'], line_codes)], terms=[[0], [1], [0, 1]])
case('Shifts by lines and temperature, with replicates', out, [temp], [(['Day', 'Night'], shift_codes), (['1', '2', '3'], line_codes)],
     terms=[[0], [1], [2], [1, 2]])

case('Shifts by lines and temperature, predictions at 90%', out, [temp], [(['Day', 'Night'], shift_codes), (['1', '2', '3'], line_codes)],
     terms=[[0], [1], [2], [1, 2]], predict=([[21.5, 25.0, 20.0]], [[0, 1, 1], [2, 0, 1]]), level=0.9)
# A line worked by hand: x̄ = 3, Sxx = 10, b = (2.2, 0.6), MSE = 2.4/3 = 0.8. At x = 6 the fit is
# 5.8 with h₀ = 1/5 + 9/10 = 1.1, so SE = √0.88; at x = 3, h₀ = 0.2. Beyond the data: x = 6, whose
# h₀ passes the ends' 0.6, and not x = 3.
line_by_hand = case('A line by hand, predictions', [2, 4, 5, 4, 5], [[1, 2, 3, 4, 5]], predict=[[6, 3]])
first, middle = line_by_hand['predictions']
t3 = 3.182446305284263
assert abs(first['fit'] - 5.8) < 1e-14 and abs(first['se'] - math.sqrt(0.88)) < 1e-14 and abs(middle['se'] - math.sqrt(0.16)) < 1e-14
assert abs(first['upper'] - (5.8 + t3 * math.sqrt(0.88))) < 1e-12 and abs(first['piUpper'] - (5.8 + t3 * math.sqrt(0.8 * 2.1))) < 1e-12
assert first['beyond'] and not middle['beyond']

# Weights, and a row of weight 0 left out.
weights = [1.0, 2.0, 0.5, 4.0, 1.0, 1.0, 3.0, 0.25, 2.0, 1.0, 0.0, 1.5]
xw = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0]
yw = [2.3, 4.1, 6.4, 7.9, 10.4, 11.6, 14.5, 15.8, 18.1, 20.6, 99.0, 24.2]
case('Weighted, one row of weight 0', yw, [xw, [v * v for v in xw]], weights=weights)
case('Weighted with replicates', [2.1, 2.5, 3.9, 4.4, 6.2, 5.8, 8.1, 7.7], [[1, 1, 2, 2, 3, 3, 4, 4]], weights=[1, 3, 2, 2, 1, 4, 2, 1],
     predict=[[0.5, 2.5, 4.5]])

# An aliased predictor: the third is the sum of the first two.
a1 = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0]
a2 = [3.0, 1.0, 4.0, 1.0, 5.0, 9.0, 2.0, 6.0, 5.0, 3.0]
ya = [5.2, 4.9, 9.1, 8.0, 12.3, 18.8, 11.7, 18.1, 18.0, 16.2]
case('An aliased predictor', ya, [a1, a2, [u + v for u, v in zip(a1, a2)]], predict=[[4.5, 12], [2, 0], [6.5, 12]])
# A level that never meets another factor's level: their interaction column is all 0, aliased.
case('An empty cell', [3.0, 3.4, 5.1, 5.5, 4.2, 4.0, 2.9, 6.0], [], [(['a', 'b'], [0, 0, 1, 1, 0, 0, 1, 0]), (['x', 'y', 'z'], [0, 0, 0, 0, 1, 1, 2, 2])],
     terms=[[0], [1], [0, 1]])

# Values near 1e200 and 1e-200 (a power of two apart from the cure study).
case('Predictors near 1e200, response near 1e-200', [math.ldexp(v, -664) for v in HARDNESS],
     [[math.ldexp(v, 664) for v in CONC], [math.ldexp(v, -664) for v in RATIO], TEMP, TIME], terms=[[0], [1], [2], [3], [0, 1], [2, 2]])
case('Response near 1e200', [math.ldexp(v, 664) for v in HARDNESS], [CONC, RATIO], terms=[[0], [1], [0, 1]], predict=[[5, 12], [6, 2]])
# Exact fits, replicates without lack of fit, a point of leverage 1 and the fewest rows.
case('An exact plane', [1 + 2 * u - 3 * v for u, v in zip(a1, a2)], [a1, a2])
case('A point of leverage 1', [1.0, 1.4, 2.0, 2.6, 5.0], [], [(['p', 'q', 'r'], [0, 0, 1, 1, 2])])
case('One more row than coefficients', [1.0, 3.0, 2.5, 4.0], [[1.0, 2.0, 4.0, 5.0], [0.0, 1.0, 1.0, 3.0]])
case('A flat response', [4.0] * 6, [[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]])

# Stepwise selection on Hald's cement (Woods, Steinour and Starke, 1932): the heat evolved on
# hardening against four ingredients, as Draper and Smith (Applied Regression Analysis, 3rd ed.,
# section 15.2) and Montgomery, Peck and Vining (Introduction to Linear Regression Analysis, 5th ed.,
# Example 10.2) work it.
HALD_Y = [78.5, 74.3, 104.3, 87.6, 95.9, 109.2, 102.7, 72.5, 93.1, 115.9, 83.8, 113.3, 109.4]
HALD_X = [
    [7, 1, 11, 11, 7, 11, 3, 1, 2, 21, 1, 11, 10],
    [26, 29, 56, 31, 52, 55, 71, 31, 54, 47, 40, 66, 68],
    [6, 15, 8, 8, 6, 9, 17, 22, 18, 4, 23, 9, 8],
    [60, 52, 20, 47, 33, 22, 6, 44, 22, 26, 34, 12, 12],
]
hald = case('Hald cement, stepwise', HALD_Y, HALD_X, selection={'method': 'stepwise'})
steps = hald['selection']['steps']
# x4 enters, then x1 and x2 (p 0.052), and x4 leaves (p 0.205): heat = 52.58 + 1.468 x1 + 0.6623 x2.
assert [(s_['action'], s_['term']) for s_ in steps] == [('enter', 3), ('enter', 0), ('enter', 1), ('remove', 3)]
assert printed(steps[2]['p'], 0.052, 3) and printed(steps[3]['p'], 0.205, 3)
for s_, (sv, r2) in zip(steps, [(8.96, 67.45), (2.73, 97.25), (2.31, 98.23), (2.41, 97.87)]):
    assert printed(s_['s'], sv, 2) and printed(100 * s_['rSquared'], r2, 2)
assert hald['model'] == [0, 1] and sig(hald['coefficients'][0]['coef'], 52.58, 4) and sig(hald['coefficients'][1]['coef'], 1.468, 4)
assert sig(hald['coefficients'][2]['coef'], 0.6623, 4) and printed(steps[3]['cp'], 2.68, 2)
forward = case('Hald cement, forward selection', HALD_Y, HALD_X, selection={'method': 'forward'})
assert forward['model'] == [0, 1, 3] and len(forward['selection']['steps']) == 3
backward = case('Hald cement, backward elimination', HALD_Y, HALD_X, selection={'method': 'backward'})
# x3 leaves (p 0.896), then x4 (p 0.205).
bsteps = backward['selection']['steps']
assert [(s_['action'], s_['term']) for s_ in bsteps] == [(None, None), ('remove', 2), ('remove', 3)] and backward['model'] == [0, 1]
assert printed(bsteps[1]['p'], 0.896, 3) and printed(bsteps[1]['cp'], 3.02, 2)
case('Hald cement, forward by AICc', HALD_Y, HALD_X, selection={'method': 'forwardAicc'})
case('Hald cement, forward by BIC', HALD_Y, HALD_X, selection={'method': 'forwardBic'})
case('Hald cement, stepwise at 0.05', HALD_Y, HALD_X, selection={'method': 'stepwise', 'alphaEnter': 0.05, 'alphaRemove': 0.05})
case('Hald cement, no term enters', HALD_Y, HALD_X, selection={'method': 'forward', 'alphaEnter': 0.0001})
# A full quadratic chosen with and without the hierarchy, and categorical terms among the candidates.
case('The cure study, stepwise over the full quadratic', HARDNESS, [CONC, RATIO, TEMP, TIME], terms=quadratic(4), selection={'method': 'stepwise'})
case('The cure study, stepwise without the hierarchy', HARDNESS, [CONC, RATIO, TEMP, TIME], terms=quadratic(4),
     selection={'method': 'stepwise', 'hierarchical': False})
case('The cure study, backward over the interactions', HARDNESS, [CONC, RATIO, TEMP, TIME], terms=interactions(4), selection={'method': 'backward'})
case('The cure study, forward by AICc without the hierarchy', HARDNESS, [CONC, RATIO, TEMP, TIME], terms=quadratic(4),
     selection={'method': 'forwardAicc', 'hierarchical': False})
case('Shifts by lines and temperature, stepwise', out, [temp], [(['Day', 'Night'], shift_codes), (['1', '2', '3'], line_codes)],
     terms=[[0], [1], [2], [0, 1], [0, 2], [1, 2]], selection={'method': 'stepwise', 'alphaEnter': 0.1, 'alphaRemove': 0.1})


def best_subsets(inp):
    """Every subset of the free predictors (with the predictors in every model) fitted by least
    squares; for each number of free predictors, the `best` with the smallest error, ties (to 12
    digits of SSE/SST) in the order the subsets are taken, as itertools.combinations takes them.
    Mallows' Cp = SSE/MSE(every predictor) − n + 2p."""
    a, k = len(inp['always']), len(inp['free'])
    fit_inp = {'y': inp['y'], 'continuous': inp['always'] + inp['free'], 'categorical': [], 'terms': [[f] for f in range(a + k)],
               'weights': None, 'rows': inp.get('rows')}
    D = prepare(fit_inp)
    n = D['n']
    sst = wss(D['y'], D['w'])
    full = fit_model(D, list(range(a + k)), full=False)
    mse_full = full['sse'] / (n - full['p']) if full is not None and full['sse'] > 0 else None
    models = []
    for size in range(1, k + 1):
        fitted = []
        for index, vars_ in enumerate(itertools.combinations(range(k), size)):
            fit = fit_model(D, list(range(a)) + [a + v for v in vars_], full=False)
            if fit is None:
                continue
            share = fit['sse'] / sst if sst > 0 else mp.mpf(0)
            fitted.append((int(mp.nint(share * mp.mpf(10) ** 12)), index, list(vars_), fit))
        fitted.sort(key=lambda m: (m[0], m[1]))
        for _, _, vars_, fit in fitted[: inp['best']]:
            models.append({
                'size': size, 'vars': vars_, 'p': fit['p'], 'rSquared': fit['rSquared'], 'rSquaredAdj': fit['rSquaredAdj'],
                'rSquaredPred': fit['rSquaredPred'],
                'cp': number(fit['sse'] / mse_full - n + 2 * fit['p']) if mse_full is not None else None,
                's': fit['s'], 'aicc': fit['aicc'], 'bic': fit['bic'],
            })
    return {'n': n, 'fullP': full['p'] if full is not None else 0, 'models': models}


SUBSETS = []


def subsets(name, y, free, always=(), best=2):
    inp = {'y': [float(v) for v in y], 'free': [list(map(float, col)) for col in free], 'always': [list(map(float, col)) for col in always],
           'best': best, 'rows': list(range(1, len(y) + 1))}
    out = best_subsets(inp)
    SUBSETS.append({'name': name, 'input': inp, 'output': out})
    return out


# Hald's cement, every subset, as Montgomery, Peck and Vining (Table 10.1 and Example 10.1) and
# Draper and Smith (section 15.1) print them: R² in percent and Mallows' Cp.
every = subsets('Hald cement, every subset', HALD_Y, HALD_X, best=6)
table = {tuple(m['vars']): m for m in every['models']}
for vars_, r2, cp in [((3,), 67.45, 138.73), ((1,), 66.63, 142.49), ((0,), 53.39, 202.55), ((2,), 28.59, 315.15),
                      ((0, 1), 97.87, 2.68), ((0, 3), 97.25, 5.50), ((2, 3), 93.53, 22.37), ((1, 2), 84.70, 62.44),
                      ((0, 1, 3), 98.23, 3.02), ((0, 1, 2), 98.23, 3.04), ((0, 2, 3), 98.13, 3.50), ((1, 2, 3), 97.28, 7.34),
                      ((0, 1, 2, 3), 98.24, 5.00)]:
    assert printed(100 * table[vars_]['rSquared'], r2, 2) and printed(table[vars_]['cp'], cp, 2), (vars_, table[vars_])
assert [m['vars'] for m in every['models'] if m['size'] == 2][:2] == [[0, 1], [0, 3]]
subsets('Hald cement, the best two of each size', HALD_Y, HALD_X)
subsets('Hald cement, x4 in every model', HALD_Y, HALD_X[:3], always=[HALD_X[3]], best=1)
subsets('The cure study, the best three of each size', HARDNESS, [CONC, RATIO, TEMP, TIME], best=3)
# Six seeded predictors, one of them twice the first (aliased wherever both are in), and one noise.
z = [[round(float(v), 2) for v in rng.uniform(0, 10, 25)] for _ in range(5)]
yz = [round(4 + 1.5 * a - 0.8 * b + 0.3 * c + float(rng.standard_normal()), 2) for a, b, c in zip(z[0], z[1], z[2])]
subsets('Six predictors, one the double of another', yz, z + [[2 * v for v in z[0]]], best=2)
subsets('Too few rows for the larger subsets', [3.0, 5.0, 4.0, 7.0], [[1, 2, 3, 4], [0, 1, 1, 3], [2, 0, 1, 1], [5, 3, 2, 2]], best=2)
subsets('An exact plane', [3 + 2 * a - b for a, b in zip([1, 2, 3, 4, 5, 6], [0, 1, 1, 3, 2, 5])], [[1, 2, 3, 4, 5, 6], [0, 1, 1, 3, 2, 5], [4, 1, 3, 2, 6, 5]], best=3)
subsets('Values near 1e200', [v * 1e200 for v in HALD_Y], [[v * 1e-150 for v in col] for col in HALD_X], best=2)
subsets('A flat response', [4.0] * 6, [[1, 2, 3, 4, 5, 6], [2, 1, 2, 1, 2, 1]], best=2)

json.dump({'cases': CASES, 'bestSubsets': SUBSETS}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
