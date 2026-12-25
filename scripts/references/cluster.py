"""Reference values for Cluster observations and Cluster variables (P9), by mpmath at 50 digits.

Hierarchical agglomerative clustering (Stat › Multivariate › Cluster observations and Cluster
variables), as Johnson and Wichern describe it (Applied Multivariate Statistical Analysis, 6th ed.,
Pearson, 2007, section 12.3) and with the conventions common quality software's methods pages give:

- The distance between observations i and k: Euclidean √Σ(xᵢⱼ − xₖⱼ)², squared Euclidean
  Σ(xᵢⱼ − xₖⱼ)², Manhattan Σ|xᵢⱼ − xₖⱼ|, Pearson √Σ(xᵢⱼ − xₖⱼ)²/vⱼ with vⱼ the sample variance of
  column j, and squared Pearson; the columns standardized first to z = (x − x̄)/s (s on n − 1)
  when asked. Between variables: 1 − r or 1 − |r|, r Pearson's correlation.
- The linkage, by the Lance and Williams recursion on the chosen distance itself, the new cluster
  m = k ∪ l against every other cluster j: single min(d_kj, d_lj); complete max(d_kj, d_lj);
  average (N_k d_kj + N_l d_lj)/N_m; McQuitty (d_kj + d_lj)/2; centroid
  (N_k d_kj + N_l d_lj)/N_m − N_k N_l d_kl/N_m²; median (d_kj + d_lj)/2 − d_kl/4; Ward
  ((N_j + N_k) d_kj + (N_j + N_l) d_lj − N_j d_kl)/(N_j + N_m). (Ward's, centroid and median
  linkage are the textbook methods only on squared Euclidean distances; on others the recursion is
  what is computed, as common quality software computes it.)
- At each step the two closest clusters join; distances within 1e-12·d_max of the smallest count as
  tied, and the tie goes to the pair with the lowest numbers (the lower first, then the other). The
  new cluster takes the smaller number. Observations are numbered by their worksheet row, variables
  by their place in the list.
- The similarity level 100·(1 − d/d_max), d_max the largest distance between two observations (for
  variables 2 with 1 − r and 1 − |r|'s 1); 100 when every distance is 0.
- The final partition by a number of clusters k (the first n − k steps) or by a similarity level
  (the steps in order while their similarity is at least the level). Its clusters numbered by their
  smallest member; each cluster's size, within-cluster sum of squares Σ‖x − c‖² (in the units
  clustered: standardized when standardized), the average and largest distance (the chosen measure)
  from its centroid, the centroids, the grand centroid, the means in the data's units and the
  distances (the chosen measure) between the centroids.
- The dendrogram's order of the leaves: from the last join down, the cluster with the smaller
  number on the left.

Each case is worked in mpmath at 50 digits from the data's exact binary values, independently of
the engine: the recursion is checked against the definitions where they exist (single, complete and
average linkage against the smallest, largest and mean distance between members; Ward's linkage on
squared Euclidean distances against twice the rise in the within-cluster sum of squares; centroid
linkage on squared Euclidean distances against the squared distance between centroids), and the
heights against SciPy's `scipy.cluster.hierarchy.linkage` (its Ward's, centroid and median methods
work on squared Euclidean distances inside and give their square roots).

Published examples: Johnson and Wichern's distance matrix of five objects, Example 12.3 (single
linkage: joins at 2, 3, 5 and 6) and Example 12.5 (complete linkage: joins at 2, 5, 9 and 11); the
Learn article's eight extrusion dies (cluster-observations.md: standardized, Euclidean distance,
average linkage, joins at 0.382, 0.683, 0.698, 0.874, 1.244, 2.041 and 3.193, three clusters).

The output is src/analyses/references/cluster.json. Run from the repository root:

    python3 scripts/references/cluster.py > src/analyses/references/cluster.json
"""
import json, random, sys
from mpmath import mp, mpf, sqrt, fabs

mp.dps = 50

TIE = mpf('1e-12')


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def close(a, b, rel=mpf('1e-30')):
    return fabs(a - b) <= rel * max(mpf(1), fabs(a), fabs(b))


def lance_williams(linkage, dkj, dlj, dkl, nk, nl, nj):
    nm = nk + nl
    if linkage == 'single':
        return min(dkj, dlj)
    if linkage == 'complete':
        return max(dkj, dlj)
    if linkage == 'average':
        return (nk * dkj + nl * dlj) / nm
    if linkage == 'mcquitty':
        return (dkj + dlj) / 2
    if linkage == 'centroid':
        return (nk * dkj + nl * dlj) / nm - mpf(nk * nl) * dkl / (nm * nm)
    if linkage == 'median':
        return (dkj + dlj) / 2 - dkl / 4
    if linkage == 'ward':
        return ((nj + nk) * dkj + (nj + nl) * dlj - nj * dkl) / (nj + nm)
    raise ValueError(linkage)


def amalgamate(ids, d, linkage, dmax):
    """The joins, each [a, b, distance, size], a < b by number, from the distances d[(i, j)]."""
    active = list(ids)
    size = {i: 1 for i in ids}
    members = {i: [i] for i in ids}
    dist = dict(d)

    def get(i, j):
        return dist[(i, j)] if i < j else dist[(j, i)]

    steps = []
    tol = TIE * dmax
    while len(active) > 1:
        smallest = min(get(i, j) for x, i in enumerate(active) for j in active[x + 1:])
        pair = next((i, j) for x, i in enumerate(active) for j in active[x + 1:] if get(i, j) <= smallest + tol)
        a, b = pair
        dab = get(a, b)
        steps.append([a, b, dab, size[a] + size[b]])
        for j in active:
            if j in (a, b):
                continue
            new = lance_williams(linkage, get(a, j), get(b, j), dab, size[a], size[b], size[j])
            if a < j:
                dist[(a, j)] = new
            else:
                dist[(j, a)] = new
        members[a] = members[a] + members[b]
        size[a] += size[b]
        active.remove(b)
    return steps


def leaf_order(ids, steps):
    node = {i: ('leaf', i) for i in ids}
    for a, b, _, _ in steps:
        node[a] = ('join', node[a], node[b])
        del node[b]
    (root,) = node.values()
    out, stack = [], [root]
    while stack:
        n = stack.pop()
        if n[0] == 'leaf':
            out.append(n[1])
        else:
            stack.append(n[2])
            stack.append(n[1])
    return out


def partition(ids, steps, dmax, by, k=1, level=None):
    """The steps carried out and each final cluster's members, numbered by their smallest member."""
    sims = [similarity(s[2], dmax) for s in steps]
    if by == 'clusters':
        done = len(ids) - k
    else:
        done = 0
        while done < len(steps) and sims[done] >= level:
            done += 1
    group = {i: [i] for i in ids}
    for a, b, _, _ in steps[:done]:
        group[a] = group[a] + group.pop(b)
    clusters = [sorted(group[i]) for i in sorted(group)]
    return done, clusters


def similarity(d, dmax):
    return mpf(100) if dmax == 0 else 100 * (1 - d / dmax)


def mean(values):
    return sum(values, mpf(0)) / len(values)


def coordinates(columns, standardize):
    n = len(columns[0])
    out = []
    for col in columns:
        x = [mpf(v) for v in col]
        if standardize:
            m = mean(x)
            s = sqrt(sum((v - m) ** 2 for v in x) / (n - 1))
            check(s > 0, 'a column that varies')
            x = [(v - m) / s for v in x]
        out.append(x)
    return out


def distance_fn(kind, coords):
    n = len(coords[0])
    if kind in ('pearson', 'squaredPearson'):
        weights = []
        for x in coords:
            m = mean(x)
            v = sum((t - m) ** 2 for t in x) / (n - 1)
            check(v > 0, 'a column that varies for Pearson distance')
            weights.append(1 / v)
    else:
        weights = [mpf(1)] * len(coords)

    def d(a, b):
        if kind == 'manhattan':
            return sum(fabs(p - q) for p, q in zip(a, b))
        sq = sum(w * (p - q) ** 2 for w, p, q in zip(weights, a, b))
        return sq if kind in ('squaredEuclidean', 'squaredPearson') else sqrt(sq)
    return d


def definitions(linkage, distance, ids, points, steps, d):
    """The recursion's heights against the linkage's definition, where it has one."""
    clusters = {i: [i] for i in ids}
    for a, b, h, _ in steps:
        A, B = clusters[a], clusters[b]
        pairs = [d(points[i], points[j]) for i in A for j in B]
        if linkage == 'single':
            check(close(h, min(pairs)), 'single linkage is the smallest distance between members')
        elif linkage == 'complete':
            check(close(h, max(pairs)), 'complete linkage is the largest distance between members')
        elif linkage == 'average':
            check(close(h, sum(pairs) / len(pairs)), 'average linkage is the mean distance between members')
        elif distance == 'squaredEuclidean' and linkage in ('ward', 'centroid'):
            p = len(points[A[0]])
            ca = [mean([points[i][j] for i in A]) for j in range(p)]
            cb = [mean([points[i][j] for i in B]) for j in range(p)]
            between = sum((x - y) ** 2 for x, y in zip(ca, cb))
            if linkage == 'centroid':
                check(close(h, between, mpf('1e-25')), 'centroid linkage is the squared distance between centroids')
            else:
                rise = mpf(len(A) * len(B)) / (len(A) + len(B)) * between
                check(close(h, 2 * rise, mpf('1e-25')), "Ward's linkage is twice the rise in the sum of squares")
        clusters[a] = A + B


def scipy_check(linkage, distance, rows, heights):
    """SciPy's heights, sorted, against the recursion's (cases with no ties)."""
    import numpy as np
    from scipy.cluster.hierarchy import linkage as scipy_linkage
    from scipy.spatial.distance import pdist
    X = np.array(rows, dtype=float)
    method = {'mcquitty': 'weighted'}.get(linkage, linkage)
    if linkage in ('ward', 'centroid', 'median'):
        if distance != 'squaredEuclidean':
            return
        Z = scipy_linkage(X, method=method, metric='euclidean')
        theirs = sorted(float(h) ** 2 for h in Z[:, 2])
    else:
        if distance in ('pearson', 'squaredPearson'):
            y = pdist(X, 'seuclidean', V=X.var(axis=0, ddof=1))
            if distance == 'squaredPearson':
                y = y ** 2
        else:
            y = pdist(X, {'euclidean': 'euclidean', 'squaredEuclidean': 'sqeuclidean', 'manhattan': 'cityblock'}[distance])
        theirs = sorted(float(h) for h in scipy_linkage(y, method=method)[:, 2])
    ours = sorted(float(h) for h in heights)
    for a, b in zip(ours, theirs):
        check(abs(a - b) <= 1e-9 * max(1.0, abs(a)), f'SciPy agrees ({linkage}, {distance}): {a} against {b}')


cases = []


def num(x):
    return float(x)


def observations(name, columns, standardize=False, distance='euclidean', linkage='single', by='clusters', k=1, level=None,
                 scipy=True):
    n = len(columns[0])
    used = [i for i in range(n) if all(c[i] is not None for c in columns)]
    left_out = [i for i in range(n) if i not in used]
    ids = [i + 1 for i in used]
    data = [[c[i] for i in used] for c in columns]
    coords = coordinates(data, standardize)
    points = {ids[r]: [coords[j][r] for j in range(len(coords))] for r in range(len(used))}
    d = distance_fn(distance, coords)
    D = {}
    for x, i in enumerate(ids):
        for j in ids[x + 1:]:
            D[(i, j)] = d(points[i], points[j])
    dmax = max(D.values()) if D else mpf(0)
    steps = amalgamate(ids, D, linkage, dmax)
    definitions(linkage, distance, ids, points, steps, d)
    if scipy and len(ids) > 2:
        scipy_check(linkage, distance, [[float(v) for v in points[i]] for i in ids], [s[2] for s in steps])
    done, clusters = partition(ids, steps, dmax, by, k, None if level is None else mpf(level))
    p = len(columns)
    raw = {ids[r]: [mpf(data[j][r]) for j in range(p)] for r in range(len(used))}
    stats, centroids, means = [], [], []
    for members in clusters:
        c = [mean([points[i][j] for i in members]) for j in range(p)]
        dists = [d(points[i], c) for i in members]
        stats.append({
            'size': len(members),
            'wss': num(sum(sum((points[i][j] - c[j]) ** 2 for j in range(p)) for i in members)),
            'average': num(mean(dists)),
            'maximum': num(max(dists)),
        })
        centroids.append([num(v) for v in c])
        means.append([num(mean([raw[i][j] for i in members])) for j in range(p)])
    cents = [[mean([points[i][j] for i in members]) for j in range(p)] for members in clusters]
    between = [[num(d(a, b)) for b in cents] for a in cents]
    expected = {
        'leftOut': left_out,
        'dMax': num(dmax),
        'steps': [{'joined': [a, b], 'distance': num(h), 'similarity': num(similarity(h, dmax)), 'size': s} for a, b, h, s in steps],
        'done': done,
        'clusters': clusters,
        'stats': stats,
        'centroids': centroids,
        'grand': [num(mean([points[i][j] for i in ids])) for j in range(p)],
        'means': means,
        'grandMeans': [num(mean([raw[i][j] for i in ids])) for j in range(p)],
        'between': between,
        'order': leaf_order(ids, steps),
    }
    inp = {'columns': columns, 'standardize': standardize, 'distance': distance, 'linkage': linkage, 'partition': by}
    if by == 'clusters':
        inp['clusters'] = k
    else:
        inp['similarity'] = level
    cases.append({'name': name, 'command': 'observations', 'input': inp, 'expected': expected})
    return expected


def variables(name, columns, distance='correlation', linkage='single', by='clusters', k=1, level=None):
    n = len(columns[0])
    used = [i for i in range(n) if all(c[i] is not None for c in columns)]
    left_out = [i for i in range(n) if i not in used]
    p = len(columns)
    xs = []
    for c in columns:
        x = [mpf(c[i]) for i in used]
        m = mean(x)
        xs.append([v - m for v in x])
    r = [[sum(a * b for a, b in zip(xs[i], xs[j])) / sqrt(sum(a * a for a in xs[i]) * sum(b * b for b in xs[j])) for j in range(p)]
         for i in range(p)]
    ids = list(range(1, p + 1))
    D = {}
    for i in ids:
        for j in ids[i:]:
            rij = r[i - 1][j - 1]
            D[(i, j)] = 1 - (fabs(rij) if distance == 'absolute' else rij)
    dmax = mpf(1) if distance == 'absolute' else mpf(2)
    steps = amalgamate(ids, D, linkage, dmax)
    done, clusters = partition(ids, steps, dmax, by, k, None if level is None else mpf(level))
    expected = {
        'leftOut': left_out,
        'dMax': num(dmax),
        'correlations': [[num(v) for v in row] for row in r],
        'steps': [{'joined': [a, b], 'distance': num(h), 'similarity': num(similarity(h, dmax)), 'size': s} for a, b, h, s in steps],
        'done': done,
        'clusters': clusters,
        'order': leaf_order(ids, steps),
    }
    inp = {'columns': columns, 'distance': distance, 'linkage': linkage, 'partition': by}
    if by == 'clusters':
        inp['clusters'] = k
    else:
        inp['similarity'] = level
    cases.append({'name': name, 'command': 'variables', 'input': inp, 'expected': expected})
    return expected


def matrix(name, rows, linkage):
    """A published distance matrix, through the recursion alone (the engine's `amalgamate`)."""
    n = len(rows)
    ids = list(range(1, n + 1))
    D = {(i, j): mpf(rows[j - 1][i - 1]) for i in ids for j in ids[i:]}
    dmax = max(D.values())
    steps = amalgamate(ids, D, linkage, dmax)
    cases.append({
        'name': name,
        'command': 'matrix',
        'input': {'distances': rows, 'linkage': linkage},
        'expected': {
            'steps': [{'joined': [a, b], 'distance': num(h), 'similarity': num(similarity(h, dmax)), 'size': s} for a, b, h, s in steps],
            'order': leaf_order(ids, steps),
        },
    })
    return steps


ACIDITY = [8.3, 7.6, 8.0, 8.4, 7.4, 6.5, 5.3, 4.8, 5.6, 5.4, 6.3, 5.8, 3.8, 5.0, 5.0, 4.5, 4.3, 5.3]
AROMA = [8.0, 7.6, 7.3, 7.6, 6.5, 6.7, 7.0, 6.0, 6.6, 6.1, 6.6, 6.6, 4.6, 4.4, 5.1, 4.8, 4.4, 5.0]
SWEETNESS = [7.7, 7.2, 7.7, 7.5, 7.6, 6.5, 6.0, 4.7, 5.8, 6.0, 5.6, 6.0, 4.6, 5.6, 4.9, 5.2, 4.2, 5.0]
BODY = [4.8, 4.2, 4.3, 4.6, 3.7, 5.0, 7.9, 7.1, 6.5, 7.3, 6.8, 7.0, 6.2, 4.7, 4.9, 6.1, 6.0, 6.0]
BITTERNESS = [4.4, 4.4, 4.4, 4.7, 3.8, 5.2, 8.6, 6.9, 7.5, 7.4, 7.0, 8.0, 6.7, 4.7, 6.6, 5.7, 5.6, 5.6]
AFTERTASTE = [5.6, 5.6, 6.3, 6.3, 4.8, 6.5, 7.5, 6.4, 6.5, 7.8, 6.7, 7.1, 5.2, 4.2, 5.0, 5.7, 4.7, 5.1]
COFFEE = [ACIDITY, AROMA, SWEETNESS, BODY, BITTERNESS, AFTERTASTE]

LINKAGES = ['single', 'complete', 'average', 'centroid', 'median', 'mcquitty', 'ward']
DISTANCES = ['euclidean', 'squaredEuclidean', 'manhattan', 'pearson', 'squaredPearson']


def main():
    # Johnson and Wichern, Example 12.3 and 12.5: five objects.
    jw = [[0, 9, 3, 6, 11], [9, 0, 7, 5, 10], [3, 7, 0, 9, 2], [6, 5, 9, 0, 8], [11, 10, 2, 8, 0]]
    single = matrix('Johnson and Wichern, Example 12.3 (single linkage)', jw, 'single')
    check([float(s[2]) for s in single] == [2, 3, 5, 6], 'J&W 12.3 joins at 2, 3, 5 and 6')
    check([s[:2] for s in single] == [[3, 5], [1, 3], [2, 4], [1, 2]], 'J&W 12.3 joins (35), then 1, (24), all')
    complete = matrix('Johnson and Wichern, Example 12.5 (complete linkage)', jw, 'complete')
    check([float(s[2]) for s in complete] == [2, 5, 9, 11], 'J&W 12.5 joins at 2, 5, 9 and 11')
    check([s[:2] for s in complete] == [[3, 5], [2, 4], [1, 2], [1, 3]], 'J&W 12.5 joins (35), (24), (124), all')
    for linkage in ['average', 'centroid', 'median', 'mcquitty', 'ward']:
        matrix(f'Johnson and Wichern\'s five objects, {linkage} linkage', jw, linkage)

    # The Learn article's eight extrusion dies.
    wall = [0.046, 0.079, 0.021, 0.113, 0.052, 0.082, 0.082, 0.116]
    rough = [0.92, 1.18, 1.07, 1.75, 0.72, 0.97, 1.15, 1.48]
    output = [413.0, 448.0, 424.0, 376.0, 405.0, 465.0, 460.0, 385.0]
    dies = observations('The extrusion dies (the Learn article)', [wall, rough, output], standardize=True, distance='euclidean',
                        linkage='average', k=3)
    check([round(s['distance'], 3) for s in dies['steps']] == [0.382, 0.683, 0.698, 0.874, 1.244, 2.041, 3.193], 'the dies joins')
    check([s['joined'] for s in dies['steps']] == [[2, 7], [1, 5], [2, 6], [4, 8], [1, 3], [1, 2], [1, 4]], 'the dies pairs')
    check(dies['clusters'] == [[1, 3, 5], [2, 6, 7], [4, 8]], 'the dies three clusters')
    check([round(v, 3) for v in dies['means'][0]] == [0.040, 0.903, 414.0], 'cluster 1 means')
    for linkage in ['single', 'complete']:
        other = observations(f'The extrusion dies, {linkage} linkage', [wall, rough, output], standardize=True, linkage=linkage, k=3)
        check(other['clusters'] == dies['clusters'], f'{linkage} linkage gives the same three clusters')

    # The coffees of Help › Examples: standardized, squared Euclidean, Ward's linkage, three clusters.
    coffee = observations('The 18 coffees (Help › Examples)', COFFEE, standardize=True, distance='squaredEuclidean', linkage='ward', k=3)
    check(coffee['clusters'] == [list(range(1, 7)), list(range(7, 13)), list(range(13, 19))], 'three styles of six')
    variables('The six attributes (Help › Examples)', COFFEE, linkage='average', k=3)
    variables('The six attributes, absolute correlation, single linkage', COFFEE, distance='absolute', linkage='single', by='similarity',
              level=60)

    # Every linkage with every distance, on seeded data.
    rng = random.Random(20261224)
    pts = [[round(rng.gauss(mu, 1.0), 2) for mu in center] for center in [(0, 0, 0)] * 5 + [(4, 1, -2)] * 5 + [(1, 5, 3)] * 4]
    cols = [[row[j] for row in pts] for j in range(3)]
    for linkage in LINKAGES:
        for distance in DISTANCES:
            observations(f'Fourteen points, {linkage} linkage, {distance} distance', cols, distance=distance, linkage=linkage,
                         standardize=(distance == 'euclidean' and linkage in ('single', 'ward')), k=3)
    for linkage in LINKAGES:
        observations(f'Fourteen points by similarity 70, {linkage} linkage', cols, standardize=True, distance='squaredEuclidean',
                     linkage=linkage, by='similarity', level=70)
    # Five columns of mixed scales, standardized.
    wide = [[round(rng.uniform(0, 10) * scale, 3) for _ in range(25)] for scale in (1, 100, 0.01, 1000, 3)]
    observations('Twenty-five rows of five columns, standardized, complete linkage', wide, standardize=True, linkage='complete', k=4)
    observations('Twenty-five rows, Pearson distance, average linkage', wide, distance='pearson', linkage='average', k=5)
    observations('Twenty-five rows, Manhattan distance, McQuitty linkage', wide, standardize=True, distance='manhattan',
                 linkage='mcquitty', by='similarity', level=50)

    # The edges.
    with_gaps = [list(c) for c in cols]
    with_gaps[0][2] = None
    with_gaps[2][9] = None
    observations('Missing values leave their rows out', with_gaps, standardize=True, linkage='average', k=3)
    twins = [[1.0, 1.0, 2.0, 5.0, 5.0, 1.0], [3.0, 3.0, 4.0, 7.0, 7.0, 3.0]]
    observations('Identical observations join at distance 0 (the lowest rows first)', twins, linkage='single', k=2, scipy=False)
    observations('Identical observations, Ward\'s linkage', twins, distance='squaredEuclidean', linkage='ward', k=1, scipy=False)
    observations('Two observations, the fewest', [[1.5, 4.0], [2.0, -1.0]], linkage='complete', k=1, scipy=False)
    observations('One row a cluster', [[1.0, 2.5, 4.0, 7.0], [0.0, 1.0, 0.5, 2.0]], linkage='average', k=4, scipy=False)
    observations('A column with no spread, not standardized', [[1.0, 2.0, 4.0, 8.0, 9.0], [3.0, 3.0, 3.0, 3.0, 3.0]],
                 linkage='centroid', distance='squaredEuclidean', k=2)
    observations('Every observation the same', [[2.0, 2.0, 2.0], [5.0, 5.0, 5.0]], linkage='average', k=1, scipy=False)
    off = [[1e9 + v for v in c] for c in cols]
    observations('A billion off', off, linkage='average', distance='euclidean', k=3, scipy=False)
    observations('A billion off, squared Euclidean, Ward', off, linkage='ward', distance='squaredEuclidean', k=3, scipy=False)
    observations('Values near 1e150', [[v * 1e150 for v in c] for c in cols], linkage='complete', distance='squaredEuclidean', k=3,
                 scipy=False)
    observations('Values near 1e-150', [[v * 1e-150 for v in c] for c in cols], linkage='ward', distance='squaredEuclidean', k=3,
                 scipy=False)
    observations('Values near 1e-150, Manhattan', [[v * 1e-150 for v in c] for c in cols], linkage='single', distance='manhattan', k=2,
                 scipy=False)
    observations('Values near 1e150, standardized', [[v * 1e150 for v in c] for c in cols], standardize=True, linkage='median',
                 distance='euclidean', k=3, scipy=False)
    observations('Ward on Euclidean distances can pass d_max (similarity below 0)', cols, linkage='ward', distance='euclidean', k=2,
                 scipy=False)

    # Cluster variables.
    base = [rng.gauss(0, 1) for _ in range(30)]
    other = [rng.gauss(0, 1) for _ in range(30)]
    vs = [
        [round(10 + 2 * b + rng.gauss(0, 0.6), 2) for b in base],
        [round(5 - 1.5 * b + rng.gauss(0, 0.8), 2) for b in base],
        [round(3 * o + rng.gauss(0, 0.7), 2) for o in other],
        [round(o + b + rng.gauss(0, 1.0), 2) for o, b in zip(other, base)],
        [round(rng.gauss(50, 4), 1) for _ in range(30)],
    ]
    for linkage in LINKAGES:
        variables(f'Five variables, correlation, {linkage} linkage', vs, linkage=linkage, k=2)
        variables(f'Five variables, absolute correlation, {linkage} linkage', vs, distance='absolute', linkage=linkage, k=3)
    variables('Five variables by similarity 75', vs, linkage='average', by='similarity', level=75)
    gaps = [list(c) for c in vs]
    gaps[1][4] = None
    gaps[3][20] = None
    variables('Missing values leave their rows out (variables)', gaps, linkage='complete', k=2)
    variables('Two variables, two rows, the fewest', [[1.0, 2.0], [5.0, 3.0]], linkage='single', k=1)
    variables('A billion off (variables)', [[1e9 + v for v in c] for c in vs], linkage='average', k=2)
    variables('Values near 1e150 and 1e-150 (variables)', [[v * s for v in c] for c, s in zip(vs, [1e150, 1e-150, 1, 1e100, 1e-100])],
              linkage='ward', k=2)
    variables('Identical variables (distance 0)', [vs[0], list(vs[0]), vs[2]], linkage='single', k=2)

    json.dump({'source': 'scripts/references/cluster.py (mpmath at 50 digits)', 'cases': cases}, sys.stdout, indent=1,
              ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
