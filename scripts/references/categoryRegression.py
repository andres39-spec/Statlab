"""Reference values for ordinal and nominal logistic regression (P11), worked out by mpmath at 50
digits.

Ordinal logistic regression (Stat › Regression › Ordinal logistic regression) fits a response of
ordered categories 1..K by the proportional odds model of McCullagh ("Regression Models for Ordinal
Data", Journal of the Royal Statistical Society B 42, 1980): g(P(Y ≤ k)) = θₖ + xᵀβ for k = 1..K−1,
with g the logit, normit (probit) or gompit (complementary log-log). Nominal logistic regression
(Stat › Regression › Nominal logistic regression) fits a response of unordered categories against a
reference event r: ln(P(Y = k)/P(Y = r)) = θₖ + xᵀβₖ for every other category. The signs are common
quality software's: a positive ordinal β makes the lower categories more likely.

Both take rows with an optional frequency, continuous and categorical predictors (each categorical
one coded (1, 0) against its first level), their products and the continuous predictors' squares,
as binary logistic regression does. The script finds the coefficients by Fisher's scoring from the
derivatives of each cell's ln πⱼₖ (the engine takes Newton's steps on the observed Hessian) until a
step changes nothing at 40 digits, and works out:

- each coefficient's standard error from the inverse of the expected information Σ mⱼπⱼₖ ggᵀ (g the
  derivatives of ln πⱼₖ), as binary logistic regression takes it and as common quality software's
  printed standard errors are, its Wald z and two-sided normal p-value; odds ratios (logit) with
  their intervals for predictors in no other term;
- the log-likelihood Σ nⱼₖ ln πⱼₖ of single observations (no multinomial coefficients), its value
  with the constants alone, G for all the slopes, each term's Wald and likelihood-ratio chi-square,
  McFadden's R² = 1 − L/L₀, AIC, AICc and BIC;
- the Pearson and deviance goodness-of-fit chi-squares over the covariate patterns on
  (patterns)(K − 1) − (coefficients) degrees of freedom;
- for ordinal data the pairs of observations in different categories that are concordant (the one in
  the lower category has the larger xᵀβ, and so the larger P(Y ≤ k)), discordant and tied, with
  Somers' D, Goodman and Kruskal's gamma and Kendall's tau-a; and the score test of proportional
  odds (Peterson and Harrell, "Partial Proportional Odds Models for Ordinal Response Variables",
  Applied Statistics 39, 1990): the score of the model with its own β for every k, at the
  proportional odds fit, against the inverse of its expected information, on (K − 2)·(slopes);
- predictions at new settings: each category's chance with the delta method's standard error and the
  interval of its logit, and whether the setting lies beyond the data; and the chances drawn across
  each predictor with the others held at their means and first levels.

Cases: Agresti's mental impairment data (Categorical Data Analysis, 2nd ed., section 7.2: the
constants −0.282, 1.213 and 2.209, life events −0.319 and socioeconomic status 1.111, with standard
errors 0.121 and 0.611 from the observed information, which this script checks too) and his
alligators' food choice (section 7.1, G² = 17.1 on 12 degrees of freedom); Ashford's coal miners
("An Approach to the Analysis of Data for Semi-Quantal Responses in Biological Assay", Biometrics
15, 1959), as McCullagh and Nelder fit them (Generalized Linear Models, 2nd ed., chapter 5); the
Learn articles' paint and fabric; and seeded data. Each fit is also held to statsmodels'
OrderedModel or MNLogit, and with two categories both are binary logistic regression.

`separation` holds seeded designs of small whole numbers with whether a finite fit exists, decided
by SciPy's linear program: there is none when some direction d ≠ 0 of the coefficients never lowers
any observation's chance (Albert and Anderson, "On the Existence of Maximum Likelihood Estimates in
Logistic Regression Models", Biometrika 71, 1984; Haberman's discussion of McCullagh, 1980).

The output is src/analyses/references/category-regression.json. Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/categoryRegression.py > src/analyses/references/category-regression.json
"""
import itertools, json, math, sys, warnings
import mpmath as mp
import numpy as np
from scipy.optimize import linprog

mp.mp.dps = 50
STEPS = 40


def number(x):
    if x is None:
        return None
    v = float(x)
    return v if math.isfinite(v) else None


def chi2_sf(x, df):
    return mp.gammainc(mp.mpf(df) / 2, mp.mpf(x) / 2, mp.inf, regularized=True) if x > 0 else mp.mpf(1)


def two_sided(z):
    return 2 * mp.ncdf(-abs(z))


def columns_of(inp, model):
    """The design's columns after the constant: each one's term, levels and predictors."""
    c = len(inp['continuous'])
    out = []
    for t in model:
        term = inp['terms'][t]
        cats = [f - c for f in term if f >= c]
        conts = [f for f in term if f < c]
        for levels in itertools.product(*[range(1, len(inp['categorical'][k]['levels'])) for k in cats]):
            out.append((t, list(levels), conts, cats))
    return out


def row_of(columns, xs, codes):
    out = []
    for _, levels, conts, cats in columns:
        v = mp.mpf(1)
        for f in conts:
            v *= mp.mpf(xs[f])
        for k, level in zip(cats, levels):
            v *= 1 if codes[k] == level else 0
        out.append(v)
    return out


def cdf(link, eta):
    """The distribution at η: P, 1 − P and the density."""
    if link == 'logit':
        p, q = 1 / (1 + mp.exp(-eta)), 1 / (1 + mp.exp(eta))
        return p, q, p * q
    if link == 'normit':
        return mp.ncdf(eta), mp.ncdf(-eta), mp.npdf(eta)
    q = mp.exp(-mp.exp(eta))
    return -mp.expm1(-mp.exp(eta)), q, mp.exp(eta) * q


def cells(kind, link, K, r, x, b):
    """A setting's chances and each one's derivative of its logarithm by every coefficient:
    ordinal b = θ₁..θ_{K−1}, β; nominal θ and β of each logit in turn."""
    M, s = K - 1, len(x)
    if kind == 'ordinal':
        slope = mp.fsum(v * g for v, g in zip(x, b[M:]))
        at = [cdf(link, b[k] + slope) for k in range(M)]
        chances, grads = [], []
        for k in range(K):
            low = at[k - 1] if k > 0 else (mp.mpf(0), mp.mpf(1), mp.mpf(0))
            high = at[k] if k < M else (mp.mpf(1), mp.mpf(0), mp.mpf(0))
            pi = low[1] - high[1] if low[0] > 0.5 else high[0] - low[0]
            g = [mp.mpf(0)] * (M + s)
            if k < M:
                g[k] += high[2] / pi
            if k > 0:
                g[k - 1] -= low[2] / pi
            for a in range(s):
                g[M + a] = (high[2] - low[2]) / pi * x[a]
            chances.append(pi)
            grads.append(g)
        return chances, grads
    others = [k for k in range(K) if k != r]
    full = [mp.mpf(1)] + list(x)
    P = len(full)
    etas = [mp.fsum(v * g for v, g in zip(full, b[m * P:(m + 1) * P])) for m in range(M)]
    top = max([mp.mpf(0)] + etas)
    total = mp.exp(-top) + mp.fsum(mp.exp(e - top) for e in etas)
    pis = [mp.exp(e - top) / total for e in etas]
    chances, grads = [mp.mpf(0)] * K, [None] * K
    chances[r] = mp.exp(-top) / total
    for m, k in enumerate(others):
        chances[k] = pis[m]
    for k in range(K):
        g = []
        for m in range(M):
            w = (1 if others[m] == k else 0) - pis[m]
            g += [w * v for v in full]
        grads[k] = g
    return chances, grads


def inverse(A):
    k = A.rows
    d = [mp.sqrt(A[i, i]) for i in range(k)]
    S = mp.matrix(k, k)
    for i in range(k):
        for j in range(k):
            S[i, j] = A[i, j] / (d[i] * d[j])
    S = S ** -1
    for i in range(k):
        for j in range(k):
            S[i, j] = S[i, j] / (d[i] * d[j])
    return S


def fit(kind, link, K, r, X, N):
    """Fisher's scoring on columns scaled by their largest value; the coefficients, their covariance,
    the log-likelihood and the chances."""
    s = len(X[0]) if X else 0
    scale = [max(abs(row[a]) for row in X) or mp.mpf(1) for a in range(s)]
    center = [mp.fsum(row[a] for row in X) / len(X) / scale[a] for a in range(s)]
    Z = [[row[a] / scale[a] - center[a] for a in range(s)] for row in X]
    totals = [sum(row[k] for row in N) for k in range(K)]
    n = sum(totals)
    M = K - 1
    if kind == 'ordinal':
        inv = {'logit': lambda p: mp.log(p / (1 - p)), 'normit': lambda p: mp.sqrt(2) * mp.erfinv(2 * p - 1), 'gompit': lambda p: mp.log(-mp.log1p(-p))}[link]
        b = [inv(mp.mpf(sum(totals[:k + 1])) / n) for k in range(M)] + [mp.mpf(0)] * s
    else:
        b = []
        for k in range(K):
            if k != r:
                b += [mp.log(mp.mpf(totals[k]) / totals[r])] + [mp.mpf(0)] * s
    P = len(b)

    def evaluate(b, information=True):
        ll, g, A, chances = mp.mpf(0), [mp.mpf(0)] * P, mp.matrix(P, P), []
        for z, counts in zip(Z, N):
            pis, grads = cells(kind, link, K, r, z, b)
            chances.append(pis)
            m = sum(counts)
            if any(p <= 0 for p in pis):
                return None
            for k in range(K):
                if counts[k]:
                    ll += counts[k] * mp.log(pis[k])
                    for a in range(P):
                        g[a] += counts[k] * grads[k][a]
                if information:
                    for a in range(P):
                        if grads[k][a] != 0:
                            for c in range(a + 1):
                                A[a, c] += m * pis[k] * grads[k][a] * grads[k][c]
        for a in range(P):
            for c in range(a):
                A[c, a] = A[a, c]
        return ll, g, A, chances

    state = evaluate(b)
    for _ in range(400):
        ll, g, A, _ = state
        V = inverse(A)
        step = [mp.fsum(V[a, c] * g[c] for c in range(P)) for a in range(P)]
        t = mp.mpf(1)
        while True:
            trial = [v + t * d for v, d in zip(b, step)]
            new = evaluate(trial)
            if new is not None and new[0] >= ll - abs(ll) * mp.mpf(10) ** -45:
                break
            t /= 2
        b, state = trial, new
        if max(abs(d) / mp.sqrt(V[a, a]) for a, d in enumerate(step)) < mp.mpf(10) ** -STEPS and t == 1:
            break
    else:
        raise ValueError('no convergence')
    ll, _, A, chances = state
    V = inverse(A)
    # Back to the columns' own units: θ = τ − Σ cₐγₐ, β = γ/scale.
    T = mp.matrix(P, P)
    if kind == 'ordinal':
        for k in range(M):
            T[k, k] = 1
            for a in range(s):
                T[k, M + a] = -center[a]
        for a in range(s):
            T[M + a, M + a] = 1 / scale[a]
    else:
        for m in range(M):
            o = m * (s + 1)
            T[o, o] = 1
            for a in range(s):
                T[o, o + 1 + a] = -center[a]
                T[o + 1 + a, o + 1 + a] = 1 / scale[a]
    own = [mp.fsum(T[a, c] * b[c] for c in range(P)) for a in range(P)]
    return own, T * V * T.T, ll, chances


def wald(b, V, own):
    A = mp.matrix([[V[a, c] for c in own] for a in own])
    v = mp.matrix([b[a] for a in own])
    return (v.T * inverse(A) * v)[0]


def tested(df, w, lr):
    return {'df': df, 'wald': number(w), 'waldP': number(chi2_sf(w, df)), 'lr': number(lr), 'lrP': number(chi2_sf(lr, df))}


def category(kind, inp):
    link, K, r = inp.get('link', 'logit'), inp['categories'], inp.get('reference', 0)
    n = len(inp['y'])
    freq = inp.get('frequencies') or [1] * n
    level = mp.mpf(inp.get('level', 0.95))
    zq = mp.sqrt(2) * mp.erfinv(level)
    c = len(inp['continuous'])
    in_model = sorted({f for t in inp['terms'] for f in t})
    # The covariate patterns, in order of their first row.
    patterns, first = {}, []
    for i in range(n):
        if freq[i] == 0:
            continue
        key = tuple(inp['continuous'][f][i] if f < c else inp['categorical'][f - c]['codes'][i] for f in in_model)
        if key not in patterns:
            patterns[key] = [0] * K
            first.append(i)
        patterns[key][inp['y'][i]] += freq[i]
    N = list(patterns.values())
    J = len(N)
    total = sum(map(sum, N))
    counts = [sum(row[k] for row in N) for k in range(K)]
    everything = list(range(len(inp['terms'])))

    def settings(i):
        return [col[i] for col in inp['continuous']], [cat['codes'][i] for cat in inp['categorical']]

    def fitted(model):
        columns = columns_of(inp, model)
        X = [row_of(columns, *settings(i)) for i in first]
        return columns, X, fit(kind, link, K, r, X, N)

    columns, X, (b, V, ll, chances) = fitted(everything)
    M, s, P = K - 1, len(columns), len(b)
    null = mp.fsum(v * mp.log(mp.mpf(v) / total) for v in counts if v)

    def stats(a):
        se = mp.sqrt(V[a, a])
        z = b[a] / se
        return {'coef': number(b[a]), 'se': number(se), 'z': number(z), 'p': number(two_sided(z))}

    def ratios(offset):
        """The odds ratios of the logit whose slopes start at `offset`."""
        out = []
        if link != 'logit':
            return out
        for f in range(c + len(inp['categorical'])):
            holding = [t for t in everything if f in inp['terms'][t]]
            if len(holding) != 1 or len(inp['terms'][holding[0]]) != 1:
                continue
            own = [a for a in range(s) if columns[a][0] == holding[0]]
            if f < c:
                u = mp.mpf(inp['units'][f] if inp.get('units') else 1)
                est, se = b[offset + own[0]] * u, mp.sqrt(V[offset + own[0], offset + own[0]]) * abs(u)
                out.append((f, u, None, None, est, se))
            else:
                at = {0: None, **{columns[a][1][0]: offset + a for a in own}}
                for la in range(1, len(at)):
                    for lb in range(la):
                        i, j = at[la], at[lb]
                        est = b[i] - (b[j] if j is not None else 0)
                        var = V[i, i] + (V[j, j] - 2 * V[i, j] if j is not None else 0)
                        out.append((f, None, la, lb, est, mp.sqrt(var)))
        return [{'predictor': f, 'unit': number(u), 'levelA': la, 'levelB': lb, 'ratio': number(mp.exp(e)),
                 'lower': number(mp.exp(e - zq * se)), 'upper': number(mp.exp(e + zq * se))} for f, u, la, lb, e, se in out]

    def own_of(t):
        """The coefficients of a term (every slope when None)."""
        mine = [a for a in range(s) if t is None or columns[a][0] == t]
        return [M + a for a in mine] if kind == 'ordinal' else [m * (s + 1) + 1 + a for m in range(M) for a in mine]

    out = {'n': total, 'rows': sum(1 for f in freq if f), 'patterns': J, 'rank': P, 'counts': counts}
    if kind == 'ordinal':
        out['link'] = link
        out['constants'] = [stats(k) for k in range(M)]
        out['coefficients'] = [{'term': col[0], 'levels': col[1], **stats(M + a), 'aliased': False} for a, col in enumerate(columns)]
        out['ratios'] = ratios(M)
    else:
        out['reference'] = r
        out['logits'] = []
        for m, k in enumerate(q for q in range(K) if q != r):
            o = m * (s + 1)
            rows = [{'term': None, 'levels': [], **stats(o), 'aliased': False}]
            rows += [{'term': col[0], 'levels': col[1], **stats(o + 1 + a), 'aliased': False} for a, col in enumerate(columns)]
            out['logits'].append({'category': k, 'coefficients': rows, 'ratios': ratios(o + 1)})
    out['logLikelihood'], out['nullLogLikelihood'] = number(ll), number(null)
    every = own_of(None)
    out['regression'] = tested(len(every), wald(b, V, every), 2 * (ll - null))
    out['terms'] = []
    for t in everything:
        rest = [u for u in everything if u != t]
        without = fitted(rest)[2][2] if rest else null
        out['terms'].append(tested(len(own_of(t)), wald(b, V, own_of(t)), 2 * (ll - without)))
    out['rSquared'] = number(1 - ll / null)
    aic = -2 * ll + 2 * P
    out['aic'] = number(aic)
    out['aicc'] = number(aic + mp.mpf(2 * P * (P + 1)) / (total - P - 1)) if total > P + 1 else None
    out['bic'] = number(-2 * ll + P * mp.log(total))
    df = J * M - P
    pearson = mp.fsum((row[k] - sum(row) * pi[k]) ** 2 / (sum(row) * pi[k]) for row, pi in zip(N, chances) for k in range(K))
    deviance = 2 * mp.fsum(row[k] * mp.log(row[k] / (sum(row) * pi[k])) for row, pi in zip(N, chances) for k in range(K) if row[k])
    line = lambda v: {'df': max(df, 0), 'chi': number(v), 'p': number(chi2_sf(v, df)) if df > 0 else None}
    out['goodness'] = {'pearson': line(pearson), 'deviance': line(deviance)}
    if kind == 'ordinal':
        score = [mp.fsum(v * b[M + a] for a, v in enumerate(x)) for x in X]
        con = dis = tie = 0
        for i, j in itertools.product(range(J), range(J)):
            pairs = sum(N[i][k] * N[j][l] for k in range(K) for l in range(k + 1, K))
            if abs(score[i] - score[j]) <= mp.mpf(10) ** -10:
                tie += pairs
            elif score[i] > score[j]:
                con += pairs
            else:
                dis += pairs
        pairs = con + dis + tie
        out['association'] = {'concordant': con, 'discordant': dis, 'ties': tie, 'somersD': number(mp.mpf(con - dis) / pairs),
                              'gamma': number(mp.mpf(con - dis) / (con + dis)) if con + dis else None,
                              'tauA': number(mp.mpf(con - dis) / (mp.mpf(total) * (total - 1) / 2))}
        out['proportional'] = None
        if K > 2 and s:
            out['proportional'] = proportional(link, K, X, N, b)
    out['predictions'] = None
    if inp.get('predict'):
        out['predictions'] = []
        # How far the data reach, with the constant and unweighted over the patterns.
        full = [[mp.mpf(1)] + x for x in X]
        G = inverse(mp.matrix([[mp.fsum(row[a] * row[d] for row in full) for d in range(s + 1)] for a in range(s + 1)]))
        reach = lambda x: mp.fsum(x[a] * G[a, d] * x[d] for a in range(s + 1) for d in range(s + 1))
        most = max(map(reach, full))
        new = inp['predict']
        for i, place in enumerate(new['rows']):
            x = row_of(columns, [col[i] for col in new['continuous']], [col[i] for col in new['categorical']])
            pis, grads = cells(kind, link, K, r, x, b)
            listed = []
            for pi, g in zip(pis, grads):
                spread = mp.sqrt(mp.fsum(g[a] * V[a, d] * g[d] for a in range(P) for d in range(P)))
                logit, wide = mp.log(pi / (1 - pi)), zq * spread / (1 - pi)
                listed.append({'fit': number(pi), 'se': number(pi * spread), 'lower': number(1 / (1 + mp.exp(wide - logit))),
                               'upper': number(1 / (1 + mp.exp(-logit - wide)))})
            out['predictions'].append({'row': place, 'category': max(range(K), key=lambda k: pis[k]), 'chances': listed,
                                       'beyond': bool(reach([mp.mpf(1)] + x) > most * (1 + mp.mpf('1e-9')))})
    out['fits'] = [{'row': i + 1, 'xs': [number(mp.mpf(col[i])) for col in inp['continuous']], 'codes': [cat['codes'][i] for cat in inp['categorical']],
                    'counts': row, 'chances': [number(v) for v in pi]} for i, row, pi in zip(first, N, chances)] if J <= 30 else None
    # The chances across each predictor, the others at their means and first levels.
    used = [i for i in range(n) if freq[i]]
    means = [float(mp.fsum(mp.mpf(col[i]) * freq[i] for i in used) / total) for col in inp['continuous']]
    present = [f - c for f in in_model if f >= c]
    combos = list(itertools.product(*[range(len(inp['categorical'][k]['levels'])) for k in present]))
    if len(combos) > 4:
        combos = combos[:1]
    out['profiles'] = []
    at = lambda xs, codes: [number(v) for v in cells(kind, link, K, r, row_of(columns, xs, codes), b)[0]]
    for f in [f for f in in_model if f < c][:4]:
        low, high = min(inp['continuous'][f][i] for i in used), max(inp['continuous'][f][i] for i in used)
        xs = [low + (high - low) * i / 40 for i in range(41)]
        for combo in combos:
            codes = [0] * len(inp['categorical'])
            for k, level_ in zip(present, combo):
                codes[k] = level_
            out['profiles'].append({'predictor': f, 'levels': [codes[k] if k in present else None for k in range(len(codes))], 'xs': xs,
                                    'chances': [at([x if g == f else means[g] for g in range(c)], codes) for x in xs]})
    for k in present[:4]:
        rows = []
        for level_ in range(len(inp['categorical'][k]['levels'])):
            codes = [0] * len(inp['categorical'])
            codes[k] = level_
            rows.append(at(means, codes))
        out['profiles'].append({'predictor': c + k, 'levels': [None] * len(inp['categorical']), 'xs': list(range(len(rows))), 'chances': rows})
    return out


def proportional(link, K, X, N, b):
    """The score test of one β for every cut, by the model g(P(Y ≤ k)) = θₖ + xᵀβₖ at the fit."""
    M, s = K - 1, len(X[0])
    scale = [max(abs(row[a]) for row in X) or mp.mpf(1) for a in range(s)]
    center = [mp.fsum(row[a] for row in X) / len(X) for a in range(s)]
    size = M * (s + 1)
    U, A = [mp.mpf(0)] * size, mp.matrix(size, size)
    for x, counts in zip(X, N):
        slope = mp.fsum(v * g for v, g in zip(x, b[M:]))
        at = [cdf(link, b[k] + slope) for k in range(M)]
        full = [mp.mpf(1)] + [(v - m) / d for v, m, d in zip(x, center, scale)]
        for k in range(K):
            low = at[k - 1] if k > 0 else (mp.mpf(0), mp.mpf(1), mp.mpf(0))
            high = at[k] if k < M else (mp.mpf(1), mp.mpf(0), mp.mpf(0))
            pi = low[1] - high[1] if low[0] > 0.5 else high[0] - low[0]
            g = {}
            for a in range(s + 1):
                if k < M:
                    g[k * (s + 1) + a] = high[2] / pi * full[a]
                if k > 0:
                    g[(k - 1) * (s + 1) + a] = -low[2] / pi * full[a]
            for i, gi in g.items():
                U[i] += counts[k] * gi
                for j, gj in g.items():
                    A[i, j] += sum(counts) * pi * gi * gj
    u = mp.matrix(U)
    chi = (u.T * inverse(A) * u)[0]
    df = (K - 2) * s
    return {'df': df, 'chi': number(chi), 'p': number(chi2_sf(chi, df))}


CASES = []


def statsmodels_check(kind, inp, out):
    """The same fit by statsmodels, whose ordered model is P(Y ≤ k) = F(θₖ − xᵀβ)."""
    import statsmodels.api as sm
    from statsmodels.miscmodels.ordinal_model import OrderedModel
    from scipy import stats
    n = len(inp['y'])
    columns = columns_of(inp, range(len(inp['terms'])))
    freq = inp.get('frequencies') or [1] * n
    rows = [i for i in range(n) for _ in range(freq[i])]
    X = np.array([[float(v) for v in row_of(columns, [col[i] for col in inp['continuous']], [cat['codes'][i] for cat in inp['categorical']])] for i in rows])
    mean, sd = X.mean(0), X.std(0)
    Z = (X - mean) / sd
    y = np.array([inp['y'][i] for i in rows])
    with warnings.catch_warnings():
        warnings.simplefilter('ignore')
        if kind == 'ordinal':
            if inp['link'] == 'gompit':
                return
            m = OrderedModel(y, Z, distr={'logit': 'logit', 'normit': 'probit'}[inp['link']])
            res = m.fit(method='bfgs', disp=0, maxiter=2000, gtol=1e-9)
            ours = [-q['coef'] for q in out['coefficients']]
        else:
            order = [inp['reference']] + [k for k in range(inp['categories']) if k != inp['reference']]
            res = sm.MNLogit(np.array([order.index(v) for v in y]), sm.add_constant(Z)).fit(method='newton', disp=0, maxiter=200, tol=1e-12)
            for m, logit in enumerate(out['logits']):
                theirs, ses = res.params[1:, m] / sd, res.bse[1:, m] / sd
                for q, v, e in zip(logit['coefficients'][1:], theirs, ses):
                    assert abs(q['coef'] - v) < 1e-6 * e + 1e-7 * abs(v), (inp['name'], q, v)
                    assert abs(q['se'] - e) < 1e-5 * e, (inp['name'], q, e)
    if kind == 'ordinal':
        for q, v, d in zip(out['coefficients'], res.params[:len(ours)] / sd, sd):
            assert abs(-q['coef'] - v) < 1e-3 * q['se'], (inp['name'], q, v)
    assert abs(res.llf - out['logLikelihood']) < 1e-6 * abs(res.llf), (inp['name'], res.llf, out['logLikelihood'])


def case(name, kind, inp, check=True):
    inp.setdefault('continuous', [])
    inp.setdefault('categorical', [])
    predictors = len(inp['continuous']) + len(inp['categorical'])
    inp.setdefault('terms', [[f] for f in range(predictors)])
    inp.setdefault('categories', max(inp['y']) + 1)
    inp['continuous'] = [[float(v) for v in col] for col in inp['continuous']]
    if kind == 'ordinal':
        inp.setdefault('link', 'logit')
    if 'predict' in inp:
        conts, cats = inp['predict']
        rows = len((conts or cats)[0])
        inp['predict'] = {'continuous': [[float(v) for v in col] for col in conts], 'categorical': cats, 'rows': [n + 1000 for n in range(rows)]}
    out = category(kind, inp)
    if check:
        statsmodels_check(kind, dict(inp, name=name), out)
    CASES.append({'name': name, 'kind': kind, 'input': inp, 'output': out})
    return out


def table(xs, counts):
    """The rows of a table of counts: the settings repeated for each category, with frequencies."""
    K = len(counts[0])
    rows = [(x, k, v) for x, row in zip(xs, counts) for k, v in enumerate(row)]
    return {'y': [k for _, k, _ in rows], 'frequencies': [v for _, _, v in rows], 'categories': K}, [x for x, _, _ in rows]


def printed(value, shown, places):
    return abs(round(value, places) - shown) < 0.5 * 10 ** -places


# Agresti's mental impairment (section 7.2): 40 adults' impairment (well, mild, moderate, impaired),
# their life events index and socioeconomic status (1 high, 0 low).
MENTAL = ('1 1 1 1 1 9 1 1 4 1 1 3 1 0 2 1 1 0 1 0 1 1 1 3 1 1 3 1 1 7 1 0 1 1 0 2 2 1 5 2 0 6 2 1 3 2 0 1 2 1 8 2 1 2 2 0 5 2 1 5 2 1 9 2 0 3 '
          '2 1 3 2 1 1 3 0 0 3 1 4 3 0 3 3 0 9 3 1 6 3 0 4 3 0 3 4 1 8 4 1 2 4 1 7 4 0 5 4 0 4 4 0 4 4 1 8 4 0 8 4 0 9')
flat = [int(v) for v in MENTAL.split()]
impairment, ses, life = [v - 1 for v in flat[::3]], flat[1::3], flat[2::3]
mental = {'y': impairment, 'continuous': [life, ses], 'predict': ([[0, 9, 4.3], [1, 0, 0.5]], [])}
out = case("Agresti's mental impairment", 'ordinal', mental)
assert [round(q['coef'], 3) for q in out['constants']] == [-0.282, 1.213, 2.209], out['constants']
assert [round(q['coef'], 3) for q in out['coefficients']] == [-0.319, 1.111], out['coefficients']


def observed_errors(inp, out):
    """The standard errors from the observed information, by differences of the score in mpmath."""
    K = inp['categories']
    b = [mp.mpf(q['coef']) for q in out['constants'] + out['coefficients']]
    X = [[mp.mpf(col[i]) for col in inp['continuous']] for i in range(len(inp['y']))]
    h = mp.mpf(10) ** -15

    def score(b):
        return [mp.fsum(cells('ordinal', inp['link'], K, 0, x, b)[1][k][a] for x, k in zip(X, inp['y'])) for a in range(len(b))]
    P = len(b)
    A = mp.matrix(P, P)
    for a in range(P):
        up, down = score([v + h * (c == a) for c, v in enumerate(b)]), score([v - h * (c == a) for c, v in enumerate(b)])
        for c in range(P):
            A[a, c] = -(up[c] - down[c]) / (2 * h)
    V = inverse(A)
    return [float(mp.sqrt(V[a, a])) for a in range(P)]


# Agresti prints the standard errors of the observed information; StatLab's, 0.119 and 0.614, are the
# expected information's, as binary logistic regression's are.
errors = observed_errors(mental, out)
assert round(errors[3], 3) == 0.121 and round(errors[4], 3) == 0.611, errors
case("Agresti's mental impairment, normit", 'ordinal', dict(mental, link='normit', predict=([[0, 9], [1, 0]], [])))
case("Agresti's mental impairment, gompit", 'ordinal', dict(mental, link='gompit', predict=([[0, 9], [1, 0]], [])))

# Ashford's coal miners (1959), by years at the coal face: normal, simple and severe pneumoconiosis, as McCullagh and
# Nelder fit them in ln(years).
YEARS = [5.8, 15.0, 21.5, 27.5, 33.5, 39.5, 46.0, 51.5]
MINERS = [[98, 0, 0], [51, 2, 1], [34, 6, 3], [35, 5, 8], [32, 10, 9], [23, 7, 8], [12, 6, 10], [4, 2, 5]]
rows, years = table(YEARS, MINERS)
out = case('Coal miners by years', 'ordinal', dict(rows, continuous=[years], units=[10]))
rows, logs = table([math.log(v) for v in YEARS], MINERS)
out = case('Coal miners by the logarithm of the years', 'ordinal', dict(rows, continuous=[logs]))
assert [round(q['coef'], 3) for q in out['constants']] == [9.676, 10.582] and round(out['coefficients'][0]['coef'], 3) == -2.597, out

# Agresti's alligators (section 7.1): the main food of 219 alligators by lake and size, added over sex.
FOODS = ['fish', 'invertebrate', 'reptile', 'bird', 'other']
LAKES = ['George', 'Hancock', 'Oklawaha', 'Trafford']
ALLIGATORS = [[[16, 19, 1, 2, 3], [17, 1, 0, 1, 3]], [[23, 4, 2, 2, 8], [7, 0, 1, 3, 5]], [[5, 11, 1, 0, 3], [13, 8, 6, 1, 0]],
              [[5, 11, 2, 1, 5], [8, 7, 6, 3, 5]]]
y, lake, size, freq = [], [], [], []
for i, by_size in enumerate(ALLIGATORS):
    for small, foods in zip([1, 0], by_size):
        for k, v in enumerate(foods):
            y.append(k), lake.append(i), size.append(small), freq.append(v)
out = case("Agresti's alligators", 'nominal', {
    'y': y, 'frequencies': freq, 'reference': 0, 'categorical': [{'levels': ['> 2.3 m', '≤ 2.3 m'], 'codes': size}, {'levels': LAKES, 'codes': lake}],
    'predict': ([], [[1, 0], [2, 1]])})
assert out['n'] == 219 and round(out['goodness']['deviance']['chi'], 1) == 17.1 and out['goodness']['deviance']['df'] == 12, out['goodness']
invertebrate = [round(q['coef'], 2) for q in out['logits'][0]['coefficients']]
assert invertebrate == [-1.55, 1.46, -1.66, 0.94, 1.12], invertebrate
assert [round(q['se'], 3) for q in out['logits'][0]['coefficients'][1:]] == [0.396, 0.613, 0.472, 0.491]
case("Agresti's alligators, against other food", 'nominal', {
    'y': y, 'frequencies': freq, 'reference': 4, 'categorical': [{'levels': ['> 2.3 m', '≤ 2.3 m'], 'codes': size}, {'levels': LAKES, 'codes': lake}],
    'terms': [[1]], 'level': 0.9})

# The Learn articles' worked examples.
rows, visc = table([18, 20, 22, 24, 26], [[29, 1, 0], [23, 7, 0], [19, 8, 3], [10, 18, 2], [6, 13, 11]])
out = case('Paint finish (the Learn article)', 'ordinal', dict(rows, continuous=[visc], predict=([[21, 30]], [])))
rows, speed = table([20, 25, 30, 35], [[24, 14, 2], [22, 15, 3], [17, 11, 12], [9, 7, 24]])
out = case('Fabric defects (the Learn article)', 'nominal', dict(rows, continuous=[speed], reference=0, units=[5], predict=([[27, 45]], [])))

# Seeded cases.
rng = np.random.default_rng(20261227)


def draws(kind, n, K, continuous, categorical, slopes, link='logit'):
    """Seeded categories from a model of the predictors."""
    y = []
    for i in range(n):
        eta = sum(b * col[i] for b, col in zip(slopes, continuous)) + sum(cat['effects'][cat['codes'][i]] for cat in categorical)
        if kind == 'ordinal':
            cuts = [(-2 + 4 * (k + 1) / K) + eta for k in range(K - 1)]
            u = float(rng.random())
            y.append(sum(1 for t in cuts if u > 1 / (1 + math.exp(-t))))
        else:
            weights = np.array([math.exp(0.6 * k * eta / K) for k in range(K)])
            y.append(int(rng.choice(K, p=weights / weights.sum())))
    return y


n = 60
x1 = [round(float(v), 2) for v in rng.uniform(0, 10, n)]
x2 = [round(float(v), 1) for v in rng.uniform(-3, 3, n)]
g = [int(v) for v in rng.integers(0, 3, n)]
h = [int(v) for v in rng.integers(0, 2, n)]
G = {'levels': ['A', 'B', 'C'], 'codes': g}
H = {'levels': ['day', 'night'], 'codes': h}
for kind in ('ordinal', 'nominal'):
    ys = draws(kind, n, 4, [[v - 5 for v in x1], x2], [dict(G, effects=[0, 0.8, -0.5]), dict(H, effects=[0, 0.4])], [0.25, -0.3])
    extra = {'reference': 3} if kind == 'nominal' else {}
    case(f'One part a row, {kind}, two factors', kind, {'y': ys, 'continuous': [x1, x2], 'categorical': [G, H], 'units': [2, 0.5], 'level': 0.9,
                                                        'predict': ([[5, 14], [0, -2]], [[0, 2], [1, 0]]), **extra})
    y3 = [min(v, 2) for v in ys]
    extra = {'reference': 1} if kind == 'nominal' else {}
    case(f'One part a row, {kind}, a square and an interaction', kind,
         {'y': y3, 'continuous': [x1], 'categorical': [H], 'terms': [[0], [0, 0], [1], [0, 1]], 'predict': ([[3, 9]], [[1, 0]]), **extra})
    case(f'A predictor a billion off, {kind}', kind, {'y': y3, 'continuous': [[1e9 + v for v in x1]], **extra}, check=False)
    case(f'Predictors near 1e-150 and 1e150, {kind}', kind, {'y': y3, 'continuous': [[v * 1e-150 for v in x1], [v * 1e150 for v in x2]], **extra}, check=False)
    # Two categories: binary logistic regression.
    y2 = [int(v > 1) for v in ys]
    case(f'Two categories, {kind}', kind, {'y': y2, 'continuous': [x1], 'categorical': [G], 'predict': ([[5]], [[1]]), **({'reference': 1} if kind == 'nominal' else {})})
    # Large counts and five categories.
    rows, xs = table([1, 2, 3, 4, 5, 6], [[int(1e8 * (1 + 0.3 * math.sin(3 * i + 5 * k)) * (k + 1)) for k in range(5)] for i in range(6)])
    case(f'Hundreds of millions of parts, {kind}', kind, dict(rows, continuous=[xs], **({'reference': 0} if kind == 'nominal' else {})), check=False)
ys = [min(v, 2) for v in draws('ordinal', n, 5, [x2], [], [0.8])]
case('One part a row, normit', 'ordinal', {'y': ys, 'link': 'normit', 'continuous': [x2], 'categorical': [G], 'predict': ([[1, -9]], [[1, 0]])})
case('One part a row, gompit', 'ordinal', {'y': ys, 'link': 'gompit', 'continuous': [x2], 'categorical': [G], 'predict': ([[1, -9]], [[1, 0]])})
# Nearly separated: one part in a thousand stands between the settings and a perfect split.
for link in ('logit', 'normit', 'gompit'):
    rows, xs = table([0, 1, 2], [[1000, 1, 0], [1, 1000, 1], [0, 1, 1000]])
    case(f'Nearly separated, {link}', 'ordinal', dict(rows, link=link, continuous=[xs]), check=False)
rows, xs = table([0, 1, 2], [[1000, 1, 1], [1, 1000, 1], [1, 1, 1000]])
case('Nearly separated, nominal', 'nominal', dict(rows, reference=2, categorical=[{'levels': ['a', 'b', 'c'], 'codes': xs}]), check=False)


def separated(kind, K, r, X, y):
    """Whether some direction of the coefficients never lowers an observation's chance: the linear
    program max Σt, aᵀd ≥ t, 0 ≤ t ≤ 1, whose best value is 0 or at least 1."""
    M, s = K - 1, len(X[0])
    A = set()
    for x, k in zip(X, y):
        if kind == 'ordinal':
            for cut, sign in ((k, 1), (k - 1, -1)):
                if 0 <= cut < M:
                    A.add(tuple([sign * (m == cut) for m in range(M)] + [sign * v for v in x]))
        else:
            others = [q for q in range(K) if q != r]
            for l in range(K):
                if l != k:
                    row = []
                    for q in others:
                        w = (q == k) - (q == l)
                        row += [w] + [w * v for v in x]
                    A.add(tuple(row))
    A = np.array(sorted(A), float)
    m, p = A.shape
    res = linprog(np.r_[np.zeros(p), -np.ones(m)], A_ub=np.c_[-A, np.eye(m)], b_ub=np.zeros(m), bounds=[(None, None)] * p + [(0, 1)] * m, method='highs')
    assert res.status == 0, res.message
    assert -res.fun < 1e-7 or -res.fun > 0.999, res.fun
    return bool(-res.fun > 0.5)


DESIGNS = []
while len(DESIGNS) < 600:
    kind = ('ordinal', 'nominal')[len(DESIGNS) % 2]
    K = int(rng.integers(2, 5))
    s = int(rng.integers(1, 4))
    n = int(rng.integers(4 * K, 14 * K))
    wide = int(rng.integers(2, 9))
    X = rng.integers(0, wide, (n, s))
    drift = X @ rng.normal(0, 1, s)
    noise = float(rng.choice([0, 0.2, 0.5, 1, 2]))
    values = drift + noise * drift.std() * rng.normal(0, 1, n)
    y = np.digitize(values, np.quantile(values, [(k + 1) / K for k in range(K - 1)]))
    if kind == 'nominal':
        y = rng.permutation(K)[y]
    if len(set(y.tolist())) < K or np.linalg.matrix_rank(np.c_[np.ones(n), X]) < s + 1:
        continue
    r = int(rng.integers(0, K))
    DESIGNS.append({'kind': kind, 'categories': K, 'reference': r, 'y': y.tolist(), 'continuous': X.T.tolist(), 'separated': separated(kind, K, r, X.tolist(), y.tolist())})
apart = sum(d['separated'] for d in DESIGNS)
assert 150 < apart < 450, apart

json.dump({'cases': CASES, 'separation': DESIGNS}, sys.stdout, ensure_ascii=False, allow_nan=False)
