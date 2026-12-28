"""Reference values for Johnson's transformation (P11), worked out by mpmath at 60 digits with the
formulas as Slifker and Shapiro print them ("The Johnson system: selection and parameter
estimation", Technometrics 22, 1980, 239-246), at each z of 0.25, 0.26, ..., 1.25 as Chou, Polansky
and Mason try them ("Transforming non-normal data to normality in statistical process control",
Journal of Quality Technology 30, 1998, 133-141), the curve whose transformed values have the
smallest Anderson-Darling statistic kept (`johnson` in distributionId.py).

Checked here: the four quantiles of a known SB, SL and SU curve give its parameters back to 50
digits at three values of z, which holds the formulas themselves; no other published example with
its data was at hand, so the cases are independent recomputation.

The output is src/analyses/references/johnson.json. Run from the repository root (about a minute):

    python3 scripts/references/johnson.py > src/analyses/references/johnson.json
"""
import json, os, sys

import mpmath as mp
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import distributionId as d  # noqa: E402  its Johnson curves, whose run waits behind its main guard
from lifeData import check, out  # noqa: E402


def known_curves():
    """A curve's own quantiles give the curve back."""
    for z in ('0.3', '0.524', '1.1'):
        z = mp.mpf(z)
        for family, gamma, eta, epsilon, lam in [('SB', '-1.2', '0.8', '98.6', '1.5'), ('SU', '0.7', '1.9', '-3', '2.5'), ('SL', '-2', '1.3', '4', None)]:
            gamma, eta, epsilon = mp.mpf(gamma), mp.mpf(eta), mp.mpf(epsilon)
            b = {'family': family, 'gamma': gamma, 'eta': eta, 'epsilon': epsilon, 'lam': lam and mp.mpf(lam)}
            q = [d.inverse(b, k * z) for k in (-3, -1, 1, 3)]
            got = d.curve_through(z, *q)
            check(got['family'] == family, f'{family} at {z} read as {got["family"]}')
            for key in ('gamma', 'eta', 'epsilon', 'lam'):
                if b[key] is not None:
                    check(abs(got[key] - b[key]) < mp.mpf(10) ** -45, f'{family} at {z}: {key}')


def case(name, values, criterion=0.1):
    xs = [mp.mpf(v) for v in values]
    n = len(xs)
    m, s, a2 = d.normal_fit(xs)
    before = d.p_of('johnson', a2, n)
    best, every = d.johnson(xs)
    entry = {'name': name, 'values': [float(v) for v in values], 'criterion': criterion,
             'before': {'mean': out(m), 'sd': out(s), 'ad': out(a2), 'p': before}, 'points': every}
    p = d.p_of('johnson', best['a2'], n) if best else None
    entry['status'] = 'not-needed' if before[0] > criterion else 'found' if best and p[0] > criterion else 'none'
    if best:
        entry['best'] = {'z': out(best['z']), 'curve': best['family'], 'ratio': out(best['ratio']), 'gamma': out(best['gamma']), 'eta': out(best['eta']),
                         'epsilon': out(best['epsilon']), 'lambda': None if best['lam'] is None else out(best['lam']),
                         'mean': out(best['mean']), 'sd': out(best['sd']), 'ad': out(best['a2']), 'p': p,
                         'transformed': [out(v) for v in best['y']]}
    print(name, entry['status'], best and best['family'], file=sys.stderr, flush=True)
    return entry


def main():
    known_curves()
    rng = np.random.default_rng(1980)
    # Parts from two machines set apart: no curve makes one normal of them.
    apart = [round(float(v), 3) for v in np.concatenate([rng.normal(10, 0.1, 40), rng.normal(14, 0.1, 40)])]
    skewed = [round(float(v), 4) for v in rng.gamma(1.4, 2.0, 200)]
    tails = [round(float(v), 4) for v in rng.standard_t(3, 150)]
    even = [round(float(v), 3) for v in rng.normal(25, 0.02, 60)]
    cases = [
        case('purity', d.PURITY), case('roughness', d.ROUGHNESS), case('burrs', d.BURRS), case('stops', d.STOPS), case('dial', d.DIAL),
        case('apart', apart), case('skewed', skewed), case('tails', tails), case('even', even), case('strict', d.ROUGHNESS, criterion=0.95),
        case('five', [1, 2, 4, 9, 21]), case('ties', [1, 1, 1, 2, 2, 2, 3, 3, 5, 5, 8, 9, 9, 14, 22, 31]),
        case('far', [1e9 + v for v in d.ROUGHNESS]), case('small', [v * 1e-140 for v in d.ROUGHNESS]), case('large', [v * 1e140 for v in d.BURRS]),
    ]
    json.dump({'cases': cases}, sys.stdout, indent=1)
    print()


if __name__ == '__main__':
    main()
