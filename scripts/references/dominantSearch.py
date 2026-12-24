"""Reference values for components search and variables search (P5), in exact fractions and mpmath.

Both follow Keki and Adi Bhote, World Class Quality (2nd ed., AMACOM, 2000), the chapters on
components search and variables search. Stage 1: m readings of the best unit (or every suspect at
its best level) and of the worst; D = |median(best) − median(worst)|, d = the average of the two
ranges; stage 1 passes when every best reading beats every worst reading and D/d ≥ 1.25. Decision
limits: each median ± t(0.975, 2(m − 1))·d/d₂*, with d₂* = √(d₂² + d₃²/2) for the average of two
ranges of m values (1.81 for m = 3, as Bhote takes it with t = 2.776 on 4 degrees of freedom).
Each swap: inside both limits, unimportant; a complete reversal (each result outside its own band,
toward the other unit, and at or past the other unit's band), dominant; otherwise important. When D
is at most twice the half-width the bands overlap (bandsOverlap), and a result inside its own band
may lie inside the other's too: it is still unimportant, never a reversal. Swaps holding a member
whose own verdict is unknown, unresolved or the capping run's alone are left out of the factorial.
A swap's name may list members joined by +, a comma, a semicolon or &. With one to four important
members, every result is a cell of a 2^k factorial in them; when every cell has a result, each
effect is (1/2^(k−1))·Σ ±mean, its standard error d/d₂*·√(Σ 1/n)/2^(k−1), and its t test.

D, d, the medians, the limits and the factorial's means and effects are exact fractions of the
results as written; t by mpmath at 40 digits (the root of Student's distribution function); d₂ and
d₃ from control-charts.json, as the control charts' reference script worked them out.

The Learn articles' worked examples: the gear pumps of components search (D = 0.49, d = 0.04,
D/d = 12.25, limits ± 0.0615, the idler gear and end cover important, the capping run a complete
reversal, effects 0.291875 and 0.186875, interaction −0.001875) and the pouch seals of variables
search (D = 8.2, d = 0.65, limits ± 0.9996, C and E important, effects 5.80333 and 2.23667).

The output is src/analyses/references/dominant-search.json. Run from the repository root:

    python3 scripts/references/dominantSearch.py > src/analyses/references/dominant-search.json
"""
import json, re, sys
from fractions import Fraction
from mpmath import mp, mpf, betainc, findroot, sqrt

mp.dps = 40

CONSTANTS = json.load(open('src/analyses/references/control-charts.json'))['constants']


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


def exact(x):
    return Fraction(repr(float(x)))


def t_cdf(t, nu):
    x = nu / (nu + t * t)
    tail = betainc(nu / 2, mpf(1) / 2, 0, x, regularized=True) / 2
    return 1 - tail if t > 0 else tail


def t_quantile(p, nu):
    nu = mpf(nu)
    return findroot(lambda t: t_cdf(t, nu) - p, mpf(2))


def t_sf(t, nu):
    nu = mpf(nu)
    return betainc(nu / 2, mpf(1) / 2, 0, nu / (nu + t * t), regularized=True) / 2


def median(values):
    s = sorted(values)
    n = len(s)
    return s[n // 2] if n % 2 else (s[n // 2 - 1] + s[n // 2]) / 2


def members_of(name):
    return [part.strip() for part in re.split(r'[+,;&]', name) if part.strip()]


def search(kind, runs):
    rows = [r for r in runs if r[0] is not None or r[2] is not None or r[3] is not None]
    first = [r for r in rows if r[0] == 1]
    best = [exact(r[2]) for r in first]
    worst = [exact(r[3]) for r in first]
    m = len(best)
    mb, mw = median(best), median(worst)
    rb, rw = max(best) - min(best), max(worst) - min(worst)
    higher = mb >= mw
    big_d = abs(mb - mw)
    small_d = (rb + rw) / 2
    ratio = big_d / small_d if small_d else None
    separated = min(best) > max(worst) if higher else max(best) < min(worst)
    passes = separated and (ratio is None or ratio >= Fraction(5, 4))
    c = CONSTANTS[str(m)]
    d2 = sqrt(mpf(c['d2']) ** 2 + mpf(c['d3']) ** 2 / 2)
    df = 2 * (m - 1)
    t = t_quantile(mpf('0.975'), df)
    sigma = mpf(small_d.numerator) / small_d.denominator / d2
    half = t * sigma
    fl = lambda q: mpf(q.numerator) / q.denominator
    bb = [fl(mb) - half, fl(mb) + half]
    wb = [fl(mw) - half, fl(mw) + half]
    overlap = bb[0] <= wb[1] and wb[0] <= bb[1]

    def place(x, band, toward_low):
        if x is None:
            return 'missing'
        if band[0] <= x <= band[1]:
            return 'inside'
        return 'toward' if (x < band[0]) == toward_low else 'away'

    items, keys, swaps, swapped = [], [], [], []
    for row, r in enumerate(runs):
        if r not in rows or r[0] == 1:
            continue
        names = members_of((r[1] or '').strip())
        members = []
        for name in names:
            key = name.lower()
            if key not in keys:
                keys.append(key)
                items.append(name)
            if keys.index(key) not in members:
                members.append(keys.index(key))
        b, w = r[2], r[3]
        bp, wp = place(b, bb, higher), place(w, wb, not higher)
        brev = b is not None and (b <= wb[1] if higher else b >= wb[0])
        wrev = w is not None and (w >= bb[0] if higher else w <= bb[1])
        if 'missing' in (bp, wp):
            verdict = 'unknown'
        elif bp == wp == 'inside':
            verdict = 'unimportant'
        elif bp == wp == 'toward' and brev and wrev:
            verdict = 'dominant'
        else:
            verdict = 'important'
        swaps.append({'row': row, 'stage': r[0], 'name': (r[1] or '').strip(), 'members': members, 'best': b, 'worst': w,
                      'bestPlace': bp, 'worstPlace': wp, 'verdict': verdict})
        swapped.append((r[0], members, verdict, b, w))
    order = ['unknown', 'unimportant', 'important', 'dominant']

    def reproduced(i, group, sub):
        # A member of a group is cleared when a smaller swap without it, inside the group, gives
        # both of the group's results within the decision limits' half-width.
        (gs, gm, _, gb, gw), (ss, sm, _, sb, sw) = group, sub
        return (gs == 2 and ss == 2 and i in gm and i not in sm and set(sm) < set(gm)
                and None not in (gb, gw, sb, sw) and abs(sb - gb) <= half and abs(sw - gw) <= half)
    verdicts = []
    for i in range(len(items)):
        alone = [v for s, mem, v, _, _ in swapped if s == 2 and mem == [i]]
        top = max(alone, key=order.index) if alone else None
        if top is not None and top != 'unknown':
            verdicts.append(top)
        elif any(s == 2 and i in mem and v == 'unimportant' for s, mem, v, _, _ in swapped):
            verdicts.append('cleared')
        elif any(reproduced(i, group, sub) for group in swapped for sub in swapped):
            verdicts.append('cleared')
        elif alone:
            verdicts.append('unknown')
        elif any(s == 2 and i in mem for s, mem, _, _, _ in swapped):
            verdicts.append('unresolved')
        else:
            verdicts.append('capping')
    important = [i for i, v in enumerate(verdicts) if v in ('important', 'dominant')]
    # Only the swaps whose every member has a verdict of its own enter the factorial.
    unsure = {i for i, v in enumerate(verdicts) if v in ('unknown', 'unresolved', 'capping')}
    left_out = sum(1 for _, mem, _, _, _ in swapped if unsure & set(mem))
    swapped = [s for s in swapped if not unsure & set(s[1])]
    factorial = None
    k = len(important)
    if 0 < k <= 4:
        cells = 1 << k
        results = [[] for _ in range(cells)]
        results[cells - 1] += best
        results[0] += worst
        for _, mem, _, b, w in swapped:
            cell = sum(1 << j for j, f in enumerate(important) if f in mem)
            if b is not None:
                results[(cells - 1) & ~cell].append(exact(b))
            if w is not None:
                results[cell].append(exact(w))
        means = [sum(r) / len(r) if r else None for r in results]
        complete = all(x is not None for x in means)
        effects = []
        if complete:
            scale = 1 << (k - 1)
            spread = sqrt(sum(Fraction(1, len(r)) for r in results))
            for term in range(1, cells):
                effect = sum(((-1) ** bin(term & ~c).count('1')) * means[c] for c in range(cells)) / scale
                se = sigma * spread / scale
                tt = fl(effect) / se if se > 0 else None
                effects.append({'term': [j for j in range(k) if term >> j & 1], 'effect': effect, 'se': se, 't': tt,
                                'p': 2 * t_sf(abs(tt), df) if tt is not None else None})
        factorial = {'factors': important, 'tooMany': False, 'complete': complete,
                     'cells': [{'levels': [bool(c >> j & 1) for j in range(k)], 'n': len(results[c]), 'mean': means[c]} for c in range(cells)],
                     'missing': sum(x is None for x in means), 'leftOut': left_out, 'effects': effects}
    elif k > 4:
        factorial = {'factors': important, 'tooMany': True, 'leftOut': left_out}
    return {
        'kind': kind, 'readings': m, 'best': best, 'worst': worst, 'medianBest': mb, 'medianWorst': mw, 'rangeBest': rb,
        'rangeWorst': rw, 'higherBetter': higher, 'bigD': big_d, 'smallD': small_d, 'ratio': ratio, 'ratioNeeded': 1.25,
        'separated': separated, 'passes': passes, 'd2': d2, 'df': df, 't': t, 'sigma': sigma, 'halfWidth': half,
        'bestLimits': bb, 'worstLimits': wb, 'bandsOverlap': overlap, 'swaps': swaps, 'items': items, 'itemVerdicts': verdicts, 'important': important,
        'dominant': [i for i, v in enumerate(verdicts) if v == 'dominant'], 'factorial': factorial,
    }


def main():
    cases = []

    def case(name, kind, runs):
        cases.append({'name': name, 'command': kind,
                      'input': {'kind': kind, 'runs': [{'stage': s, 'name': n, 'best': b, 'worst': w} for s, n, b, w in runs]},
                      'output': number(search(kind, runs))})

    pumps = [
        (1, 'Start', 4.82, 4.31), (1, 'Reassembly 1', 4.79, 4.35), (1, 'Reassembly 2', 4.83, 4.33),
        (2, 'Relief valve', 4.81, 4.34), (2, 'Shaft seal', 4.80, 4.32), (2, 'Idler gear', 4.63, 4.51), (2, 'End cover', 4.53, 4.62),
        (2, 'Housing', 4.84, 4.30), (2, 'Drive gear and shaft', 4.79, 4.36), (3, 'Idler gear + End cover', 4.34, 4.80),
    ]
    case('The gear pumps (the components search article)', 'components', pumps)
    seals = [
        (1, None, 18.2, 9.6), (1, None, 17.8, 10.3), (1, None, 18.4, 10.0),
        (2, 'A + B + C + D', 15.6, 12.0), (2, 'E + F + G + H', 12.1, 15.5), (2, 'A + B', 18.0, 10.2), (2, 'C + D', 15.5, 12.1),
        (2, 'C', 15.7, 11.9), (2, 'E + F', 12.0, 15.4), (2, 'E', 11.9, 15.7), (3, 'C + E', 10.1, 18.0),
    ]
    case('The pouch seals (the variables search article)', 'variables', seals)
    # Pump noise in dB(A), lower is better: the motor dominant, with a bearing in a second case.
    noise = [
        (1, None, 61.2, 68.9), (1, None, 61.8, 69.4), (1, None, 61.5, 68.6),
        (2, 'Impeller', 61.6, 68.8), (2, 'Bearing', 62.0, 69.1), (2, 'Motor', 68.4, 62.1), (2, 'Seal', 61.4, 69.0),
        (2, 'Housing', 61.9, 68.7), (3, 'Motor', 68.7, 61.7),
    ]
    case('Noise, lower is better, a dominant motor', 'components', noise)
    case('Two important, interacting', 'components', [
        (1, None, 50.0, 40.0), (1, None, 50.6, 40.4), (1, None, 49.8, 39.9),
        (2, 'P', 46.0, 41.5), (2, 'Q', 47.5, 43.0), (2, 'R', 50.2, 40.1), (3, 'P; Q', 40.5, 49.7)])
    case('Stage 1 fails: the readings overlap', 'components', [
        (1, None, 10.0, 9.0), (1, None, 9.2, 9.6), (1, None, 10.4, 8.8), (2, 'X', 9.9, 9.1)])
    case('Stage 1 fails: D/d below 1.25', 'components', [
        (1, None, 10.0, 8.9), (1, None, 10.6, 8.2), (1, None, 9.0, 7.0), (2, 'X', 9.5, 8.6)])
    case('Four readings each, three important in a complete factorial', 'variables', [
        (1, None, 30.1, 20.2), (1, None, 29.8, 20.5), (1, None, 30.4, 19.9), (1, None, 30.0, 20.1),
        (2, 'Speed', 26.9, 23.4), (2, 'Feed', 27.8, 22.6), (2, 'Coolant', 28.6, 21.7), (2, 'Tool', 30.2, 20.3),
        (2, 'Fixture', 29.9, 20.0), (3, 'Speed, Feed, Coolant', 20.4, 29.7)])
    case('Five important, too many for the factorial', 'variables', [
        (1, None, 30.1, 20.2), (1, None, 29.8, 20.5), (1, None, 30.4, 19.9),
        (2, 'A', 27.0, 23.0), (2, 'B', 27.5, 22.8), (2, 'C', 28.0, 22.0), (2, 'D', 28.2, 22.2), (2, 'E', 27.7, 22.5), (2, 'F', 30.0, 20.1)])
    case('Four important, cells missing', 'variables', [
        (1, None, 30.1, 20.2), (1, None, 29.8, 20.5), (1, None, 30.4, 19.9),
        (2, 'A', 27.0, 23.0), (2, 'B', 27.5, 22.8), (2, 'C', 28.0, 22.0), (2, 'D', 28.2, 22.2), (2, 'G', 30.0, 20.1)])
    case('No noise in stage 1', 'components', [
        (1, None, 5.0, 3.0), (1, None, 5.0, 3.0), (2, 'A', 5.0, 3.0), (2, 'B', 4.9, 3.0), (3, 'B', 3.0, 5.0)])
    case('A missing result and a blank row', 'components', [
        (1, None, 12.4, 10.1), (None, None, None, None), (1, None, 12.6, 10.4), (1, None, 12.5, 10.2),
        (2, 'A', None, 10.3), (2, 'B', 11.0, 11.5), (2, 'b', 11.1, 11.4)])
    case('A billion off', 'components', [
        (1, None, 1e9 + 0.82, 1e9 + 0.31), (1, None, 1e9 + 0.79, 1e9 + 0.35), (1, None, 1e9 + 0.83, 1e9 + 0.33),
        (2, 'A', 1e9 + 0.63, 1e9 + 0.51), (2, 'B', 1e9 + 0.80, 1e9 + 0.34), (3, 'A', 1e9 + 0.34, 1e9 + 0.80)])
    case('Two readings each and a halved list', 'variables', [
        (1, None, 8.0, 5.0), (1, None, 8.2, 5.1), (2, 'A & B & C', 7.9, 5.2), (2, 'D & E & F', 5.6, 7.6),
        (2, 'D', 5.4, 7.8), (2, 'E & F', 8.1, 5.0)])
    case('Five readings each, one partial reversal on one side', 'components', [
        (1, None, 100.0, 90.0), (1, None, 101.0, 89.0), (1, None, 99.5, 90.5), (1, None, 100.5, 89.5), (1, None, 100.2, 90.2),
        (2, 'A', 97.0, 90.1), (2, 'B', 100.3, 99.0), (2, 'C', 103.5, 89.9)])

    # D/d 1.4: the bands overlap, so a result inside its own band also lies past the other's.
    case('Overlapping bands: inside its own band is no reversal', 'components', [
        (1, None, 20.0, 17.2), (1, None, 21.0, 18.2), (1, None, 22.0, 19.2),
        (2, 'Housing', 21.0, 18.2), (2, 'Rotor', 19.5, 19.6), (2, 'Gear', 17.5, 19.0), (2, 'Shaft', 17.0, 22.4),
        (3, 'Shaft', 17.1, 22.2)])
    case('Overlapping bands, lower is better', 'variables', [
        (1, None, 5.0, 7.0), (1, None, 6.0, 8.0), (1, None, 5.5, 7.4),
        (2, 'A', 6.4, 6.6), (2, 'B', 8.9, 4.0), (2, 'C', 5.4, 7.5)])
    case('An unknown swap left out of the factorial', 'components', [
        (1, None, 50.0, 40.0), (1, None, 50.6, 40.4), (1, None, 49.8, 39.9),
        (2, 'P', 46.0, 41.5), (2, 'Q', None, 43.0), (2, 'P + Q', 44.0, 45.0), (2, 'R + S', 46.5, 44.0), (3, 'P + T', 40.5, 49.7)])

    out = {c['name']: c['output'] for c in cases}
    lap = out['Overlapping bands: inside its own band is no reversal']
    check(lap['bandsOverlap'] and [s['verdict'] for s in lap['swaps']] == ['unimportant', 'unimportant', 'important', 'dominant', 'dominant'],
          f"overlap verdicts {[s['verdict'] for s in lap['swaps']]}")
    check(not pump['bandsOverlap'] if (pump := out['The gear pumps (the components search article)']) else False, 'pump bands apart')
    pump = out['The gear pumps (the components search article)']
    check(pump['bigD'] == 0.49 and abs(pump['smallD'] - 0.04) < 1e-15 and round(pump['ratio'], 2) == 12.25, 'pump D, d')
    check(round(pump['d2'], 2) == 1.81 and pump['df'] == 4 and round(pump['t'], 3) == 2.776, 'pump t, d2')
    check(round(pump['halfWidth'], 4) == 0.0615, 'pump half width')
    check([s['verdict'] for s in pump['swaps']] == ['unimportant'] * 2 + ['important'] * 2 + ['unimportant'] * 2 + ['dominant'], 'pump verdicts')
    effects = [round(e['effect'], 6) for e in pump['factorial']['effects']]
    check(effects == [0.186875, 0.291875, -0.001875], f'pump effects {effects}')
    seal = out['The pouch seals (the variables search article)']
    check(seal['itemVerdicts'] == ['cleared', 'cleared', 'important', 'cleared', 'important', 'cleared', 'cleared', 'cleared'], f"seal {seal['itemVerdicts']}")
    check([round(e['effect'], 5) for e in seal['factorial']['effects']] == [2.23667, 5.80333, 0.27667], 'seal effects')

    json.dump({'source': 'scripts/references/dominantSearch.py (exact fractions and mpmath at 40 digits)', 'cases': cases},
              sys.stdout, indent=1, ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
