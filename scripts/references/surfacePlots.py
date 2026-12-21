"""
Reference values for StatLab's Graph › 3D › Contour plot, 3D surface plot
and 3D wireframe plot (crates/statlab-engine/src/surface_grid.rs).

The three plots draw the same grid of Z over X and Y, worked out here in
exact fractions: each double is read as the fraction it is, and each value
is rounded once.

- The rows used are those where X, Y and Z all have a value.
- On a grid: when every combination of X's different values and Y's has a
  row (and neither has more than 101 values), each node is the mean of its
  rows.
- Otherwise the rows are spread over a regular mesh of m × m nodes,
  xᵢ = x_min + (x_max − x_min)·i/(m − 1) worked in doubles (the mesh is the
  plot's definition, the doubles the plot draws at), the last node the
  largest value itself; each node takes Shepard's inverse-distance mean with
  power 2, Σ(zₖ/d²ₖ)/Σ(1/d²ₖ), the distance taken with X and Y each scaled by
  its range, exactly from the doubles; a node on a row takes the mean of the
  rows there.
- The contour levels: a count n evenly spaced, zmin + i(zmax − zmin)/(n + 1)
  in doubles as the plot works them; otherwise the smallest round step
  c·10ᵉ (c of 1, 2, 2.5, 5) with the range at most 6 steps, decided
  exactly, and every multiple of it strictly between the lowest and highest
  value, each the double nearest the round number.
- The highest and lowest points: of the nodes on a grid, of the rows
  otherwise, the first in order where several tie, and whether each lies on
  the edge of the region.

The Learn articles' grids (content/learn/en/contour-plot.md, 3d-surface-plot.md
and 3d-wireframe-plot.md) are drawn as they are, and their highest and lowest
values checked.

Run: python3 scripts/references/surfacePlots.py > src/analyses/references/surface-plots.json
"""

import json
import math
import random
import sys
from fractions import Fraction

DATASETS = {}
CASES = []


def grid_rows(xs, ys, table):
    """Rows of a table printed with the highest Y first, as the articles print them."""
    rows = []
    for j, y in enumerate(sorted(ys, reverse=True)):
        for i, x in enumerate(xs):
            rows.append((x, y, table[j][i]))
    return rows


def dataset(name, rows):
    DATASETS[name] = {
        'x': [r[0] for r in rows],
        'y': [r[1] for r in rows],
        'z': [r[2] for r in rows],
    }


def exact_mean(values):
    return float(sum(Fraction(v) for v in values) / len(values))


def round_number(k, c10, e):
    return float(f'{k * c10}e{e - 1}')


def levels_of(low, high, count):
    r = Fraction(high) - Fraction(low)
    if r <= 0:
        return []
    if count:
        return [v for v in (low + i * (high - low) / (count + 1) for i in range(1, count + 1)) if low < v < high]
    e = math.floor(math.log10(float(r))) - 3
    while True:
        for c10 in (10, 20, 25, 50):
            step = Fraction(c10, 10) * Fraction(10) ** e
            if r <= 6 * step:
                k = math.floor(Fraction(low) / step) - 1
                out = []
                while True:
                    level = round_number(k, c10, e)
                    if not level < high:
                        break
                    if level > low and (not out or out[-1] != level):
                        out.append(level)
                    k += 1
                return out
        e += 1


def surface(data, mesh=25, count=0):
    rows = [(x, y, z) for x, y, z in zip(data['x'], data['y'], data['z'])
            if x is not None and y is not None and z is not None]
    missing = sum(1 for x, y, z in zip(data['x'], data['y'], data['z'])
                  if (x, y, z).count(None) not in (0, 3))
    xv, yv = sorted({r[0] for r in rows}), sorted({r[1] for r in rows})
    x_low, x_high, y_low, y_high = xv[0], xv[-1], yv[0], yv[-1]
    cells = {}
    repeats = 0
    for x, y, z in rows:
        if (x, y) in cells:
            repeats += 1
        cells.setdefault((x, y), []).append(z)
    grid = len(xv) <= 101 and len(yv) <= 101 and len(cells) == len(xv) * len(yv)
    edge = lambda x, y: x in (x_low, x_high) or y in (y_low, y_high)
    if grid:
        node_x, node_y = xv, yv
        z = [[exact_mean(cells[(x, y)]) for x in xv] for y in yv]
        candidates = [(x, y, z[j][i]) for j, y in enumerate(yv) for i, x in enumerate(xv)]
        points = []
    else:
        def nodes(low, high):
            return [high if i == mesh - 1 else low + (high - low) * i / (mesh - 1) for i in range(mesh)]
        node_x, node_y = nodes(x_low, x_high), nodes(y_low, y_high)
        rx, ry = Fraction(x_high) - Fraction(x_low), Fraction(y_high) - Fraction(y_low)
        z = []
        for ny in node_y:
            line = []
            for nx in node_x:
                d2 = [((Fraction(x) - Fraction(nx)) / rx) ** 2 + ((Fraction(y) - Fraction(ny)) / ry) ** 2 for x, y, _ in rows]
                on = [r[2] for r, d in zip(rows, d2) if d == 0]
                if on:
                    line.append(exact_mean(on))
                else:
                    top = sum(Fraction(r[2]) / d for r, d in zip(rows, d2))
                    line.append(float(top / sum(1 / d for d in d2)))
            z.append(line)
        candidates = rows
        points = [list(r) for r in rows]
    flat = [v for line in z for v in line]
    z_min, z_max = min(flat), max(flat)
    best = lambda better: min(range(len(candidates)), key=lambda k: (better * candidates[k][2], k))
    hi, lo = candidates[best(-1)], candidates[best(1)]
    extreme = lambda c: {'x': c[0], 'y': c[1], 'z': c[2], 'edge': edge(c[0], c[1])}
    return {
        'N': len(rows), 'missing': missing, 'grid': grid, 'repeats': repeats,
        'xs': node_x, 'ys': node_y, 'z': z, 'zMin': z_min, 'zMax': z_max,
        'levels': levels_of(z_min, z_max, count),
        'highest': extreme(hi), 'lowest': extreme(lo), 'points': points,
    }


def run(name, name_of_data, mesh=25, count=0):
    result = surface(DATASETS[name_of_data], mesh, count)
    CASES.append({'name': name, 'dataset': name_of_data, 'mesh': mesh, 'levels': count, 'expected': result})
    return result


# The Learn articles' grids.
dataset('reactor', grid_rows([150, 160, 170, 180, 190], [20, 30, 40, 50, 60], [
    [72.2, 77.9, 80.0, 78.5, 73.4],
    [72.6, 79.2, 82.2, 81.6, 77.4],
    [70.6, 78.1, 82.0, 82.3, 79.0],
    [66.2, 74.6, 79.4, 80.6, 78.2],
    [59.4, 68.7, 74.4, 76.5, 75.0],
]))
dataset('seal', grid_rows([130, 140, 150, 160, 170], [0.4, 0.6, 0.8, 1.0, 1.2], [
    [15.3, 17.9, 19.2, 19.3, 18.1],
    [14.1, 17.1, 18.8, 19.3, 18.5],
    [12.5, 15.9, 18.0, 18.9, 18.5],
    [10.5, 14.3, 16.8, 18.1, 18.1],
    [8.1, 12.3, 15.2, 16.9, 17.3],
]))
dataset('plate', grid_rows([0, 100, 200, 300, 400], [0, 100, 200, 300, 400], [
    [-13.6, -8.0, -1.9, 4.1, 9.3],
    [-10.7, -6.5, -3.5, 0.7, 3.9],
    [-6.5, -5.8, -4.3, -3.1, -0.8],
    [-2.9, -4.5, -4.6, -5.7, -6.9],
    [0.0, -3.4, -6.3, -10.6, -11.0],
]))

# A rotatable central composite design of two factors (Help › Examples' spot welds).
dataset('composite', [
    (9.5, 14, 6.83), (11.5, 14, 6.92), (9.5, 20, 6.94), (11.5, 20, 7.41),
    (9.09, 17, 6.71), (11.91, 17, 7.19), (10.5, 12.76, 6.62), (10.5, 21.24, 7.16),
    (10.5, 17, 7.39), (10.5, 17, 7.46), (10.5, 17, 7.42), (10.5, 17, 7.35), (10.5, 17, 7.43),
])

# A grid with repeats, unequal cells and missing values.
rng = random.Random(20261221)
rows = []
for x in (1, 2, 3, 4):
    for y in (10, 20, 30):
        for _ in range(rng.choice((1, 2, 3))):
            rows.append((x, y, round(rng.gauss(50, 5), 3)))
rows += [(None, 20, 1.0), (2, None, 3.0), (None, None, None)]
dataset('repeats', rows)

# Scattered points, seeded.
dataset('scattered', [(round(rng.uniform(0, 10), 4), round(rng.uniform(-5, 5), 4), round(rng.gauss(0, 1), 6)) for _ in range(30)])
# A grid with one cell empty, so interpolated.
dataset('gap', [(x, y, x * y + 0.5 * x) for x in (0, 1, 2, 3) for y in (0, 1, 2) if (x, y) != (3, 2)])
# A grid of more than 101 values of X.
dataset('wide', [(x, y, math.sin(x / 7) + y) for x in range(102) for y in (0, 1)])
# A flat response.
dataset('flat', [(x, y, 4.25) for x in (0, 1, 2) for y in (0, 1)])
# Values near 1e15 that differ in their last digits.
dataset('large', [(x, y, 1e15 + 0.125 * ((x * 3 + y * 5) % 7)) for x in (0, 1, 2) for y in (0, 1, 2)] + [(1, 1, 1e15 + 0.25)])
# Extreme magnitudes.
dataset('huge', [(1e200 * a, -1e-200 * b, 1e200 * (a - b) + 1e199) for a, b in ((1, 2), (3, 1), (2, 5), (4, 4), (0.5, 3))])
dataset('tiny', [(a * 1e-150, b * 1e150, (a + b) * 1e-200) for a, b in ((1, 2), (3, 1), (2, 5), (4, 4), (0.5, 3), (2.5, 2.5))])

reactor = run('The contour article\'s reactor yield', 'reactor')
assert reactor['grid'] and reactor['highest'] == {'x': 180, 'y': 40, 'z': 82.3, 'edge': False}, reactor['highest']
assert reactor['lowest'] == {'x': 150, 'y': 20, 'z': 59.4, 'edge': True}, reactor['lowest']
assert reactor['levels'] == [60, 65, 70, 75, 80], reactor['levels']
seal = run('The surface article\'s seal strength', 'seal')
assert seal['lowest']['z'] == 8.1 and (seal['lowest']['x'], seal['lowest']['y']) == (130, 0.4), seal['lowest']
# 19.3 at 160 °C both at 1.0 s and 1.2 s: the first in order, along Y and then X, is 1.0 s.
assert seal['highest'] == {'x': 160, 'y': 1.0, 'z': 19.3, 'edge': False}, seal['highest']
plate = run('The wireframe article\'s plate', 'plate')
assert plate['highest'] == {'x': 400, 'y': 400, 'z': 9.3, 'edge': True}, plate['highest']
assert plate['lowest'] == {'x': 0, 'y': 400, 'z': -13.6, 'edge': True}, plate['lowest']
assert round(plate['highest']['z'] - plate['lowest']['z'], 10) == 22.9
run('The plate with four levels', 'plate', count=4)
composite = run('A central composite design, interpolated', 'composite')
assert not composite['grid'] and composite['repeats'] == 4, composite
assert composite['highest']['z'] == 7.46 and not composite['highest']['edge'], composite['highest']
run('A central composite design on a mesh of 7', 'composite', mesh=7, count=3)
repeats = run('A grid with repeats and missing values', 'repeats')
assert repeats['grid'] and repeats['missing'] == 2 and repeats['repeats'] > 0, repeats
run('Scattered points', 'scattered')
run('Scattered points on a mesh of 2', 'scattered', mesh=2)
gap = run('A grid with an empty cell', 'gap', mesh=4)
assert not gap['grid'], gap
run('A grid of 102 values of X', 'wide', mesh=10)
flat = run('A flat response', 'flat')
assert flat['levels'] == [] and flat['zMin'] == flat['zMax'] == 4.25, flat
run('Values near 1e15', 'large')
run('Values near 1e200 and 1e-200', 'huge', mesh=6)
run('Values near 1e-150, 1e150 and 1e-200', 'tiny', mesh=6, count=5)

json.dump({'datasets': DATASETS, 'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
sys.stdout.write('\n')
