"""Reference values for binary logistic regression and Poisson regression (P6e), worked out by
mpmath at 60 digits.

Binary logistic regression (Stat › Regression › Binary logistic regression) fits the chance of an
event, from events and trials in each row (one trial a row when the response is 0 or 1), by
maximum likelihood with the logit, normit (probit) or gompit (complementary log-log) link; Poisson
regression (Stat › Regression › Poisson regression) fits a count's mean with the log link, with an
optional exposure whose logarithm is an offset. Both take continuous and categorical predictors
(each categorical one coded (1, 0) against its first level), their products and the continuous
predictors' squares, as Fit regression model does.

The script finds the coefficients by Newton's method on the expected information (Fisher's scoring,
which is Newton's method for the canonical links) until a step changes nothing at 50 digits, and
then works out, as the help of Minitab 22.6 describes them (its worked examples are reproduced in
the engine's tests where their data are published):

- each coefficient's standard error from (XᵀWX)⁻¹, its Wald z and two-sided normal p-value, and
  its variance inflation factor from a regression weighted by W;
- each term's Wald chi-square b'V⁻¹b over its coefficients and its likelihood-ratio chi-square,
  the deviance gained by fitting without it; the same for all the terms together (the
  likelihood ratio against the model of the constant alone);
- the deviance, deviance R² = 1 − D/D₀ and its adjusted form 1 − (D + p − 1)/D₀ (0 when below
  0), and AIC, AICc and BIC from the full log-likelihood: with the binomial coefficients and
  ln y!, as R and statsmodels give it, so data of one trial a row have −2 ln L = D;
- odds ratios (logit) and rate ratios (Poisson) for a step of each continuous predictor that is in
  no other term, and for every pair of levels of each categorical predictor in no other term,
  with intervals at the confidence level;
- the goodness-of-fit tests by covariate pattern (binomial rows with the same values of every
  predictor in the model are taken together; Poisson rows each on their own): the deviance and
  Pearson chi-squares on (patterns − coefficients) degrees of freedom, and for binomial data
  Hosmer and Lemeshow's test on up to ten groups of the patterns in order of their fitted chance
  (a pattern joins group ⌈10·C/N⌉, C the trials up to and including it and N all of them; empty
  groups left out; groups − 2 degrees of freedom), and the area under the ROC curve (each pair of
  an event and a nonevent counting 1 when the event's pattern has the larger fitted chance, ½ when
  they are equal);
- each pattern's fit, deviance residual, leverage wᵢxᵢᵀVxᵢ, standardized deviance residual
  r/√(1 − h), and the unusual ones (|standardized| > 2, or leverage above 3p/n);
- the equation for each combination of the levels of the categorical predictors;
- predictions at new settings x₀: η₀ = x₀ᵀb (plus the log of the exposure), its standard error
  √(x₀ᵀVx₀), the chance or mean at η₀ with the delta method's standard error (dμ/dη)·SE(η₀), and the
  interval taken through the link from η₀ ± z·SE(η₀); a setting is beyond the data when
  x₀ᵀ(XᵀX)⁻¹x₀ (unweighted, over the patterns) is above every pattern's.

Cases: Bliss's beetles (1935) by the three links, as Dobson and Barnett (An Introduction to
Generalized Linear Models, 3rd ed., Tables 7.2 to 7.5) print them; the Challenger O-rings, as
Agresti (An Introduction to Categorical Data Analysis, 2nd ed., section 5.1) prints the fit; the
Learn articles' solder joints and pinholes, to every digit they print; and seeded data with
categorical predictors, interactions, repeated patterns, an aliased predictor, values a long way
from 1 and large counts. Each fit is also held to statsmodels' GLM.

The output is src/analyses/references/glm-regression.json. Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/glmRegression.py > src/analyses/references/glm-regression.json
"""
import itertools, json, math, sys
import mpmath as mp
import numpy as np

mp.mp.dps = 60
ALIAS = mp.mpf('1e-9')
MOST_EQUATIONS = 64
GROUPS = 10


def number(x):
    if x is None:
        return None
    v = float(x)
    return v if math.isfinite(v) else None


def chi2_sf(x, df):
    return mp.gammainc(mp.mpf(df) / 2, mp.mpf(x) / 2, mp.inf, regularized=True) if x > 0 else mp.mpf(1)


def norm_sf(z):
    return mp.ncdf(-z)


def design(inp, model, rows):
    continuous, categorical = inp['continuous'], inp['categorical']
    c = len(continuous)
    columns = [([mp.mpf(1)] * len(rows), None, [])]
    for t in model:
        term = inp['terms'][t]
        cats = [f - c for f in term if f >= c]
        conts = [f for f in term if f < c]
        for levels in itertools.product(*[range(1, len(categorical[k]['levels'])) for k in cats]):
            values = []
            for i in rows:
                v = mp.mpf(1)
                for f in conts:
                    v *= mp.mpf(continuous[f][i])
                for k, level in zip(cats, levels):
                    v *= 1 if categorical[k]['codes'][i] == level else 0
                values.append(v)
            columns.append((values, t, list(levels)))
    return columns


def weighted_solve(X, r, w, keep):
    """(XᵀWX)⁻¹ and its product with XᵀWr over the kept columns, each column scaled by a power of two."""
    n = len(r)
    if not keep:
        return [], None
    scale = [mp.mpf(2) ** -mp.mag(max(abs(v) for v in X[a]) or 1) for a in keep]
    A = mp.matrix([[mp.fsum(w[i] * X[a][i] * X[b][i] for i in range(n)) * sa * sb for b, sb in zip(keep, scale)] for a, sa in zip(keep, scale)])
    g = mp.matrix([mp.fsum(w[i] * X[a][i] * r[i] for i in range(n)) * sa for a, sa in zip(keep, scale)])
    inverse = A ** -1
    step = inverse * g
    k = len(keep)
    for a in range(k):
        step[a] *= scale[a]
        for b in range(k):
            inverse[a, b] *= scale[a] * scale[b]
    return [step[a] for a in range(k)], inverse


def wss(values, w):
    total = mp.fsum(w)
    mean = mp.fsum(wi * v for wi, v in zip(w, values)) / total
    return mp.fsum(wi * (v - mean) ** 2 for wi, v in zip(w, values))


class Family:
    """The mean, its complement, dμ/dη, the variance, the deviance and the log-likelihood of one row."""

    def __init__(self, family, link):
        self.family, self.link = family, link

    def mean(self, eta):
        if self.link == 'logit':
            return 1 / (1 + mp.exp(-eta)), 1 / (1 + mp.exp(eta))
        if self.link == 'normit':
            return mp.ncdf(eta), mp.ncdf(-eta)
        if self.link == 'gompit':
            return -mp.expm1(-mp.exp(eta)), mp.exp(-mp.exp(eta))
        return mp.exp(eta), None

    def derivative(self, eta, mu, rest):
        if self.link == 'logit':
            return mu * rest
        if self.link == 'normit':
            return mp.npdf(eta)
        if self.link == 'gompit':
            return mp.exp(eta - mp.exp(eta))
        return mu

    def weight(self, eta, m):
        """The expected information's weight m(dμ/dη)²/V(μ), with its mean."""
        mu, rest = self.mean(eta)
        d = self.derivative(eta, mu, rest)
        if self.family == 'binomial':
            return m * d * d / (mu * rest), mu, rest, d
        return d * d / mu, mu, rest, d

    def unit_deviance(self, y, m, mu, rest):
        if self.family == 'binomial':
            total = mp.mpf(0)
            if y > 0:
                total += y * mp.log(y / (m * mu))
            if m - y > 0:
                total += (m - y) * mp.log((m - y) / (m * rest))
            return 2 * total
        return 2 * ((y * mp.log(y / mu) if y > 0 else 0) - (y - mu))

    def log_likelihood(self, y, m, mu, rest):
        if self.family == 'binomial':
            total = mp.loggamma(m + 1) - mp.loggamma(y + 1) - mp.loggamma(m - y + 1)
            if y > 0:
                total += y * mp.log(mu)
            if m - y > 0:
                total += (m - y) * mp.log(rest)
            return total
        return (y * mp.log(mu) if y > 0 else 0) - mu - mp.loggamma(y + 1)

    def pearson(self, y, m, mu, rest):
        if self.family == 'binomial':
            return (y - m * mu) ** 2 / (m * mu * rest)
        return (y - mu) ** 2 / mu


def prepare(inp, family):
    """The covariate patterns: binomial rows with the same predictors in the model together."""
    n_rows = len(inp['y'])
    rows = inp.get('rows') or list(range(1, n_rows + 1))
    trials = inp.get('trials') or [1] * n_rows
    exposure = inp.get('exposure')
    c = len(inp['continuous'])
    used = sorted({f for term in inp['terms'] for f in term})
    patterns = []
    if family == 'binomial':
        index = {}
        for i in range(n_rows):
            key = tuple(inp['continuous'][f][i] if f < c else inp['categorical'][f - c]['codes'][i] for f in used)
            if key not in index:
                index[key] = len(patterns)
                patterns.append([i])
            else:
                patterns[index[key]].append(i)
    else:
        patterns = [[i] for i in range(n_rows)]
    first = [group[0] for group in patterns]
    y = [mp.mpf(sum(inp['y'][i] for i in group)) for group in patterns]
    m = [mp.mpf(sum(trials[i] for i in group)) for group in patterns]
    offset = [mp.log(mp.mpf(exposure[g[0]])) if exposure else mp.mpf(0) for g in patterns]
    return {'patterns': patterns, 'first': first, 'y': y, 'm': m, 'offset': offset, 'rows': rows, 'trials': trials, 'n': n_rows}


def fit(inp, D, fam, model):
    """The maximum-likelihood fit of the model of these terms on the patterns."""
    columns = design(inp, model, D['first'])
    X = [col for col, _, _ in columns]
    P = len(columns)
    k = len(D['first'])
    y, m, offset = D['y'], D['m'], D['offset']
    # Aliased columns, in order, by an unweighted regression on the columns kept before.
    keep, aliased = [], []
    ones = [mp.mpf(1)] * k
    for j in range(P):
        size = mp.sqrt(mp.mpf(k)) if j == 0 else mp.sqrt(wss(X[j], ones))
        if len(keep) >= k or size == 0:
            aliased.append(True)
            continue
        if keep:
            step, _ = weighted_solve(X, X[j], ones, keep)
            left = mp.sqrt(mp.fsum((X[j][i] - mp.fsum(step[a] * X[keep[a]][i] for a in range(len(keep)))) ** 2 for i in range(k)))
        else:
            left = mp.sqrt(mp.fsum(v * v for v in X[j]))
        if left <= ALIAS * size:
            aliased.append(True)
            continue
        aliased.append(False)
        keep.append(j)
    # The start: the mean at each pattern's own proportion moved half an event toward the middle.
    if fam.family == 'binomial':
        start = [(y[i] + mp.mpf(1) / 2) / (m[i] + 1) for i in range(k)]
        if fam.link == 'logit':
            eta0 = [mp.log(v / (1 - v)) for v in start]
        elif fam.link == 'normit':
            eta0 = [mp.sqrt(2) * mp.erfinv(2 * v - 1) for v in start]
        else:
            eta0 = [mp.log(-mp.log(1 - v)) for v in start]
    else:
        eta0 = [mp.log(y[i] + mp.mpf(1) / 10) for i in range(k)]
    # One weighted least squares of η₀ (less the offset) on the kept columns gives the first b.
    w0 = [fam.weight(e, mi)[0] for e, mi in zip(eta0, m)]
    b, _ = weighted_solve(X, [e - o for e, o in zip(eta0, offset)], w0, keep)
    for _ in range(200):
        eta = [offset[i] + mp.fsum(b[a] * X[keep[a]][i] for a in range(len(keep))) for i in range(k)]
        parts = [fam.weight(e, mi) for e, mi in zip(eta, m)]
        w = [p[0] for p in parts]
        r = [(y[i] - (m[i] * parts[i][1] if fam.family == 'binomial' else parts[i][1])) / ((m[i] if fam.family == 'binomial' else 1) * parts[i][3]) for i in range(k)]
        step, inverse = weighted_solve(X, r, w, keep)
        b = [bi + si for bi, si in zip(b, step)]
        if max((abs(s) / (abs(bi) + 1) for s, bi in zip(step, b)), default=0) < mp.mpf('1e-50'):
            break
    else:
        raise RuntimeError('no convergence')
    eta = [offset[i] + mp.fsum(b[a] * X[keep[a]][i] for a in range(len(keep))) for i in range(k)]
    parts = [fam.weight(e, mi) for e, mi in zip(eta, m)]
    w = [p[0] for p in parts]
    _, inverse = weighted_solve(X, [mp.mpf(0)] * k, w, keep)
    return {'columns': columns, 'X': X, 'keep': keep, 'aliased': aliased, 'b': b, 'eta': eta, 'parts': parts, 'w': w, 'inverse': inverse}


def deviance_of(F, D, fam):
    return mp.fsum(fam.unit_deviance(D['y'][i], D['m'][i], F['parts'][i][1], F['parts'][i][2]) for i in range(len(D['first'])))


def row_measures(inp, D, F, fam):
    """The deviance and log-likelihood over the rows as given."""
    pattern_of = {}
    for g, group in enumerate(D['patterns']):
        for i in group:
            pattern_of[i] = g
    dev, logl = [], []
    for i in range(D['n']):
        g = pattern_of[i]
        mu, rest = F['parts'][g][1], F['parts'][g][2]
        yi = mp.mpf(inp['y'][i])
        mi = mp.mpf(D['trials'][i])
        dev.append(fam.unit_deviance(yi, mi, mu, rest))
        logl.append(fam.log_likelihood(yi, mi, mu, rest))
    return mp.fsum(dev), mp.fsum(logl)


def quadratic(V, own, b):
    if not own:
        return mp.mpf(0)
    # On the correlation scale, so blocks of coefficients a long way from 1 stay well scaled.
    root = [mp.sqrt(V[a, a]) for a in own]
    block = mp.matrix([[V[a, c] / (ra * rc) for c, rc in zip(own, root)] for a, ra in zip(own, root)])
    vec = mp.matrix([b[a] / ra for a, ra in zip(own, root)])
    return (vec.T * (block ** -1) * vec)[0, 0]


def glm(inp):
    family = inp['family']
    link = inp.get('link') or ('logit' if family == 'binomial' else 'log')
    fam = Family(family, link)
    level = mp.mpf(inp.get('level', 0.95))
    c, cats = len(inp['continuous']), inp['categorical']
    D = prepare(inp, family)
    model = list(range(len(inp['terms'])))
    F = fit(inp, D, fam, model)
    columns, keep, aliased, b, V = F['columns'], F['keep'], F['aliased'], F['b'], F['inverse']
    p = len(keep)
    k = len(D['first'])
    n = D['n']
    z = mp.sqrt(2) * mp.erfinv(level)

    # Coefficients.
    coefficients = []
    for j, (col, term, levels) in enumerate(columns):
        entry = {'term': term, 'levels': levels}
        if aliased[j]:
            entry.update({'coef': None, 'se': None, 'z': None, 'p': None, 'vif': None, 'aliased': True})
        else:
            a = keep.index(j)
            se = mp.sqrt(V[a, a])
            zv = b[a] / se
            vif = None if j == 0 else V[a, a] * wss(col, F['w'])
            entry.update({'coef': number(b[a]), 'se': number(se), 'z': number(zv), 'p': number(2 * norm_sf(abs(zv))), 'vif': number(vif), 'aliased': False})
        coefficients.append(entry)

    # Deviances and the tests.
    deviance = deviance_of(F, D, fam)
    null = fit(inp, D, fam, [])
    null_deviance = deviance_of(null, D, fam)
    row_dev, logl = row_measures(inp, D, F, fam)
    null_row_dev, _ = row_measures(inp, D, null, fam)

    def test(own_cols, without):
        df = len(own_cols)
        if df == 0:
            return {'df': 0, 'wald': None, 'waldP': None, 'lr': None, 'lrP': None}
        wald = quadratic(V, [keep.index(j) for j in own_cols], b)
        lr = max(deviance_of(without, D, fam) - deviance, mp.mpf(0))
        return {'df': df, 'wald': number(wald), 'waldP': number(chi2_sf(wald, df)), 'lr': number(lr), 'lrP': number(chi2_sf(lr, df))}

    regression = test([j for j in keep if j > 0], null)
    terms = []
    for t in model:
        own = [j for j in keep if columns[j][1] == t]
        without = fit(inp, D, fam, [u for u in model if u != t]) if own else None
        terms.append(test(own, without))

    # The model summary, on the rows as given.
    r2 = 1 - row_dev / null_row_dev if null_row_dev > 0 else None
    r2_adj = max(1 - (row_dev + p - 1) / null_row_dev, mp.mpf(0)) if null_row_dev > 0 else None
    minus2 = -2 * logl
    aic = minus2 + 2 * p
    aicc = aic + mp.mpf(2 * p * (p + 1)) / (n - p - 1) if n - p - 1 > 0 else None
    bic = minus2 + p * mp.log(n)

    # Goodness of fit on the patterns.
    pearson = mp.fsum(fam.pearson(D['y'][i], D['m'][i], F['parts'][i][1], F['parts'][i][2]) for i in range(k))
    df_fit = k - p
    goodness = {
        'deviance': {'df': df_fit, 'chi': number(deviance), 'p': number(chi2_sf(deviance, df_fit)) if df_fit > 0 else None},
        'pearson': {'df': df_fit, 'chi': number(pearson), 'p': number(chi2_sf(pearson, df_fit)) if df_fit > 0 else None},
        'hosmerLemeshow': None,
    }
    auc = None
    if family == 'binomial':
        order = sorted(range(k), key=lambda i: (F['parts'][i][1], D['first'][i]))
        total = sum(int(D['m'][i]) for i in range(k))
        groups = {}
        cumulative = 0
        for i in order:
            cumulative += int(D['m'][i])
            g = (GROUPS * cumulative + total - 1) // total
            groups.setdefault(g, []).append(i)
        rows_hl = []
        for g in sorted(groups):
            members = groups[g]
            events = mp.fsum(D['y'][i] for i in members)
            trials = mp.fsum(D['m'][i] for i in members)
            expected = mp.fsum(D['m'][i] * F['parts'][i][1] for i in members)
            rows_hl.append((events, trials, expected))
        if len(rows_hl) >= 3:
            chi = mp.fsum((o - e) ** 2 / (e * (1 - e / t)) for o, t, e in rows_hl)
            df_hl = len(rows_hl) - 2
            goodness['hosmerLemeshow'] = {
                'df': df_hl, 'chi': number(chi), 'p': number(chi2_sf(chi, df_hl)),
                'groups': [{'events': number(o), 'trials': number(t), 'expected': number(e)} for o, t, e in rows_hl],
            }
        # The area under the ROC curve.
        events_total = mp.fsum(D['y'])
        nonevents_total = mp.fsum(D['m'][i] - D['y'][i] for i in range(k))
        if events_total > 0 and nonevents_total > 0:
            concordant = mp.mpf(0)
            for a in range(k):
                for bb in range(k):
                    pa, pb = F['parts'][a][1], F['parts'][bb][1]
                    pairs = D['y'][a] * (D['m'][bb] - D['y'][bb])
                    if pa > pb:
                        concordant += pairs
                    elif pa == pb:
                        concordant += pairs / 2
            auc = concordant / (events_total * nonevents_total)

    # Odds or rate ratios.
    ratios = []
    if link in ('logit', 'log'):
        units = inp.get('units') or [1] * c
        for f in range(c + len(cats)):
            holding = [t for t in model if f in inp['terms'][t]]
            if len(holding) != 1 or len(inp['terms'][holding[0]]) != 1:
                continue
            t = holding[0]
            own = [j for j in range(len(columns)) if columns[j][1] == t]
            if f < c:
                j = own[0]
                if aliased[j]:
                    continue
                a = keep.index(j)
                u = mp.mpf(units[f])
                est, se = b[a] * u, mp.sqrt(V[a, a]) * abs(u)
                ratios.append({'predictor': f, 'unit': number(u), 'levelA': None, 'levelB': None,
                               'ratio': number(mp.exp(est)), 'lower': number(mp.exp(est - z * se)), 'upper': number(mp.exp(est + z * se))})
            else:
                count = len(cats[f - c]['levels'])
                index = {columns[j][2][0]: j for j in own}
                for la in range(1, count):
                    for lb in range(la):
                        ja, jb = index.get(la), index.get(lb)
                        if ja is not None and aliased[ja] or jb is not None and aliased[jb]:
                            continue
                        aa = keep.index(ja)
                        ab = keep.index(jb) if jb is not None else None
                        est = b[aa] - (b[ab] if ab is not None else 0)
                        var = V[aa, aa] + (V[ab, ab] - 2 * V[aa, ab] if ab is not None else 0)
                        se = mp.sqrt(var)
                        ratios.append({'predictor': f, 'unit': None, 'levelA': la, 'levelB': lb,
                                       'ratio': number(mp.exp(est)), 'lower': number(mp.exp(est - z * se)), 'upper': number(mp.exp(est + z * se))})

    # Each pattern's fit, residual and leverage.
    fits, residuals, standardized, leverage = [], [], [], []
    for i in range(k):
        mu, rest = F['parts'][i][1], F['parts'][i][2]
        x = [F['X'][keep[a]][i] for a in range(p)]
        h = F['w'][i] * mp.fsum(x[a] * V[a, cc] * x[cc] for a in range(p) for cc in range(p))
        d = fam.unit_deviance(D['y'][i], D['m'][i], mu, rest)
        expected = D['m'][i] * mu if family == 'binomial' else mu
        r = mp.sign(D['y'][i] - expected) * mp.sqrt(max(d, mp.mpf(0)))
        fits.append(mu)
        residuals.append(r)
        leverage.append(h)
        standardized.append(r / mp.sqrt(1 - h) if 1 - h > mp.mpf('1e-12') else None)
    limit = min(mp.mpf(3 * p) / k, mp.mpf('0.99'))
    unusual = []
    for i in range(k):
        large = standardized[i] is not None and abs(standardized[i]) > 2
        far = leverage[i] > limit
        if large or far:
            unusual.append({'row': D['rows'][D['first'][i]], 'y': number(D['y'][i]), 'trials': number(D['m'][i]) if family == 'binomial' else None,
                            'fit': number(fits[i]), 'residual': number(residuals[i]), 'standardized': number(standardized[i]),
                            'largeResidual': bool(large), 'unusualX': bool(far)})

    # The equations.
    used = sorted({f for t in model for f in inp['terms'][t]})
    present = [g for g in range(len(cats)) if c + g in used]
    combos = 1
    for g in present:
        combos *= len(cats[g]['levels'])
    equations = []
    if combos <= MOST_EQUATIONS:
        for chosen in itertools.product(*[range(len(cats[g]['levels'])) for g in present]):
            levels = [None] * len(cats)
            for g, lv in zip(present, chosen):
                levels[g] = lv
            monomials, order = {}, []
            for j, (col, term, lv) in enumerate(columns):
                factors = [] if term is None else inp['terms'][term]
                mono = tuple(sorted(f for f in factors if f < c))
                applies = all(levels[f - c] == l for f, l in zip([f for f in factors if f >= c], lv))
                if mono not in monomials:
                    monomials[mono] = mp.mpf(0)
                    order.append(mono)
                if applies and not aliased[j]:
                    monomials[mono] += b[keep.index(j)]
            equations.append({'levels': levels, 'terms': [{'monomial': list(mono), 'coef': number(monomials[mono])} for mono in order]})

    # Predictions at new settings.
    predictions = None
    if inp.get('predict') is not None:
        predict = inp['predict']
        X = F['X']
        _, plain = weighted_solve(X, [mp.mpf(0)] * k, [mp.mpf(1)] * k, keep)
        reach = [mp.fsum(X[keep[a]][i] * plain[a, bb] * X[keep[bb]][i] for a in range(p) for bb in range(p)) for i in range(k)]
        most = max(reach)
        predictions = []
        for i in range(len(predict['rows'])):
            x0 = []
            for j in keep:
                _, term, lv = columns[j]
                v = mp.mpf(1)
                if term is not None:
                    factors = inp['terms'][term]
                    for f in factors:
                        if f < c:
                            v *= mp.mpf(predict['continuous'][f][i])
                    if any(predict['categorical'][f - c][i] != l for f, l in zip([f for f in factors if f >= c], lv)):
                        v = mp.mpf(0)
                x0.append(v)
            offset = mp.log(mp.mpf(predict['exposure'][i])) if predict.get('exposure') else mp.mpf(0)
            eta = offset + mp.fsum(b[a] * x0[a] for a in range(p))
            se_eta = mp.sqrt(mp.fsum(x0[a] * V[a, bb] * x0[bb] for a in range(p) for bb in range(p)))
            r0 = mp.fsum(x0[a] * plain[a, bb] * x0[bb] for a in range(p) for bb in range(p))
            mu, rest = fam.mean(eta)
            d = fam.derivative(eta, mu, rest)
            predictions.append({
                'row': predict['rows'][i], 'fit': number(mu), 'se': number(d * se_eta),
                'lower': number(fam.mean(eta - z * se_eta)[0]), 'upper': number(fam.mean(eta + z * se_eta)[0]),
                'beyond': bool(r0 > most * (1 + mp.mpf('1e-9'))),
            })
    out = {
        'n': n, 'patterns': k, 'rank': p, 'link': link,
        'events': number(mp.fsum(D['y'])) if family == 'binomial' else None,
        'trials': number(mp.fsum(D['m'])) if family == 'binomial' else None,
        'coefficients': coefficients, 'ratios': ratios,
        'deviance': number(row_dev), 'nullDeviance': number(null_row_dev),
        'devianceRSquared': number(r2), 'devianceRSquaredAdj': number(r2_adj),
        'logLikelihood': number(logl), 'aic': number(aic), 'aicc': number(aicc), 'bic': number(bic), 'auc': number(auc),
        'regression': regression, 'terms': terms, 'goodness': goodness, 'equations': equations,
        'fits': [number(v) for v in fits], 'residuals': [number(v) for v in residuals],
        'standardized': [number(v) for v in standardized], 'leverage': [number(v) for v in leverage],
        'unusual': unusual,
    }
    if predictions is not None:
        out['predictions'] = predictions
    return out


def statsmodels_check(inp, out):
    """statsmodels' GLM on the rows as given agrees with the coefficients and the deviance."""
    import statsmodels.api as sm
    family = inp['family']
    link = out['link']
    D = prepare(inp, family)
    model = list(range(len(inp['terms'])))
    columns = design(inp, model, list(range(D['n'])))
    kept = [j for j, cf in enumerate(out['coefficients']) if not cf['aliased']]
    X = np.array([[float(columns[j][0][i]) for j in kept] for i in range(D['n'])])
    y = np.array(inp['y'], dtype=float)
    if family == 'binomial':
        links = {'logit': sm.families.links.Logit(), 'normit': sm.families.links.Probit(), 'gompit': sm.families.links.CLogLog()}
        trials = np.array(D['trials'], dtype=float)
        endog = np.column_stack([y, trials - y])
        res = sm.GLM(endog, X, family=sm.families.Binomial(link=links[link])).fit(tol=1e-14, maxiter=200)
    else:
        offset = np.log(np.array(inp['exposure'], dtype=float)) if inp.get('exposure') else None
        res = sm.GLM(y, X, family=sm.families.Poisson(), offset=offset).fit(tol=1e-14, maxiter=200)
    ours = [out['coefficients'][j]['coef'] for j in kept]
    for a, bb in zip(ours, res.params):
        assert abs(a - bb) <= 1e-7 * (abs(a) + 1e-3), (inp.get('name'), a, bb)
    assert abs(out['deviance'] - res.deviance) <= 1e-7 * (out['deviance'] + 1), (out['deviance'], res.deviance)


def printed(value, text, digits):
    return round(value, digits) == round(float(text), digits) or abs(value - float(text)) <= 0.5 * 10 ** -digits * (1 + 1e-9)


CASES = []


def case(name, family, y, continuous=(), categorical=(), terms=None, check=True, **options):
    c = len(continuous)
    if terms is None:
        terms = [[f] for f in range(c + len(categorical))]
    inp = {'family': family, 'y': [float(v) for v in y], 'continuous': [[float(v) for v in col] for col in continuous],
           'categorical': [{'levels': list(levels), 'codes': list(codes)} for levels, codes in categorical], 'terms': terms}
    predict = options.pop('predict', None)
    if predict is not None:
        news, codes, expo = (list(predict) + [None, None])[:3] if isinstance(predict, tuple) else (predict, [], None)
        count = len(news[0]) if news else len(codes[0])
        inp['predict'] = {'continuous': [[float(v) for v in col] for col in news], 'categorical': [list(col) for col in codes],
                          'rows': list(range(len(y) + 1, len(y) + count + 1))}
        if expo is not None:
            inp['predict']['exposure'] = [float(v) for v in expo]
    for key, value in options.items():
        if value is not None:
            inp[key] = [float(v) for v in value] if key in ('trials', 'exposure', 'units') else value
    out = glm(inp)
    if check:
        statsmodels_check(dict(inp, name=name), out)
    CASES.append({'name': name, 'input': inp, 'output': out})
    return out


def coef(out, j):
    return out['coefficients'][j]


# Bliss's beetles (1935): beetles killed after five hours of carbon disulphide at eight doses
# (log₁₀ CS₂ mg/l), as Dobson and Barnett print them (Table 7.2), with their fits by the three links
# (Tables 7.3 and 7.5: b and its standard error, and the deviance).
DOSE = [1.6907, 1.7242, 1.7552, 1.7842, 1.8113, 1.8369, 1.8610, 1.8839]
BEETLES = [59, 60, 62, 56, 63, 59, 62, 60]
KILLED = [6, 13, 18, 28, 52, 53, 61, 60]
for link, b0, se0, b1, se1, dev in [('logit', -60.717, 5.181, 34.270, 2.912, 11.23),
                                    ('normit', -34.935, 2.648, 19.728, 1.487, 10.12),
                                    ('gompit', -39.572, 3.240, 22.041, 1.799, 3.45)]:
    out = case(f'Beetles, {link}', 'binomial', KILLED, [DOSE], trials=BEETLES, link=link, predict=[[1.8, 1.95]])
    assert printed(coef(out, 0)['coef'], b0, 3) and printed(coef(out, 1)['coef'], b1, 3), (link, out['coefficients'])
    assert printed(coef(out, 0)['se'], se0, 3) and printed(coef(out, 1)['se'], se1, 3), (link, out['coefficients'])
    assert printed(out['deviance'], dev, 2), (link, out['deviance'])

# The Challenger's field joints: whether any O-ring showed thermal distress on the 23 flights before
# the accident, by the launch temperature (°F), as Agresti fits them: 15.043 − 0.2322x (SE 7.379, 0.1082).
TEMP = [66, 70, 69, 68, 67, 72, 73, 70, 57, 63, 70, 78, 67, 53, 67, 75, 70, 81, 76, 79, 75, 76, 58]
DISTRESS = [0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 0, 1]
# The launch was at 31 °F, far below every flight before it.
out = case('Challenger O-rings, one flight a row', 'binomial', DISTRESS, [TEMP], predict=[[31, 70]])
assert out['predictions'][0]['beyond'] and not out['predictions'][1]['beyond'] and out['predictions'][0]['fit'] > 0.99
assert printed(coef(out, 0)['coef'], 15.043, 3) and printed(coef(out, 1)['coef'], -0.2322, 4), out['coefficients']
assert printed(coef(out, 0)['se'], 7.379, 3) and printed(coef(out, 1)['se'], 0.1082, 4), out['coefficients']

# The Learn article's solder joints: 40 boards at each of six peak temperatures.
PEAK = [232, 236, 240, 244, 248, 252]
DEFECTIVE = [18, 10, 12, 2, 3, 1]
out = case('Solder joints (the Learn article)', 'binomial', DEFECTIVE, [PEAK], trials=[40] * 6, units=[5], predict=[[248, 260]])
# At 248 °C the prediction is the pattern's own fit.
assert abs(out['predictions'][0]['fit'] - out['fits'][4]) < 1e-15
assert printed(coef(out, 0)['coef'], 36.54, 2) and printed(coef(out, 0)['se'], 7.38, 2)
assert printed(coef(out, 1)['coef'], -0.15833, 5) and printed(coef(out, 1)['se'], 0.03099, 5)
assert printed(coef(out, 1)['z'], -5.11, 2) and printed(coef(out, 0)['z'], 4.95, 2)
assert printed(out['regression']['lr'], 33.62, 2) and printed(out['nullDeviance'], 39.09, 2)
assert printed(out['goodness']['deviance']['chi'], 5.47, 2) and printed(out['goodness']['deviance']['p'], 0.243, 3)
assert printed(out['goodness']['pearson']['chi'], 5.49, 2) and printed(out['goodness']['pearson']['p'], 0.241, 3)
assert [round(v, 3) for v in out['fits']] == [0.452, 0.305, 0.189, 0.110, 0.061, 0.034], out['fits']
r5 = out['ratios'][0]
assert printed(r5['ratio'], 0.453, 3) and printed(r5['lower'], 0.334, 3) and printed(r5['upper'], 0.614, 3), r5
# The same boards one a row: the same coefficients, deviance tests and patterns.
rows_t, rows_y = [], []
for t, d in zip(PEAK, DEFECTIVE):
    rows_t += [t] * 40
    rows_y += [1] * d + [0] * (40 - d)
one = case('Solder joints, one board a row', 'binomial', rows_y, [rows_t])
assert one['patterns'] == 6 and printed(one['goodness']['deviance']['chi'], 5.47, 2)
assert abs(one['coefficients'][1]['coef'] - out['coefficients'][1]['coef']) < 1e-12

# The Learn article's pinholes: 16 rolls, by line speed and dryer temperature, with the area
# inspected as the exposure.
SPEED = [40, 40, 50, 50, 60, 60, 70, 70, 40, 40, 50, 50, 60, 60, 70, 70]
DRYER = [110, 130, 120, 140, 110, 130, 120, 140, 120, 140, 110, 130, 120, 140, 110, 130]
AREA = [50, 60, 55, 45, 50, 60, 40, 55, 60, 50, 45, 55, 50, 60, 45, 50]
PINHOLES = [9, 9, 10, 7, 9, 10, 16, 12, 7, 1, 10, 2, 10, 8, 14, 12]
out = case('Pinholes (the Learn article)', 'poisson', PINHOLES, [SPEED, DRYER], exposure=AREA, units=[10, 10],
           predict=([[55, 80], [125, 100]], [], [50, 100]))
assert printed(coef(out, 0)['coef'], -0.997, 3) and printed(coef(out, 0)['se'], 1.019, 3), out['coefficients']
assert printed(coef(out, 1)['coef'], 0.03016, 5) and printed(coef(out, 1)['se'], 0.00768, 5)
assert printed(coef(out, 2)['coef'], -0.01963, 5) and printed(coef(out, 2)['se'], 0.00751, 5)
assert printed(out['regression']['lr'], 22.10, 2)
assert printed(out['goodness']['deviance']['chi'], 15.01, 2) and printed(out['goodness']['deviance']['p'], 0.307, 3)
assert printed(out['goodness']['pearson']['chi'], 13.05, 2) and printed(out['goodness']['pearson']['p'], 0.444, 3)
assert printed(out['ratios'][0]['ratio'], 1.352, 3) and printed(out['ratios'][0]['lower'], 1.163, 3) and printed(out['ratios'][0]['upper'], 1.572, 3)
assert printed(out['ratios'][1]['ratio'], 0.822, 3) and printed(out['ratios'][1]['lower'], 0.709, 3) and printed(out['ratios'][1]['upper'], 0.952, 3)
assert printed(out['terms'][0]['lr'], 15.93, 2) and printed(out['terms'][1]['lr'], 6.89, 2)

# Seeded cases.
rng = np.random.default_rng(20261221)


def logistic(v):
    return 1 / (1 + math.exp(-v))


# A continuous and a three-level categorical predictor and their interaction, 60 parts a row.
n = 40
x1 = [round(float(v), 2) for v in rng.uniform(0, 10, n)]
g = [int(v) for v in rng.integers(0, 3, n)]
yb = [int(rng.random() < logistic(-1 + 0.3 * a - 0.8 * (h == 1) + 0.6 * (h == 2))) for a, h in zip(x1, g)]
case('One part a row, a factor of three levels', 'binomial', yb, [x1], [(['A', 'B', 'C'], g)], units=[2], level=0.9,
     predict=([[2.5, 5, 12]], [[0, 2, 1]]))
case('One part a row, with the interaction', 'binomial', yb, [x1], [(['A', 'B', 'C'], g)], terms=[[0], [1], [0, 1]])
case('One part a row, by the normit link', 'binomial', yb, [x1], [(['A', 'B', 'C'], g)], link='normit', predict=([[2.5, 9]], [[1, 2]]))
case('One part a row, by the gompit link', 'binomial', yb, [x1], [(['A', 'B', 'C'], g)], link='gompit', predict=([[2.5, 9]], [[1, 2]]))
# Repeated settings: two factors of two levels with a square, data of one trial a row.
s1 = [int(v) for v in rng.integers(0, 4, 80)]
s2 = [int(v) for v in rng.integers(0, 2, 80)]
ys = [int(rng.random() < logistic(-0.5 + 0.4 * a - 0.15 * a * a + 0.7 * b)) for a, b in zip(s1, s2)]
case('Repeated settings, a square and a factor', 'binomial', ys, [s1], [(['off', 'on'], s2)], terms=[[0], [0, 0], [1]])
# Events and trials with large counts.
lots = [int(v) for v in rng.integers(10 ** 8, 10 ** 9, 7)]
xs = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]
ev = [int(m * logistic(-3 + 0.4 * x) * (1 + 0.001 * float(rng.standard_normal()))) for m, x in zip(lots, xs)]
case('A billion trials a row', 'binomial', ev, [xs], trials=lots)
# Predictors a long way from 1 (statsmodels, which does not scale its columns, stops at the first
# step there, so it is not asked).
case('Predictors near 1e-100 and 1e100', 'binomial', KILLED, [[v * 1e-100 for v in DOSE], [v * 1e100 for v in range(8)]], trials=BEETLES, check=False)
# An aliased predictor: the second is twice the first.
case('An aliased predictor', 'binomial', yb, [x1, [2 * v for v in x1]], [(['A', 'B', 'C'], g)], check=False,
     predict=([[3], [6]], [[1]]))
# Poisson: two continuous predictors and a factor with an interaction.
p1 = [round(float(v), 1) for v in rng.uniform(0, 5, 36)]
p2 = [round(float(v), 0) for v in rng.uniform(100, 200, 36)]
pg = [int(v) for v in rng.integers(0, 2, 36)]
mu = [math.exp(1.5 + 0.2 * a - 0.004 * b + 0.3 * h - 0.002 * b * h) for a, b, h in zip(p1, p2, pg)]
yp = [int(rng.poisson(m)) for m in mu]
case('Defects by hours, temperature and screw', 'poisson', yp, [p1, p2], [(['large', 'small'], pg)], level=0.9)
case('Defects with the interaction', 'poisson', yp, [p1, p2], [(['large', 'small'], pg)], terms=[[0], [1], [2], [1, 2]])
# Poisson with zeros, an exposure and large counts.
expo = [round(float(v), 1) for v in rng.uniform(1, 20, 25)]
q = [round(float(v), 2) for v in rng.uniform(0, 1, 25)]
yz = [int(rng.poisson(t * math.exp(-1 + 1.2 * a))) for t, a in zip(expo, q)]
case('Counts with zeros and an exposure', 'poisson', yz, [q], exposure=expo, predict=([[0.5, 1.5]], [], [10, 0.5]))
big = [int(rng.poisson(1e7 * math.exp(0.1 * a))) for a in range(10)]
case('Counts near ten million', 'poisson', big, [list(range(10))], predict=[[4.5, 30]])

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
