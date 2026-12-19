---
title: Distribution plot: draw a distribution and shade its areas
description: How a distribution plot draws a density curve and shades tail areas, with a fill-weight example and a comparison of the t and normal distributions.
slug: distribution-plot
category: graphs
tools: graph.distribution
related: probability-distributions, normal-distribution-explained, p-value-explained, probability-plot, random-data
updated: 2026-12-02
---

A **distribution plot** draws the curve of a probability distribution, such as the normal, t, chi-square or F, and can shade the area under part of it. The shaded area is a probability: the share of parts below a limit, or the chance that a test statistic lands beyond a critical value. Unlike most graphs, it does not plot your data; it plots a model, which makes it the natural picture for explaining a probability, a critical value or a p-value.

## In plain words

A distribution plot draws the smooth curve that a model gives for a measurement, such as the familiar bell curve (most values near the middle, fewer far out), and can shade part of the area under it. The shaded area is a chance: the share of jars lighter than the label, for instance. Unlike most graphs it does not plot your data; it pictures the model, which makes it the natural way to show where a cut-off lies and how much falls beyond it.

## When to use it

- You want to show what share of a process falls outside a specification, given its mean and standard deviation.
- You explain a critical value or a p-value: the shaded tail of a t, chi-square or F distribution.
- You compare distributions, such as a t with few degrees of freedom against the normal, or a process before and after a shift of the mean.
- You teach or check the shape of a distribution before using it in a calculation.

## How it works

1. Choose the distribution and its parameters: mean and standard deviation for the normal, degrees of freedom for t and chi-square, two degrees of freedom for F, n and p for the binomial, the mean for the Poisson.
2. Draw its probability density function (PDF) over the range where it has most of its probability. For a discrete distribution, such as the binomial or Poisson, draw bars at each whole number instead of a curve.
3. To shade an area, give either:
   - **an x value**, and get the probability beyond it from the cumulative distribution function (CDF): P(X ≤ x) = F(x) for the left tail, 1 − F(x) for the right tail;
   - **a probability**, and get the x value that cuts it off from the inverse CDF: x = F⁻¹(p).
4. Shade one tail, both tails, or the middle, and label the probability and the cut-off.

The height of a density curve is not a probability; only areas are. The total area under the curve is 1. The calculations behind the plot are the same CDF and inverse CDF functions described in [probability distributions](learn:probability-distributions).

## Example

**Fill weights.** A filler puts coffee into jars labeled 500 g. The filling process is stable and close to normal, with mean 500.6 g and standard deviation 0.4 g. What share of jars is under the label weight?

```chart
{"type": "lines", "title": "Normal distribution of fill weight, mean 500.6 g, sd 0.4 g", "x": [499, 499.2, 499.4, 499.6, 499.8, 500, 500.2, 500.4, 500.6, 500.8, 501, 501.2, 501.4, 501.6, 501.8, 502, 502.2], "series": [{"name": "Density", "y": [0, 0.002, 0.011, 0.044, 0.135, 0.324, 0.605, 0.88, 0.997, 0.88, 0.605, 0.324, 0.135, 0.044, 0.011, 0.002, 0]}], "xLabel": "Fill weight (g)", "yLabel": "Density"}
```

A distribution plot shades the left tail below 500 g. Its area is

```formula
P(X < 500) = Φ((500 − 500.6) / 0.4) = Φ(−1.5) = 0.0668
```

so about 6.7% of jars, one in fifteen, are under 500 g. In StatLab's calculator this is `NORMCDF(500, 500.6, 0.4)`.

Going the other way, the plant wants at most 1% of jars under 500 g. The inverse CDF gives the weight below which 1% of jars fall at the current setting: `NORMINV(0.01, 500.6, 0.4)` = 499.67 g. To move that 1% point up to 500 g with the same spread, the mean has to rise to 500 + 2.326 × 0.4 = 500.93 g, where 2.326 is `NORMINV(0.99)`. The plot makes the trade-off visible: shifting the curve right by 0.33 g shrinks the shaded tail from 6.7% to 1%.

**The t distribution against the normal.** A second common use is comparing shapes. The t distribution with 4 degrees of freedom, used for a sample of 5, has the same center as the standard normal but heavier tails:

```chart
{"type": "lines", "title": "Standard normal and t distribution with 4 degrees of freedom", "x": [-4, -3.5, -3, -2.5, -2, -1.5, -1, -0.5, 0, 0.5, 1, 1.5, 2, 2.5, 3, 3.5, 4], "series": [{"name": "Normal", "y": [0.0001, 0.0009, 0.0044, 0.0175, 0.054, 0.1295, 0.242, 0.3521, 0.3989, 0.3521, 0.242, 0.1295, 0.054, 0.0175, 0.0044, 0.0009, 0.0001]}, {"name": "t, 4 df", "y": [0.0067, 0.0113, 0.0197, 0.0357, 0.0663, 0.1229, 0.2147, 0.3223, 0.375, 0.3223, 0.2147, 0.1229, 0.0663, 0.0357, 0.0197, 0.0113, 0.0067]}], "xLabel": "Value", "yLabel": "Density"}
```

Shading both tails beyond ±2 gives 0.0455 under the normal but 0.116 under t with 4 degrees of freedom. The cut-offs for 2.5% in each tail are 1.960 for the normal and 2.776 for t with 4 df (`TINV(0.975, 4)`). That is why confidence intervals from small samples are wider: the t curve puts more probability far from the center.

## How to read the results

### In plain words

With jars averaging 500.6 g and a typical distance of 0.4 g from that average, the shaded tail below 500 g holds 6.7% of jars, about one in fifteen under the label. To leave only 1% of jars under 500 g without narrowing the spread, the average has to rise to about 500.93 g; the plot shows the curve sliding right and the tail shrinking. The second plot shows why small samples give wider ranges: the curve used for a sample of 5 is lower in the middle and fatter in the tails, so 11.6% of its area lies more than 2 units from the center, against 4.6% under the bell curve (most values near the middle, fewer far out).

### The details

- **Shaded area = probability.** Read it from the label, not by eye; tails look thin even when they hold several percent.
- **Cut-off values** are where the shading starts. A one-sided 5% cut-off sits closer to the center than a two-sided 5% cut-off, which puts 2.5% in each tail.
- **Compare curves** by center, spread and tails. A curve that is lower in the middle and higher in the tails, like t against the normal, gives more extreme values.
- **Check the parameters in the title.** A plot is only as good as the mean, standard deviation or degrees of freedom behind it.

## Common mistakes

- **Reading the curve height as a probability.** For a continuous distribution, the probability of any single exact value is zero; only areas count.
- **Assuming the model fits the process.** A normal curve with the right mean and standard deviation still misstates the tails if the data are skewed. Check with a [probability plot](learn:probability-plot) first.
- **Mixing up one- and two-tailed areas.** State which tail, or both, is shaded.
- **Using sample statistics as if they were exact.** The mean and standard deviation from 20 parts are estimates; the shaded tail inherits their uncertainty.

## Frequently asked questions

### What is the difference between a distribution plot and a histogram?

A [histogram](learn:histogram) shows your data. A distribution plot shows a theoretical distribution with parameters you choose. You can compare them by overlaying a fitted curve on a histogram.

### How do I find the area under a normal curve?

Use the cumulative distribution function: `NORMCDF(x, mean, sd)` gives the area to the left of x, and `1 - NORMCDF(x, mean, sd)` the area to the right. See [probability distributions](learn:probability-distributions) for the other distributions.

### What is a critical value on a distribution plot?

The x value that cuts off a chosen tail area, such as 2.5% in each tail for a two-sided test at 5%. It comes from the inverse CDF, for example `TINV(0.975, df)`.

### Can a distribution plot show discrete distributions?

Yes. For the binomial or Poisson it draws bars at whole numbers, and each bar's height is a probability.
