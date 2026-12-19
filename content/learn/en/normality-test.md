---
title: Normality test: Anderson-Darling, Ryan-Joiner and KS explained
description: How to test whether data are normal with the Anderson-Darling, Ryan-Joiner and Kolmogorov-Smirnov tests, how to read a probability plot, and a worked example.
slug: normality-test
category: basic-statistics
tools: stat.basic.normality
related: probability-plot, graphical-summary, normal-distribution-explained, box-cox-transformation, capability-analysis-nonnormal, p-value-explained
updated: 2026-12-03
---

A **normality test** checks whether a column of data could plausibly come from a normal distribution. It pairs a **normal probability plot**, where normal data fall on a straight line, with a test statistic and a p-value. The null hypothesis is that the data are normal, so a small p-value (usually below 0.05) is evidence that they are not.

## In plain words

Many methods assume your values follow a bell-shaped pattern, where most values sit near the middle and fewer trail off evenly on both sides. This check asks whether your data could plausibly come from such a pattern. It plots the values so that bell-shaped data fall on a straight line, and gives a p-value: the chance of a departure at least this large if the data really were bell-shaped. A small chance, usually below 5 in 100, says they probably are not.

## When to use it

- Before a capability study with normal-based Cp and Cpk, which are very sensitive to the tails.
- Before tests and intervals that assume normality and are sensitive to it, such as the [1-variance test](learn:one-variance-test), the F test for [2 variances](learn:two-variances-test), or [tolerance intervals](learn:tolerance-intervals).
- To decide whether to transform the data (for example with a [Box-Cox transformation](learn:box-cox-transformation)) or switch to a nonparametric method.
- To check the residuals of an ANOVA or regression model.

## How it works

The hypotheses are:

- H₀: the data come from a normal distribution.
- H₁: the data do not come from a normal distribution.

The mean and standard deviation are estimated from the data. Each test then measures, in its own way, how far the data are from the normal curve with those estimates.

**Probability plot.** Sort the data, x₍₁₎ ≤ … ≤ x₍ₙ₎. Give each value a plotting position, such as the median rank (i − 0.3)/(n + 0.4), and convert it to a normal score, the z value with that cumulative probability. Plot the data against the normal scores. If the data are normal, the points follow a straight line whose slope is the standard deviation. A curve that bends up at the right end means a long right tail; an S shape means tails that are too short or too long.

**Anderson–Darling (A²).** Compares the cumulative distribution of the data with the fitted normal one, with extra weight in the tails. With zᵢ = (x₍ᵢ₎ − x̄)/s and Φ the standard normal CDF:

```formula
A² = −n − (1/n) Σ (2i − 1) [ ln Φ(zᵢ) + ln(1 − Φ(zₙ₊₁₋ᵢ)) ]
```

The p-value uses the small-sample adjustment A*² = A²(1 + 0.75/n + 2.25/n²) and the approximation of D'Agostino and Stephens (1986). A larger A² means a worse fit.

**Ryan–Joiner (RJ).** The correlation between the sorted data and their normal scores bᵢ = Φ⁻¹((i − 0.375)/(n + 0.25)). Normal data give a correlation near 1. RJ is close to the Shapiro–Wilk test. Small values mean a poor fit; the critical value for n = 20 at α = 0.05 is 0.950.

**Kolmogorov–Smirnov (KS).** The largest vertical gap D between the empirical cumulative distribution and the fitted normal CDF. Because the mean and standard deviation are estimated, the p-value must come from Lilliefors' distribution, not the classic KS tables. KS is the least powerful of the three for typical engineering data.

## Example

A chemical plant makes a pigment, and each batch is tested for trace iron, in ppm. The quality engineer wants to compute capability against an upper limit of 50 ppm, but first checks normality on the last 20 batches:

| Iron (ppm) | | | | |
| --- | --- | --- | --- | --- |
| 8.1 | 10.8 | 32.6 | 17.8 | 4.5 |
| 12.0 | 8.3 | 13.1 | 4.6 | 13.9 |
| 13.8 | 30.9 | 14.5 | 16.3 | 4.9 |
| 46.4 | 3.8 | 23.2 | 9.8 | 7.1 |

The mean is 14.82 ppm, the median 12.55 ppm and the standard deviation 10.97 ppm. The mean sits well above the median, a first sign of a long right tail.

| Test | Statistic | p-value |
| --- | --- | --- |
| Anderson–Darling | A² = 1.124 (A*² = 1.172) | 0.0047, shown as <0.005 |
| Ryan–Joiner | RJ = 0.912 | below 0.01 |
| Kolmogorov–Smirnov | D = 0.212 | about 0.02 (Lilliefors) |

The Ryan–Joiner and Lilliefors p-values here come from 200,000 simulated normal samples of size 20 (RJ 5% critical value 0.950; KS 5% critical value 0.192).

The probability plot shows the problem. The points sit on a curve, and the three highest batches lie far to the right of where a straight line through the middle would put them:

```chart
{"type": "scatter", "title": "Normal probability plot of iron content", "x": [3.8, 4.5, 4.6, 4.9, 7.1, 8.1, 8.3, 9.8, 10.8, 12.0, 13.1, 13.8, 13.9, 14.5, 16.3, 17.8, 23.2, 30.9, 32.6, 46.4], "y": [-1.821, -1.383, -1.115, -0.91, -0.738, -0.585, -0.444, -0.312, -0.185, -0.061, 0.061, 0.185, 0.312, 0.444, 0.585, 0.738, 0.91, 1.115, 1.383, 1.821], "fit": true, "xLabel": "Iron (ppm)", "yLabel": "Normal score"}
```

Trace impurities are often lognormal: their logarithms are normal. Taking the natural log of each value and testing again gives A² = 0.209 with p = 0.84, RJ = 0.989 and D = 0.098. The log data fit a normal distribution well, so the engineer can run the capability study on the log scale or use a lognormal fit.

## How to read the results

### In plain words

The iron results are not bell-shaped (most values near the middle, fewer far out): the chance of data this lopsided from a bell-shaped pattern is below 5 in 1,000. The plot shows how: the points bend into a curve, and the three highest batches sit far to the right of a straight line through the middle, a long tail toward high values. Impurities often behave like this, and taking the logarithm of each value gives a nearly perfect straight line. So for judging the iron against its 50 ppm limit, work on the log scale or use a lopsided model, rather than the bell curve, which would underestimate high batches.

### The details

- **p below 0.05**: the data are unlikely to be normal. Look at the probability plot to see how they depart: one tail, both tails, a gap between two groups, or a few outliers.
- **p above 0.05**: the test found no evidence against normality. That is not proof of normality, especially with fewer than about 20 values.
- **Trust the plot as much as the number.** With hundreds of values, the tests flag departures too small to matter. With 10 values, they miss large ones. The plot shows whether the departure is in the part of the distribution you care about, such as the tail near a specification limit.
- **When the tests disagree**, give more weight to Anderson–Darling or Ryan–Joiner. KS reacts mostly to the middle of the distribution and often misses tail problems.

## Common mistakes

- **Testing mixed data.** Two machines or two shifts in one column can produce a bimodal shape that fails the test, while each group alone is normal. Separate the groups first.
- **Testing rounded data.** Values recorded in coarse steps pile up on a few numbers and can fail the test even when the process is normal. A [chunky-data check](learn:chunky-data-check) spots this.
- **Removing "outliers" until the test passes.** Investigate unusual values; do not delete them to get a high p-value.
- **Assuming every test needs normal data.** The t-tests and ANOVA on means tolerate moderate non-normality with reasonable sample sizes. Tests and intervals for variances, tolerance intervals and capability indices do not.

## Frequently asked questions

### Which normality test is best?

For most engineering data, Anderson–Darling or Ryan–Joiner (similar to Shapiro–Wilk). Both are more powerful than Kolmogorov–Smirnov. Anderson–Darling is especially good at detecting tail problems, which matter most for capability and tolerance work.

### What does a straight line on a probability plot mean?

That the data spread the way a normal distribution would. The line's center is the mean and its slope reflects the standard deviation. Points that curve away at one end show a skewed tail; a few points far off the line at the ends may be outliers.

### My data fail the normality test. What now?

First look for a reason: mixed groups, rounding, outliers or a natural lower bound such as zero. If the process is naturally skewed, use a transformation (log or Box-Cox), fit a better distribution with [individual distribution identification](learn:individual-distribution-identification), or use a nonparametric method.

### How many values do I need for a normality test?

At least 20 for a meaningful answer; 50 or more to detect moderate skewness reliably. Below 20, rely mostly on knowledge of the process and the plot.
