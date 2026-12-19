---
title: Individual distribution identification: which distribution fits?
description: How to compare normal, lognormal, Weibull, gamma and other fits with Anderson-Darling statistics and probability plots, with a surface roughness example.
slug: individual-distribution-identification
category: capability
tools: stat.quality.distribution-id
related: capability-analysis-nonnormal, probability-plot, normality-test, box-cox-transformation, johnson-transformation, capability-automated
updated: 2026-12-02
---

**Individual distribution identification** fits several probability distributions to one column of data and shows how well each one fits, so you can choose a model for a capability study or a reliability calculation. For each candidate it gives the estimated parameters, an Anderson-Darling goodness-of-fit statistic with a p-value, and a probability plot. The best choice is a distribution that fits well and also makes physical sense.

## In plain words

Not every measurement follows the familiar bell curve (most values near the middle, fewer far out). Roughness, for example, can never go below zero and has a long tail toward high values. This tool tries several standard shapes on one column of data and shows how well each fits, so you can pick a sensible model before estimating how many parts will fall outside a limit. The best choice fits well and also makes physical sense.

## When to use it

- A [normality test](learn:normality-test) rejected the normal distribution and you need another model before running a [nonnormal capability analysis](learn:capability-analysis-nonnormal).
- The data have a natural boundary (zero, 100%) and you expect skewness: roughness, runout, impurities, cycle times, strengths.
- You want to know whether a transformation ([Box-Cox](learn:box-cox-transformation) or [Johnson](learn:johnson-transformation)) would be needed at all.
- You have at least 30 values from a stable process, preferably 50 to 100. With fewer, several distributions will fit equally well.

## How it works

1. **Fit each candidate** by maximum likelihood. Common candidates are the normal, lognormal, exponential, Weibull, gamma, smallest and largest extreme value, logistic and loglogistic, plus three-parameter versions with a threshold (a shifted lower bound).
2. **Compute the Anderson-Darling statistic** for each fit. With the data sorted and F the fitted cumulative distribution:

```formula
A² = −n − (1/n) Σ (2i − 1) [ln F(x₍ᵢ₎) + ln(1 − F(x₍ₙ₊₁₋ᵢ₎))]
```

A² measures the distance between the data and the fitted curve, with extra weight on the tails. Smaller is better.

3. **Turn A² into a p-value.** Because the parameters were estimated from the same data, the reference distribution of A² depends on the candidate distribution and the sample size. Programs use published approximations or simulation; this article uses simulation (parametric bootstrap with 20,000 samples). A small p-value (below 0.05) is evidence that the distribution does not fit.
4. **Look at the probability plots.** Each plot is scaled so that a perfect fit lies on a straight line. Curvature, an S-shape or a few points peeling away in a tail show where the fit fails.

## Example

A honing machine finishes hydraulic cylinder bores. Surface roughness Ra must not exceed 0.40 µm. These are 30 bores, in µm:

0.114, 0.092, 0.144, 0.191, 0.258, 0.168, 0.127, 0.115, 0.219, 0.318, 0.179, 0.095, 0.107, 0.313, 0.174, 0.077, 0.154, 0.098, 0.123, 0.130, 0.119, 0.202, 0.156, 0.125, 0.190, 0.227, 0.080, 0.144, 0.106, 0.149

| Distribution | Parameters (maximum likelihood) | A² | P |
| --- | --- | --- | --- |
| Normal | mean 0.1565, standard deviation 0.0613 | 0.891 | 0.022 |
| Lognormal | location −1.924, scale 0.365 | 0.193 | 0.91 |
| Exponential | scale 0.1565 | 5.709 | < 0.001 |
| Weibull | shape 2.68, scale 0.1763 | 0.728 | 0.055 |
| Gamma | shape 7.42, scale 0.0211 | 0.350 | 0.49 |

The probability plots show the difference between the first two rows. On the normal plot, the points bend upward at the right end; on the lognormal plot (logarithms of the data against the same normal scores) they follow a straight line.

```chart
{"type": "scatter", "title": "Normal probability plot of roughness", "x": [-1.995, -1.59, -1.348, -1.166, -1.017, -0.887, -0.771, -0.664, -0.565, -0.47, -0.38, -0.293, -0.208, -0.124, -0.041, 0.041, 0.124, 0.208, 0.293, 0.38, 0.47, 0.565, 0.664, 0.771, 0.887, 1.017, 1.166, 1.348, 1.59, 1.995], "y": [0.077, 0.08, 0.092, 0.095, 0.098, 0.106, 0.107, 0.114, 0.115, 0.119, 0.123, 0.125, 0.127, 0.13, 0.144, 0.144, 0.149, 0.154, 0.156, 0.168, 0.174, 0.179, 0.19, 0.191, 0.202, 0.219, 0.227, 0.258, 0.313, 0.318], "fit": true, "xLabel": "Normal score", "yLabel": "Ra (µm)"}
```

```chart
{"type": "scatter", "title": "Lognormal probability plot of roughness", "x": [-1.995, -1.59, -1.348, -1.166, -1.017, -0.887, -0.771, -0.664, -0.565, -0.47, -0.38, -0.293, -0.208, -0.124, -0.041, 0.041, 0.124, 0.208, 0.293, 0.38, 0.47, 0.565, 0.664, 0.771, 0.887, 1.017, 1.166, 1.348, 1.59, 1.995], "y": [-2.564, -2.526, -2.386, -2.354, -2.323, -2.244, -2.235, -2.172, -2.163, -2.129, -2.096, -2.079, -2.064, -2.04, -1.938, -1.938, -1.904, -1.871, -1.858, -1.784, -1.749, -1.72, -1.661, -1.655, -1.599, -1.519, -1.483, -1.355, -1.162, -1.146], "fit": true, "xLabel": "Normal score", "yLabel": "ln(Ra)"}
```

The normal scores are Φ⁻¹((i − 0.3)/(n + 0.4)) for the i-th smallest value, a common choice of plotting position.

## How to read the results

### In plain words

The bell curve (most values near the middle, fewer far out) and the exponential shape clearly do not fit these 30 roughness values, and the Weibull shape is borderline. The lognormal and gamma shapes both fit well, and both suit a measurement that is always positive with a long upper tail; the lognormal is the natural first pick. But the choice matters far out in the tail, where the 0.40 micrometer limit sits: the expected share above it ranges from about 35 to 2,870 parts per million depending on the shape. Thirty values cannot settle that, so measure more bores before quoting a figure, or quote the more cautious one.

### The details

- **Rule out the clear misfits.** The exponential (p < 0.001) and the normal (p = 0.022) do not fit. The Weibull (p = 0.055) is borderline.
- **Choose among the ones that fit.** The lognormal has the smallest A² and the gamma also fits. Both are plausible for roughness, which is positive and right-skewed. The lognormal is the natural first choice here.
- **Check what the choice does to your answer.** The fits agree in the middle of the data but not in the far tail, where the specification limit sits. The expected fraction above 0.40 µm is about 35 PPM for the normal, 125 PPM for the Weibull, 845 PPM for the gamma and 2,870 PPM for the lognormal. Thirty values cannot settle a factor of three between the lognormal and the gamma, so collect more data before you commit to a PPM figure, or report the more cautious one.
- **Do not chase decimals.** A p-value of 0.91 does not mean the lognormal is right, only that these 30 values give no reason to reject it.

## Common mistakes

- **Picking the distribution with the best capability.** Pick by fit and physics, then accept the PPM it gives.
- **Fitting an unstable process.** A shift halfway through the data can make a normal process look skewed. Check a [control chart](learn:i-mr-chart) first.
- **Comparing A² across very different families too literally.** A² is a good guide, but distributions with a threshold parameter have one more parameter to bend toward the data. Prefer the simpler model when the fits are close.
- **Ignoring zero or negative values.** Lognormal, Weibull, gamma and exponential need positive data. A zero in the column usually means a rounding or recording problem worth fixing, not a reason to switch distributions.

## Frequently asked questions

### What p-value means a distribution fits?

A p-value above 0.05 means the test found no evidence against the distribution. It does not prove a good fit. Use the p-values to rule distributions out, and the probability plots and physics to choose among the rest.

### Why are p-values for some distributions not shown in some reports?

For some families, especially those with a threshold parameter, no simple approximation of the A² reference distribution exists. Reports then show A² only, or a bound such as "p > 0.25". Simulation, as used here, works for any family.

### Should I use a transformation instead?

If a transformation makes the data normal, you can use normal-based tools such as control charts on the transformed values. Distribution fitting keeps the original units. Both routes should give similar capability when they fit well; when they disagree, you need more data.

### How many values do I need?

At least 30 to rule out poor fits. To tell similar distributions apart in the tails, where it matters for PPM, 100 or more values are much better.
