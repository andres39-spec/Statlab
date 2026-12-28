---
title: Normal probability plot: how to make and read one
description: How a probability plot compares data with a distribution using plotting positions and a fitted line, with 12 tensile tests and the patterns to look for.
slug: probability-plot
category: graphs
tools: graph.probability
related: normality-test, histogram, normal-distribution-explained, individual-distribution-identification, capability-analysis-normal, reliability-distribution-analysis
updated: 2026-12-02
---

A **probability plot** checks whether data follow a particular distribution, most often the normal. It plots each sorted value against the percentile it would have if the data came from that distribution, on axes scaled so that data from the distribution fall along a straight line. Points close to the line support the distribution; systematic bends show how the data depart from it. Unlike a histogram, it works well with as few as 10 or 15 values and shows the tails clearly, which is where capability and reliability estimates are made.

## In plain words

Many calculations assume that data follow a particular shape, most often the bell-shaped curve where most values sit near the middle. A probability plot checks this by lining up your sorted values against where that shape says they should fall, on a scale that turns the shape into a straight line. If the points hug the line, the shape fits; a bend shows how the data differ. It works with as few as 10 or 15 values and shows the ends, where the risk usually is, clearly.

## When to use it

- Before a [capability analysis](learn:capability-analysis-normal), a t-test or a control chart for individuals, to check the normality assumption.
- With small samples, where a [histogram](learn:histogram) is too coarse to judge shape.
- To compare candidate distributions (normal, lognormal, Weibull) for the same data, as in [individual distribution identification](learn:individual-distribution-identification) or [reliability analysis](learn:reliability-distribution-analysis).
- To read percentiles from the fitted line, such as the strength exceeded by 99% of parts.

## How it works

1. Sort the n values from smallest to largest: x₍₁₎ ≤ x₍₂₎ ≤ … ≤ x₍ₙ₎.
2. Give each sorted value a plotting position, an estimate of the share of the population below it. This article uses median ranks (Benard's approximation), common in quality and reliability work:

```formula
pᵢ = (i − 0.3) / (n + 0.4)
```

Other conventions exist, such as (i − 0.5) / n or i / (n + 1); they differ slightly at the ends and hardly at all in the middle.

3. Convert each position to the matching value of the standard distribution. For the normal, that is the normal score zᵢ = Φ⁻¹(pᵢ), which is what NORMINV(pᵢ) returns.
4. Plot xᵢ against zᵢ. The vertical axis is usually labeled in percent (1, 5, 10, 50, 90, 95, 99) but spaced like z, which is why the percent marks bunch together in the middle.
5. Draw a reference line. A common choice is the fitted distribution itself: for the normal, the line through the mean at 50% with a slope set by the standard deviation, so it passes through x̄ − s at 15.9% and x̄ + s at 84.1%. A least-squares line through the points is another choice.

A formal test, such as Anderson-Darling, adds a p-value; see the [normality test](learn:normality-test).

## Example

A steel service center tests 12 coupons from one heat for tensile strength. The order requires at least 395 MPa. The results, in MPa: 406, 414, 400, 417, 420, 409, 415, 414, 409, 406, 398, 422. Their mean is 410.8 MPa and their standard deviation 7.51 MPa.

| Rank i | Strength (MPa) | Position pᵢ | Normal score zᵢ |
| --- | --- | --- | --- |
| 1 | 398 | 5.6% | −1.585 |
| 2 | 400 | 13.7% | −1.093 |
| 3 | 406 | 21.8% | −0.780 |
| 4 | 406 | 29.8% | −0.529 |
| 5 | 409 | 37.9% | −0.308 |
| 6 | 409 | 46.0% | −0.101 |
| 7 | 414 | 54.0% | 0.101 |
| 8 | 414 | 62.1% | 0.308 |
| 9 | 415 | 70.2% | 0.529 |
| 10 | 417 | 78.2% | 0.780 |
| 11 | 420 | 86.3% | 1.093 |
| 12 | 422 | 94.4% | 1.585 |

For the first value, p₁ = (1 − 0.3) / 12.4 = 0.056, and Φ⁻¹(0.056) = −1.585. Tied values, such as the two coupons at 406 MPa, simply take consecutive ranks.

```chart
{"type": "scatter", "title": "Normal probability plot of tensile strength", "x": [398, 400, 406, 406, 409, 409, 414, 414, 415, 417, 420, 422], "y": [-1.585, -1.093, -0.78, -0.529, -0.308, -0.101, 0.101, 0.308, 0.529, 0.78, 1.093, 1.585], "fit": true, "xLabel": "Tensile strength (MPa)", "yLabel": "Normal score (z)"}
```

The chart uses normal scores on the vertical axis; z = 0 corresponds to 50%, z = ±1.585 to 5.6% and 94.4%. The points follow the line closely, with no bend at either end; the correlation between the values and their normal scores is 0.986. Twelve points cannot prove normality, but nothing here argues against it.

Reading the fitted normal (mean 410.8, standard deviation 7.51), the line crosses 395 MPa at z = (395 − 410.8) / 7.51 = −2.11, which corresponds to about 1.7% of the population below the minimum. The estimated 1st percentile is 393.4 MPa. So although every coupon passed, the heat is likely to contain a small share of material below 395 MPa, worth raising with the mill.

## How to read the results

### In plain words

The 12 coupons follow the straight line closely, with no bend at either end, so a bell-shaped curve (most values near the middle, fewer far out) fits them; twelve points cannot prove it, but nothing argues against it. Read from that line, about 1.7% of the steel in this heat would fall below the 395 MPa minimum, even though every coupon passed. That share is a forecast from the curve, not something seen, but it is worth raising with the mill. If the points had bent away at one end, or formed two lines, the curve would not fit and its forecast of the weak end could not be trusted.

### The details

- **Straight line:** the distribution fits. Small wiggles around the line are normal for small samples.
- **Curved like a bow:** the data are skewed. Points bending away at the upper end mean a long right tail; consider a lognormal or Weibull plot.
- **S shape:** the tails are lighter or heavier than normal. Light tails often mean a truncated distribution, for example after out-of-spec parts were sorted out.
- **Two straight segments with a jump:** a mixture of two populations, such as two machines.
- **Points in horizontal steps:** values recorded with coarse resolution; the steps are the rounding.
- **One point far off the line at an end:** a possible outlier. Check its record before deciding.

## Common mistakes

- **Expecting a perfect line.** Random samples wobble, especially at the ends. Judge systematic patterns, not single points, and use the [normality test](learn:normality-test) for a p-value.
- **Over-reading large samples.** With hundreds of values, tiny departures from normality show up clearly and a test may reject even when the departure does not matter for the decision.
- **Ignoring the tails.** The ends of the plot drive estimates of defect rates and capability. A bend there matters more than the fit in the middle.
- **Comparing plots with different plotting positions.** Know which convention a tool uses before comparing its percentiles with another's.
- **Plotting data from an unstable process.** A drifting process can look non-normal. Check stability with a control chart first.

## Frequently asked questions

### How do I know if my data are normal from a probability plot?

If the points lie close to a straight line with no systematic curve, S shape or break, the normal distribution is a reasonable model. A normality test gives a p-value for the same question.

### What are plotting positions?

Estimates of the share of the population below each sorted value. Median ranks, (i − 0.3) / (n + 0.4), are common in quality work; other formulas give very similar results.

### Why is the percent axis spaced unevenly?

Because it is scaled by the inverse of the normal cumulative distribution. Equal steps in z correspond to unequal steps in percent, which is what makes normal data plot as a straight line.

### Can I make a probability plot for other distributions?

Yes. Replace the normal scores with the inverse of the other distribution's cumulative function, often after a log transform of the data, as for lognormal and Weibull plots.
