---
title: Normal distribution explained: the bell curve for engineers
description: What the normal distribution is, the 68-95-99.7 rule, z-scores and how to turn a mean and standard deviation into parts per million.
slug: normal-distribution-explained
category: basic-statistics
tools:
related: normality-test, probability-plot, process-capability-explained, sigma-level-ppm-dpmo, super-calculator, histogram
updated: 2026-12-02
---

The **normal distribution** is the symmetric, bell-shaped curve that describes how many measurements scatter around their average. It is fixed by two numbers: the mean μ, which sets the center, and the standard deviation σ, which sets the width. About 68% of values fall within one standard deviation of the mean, 95% within two and 99.7% within three. Engineers use it to turn a mean and a standard deviation into a prediction: how many parts will fall outside a limit, where to set a target, how wide control limits should be.

## In plain words

Many measurements, such as fill weights or shaft diameters, pile up in a familiar bell shape: most values sit near the average, fewer sit farther out, and very few sit far away, evenly on both sides. That bell-shaped curve, with most values near the middle, is pinned down by just two numbers, where its center is and how wide it is. Knowing them, you can predict what share of parts will fall beyond a limit, much as knowing a town's usual temperature and swing tells you how often it freezes.

## The shape and its two numbers

Every normal curve has the same shape; only its center and width change. The height of the curve at a value x is:

```formula
f(x) = 1 / (σ√(2π)) · exp(−(x − μ)² / (2σ²))
```

You will rarely use that formula directly. What matters is the area under the curve, because area is probability: the share of the curve below a limit is the share of parts expected below that limit.

To compare any value with any normal distribution, convert it to a **z-score**, the number of standard deviations it sits from the mean:

```formula
z = (x − μ) / σ
```

A z of 2 means two standard deviations above the mean, whatever the units. The areas for z are the same for every normal distribution, which is why one table, or one function, serves them all.

## The 68-95-99.7 rule

| Range | Share inside | Share outside |
| --- | --- | --- |
| μ ± 1σ | 68.27% | 31.73% |
| μ ± 2σ | 95.45% | 4.55% |
| μ ± 3σ | 99.73% | 0.27% (2,700 per million) |

The tails are thin. Only 1,350 values per million lie more than 3σ above the mean, and as many below. That is why control charts put their limits at ±3σ: under a stable, normal process, a point falls outside by chance only about once in 370 points. It is also why the area beyond a specification limit, and so the parts per million, changes so fast as the mean moves toward that limit.

Try it: move the limits, or the mean and standard deviation, and see what share of the curve lies between the limits.

```demo
{"type": "normal-area", "title": "Area under the standard normal curve", "lower": -1.96, "upper": 1.96, "xLabel": "z"}
```

## Why so many measurements look normal

When a result is the sum of many small, independent effects, none of them dominant, the total tends toward a normal distribution whatever the shape of each effect. A machined diameter is the sum of small contributions from tool wear, temperature, spindle runout, material hardness and the gage. This tendency is the central limit theorem.

It also explains why **averages** are closer to normal than individual values. The mean of a subgroup of n parts varies with a standard deviation of σ/√n, and its distribution is nearer to a bell even when the individual values are a little skewed. This is one reason Xbar charts work well.

Sums of independent normal variables are normal too, with variances that add. Stack three parts whose lengths each vary with σ = 0.02 mm and the assembly varies with σ = √(3 × 0.02²) = 0.0346 mm, not 0.06 mm.

Try it: raise the sample size and watch the means of skewed repair times pile up into a bell shape, narrowing as σ/√n.

```demo
{"type": "sample-means", "title": "Means of repair times: the central limit theorem at work", "mean": 10, "unit": "min", "xLabel": "Mean repair time (min)"}
```

## Worked example: jars below the label weight

A filling line puts jam into jars with a lower limit of 498 g. The process is stable, with a mean of μ = 502.0 g and a standard deviation of σ = 1.5 g.

**How many jars fall below 498 g?**

```formula
z = (498 − 502.0) / 1.5 = −2.667
P(X < 498) = Φ(−2.667) = 0.00383
```

Φ is the area of the standard normal curve below z. The answer is 0.383%, or 3,830 jars per million. In the [super calculator](learn:super-calculator), `NORMCDF(498, 502, 1.5)` gives 0.00383038056759.

**How many weigh more than 505 g?** z = (505 − 502) / 1.5 = 2.0, and the area above 2.0 is 0.02275, so 2.3% of jars give away more than 3 g.

**What share falls between 500 and 504 g?** Both limits are 1.333σ from the mean: Φ(1.333) − Φ(−1.333) = 0.8176, or 81.8%.

**Where should the mean be for at most 0.1% below 498 g?** The z that leaves 0.1% in the lower tail is −3.0902, so:

```formula
μ = 498 + 3.0902 × 1.5 = 502.64 g
```

`NORMINV(0.999)` gives the 3.0902. Raising the target by 0.64 g costs material in every jar.

**Or how small must σ be to keep the mean at 502.0 g?** σ = (502.0 − 498) / 3.0902 = 1.294 g. Cutting variation from 1.5 to 1.29 g achieves the same 0.1% without the giveaway. That trade-off, center versus spread, is the heart of [process capability](learn:process-capability-explained).

**What about averages?** The average of 5 jars varies with σ/√5 = 0.671 g. An audit that weighs 5 jars and checks the average would see an average below 500 g only 0.14% of the time, even though 9.1% of individual jars are below 500 g. Averages hide the tails, which is why limits for individual parts must be judged with individual values.

## Checking the model against real data

The calculations above are only as good as the normal model. The plant weighs 50 jars from the same line:

```chart
{"type": "histogram", "title": "Fill weight of 50 jars", "values": [501.9, 502.6, 504.5, 499.4, 504.2, 503.0, 501.9, 500.1, 501.2, 500.5, 500.5, 501.7, 503.2, 499.8, 499.1, 500.6, 500.7, 501.1, 501.7, 503.9, 502.0, 502.1, 502.0, 502.8, 503.7, 503.6, 503.0, 500.2, 503.0, 501.8, 502.5, 504.5, 498.0, 500.8, 502.8, 501.4, 502.0, 501.5, 504.9, 502.3, 501.6, 501.7, 502.9, 504.3, 501.9, 503.9, 502.2, 499.0, 503.8, 498.8], "bins": 8, "lsl": 498, "xLabel": "Fill weight (g)"}
```

The sample mean is 501.93 g and the sample standard deviation is 1.62 g, close to the process values. 32 of the 50 jars (64%) lie within one sample standard deviation of the mean, against 68% for a normal curve, and 49 (98%) within two, against 95%. With only 50 values, differences of that size are normal sampling noise.

Notice what the sample cannot show: none of the 50 jars is below 498 g, but at a rate of 0.383% you would expect only 0.19 such jars in 50. A small sample says almost nothing directly about a tail of a few per thousand; the model fills that gap, so the model must be checked. Use a [histogram](learn:histogram) for the overall shape, a [probability plot](learn:probability-plot), where normal data fall on a straight line, and a [normality test](learn:normality-test) for a formal check.

## When the data are not normal

Many engineering measurements are not normal, and assuming they are can badly misjudge the tails:

- **Characteristics bounded at zero**, such as flatness, runout, roundness, surface roughness or impurity levels, are usually skewed to the right.
- **Times**, such as cycle times, repair times and times to failure, are skewed and often follow a lognormal or Weibull distribution.
- **Counts and pass/fail data** follow the Poisson or binomial distributions; see [P charts](learn:p-chart) and [C charts](learn:c-chart).
- **Mixtures**, such as two cavities or two shifts with different means, can look flat-topped or have two peaks. Separate them before modeling.
- **Truncated data**, after parts outside the limits have been sorted out, have chopped tails.

For skewed data, capability can be judged with a fitted distribution ([nonnormal capability](learn:capability-analysis-nonnormal), [individual distribution identification](learn:individual-distribution-identification)) or after a [Box-Cox](learn:box-cox-transformation) or [Johnson](learn:johnson-transformation) transformation.

## Common misunderstandings

- **"Normal" means usual, not correct.** A non-normal process is not broken; it just needs a different model.
- **The rule of thumb is not a test.** Values that roughly follow 68-95-99.7 in a small sample prove little about the far tails.
- **Specification limits are not 3σ.** The ±3σ range describes the process. Whether it fits inside the specification is a separate question, answered by [Cp and Cpk](learn:cp-cpk-pp-ppk).
- **Parts per million from a short study are estimates.** They depend on the σ used (within or overall) and on the normal shape far out in the tail. See [sigma level, ppm and DPMO](learn:sigma-level-ppm-dpmo).

## Frequently asked questions

### What is the standard normal distribution?

The normal distribution with mean 0 and standard deviation 1. Any normal value turns into a standard normal value through its z-score, so tables and functions only need the standard one.

### Do my data have to be normal for a control chart?

Not strictly. Individuals charts are the most sensitive to strong skewness, while Xbar charts are fairly robust because subgroup averages are closer to normal. Capability indices and parts per million depend on the shape much more, because they describe the tails.

### Why 1.96 for 95% confidence?

Because 2.5% of the standard normal curve lies above z = 1.95996 and 2.5% below −1.95996, leaving 95% in between. `NORMINV(0.975)` in the super calculator gives 1.95996398454. See [confidence intervals](learn:confidence-intervals-explained).

### How do I calculate a normal probability without tables?

Use `NORMCDF(x, mean, sd)` for the share below x and `1 - NORMCDF(x, mean, sd)` for the share above, in the [super calculator](learn:super-calculator) or the [calculator](learn:calculator). `NORMINV(p, mean, sd)` goes the other way, from a share to a value.
