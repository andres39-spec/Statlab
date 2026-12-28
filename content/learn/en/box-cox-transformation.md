---
title: Box-Cox transformation: how to choose lambda, with an example
description: What the Box-Cox transformation does, how lambda is estimated, why the spec limits must be transformed too, and a capability example for leakage current.
slug: box-cox-transformation
category: capability
tools: stat.quality.box-cox
related: johnson-transformation, capability-analysis-nonnormal, individual-distribution-identification, normality-test, capability-analysis-normal
updated: 2026-12-02
---

The **Box-Cox transformation** raises positive data to a power λ (lambda) chosen so that the transformed values follow a normal distribution as closely as possible. It turns many right-skewed data sets into nearly normal ones, so that normal-based tools such as capability analysis and control charts can be used on the transformed scale. λ = 0.5 is a square root, λ = 0 a natural logarithm, λ = −1 a reciprocal and λ = 1 leaves the shape unchanged.

## In plain words

Many tools assume measurements gather in a bell shape: most values near the middle and fewer the further out you go. Some measurements, such as leakage current or repair time, have a long tail of large values instead. The Box-Cox transformation looks for a simple change of scale, such as taking square roots, that makes the values bell-shaped (most values near the middle, fewer far out), so the usual tools can work on the new scale. You then turn the answers back into the original units.

## When to use it

- The data are positive and skewed, and a [normality test](learn:normality-test) rejects the normal distribution: leakage current, impurity levels, cycle times, roughness, particle counts per volume.
- You want to run a normal [capability analysis](learn:capability-analysis-normal) or a control chart and keep the familiar indices and rules.
- The skewness comes from the nature of the measurement, not from a special cause or a mixture of two processes.
- If the data include zero or negative values, or the shape is not a simple skew, consider the [Johnson transformation](learn:johnson-transformation) instead.

## How it works

The transformation, in the form Box and Cox published in 1964, is:

```formula
y = (x^λ − 1) / λ    for λ ≠ 0
y = ln(x)            for λ = 0
```

Subtracting 1 and dividing by λ only shifts and rescales the values, so many programs report the simpler y = x^λ. For λ > 0, both give the same capability indices.

λ is chosen by maximum likelihood: for each candidate λ, transform the data, and compute

```formula
ℓ(λ) = −(n/2) ln σ̂²(λ) + (λ − 1) Σ ln xᵢ
```

where σ̂²(λ) is the variance (divided by n) of the transformed values. The second term accounts for the stretching of the scale. The λ with the largest ℓ wins. An equivalent recipe minimizes the standard deviation of the transformed values after rescaling them by the geometric mean. An approximate 95% confidence interval for λ contains every value whose ℓ is within 1.92 (half the 95th percentile of chi-square with 1 degree of freedom) of the maximum.

In practice you round λ to a convenient value inside the interval, such as 0.5 or 0, because it is easier to explain and changes little.

**Transform the specification limits too.** Capability on the transformed scale compares the transformed data with the transformed limits: USL* = USL^λ. When λ is negative, x^λ reverses the order of the values, so the upper limit becomes the lower limit on the new scale.

## Example

A capacitor line tests leakage current after a two-minute charge. The specification is at most 5.0 µA. These are 30 capacitors, in µA:

1.92, 1.90, 2.58, 1.13, 1.94, 1.60, 0.99, 1.17, 1.61, 0.95, 1.58, 3.11, 0.16, 1.42, 1.78, 1.47, 0.75, 4.35, 2.28, 0.49, 1.68, 1.02, 0.85, 1.67, 1.15, 2.56, 0.93, 1.15, 0.77, 1.56

On the original scale, the mean is 1.551 µA and the standard deviation 0.834 µA. A normal capability analysis would give PPU = (5.0 − 1.551)/(3 × 0.834) = 1.38. But the Anderson-Darling test rejects normality (A² = 0.799, p = 0.034); the histogram has a long right tail.

The Box-Cox log-likelihood peaks at λ = 0.433, with a 95% interval from 0.03 to 0.88. The chart shows ℓ(λ) − ℓ(0.433); values above the cutoff line at −1.92 are inside the interval.

```chart
{"type": "lines", "title": "Box-Cox log-likelihood relative to its maximum", "x": ["-0.5", "-0.25", "0", "0.25", "0.5", "0.75", "1", "1.25", "1.5"], "series": [{"name": "ℓ(λ) − ℓmax", "y": [-11.52, -5.96, -2.27, -0.38, -0.05, -1.0, -2.99, -5.82, -9.36]}, {"name": "95% cutoff", "y": [-1.92, -1.92, -1.92, -1.92, -1.92, -1.92, -1.92, -1.92, -1.92]}], "xLabel": "λ", "yLabel": "Relative log-likelihood"}
```

λ = 1 (no transformation) and λ = 0 (logarithm) are both outside the interval; λ = 0.5, the square root, is inside. With y = √x:

- The transformed data have mean 1.2029 and standard deviation 0.3275, and pass the normality test (A² = 0.354, p = 0.44).
- The transformed limit is USL* = √5.0 = 2.2361.
- PPU = (2.2361 − 1.2029) / (3 × 0.3275) = 1.05, with about 800 PPM expected above 5.0 µA.

```chart
{"type": "histogram", "title": "Square root of leakage current", "values": [1.386, 1.378, 1.606, 1.063, 1.393, 1.265, 0.995, 1.082, 1.269, 0.975, 1.257, 1.764, 0.4, 1.192, 1.334, 1.212, 0.866, 2.086, 1.51, 0.7, 1.296, 1.01, 0.922, 1.292, 1.072, 1.6, 0.964, 1.072, 0.877, 1.249], "usl": 2.2361, "xLabel": "√(leakage current)"}
```

Using the unrounded λ = 0.433 gives PPU = 1.01 and about 1,260 PPM: the same conclusion.

## How to read the results

### In plain words

On the raw numbers the capacitors looked safe, with only about 18 in a million expected above the limit of 5.0 microamperes. But the raw values have a long right tail that a bell curve (most values near the middle, fewer far out) ignores. Taking square roots makes the values bell-shaped, and on that scale about 800 in a million capacitors would leak more than the limit. So the honest answer is the worse one, and the report should say which change of scale was used.

### The details

- **The normal answer was too optimistic.** On the raw data the process looked capable (1.38, about 18 PPM). After the transformation it is not (1.05, about 800 PPM), because the right tail is longer than a normal curve allows.
- **The interval for λ matters more than λ itself.** Any value from about 0.03 to 0.88 is consistent with the data. Pick a round value inside it and say so in the report.
- **Check the result, not only the λ.** The transformed data should pass a normality test and look straight on a probability plot. If they do not, Box-Cox is not the right tool.
- **Report in the original units.** Customers think in µA. State the specification, the transformation used and the expected PPM above 5.0 µA.

## Common mistakes

- **Transforming the data but not the limits.** Comparing √x with 5.0 instead of √5.0 gives meaningless indices.
- **Forgetting the order flips for negative λ.** With λ = −1, a large x becomes a small 1/x, and the USL becomes a lower limit.
- **Using it on data with zeros.** x^λ and ln x are undefined or infinite at zero. Adding a constant to make the data positive changes the shape and the result; a Johnson transformation or a distribution fit is usually a cleaner option.
- **Transforming away a real problem.** A mixture of two machines can look skewed. Box-Cox will happily produce a λ, but the right action is to separate the streams.

## Frequently asked questions

### What do the common lambda values mean?

λ = 2 squares the data, 1 leaves them as they are, 0.5 takes the square root, 0 the natural logarithm, −0.5 the reciprocal square root and −1 the reciprocal. Values between 0 and 1 suit right-skewed data, the most common case.

### Does the transformation change Cpk?

It changes the estimate, because the indices are computed on a scale where the normal model fits. For λ > 0, the version x^λ and the version (x^λ − 1)/λ give the same indices.

### Can I use a control chart on transformed data?

Yes. Chart the transformed values with the usual limits, then convert the limits back with x = y^(1/λ) if you want to show them in original units. The limits will be asymmetric around the center line, which reflects the skewness.

### Why not just fit a lognormal distribution?

You can; λ = 0 is the same as a lognormal model. Box-Cox searches a whole family of powers and lets the data choose. Here it rejected the logarithm in favor of a milder transformation.
