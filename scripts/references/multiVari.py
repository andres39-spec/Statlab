"""Reference values for the multi-vari chart and the variability chart (P5), by mpmath at 40 digits.

Both take a response grouped by one to four factors, outermost first; each combination of the
factors' levels that has values is a cell, and the cells sharing their first few levels a group.

- Each cell's and group's count, mean, median, standard deviation (n − 1), smallest and largest.
- The families of variation of a multi-vari study (Seder, "Diagnosis with Diagrams", Industrial
  Quality Control, 1950; and the Learn article): at each level, the range of the children's
  centers (means or medians) within each group of the level above, averaged over the groups with
  two children or more; within the cells, the average range of their values.
- The variance components of the random-effects analysis of variance on balanced data (Searle,
  Casella and McCulloch, Variance Components, 1992, ch. 4; Montgomery, Design and Analysis of
  Experiments, 8th ed., sections 13.4 and 14.1): the nested model's sums of squares from the
  departures of each group's mean from its parent's, the crossed model's from the marginal means
  by inclusion and exclusion over the subsets of each term, the error what the terms leave (with
  one value a cell, the deepest term itself); E(MS_T) = σ²_e + Σ_{U ⊇ T} (N/cells_U)·σ²_U solved
  as one linear system, each component below 0 shown as 0 and the shares of the total so kept.

This script works every number from the data in exact fractions and mpmath, by those formulas,
independently of the engine's recursion of effects (crates/statlab-engine/src/multi_vari.rs).

The Learn articles' worked examples: the lathe's shafts (multi-vari-chart.md: within-piece 0.0135,
piece-to-piece 0.0041, time-to-time 0.0012 mm) and the juice fillers (variability-chart.md:
filler means 500.91 and 501.72 mL, the 30 bottles' standard deviation 0.83 mL, nozzle 3 of filler 2
with 1.42 mL).

The output is src/analyses/references/multi-vari.json. Run from the repository root:

    python3 scripts/references/multiVari.py > src/analyses/references/multi-vari.json
"""
import itertools, json, random, sys
from fractions import Fraction
from mpmath import mp, mpf, sqrt, matrix, lu_solve

mp.dps = 40


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def number(v):
    if v is None or isinstance(v, (bool, int, str)):
        return v
    if isinstance(v, list):
        return [number(x) for x in v]
    if isinstance(v, dict):
        return {key: number(x) for key, x in v.items()}
    return float(v)


def exact(v):
    return Fraction(v)


def mean(values):
    return sum(values, Fraction(0)) / len(values)


def median(values):
    s = sorted(values)
    n = len(s)
    return s[n // 2] if n % 2 else (s[n // 2 - 1] + s[n // 2]) / 2


def sd(values):
    if len(values) < 2:
        return None
    m = mean(values)
    return sqrt(mpf(sum(((v - m) ** 2 for v in values), Fraction(0)) / (len(values) - 1)))


def spread(values):
    return max(values) - min(values)


def analyze(levels, rows, values, center, model):
    k = len(levels)
    ys = [exact(v) for v in values]
    n = len(ys)
    leaves = {}
    for row, path in enumerate(rows):
        leaves.setdefault(tuple(path), []).append(row)
    paths = sorted(leaves)
    cv = [[ys[r] for r in leaves[p]] for p in paths]
    pick = (lambda vs: median(vs)) if center == 'median' else (lambda vs: mean(vs))
    cells = [dict(n=len(v), mean=mean(v), median=median(v), center=pick(v), sd=sd(v), min=min(v), max=max(v)) for v in cv]
    groups = []
    group_values = []
    for depth in range(1, k):
        spans = []
        for i, p in enumerate(paths):
            if spans and spans[-1][0] == p[:depth]:
                spans[-1][2] = i
            else:
                spans.append([p[:depth], i, i])
        level = []
        vals = []
        for prefix, first, last in spans:
            v = [y for c in cv[first:last + 1] for y in c]
            vals.append((prefix, v))
            level.append(dict(n=len(v), mean=mean(v), median=median(v), center=pick(v), first=first, last=last))
        groups.append(level)
        group_values.append(vals)
    families = []
    for depth in range(1, k + 1):
        if depth == k:
            children = [(p, pick(v)) for p, v in zip(paths, cv)]
        else:
            children = [(p, pick(v)) for p, v in group_values[depth - 1]]
        by_parent = {}
        for p, c in children:
            by_parent.setdefault(p[:depth - 1], []).append(c)
        ranges = [spread(v) for v in by_parent.values() if len(v) >= 2]
        families.append(dict(range=mean(ranges) if ranges else None, groups=len(ranges)))
    within = [spread(v) for v in cv if len(v) >= 2]
    out = dict(n=n, mean=mean(ys), median=median(ys), sd=sd(ys), center=center, cells=cells,
               groups=groups, families=families, within=mean(within) if within else None, withinCells=len(within))
    comp, missing = components(k, rows, ys, paths, cv, group_values, model)
    out['components'] = comp
    out['missing'] = missing
    return out


def subsets(term):
    return [s for r in range(len(term) + 1) for s in itertools.combinations(term, r)]


def components(k, rows, ys, paths, cv, group_values, model):
    n = len(ys)
    per = len(cv[0])
    if any(len(v) != per for v in cv):
        return None, 'unbalanced'
    full = tuple(range(k))

    def marginal(term):
        """Each row's mean over the rows sharing its levels of the factors in term."""
        cells = {}
        for row, y in enumerate(ys):
            cells.setdefault(tuple(rows[row][f] for f in term), []).append(y)
        means = {key: mean(v) for key, v in cells.items()}
        return [means[tuple(rows[row][f] for f in term)] for row in range(n)], len(cells)

    grand = mean(ys)
    if model == 'nested':
        for depth in range(k):
            counts = {}
            for p in paths:
                counts.setdefault(p[:depth], set()).add(p[:depth + 1])
            sizes = {len(c) for c in counts.values()}
            if len(sizes) != 1:
                return None, 'unbalanced'
        terms = [tuple(range(d)) for d in range(1, k + 1)]
        means = {(): ([grand] * n, 1)}
        for t in terms:
            means[t] = marginal(t)
        # Each group's mean less its parent's.
        ss = {t: sum(((a - b) ** 2 for a, b in zip(means[t][0], means[t[:-1]][0])), Fraction(0)) for t in terms}
        cells = {t: means[t][1] for t in terms}
    else:
        present = 1
        for f in range(k):
            present *= len({p[f] for p in paths})
        if present != len(paths):
            return None, 'notCrossed'
        terms = sorted((t for t in subsets(full) if t), key=lambda t: (len(t), t))
        means = {t: marginal(t) for t in subsets(full)}
        ss, cells = {}, {}
        for t in terms:
            effect = [Fraction(0)] * n
            for s in subsets(t):
                sign = (-1) ** (len(t) - len(s))
                effect = [e + sign * m for e, m in zip(effect, means[s][0])]
            ss[t] = sum((e * e for e in effect), Fraction(0))
            cells[t] = means[t][1]
    df = {}
    for t in terms:
        if model == 'nested':
            df[t] = cells[t] - (cells[t[:-1]] if len(t) > 1 else 1)
        else:
            # The crossed term's degrees of freedom, the product of (levels − 1).
            d = 1
            for f in t:
                d *= len({p[f] for p in paths}) - 1
            df[t] = d
    error_term = None
    if per == 1:
        terms = [t for t in terms if t != full]
        error_term = list(full)
    # A term with no degrees of freedom (a factor with one level, and the interactions it enters)
    # has no mean square; its sum of squares is 0, and it is left out of the model.
    dropped = [list(t) for t in terms if df[t] == 0]
    terms = [t for t in terms if df[t] > 0]
    check(all(ss[tuple(t)] == 0 for t in dropped), 'a dropped term explains nothing')
    total_ss = sum(((y - grand) ** 2 for y in ys), Fraction(0))
    error_ss = total_ss - sum(ss[t] for t in terms)
    error_df = n - 1 - sum(df[t] for t in terms)
    if error_df < 1:
        return None, 'noError'
    error_ms = error_ss / error_df
    ms = {t: ss[t] / df[t] for t in terms}
    # E(MS_T) − σ²_e = Σ_{U ⊇ T} (N/cells_U)·σ²_U, one linear system.
    m = len(terms)
    a = matrix(m, m)
    rhs = matrix(m, 1)
    for i, t in enumerate(terms):
        rhs[i] = mpf(ms[t] - error_ms)
        for j, u in enumerate(terms):
            if set(t) <= set(u):
                a[i, j] = mpf(n) / cells[u]
    est = lu_solve(a, rhs) if m else []
    kept = [max(mpf(0), est[i]) for i in range(m)]
    total = sum(kept) + mpf(error_ms)
    share = lambda v: v / total if total > 0 else None
    sources = [dict(term=list(t), df=df[t], ss=ss[t], ms=ms[t], estimate=est[i], variance=kept[i], share=share(kept[i]))
               for i, t in enumerate(terms)]
    error = dict(term=error_term, df=error_df, ss=error_ss, ms=error_ms, estimate=error_ms, variance=error_ms, share=share(mpf(error_ms)))
    return dict(model=model, sources=sources, error=error, total=total, dropped=dropped), None


cases = []


def case(name, command, factors, values, center='mean', model='nested'):
    """factors: each value's level names, outermost first; the levels are numbered in their order
    of first appearance, as the builder numbers them after sorting the names."""
    k = len(factors[0])
    names = [sorted({row[f] for row in factors}, key=lambda x: (isinstance(x, str), x)) for f in range(k)]
    rows = [[names[f].index(row[f]) for f in range(k)] for row in factors]
    levels = [len(nm) for nm in names]
    inp = dict(levels=levels, rows=rows, values=values)
    if command == 'multiVari':
        inp['center'] = center
    else:
        inp['model'] = model
    out = analyze(levels, rows, values, center if command == 'multiVari' else 'mean', model)
    cases.append(dict(name=name, command=command, input=inp, output=number(out)))
    return out


def lathe():
    """The Learn article's 12 shafts: time, shaft, end."""
    data = [('7:00', 1, 20.012, 19.998), ('7:00', 2, 20.009, 19.996), ('7:00', 3, 20.014, 20.001),
            ('9:00', 1, 20.010, 19.997), ('9:00', 2, 20.013, 20.000), ('9:00', 3, 20.011, 19.996),
            ('11:00', 1, 20.015, 20.002), ('11:00', 2, 20.012, 19.997), ('11:00', 3, 20.010, 19.998),
            ('13:00', 1, 20.011, 19.996), ('13:00', 2, 20.014, 20.001), ('13:00', 3, 20.012, 19.999)]
    order = {'7:00': 1, '9:00': 2, '11:00': 3, '13:00': 4}
    factors, values = [], []
    for time, shaft, head, tail in data:
        for end, v in (('Headstock', head), ('Tailstock', tail)):
            factors.append((order[time], shaft, end))
            values.append(v)
    return factors, values


def fillers():
    data = {(1, 1): [500.8, 501.3, 500.5, 501.0, 500.9], (1, 2): [501.2, 500.7, 501.0, 501.4, 500.8],
            (1, 3): [500.6, 501.1, 500.9, 500.4, 501.0], (2, 1): [501.5, 501.0, 501.3, 501.7, 501.2],
            (2, 2): [501.1, 501.6, 501.4, 500.9, 501.3], (2, 3): [502.9, 500.8, 503.6, 501.4, 504.1]}
    factors, values = [], []
    for (filler, nozzle), bottles in data.items():
        for v in bottles:
            factors.append((filler, nozzle))
            values.append(v)
    return factors, values


def main():
    lf, lv = lathe()
    out = case('The lathe shafts (the Learn article)', 'multiVari', lf, lv)
    fam = [float(f['range']) for f in out['families']]
    check(round(fam[2], 4) == 0.0135 and round(fam[1], 4) == 0.0041 and round(fam[0], 4) == 0.0012, f'families {fam}')
    case('The lathe shafts by their medians', 'multiVari', lf, lv, center='median')
    case('The lathe shafts by time and shaft alone, two ends a shaft', 'multiVari', [f[:2] for f in lf], lv)
    case('The lathe shafts by time alone', 'multiVari', [f[:1] for f in lf], lv)
    rng = random.Random(5)
    # Hours, five shafts an hour, three positions a shaft, two readings at each: four factors.
    f4, v4 = [], []
    for hour in range(1, 4):
        drift = rng.gauss(0, 0.004)
        for shaft in range(1, 4):
            piece = rng.gauss(0, 0.002)
            for pos in ('A', 'B', 'C'):
                taper = {'A': 0.003, 'B': 0, 'C': -0.003}[pos]
                for rep in (1, 2):
                    f4.append((hour, shaft, pos, rep))
                    v4.append(round(25 + drift + piece + taper + rng.gauss(0, 0.001), 4))
    case('Four factors, one value a cell', 'multiVari', f4, v4)
    case('Three factors, two values a cell', 'multiVari', [f[:3] for f in f4], v4)
    case('Three factors, two values a cell, by medians', 'multiVari', [f[:3] for f in f4], v4, center='median')
    uneven_f, uneven_v = [f[:3] for f in f4][:-1], v4[:-1]
    case('Three factors, a value missing (unbalanced)', 'multiVari', uneven_f, uneven_v)
    # Shafts numbered through the study (nested by name), one hour with only two shafts.
    nf, nv = [], []
    shaft = 0
    for hour in range(1, 5):
        for _ in range(3 if hour != 3 else 2):
            shaft += 1
            for pos in (1, 2):
                nf.append((hour, shaft, pos))
                nv.append(round(rng.gauss(10, 0.2), 3))
    case('Shafts numbered through, an hour short (unbalanced)', 'multiVari', nf, nv)
    # One factor, replicates.
    of, ov = [], []
    for g in ('North', 'South', 'East'):
        for _ in range(4):
            of.append((g,))
            ov.append(round(rng.gauss(50 + (g == 'East') * 2, 1), 2))
    case('One factor, four values a level', 'multiVari', of, ov)
    case('A billion off', 'multiVari', lf, [1e9 + (v - 20) for v in lv])
    case('Values near 1e-150', 'multiVari', lf, [v * 1e-150 for v in lv])
    case('Values near 1e140', 'multiVari', lf, [v * 1e140 for v in lv])
    # A component below 0: shafts that differ less than their ends would explain.
    zf, zv = [], []
    for hour in (1, 2):
        for shaft in (1, 2, 3):
            for pos in (1, 2):
                zf.append((hour, shaft, pos))
                zv.append(10 + (0.5 if pos == 1 else -0.5) + 0.01 * ((shaft * 7 + hour * 3) % 5))
    out = case('A component below 0', 'multiVari', zf, zv)
    check(any(s['estimate'] < 0 for s in out['components']['sources']), 'a negative component')

    ff, fv = fillers()
    out = case('The juice fillers (the Learn article)', 'variability', ff, fv)
    check(round(float(out['groups'][0][0]['mean']), 2) == 500.91 and round(float(out['groups'][0][1]['mean']), 2) == 501.72, 'filler means')
    check(round(float(out['sd']), 2) == 0.83, 'overall sd')
    check(round(float(out['cells'][5]['sd']), 2) == 1.42 and round(float(out['cells'][0]['sd']), 2) == 0.29, 'cell sds')
    case('The juice fillers, crossed', 'variability', ff, fv, model='crossed')
    # Nozzles numbered through: not crossed.
    case('Nozzles numbered through, crossed refused', 'variability', [(f, (f - 1) * 3 + z) for f, z in ff], fv, model='crossed')
    case('Nozzles numbered through, nested', 'variability', [(f, (f - 1) * 3 + z) for f, z in ff], fv)
    # A crossed gage-like study: operator, part, two readings; and a third factor.
    gf, gv = [], []
    for op in ('Ana', 'Ben', 'Cy'):
        bias = {'Ana': 0, 'Ben': 0.02, 'Cy': -0.01}[op]
        for part in range(1, 6):
            for rep in (1, 2):
                gf.append((op, part))
                gv.append(round(5 + 0.1 * part + bias + rng.gauss(0, 0.01), 3))
    case('Operators by parts, two readings, crossed', 'variability', gf, gv, model='crossed')
    case('Operators by parts, two readings, nested', 'variability', gf, gv)
    case('Operators by parts, one reading, crossed', 'variability', gf[::2], gv[::2], model='crossed')
    tf, tv = [], []
    for day in (1, 2):
        for op in ('Ana', 'Ben'):
            for part in (1, 2, 3):
                for rep in (1, 2):
                    tf.append((day, op, part))
                    tv.append(round(7 + 0.3 * part + 0.05 * day + (op == 'Ben') * 0.04 + rng.gauss(0, 0.02), 3))
    case('Three factors crossed, two readings', 'variability', tf, tv, model='crossed')
    case('Three factors crossed, one reading', 'variability', tf[::2], tv[::2], model='crossed')
    case('Fillers, a bottle missing (unbalanced)', 'variability', ff[:-1], fv[:-1])
    case('Fillers a billion off, crossed', 'variability', ff, [1e9 + v - 500 for v in fv], model='crossed')
    case('Fillers near 1e-140', 'variability', ff, [v * 1e-140 for v in fv])
    # A factor with one level has no degrees of freedom: it and its interactions are left out.
    one_f = [('A', 1), ('A', 1), ('A', 2), ('A', 2), ('A', 3), ('A', 3)]
    one_v = [1, 2, 10, 11, 20, 21]
    out = case('One operator, crossed', 'variability', one_f, one_v, model='crossed')
    c = out['components']
    check(c['dropped'] == [[0], [0, 1]] and [s['term'] for s in c['sources']] == [[1]], f"one operator {c['dropped']}")
    check(abs(c['sources'][0]['share'] - mpf('0.9945')) < 1e-4, f"part share {c['sources'][0]['share']}")
    out = case('One operator, nested', 'variability', one_f, one_v)
    check(out['components']['dropped'] == [[0]] and abs(out['components']['sources'][0]['share'] - mpf('0.9945')) < 1e-4, 'nested one')
    case('One operator, one reading, crossed', 'variability', one_f[::2], one_v[::2], model='crossed')
    out = case('Three factors crossed, one day', 'variability', [f for f in tf if f[0] == 1], [v for f, v in zip(tf, tv) if f[0] == 1],
               model='crossed')
    check(out['components']['dropped'] == [[0], [0, 1], [0, 2], [0, 1, 2]], 'one day crossed')
    # One shaft an hour: the shafts within hours have no degrees of freedom.
    sf = [(h, 1, end) for h in (1, 2, 3) for end in ('Head', 'Tail') for _ in (1, 2)]
    sv = [5.1, 5.2, 4.8, 4.7, 5.6, 5.5, 5.0, 5.1, 4.9, 5.0, 4.6, 4.4]
    out = case('One shaft an hour, nested', 'multiVari', sf, sv)
    check(out['components']['dropped'] == [[0, 1]], f"one shaft {out['components']['dropped']}")
    case('One hour, nested', 'multiVari', [(1, s, e) for _, s, e in lf], lv)

    json.dump({'source': 'scripts/references/multiVari.py (mpmath at 40 digits)', 'cases': cases}, sys.stdout, indent=1, ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
