"""
Reference values for StatLab's Stat › Regression › Response optimizer
(crates/statlab-engine/src/optimizer.rs), worked out with mpmath at 50
significant digits from the methods common quality software's help documents, by a
search of its own:

- Each response is fitted by least squares on the terms given, as Fit
  regression model fits it: a constant, then each term's columns (a
  categorical predictor's levels past its first as (1, 0) indicators, times
  the term's continuous values), a column aliased when what is left of it
  after the columns kept before it is at most (1e-9)² of its spread. The
  continuous predictors are coded u = (x − m)/h over the data's range, so
  each model is, at each combination of the categorical levels, a quadratic
  in u.
- Each response's desirability d (Derringer and Suich, 1980): to maximize,
  ((ŷ − L)/(T − L))ʳ between its lower limit and its target, 0 below and 1
  above; to minimize, ((U − ŷ)/(U − T))ʳ between its target and its upper
  limit; to hit a target, the rising side below T and the falling side
  above; and D = (Π dᵢ^wᵢ)^(1/Σwᵢ).
- The search, independent of the engine's: D on a much finer grid than the
  engine's (2001 points for one predictor, 301² for two, 61³ for three),
  SciPy's Nelder-Mead (its own code, with bounds) from the five best local
  maxima of the grid, and then, at each point it ends on, every set of the
  constraints near it (a response within 10⁻⁵ of its target's corner, a
  predictor within 10⁻⁵ of an end of its range) held exactly, solved by
  mpmath's findroot on the conditions of Karush, Kuhn and Tucker at 50
  digits and kept when every multiplier and every response's side check;
  the best of them is the optimum. It is unique when that system's Jacobian
  is nonsingular there.
- At the optimum each response's fit, SE = S√(x₀ᵀ(XᵀX)⁻¹x₀), the confidence
  interval fit ± t·SE and the prediction interval fit ± t·S√(1 + x₀ᵀ(XᵀX)⁻¹x₀),
  t the Student quantile solved by mpmath, and S, R², R²(adj), R²(pred).
- When no point of the grid has D above 0, a goal may still be met only
  between its points: SciPy's SLSQP maximizes the smallest margin (each
  response's share of the way from its limit to its target, at most 1, with
  each margin a constraint) from the grid's ten best points by it, and a
  setting with every margin above 0 starts the search above. When there is
  none, no setting meets every goal: the case records that, and D = 0.
- The optimum is not unique when another start ends at as high a D at
  another combination or another setting (y = x² aimed at 0.25 is met at
  x = ±0.5).

The published check: the Learn article's powder coating, whose models in
coded units are the article's own (the data carry a lack of fit and a pure
error orthogonal to them), with the optimum at 185.3 °C and 15.5 min, D
0.840, adhesion 10.82 MPa with d 0.706, the same point with adhesion twice as
important, where only D moves (to 0.793), since the thickness sits exactly on
its target; and adhesion alone at its highest, 11.32 MPa at 196.7 °C and
20 min. (The article first printed a grid's 185.6 °C and, for adhesion twice
as important, 185.2 °C and 15.6 min; this script's exact optimum corrected
both.) crates/statlab-engine/tests/optimizer.rs holds the
engine to them too.

The output is src/analyses/references/response-optimizer.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/responseOptimizer.py > src/analyses/references/response-optimizer.json
"""
import itertools, json, math, random, sys
from fractions import Fraction
import mpmath as mp
import numpy as np
from scipy import optimize, stats

mp.mp.dps = 50
ALIAS = mp.mpf('1e-9') ** 2
NEAR = 1e-5
CASES = []


def decimal(v, places=6):
    """A value rounded to these places, as the double its decimal is."""
    return float(f'{v:.{places}f}')


# ---- The models -----------------------------------------------------------------------------------

def coded(column):
    lo, hi = min(column), max(column)
    m, h = (mp.mpf(lo) + mp.mpf(hi)) / 2, (mp.mpf(hi) - mp.mpf(lo)) / 2
    return [(mp.mpf(x) - m) / h for x in column], m, h


def columns_of(inp):
    """Each column of the design: its continuous predictors and its categorical (predictor, level) pairs."""
    c = len(inp['continuous'])
    out = [([], [])]
    for term in inp['terms']:
        conts = [f for f in term if f < c]
        cats = [f - c for f in term if f >= c]
        for levels in itertools.product(*[range(1, len(inp['categorical'][g]['levels'])) for g in cats]):
            out.append((conts, list(zip(cats, levels))))
    return out


def value(column, u, codes):
    conts, cats = column
    v = mp.mpf(1)
    for f in conts:
        v *= u[f]
    for g, level in cats:
        if codes[g] != level:
            return mp.mpf(0)
    return v


def fit(inp, y, U):
    """The least squares of one response: coefficients of the kept columns, (XᵀX)⁻¹, S and the fit's summaries."""
    cols = columns_of(inp)
    n = len(y)
    codes = [[cat['codes'][i] for cat in inp['categorical']] for i in range(n)]
    X = [[value(col, [U[f][i] for f in range(len(U))], codes[i]) for i in range(n)] for col in cols]
    Y = [mp.mpf(v) for v in y]

    def residual(keep, target):
        if not keep:
            return list(target)
        A = mp.matrix([[sum(X[a][i] * X[b][i] for i in range(n)) for b in keep] for a in keep])
        rhs = mp.matrix([sum(X[a][i] * target[i] for i in range(n)) for a in keep])
        coef = mp.lu_solve(A, rhs)
        return [target[i] - sum(coef[j] * X[keep[j]][i] for j in range(len(keep))) for i in range(n)]

    keep = []
    for j, column in enumerate(X):
        mean = sum(column) / n
        size = n if j == 0 else sum((v - mean) ** 2 for v in column)
        if size == 0 or len(keep) >= n:
            continue
        left = residual(keep, column)
        if sum(v * v for v in left) <= ALIAS * size:
            continue
        keep.append(j)
    p = len(keep)
    A = mp.matrix([[sum(X[a][i] * X[b][i] for i in range(n)) for b in keep] for a in keep])
    inv = A ** -1
    b = inv * mp.matrix([sum(X[a][i] * Y[i] for i in range(n)) for a in keep])
    e = [Y[i] - sum(b[j] * X[keep[j]][i] for j in range(p)) for i in range(n)]
    sse = sum(v * v for v in e)
    ybar = sum(Y) / n
    sst = sum((v - ybar) ** 2 for v in Y)
    if sse <= (8 * mp.mpf(2) ** -52) ** 2 * sst:
        sse = mp.mpf(0)
    df = n - p
    mse = sse / df
    lev = [sum(X[keep[a]][i] * inv[a, bb] * X[keep[bb]][i] for a in range(p) for bb in range(p)) for i in range(n)]
    press = None if any(1 - h <= mp.mpf('1e-12') for h in lev) else sum((ei / (1 - h)) ** 2 for ei, h in zip(e, lev))
    return {
        'cols': [cols[j] for j in keep], 'b': [b[j] for j in range(p)], 'inv': inv, 'mse': mse, 'df': df, 'n': n,
        's': mp.sqrt(mse), 'r2': 1 - sse / sst, 'r2adj': 1 - mse / (sst / (n - 1)),
        'r2pred': None if press is None else 1 - press / sst,
    }


def quadratic(model, k, combo):
    """The model at one combination of levels: c, b and Q of c + bᵀu + uᵀQu."""
    c, bv, Q = mp.mpf(0), [mp.mpf(0)] * k, [[mp.mpf(0)] * k for _ in range(k)]
    for (conts, cats), coef in zip(model['cols'], model['b']):
        if any(combo[g] != level for g, level in cats):
            continue
        if not conts:
            c += coef
        elif len(conts) == 1:
            bv[conts[0]] += coef
        elif conts[0] == conts[1]:
            Q[conts[0]][conts[0]] += coef
        else:
            Q[conts[0]][conts[1]] += coef / 2
            Q[conts[1]][conts[0]] += coef / 2
    return c, bv, Q


def q_value(q, u):
    c, bv, Q = q
    return c + sum(bv[j] * u[j] for j in range(len(u))) + sum(Q[j][l] * u[j] * u[l] for j in range(len(u)) for l in range(len(u)))


def q_grad(q, u):
    c, bv, Q = q
    return [bv[j] + 2 * sum(Q[j][l] * u[l] for l in range(len(u))) for j in range(len(u))]


# ---- Desirability -----------------------------------------------------------------------------------

def desirability(g, y):
    L, T, U, r = g.get('lower'), g['target'], g.get('upper'), g.get('weight', 1)
    rising = lambda y: 0 if y <= L else ((y - L) / (T - L)) ** r
    falling = lambda y: 0 if y >= U else ((U - y) / (U - T)) ** r
    if g['goal'] == 'maximize':
        return 1 if y >= T else rising(y)
    if g['goal'] == 'minimize':
        return 1 if y <= T else falling(y)
    return 1 if y == T else rising(y) if y < T else falling(y)


def composite(ds, goals):
    if any(d <= 0 for d in ds):
        return 0 * ds[0]
    w = [g.get('importance', 1) for g in goals]
    return mp.exp(sum(wi * mp.log(d) for wi, d in zip(w, ds)) / sum(w))


def span(g):
    if g['goal'] == 'maximize':
        return g['target'] - g['lower']
    if g['goal'] == 'minimize':
        return g['upper'] - g['target']
    return max(g['target'] - g['lower'], g['upper'] - g['target'])


# ---- The search -------------------------------------------------------------------------------------

def grid_d(quads, goals, k):
    """D on the fine grid, in doubles: its points and values."""
    g = {0: 1, 1: 2001, 2: 301, 3: 61}[k] if k <= 3 else max(3, int(300000 ** (1 / k)))
    axis = np.linspace(-1, 1, g)
    pts = np.array(list(itertools.product(axis, repeat=k))) if k else np.zeros((1, 0))
    D = np.ones(len(pts))
    logs = np.zeros(len(pts))
    total = sum(gl.get('importance', 1) for gl in goals)
    for q, gl in zip(quads, goals):
        c, bv, Q = float(q[0]), np.array([float(v) for v in q[1]]), np.array([[float(v) for v in row] for row in q[2]])
        y = c + pts @ bv + np.einsum('ij,jk,ik->i', pts, Q, pts) if k else np.full(1, c)
        d = np.array([float(desirability(gl, float(v))) for v in y])
        D[d <= 0] = 0
        with np.errstate(divide='ignore'):
            logs += gl.get('importance', 1) * np.log(np.where(d > 0, d, 1))
    return pts, np.where(D > 0, np.exp(logs / total), 0), g


def local_maxima(values, g, k):
    out = []
    for i in range(len(values)):
        ok, stride = True, 1
        for _ in range(k):
            place = (i // stride) % g
            if (place > 0 and values[i - stride] > values[i]) or (place + 1 < g and values[i + stride] > values[i]):
                ok = False
                break
            stride *= g
        if ok:
            out.append(i)
    return out


def kkt_point(quads, goals, u0, fixed, corners, pieces):
    """The exact optimum of one set of active pieces by findroot, or None."""
    k = len(u0)
    free = [j for j in range(k) if j not in fixed]
    nf, nc = len(free), len(corners)
    if nc > nf:
        return None

    def point(z):
        u = [mp.mpf(fixed[j]) if j in fixed else None for j in range(k)]
        for a, j in enumerate(free):
            u[j] = z[a]
        return u

    def grad_f(u):
        g = [mp.mpf(0)] * k
        for i, (q, gl) in enumerate(zip(quads, goals)):
            w, r = gl.get('importance', 1), gl.get('weight', 1)
            if pieces[i] == 'rising':
                s = w * r / (q_value(q, u) - gl['lower'])
            elif pieces[i] == 'falling':
                s = -w * r / (gl['upper'] - q_value(q, u))
            else:
                continue
            for j, v in enumerate(q_grad(q, u)):
                g[j] += s * v
        return g

    def F(*z):
        u = point(z)
        g = grad_f(u)
        lam = z[nf:]
        out = []
        for j in free:
            out.append(g[j] - sum(lam[c] * q_grad(quads[i], u)[j] for c, i in enumerate(corners)))
        for i in corners:
            out.append(q_value(quads[i], u) - goals[i]['target'])
        return out

    if nf == 0:
        z = []
    else:
        z0 = [mp.mpf(u0[j]) for j in free] + [mp.mpf(0)] * nc
        try:
            if nf + nc == 1:
                z = [mp.findroot(lambda v: F(v)[0], z0[0], tol=mp.mpf(10) ** -70, maxsteps=200)]
            else:
                z = list(mp.findroot(F, z0, tol=mp.mpf(10) ** -70, maxsteps=200))
        except (ValueError, ZeroDivisionError):
            return None
        if max(abs(v) for v in F(*z)) > mp.mpf(10) ** -35:
            return None
    u = point(z)
    if any(abs(v) > 1 for v in u):
        return None
    lam = z[nf:]
    # Every response still on its piece.
    for i, (q, gl) in enumerate(zip(quads, goals)):
        y = q_value(q, u)
        if pieces[i] == 'corner':
            continue
        d = desirability(gl, y)
        if pieces[i] in ('rising', 'falling'):
            if not (0 < d < 1) or (pieces[i] == 'rising') != (y < gl['target']):
                return None
        elif d < 1:
            return None
    # Each corner's multiplier between the slopes of its sides.
    for c, i in enumerate(corners):
        gl = goals[i]
        w, r = gl.get('importance', 1), gl.get('weight', 1)
        low = 0 if gl['goal'] == 'minimize' else -w * r / (gl['target'] - gl['lower'])
        high = 0 if gl['goal'] == 'maximize' else w * r / (gl['upper'] - gl['target'])
        if not (low - mp.mpf(10) ** -30 <= lam[c] <= high + mp.mpf(10) ** -30):
            return None
    # At each held end, moving inward would not raise the objective.
    g = grad_f(u)
    for c, i in enumerate(corners):
        for j, v in enumerate(q_grad(quads[i], u)):
            g[j] -= lam[c] * v
    for j, end in fixed.items():
        if g[j] * end < -mp.mpf(10) ** -30:
            return None
    unique = False
    if nf > 0:
        try:
            J = mp.matrix(nf + nc, nf + nc)
            h = mp.mpf(10) ** -20
            base = F(*z)
            for col in range(nf + nc):
                zz = list(z)
                zz[col] += h
                for row, v in enumerate(F(*zz)):
                    J[row, col] = (v - base[row]) / h
            unique = abs(mp.det(J)) > mp.mpf(10) ** -20 * max(1, mp.mnorm(J, 1)) ** (nf + nc)
        except ZeroDivisionError:
            unique = False
    elif nc == 0:
        unique = True
    return u, unique


def margin(g, y):
    """How far a fit is inside its limits, as a share of the way to the target, at most 1: d > 0 exactly where it is."""
    rising = (y - g['lower']) / (g['target'] - g['lower']) if g.get('lower') is not None else math.inf
    falling = (g['upper'] - y) / (g['upper'] - g['target']) if g.get('upper') is not None else math.inf
    m = rising if g['goal'] == 'maximize' else falling if g['goal'] == 'minimize' else min(rising, falling)
    return min(m, 1.0)


def inside(quads, goals, k, pts, combo):
    """A setting where every d is above 0 when the grid has none: the largest smallest margin, by SciPy's
    SLSQP with each margin a constraint, from the grid's ten best points by that margin."""
    fq = [(float(q[0]), [float(v) for v in q[1]], [[float(v) for v in row] for row in q[2]]) for q in quads]
    fit = lambda q, u: q[0] + sum(u[j] * (q[1][j] + sum(q[2][j][l] * u[l] for l in range(k))) for j in range(k))
    least = lambda u: min(margin(g, fit(q, u)) for q, g in zip(fq, goals))
    order = sorted(range(len(pts)), key=lambda i: -least(list(pts[i])))
    for i in order[:10]:
        u0 = list(pts[i])
        cons = [{'type': 'ineq', 'fun': (lambda z, q=q, g=g: margin(g, fit(q, z[:k])) - z[k])} for q, g in zip(fq, goals)]
        res = optimize.minimize(lambda z: -z[k], u0 + [least(u0)], method='SLSQP', bounds=[(-1, 1)] * k + [(None, 1)],
                                constraints=cons, options={'ftol': 1e-15, 'maxiter': 500})
        u = [min(max(v, -1.0), 1.0) for v in res.x[:k]]
        if least(u) > 0:
            ds = [desirability(g, q_value(q, list(map(mp.mpf, u)))) for q, g in zip(quads, goals)]
            Dv = composite(ds, goals)
            if Dv > 0:
                return (float(Dv), combo, np.array(u), quads)
    return None


def search(quads_by_combo, goals, k):
    """The optimum: (D, combo, u, unique, met)."""
    results = []
    grids = {}
    for combo, quads in quads_by_combo.items():
        pts, D, g = grid_d(quads, goals, k)
        grids[combo] = pts
        for i in local_maxima(D, g, k):
            results.append((float(D[i]), combo, pts[i], quads))
    if all(r[0] <= 0 for r in results):
        # A goal may be met only between the grid's points.
        results = [r for combo, quads in quads_by_combo.items() if k > 0
                   for r in [inside(quads, goals, k, grids[combo], combo)] if r is not None]
        if not results:
            return None
    results.sort(key=lambda r: -r[0])
    cands = []
    total = sum(gl.get('importance', 1) for gl in goals)
    for value0, combo, start, quads in results[:5]:
        if k == 0:
            u = []
            Dv = composite([desirability(gl, q_value(q, u)) for q, gl in zip(quads, goals)], goals)
            cand = (Dv, combo, u, True)
        else:
            def neg(u):
                ds = [float(desirability(gl, float(q_value(q, list(map(mp.mpf, u)))))) for q, gl in zip(quads, goals)]
                if min(ds) <= 0:
                    return 0.0
                return -math.exp(sum(gl.get('importance', 1) * math.log(d) for d, gl in zip(ds, goals)) / total)
            res = optimize.minimize(neg, start, method='Nelder-Mead', bounds=[(-1, 1)] * k,
                                    options={'xatol': 1e-12, 'fatol': 1e-16, 'maxiter': 20000, 'maxfev': 40000})
            u0 = list(res.x)
            ys = [float(q_value(q, list(map(mp.mpf, u0)))) for q in quads]
            near_bounds = [j for j in range(k) if abs(abs(u0[j]) - 1) <= NEAR]
            near_corners = [i for i, (y, gl) in enumerate(zip(ys, goals)) if abs(y - gl['target']) <= NEAR * span(gl)]
            cand = None
            for nb in range(len(near_bounds) + 1):
                for bounds in itertools.combinations(near_bounds, nb):
                    for ncn in range(len(near_corners) + 1):
                        for corners in itertools.combinations(near_corners, ncn):
                            fixed = {j: (1 if u0[j] > 0 else -1) for j in bounds}
                            pieces = []
                            for i, (y, gl) in enumerate(zip(ys, goals)):
                                if i in corners:
                                    pieces.append('corner')
                                elif gl['goal'] == 'maximize':
                                    pieces.append('met' if y >= gl['target'] else 'rising')
                                elif gl['goal'] == 'minimize':
                                    pieces.append('met' if y <= gl['target'] else 'falling')
                                else:
                                    pieces.append('rising' if y < gl['target'] else 'falling')
                            got = kkt_point(quads, goals, u0, fixed, list(corners), pieces)
                            if got is None:
                                continue
                            u, unique = got
                            Dv = composite([desirability(gl, q_value(q, u)) for q, gl in zip(quads, goals)], goals)
                            if cand is None or Dv > cand[0]:
                                cand = (Dv, combo, u, unique)
            if cand is None:
                u = list(map(mp.mpf, u0))
                cand = (composite([desirability(gl, q_value(q, u)) for q, gl in zip(quads, goals)], goals), combo, u, False)
        cands.append(cand)
    best = None
    for cand in cands:
        if best is None or cand[0] > best[0] + mp.mpf(10) ** -30:
            best = cand
    # Not the only best point when another start reaches as high a D at another combination or setting.
    if best[3] and any(c[0] >= best[0] * (1 - mp.mpf(10) ** -20) and (c[1] != best[1] or any(abs(a - b) > 1e-8 for a, b in zip(c[2], best[2])))
                       for c in cands):
        best = (best[0], best[1], best[2], False)
    return best


def t_quantile(p, df):
    """The upper p quantile of Student's t on df degrees of freedom."""
    df = mp.mpf(df)
    sf = lambda t: mp.betainc(df / 2, mp.mpf(1) / 2, 0, df / (df + t * t), regularized=True) / 2
    return mp.findroot(lambda t: sf(t) - p, mp.mpf(stats.t.isf(float(p), float(df))))


def case(name, inp, notes=''):
    k = len(inp['continuous'])
    U, mids, halves = [], [], []
    for column in inp['continuous']:
        u, m, h = coded(column)
        U.append(u)
        mids.append(m)
        halves.append(h)
    goals = inp['responses']
    models = [fit(inp, g['y'], U) for g in goals]
    counts = [len(cat['levels']) for cat in inp['categorical']]
    combos = list(itertools.product(*[range(c) for c in counts]))
    quads = {combo: [quadratic(m, k, combo) for m in models] for combo in combos}
    found = search(quads, goals, k)
    level = mp.mpf(inp.get('level', 0.95))
    expected = {'met': found is not None}
    if found is None:
        expected.update({'composite': 0.0, 'unique': False})
        CASES.append({'name': name, 'notes': notes, 'input': inp, 'expected': expected})
        return
    D, combo, u, unique = found
    responses = []
    for model, g in zip(models, goals):
        x0 = [value(col, u, list(combo)) for col in model['cols']]
        y = sum(b * x for b, x in zip(model['b'], x0))
        h0 = sum(x0[a] * model['inv'][a, bb] * x0[bb] for a in range(len(x0)) for bb in range(len(x0)))
        se = model['s'] * mp.sqrt(h0)
        t = t_quantile((1 - level) / 2, model['df']) if model['mse'] > 0 else mp.mpf(0)
        pi = t * model['s'] * mp.sqrt(1 + h0)
        f = lambda v: None if v is None else float(v)
        responses.append({
            'n': model['n'], 's': f(model['s']), 'rSquared': f(model['r2']), 'rSquaredAdj': f(model['r2adj']),
            'rSquaredPred': f(model['r2pred']), 'fit': f(y), 'se': f(se), 'lower': f(y - t * se), 'upper': f(y + t * se),
            'piLower': f(y - pi), 'piUpper': f(y + pi), 'desirability': float(desirability(g, y)),
        })
    expected.update({
        'composite': float(D), 'unique': bool(unique), 'levels': list(combo),
        'settings': [float(mids[j] + halves[j] * u[j]) for j in range(k)] if unique else None,
        'responses': responses,
    })
    CASES.append({'name': name, 'notes': notes, 'input': inp, 'expected': expected})


def quadratic_terms(c, cat=0):
    """Fit regression model's quadratic terms: the predictors, the continuous ones' squares, every pair."""
    p = c + cat
    return [[f] for f in range(p)] + [[f, f] for f in range(c)] + [[a, b] for a in range(p) for b in range(a + 1, p)]


# ---- The cases ----------------------------------------------------------------------------------------

# The Learn article's powder coating: a 3² design with three more centre points, the models the
# article's, a lack of fit (A²B less its share of B) and a pure error orthogonal to them.
temps, times, thick, adh = [], [], [], []
centre = iter([Fraction(1, 10), Fraction(-1, 10), Fraction(1, 10), Fraction(-1, 10)])
for B in (-1, 0, 1):
    for A in (-1, 0, 1):
        temps.append(180 + 20 * A)
        times.append(15 + 5 * B)
for _ in range(3):
    temps.append(180)
    times.append(15)
for T, t in zip(temps, times):
    A, B = Fraction(T - 180, 20), Fraction(t - 15, 5)
    noise = next(centre) if A == 0 and B == 0 else Fraction(0)
    th = 24 + 3 * A + 2 * B + Fraction(8, 10) * A * B - Fraction(1, 2) * A * A + Fraction(3, 10) * A * A * B - Fraction(2, 10) * B + noise
    ad = (Fraction(105, 10) + Fraction(12, 10) * A + Fraction(6, 10) * B + Fraction(3, 10) * A * B - Fraction(9, 10) * A * A
          - Fraction(4, 10) * B * B + Fraction(15, 100) * A * A * B - Fraction(1, 10) * B + noise / 2)
    thick.append(float(th))
    adh.append(float(ad))
coating = {'continuous': [[float(v) for v in temps], [float(v) for v in times]], 'categorical': [], 'terms': quadratic_terms(2)}
thick_goal = {'goal': 'target', 'lower': 20.0, 'target': 25.0, 'upper': 30.0}
adh_goal = {'goal': 'maximize', 'lower': 8.0, 'target': 12.0}
case('coating', {**coating, 'responses': [{'y': thick, **thick_goal}, {'y': adh, **adh_goal}]},
     "The Learn article's powder coating: 185.3 °C and 15.5 min, D 0.840.")
case('coating, adhesion twice as important',
     {**coating, 'responses': [{'y': thick, **thick_goal}, {'y': adh, **adh_goal, 'importance': 2.0}]},
     "The article's FAQ: the same settings, D 0.793.")
case('coating, adhesion alone', {**coating, 'responses': [{'y': adh, **adh_goal}]},
     "The article: 11.32 MPa at 196.7 °C and 20 min, at the end of the time's range.")
case('coating, weights 2 and 0.5',
     {**coating, 'responses': [{'y': thick, **thick_goal, 'weight': 2.0}, {'y': adh, **adh_goal, 'weight': 0.5}], 'level': 0.9})
case('coating, thin film', {**coating, 'responses': [{'y': thick, 'goal': 'minimize', 'target': 21.0, 'upper': 27.0, 'weight': 3.0},
                                                       {'y': adh, **adh_goal}]})
case('coating, every goal met', {**coating, 'responses': [{'y': thick, 'goal': 'minimize', 'target': 26.0, 'upper': 30.0},
                                                            {'y': adh, 'goal': 'maximize', 'lower': 7.0, 'target': 9.0}]},
     'D = 1 on a region, so the settings are one of many.')
case('coating, no goal reachable', {**coating, 'responses': [{'y': adh, 'goal': 'maximize', 'lower': 12.0, 'target': 13.0}]},
     'Adhesion never passes 11.32 MPa, so D is 0 everywhere.')

# A spray nozzle (two levels) and its pressure: coverage up, overspray down.
rng = random.Random(20261223)
pressure, nozzle, cover, spray = [], [], [], []
for level, (a, b, c2, s0, s1) in enumerate([(78, 6.0, -0.55, 0.4, 0.55), (84, 4.0, -0.42, 0.9, 0.7)]):
    for p in (2, 3, 4, 5, 6):
        for _ in range(2):
            pressure.append(float(p))
            nozzle.append(level)
            cover.append(decimal(a + b * p + c2 * p * p + rng.gauss(0, 0.6), 2))
            spray.append(decimal(s0 + s1 * p + rng.gauss(0, 0.15), 2))
nozzles = {'continuous': [pressure], 'categorical': [{'levels': ['Fine', 'Wide'], 'codes': nozzle}], 'terms': quadratic_terms(1, 1)}
case('nozzle and pressure', {**nozzles, 'responses': [{'y': cover, 'goal': 'maximize', 'lower': 85.0, 'target': 95.0},
                                                       {'y': spray, 'goal': 'minimize', 'target': 2.0, 'upper': 5.0}]})
case('nozzle and pressure, overspray first',
     {**nozzles, 'responses': [{'y': cover, 'goal': 'maximize', 'lower': 85.0, 'target': 95.0, 'importance': 0.5},
                               {'y': spray, 'goal': 'minimize', 'target': 2.0, 'upper': 5.0, 'importance': 3.0}], 'level': 0.99})

# Three settings of a reactor on a face-centred central composite design.
rng = random.Random(20261224)
runs = [list(p) for p in itertools.product((-1, 1), repeat=3)] + [[s if j == i else 0 for j in range(3)] for i in range(3) for s in (-1, 1)] + [[0, 0, 0]] * 3
x1 = [150 + 10 * r[0] for r in runs]
x2 = [2.0 + 0.5 * r[1] for r in runs]
x3 = [40 + 5 * r[2] for r in runs]
yld = [decimal(80 + 4 * r[0] + 3 * r[1] + 1.5 * r[2] - 3 * r[0] ** 2 - 2.5 * r[1] ** 2 - r[2] ** 2 + r[0] * r[1] + rng.gauss(0, 0.5), 3) for r in runs]
imp = [decimal(1.5 + 0.4 * r[0] - 0.2 * r[1] + 0.3 * r[2] + 0.2 * r[0] ** 2 + 0.1 * r[0] * r[2] + rng.gauss(0, 0.05), 3) for r in runs]
reactor = {'continuous': [[float(v) for v in x1], x2, [float(v) for v in x3]], 'categorical': [], 'terms': quadratic_terms(3)}
case('reactor', {**reactor, 'responses': [{'y': yld, 'goal': 'maximize', 'lower': 75.0, 'target': 85.0},
                                          {'y': imp, 'goal': 'target', 'lower': 1.0, 'target': 1.5, 'upper': 2.2}]})
case('reactor, interactions model', {**reactor, 'terms': [[0], [1], [2], [0, 1], [0, 2], [1, 2]],
                                     'responses': [{'y': yld, 'goal': 'maximize', 'lower': 70.0, 'target': 90.0, 'weight': 1.5},
                                                   {'y': imp, 'goal': 'minimize', 'target': 1.0, 'upper': 2.5}]})

# Only categorical predictors: an oven and a supplier.
rng = random.Random(20261225)
oven, supplier, strength = [], [], []
for o in range(2):
    for s in range(3):
        for _ in range(3):
            oven.append(o)
            supplier.append(s)
            strength.append(decimal(50 + 3 * o + [0, 4, 2][s] + rng.gauss(0, 1), 2))
case('oven and supplier', {'continuous': [], 'categorical': [{'levels': ['A', 'B'], 'codes': oven}, {'levels': ['X', 'Y', 'Z'], 'codes': supplier}],
                           'terms': [[0], [1]], 'responses': [{'y': strength, 'goal': 'maximize', 'lower': 50.0, 'target': 60.0}]})

# A target band 0.1 wide on a response that climbs 100 across its range, and two such bands on two
# predictors, which the grid of 301² misses, so the search climbs the smallest margin to meet them.
tenths = [i / 10 for i in range(11)]
wobble = [0.3, -0.2, 0.1, -0.4, 0.2]
steep = [100 * x + wobble[i % 5] for i, x in enumerate(tenths)]
case('a narrow band', {'continuous': [tenths], 'categorical': [], 'terms': [[0]],
                       'responses': [{'y': steep, 'goal': 'target', 'lower': 50.32, 'target': 50.37, 'upper': 50.42}]},
     'A band a thousandth of the range wide, met exactly on its target.')
x1 = [i / 10 for i in range(11) for j in range(11)]
x2 = [j / 10 for i in range(11) for j in range(11)]
y1 = [10.0 * i + wobble[(i + 2 * j) % 5] for i in range(11) for j in range(11)]
y2 = [10.0 * j - wobble[(i + 2 * j) % 5] for i in range(11) for j in range(11)]
case('two narrow bands', {'continuous': [x1, x2], 'categorical': [], 'terms': [[0], [1]],
                          'responses': [{'y': y1, 'goal': 'target', 'lower': 50.32, 'target': 50.37, 'upper': 50.42},
                                        {'y': y2, 'goal': 'target', 'lower': 30.92, 'target': 30.97, 'upper': 31.02}]},
     'No point of the grid meets both; each band is met exactly on its target.')
square_x = [-1 + i / 10 for i in range(21)]
case('two best points', {'continuous': [square_x], 'categorical': [], 'terms': [[0], [0, 0]],
                         'responses': [{'y': [x * x for x in square_x], 'goal': 'target', 'lower': 0.0, 'target': 0.25, 'upper': 1.0}]},
     'y = x² aimed at 0.25: met in full at x = −0.5 and at x = 0.5, so not one best point.')

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
