"""Reference values for the OEE calculator (P5), in exact fractions.

Overall equipment effectiveness after Nakajima, Introduction to TPM (Productivity Press, 1988,
ch. 2): run time = planned time − downtime; net run time = ideal cycle time × total count; fully
productive time = ideal cycle time × good count; availability = run / planned, performance =
net / run, quality = fully productive / net, OEE = fully productive / planned. The speed losses
(run − net) split into the small stops given and the reduced speed left; the quality losses
(ideal cycle time × rejects) into the startup rejects given and the production rejects left.
Overall from the summed times, never the mean of the rows' OEEs.

Checked against:
- Nakajima's worked example (ch. 2): a loading time of 460 minutes a day, 60 minutes of downtime
  (breakdowns 20, setups and adjustments 40), an ideal cycle time of 0.5 minutes, 400 units of
  which 2% defective: availability 87.0%, performance 50.0%, quality 98.0%, OEE 42.6%.
- The widely used example of oee.com: a shift of 420 planned minutes with 47 minutes stopped, an
  ideal cycle time of 1.0 second, 19,271 parts of which 18,848 good: availability 88.81%,
  performance 86.11%, quality 97.80%, OEE 74.79%.
- The Learn article's press: 450 planned minutes, a breakdown of 25 and a changeover of 22, an
  ideal cycle time of 0.5 minutes, 700 parts of which 672 good, 18 minutes of small stops:
  availability 89.6%, performance 86.8%, quality 96.0%, OEE 74.7%, reduced speed 35 minutes.

The output is src/analyses/references/oee.json. Run from the repository root:

    python3 scripts/references/oee.py > src/analyses/references/oee.json
"""
import json, random, sys
from fractions import Fraction as F

UNIT = {'seconds': 1, 'minutes': 60, 'hours': 3600}


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def q(x):
    """A double as its exact fraction (None stays None)."""
    return None if x is None else F(x)


def number(v):
    if v is None or isinstance(v, (bool, int, str)):
        return v
    if isinstance(v, list):
        return [number(x) for x in v]
    if isinstance(v, dict):
        return {key: number(x) for key, x in v.items()}
    return float(v)


def figures(t):
    speed = t['run'] - t['net']
    return {
        'planned': t['planned'], 'breakdowns': t['breakdowns'], 'setups': t['setups'], 'downtime': t['downtime'], 'run': t['run'],
        'smallStops': t['small'], 'reducedSpeed': None if t['small'] is None else speed - t['small'], 'speedLoss': speed,
        'net': t['net'], 'startupLoss': t['startup'],
        'productionLoss': None if t['startup'] is None else t['qualityLoss'] - t['startup'],
        'qualityLoss': t['qualityLoss'], 'fully': t['fully'],
        'availability': t['run'] / t['planned'], 'performance': t['net'] / t['run'], 'quality': t['fully'] / t['net'],
        'oee': t['fully'] / t['planned'],
    }


def oee(inp):
    time, cyc = UNIT[inp.get('timeUnit', 'minutes')], UNIT[inp.get('cycleUnit', 'seconds')]
    n = len(inp['planned'])

    def cell(key, i):
        col = inp.get(key)
        if col is None:
            return None
        return q(col[i]) if col[i] is not None else F(0)

    split = inp.get('downtime') is None and (inp.get('breakdowns') is not None or inp.get('setups') is not None)
    rows, left = [], []
    for i in range(n):
        planned, cycle, total, good = (inp[k][i] for k in ('planned', 'cycle', 'total', 'good'))
        if None in (planned, cycle, total, good):
            left.append(i)
            continue
        planned, cycle, total, good = q(planned), q(cycle), q(total), q(good)
        b, s, d, small, startup = (cell(k, i) for k in ('breakdowns', 'setups', 'downtime', 'smallStops', 'startupRejects'))
        downtime = d if d is not None else (b or 0) + (s or 0)
        run = planned - downtime
        in_time = lambda count: cycle * count * cyc / time
        rows.append({'row': i, 'planned': planned, 'downtime': downtime, 'run': run, 'net': in_time(total), 'fully': in_time(good),
                     'qualityLoss': in_time(total - good), 'breakdowns': b if split else None, 'setups': s if split else None,
                     'small': small, 'startup': None if startup is None else in_time(startup), 'total': total, 'good': good})
    out_rows = []
    for r in rows:
        v = figures(r)
        v.update({'row': r['row'], 'total': r['total'], 'good': r['good']})
        out_rows.append(v)

    def total_of(key):
        values = [r[key] for r in rows]
        return None if any(v is None for v in values) else sum(values, F(0))

    overall = figures({k: total_of(k) for k in ('planned', 'downtime', 'run', 'net', 'fully', 'qualityLoss', 'breakdowns', 'setups',
                                                 'small', 'startup')})
    overall.update({'total': total_of('total'), 'good': total_of('good')})
    oees = [r['fully'] / r['planned'] for r in rows]
    best = max(range(len(rows)), key=lambda k: (oees[k], -k))
    worst = min(range(len(rows)), key=lambda k: (oees[k], k))
    return {
        'rows': out_rows, 'overall': overall, 'leftOut': left, 'split': split,
        'best': rows[best]['row'], 'worst': rows[worst]['row'],
        'fast': [r['row'] for r in rows if r['net'] > r['run']],
        'stopsOver': [r['row'] for r in rows if r['net'] <= r['run'] and r['small'] is not None and r['small'] > r['run'] - r['net']],
        'timeUnit': inp.get('timeUnit', 'minutes'), 'cycleUnit': inp.get('cycleUnit', 'seconds'),
    }


def pct(x, decimals):
    return f'{100 * x:.{decimals}f}'


def main():
    cases = []

    def case(name, **inp):
        out = oee(inp)
        cases.append({'name': name, 'input': inp, 'output': number(out)})
        return out

    out = case('Nakajima’s worked example', planned=[460], breakdowns=[20], setups=[40], cycle=[0.5], total=[400], good=[392],
               timeUnit='minutes', cycleUnit='minutes')
    o = out['overall']
    check([pct(o[k], 1) for k in ('availability', 'performance', 'quality', 'oee')] == ['87.0', '50.0', '98.0', '42.6'], 'Nakajima')

    out = case('The oee.com shift', planned=[420], downtime=[47], cycle=[1.0], total=[19271], good=[18848])
    o = out['overall']
    check([pct(o[k], 2) for k in ('availability', 'performance', 'quality', 'oee')] == ['88.81', '86.11', '97.80', '74.79'], 'oee.com')

    out = case('The Learn article’s press', planned=[450], breakdowns=[25], setups=[22], smallStops=[18], cycle=[0.5], total=[700],
               good=[672], timeUnit='minutes', cycleUnit='minutes')
    o = out['overall']
    check([pct(o[k], 1) for k in ('availability', 'performance', 'quality', 'oee')] == ['89.6', '86.8', '96.0', '74.7'], 'article')
    check(o['reducedSpeed'] == 35 and o['fully'] == 336 and o['speedLoss'] == 53 and o['qualityLoss'] == 14, 'article losses')

    # A week of shifts with every loss split, a missing row, a row faster than its ideal cycle time
    # and one whose small stops exceed its speed losses.
    out = case('A week of shifts', planned=[450, 450, 450, None, 450, 420, 480],
               breakdowns=[25, 0, 40.5, 10, 12, None, 30], setups=[22, 35, 18, 20, 25, 30, 15],
               smallStops=[18, 3, 20, 5, 35, 8, 14], cycle=[30, 30, 30, 30, 30, 30, 30],
               total=[700, 820, 690, 800, 760, 790, 780], good=[672, 801, 655, 790, 744, 770, 751],
               startupRejects=[8, 5, 12, 0, 6, None, 10])
    check(out['leftOut'] == [3] and out['fast'] == [5] and out['stopsOver'] == [4], f"week flags {out['fast']} {out['stopsOver']}")
    # Each row its own ideal cycle time: the overall quality weighs the rejects by their cycle time.
    out = case('Two lines with different cycle times, in hours', planned=[7.5, 7.5, 8], downtime=[0.5, 1.25, 0.75], cycle=[45, 20, 45],
               total=[520, 1180, 600], good=[505, 1150, 588], timeUnit='hours', cycleUnit='seconds')
    o = out['overall']
    check(o['quality'] != o['good'] / o['total'], 'quality weighed by cycle time')
    case('Downtime as one column, no small stops', planned=[480, 480], downtime=[60, 0], cycle=[1.2, 1.2], total=[300, 380],
         good=[300, 370], cycleUnit='minutes', timeUnit='minutes')
    case('Seconds throughout', planned=[28800], downtime=[3600], smallStops=[1200], cycle=[2.5], total=[9000], good=[8800],
         startupRejects=[50], timeUnit='seconds', cycleUnit='seconds')
    case('No good parts', planned=[60], downtime=[10], cycle=[10], total=[200], good=[0])
    case('Large counts', planned=[525600], downtime=[50000], cycle=[0.05], total=[5.3e8], good=[5.2e8], timeUnit='minutes',
         cycleUnit='seconds')

    rng = random.Random(1988)
    for k in range(3):
        m = 5 + 3 * k
        planned = [rng.choice([420, 450, 480]) for _ in range(m)]
        b = [round(rng.uniform(0, 40), 1) for _ in range(m)]
        s = [round(rng.uniform(5, 45), 1) for _ in range(m)]
        cycle = [rng.choice([24, 30, 36]) for _ in range(m)]
        total = [rng.randint(400, 900) for _ in range(m)]
        good = [t - rng.randint(0, 40) for t in total]
        small = [round(rng.uniform(0, 15), 1) for _ in range(m)]
        start = [min(rng.randint(0, 10), t - g) for t, g in zip(total, good)]
        case(f'Random shifts, seed {k + 1}', planned=planned, breakdowns=b, setups=s, smallStops=small, cycle=cycle, total=total,
             good=good, startupRejects=start)

    json.dump({'source': 'scripts/references/oee.py (exact fractions)', 'cases': cases}, sys.stdout, indent=1, ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
