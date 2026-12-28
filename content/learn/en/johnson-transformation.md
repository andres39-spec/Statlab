---
title: Johnson transformation: SB, SL and SU explained with an example
description: How the Johnson transformation picks a bounded, lognormal or unbounded family to make data normal, with a worked purity example and a capability estimate.
slug: johnson-transformation
category: capability
tools: stat.quality.johnson
related: box-cox-transformation, capability-analysis-nonnormal, individual-distribution-identification, normality-test, capability-automated
updated: 2026-12-27
---

The **Johnson transformation** converts nonnormal data into approximately normal data by choosing one of three families of curves proposed by N. L. Johnson in 1949: SB for data bounded on both sides, SL for lognormal-type data bounded on one side, and SU for unbounded data with long tails. It handles shapes the Box-Cox transformation cannot, including left skew, values below zero and data squeezed against an upper limit. Once the data are normal, you can run a normal capability analysis on the transformed values and limits.

## In plain words

Many methods for judging a process assume the values follow the familiar bell curve (most values near the middle, fewer far out). When they do not, for example when they bunch up against a limit and trail off to one side, the Johnson transformation reshapes them with a carefully chosen curve until they do, like stretching a crumpled map flat. The limit is reshaped the same way, so the share of values beyond it can be worked out on the flattened scale and holds for the original data too.

## When to use it

- The data are not normal, and the [Box-Cox transformation](learn:box-cox-transformation) either cannot be used (zeros, negative values) or does not produce normal data.
- The data are skewed to the left, or bounded above, such as purity close to 100%, yield, or a dimension pushed against a hard stop.
- You want normal-based [capability](learn:capability-analysis-normal) indices and PPM without choosing a named distribution yourself.
- You have at least 30 values from a stable process, preferably many more, because the fit relies on percentiles of the data.

## How it works

Each family transforms x into a standard normal variable z, with shape parameters γ and η (η > 0), a location ε and a scale λ (λ > 0):

```formula
SB:  z = γ + η ln((x − ε) / (λ + ε − x))     for ε < x < ε + λ
SL:  z = γ + η ln(x − ε)                     for x > ε
SU:  z = γ + η sinh⁻¹((x − ε) / λ)
```

A common way to choose the family and its parameters is the percentile method of Slifker and Shapiro (1980):

1. Pick a value z > 0 and find the data percentiles that correspond to −3z, −z, z and 3z on the normal scale: x₋₃, x₋₁, x₁ and x₃.
2. Compute the three gaps m = x₃ − x₁, n = x₋₁ − x₋₃ and p = x₁ − x₋₁.
3. The ratio mn/p² decides the family: greater than 1 means SU (tails longer than normal), less than 1 means SB (shorter, bounded tails), and equal to 1 means SL.
4. Solve for the four parameters so that the four percentiles map exactly to −3z, −z, z and 3z.

Because the result depends on z, StatLab tries every z from 0.25 to 1.25 by 0.01, as Chou, Polansky and Mason (1998) suggest, and keeps the curve whose transformed values have the smallest Anderson-Darling statistic, so the largest p-value in a normality test. That p-value must also be above a criterion, 0.10 by default; if no curve reaches it, no transformation is given. A z is passed over when 3z reaches beyond the data (with 30 values, from about 0.71 on) or when its curve does not cover every value.

Transform the specification limits with the same formula. For an SB fit, a limit outside the range ε to ε + λ means the fitted model puts no product beyond that limit, which is a strong claim to check against the data.

## How to do it in StatLab

1. Put the values in one column. They may be negative or 0, and an empty cell is left out.
2. Choose **Stat › Quality Tools › Johnson transformation…** and the column. Leave the p-value a curve must pass at 0.1 unless you have a reason to be stricter.
3. Tick **Write the transformed values into a new column** if you want to go on working with them, for example in a control chart.
4. StatLab gives the function with its numbers, the normality test before and after, a probability plot of each, and the p-value of every z it tried.

When the data already pass the normality test, StatLab says that no transformation is needed. For the capability itself, **Stat › Quality Tools › Capability analysis › [Automated…](learn:capability-automated)** transforms the limits for you and shows Johnson's Ppk beside the other methods'.

## Example

A solvent plant must deliver purity of at least 99.0% (LSL = 99.0, no upper limit). Assay results can slightly exceed 100% because of measurement error. Thirty consecutive lots, in %:

99.66, 99.77, 99.99, 99.91, 99.38, 99.80, 99.66, 99.83, 99.39, 99.85, 99.85, 99.99, 99.86, 99.89, 99.42, 100.02, 99.30, 99.95, 99.73, 99.59, 99.65, 99.65, 99.87, 99.78, 99.98, 99.33, 99.80, 99.59, 99.92, 99.25

```chart
{"type": "histogram", "title": "Solvent purity by lot", "values": [99.66, 99.77, 99.99, 99.91, 99.38, 99.8, 99.66, 99.83, 99.39, 99.85, 99.85, 99.99, 99.86, 99.89, 99.42, 100.02, 99.3, 99.95, 99.73, 99.59, 99.65, 99.65, 99.87, 99.78, 99.98, 99.33, 99.8, 99.59, 99.92, 99.25], "lsl": 99.0, "xLabel": "Purity (%)"}
```

The data are skewed to the left, toward the limit. The mean is 99.722 and the standard deviation 0.2261; the Anderson-Darling test rejects normality (A² = 0.907, p = 0.018). A normal capability analysis would give PPL = (99.722 − 99.0)/(3 × 0.2261) = 1.06 and about 700 PPM below 99.0%.

StatLab's best curve comes at z = 0.36. The value for a point ζ of the normal scale is the one of rank nΦ(ζ) + ½, so x₋₃ = 99.387, x₋₁ = 99.660, x₁ = 99.850 and x₃ = 99.959. Then m = 0.109, n = 0.273, p = 0.190, and mn/p² = 0.824, so the family is SB. The fitted parameters are γ = −1.311, η = 0.913, ε = 98.515 and λ = 1.549, which bound the data between 98.515% and 100.064%; the upper bound sits close to the physical 100%.

The transformed data pass the normality test (A² = 0.222, p = 0.811). The transformed limit is LSL* = −1.311 + 0.913 × ln((99.0 − 98.515)/(100.064 − 99.0)) = −2.029. The transformed values have mean 0.048 and standard deviation 0.873, so:

```formula
PPL = (0.048 − (−2.029)) / (3 × 0.873) = 0.79
```

The expected fraction below 99.0% is about 8,700 PPM (0.87%).

```chart
{"type": "histogram", "title": "Purity after the Johnson SB transformation", "values": [-0.36, 0.014, 1.418, 0.7, -1.097, 0.134, -0.36, 0.265, -1.073, 0.36, 0.36, 1.418, 0.41, 0.576, -1.0, 1.909, -1.286, 1.0, -0.132, -0.563, -0.39, -0.39, 0.463, 0.053, 1.297, -1.216, 0.134, -0.563, 0.768, -1.404], "lsl": -2.029, "xLabel": "Transformed purity"}
```

## How to read the results

### In plain words

The purity values bunch near 100% and trail off toward the 99.0% minimum. Treating them as bell-shaped (most values near the middle, fewer far out) would have predicted about 700 lots in a million below 99.0%. After reshaping, the estimate is about 8,700 in a million, roughly 1 lot in 115, because the low tail is heavier than a bell curve allows. Other reshaping curves fit these 30 lots nearly as well and give anywhere from none to about 14,000 in a million, so do not quote the figure as if it were exact: the honest message is that the low lots matter, and that 30 lots cannot say how many will fall below the minimum. The useful next step is to find what the five lots below 99.4% have in common.

### The details

- **The normal answer was too kind.** On the raw scale, PPL was 1.06 and about 700 PPM. After the transformation, PPL is 0.79 and about 8,700 PPM: the long left tail, where the limit is, is heavier than a normal curve allows.
- **The tail estimate is uncertain.** Every z from 0.35 to 0.70 gives a curve that passes the test, with p-values from 0.547 to 0.811, and the expected PPM runs from about 14,200 at z = 0.57 down to 0 from z = 0.67 on, where the curve's lower bound rises above 99.0%. The data support the shape of the middle, not a figure for the tail: collect more lots before quoting PPM.
- **The fitted bounds make physical sense.** An SB fit with an upper bound near 100% is reassuring. A fitted bound in an impossible place would be a warning sign.
- **Act on the low lots.** Five lots are below 99.4%. Finding what they share (raw material lot, column regeneration, operator) does more than any transformation.

## Common mistakes

- **Forgetting to transform the limits.** The capability indices compare transformed data with transformed limits, never with the original ones.
- **Trusting a limit outside an SB range.** If LSL falls below ε, the SB model predicts 0 PPM, only because the fitted curve stops there. In the example that happens from z = 0.67 on.
- **Using it as a black box with few data.** With 30 values, several transformations fit almost equally well and give quite different tails. Report the range or collect more data.
- **Transforming an unstable process.** A shift in the middle of the data creates skew that no transformation should hide. Check a control chart first.

## Frequently asked questions

### When should I choose Johnson over Box-Cox?

Try Box-Cox first for positive, right-skewed data; it is simpler to explain. Use Johnson when Box-Cox fails to produce normal data, when the data are skewed left or bounded above, or when they include zero or negative values.

### What do SB, SL and SU stand for?

S for system, and B, L and U for bounded, lognormal and unbounded. SB curves have a lower and an upper bound, SL curves have only a lower bound, and SU curves extend without limit in both directions.

### Can I use the transformation in a control chart?

Yes. Apply the same fitted formula to new data and chart the transformed values. Keep the parameters fixed; refitting them on every new batch would move the chart's scale.

### Why does the selected z change the result so much?

The method matches four percentiles exactly. With few data, those percentiles are noisy, and slightly different ones produce noticeably different tails. That is a limit of the data, not of the formula.

### Where does StatLab differ from common quality software?

The curves, the range of z and the choice by the normality test's p-value are the same. The published method leaves open how to read a value between two data points; StatLab takes the rank nΦ(ζ) + ½, as Slifker and Shapiro do, so with few values the z chosen and the parameters may differ a little from another program's. When they do, compare the p-values and the estimates in the tail: a large difference there says the data are too few, not that one program is wrong.
