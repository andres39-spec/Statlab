//! The report cards' Show-code Python (P10): how `statlab-engine`'s `assistant.rs` weighs each
//! answer, line for line. The answers themselves come from the Python of the commands a card runs,
//! which `assistant.rs` here turns into functions placed before this code.

/// What every card's code starts with, after its functions.
pub const HELPERS: &str = r#"
RARE = 0.01  # how rarely luck alone may set off a check that is a hypothesis test
POWER = 0.8  # the power usually asked of a study
EVEN_ODDS = 0.5


def number(value):
    """A finite number, or None."""
    if value is None or isinstance(value, (bool, str)):
        return None
    value = float(value)
    return value if math.isfinite(value) else None


def numbers(values):
    return [number(v) for v in (values if values is not None else [])]


def attempt(function, **filled):
    """The function's result, or None where it refuses these data."""
    try:
        return function(**filled)
    except (ArithmeticError, LookupError, TypeError, ValueError):
        return None


def at(value, *path):
    """value[path[0]][path[1]]..., None where a step of the path is not there."""
    for key in path:
        try:
            value = value[key]
        except (TypeError, KeyError, IndexError):
            return None
    return value


def check(name, verdict, case, **found):
    return {"id": name, "verdict": verdict, "case": case} | found


def allowed(points):
    """The points past 3-sigma limits that count as a chart's own false alarms."""
    return 1 + math.floor(points / 50)


def steadiness(outside, points):
    if outside >= 4 and outside > points / 10:
        return "stop"
    return "caution" if outside > allowed(points) else "good"


def stable_case(outside, points):
    named = {"stop": "unstable", "caution": "pointsOutside"}
    return named.get(steadiness(outside, points), "fewOutside" if outside > 0 else "steady")


def limits_check(name, outside, points):
    if points == 0:
        return check(name, "none", "tooFew")
    return check(name, steadiness(outside, points), stable_case(outside, points), outside=outside, points=points)


def only(charts):
    """The one chart of a result."""
    return next(iter(charts.values())) if charts else None


def panels_of(chart):
    """A chart's panels, each as its values and the points test 1 flags."""
    panels = at(chart, "panels")
    if panels is None:
        return []
    if isinstance(panels, dict):
        return [(panel["values"], panel["tests"].get(1, panel["tests"].get("1", []))) for panel in panels.values()]
    return [(panel["values"], [i for test in panel["tests"] if test["test"] == 1 for i in test["points"]]) for panel in panels]


def outside(chart):
    """How many different points test 1 flags on a chart, and how many points it has."""
    panels = panels_of(chart)
    flagged = {int(i) for _, points in panels for i in points}
    return len(flagged), max([sum(1 for v in numbers(values) if v is not None) for values, _ in panels], default=0)


def fits(p, bound, good, bad):
    """The shape against a distribution's, by its Anderson-Darling p-value."""
    p = number(p)
    if p is None:
        return check("shape", "none", "tooFew", p=None)
    if p < RARE or bound == "<":
        return check("shape", "caution", bad, p=p)
    return check("shape", "good", good, p=p)


def gaps(missing, rows):
    share = missing / rows if rows > 0 else 0
    if missing == 0:
        verdict, case = "good", "noGaps"
    else:
        verdict, case = ("good", "someGaps") if share < 0.1 else ("caution", "manyGaps")
    return check("missing", verdict, case, missing=missing, rows=rows, share=share)


def amount_of_points(points, what):
    if points >= 20:
        verdict, case = "good", what
    else:
        verdict, case = ("caution", what + "Few") if points >= 10 else ("stop", what + "HardlyAny")
    return check("amount", verdict, case, points=points)


def average_count(events, samples):
    if samples <= 0:
        return check("counts", "none", "tooFew", average=None)
    average = events / samples
    return check("counts", "good" if average >= 5 else "caution", "counts" if average >= 5 else "smallCounts", average=average)


def resolution_check():
    """The data recorded finely enough, by the chunky-data check's own verdict."""
    row = only(attempt(resolution))
    ranks = ["adequate", "borderline", "chunky", "severe"]
    limits = [entry for entry in at(row, "limits") or [] if entry["verdict"] in ranks]
    if not limits:
        return check("resolution", "none", "tooFew")
    worst = max(reversed(limits), key=lambda entry: ranks.index(entry["verdict"]))
    verdict, case = {"adequate": ("good", "fine"), "borderline": ("caution", "borderline"), "chunky": ("caution", "coarse"),
                     "severe": ("stop", "tooCoarse")}[worst["verdict"]]
    return check("resolution", verdict, case, increment=number(row["increment"]), steps=number(worst["values"]))


def memory_check(values):
    """Whether each point remembers the one before: r1 past 2.576/sqrt(n) and above 0."""
    r = number(at(attempt(memory, values=values), "rows", 0, "r"))
    if r is None or len(values) < 10:
        return check("memory", "none", "tooFew", r=r)
    held = r * math.sqrt(len(values)) > 2.576
    return check("memory", "caution" if held else "good", "remembers" if held else "forgets", r=r)


def outliers_check():
    """Grubbs' test on each sample, its p-value shared among them."""
    tested = []
    for i, values in enumerate(samples):
        if len(values) >= 3:
            row = at(attempt(outliers, columns=[values]), "samples", 0)
            if number(at(row, "p")) is not None:
                tested.append((i, row))
    if not tested:
        return check("unusual", "none", "tooFew")
    sample, row = min(tested, key=lambda entry: entry[1]["p"])
    p = min(row["p"] * len(tested), 1)
    return check("unusual", "caution" if p < RARE else "good", "unusual" if p < RARE else "nothingUnusual",
                 sample=sample, row=row["row"], value=row["value"], p=p)


def order_check():
    """Rows in time order: each sample's individuals chart and its runs about the mean."""
    if not in_order:
        return check("order", "none", "noOrder")
    past, points, tested = 0, 0, []
    for values in samples:
        if len(values) < 8:
            continue
        panel = at(only(attempt(chart, values=values)), "panels", "i")
        if panel is not None:
            past += len(panel["tests"].get(1, []))
            points += len(panel["values"])
        p = number(at(attempt(runs, samples=[values]), "samples", 0, "p"))
        if p is not None:
            tested.append(p)
    if points == 0:
        return check("order", "none", "tooFew")
    p = min(min(tested) * len(tested), 1) if tested else None
    if past > allowed(points):
        verdict, case = "caution", "outside"
    else:
        verdict, case = ("caution", "drift") if p is not None and p < RARE else ("good", "steady")
    return check("order", verdict, case, outside=past, points=points, runsP=p)


def furthest(standardized, df):
    """The externally studentized residual furthest out, its p-value shared among the rows."""
    if df < 2:
        return None
    n = sum(1 for r in standardized if r is not None)
    found = None
    for i, r in enumerate(standardized):
        if r is None:
            continue
        left = df - r * r
        p = 0.0 if left <= 0 else min(2 * n * float(stats.t.sf(abs(r) * math.sqrt((df - 1) / left), df - 1)), 1.0)
        if found is None or p < found[1]:
            found = (i, p)
    return found
"#;

pub const TESTS: &str = r#"

def direction(p, side):
    """A one-sided test: fair when the side was chosen before the data were seen."""
    if alternative == "not-equal" or alternative is None:
        return check("direction", "good", "bothWays", p=p)
    if side is not None and (side > 0 if alternative == "less" else side < 0):
        return check("direction", "caution", "otherWay", p=p)
    if p is not None and p < alpha <= 2 * p:
        return check("direction", "caution", "hangs", p=p)
    return check("direction", "good", "oneWay", p=p)


def weighed(given, p, found):
    """The verdict on a power."""
    if given is None:
        return check("amount", "none", "noPower", **found)
    if given >= POWER:
        return check("amount", "good", "power", **found)
    if p is not None and p < alpha:
        return check("amount", "good", "found", **found)
    return check("amount", "stop" if given < EVEN_ODDS else "caution", "blind" if given < EVEN_ODDS else "weak", **found)


def least_shape(chosen):
    """The least Anderson-Darling p-value of the samples, shared among them, with its sample."""
    tested = []
    for i, values in chosen:
        out = attempt(shape, values=values)
        p = number(at(out, "p"))
        if p is not None:
            tested.append((i, 0.0 if out["bound"] == "<" else p))
    if not tested:
        return None
    sample, p = min(tested, key=lambda entry: entry[1])
    return sample, min(p * len(tested), 1)
"#;

pub const MEANS: &str = r#"

def power_of_means(sigma, p):
    """The power of this very test at the spread these data show, for the difference that matters."""
    sizes = [len(values) for values in samples]
    size = math.floor(2 / (1 / sizes[0] + 1 / sizes[1])) if test == "two-t" else min(sizes)
    if sigma is None or not sigma > 0:
        return check("amount", "stop", "flat", n=size)

    def first(**asked):
        return at(attempt(power, sigma=sigma, **asked), "rows", 0)

    if difference is None:
        seen = number(at(first(sizes=[size], effects=[], powers=[POWER]), "effect"))
        verdict, case = ("stop", "hardlyAny") if size < 3 else ("caution", "few") if size < 10 else ("good", "sees")
        return check("amount", verdict, case, n=size, detectable=None if seen is None else abs(seen))
    signed = -difference if alternative == "less" else difference
    given = number(at(first(sizes=[size], effects=[signed], powers=[]), "power"))
    needed = None if given is not None and given >= POWER else number(at(first(sizes=[], effects=[signed], powers=[POWER]), "size"))
    return weighed(given, p, {"n": size, "difference": difference, "power": given, "needed": needed})


def shape_of_means():
    """The shape, weighed only for samples of fewer than 30 values and tested from 8 on."""
    least = min(len(values) for values in samples)
    small = [(i, values) for i, values in enumerate(samples) if len(values) < 30]
    if not small:
        return check("shape", "good", "large", n=least)
    found = least_shape([(i, values) for i, values in small if len(values) >= 8])
    if found is None:
        return check("shape", "none", "tooFew", n=least)
    return check("shape", "caution" if found[1] < RARE else "good", "skewed" if found[1] < RARE else "ordinary",
                 n=least, sample=found[0], p=found[1])


def spread_check():
    """Levene's test of equal spreads, which only matters to a test that pools them."""
    out = attempt(spread, levels=samples)
    p = number(at(out, "levene", "p"))
    sds = [v for v in (number(level["StDev"]) for level in at(out, "levels") or []) if v is not None]
    ratio = max(sds) / min(sds) if sds and min(sds) > 0 else None
    if p is None:
        verdict, case = "none", "tooFew"
    elif p < RARE:
        verdict, case = ("caution", "unequalPooled") if pooled else ("good", "unequal")
    else:
        verdict, case = "good", "alikePooled" if pooled else "alike"
    return check("spread", verdict, case, ratio=ratio, p=p)


out = analysis()
statistic = None
if test == "one-t":
    row = out["samples"][0]
    sigma, p, statistic = number(row["StDev"]), number(row["p"]), number(row["statistic"])
elif test == "two-t":
    a, b = number(out["first"]["StDev"]), number(out["second"]["StDev"])
    sigma = None if a is None or b is None else math.hypot(a / math.sqrt(2), b / math.sqrt(2))
    p, statistic = number(out["p"]), number(out["statistic"])
elif test == "paired-t":
    sigma, p, statistic = number(out["difference"]["StDev"]), number(out["p"]), number(out["statistic"])
else:
    sigma, p = number(out["S"]), number(at(out, "welch", "p"))
    if p is None:
        p = number(at(out, "anova", "p"))
checks = [power_of_means(sigma, p), outliers_check(), shape_of_means()]
if test in ("two-t", "one-way"):
    checks.append(spread_check())
checks.append(order_check())
if test != "one-way":
    checks.append(direction(p, statistic))
"#;

pub const SPREADS: &str = r#"

def amount_for_spread():
    """A standard deviation from n values is known within about 1.96/sqrt(2(n - 1)) either way."""
    n = min(len(values) for values in samples)
    margin = 1.96 / math.sqrt(2 * (n - 1)) if n >= 2 else None
    verdict, case = ("good", "spreadKnown") if n >= 30 else ("caution", "spreadRough") if n >= 10 else ("stop", "spreadUnknown")
    return check("amount", verdict, case, n=n, margin=margin)


def shape_of_spread():
    """Bonett's and Levene's methods hold for other shapes; the F, chi-square and Bartlett tests do not."""
    least = min(len(values) for values in samples)
    found = least_shape([(i, values) for i, values in enumerate(samples) if len(values) >= 8])
    if found is None:
        return check("shape", "none", "tooFew", n=least)
    if found[1] < RARE:
        verdict, case = ("caution", "needsNormal") if normal_method else ("good", "robust")
    else:
        verdict, case = "good", "ordinary"
    return check("shape", verdict, case, n=least, sample=found[0], p=found[1])


out = analysis()
checks = [amount_for_spread(), outliers_check(), shape_of_spread(), order_check()]
if test == "one-variance":
    row = out["samples"][0]
    estimate, p = number(row["StDev"]), number(at(row, "bonett", "p"))
elif test == "two-variances":
    estimate, p = number(out["ratio"]), number(at(out, "f" if normal_method else "bonett", "p"))
if test != "equal-variances":
    checks.append(direction(p, None if estimate is None else estimate - hypothesized))
"#;

pub const SHARES: &str = r#"

def power_of_shares(counts, p):
    """The power of this test for the difference that matters, from the target or the samples' common share."""
    n = math.floor(2 / (1 / counts[0][1] + 1 / counts[1][1])) if len(counts) == 2 else counts[0][1]
    base = hypothesized if len(counts) == 1 else sum(e for e, _ in counts) / sum(m for _, m in counts)
    if difference is None or not 0 < base < 1:
        return check("amount", "good" if n >= 30 else "caution", "items" if n >= 30 else "fewItems", n=n)
    up = base + difference
    other = base - difference if alternative == "less" or up >= 1 else up
    found = {"n": n, "difference": difference, "base": base, "other": other, "power": None, "needed": None}
    if not 0 < other < 1:
        return check("amount", "none", "noPower", **found)

    def first(sizes, powers):
        return at(attempt(power, hypothesized=base, sizes=sizes, effects=[other], powers=powers), "rows", 0)

    given = found["power"] = number(at(first([n], []), "power"))
    if given is None or given < POWER:
        found["needed"] = number(at(first([], [POWER]), "size"))
    return weighed(given, p, found)


def few_events(counts):
    """The normal approximation for two shares asks for 5 of each outcome in each sample."""
    least = min(min(events, n - events) for events, n in counts)
    if exact:
        return check("counts", "good", "exact", least=least)
    return check("counts", "good" if least >= 5 else "caution", "enoughEvents" if least >= 5 else "rareEvents", least=least)


out = analysis()
if test == "one-proportion":
    rows = [out["samples"][0]]
    p, side = number(rows[0]["p"]), number(rows[0]["proportion"]) - hypothesized
else:
    rows = [out["first"], out["second"]]
    p = number(out["fisher"]) if number(out["fisher"]) is not None else number(out["p"])
    side = number(out["difference"]) - hypothesized
counts = [(number(row["events"]), number(row["N"])) for row in rows]
checks = [power_of_shares(counts, p), few_events(counts), direction(p, side)]
"#;

pub const RATES: &str = r#"
out = analysis()
if test == "one-poisson":
    rows = [out["samples"][0]]
    p, side = number(rows[0]["p"]), number(rows[0]["rate"]) - hypothesized
else:
    rows = [out["first"], out["second"]]
    p = number(out["exact"]) if number(out["exact"]) is not None else number(out["p"])
    side = number(out["difference"]) - hypothesized
least = min(number(row["total"]) for row in rows)
verdict, case = ("good", "rate") if least >= 10 else ("caution", "rateFew") if least >= 3 else ("stop", "rateHardlyAny")
checks = [check("amount", verdict, case, events=least), direction(p, side)]
"#;

pub const TABLE: &str = r#"
out = analysis()
expected = [v for row in out["expected"] or [] for v in numbers(row) if v is not None]
if not expected:
    checks = [check("counts", "stop", "noTable")]
else:
    small, least, cells = sum(1 for e in expected if e < 5), min(expected), len(expected)
    if not (small > cells / 5 or least < 1):  # Cochran's rule
        verdict, case = "good", "cells"
    else:
        verdict, case = ("caution", "thinCells") if number(out["fisher"]) is None else ("good", "cellsFisher")
    checks = [check("counts", verdict, case, small=small, cells=cells, least=least)]
checks.append(gaps(number(out["missing"]) or 0, (number(out["missing"]) or 0) + number(out["N"])))
"#;

pub const CAPABILITY: &str = r#"
values = samples[0]
out = analysis()
n = len(values)
if n < 25:
    verdict, case = "stop", "valuesHardlyAny"
elif n < 100:
    verdict, case = "caution", "valuesFew"
else:
    verdict, case = ("caution", "valuesFewSubgroups") if subgroups is not None and subgroups < 20 else ("good", "values")
checks = [check("amount", verdict, case, n=n, subgroups=subgroups)]
if not in_order:
    checks.append(check("stability", "none", "noOrder"))
elif normal:
    checks.append(limits_check("stability", *outside(only(attempt(chart)))))
else:
    p = number(at(attempt(runs, samples=[values]), "samples", 0, "p"))
    verdict, case = ("none", "tooFew") if p is None else ("caution", "drift") if p < RARE else ("good", "noDrift")
    checks.append(check("stability", verdict, case, runsP=p))
if normal:
    tested = attempt(shape, values=values)
    checks.append(fits(at(tested, "p"), at(tested, "bound"), "bell", "notBell"))
else:
    checks.append(fits(at(out, "adP", "value"), at(out, "adP", "bound"), "fits", "misfits"))
checks.append(resolution_check())
if lsl is None or usl is None:
    checks.append(check("center", "good", "oneLimit"))
elif not normal:
    checks.append(check("center", "good", "bothLimits"))
else:
    middle = target if target is not None else (lsl + usl) / 2
    mean, worst = number(out["mean"]), number(at(out, "indices", "Ppk"))
    off = None if mean is None else abs(mean - middle) / min(middle - lsl, usl - middle)
    if off is None:
        verdict, case = "none", "tooFew"
    elif off <= 0.25:
        verdict, case = "good", "centered"
    else:
        verdict, case = ("good", "offWithRoom") if worst is not None and worst >= 4 / 3 else ("caution", "offCenter")
    checks.append(check("center", verdict, case, off=off, mean=mean, middle=middle))
"#;

pub const RATE_CAPABILITY: &str = r#"
out = analysis()
events = number(out["defectives"] if "defectives" in out else out["defects"])
points = numbers(out["points"])
past = 0
for (low, high), point in zip(out["limits"], points):
    low, high = number(low), number(high)
    past += point is not None and ((low is not None and point < low) or (high is not None and point > high))
checks = [amount_of_points(number(out["samples"]), "samples"), average_count(events, number(out["samples"])),
          limits_check("stability", int(past), sum(1 for point in points if point is not None))]
"#;

pub const INDIVIDUALS: &str = r#"
values = samples[0]
past, points = outside(only(analysis()))
tested = attempt(shape, values=values)
checks = [amount_of_points(points, "points"), limits_check("limits", past, points),
          fits(at(tested, "p"), at(tested, "bound"), "bell", "notBell"), resolution_check(), memory_check(values)]
"#;

pub const SUBGROUPS: &str = r#"

def subgroups_check():
    """The spread from subgroup to subgroup against the one the spread within them explains."""
    out = attempt(between)
    sizes = [n for n in numbers(at(out, "sizes")) if n is not None and n > 0]
    k = len(sizes)
    means, within = number(at(out, "sigmaMeans")), number(at(out, "sigmaWithin"))
    if means is None or within is None or not within > 0:
        return check("subgroups", "none", "tooFew", ratio=None)
    ratio = means / (within / math.sqrt(sum(sizes) / k))
    room = 2.6 * 0.91 / math.sqrt(k)  # the average moving range's own scatter
    if k < 10:
        verdict, case = "none", "tooFew"
    elif ratio > max(1.5, 1 + room):
        verdict, case = "caution", "between"
    else:
        verdict, case = ("caution", "mixed") if ratio < min(0.6, 1 - room) else ("good", "rational")
    return check("subgroups", verdict, case, ratio=ratio)


drawn = only(analysis())
past, points = outside(drawn)
means = [v for v in numbers(at(drawn, "panels", "xbar", "values")) if v is not None]
checks = [amount_of_points(points, "subgroups"), limits_check("limits", past, points), subgroups_check(), resolution_check(),
          memory_check(means)]
"#;

pub const COUNTS: &str = r#"
out = analysis()
if kind == "g":
    points = number(out["points"])
    past = next((len(test["points"]) for test in out["tests"] if test["test"] == 1), 0)
else:
    past, points = outside(out if "chart" in out else only(out))
checks = [amount_of_points(points, "points"), limits_check("limits", past, points)]
if kind != "g":
    checks.append(average_count(events, counted))
if kind not in ("g", "laney-p", "laney-u"):
    sigma = number(at(attempt(scatter), "sigmaZ"))
    room = 2.6 * 0.91 / math.sqrt(points)  # sigma Z's own scatter
    if sigma is None:
        verdict, case = "none", "tooFew"
    else:
        verdict, case = ("caution", "extraScatter") if sigma > max(1.5, 1 + room) else ("good", "chanceScatter")
    checks.append(check("scatter", verdict, case, ratio=sigma))
"#;

pub const STEP: &str = r#"

def step_check(against, limit, known=None):
    """The instrument's step against what it must tell apart."""
    step = known if known is not None else number(at(only(attempt(resolution)), "increment"))
    against = [v for v in against if v is not None]
    share = step / min(against) if step is not None and against else None
    if share is None:
        verdict, case = "none", "tooFew"
    elif share <= limit * (1 + 1e-9):
        verdict, case = "good", "fineStep"
    else:
        verdict, case = ("caution", "coarseStep") if share <= 2 * limit * (1 + 1e-9) else ("stop", "tooCoarseStep")
    return check("resolution", verdict, case, increment=step, share=share, limit=limit)
"#;

pub const GAGE: &str = r#"
out = run()
means = [v for v in numbers(out["partMeans"]) if v is not None]
parts, operators = len(means), sum(1 for n in out["operatorCounts"] if n)
checks = [check("parts", "stop" if parts < 5 else "caution" if parts < 10 else "good",
                "hardlyAnyParts" if parts < 5 else "fewParts" if parts < 10 else "parts", parts=parts),
          check("operators", "good" if operators >= 3 else "caution", "operators" if operators >= 3 else "fewOperators",
                operators=operators)]
if most < 2:
    verdict, case = "stop", "unrepeated"
else:
    verdict, case = ("good", "balanced") if fewest == most else ("stop", "unbalanced")
checks.append(check("balance", verdict, case, fewest=fewest, most=most))
spread = max(means) - min(means)
share = None if tolerance is None else spread / tolerance
if known and study()["historicalUsed"]:
    verdict, case = "good", "knownSpread"
elif share is None:
    verdict, case = "none", "noTolerance"
else:
    verdict, case = ("none", "narrow") if share < 0.2 else ("good", "covers")
checks.append(check("cover", verdict, case, spread=spread, share=share))
ranges = [v for part in out["ranges"] for v in numbers(part) if v is not None]
limit = number(out["rUpper"])
past = None if limit is None else sum(1 for v in ranges if v > limit)
if past is None:
    verdict, case = "none", "tooFew"
else:
    verdict, case = ("caution", "unevenRanges") if past > allowed(len(ranges)) else ("good", "evenRanges")
checks.append(check("ranges", verdict, case, outside=past, cells=len(ranges)))
sd = number(at(only(attempt(readings)), "StDev"))
checks.append(step_check([6 * sd if sd is not None and sd > 0 else None, tolerance], 0.1))
"#;

pub const TYPE_ONE: &str = r#"
n = number(analysis()["n"])
verdict, case = ("good", "readings") if n >= 50 else ("caution", "fewReadings") if n >= 25 else ("stop", "hardlyAnyReadings")
checks = [check("amount", verdict, case, n=n), order_check(), outliers_check(), step_check([tolerance], 0.05, known=known_step)]
"#;

pub const LINEARITY: &str = r#"
levels = [level["n"] for level in analysis()["levels"]]
masters, least = len(levels), min(levels)
checks = []
verdict, case = ("good", "masters") if masters >= 5 else ("caution", "fewMasters") if masters >= 3 else ("stop", "twoMasters")
checks.append(check("parts", verdict, case, parts=masters))
verdict, case = ("good", "perMaster") if least >= 10 else ("caution", "fewPerMaster") if least >= 3 else ("stop", "hardlyAnyPerMaster")
checks.append(check("amount", verdict, case, n=least))
"#;

pub const AGREEMENT: &str = r#"
out = analysis()
items, appraisers, trials = out["samples"], out["appraisers"], out["trials"]
verdict, case = ("good", "items") if items >= 20 else ("caution", "fewItems") if items >= 10 else ("stop", "hardlyAnyItems")
checks = [check("parts", verdict, case, parts=items),
          check("operators", "good" if appraisers >= 2 else "caution", "appraisers" if appraisers >= 2 else "oneAppraiser",
                operators=appraisers),
          check("balance", "good" if trials >= 2 else "caution", "repeated" if trials >= 2 else "once", fewest=trials),
          check("cover", "caution" if rarest < 0.1 else "good", "oneSidedItems" if rarest < 0.1 else "mixedItems", share=rarest),
          check("standard", "good" if standard else "caution", "standard" if standard else "noStandard")]
"#;

pub const REGRESSION: &str = r#"

def far_row(standardized, df, leverage, rank):
    """The row furthest from the fit, and Cook's distance of the one that pulls it most."""
    far = furthest(standardized, df)
    pull = None
    for i, (r, h) in enumerate(zip(standardized, leverage)):
        if r is not None and h is not None and h < 1:
            distance = r * r * h / ((1 - h) * rank)
            if pull is None or distance > pull[1]:
                pull = (i, distance)
    if far is None:
        return check("unusual", "none", "tooFew")
    if far[1] < RARE:
        return check("unusual", "caution", "farRow", row=far[0], p=far[1])
    if pull is not None and pull[1] > 1:
        return check("unusual", "caution", "pullingRow", row=pull[0], distance=pull[1])
    return check("unusual", "good", "noFarRow", p=far[1], distance=None if pull is None else pull[1])


def curvature_check():
    """The square of each continuous predictor added to the model, its p-value shared among them."""
    if curved:
        return check("curvature", "good", "curved")
    fit = attempt(curvature)
    if line:
        p, predictor = number(at(fit, "sequential", 1, "p")), 0
        if p is None:
            return check("curvature", "none", "tooFew", p=None, predictor=0)
    else:
        tested = []
        for place, term in enumerate(at(fit, "model") or []):
            p = number(at(fit, "terms", place, "p"))
            if term >= first_square and p is not None:
                tested.append((squares[term - first_square], p))
        if not tested:
            return check("curvature", "none", "tooFew")
        predictor, p = min(tested, key=lambda entry: entry[1])
        p = min(p * len(tested), 1)
    return check("curvature", "caution" if p < RARE else "good", "bend" if p < RARE else "straight", p=p, predictor=predictor)


def fan_check(out):
    """Spearman's correlation of the residuals' sizes with the fits."""
    pairs = [(f, abs(e)) for f, e in zip(numbers(out["fits"]), numbers(out["residuals"])) if f is not None and e is not None]
    row = at(attempt(fan, columns=[[f for f, _ in pairs], [e for _, e in pairs]]), "pairs", 0)
    r, p = number(at(row, "r")), number(at(row, "p"))
    if p is None or len(pairs) < 10:
        verdict, case = "none", "tooFew"
    elif p < RARE:
        verdict, case = "caution", "widens" if r is not None and r > 0 else "narrows"
    else:
        verdict, case = "good", "level"
    return check("fan", verdict, case, r=r, p=p)


def leftover_check(out):
    if not in_order:
        return check("order", "none", "noOrder")
    left = [e for e in numbers(out["residuals"]) if e is not None]
    r = number(at(attempt(memory, values=left), "rows", 0, "r"))
    if r is None or len(left) < 10:
        return check("order", "none", "tooFew", r=r)
    held = abs(r) * math.sqrt(len(left)) > 2.576
    return check("order", "caution" if held else "good", "leftoverOrder" if held else "noLeftoverOrder", r=r)


def together(out):
    """The variance inflation factors of the model of each predictor's own effect."""
    if continuous + categorical < 2:
        return check("together", "good", "single")
    fit = attempt(main) if separate_main else out
    entries = [e for e in at(fit, "coefficients") or [] if e["term"] is not None and e["term"] < continuous]
    for entry in entries:
        if entry["aliased"]:
            return check("together", "stop", "copies", predictor=entry["term"])
    known = [(entry["term"], number(entry["vif"])) for entry in entries if number(entry["vif"]) is not None]
    if not known:
        return check("together", "none", "tooFew")
    top = max(vif for _, vif in known)
    term, vif = next(entry for entry in known if entry[1] >= top / (1 + 1e-9))  # the first of those tied
    verdict, case = ("stop", "inseparable") if vif >= 10 else ("caution", "overlap") if vif >= 5 else ("good", "separate")
    return check("together", verdict, case, vif=vif, predictor=term)


out = analysis()
n = out["n"]
rank = len(out["coefficients"]) if line else out["rank"]
slopes = max(rank - 1, 1)
standardized = numbers(out["standardized"])
if least_squares:
    spare = n - rank
    if spare < 3:
        verdict, case = "stop", "noneToSpare"
    else:
        verdict, case = ("caution", "fewRows") if spare < 10 or n < 10 * slopes else ("good", "rows")
    checks = [check("amount", verdict, case, n=n, coefficients=slopes, spare=spare), curvature_check(),
              far_row(standardized, spare, numbers(out["leverage"]), rank), fan_check(out), leftover_check(out)]
else:
    events, trials = number(out["events"]), number(out["trials"])
    events = min(events, trials - events) if events is not None and trials is not None else (events or 0)
    each = events / slopes
    verdict, case = ("stop", "hardlyAnyEvents") if each < 3 else ("caution", "fewEvents") if each < 10 else ("good", "events")
    checks = [check("amount", verdict, case, events=events, coefficients=slopes, each=each)]
    known = [(i, r) for i, r in enumerate(standardized) if r is not None]
    if not known:
        checks.append(check("unusual", "none", "tooFew"))
    else:
        row, p = min(((i, min(2 * len(known) * float(special.ndtr(-abs(r))), 1.0)) for i, r in known), key=lambda entry: entry[1])
        checks.append(check("unusual", "caution", "farRow", row=row, p=p) if p < RARE else
                      check("unusual", "good", "noFarRow", p=p, distance=None))
    grouped = at(out, "goodness", "hosmerLemeshow")
    p = number(at(grouped, "p")) if grouped else number(at(out, "goodness", "deviance", "p"))
    if p is None:
        verdict, case = "none", "tooFew"
    else:
        verdict, case = ("good", "goodFit") if p >= RARE else ("caution", "badFit" if grouped else "extraScatter")
    checks.append(check("fit", verdict, case, p=p))
if not line:
    checks.append(together(out))
past = [bool(row.get("beyond", row.get("extrapolated", False))) for row in out.get("predictions", [])]
if past:
    checks.append(check("beyond", "caution" if any(past) else "good", "beyond" if any(past) else "within",
                        outside=sum(past), points=len(past)))
"#;

pub const DOE: &str = r#"

def anova_row(kind):
    return next((row for row in out["anova"] if row["kind"] == kind), None)


def power_of_effect(spare):
    """The power of the t test of an effect of the size that matters, at the error's own spread."""
    if difference is None:
        return check("amount", "none", "noDifference", difference=None)
    sigma = number(out["s"])
    if sigma is None or not sigma > 0:
        return check("amount", "none", "noPower", difference=difference)
    corners = out["cornerPoints"]
    given = None
    if corners - 1 - spare >= 1:
        # One replicate of every corner run, its terms counted so that the error keeps its degrees of freedom.
        given = number(at(attempt(power, corners=corners, terms=corners - 1 - spare, sigma=sigma, effects=[difference]), "rows", 0, "power"))
    if given is None:
        verdict, case = "none", "noPower"
    elif given >= POWER:
        verdict, case = "good", "effectPower"
    else:
        verdict, case = ("caution", "effectWeak") if given >= EVEN_ODDS else ("stop", "effectBlind")
    return check("amount", verdict, case, runs=corners, difference=difference, power=given)


out = analysis()
n = out["n"]
spare, pure = number(at(anova_row("error"), "df")) or 0, repeats
if spare < 1:
    verdict, case = "caution", "noError"
elif pure < 1:
    verdict, case = "caution", "noRepeats"
else:
    verdict, case = ("caution", "thinError") if spare < 3 else ("good", "repeats")
checks = [check("repeats", verdict, case, runs=n, spare=spare, repeats=pure)]
if factorial:
    checks.append(power_of_effect(spare))
    uneven = next(((i, low, high) for i, (low, high) in enumerate(zip(lows, highs)) if low != high), None)
    checks.append(check("balance", "good", "balancedRuns") if uneven is None else
                  check("balance", "caution", "unbalancedRuns", factor=uneven[0], low=uneven[1], high=uneven[2]))
    botched = out["botched"]
    checks.append(check("settings", "caution" if botched else "good", "missed" if botched else "asPlanned", outside=botched, points=n))
shared = sum(1 for chain in out.get("aliases", []) if len(terms[chain["term"]]) == 1
             and any(len(alias["factors"]) == 2 for alias in chain["aliases"]))
left = len(out["aliased"])
if shared:
    verdict, case = "caution", "sharedMain"
else:
    verdict, case = ("caution", "leftOut") if left else ("good", "apart")
checks.append(check("aliasing", verdict, case, shared=shared, leftOut=left))
far = furthest(numbers(out["standardized"]), spare)
if far is None:
    checks.append(check("unusual", "none", "tooFew"))
elif far[1] < RARE:
    checks.append(check("unusual", "caution", "farRow", row=far[0], p=far[1]))
else:
    checks.append(check("unusual", "good", "noFarRow", p=far[1], distance=None))
p = number(at(anova_row("curvature" if factorial else "lackOfFit"), "p"))
if p is None:
    verdict, case = "none", "noMiddle"
elif p < RARE:
    verdict, case = "caution", "middleBend" if factorial else "lackOfFit"
else:
    verdict, case = "good", "middleStraight" if factorial else "modelFits"
checks.append(check("curvature", verdict, case, p=p))
"#;

pub const GRAPHS: &str = r#"
sizes = [len(values) for values in samples]
least, most = min(sizes), max(sizes)
# How many values each picture needs before its shape means something, and the fewest worth drawing.
enough, few = {"graph.histogram": (30, 10), "graph.boxplot": (10, 5), "graph.individual-value": (2, 1),
               "graph.time-series": (10, 3)}.get(command, (20, 5))
if least >= enough:
    verdict, case = "good", "enoughToDraw"
else:
    verdict, case = ("caution", "fewToDraw") if least >= few else ("stop", "tooFewToDraw")
checks = [check("amount", verdict, case, n=least, enough=enough), gaps(missing, rows)]
if command not in ("graph.histogram", "graph.boxplot"):
    if most > 5000:
        verdict, case = "caution", "crowded"
    else:
        verdict, case = ("caution", "stacked") if repeated > 0.5 * most else ("good", "clear")
    checks.append(check("crowding", verdict, case, n=most, repeated=repeated))
"#;

/// The end of every card's code.
pub const RESULT: &str = r#"
result = {"command": command, "checks": checks}
for entry in checks:
    shown = ", ".join(f"{key} {value:.6g}" if isinstance(value, float) else f"{key} {value}" for key, value in entry.items()
                      if key not in ("id", "verdict", "case"))
    print(f"{entry['id']}: {entry['verdict']} ({entry['case']}) {shown}")
"#;
