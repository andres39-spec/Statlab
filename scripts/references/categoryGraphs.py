"""
Reference values for Graph › Bar chart and Graph › Pie chart (crates/statlab-engine/src/category_graphs.rs).

Every number is worked out again here with exact fractions, plainly and separately from the
engine's scripts, and checked against published values before it is written.

Bar chart. The bars along the axis are the values of the first category variable: alphabetically
(numbers inside text compared as numbers), as they first appear in the worksheet, or by the size of
their bars (ties alphabetically); the bars within each one, side by side or
stacked, are the values of the second category variable, or the variables when there are several.
A bar is:
- for counts of unique values, the number of rows with that combination of categories;
- for a function of a variable, the sum, mean, median, minimum, maximum, sample standard
  deviation, number of values or number of missing values of the rows with that combination;
- for values from a table, the sum of the values with that combination of categories, or each
  row's value when there is no category variable.
Rows without a value in a category variable are left out. Percents are of the total of every bar,
or of the bars within each category.

Pie chart. Counts of each value of a category column, or the sum of a column of values for each
label of a category column (negative and missing values left out). Slices in the same orders, one
pie per column and per value of a By column (alphabetically); slices under the chosen percent go into one
slice, Other, placed last (one category on its own keeps its name); and no more than 7 slices
keep their own name: the smallest go into Other until 7 are left, and Other always holds at least
two categories (so 8 categories become 6 slices and Other).

Published checks:

- Freedman, Pisani and Purves, Statistics, 4th ed. (2007), chapter 2, section 4, Table 1: the
  applicants to the six largest majors at the University of California, Berkeley, in fall 1973,
  by sex, with the percent admitted (from Bickel, Hammel and O'Connell, "Sex bias in graduate
  admissions: data from Berkeley", Science 187, 1975). Men: 825, 560, 325, 417, 191 and 373
  applicants, 62, 63, 37, 33, 28 and 6% admitted; women: 108, 25, 593, 375, 393 and 341, 82, 68,
  34, 35, 24 and 7% admitted; in all 2691 men and 1835 women.
- Montgomery, Design and Analysis of Experiments, 8th ed., Example 3.1, Table 3.1: the plasma etch
  rates at four RF powers, with totals 2756, 2937, 3127 and 3535 and averages 551.2, 587.4, 625.4
  and 707.0; grand total 12,355 and grand average 617.75.
- The Learn articles' examples: scrapped units per line (content/learn/en/bar-chart.md), 1,080 of
  229,600 units produced, and scrap cost by defect type (pie-chart.md), 41,400 USD with short shots
  at 43.5% and warp, burn marks and color streaks together 10.6% as "Other".

Run from the repository root:

    /tmp/refenv/bin/python scripts/references/categoryGraphs.py > src/analyses/references/category-graphs.json
"""
import json, re, sys
from fractions import Fraction

import mpmath as mp

mp.mp.dps = 40
MAX_NAMED = 7


def check(ok, what):
    if not ok:
        sys.exit(f'check failed: {what}')


def fl(x):
    return None if x is None else float(x)


def exact(value):
    """A worksheet number as an exact fraction (its shortest decimal, as typed); None if missing."""
    return None if value is None else Fraction(repr(value))


def levels_of(labels, order):
    """A category column's values in order: as they first appear in the worksheet, or alphabetically
    with numbers inside text compared as numbers (the order of increasing and decreasing ties)."""
    seen = list(dict.fromkeys(label for label in labels if label is not None))
    if order == 'worksheet':
        return seen
    natural = lambda text: [(0, int(part), '') if part.isdigit() else (1, 0, part.casefold()) for part in re.split(r'(\d+)', text) if part]
    return sorted(seen, key=natural)


# ——— Bar chart ———


def statistic(stat, values):
    """A statistic of the values of one bar (None for a missing value)."""
    present = [exact(v) for v in values if v is not None]
    n = len(present)
    if stat == 'count':
        return Fraction(n)
    if stat == 'missing':
        return Fraction(len(values) - n)
    if n == 0:
        return None
    if stat == 'sum':
        return sum(present, Fraction(0))
    if stat == 'mean':
        return sum(present, Fraction(0)) / n
    ordered = sorted(present)
    if stat == 'median':
        return ordered[n // 2] if n % 2 else (ordered[n // 2 - 1] + ordered[n // 2]) / 2
    if stat == 'minimum':
        return ordered[0]
    if stat == 'maximum':
        return ordered[-1]
    if stat == 'stdev':
        if n < 2:
            return None
        mean = sum(present, Fraction(0)) / n
        variance = sum(((v - mean) ** 2 for v in present), Fraction(0)) / (n - 1)
        return mp.sqrt(mp.mpf(variance.numerator) / variance.denominator)
    raise ValueError(stat)


def bar(case):
    """The bars of a bar chart, as defined in the docstring."""
    bars, stat, ys, cats = case['bars'], case.get('stat'), case.get('ys', []), case.get('categories', [])
    columns = [values for _, values in ys] + [c['labels'] for c in cats]
    length = max(len(c) for c in columns)
    at = lambda column, row: column[row] if row < len(column) else None
    rows = [r for r in range(length) if all(at(c['labels'], r) is not None for c in cats)]
    missing = length - len(rows)
    present = lambda c: {at(c['labels'], r) for r in rows}
    order = case.get('order', 'alphabetical')
    levels = [[level for level in levels_of(c['labels'], order) if level in present(c)] for c in cats]

    if bars == 'counts':
        outer = levels[0]
        inner = levels[1] if len(cats) > 1 else None
        key = lambda r: (at(cats[0]['labels'], r), at(cats[1]['labels'], r) if inner is not None else None)
        cell = lambda o, i: Fraction(sum(1 for r in rows if key(r) == (o, i)))
        values = [[cell(o, i) for i in (inner or [None])] for o in outer]
        n = None
    else:
        stat = 'sum' if bars == 'table' else stat
        if len(ys) == 1:
            if cats:
                outer, inner = levels[0], (levels[1] if len(cats) > 1 else None)
            else:
                outer = [ys[0][0]] if bars == 'function' else [str(r + 1) for r in rows]
                inner = None
        else:
            outer = levels[0] if cats else ([name for name, _ in ys] if bars == 'function' else [str(r + 1) for r in rows])
            inner = [name for name, _ in ys] if cats or bars == 'table' else None

        def members(o, i):
            """The rows and the column of one bar."""
            if len(ys) == 1:
                y = ys[0][1]
                if not cats:
                    chosen = rows if bars == 'function' else [int(o) - 1]
                else:
                    chosen = [r for r in rows if at(cats[0]['labels'], r) == o and (i is None or at(cats[1]['labels'], r) == i)]
                return chosen, y
            if not cats:
                if bars == 'function':
                    return rows, dict(ys)[o]
                return [int(o) - 1], dict(ys)[i]
            return [r for r in rows if at(cats[0]['labels'], r) == o], dict(ys)[i]

        values, n = [], []
        for o in outer:
            row_values, row_n = [], []
            for i in (inner or [None]):
                chosen, y = members(o, i)
                data = [at(y, r) for r in chosen]
                empty = not chosen
                row_values.append(None if empty and stat not in ('count', 'missing') else statistic(stat, data))
                row_n.append(sum(1 for v in data if v is not None))
            values.append(row_values)
            n.append(row_n)
        n = n if bars == 'function' else None

    # The order of the bars along the axis.
    if order in ('increasing', 'decreasing'):
        totals = [sum((v for v in row if v is not None), Fraction(0)) if any(v is not None for v in row) else None for row in values]
        # Bars without a value go last; Python's sort is stable, so ties keep their order.
        positions = sorted(range(len(outer)), key=lambda k: (totals[k] is None, 0 if totals[k] is None else (totals[k] if order == 'increasing' else -totals[k])))
        outer = [outer[k] for k in positions]
        values = [values[k] for k in positions]
        n = None if n is None else [n[k] for k in positions]

    percent = case.get('percent', 'none')
    percents = None
    if percent == 'total':
        total = sum((v for row in values for v in row if v is not None), Fraction(0))
        percents = [[None if v is None or total == 0 else 100 * Fraction(v) / total for v in row] for row in values]
    elif percent == 'category':
        percents = []
        for row in values:
            total = sum((v for v in row if v is not None), Fraction(0))
            percents.append([None if v is None or total == 0 else 100 * Fraction(v) / total for v in row])
    return {
        'outer': outer,
        'inner': inner,
        'values': [[fl(v) for v in row] for row in values],
        'percents': None if percents is None else [[fl(p) for p in row] for row in percents],
        'n': n,
        'missing': missing,
    }




def counted(table):
    """Rows of labels from a table of counts: {(labels...): count}."""
    columns = [[] for _ in next(iter(table))]
    for labels, count in table.items():
        for _ in range(count):
            for column, label in zip(columns, labels):
                column.append(label)
    return columns


bar_cases = []


def bar_case(name, case, note=''):
    expected = bar(case)
    bar_cases.append({'name': name, 'note': note, 'input': case, 'expected': expected})
    return expected


# Freedman, Pisani and Purves, Table 1: applicants by major, sex and decision.
MAJORS = ['A', 'B', 'C', 'D', 'E', 'F']
ADMITTED = {
    'Men': {'A': (512, 313), 'B': (353, 207), 'C': (120, 205), 'D': (138, 279), 'E': (53, 138), 'F': (22, 351)},
    'Women': {'A': (89, 19), 'B': (17, 8), 'C': (202, 391), 'D': (131, 244), 'E': (94, 299), 'F': (24, 317)},
}
PUBLISHED = {
    'Men': {'applicants': [825, 560, 325, 417, 191, 373], 'percent': [62, 63, 37, 33, 28, 6]},
    'Women': {'applicants': [108, 25, 593, 375, 393, 341], 'percent': [82, 68, 34, 35, 24, 7]},
}
for sex in ['Men', 'Women']:
    table = {}
    for major in MAJORS:
        yes, no = ADMITTED[sex][major]
        table[(major, 'Admitted')] = yes
        table[(major, 'Rejected')] = no
    major, decision = counted(table)
    ref = bar_case(
        f'berkeley-{sex.lower()}',
        {
            'bars': 'counts',
            'categories': [
                {'name': 'Major', 'labels': major},
                {'name': 'Decision', 'labels': decision},
            ],
            'layout': 'stack',
            'percent': 'category',
        },
        note=f'{sex}: one row per applicant, percent admitted within each major',
    )
    applicants = [sum(row) for row in ref['values']]
    check(applicants == PUBLISHED[sex]['applicants'], f'{sex} applicants per major')
    check([round(row[0]) for row in ref['percents']] == PUBLISHED[sex]['percent'], f'{sex} percent admitted per major')
check(sum(PUBLISHED['Men']['applicants']) == 2691 and sum(PUBLISHED['Women']['applicants']) == 1835, 'applicants in all')

# Applicants by major and sex, as a two-way table (values from a table, one column per sex).
ref = bar_case(
    'berkeley-table',
    {
        'bars': 'table',
        'ys': [['Men', PUBLISHED['Men']['applicants']], ['Women', PUBLISHED['Women']['applicants']]],
        'categories': [{'name': 'Major', 'labels': MAJORS}],
        'layout': 'cluster',
        'percent': 'total',
        'order': 'decreasing',
    },
    note='a two-way table, majors by total applicants',
)
check(ref['outer'] == ['A', 'C', 'D', 'F', 'B', 'E'], 'majors by applicants')  # 933, 918, 792, 714, 585, 584
check(round(sum(p for row in ref['percents'] for p in row), 9) == 100, 'percents of the total add to 100')

# Montgomery, Table 3.1: etch rate (Å/min) by RF power (W).
ETCH = {160: [575, 542, 530, 539, 570], 180: [565, 593, 590, 579, 610], 200: [600, 651, 610, 637, 629], 220: [725, 700, 715, 685, 710]}
power = [str(p) for p, values in ETCH.items() for _ in values]
rate = [v for values in ETCH.values() for v in values]
etch = {}
for stat in ['sum', 'mean', 'median', 'minimum', 'maximum', 'stdev', 'count', 'missing']:
    etch[stat] = bar_case(
        f'etch-{stat}',
        {'bars': 'function', 'stat': stat, 'ys': [['Etch rate', rate]], 'categories': [{'name': 'Power', 'labels': power}], 'layout': 'cluster'},
        note=f'the {stat} of the etch rate at each power',
    )
check([row[0] for row in etch['sum']['values']] == [2756, 2937, 3127, 3535], 'etch totals')
check([row[0] for row in etch['mean']['values']] == [551.2, 587.4, 625.4, 707.0], 'etch averages')
check(sum(row[0] for row in etch['sum']['values']) == 12355, 'etch grand total')
grand = bar_case('etch-grand-mean', {'bars': 'function', 'stat': 'mean', 'ys': [['Etch rate', rate]], 'categories': []}, note='one bar: the grand average')
check(grand['values'] == [[617.75]] and grand['outer'] == ['Etch rate'], 'etch grand average')

# The bar chart article: scrapped units and units produced per line.
LINES = ['L1', 'L2', 'L3', 'L4', 'L5']
SCRAP = [198, 212, 240, 205, 225]
PRODUCED = [41000, 44500, 58200, 39800, 46100]
ref = bar_case('scrap-by-line', {'bars': 'table', 'ys': [['Scrapped units', SCRAP]], 'categories': [{'name': 'Line', 'labels': LINES}], 'percent': 'total'}, note='the bar chart article')
check(sum(row[0] for row in ref['values']) == 1080 and sum(PRODUCED) == 229600, 'scrap and production totals')
check(round(1000 * 1080 / 229600, 2) == 4.70, 'plant scrap rate')
check([round(1000 * s / p, 2) for s, p in zip(SCRAP, PRODUCED)] == [4.83, 4.76, 4.12, 5.15, 4.88], 'scrap rate per line')
bar_case('scrap-by-row', {'bars': 'table', 'ys': [['Scrapped units', SCRAP], ['Units produced', PRODUCED]], 'categories': [], 'layout': 'cluster'}, note='two columns of values, one cluster per row')

# Defects by line and shift, one row per defect, with missing labels and an empty combination.
line = ['L2', 'L1', 'L2', None, 'L3', 'L1', 'L2', 'L3', 'L1', 'L2', 'L2', 'L3', 'L1', 'L2', None]
shift = ['Night', 'Day', 'Day', 'Day', 'Night', 'Day', 'Night', 'Night', None, 'Day', 'Night', 'Night', 'Day', 'Night', 'Night']
for order in ['worksheet', 'increasing', 'decreasing']:
    bar_case(
        f'defects-{order}',
        {
            'bars': 'counts',
            'categories': [{'name': 'Line', 'labels': line}, {'name': 'Shift', 'labels': shift}],
            'layout': 'cluster',
            'percent': 'total',
            'order': order,
        },
        note=f'missing labels left out, L3 has no day-shift defects; {order} order',
    )
ref = bar_case('defects-one', {'bars': 'counts', 'categories': [{'name': 'Line', 'labels': line}], 'order': 'decreasing'}, note='one category variable, a tie')
check(ref['outer'] == ['L2', 'L1', 'L3'] and ref['missing'] == 2, 'defects per line')

# Several variables by a category, with missing values and a group of one: the function and its n.
hardness = [52.1, 53.4, None, 51.8, 54.0, 53.1, 52.7, None, 55.2]
depth = [0.81, 0.86, 0.79, None, 0.88, 0.84, 0.80, 0.83, 0.91]
oven = ['O1', 'O1', 'O1', 'O2', 'O2', 'O2', 'O3', 'O3', 'O4']
for stat in ['mean', 'stdev', 'missing']:
    bar_case(
        f'ovens-{stat}',
        {'bars': 'function', 'stat': stat, 'ys': [['Hardness', hardness], ['Depth', depth]], 'categories': [{'name': 'Oven', 'labels': oven}], 'layout': 'cluster'},
        note='two variables by oven, with missing values; O4 has one value',
    )
bar_case('ovens-no-category', {'bars': 'function', 'stat': 'median', 'ys': [['Hardness', hardness], ['Depth', depth]], 'categories': []}, note='one bar per variable')
bar_case(
    'table-negative',
    {'bars': 'table', 'ys': [['Change', [12.5, -4.0, None, 7.25, -1.5]]], 'categories': [{'name': 'Month', 'labels': ['Jan', 'Feb', 'Mar', 'Apr', 'May']}], 'order': 'increasing'},
    note='negative values and a missing one, which goes last',
)

# ——— Pie chart ———


def pie_one(labels, counts, order, combine):
    """One pie: every category with its count and percent, and the slices drawn."""
    totals, missing = {}, 0
    for label, count in zip(labels, counts):
        value = exact(count)
        if label is None or value is None or value < 0:
            missing += 1
            continue
        totals[label] = totals.get(label, Fraction(0)) + value
    names = [level for level in levels_of(labels, order) if level in totals]
    if order in ('increasing', 'decreasing'):
        names = sorted(names, key=lambda name: totals[name] if order == 'increasing' else -totals[name])
    total = sum(totals.values(), Fraction(0))
    share = lambda value: None if total == 0 else 100 * value / total
    categories = [{'label': name, 'count': fl(totals[name]), 'percent': fl(share(totals[name]))} for name in names]

    shown = [name for name in names if totals[name] > 0]
    small = [name for name in shown if combine is not None and total > 0 and share(totals[name]) < combine]
    others = small if len(small) > 1 else []
    named = [name for name in shown if name not in others]
    if len(named) > MAX_NAMED:
        # The smallest go into Other (the last of equal ones first), so that at most 7 keep their
        # names; Other always holds at least two categories.
        extra = len(named) - MAX_NAMED if others else max(2, len(named) - MAX_NAMED)
        smallest = sorted(range(len(named)), key=lambda k: (totals[named[k]], -k))[:extra]
        others = others + [named[k] for k in sorted(smallest)]
        named = [name for k, name in enumerate(named) if k not in smallest]
    slices = [{'label': name, 'count': fl(totals[name]), 'percent': fl(share(totals[name])), 'combined': 0} for name in named]
    if others:
        rest = sum((totals[name] for name in others), Fraction(0))
        slices.append({'label': None, 'count': fl(rest), 'percent': fl(share(rest)), 'combined': len(others)})
    return {'total': fl(total), 'missing': missing, 'categories': categories, 'slices': slices}


def pie(case):
    """Every pie of a pie chart: one per column, and per group of the By column."""
    by = case.get('by')
    pies = []
    columns = case['columns']
    for column in columns:
        if case['pies'] == 'counts':
            labels, counts = column['labels'], [1] * len(column['labels'])
        else:
            labels, counts = case['categories']['labels'], column['values']
        length = max(len(labels), len(counts), len(by['labels']) if by else 0)
        at = lambda values, r: values[r] if r < len(values) else None
        groups = [None] if by is None else levels_of(by['labels'], 'alphabetical')
        for group in groups:
            rows = [r for r in range(length) if by is None or at(by['labels'], r) == group]
            one = pie_one([at(labels, r) for r in rows], [at(counts, r) for r in rows], case.get('order', 'alphabetical'), case.get('combine'))
            pies.append({'variable': column['name'], 'group': group, **one})
    if by is None:
        return {'pies': pies, 'missing_by': 0}
    length = max([len(by['labels'])] + [len(c['labels'] if case['pies'] == 'counts' else c['values']) for c in columns] + ([] if case['pies'] == 'counts' else [len(case['categories']['labels'])]))
    missing_by = sum(1 for r in range(length) if (by['labels'][r] if r < len(by['labels']) else None) is None)
    return {'pies': pies, 'missing_by': missing_by}


pie_cases = []


def pie_case(name, case, note=''):
    expected = pie(case)
    pie_cases.append({'name': name, 'note': note, 'input': case, 'expected': expected})
    return expected


# The pie chart article: scrap cost by defect type.
DEFECTS = ['Short shots', 'Flash', 'Sink marks', 'Contamination', 'Warp', 'Burn marks', 'Color streaks']
COST = [18000, 9600, 6200, 3200, 1900, 1500, 1000]
ref = pie_case('scrap-cost', {'pies': 'table', 'columns': [{'name': 'Scrap cost', 'values': COST}], 'categories': {'name': 'Defect', 'labels': DEFECTS}, 'order': 'decreasing'}, note='the pie chart article')
one = ref['pies'][0]
check(one['total'] == 41400, 'scrap cost total')
check([round(s['percent'], 1) for s in one['slices']] == [43.5, 23.2, 15.0, 7.7, 4.6, 3.6, 2.4], 'scrap cost shares')
check([round(s['percent'] * 3.6, 1) for s in one['slices']] == [156.5, 83.5, 53.9, 27.8, 16.5, 13.0, 8.7], 'slice angles')
ref = pie_case('scrap-cost-other', {'pies': 'table', 'columns': [{'name': 'Scrap cost', 'values': COST}], 'categories': {'name': 'Defect', 'labels': DEFECTS}, 'order': 'decreasing', 'combine': 5}, note='slices under 5% as Other')
other = ref['pies'][0]['slices'][-1]
check(other['label'] is None and other['combined'] == 3 and round(other['percent'], 1) == 10.6, 'Other at 10.6%')

# Freedman, Pisani and Purves: applicants per major, one pie per sex (one row per applicant).
major, sex = [], []
for s in ['Men', 'Women']:
    for m, n in zip(MAJORS, PUBLISHED[s]['applicants']):
        major += [m] * n
        sex += [s] * n
ref = pie_case('berkeley-by-sex', {'pies': 'counts', 'columns': [{'name': 'Major', 'labels': major}], 'by': {'name': 'Sex', 'labels': sex}}, note='one pie per sex')
check([p['total'] for p in ref['pies']] == [2691, 1835], 'applicants per sex')
check([c['count'] for c in ref['pies'][1]['categories']] == PUBLISHED['Women']['applicants'], 'women per major')

# Nine downtime causes, one row per stop: 7 keep their names, and the smallest two go into Other
# (Software, and of Operator and Other cause, which tie, the later one alphabetically).
causes = ['Jam'] * 9 + ['Tooling'] * 7 + ['Material'] * 6 + ['Setup'] * 5 + ['Sensor'] * 4 + ['Power'] * 3 + ['Operator'] * 2 + ['Other cause'] * 2 + ['Software'] * 1 + [None]
ref = pie_case('nine-causes', {'pies': 'counts', 'columns': [{'name': 'Cause', 'labels': causes}]}, note='more than 7 slices; a blank row')
check(len(ref['pies'][0]['slices']) == 8 and ref['pies'][0]['slices'][-1]['combined'] == 2 and ref['pies'][0]['missing'] == 1, 'at most 7 slices with names')
pie_case('eight-causes', {'pies': 'counts', 'columns': [{'name': 'Cause', 'labels': causes[:-2]}], 'order': 'increasing'}, note='8 categories: 6 named and Other of 2')
pie_case('one-small', {'pies': 'table', 'columns': [{'name': 'Hours', 'values': [40, 35, 3, 22, -2, None]}], 'categories': {'name': 'Area', 'labels': ['Press', 'Weld', 'Paint', 'Assembly', 'Test', 'Pack']}, 'combine': 5}, note='a single small slice keeps its name; negative and missing values left out')
pie_case(
    'two-columns',
    {
        'pies': 'counts',
        'columns': [
            {'name': 'Before', 'labels': ['Pass', 'Fail', 'Pass', 'Pass', 'Rework']},
            {'name': 'After', 'labels': ['Pass', 'Pass', 'Pass', 'Rework', 'Pass', 'Pass']},
        ],
        'order': 'decreasing',
    },
    note='a pie per column, each with its own categories',
)



def compact(value):
    """Long columns of labels as runs, {"runs": [[label, count], ...]}, to keep the file small."""
    if isinstance(value, dict):
        return {k: compact(v) for k, v in value.items()}
    if isinstance(value, list) and len(value) > 100 and all(isinstance(v, str) or v is None for v in value):
        runs = []
        for v in value:
            if runs and runs[-1][0] == v:
                runs[-1][1] += 1
            else:
                runs.append([v, 1])
        return {'runs': runs}
    if isinstance(value, list):
        return [compact(v) for v in value]
    return value


json.dump(
    {'versions': {'mpmath': mp.__version__}, 'bar': [{**c, 'input': compact(c['input'])} for c in bar_cases], 'pie': [{**c, 'input': compact(c['input'])} for c in pie_cases]},
    sys.stdout,
    indent=1,
    ensure_ascii=False,
)
print()
