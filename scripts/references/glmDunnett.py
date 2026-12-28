"""
Reference values for the comparisons with a control (Dunnett's) of a factor's fitted means in
StatLab's Stat › ANOVA › General linear model (`with_control` in
crates/statlab-engine/src/fit_regression.rs, on crates/statlab-core/src/dunnett.rs).

The model, its least squares and the fitted means are generalLinearModel.py's: the difference of
level i's fitted mean from the control's is cᵢᵀb, cᵢ the difference of their rows, with variance
σ²cᵢᵀ(XᵀX)⁻¹cᵢ and, with the difference of level j, the covariance σ²cᵢᵀ(XᵀX)⁻¹cⱼ, taken here as it
stands, where the engine takes it from three variances. With S on ν degrees of freedom, the
statistics Tᵢ = cᵢᵀb/SEᵢ are, when the means are equal, jointly Student's t with those
correlations ρᵢⱼ. When every ρᵢⱼ is a product λᵢλⱼ with each λ² below 1 the statistics are independent
given one normal variable, so Dunnett's own integral gives their distribution exactly (Hsu,
Multiple Comparisons: Theory and Methods, Chapman & Hall, 1996, chapter 7, calls it a one-way
structure): one or two comparisons always have it, and so do the means of a balanced design and of
a one-way layout of any sizes. Otherwise no comparisons are given: `exact` is false. |T| does not
know its statistic's sign, so two-sided comparisons take a negative λ too, one-sided ones do not.

Here λᵢ² = ρᵢⱼρᵢₖ/ρⱼₖ for the first pair j, k, checked against every correlation at 30 digits, and
dunnettTests.py's integral at 40 digits, two different numbers of nodes agreeing, takes λ²/(1 − λ²) as
a level's size against a control of one. SciPy's multivariate_t, Genz's randomized quasi-Monte
Carlo integration of the correlations themselves, agrees with each p-value and with the critical
value's tail within 2e-3. In a one-way layout they are one-way ANOVA's own (dunnettTests.py) to 25
digits.

The data are Montgomery's battery life (Design and Analysis of Experiments, 8th ed., Example 5.1)
and fiber strength (section 15.3), Dunnett's blood counts (Journal of the American Statistical
Association 50, 1955) and seeded designs.

The output is src/analyses/references/glm-dunnett.json. Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/glmDunnett.py > src/analyses/references/glm-dunnett.json
"""
import json, os, random, sys
import mpmath as mp
import numpy as np
from scipy import stats

HERE = os.path.dirname(os.path.abspath(__file__))


def load(name, end):
    """The functions of another reference script, without its cases."""
    source = open(os.path.join(HERE, name), encoding='utf-8').read().split(end)[0]
    space = {'__name__': name}
    exec(compile(source, name, 'exec'), space)
    return space


GLM = load('generalLinearModel.py', "\n# ---- Montgomery's battery life")
DUNNETT = load('dunnettTests.py', '\n# --- The distribution ---')
mp.mp.dps = 40
design, solve, code, t_sf, number, check = (GLM[name] for name in ('design', 'solve', 'code', 't_sf', 'number', 'check'))
CASES = []


def loadings(R, two):
    """Each comparison's λ², or None when the correlations are no products."""
    m = len(R)
    if not two and any(R[i][j] < 0 for i in range(m) for j in range(i)):
        return None
    if m == 1:
        return [mp.mpf(1) / 2]
    if m == 2:
        return [abs(R[0][1])] * 2
    squares = []
    for i in range(m):
        j, k = [j for j in range(m) if j != i][:2]
        squares.append(R[i][j] * R[i][k] / R[j][k])
    if not all(0 <= v < 1 for v in squares):
        return None
    held = all(abs(R[i][j] ** 2 - squares[i] * squares[j]) < mp.mpf(10) ** -30 for i in range(m) for j in range(i))
    # A product of signs too.
    signs = all(R[i][j] * R[j][k] * R[i][k] > 0 for i in range(m) for j in range(i) for k in range(j))
    return squares if held and signs else None


def with_control(inp):
    y = [mp.mpf(v) for v in inp['y']]
    c, cats = len(inp['continuous']), inp['categorical']
    factor, control, alternative = (inp['control'][name] for name in ('factor', 'level', 'alternative'))
    columns = design(inp)
    keep = list(range(len(columns)))
    b, V, e = solve([column[0] for column in columns], y, keep)
    nu = len(y) - len(keep)
    s = mp.sqrt(mp.fsum(v * v for v in e) / nu)
    centers = [mp.fsum(mp.mpf(v) for v in col) / len(col) for col in inp['continuous']]
    levels = len(cats[factor]['levels'])

    def row(level):
        out = []
        for _, _, own, factors, covariates in columns:
            v = mp.mpf(1)
            for k, column in zip(factors, own):
                v *= code(levels, level, column) if k == factor else 0
            for f in covariates:
                v *= centers[f]
            out.append(v)
        return out

    rows = [row(level) for level in range(levels)]
    others = [level for level in range(levels) if level != control]
    contrasts = [[x - x0 for x, x0 in zip(rows[level], rows[control])] for level in others]
    p = len(keep)
    cov = [[mp.fsum(ci[a] * V[a, d] * cj[d] for a in range(p) for d in range(p)) for cj in contrasts] for ci in contrasts]
    R = [[cov[i][j] / mp.sqrt(cov[i][i] * cov[j][j]) for j in range(len(others))] for i in range(len(others))]
    two, sign = alternative == 'not-equal', -1 if alternative == 'less' else 1
    alpha = round(1 - inp['level'], 12)
    out = {'term': inp['terms'].index([c + factor]), 'factor': factor, 'critical': None, 'confidence': None, 'exact': False, 'pairs': []}
    squares = loadings(R, two)
    if squares is None:
        return out, R
    # Equal ones equal to the last digit, so that they count as one size.
    sizes = [mp.mpf(mp.nstr(v / (1 - v), 28)) for v in squares]
    d = DUNNETT['critical'](alpha, 1, sizes, nu, two)
    out |= {'exact': True, 'critical': number(d)}
    out['confidence'] = number(1 - 2 * t_sf(d, nu) if two else 1 - t_sf(d, nu))
    shape = [[float(v) for v in line] for line in R]
    joint = stats.multivariate_t(shape=shape, df=nu, seed=1955)

    def rough(t):
        ends = np.full(len(others), float(t))
        return 1 - (joint.cdf(ends, lower_limit=-ends) if two else joint.cdf(ends))

    check(abs(rough(d) - alpha) < 2e-3, f"SciPy's multivariate t at the critical value: {rough(d)} against {alpha}")
    for i, level in enumerate(others):
        diff = mp.fsum(b[a] * contrasts[i][a] for a in range(p))
        se = s * mp.sqrt(cov[i][i])
        t = diff / se
        toward = abs(t) if two else sign * t
        value = DUNNETT['tail'](toward, 1, sizes, nu, two)
        again = DUNNETT['tail'](toward, 1, sizes, nu, two, 1.3)
        check(abs(value / again - 1) < mp.mpf(10) ** -17, f'the p-value on finer nodes: {value} {again}')
        check(abs(rough(toward) - value) < 2e-3, f"SciPy's multivariate t: {rough(toward)} against {value}")
        out['pairs'].append({
            'i': control, 'j': level, 'diff': number(diff), 'se': number(se),
            'lower': number(diff - d * se) if alternative != 'less' else None, 'upper': number(diff + d * se) if alternative != 'greater' else None,
            't': number(t), 'p': number(value),
        })
    return out, R


def case(name, y, categorical, terms, control, continuous=(), factor=0, alternative='not-equal', level=0.95, exact=True):
    inp = {
        'y': list(y), 'continuous': [list(col) for col in continuous],
        'categorical': [{'levels': list(levels), 'codes': list(codes)} for levels, codes in categorical],
        'terms': [list(t) for t in terms], 'level': level,
        'control': {'factor': factor, 'level': control, 'alternative': alternative},
    }
    out, R = with_control(inp)
    check(out['exact'] == exact, f'{name}: exact is {out["exact"]}, with correlations {[[mp.nstr(v, 6) for v in line] for line in R]}')
    CASES.append({'name': name, 'input': inp, 'output': out})
    print(name, file=sys.stderr)
    return out


# ---- Published data ------------------------------------------------------------------------------

LIFE = [
    [[130, 155, 74, 180], [34, 40, 80, 75], [20, 70, 82, 58]],
    [[150, 188, 159, 126], [136, 122, 106, 115], [25, 70, 58, 45]],
    [[138, 110, 168, 160], [174, 120, 150, 139], [96, 82, 60, 104]],
]
cells = [(v, m, t) for m, temps in enumerate(LIFE) for t, values in enumerate(temps) for v in values]
life = [v for v, _, _ in cells]
MATERIAL, TEMPERATURE = (['1', '2', '3'], [m for _, m, _ in cells]), (['15', '70', '125'], [t for _, _, t in cells])
battery = case('battery life, the materials against 1', life, [MATERIAL, TEMPERATURE], [[0], [1], [0, 1]], 0)
# A balanced design's means have the correlation ½ of equal sizes, 12 values each.
check(abs(battery['critical'] - number(DUNNETT['critical'](0.05, 12, [12, 12], 27, True))) < 1e-14, "the battery's critical value")
case('battery life, main effects, temperatures above 125 °F', life, [MATERIAL, TEMPERATURE], [[0], [1]], 2, factor=1, alternative='greater')

FIBER_Y = [36, 41, 39, 42, 49, 40, 48, 39, 45, 44, 35, 37, 42, 34, 32]
FIBER_X = [20, 25, 24, 25, 32, 22, 28, 22, 30, 28, 21, 23, 26, 21, 15]
MACHINE = (['1', '2', '3'], [i // 5 for i in range(15)])
case('fiber strength by machine and diameter', FIBER_Y, [MACHINE], [[0], [1]], 0, continuous=[FIBER_X])
case('fiber strength, lower than machine 2 at 90%', FIBER_Y, [MACHINE], [[0], [1]], 1, continuous=[FIBER_X], alternative='less', level=0.9)
case('fiber strength a billion off', [v + 1e9 for v in FIBER_Y], [MACHINE], [[0], [1]], 0, continuous=[[v + 1e9 for v in FIBER_X]])

BLOOD = [[7.40, 8.50, 7.20, 8.24, 9.84, 8.32], [9.76, 8.80, 7.68, 9.36], [12.80, 9.68, 12.16, 9.20, 10.55]]
counts = [v for values in BLOOD for v in values]
DRUG = (['control', 'drug A', 'drug B'], [i for i, values in enumerate(BLOOD) for _ in values])
blood = case("Dunnett's blood counts", counts, [DRUG], [[0]], 0)
used = [mp.mpf(4), mp.mpf(5)]
for pair, printed in zip(blood['pairs'], DUNNETT and [DUNNETT['tail'](mp.mpf(blood['pairs'][k]['t']), 6, used, 12, True) for k in range(2)]):
    check(abs(pair['p'] / number(printed) - 1) < 1e-14, "the blood counts' one-way p-values")

# ---- Seeded designs ------------------------------------------------------------------------------

rng = random.Random(1955)
line = [(rng.randrange(4), rng.randrange(3), round(rng.uniform(10, 30), 1)) for _ in range(40)]
strength = [round(50 + [0, 1.5, -2, 4][a] + [0, 1, -1][b] + 0.3 * x + rng.gauss(0, 1.5), 2) for a, b, x in line]
OVEN, SHIFT = (['A', 'B', 'C', 'D'], [a for a, _, _ in line]), (['1', '2', '3'], [b for _, b, _ in line])
WARMTH = [x for _, _, x in line]
ovens = [a for a, _, _ in line]
case('unequal ovens with a covariate, four levels', strength, [OVEN], [[0], [1]], 0, continuous=[WARMTH])
case('one way, unequal ovens', strength, [OVEN], [[0]], 2, alternative='greater', level=0.99)
case('ovens by shift, unbalanced, the shifts against 2', strength, [OVEN, SHIFT], [[0], [1], [0, 1]], 1, factor=1)
case('two levels', strength[:16], [(['low', 'high'], [int(x > 20) for x in WARMTH[:16]])], [[0], [1]], 1, continuous=[[a / 2 for a in ovens[:16]]])

plants = [(i % 5, round(rng.uniform(1, 9), 2)) for i in range(33)]
yields = [round(20 + [0, 1, 3, -2, 1][a] + 0.8 * x + rng.gauss(0, 1), 2) for a, x in plants]
PLANT = (['P', 'Q', 'R', 'S', 'T'], [a for a, _ in plants])
case('five plants with a covariate: no product', yields, [PLANT], [[0], [1]], 0, continuous=[[x for _, x in plants]], exact=False)
even = [(a, b) for a in range(5) for b in range(3) for _ in range(2)]
case('five levels by three, balanced', [round(10 + a % 3 + b / 2 + rng.gauss(0, 0.8), 2) for a, b in even],
     [(['P', 'Q', 'R', 'S', 'T'], [a for a, _ in even]), (['1', '2', '3'], [b for _, b in even])], [[0], [1], [0, 1]], 4)

json.dump({'source': 'scripts/references/glmDunnett.py', 'cases': CASES}, sys.stdout, ensure_ascii=False, indent=1)
print()
