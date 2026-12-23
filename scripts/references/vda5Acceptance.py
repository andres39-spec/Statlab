"""Reference values for the VDA 5 study and the acceptance control chart (P8f), by mpmath at 40 digits.

VDA 5 study (Stat › Quality Tools › Gage study › VDA 5 study): each component's standard
uncertainty from how it was found (a standard deviation as it is, an expanded uncertainty over its
coverage factor, the half-width of limits over √3, a resolution over √12), readings of a reference
standard adding the system's repeatability (their standard deviation) and bias (|x̄ − x_ref|/√3);
of the resolution and repeatability components only the largest counts, among the system's for
u_MS and among all for u_MP; u the root sum of squares, U = k·u, Q = 2U/TOL, and the conformance
zone from LSL + U_MP to USL − U_MP.

Acceptance control chart (Stat › Control Charts › Acceptance control chart): σ given or estimated
within subgroups (the pooled standard deviation over c4, Sbar, or for single values the average
moving range over d2(2) = 2/√π); UAPL = USL − z(p₁)σ, LAPL = LSL + z(p₁)σ, each subgroup's
UACL = UAPL + z(α)σ/√n and LACL = LAPL − z(α)σ/√n; with p₂ and β, the rejectable levels and
n = ⌈((z(α) + z(β))/(z(p₁) − z(p₂)))²⌉; each mean's expected fraction beyond the specification.

The Learn articles' worked examples: the micrometer on 20.000 ± 0.020 mm (in µm: Q_MS 10.4%, Q_MP
14.7%, the conformance zone 19.9829 to 20.0171 mm), and the rivet heads on 9.50 ± 0.20 mm with
σ = 0.030 mm (n = 8, UACL 9.6247 and LACL 9.3753 mm, hour 23 above with about 1.2% beyond 9.70 mm).

The output is src/analyses/references/vda5-acceptance.json. Run from the repository root:

    python3 scripts/references/vda5Acceptance.py > src/analyses/references/vda5-acceptance.json
"""
import json, random, sys
from mpmath import mp, mpf, sqrt, gamma, pi, fsum, ncdf, erfinv, ceil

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


def z_upper(q):
    """The z with P(Z > z) = q."""
    return -sqrt(2) * erfinv(2 * mpf(q) - 1)


def mean(values):
    return fsum(mpf(v) for v in values) / len(values)


def c4(n):
    n = mpf(n)
    return sqrt(2 / (n - 1)) * gamma(n / 2) / gamma((n - 1) / 2)


# ---- VDA 5 ---------------------------------------------------------------------------------------

def vda5(inp):
    k = mpf(inp.get('k', 2))
    lsl, usl = inp.get('lsl'), inp.get('usl')
    tol = mpf(usl) - mpf(lsl) if lsl is not None and usl is not None else mpf(inp['tolerance'])
    rows = []
    for c in inp.get('components', []):
        v = mpf(c['value'])
        kind = c['kind']
        u = {'standard': v, 'repeatability': v, 'rectangular': v / sqrt(3), 'resolution': v / sqrt(12)}.get(kind)
        factor = None
        if kind == 'expanded':
            factor = mpf(c.get('k') if c.get('k') is not None else 2)
            u = v / factor
        rows.append({'name': c['name'], 'stage': c['stage'], 'kind': kind, 'value': v, 'k': factor, 'u': u})
    reference = None
    readings = [mpf(x) for x in inp.get('readings', []) if x is not None]
    if inp.get('readings'):
        n = len(readings)
        m = mean(readings)
        s = sqrt(fsum((x - m) ** 2 for x in readings) / (n - 1))
        bias = m - mpf(inp['reference'])
        rows.append({'name': {'source': 'repeatability'}, 'stage': 'ms', 'kind': 'repeatability', 'value': s, 'k': None, 'u': s})
        rows.append({'name': {'source': 'bias'}, 'stage': 'ms', 'kind': 'rectangular', 'value': abs(bias), 'k': None, 'u': abs(bias) / sqrt(3)})
        reference = {'n': n, 'mean': m, 'sd': s, 'reference': mpf(inp['reference']), 'bias': bias}

    def overlaps(row):
        return row['kind'] in ('resolution', 'repeatability')

    def largest(stages):
        best = None
        for i, row in enumerate(rows):
            if row['stage'] in stages and overlaps(row) and (best is None or row['u'] > rows[best]['u']):
                best = i
        return best

    top_ms, top_mp = largest(['ms']), largest(['ms', 'mp'])
    used_ms = [row['stage'] == 'ms' and (not overlaps(row) or i == top_ms) for i, row in enumerate(rows)]
    used_mp = [not overlaps(row) or i == top_mp for i, row in enumerate(rows)]
    u_ms = sqrt(fsum(row['u'] ** 2 for row, used in zip(rows, used_ms) if used))
    u_mp = sqrt(fsum(row['u'] ** 2 for row, used in zip(rows, used_mp) if used))
    big_ms, big_mp = k * u_ms, k * u_mp
    q_ms, q_mp = 2 * big_ms / tol, 2 * big_mp / tol
    components = []
    for i, row in enumerate(rows):
        components.append({
            'name': row['name'], 'stage': row['stage'], 'kind': row['kind'], 'value': row['value'], 'k': row['k'], 'u': row['u'],
            'usedMs': used_ms[i], 'usedMp': used_mp[i],
            'shareMs': (row['u'] / u_ms) ** 2 if used_ms[i] and u_ms > 0 else (0 if used_ms[i] else None),
            'shareMp': (row['u'] / u_mp) ** 2 if used_mp[i] and u_mp > 0 else (0 if used_mp[i] else None),
        })
    res = [row['value'] for row in rows if row['kind'] == 'resolution']
    resolution = max(res) if res else None
    limits = (mpf(inp.get('qMsLimit', 0.15)), mpf(inp.get('qMpLimit', 0.30)), mpf(inp.get('resolutionLimit', 0.05)))
    conformance = None
    if lsl is not None or usl is not None:
        conformance = {'lower': mpf(lsl) + big_mp if lsl is not None else None, 'upper': mpf(usl) - big_mp if usl is not None else None}
    return {
        'components': components, 'reference': reference, 'tolerance': tol, 'lsl': lsl, 'usl': usl, 'k': k,
        'uMs': u_ms, 'bigUMs': big_ms, 'qMs': q_ms, 'uMp': u_mp, 'bigUMp': big_mp, 'qMp': q_mp,
        'hasMp': any(row['stage'] == 'mp' for row in rows),
        'qMsLimit': limits[0], 'qMpLimit': limits[1], 'resolutionLimit': limits[2],
        'resolution': resolution, 'resolutionShare': resolution / tol if resolution is not None else None,
        'msCapable': q_ms <= limits[0], 'mpCapable': q_mp <= limits[1],
        'resolutionOk': resolution / tol <= limits[2] if resolution is not None else None,
        'conformance': conformance, 'conformanceShare': (tol - (2 if lsl is not None and usl is not None else 1) * big_mp) / tol,
    }


# ---- The acceptance control chart ---------------------------------------------------------------

def sigma_of(groups, method):
    groups = [[mpf(v) for v in g] for g in groups]
    if all(len(g) <= 1 for g in groups):
        ranges = [abs(groups[i][0] - groups[i - 1][0]) for i in range(1, len(groups)) if groups[i] and groups[i - 1]]
        return mean(ranges) / (2 / sqrt(pi))
    if method == 'pooled':
        dof = sum(len(g) - 1 for g in groups if len(g) >= 2)
        ss = fsum(fsum((v - mean(g)) ** 2 for v in g) for g in groups if len(g) >= 2)
        return sqrt(ss / dof) / c4(dof + 1)
    if method == 'sbar':
        terms, weights = [], []
        for g in groups:
            if len(g) < 2:
                continue
            c = c4(len(g))
            s = sqrt(fsum((v - mean(g)) ** 2 for v in g) / (len(g) - 1))
            hw = c * c / (1 - c * c)
            terms.append(hw * s / c)
            weights.append(hw)
        return fsum(terms) / fsum(weights)
    raise ValueError(method)


def chart(inp):
    groups = [[v for v in g if v is not None] for g in inp['subgroups']]
    sizes = [len(g) for g in groups]
    present = [i for i, n in enumerate(sizes) if n > 0]
    means = [mean(g) if g else None for g in groups]
    individuals = all(n <= 1 for n in sizes)
    sigma = inp.get('sigma')
    sigma_given = sigma is not None
    sigma = mpf(sigma) if sigma_given else sigma_of(groups, inp.get('sigmaMethod', 'pooled'))
    lsl, usl = inp.get('lsl'), inp.get('usl')
    p1, alpha, beta, p2 = inp['p1'], inp['alpha'], inp.get('beta', 0.10), inp.get('p2')
    z1, za = z_upper(p1), z_upper(alpha)
    uapl = mpf(usl) - z1 * sigma if usl is not None else None
    lapl = mpf(lsl) + z1 * sigma if lsl is not None else None
    count = len(groups)
    lower, upper, beyond = [None] * count, [None] * count, [None] * count
    above, below = [], []
    for i in present:
        margin = za * sigma / sqrt(sizes[i])
        m = means[i]
        if uapl is not None:
            upper[i] = uapl + margin
            if m > upper[i]:
                above.append(i)
        if lapl is not None:
            lower[i] = lapl - margin
            if m < lower[i]:
                below.append(i)
        beyond[i] = (ncdf((mpf(lsl) - m) / sigma) if lsl is not None else 0) + (ncdf((m - mpf(usl)) / sigma) if usl is not None else 0)
    if lsl is not None and usl is not None:
        center = mpf(lsl) + (mpf(usl) - mpf(lsl)) / 2
    else:
        center = mean([means[i] for i in present])
    rejectable = None
    if p2 is not None:
        z2, zb = z_upper(p2), z_upper(beta)
        exact = ((za + zb) / (z1 - z2)) ** 2
        rejectable = {'urpl': mpf(usl) - z2 * sigma if usl is not None else None,
                      'lrpl': mpf(lsl) + z2 * sigma if lsl is not None else None,
                      'zP2': z2, 'zBeta': zb, 'exact': exact, 'n': max(int(ceil(exact)), 1)}
    observed = sum(sizes)
    return {
        'subgroups': count, 'plotted': len(present), 'observed': observed,
        'missing': sum(len(g) for g in inp['subgroups']) - observed, 'sizes': sizes, 'means': means,
        'individuals': individuals, 'sigma': sigma, 'sigmaGiven': sigma_given, 'lsl': lsl, 'usl': usl,
        'p1': p1, 'alpha': alpha, 'p2': p2, 'beta': beta, 'zP1': z1, 'zAlpha': za, 'uapl': uapl, 'lapl': lapl,
        'center': center, 'lower': lower, 'upper': upper, 'beyond': beyond, 'outside': sorted(above + below),
        'above': above, 'below': below, 'last': present[-1], 'rejectable': rejectable,
        'cp': (mpf(usl) - mpf(lsl)) / (6 * sigma) if lsl is not None and usl is not None else None,
    }


RIVET_MEANS = [9.426, 9.430, 9.425, 9.446, 9.476, 9.476, 9.455, 9.461, 9.495, 9.500, 9.503, 9.516, 9.512, 9.538,
               9.566, 9.560, 9.575, 9.566, 9.583, 9.582, 9.609, 9.615, 9.632]
OFFSETS = [-0.04, -0.03, -0.01, 0.0, 0.0, 0.01, 0.03, 0.04]


def rivets():
    """Eight heads an hour whose mean is the article's (the offsets add up to 0)."""
    return [[round(m + d, 3) for d in OFFSETS] for m in RIVET_MEANS]


def main():
    cases = []

    def v5(name, **inp):
        cases.append({'name': name, 'command': 'vda5', 'input': inp, 'output': number(vda5(inp))})

    def ac(name, subgroups, **inp):
        inp = {'subgroups': subgroups, 'p1': inp.pop('p1', 0.001), 'alpha': inp.pop('alpha', 0.05), **inp}
        cases.append({'name': name, 'command': 'acceptance', 'input': inp, 'output': number(chart(inp))})

    ms = [
        {'name': 'Reference calibration', 'stage': 'ms', 'kind': 'expanded', 'value': 0.8, 'k': 2},
        {'name': 'Resolution', 'stage': 'ms', 'kind': 'resolution', 'value': 1.0},
        {'name': 'Repeatability on the reference', 'stage': 'ms', 'kind': 'repeatability', 'value': 0.9},
        {'name': 'Bias', 'stage': 'ms', 'kind': 'rectangular', 'value': 0.6},
    ]
    mp_ = [
        {'name': 'Repeatability on parts', 'stage': 'mp', 'kind': 'repeatability', 'value': 1.1},
        {'name': 'Operators', 'stage': 'mp', 'kind': 'standard', 'value': 0.7},
        {'name': 'Temperature', 'stage': 'mp', 'kind': 'rectangular', 'value': 0.46},
        {'name': 'Part form', 'stage': 'mp', 'kind': 'rectangular', 'value': 0.6},
    ]
    v5("The micrometer on 20.000 ± 0.020 mm, in µm (the Learn article)", components=ms + mp_, lsl=19980, usl=20020)
    v5('The measurement system alone, by its tolerance', components=ms, tolerance=40)
    v5('Readings of the reference in place of its repeatability and bias', components=[ms[0], ms[1]] + mp_,
       readings=[20000.6, 19999.8, 20001.9, 20000.4, 20000.1, 20001.2, 19999.6, 20000.9, 20001.5, 20000.3,
                 20000.8, 19999.9, 20001.1, 20000.0, 20000.7, 20001.4, 19999.7, 20000.5, 20001.0, 20000.6],
       reference=20000.0, lsl=19980, usl=20020)
    v5('A coverage factor of 3 and an expanded uncertainty at k = 2.58', components=[
        {'name': 'Gauge block', 'stage': 'ms', 'kind': 'expanded', 'value': 0.35, 'k': 2.58},
        {'name': 'Repeatability', 'stage': 'ms', 'kind': 'repeatability', 'value': 0.21},
        {'name': 'Fixture', 'stage': 'mp', 'kind': 'standard', 'value': 0.4}], tolerance=10, k=3)
    v5('Resolution larger than repeatability', components=[
        {'name': 'Resolution', 'stage': 'ms', 'kind': 'resolution', 'value': 10},
        {'name': 'Repeatability', 'stage': 'ms', 'kind': 'repeatability', 'value': 1.5},
        {'name': 'Repeatability on parts', 'stage': 'mp', 'kind': 'repeatability', 'value': 2.0}], tolerance=100)
    v5('An upper limit only, and a failing process', components=ms + mp_ + [
        {'name': 'Stability', 'stage': 'mp', 'kind': 'standard', 'value': 3.5}], usl=20020, tolerance=40, qMsLimit=0.1, qMpLimit=0.2)
    v5('Readings a billion off', components=[{'name': 'Calibration', 'stage': 'ms', 'kind': 'expanded', 'value': 0.002}],
       readings=[1e9 + x for x in [0.013, 0.011, 0.016, 0.012, 0.014, 0.010, 0.015, 0.013, 0.012, 0.014]],
       reference=1e9 + 0.0125, tolerance=0.4)
    v5('Values near 1e-100', components=[dict(c, value=c['value'] * 1e-100) for c in ms + mp_], tolerance=40e-100)
    v5('Values near 1e100', components=[dict(c, value=c['value'] * 1e100) for c in ms + mp_], tolerance=40e100)
    v5('A zero component', components=[ms[0], dict(ms[3], value=0.0)], tolerance=5)

    rv = rivets()
    ac('The rivet heads (the Learn article)', rv, lsl=9.30, usl=9.70, sigma=0.030, p2=0.02, beta=0.10)
    ac('The rivet heads, σ pooled within subgroups', rv, lsl=9.30, usl=9.70)
    ac('The rivet heads, σ by Sbar, the upper limit only', rv, usl=9.70, sigmaMethod='sbar', p1=0.005, alpha=0.01, p2=0.03, beta=0.05)
    ac('The rivet heads, the lower limit only', rv, lsl=9.30, sigma=0.030)
    rng = random.Random(23)
    singles = [[round(rng.gauss(50 + 0.05 * i, 0.4), 2)] for i in range(40)]
    ac('Single values, σ by the moving range', singles, lsl=47, usl=55, p1=0.0027, alpha=0.05)
    uneven = [[round(rng.gauss(12 + 0.01 * i, 0.05), 3) for _ in range(3 + i % 4)] for i in range(30)]
    uneven[5][1] = None
    uneven[11] = [None, None]
    ac('Unequal subgroups, a missing value and an empty subgroup', uneven, lsl=11.6, usl=12.6, p2=0.01, beta=0.1)
    ac('A billion off', [[1e9 + v for v in g] for g in [[0.11, 0.13, 0.12, 0.14], [0.12, 0.15, 0.13, 0.12], [0.16, 0.14, 0.15, 0.17],
                                                        [0.18, 0.16, 0.19, 0.17], [0.21, 0.19, 0.20, 0.22]]],
       lsl=1e9, usl=1e9 + 0.3)
    ac('Values near 1e-150', [[v * 1e-150 for v in g] for g in rv[:10]], lsl=9.30e-150, usl=9.70e-150, sigma=0.030e-150)
    ac('A wide acceptable fraction', rv, lsl=9.30, usl=9.70, sigma=0.030, p1=0.1, alpha=0.2)

    # The Learn articles' numbers.
    mic = cases[0]['output']
    check(round(mic['uMs'], 3) == 1.044 and round(mic['bigUMs'], 2) == 2.09 and round(mic['qMs'] * 100, 1) == 10.4, 'u_MS')
    check(round(mic['uMp'], 3) == 1.473 and round(mic['bigUMp'], 2) == 2.95 and round(mic['qMp'] * 100, 1) == 14.7, 'u_MP')
    check(round(mic['conformance']['lower'] / 1000, 4) == 19.9829 and round(mic['conformance']['upper'] / 1000, 4) == 20.0171, 'zone')
    shares = [round(c['shareMp'] * 100, 1) for c in mic['components'] if c['usedMp']]
    check(sorted(shares) == sorted([7.4, 5.5, 55.7, 22.6, 3.2, 5.5]), f'shares {shares}')
    riv = next(c for c in cases if c['name'].startswith('The rivet heads (the'))['output']
    check(riv['rejectable']['n'] == 8 and round(riv['rejectable']['exact'], 2) == 7.97, 'n')
    check(round(riv['uapl'], 4) == 9.6073 and round(riv['lapl'], 4) == 9.3927, 'APL')
    check(round(riv['upper'][0], 4) == 9.6247 and round(riv['lower'][0], 4) == 9.3753, 'ACL')
    check(riv['outside'] == [22] and round(riv['beyond'][22] * 100, 1) == 1.2, 'hour 23')
    check(round(riv['cp'], 2) == 2.22, 'Cp')

    json.dump({'source': 'scripts/references/vda5Acceptance.py (mpmath at 40 digits)', 'cases': cases}, sys.stdout, indent=1, ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
