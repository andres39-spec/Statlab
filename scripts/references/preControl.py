"""Reference values for Pre-Control (P5), by mpmath at 30 digits and rule sequences traced by hand.

Pre-Control (Stat › Dominant-Cause Tools › Pre-Control), after Satterthwaite, "A simple, effective
process control method" (Rath & Strong report 54-1, 1954), and Bhote and Bhote, World Class Quality
(2nd ed., 2000, ch. 15):

- Zones: with both limits, the pre-control lines at LSL + T/4 and USL − T/4 (T = USL − LSL); green
  between them (a reading on a line is green), yellow from a line to its limit (a reading on a
  limit is yellow), red beyond the limits. Readings are set against the lines and limits in exact
  fractions of their shortest digits as written, so 13.63 lies on the line of 13.54 to 13.66. With one limit, the line halfway between the limit and
  the target (0 for an upper limit with no target), green on the safe side.
- Qualification: five greens in a row; a yellow restarts the count, a second yellow in a row or a
  red calls for an adjustment and a new qualification.
- Running, two consecutive readings at a time: both green or one green and one yellow continue;
  both yellow on one side adjust; yellows on opposite sides stop to reduce the variation; any red
  stops. Each signal sends the process back to qualification.
- The chance of each decision for a normal process: centered at Cpk 1.0, 1.33, 1.67 and 2.0
  (σ = T/(6·Cpk), or (limit − target)/(3·Cpk) with one limit) and at the readings' own mean and
  standard deviation, each with the chance a pair signals once the mean sits on a pre-control line
  (the nearer one with both limits).

The Learn article's shafts (12.00 ± 0.06 mm) and its table of chances (Cp 1.00: green 86.6%,
yellow 13.1%, a pair calls for action 2.25%, five greens first 48.8%; Cp 1.33: 95.4%, 4.6%, 0.22% (the article had printed 0.23%),
79.0%; Cp 1.67: 98.8%, 1.2%, 0.015%, 94.0%; Cp 2.00: 99.7%, 0.27%, 0.001%, 98.7%) are checked.

The output is src/analyses/references/pre-control.json. Run from the repository root:

    python3 scripts/references/preControl.py > src/analyses/references/pre-control.json
"""
import json, random, sys
from fractions import Fraction
from mpmath import mp, mpf, ncdf, sqrt, fsum, inf

mp.dps = 30

CPKS = [1.0, 1.33, 1.67, 2.0]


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


def zones_of(lsl, usl, target):
    if lsl is not None and usl is not None:
        l, u = mpf(lsl), mpf(usl)
        q = (u - l) / 4
        return 'both', {'lsl': l, 'usl': u, 'lower': l + q, 'upper': u - q}, l + 2 * q
    if usl is not None:
        base = mpf(target if target is not None else 0)
        u = mpf(usl)
        return 'upper', {'lsl': None, 'usl': u, 'lower': None, 'upper': base + (u - base) / 2}, base
    l, base = mpf(lsl), mpf(target)
    return 'lower', {'lsl': l, 'usl': None, 'lower': l + (base - l) / 2, 'upper': None}, base


def written(x):
    """A value as it is written: the exact fraction of its shortest digits."""
    return None if x is None else Fraction(repr(float(x)))


def exact_zones(lsl, usl, target):
    """The limits and lines in exact fractions of the values as written, so a reading written on a
    line lies on it, as on paper."""
    l, u, t = written(lsl), written(usl), written(target)
    if l is not None and u is not None:
        return {'lsl': l, 'usl': u, 'lower': l + (u - l) / 4, 'upper': u - (u - l) / 4}
    if u is not None:
        base = t if t is not None else Fraction(0)
        return {'lsl': None, 'usl': u, 'lower': None, 'upper': base + (u - base) / 2}
    return {'lsl': l, 'usl': None, 'lower': l + (t - l) / 2, 'upper': None}


def zone(z, x):
    x = written(x)
    if z['usl'] is not None and x > z['usl']:
        return 'redHigh'
    if z['lsl'] is not None and x < z['lsl']:
        return 'redLow'
    if z['upper'] is not None and x > z['upper']:
        return 'yellowHigh'
    if z['lower'] is not None and x < z['lower']:
        return 'yellowLow'
    return 'green'


def rules(z, readings):
    present = [(i, x) for i, x in enumerate(readings) if x is not None]
    steps, qualifying, count, last_yellow = [], True, 0, False
    pairs, stretch, stretches = 0, 0, []
    tally = {'qualified': 0, 'continues': 0, 'adjustments': 0, 'stops': 0, 'variationStops': 0, 'qualificationAdjustments': 0}
    k = 0
    while k < len(present):
        if qualifying:
            i, x = present[k]
            c = zone(z, x)
            yellow, red = c.startswith('yellow'), c.startswith('red')
            side = None
            if red or (yellow and last_yellow):
                count, last_yellow, decision = 0, False, 'adjust'
                tally['qualificationAdjustments'] += 1
                side = 'high' if c.endswith('High') else 'low'
            elif yellow:
                count, last_yellow, decision = 0, True, 'restart'
            else:
                count += 1
                last_yellow = False
                if count == 5:
                    qualifying, stretch, decision = False, 0, 'qualified'
                    tally['qualified'] += 1
                else:
                    decision = 'count'
            steps.append({'phase': 'qualification', 'readings': [i], 'decision': decision, 'count': count, 'side': side})
            k += 1
        else:
            if k + 1 >= len(present):
                steps.append({'phase': 'running', 'readings': [present[k][0]], 'decision': 'incomplete', 'count': None, 'side': None})
                break
            (i, a), (j, b) = present[k], present[k + 1]
            ca, cb = zone(z, a), zone(z, b)
            pairs += 1
            stretch += 1
            side = None
            if ca.startswith('red') or cb.startswith('red'):
                red = ca if ca.startswith('red') else cb
                decision, side = 'stop', ('high' if red.endswith('High') else 'low')
                tally['stops'] += 1
            elif ca.startswith('yellow') and cb.startswith('yellow'):
                if ca == cb:
                    decision, side = 'adjust', ('high' if ca.endswith('High') else 'low')
                    tally['adjustments'] += 1
                else:
                    decision = 'stopVariation'
                    tally['variationStops'] += 1
            else:
                decision = 'continue'
                tally['continues'] += 1
            if decision != 'continue':
                qualifying, count, last_yellow = True, 0, False
                stretches.append(stretch)
            steps.append({'phase': 'running', 'readings': [i, j], 'decision': decision, 'count': None, 'side': side})
            k += 2
    return steps, tally, pairs, stretches, qualifying, count


def chances(z, mu, sigma):
    def t(x, missing):
        return missing if x is None else (x - mu) / sigma
    l = t(z['lsl'], -inf)
    ll = t(z['lower'] if z['lower'] is not None else z['lsl'], -inf)
    ul = t(z['upper'] if z['upper'] is not None else z['usl'], inf)
    u = t(z['usl'], inf)
    g = ncdf(ul) - ncdf(ll)
    yl, yh = ncdf(ll) - ncdf(l), ncdf(u) - ncdf(ul)
    r = ncdf(l) + (1 - ncdf(u))
    return {
        'pGreen': g, 'pYellow': yl + yh, 'pRed': r,
        'pContinue': g ** 2 + 2 * g * (yl + yh), 'pAdjust': yl ** 2 + yh ** 2, 'pStop': 2 * yl * yh + 1 - (1 - r) ** 2,
        'pQualify': g ** 5,
    }


def near_line(z, mu):
    if z['lower'] is not None and z['upper'] is not None:
        return z['lower'] if mu - z['lower'] < z['upper'] - mu else z['upper']
    return z['lower'] if z['lower'] is not None else z['upper']


def row(z, cpk, mu, sigma, own):
    r = chances(z, mu, sigma)
    r['pCatch'] = 1 - chances(z, near_line(z, mu), sigma)['pContinue']
    r.update({'cpk': cpk, 'own': own, 'mean': mu, 'sigma': sigma})
    return r


def pre_control(inp):
    readings = inp['readings']
    lsl, usl, target = inp.get('lsl'), inp.get('usl'), inp.get('target')
    sides, z, center = zones_of(lsl, usl, target)
    exact = exact_zones(lsl, usl, target)
    steps, tally, pairs, stretches, qualifying, count = rules(exact, readings)
    zones = [zone(exact, x) if x is not None else None for x in readings]
    present = [mpf(x) for x in readings if x is not None]
    table = []
    for cpk in CPKS:
        if sides == 'both':
            sigma = (z['usl'] - z['lsl']) / (6 * mpf(cpk))
        elif sides == 'upper':
            sigma = (z['usl'] - center) / (3 * mpf(cpk))
        else:
            sigma = (center - z['lsl']) / (3 * mpf(cpk))
        table.append(row(z, cpk, center, sigma, False))
    estimate = None
    if len(present) >= 2:
        n = len(present)
        m = fsum(present) / n
        s = sqrt(fsum((x - m) ** 2 for x in present) / (n - 1))
        if s > 0:
            if sides == 'both':
                cpk = min(z['usl'] - m, m - z['lsl']) / (3 * s)
            elif sides == 'upper':
                cpk = (z['usl'] - m) / (3 * s)
            else:
                cpk = (m - z['lsl']) / (3 * s)
            estimate = {'n': n, 'mean': m, 'sd': s, 'cpk': cpk}
            table.append(row(z, cpk, m, s, True))
    out = {
        'sides': sides, 'lsl': lsl, 'usl': usl, 'center': center, 'lowerLine': z['lower'], 'upperLine': z['upper'],
        'zones': zones, 'steps': steps, 'readings': len(present),
        'greens': sum(1 for c in zones if c == 'green'),
        'yellows': sum(1 for c in zones if c and c.startswith('yellow')),
        'reds': sum(1 for c in zones if c and c.startswith('red')),
        'pairs': pairs, 'stretches': stretches,
        'pairsBetween': mpf(sum(stretches)) / len(stretches) if stretches else None,
        'running': not qualifying, 'count': count if qualifying else None,
        'estimate': estimate, 'table': table,
    }
    out.update(tally)
    return out


def decisions(out):
    return [s['decision'] for s in out['steps']]


def main():
    cases = []

    def case(name, readings, **settings):
        inp = dict(settings, readings=readings)
        out = pre_control(inp)
        cases.append({'name': name, 'input': inp, 'output': number(out)})
        return out

    # The Learn article's shafts: 12.00 ± 0.06 mm, a morning's log.
    shafts = [12.036, 12.021, 12.008, 11.992, 12.017, 12.004, 12.011, 11.994, 12.019, 12.034, 12.025, 12.016, 12.038, 12.044,
              12.002, 11.996, 12.009, 11.989, 12.005, 11.998, 12.007]
    out = case('The Learn article’s shafts', shafts, lsl=11.94, usl=12.06)
    # Traced by hand from the article's log.
    check(decisions(out) == ['restart', 'count', 'count', 'count', 'count', 'qualified', 'continue', 'continue', 'continue',
                             'adjust', 'count', 'count', 'count', 'count', 'qualified', 'continue'], f'shafts {decisions(out)}')
    check(out['steps'][9]['side'] == 'high' and out['stretches'] == [4] and out['pairsBetween'] == 4, 'shafts adjust')
    check(abs(out['lowerLine'] - mpf('11.97')) < 1e-12 and abs(out['upperLine'] - mpf('12.03')) < 1e-12, 'shaft lines')
    # The article's table of chances for a centered process (two-sided), to the digits it prints.
    want = {1.0: ('86.6', '13.1', '2.25', '48.8'), 1.33: ('95.4', '4.6', '0.22', '79.0'), 1.67: ('98.8', '1.2', '0.015', '94.0'),
            2.0: ('99.7', '0.27', '0.001', '98.7')}
    for r in out['table'][:4]:
        g, y, act, q = want[r['cpk']]
        decimals = lambda text: len(text.split('.')[1])
        check(f"{100 * r['pGreen']:.{decimals(g)}f}" == g, f"green at {r['cpk']}")
        check(f"{100 * r['pYellow']:.{decimals(y)}f}" == y, f"yellow at {r['cpk']}")
        check(f"{100 * (1 - r['pContinue']):.{decimals(act)}f}" == act, f"action at {r['cpk']}")
        check(f"{100 * r['pQualify']:.{decimals(q)}f}" == q, f"qualify at {r['cpk']}")

    # Every decision, traced by hand: LSL 6, USL 14, the lines at 8 and 12.
    seq = [10, 13, 12.5, 7, 10, 10.5, 9, 11, 9.5, 13, 7, 15, 10, 10, 10, 10, 10, 12.5, 13.5, 8, 12, 6, 14, 10, 5.9, 10, 10, 9]
    out = case('Every decision, by hand', seq, lsl=6, usl=14)
    # 10 count 1; 13 yellow restart; 12.5 second yellow adjust (high); 7 yellow restart; 10, 10.5, 9, 11 count 1-4;
    # 9.5 qualified; pair (13, 7) opposite yellows; 15 red adjust (high); five 10s qualified; pair (12.5, 13.5)
    # adjust high; 8 green (on the line) count 1; 12 green count 2; 6 yellow (on the limit) restart; 14 yellow
    # again adjust (high); 10 count 1; 5.9 red adjust (low); 10, 10, 9 count 1-3.
    check(decisions(out) == ['count', 'restart', 'adjust', 'restart', 'count', 'count', 'count', 'count', 'qualified',
                             'stopVariation', 'adjust', 'count', 'count', 'count', 'count', 'qualified', 'adjust',
                             'count', 'count', 'restart', 'adjust', 'count', 'adjust', 'count', 'count', 'count'],
          f'by hand {decisions(out)}')
    check([out['steps'][i]['side'] for i in (2, 10, 16, 20, 22)] == ['high', 'high', 'high', 'high', 'low'], 'sides')
    check(out['count'] == 3 and not out['running'] and out['stretches'] == [1, 1], 'end state')

    # A stop on a red while running, and an incomplete last pair.
    out = case('A red while running, a pair left incomplete', [10, 10, 10, 10, 10, 11, 9, 14.2, 10, 10, 10, 10, 10, 10, 11, 9, 10, 9, 10.5],
               lsl=6, usl=14)
    check(decisions(out)[-1] == 'incomplete' and 'stop' in decisions(out) and out['running'], 'red and incomplete')

    # Missing readings are skipped.
    case('Missing readings', [None, 10, 10, None, 10, 10, 10, None, 11.5, 12.5, None, 10.2, 9.1], lsl=6, usl=14)

    # One limit: flatness up to 0.10 mm from a natural zero, the line at 0.05.
    flat = [0.021, 0.034, 0.018, 0.027, 0.04, 0.031, 0.044, 0.052, 0.061, 0.012, 0.025, 0.03, 0.019, 0.022, 0.035, 0.105, 0.02]
    out = case('An upper limit alone (flatness)', flat, usl=0.10)
    check(abs(out['upperLine'] - mpf('0.05')) < 1e-15 and 'adjust' in decisions(out) and 'stop' in decisions(out), 'flatness')
    case('An upper limit with a target', flat, usl=0.10, target=0.02)
    # A lower limit with a target: a seal's pull-off force of at least 20 N, aiming at 30 N.
    force = [29.5, 31.2, 28.8, 30.4, 27.9, 26.1, 24.6, 24.1, 30.2, 29.4, 31.0, 28.7, 26.9, 30.3, 19.4, 30.1]
    out = case('A lower limit with a target', force, lsl=20, target=30)
    check(abs(out['lowerLine'] - 25) < 1e-25 and out['sides'] == 'lower', 'force')

    # A billion off, and tiny values.
    # Off the lines and limits, which a billion off are not the same doubles as the readings on them.
    nudged = [x + 0.05 if x in (6, 8) else x - 0.05 if x in (12, 14) else x for x in seq]
    out = case('A billion off', [1e9 + x / 1000 for x in nudged], lsl=1e9 + 0.006, usl=1e9 + 0.014)
    check(decisions(out) == decisions(pre_control({'readings': seq, 'lsl': 6, 'usl': 14})), 'a billion off')
    case('Values near 1e-150', [x * 1e-150 for x in shafts], lsl=11.94e-150, usl=12.06e-150)
    case('A single reading', [12.0], lsl=11.94, usl=12.06)
    case('Readings all alike', [12.0] * 8, lsl=11.94, usl=12.06)

    # Readings written on the lines and limits of two-decimal specifications, whose lines as doubles
    # are a unit in the last place off the readings (13.66 − 0.03 is 13.629999999999999).
    out = case('Readings on two-decimal lines', [13.63, 13.63, 13.6, 13.6, 13.6, 13.6, 13.6, 13.57, 13.57, 13.66, 13.54, 13.6],
               lsl=13.54, usl=13.66)
    check(out['zones'][:2] == ['green', 'green'] and out['zones'][7:9] == ['green', 'green'], f"on the lines {out['zones']}")
    check(out['zones'][9:11] == ['yellowHigh', 'yellowLow'], 'on the limits')
    for l, u in ((0.1, 0.7), (1.11, 1.23), (2.3, 2.9), (0.03, 0.15), (99.97, 100.09)):
        lo, hi = written(l) + (written(u) - written(l)) / 4, written(u) - (written(u) - written(l)) / 4
        on = [float(lo), float(hi), float(lo)] * 2
        out = case(f'Readings on the lines of {l} to {u}', on, lsl=l, usl=u)
        check(all(c == 'green' for c in out['zones']), f'lines of {l} to {u}')
    out = case('Readings on the line of an upper limit with a target', [0.06, 0.06, 0.05, 0.05, 0.05, 0.06, 0.07], usl=0.1, target=0.02)
    check(out['zones'][:2] == ['green', 'green'], 'upper line 0.06')
    out = case('Readings on the line of a lower limit with a target', [20.15, 20.15, 20.3, 20.3, 20.3, 20.15, 20.1], lsl=20.0, target=20.3)
    check(out['zones'][:2] == ['green', 'green'], 'lower line 20.15')

    # Limits sixty powers of ten apart: the lower line is 2.5e29 + 7.5e-31, a reading of 2.5e29 just below it.
    out = case('Limits sixty powers of ten apart', [2.5e29, 2.5e29, 5e29, 5e29, 5e29, 5e29, 5e29, 7.5e29, 7.5e29], lsl=1e-30, usl=1e30)
    check(out['zones'][0] == 'yellowLow' and out['zones'][-1] == 'green', f"sixty powers {out['zones']}")

    # Seeded drifting processes.
    rng = random.Random(54)
    for k in range(4):
        mu, sd, drift = 50 + rng.uniform(-1, 1), rng.uniform(0.4, 1.4), rng.uniform(0, 0.08)
        values = [round(rng.gauss(mu + drift * i, sd), 2) for i in range(60)]
        case(f'A drifting process, seed {k + 1}', values, lsl=46, usl=54)

    json.dump({'source': 'scripts/references/preControl.py (mpmath at 30 digits, rules traced by hand)', 'cases': cases}, sys.stdout,
              indent=1, ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
