// Graph › Distribution plot: the density (or probabilities) of up to four distributions on one
// graph, or one distribution with an area shaded by x values or by probability. Python computes the
// curves and areas with SciPy, and the Rust engine the same way (crates/statlab-engine/src/distribution_plot.rs);
// ./distributionPlotView.ts draws them.
import { DISTRIBUTIONS, validParameters } from '../data/distributionCatalog'
import type { PythonScript } from '../engine/protocol'
import { isRecord } from './controlChartResult'
import { isDistributionPlotResult, type DistributionPlotResult, type DistributionPlotSettings } from './distributionResult'

export type DistributionPlotMeta = DistributionPlotSettings

/** Whether settings describe a plot: 1 to 4 valid distributions, and a sensible area if shaded. */
export function validPlot(settings: DistributionPlotSettings): boolean {
  const { distributions, shade } = settings
  if (distributions.length < 1 || distributions.length > 4) return false
  if (!distributions.every(({ id, values }) => validParameters(DISTRIBUTIONS[id], values))) return false
  if (!shade) return true
  if (distributions.length !== 1) return false
  const two = shade.by === 'x' && (shade.area === 'both' || shade.area === 'middle')
  if (shade.values.length !== (two ? 2 : 1) || !shade.values.every(Number.isFinite)) return false
  if (two) return shade.values[0] < shade.values[1]
  return shade.by === 'x' || (shade.values[0] > 0 && shade.values[0] < 1)
}

const CODE = (distributions: string, shade: string) => `# Distribution plot, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy; with matplotlib installed, it also draws the plot.
import math

import numpy as np
from scipy import stats

# The distributions plotted, with their parameters as StatLab names them.
distributions = [
${distributions}
]
# The shaded area: by "x" or by "probability"; "right", "left", "both" (tails) or "middle".
shade = ${shade}


def frozen(name, p):
    """The SciPy distribution for StatLab's parameters."""
    if name == "normal":  # mean, standard deviation
        return stats.norm(p[0], p[1])
    if name == "lognormal":  # location and scale of ln(x − threshold), threshold
        return stats.lognorm(p[1], loc=p[2], scale=math.exp(p[0]))
    if name == "exponential":  # scale (the mean above the threshold), threshold
        return stats.expon(loc=p[1], scale=p[0])
    if name == "weibull":  # shape, scale, threshold
        return stats.weibull_min(p[0], loc=p[2], scale=p[1])
    if name == "gamma":  # shape, scale, threshold
        return stats.gamma(p[0], loc=p[2], scale=p[1])
    if name == "beta":  # first and second shape
        return stats.beta(p[0], p[1])
    if name == "uniform":  # lower and upper end
        return stats.uniform(p[0], p[1] - p[0])
    if name == "t":  # degrees of freedom
        return stats.t(p[0])
    if name == "chisquare":  # degrees of freedom
        return stats.chi2(p[0])
    if name == "f":  # numerator and denominator degrees of freedom
        return stats.f(p[0], p[1])
    if name == "binomial":  # number of trials, event probability
        return stats.binom(int(p[0]), p[1])
    if name == "poisson":  # mean
        return stats.poisson(p[0])
    if name == "integer":  # minimum, maximum: every whole number between equally likely
        # As int64: NumPy keeps ends that fit in 32 bits as int32 on Pyodide, and its variance
        # squares high − low, which would wrap past 46,340.
        return stats.randint(np.int64(int(p[0])), np.int64(int(p[1]) + 1))
    raise ValueError(name)


DISCRETE = {"binomial", "poisson", "integer"}
dists = [(d["name"], d["parameters"], frozen(d["name"], d["parameters"])) for d in distributions]


def span(name, f):
    """From the 0.01% to the 99.99% point, or to the end of the support where it is close."""
    lo, hi = f.ppf(0.0001), f.ppf(0.9999)
    low_end, high_end = f.support()
    if math.isfinite(low_end) and (lo - low_end) <= 0.05 * (hi - lo):
        lo = low_end
    if math.isfinite(high_end) and (high_end - hi) <= 0.05 * (hi - lo):
        hi = high_end
    return float(lo), float(hi)


spans = [span(name, f) for name, _, f in dists]
lo, hi = min(s[0] for s in spans), max(s[1] for s in spans)


def area(f, is_discrete):
    """The shaded cuts and probabilities. For counts, a tail includes its cut: P(X ≤ x) on the left,
    P(X ≥ x) on the right; by probability, each tail is the largest that does not exceed its share."""
    by, where, v = shade["by"], shade["area"], shade["values"]
    left = (lambda x: f.cdf(math.floor(x))) if is_discrete else f.cdf
    right = (lambda x: f.sf(math.ceil(x) - 1)) if is_discrete else f.sf
    if by == "probability":
        p = v[0]
        if is_discrete:
            lowest, highest = f.support()
            ks = np.arange(max(lowest, math.floor(f.ppf(1e-12)) - 1), min(highest, math.ceil(f.isf(1e-12)) + 1) + 1)
            cdf, sf = f.cdf(ks), f.sf(ks - 1)

            def left_cut(q):
                inside = ks[cdf <= q * (1 + 1e-12)]
                return float(inside[-1]) if inside.size else float(ks[0]) - 1

            def right_cut(q):
                inside = ks[sf <= q * (1 + 1e-12)]
                return float(inside[0]) if inside.size else float(ks[-1]) + 1
        else:
            left_cut, right_cut = (lambda q: float(f.ppf(q))), (lambda q: float(f.isf(q)))
        tail = {"right": p, "left": p, "both": p / 2, "middle": (1 - p) / 2}[where]
        cuts = {"right": [right_cut(p)], "left": [left_cut(p)], "both": [left_cut(tail), right_cut(tail)],
                "middle": [left_cut(tail) + (1 if is_discrete else 0), right_cut(tail) - (1 if is_discrete else 0)]}[where]
    else:
        cuts = list(v)
    if where == "right":
        pieces = [right(cuts[0])]
    elif where == "left":
        pieces = [left(cuts[0])]
    elif where == "both":
        pieces = [left(cuts[0]), right(cuts[1])]
    else:
        pieces = [max(0.0, float(left(cuts[1]) - (f.cdf(math.ceil(cuts[0]) - 1) if is_discrete else f.cdf(cuts[0]))))]
    pieces = [float(x) for x in pieces]
    return {"cuts": [float(c) for c in cuts], "probability": math.fsum(pieces), "pieces": pieces}


shaded = area(dists[0][2], dists[0][0] in DISCRETE) if shade else None
if shaded:
    # Keep the cuts in view.
    lo, hi = min([lo] + [c for c in shaded["cuts"] if math.isfinite(c)]), max([hi] + [c for c in shaded["cuts"] if math.isfinite(c)])

# Counts at every whole number (thinned to at most about 2000 when the range is wide); densities at
# 401 points, plus the cuts and the ends of any bounded support, so sharp edges are drawn upright.
first, last = math.floor(lo), math.ceil(hi)
counts = np.arange(first, last + 1, max(1, math.ceil((last - first + 1) / 2000)), dtype=float)
points = np.linspace(lo, hi, 401)
extra = [c for c in (shaded["cuts"] if shaded else []) if lo <= c <= hi]
for name, _, f in dists:
    for end in f.support():
        if lo < end < hi:
            extra += [end, np.nextafter(end, -math.inf), np.nextafter(end, math.inf)]
points = np.unique(np.concatenate([points, extra]))


def curve(name, p, f):
    is_discrete = name in DISCRETE
    if is_discrete:
        x = counts
        y = f.pmf(x)
    else:
        x = points
        with np.errstate(divide="ignore", invalid="ignore"):
            y = f.pdf(x)
    mean, var = f.stats(moments="mv")
    finite = lambda v: float(v) if np.isfinite(v) else None
    return {
        "name": name,
        "parameters": p,
        "discrete": is_discrete,
        "x": x,
        "y": [float(v) if np.isfinite(v) else None for v in y],
        "mean": finite(mean),
        "sd": finite(math.sqrt(var)) if np.isfinite(var) else None,
    }


result = {"curves": [curve(name, p, f) for name, p, f in dists], "shade": shaded}

for c in result["curves"]:
    mean = "*" if c["mean"] is None else f"{c['mean']:.6g}"
    sd = "*" if c["sd"] is None else f"{c['sd']:.6g}"
    print(f"{c['name']} {c['parameters']}: mean {mean}, standard deviation {sd}")
if shaded:
    print(f"Shaded area ({shade['area']}): cuts {shaded['cuts']}, probability {shaded['probability']:.6g}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    fig, ax = plt.subplots()
    for c in result["curves"]:
        y = np.array([np.nan if v is None else v for v in c["y"]])
        if c["discrete"]:
            ax.vlines(c["x"], 0, y, label=c["name"])
        else:
            ax.plot(c["x"], y, label=c["name"])
    if shaded and not result["curves"][0]["discrete"]:
        c, cuts = result["curves"][0], shaded["cuts"]
        x, y = np.array(c["x"]), np.array([np.nan if v is None else v for v in c["y"]])
        where = {"right": x >= cuts[0], "left": x <= cuts[0], "both": (x <= cuts[0]) | (x >= cuts[-1]),
                 "middle": (x >= cuts[0]) & (x <= cuts[-1])}[shade["area"]]
        ax.fill_between(x, 0, y, where=where, alpha=0.4)
    ax.set_title("Distribution plot")
    ax.legend()
    plt.show()
`

const pythonList = (values: readonly number[]) => `[${values.map((value) => String(value)).join(', ')}]`

/**
 * The Python behind a distribution plot, and the Rust engine's input: the variables the script starts
 * with (crates/statlab-engine/src/distribution_plot.rs).
 */
export function distributionPlotScript(settings: DistributionPlotSettings): { script: PythonScript; meta: DistributionPlotMeta; input: unknown } {
  const distributions = settings.distributions.map(({ id, values }) => `    {"name": ${JSON.stringify(id)}, "parameters": ${pythonList(values)}},`).join('\n')
  const shade = settings.shade
    ? `{"by": ${JSON.stringify(settings.shade.by)}, "area": ${JSON.stringify(settings.shade.area)}, "values": ${pythonList(settings.shade.values)}}`
    : 'None'
  const input = {
    distributions: settings.distributions.map(({ id, values }) => ({ name: id, parameters: [...values] })),
    shade: settings.shade ? { by: settings.shade.by, area: settings.shade.area, values: [...settings.shade.values] } : null,
  }
  return { script: { code: CODE(distributions, shade), packages: ['numpy', 'scipy'] }, meta: settings, input }
}

/** The engine's result; null if it is not what the script returns. */
export function readDistributionPlot(value: unknown, meta: DistributionPlotMeta): DistributionPlotResult | null {
  if (!isRecord(value) || !Array.isArray(value.curves) || value.curves.length !== meta.distributions.length) return null
  const curves = value.curves.map((curve: unknown, i) => {
    if (!isRecord(curve)) return null
    return { ...meta.distributions[i], discrete: curve.discrete, x: curve.x, y: curve.y, mean: curve.mean, sd: curve.sd }
  })
  const shade = meta.shade && isRecord(value.shade) ? { ...meta.shade, cuts: value.shade.cuts, probability: value.shade.probability, pieces: value.shade.pieces } : null
  if (meta.shade && !shade) return null
  const result = { kind: 'distribution-plot', curves, shade }
  return isDistributionPlotResult(result) ? result : null
}
