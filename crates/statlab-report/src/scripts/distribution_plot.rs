//! v1's `distributionPlot.ts`, its build half: Graph › Distribution plot, the density (or
//! probabilities) of up to four distributions on one graph, or one distribution with an area shaded
//! by x values or by probability.

use serde::Deserialize;
use serde_json::json;
use statlab_data::js;

use super::{Built, PythonScript, fill, json_text};

/// A distribution plotted: its id and parameters.
#[derive(Clone, Debug, Deserialize)]
pub struct PlottedDistribution {
    pub id: String,
    pub values: Vec<f64>,
}

/// The shaded area: by "x" or "probability"; "right", "left", "both" or "middle".
#[derive(Clone, Debug, Deserialize)]
pub struct ShadeSettings {
    pub by: String,
    pub area: String,
    pub values: Vec<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DistributionPlotSettings {
    pub distributions: Vec<PlottedDistribution>,
    pub shade: Option<ShadeSettings>,
}

/// Placeholders: `distributions`, `shade`.
pub const CODE: &str = r#"# Distribution plot, as computed by StatLab (https://statlab.cc).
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
"#;

/// `pythonList`.
fn python_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|&value| js::number_to_string(value)).collect::<Vec<_>>().join(", "))
}

/// `distributionPlotScript`: the Python behind a distribution plot, and the Rust engine's input. The
/// meta is the settings.
pub fn distribution_plot_script(settings: &DistributionPlotSettings) -> Built {
    let distributions = settings
        .distributions
        .iter()
        .map(|d| format!("    {{\"name\": {}, \"parameters\": {}}},", json_text(&d.id), python_list(&d.values)))
        .collect::<Vec<_>>()
        .join("\n");
    let shade = settings.shade.as_ref().map_or_else(
        || "None".to_owned(),
        |shade| {
            format!(
                "{{\"by\": {}, \"area\": {}, \"values\": {}}}",
                json_text(&shade.by),
                json_text(&shade.area),
                python_list(&shade.values)
            )
        },
    );
    let shade_json = settings.shade.as_ref().map(|shade| json!({ "by": shade.by, "area": shade.area, "values": shade.values }));
    Built {
        script: PythonScript {
            code: fill(CODE, &[("distributions", &distributions), ("shade", &shade)]),
            packages: vec!["numpy", "scipy"],
        },
        meta: json!({
            "distributions": settings.distributions.iter().map(|d| json!({ "id": d.id, "values": d.values })).collect::<Vec<_>>(),
            "shade": shade_json,
        }),
        input: json!({
            "distributions": settings.distributions.iter().map(|d| json!({ "name": d.id, "parameters": d.values })).collect::<Vec<_>>(),
            "shade": shade_json,
        }),
    }
}
