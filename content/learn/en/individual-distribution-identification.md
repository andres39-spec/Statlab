---
title: Individual distribution identification: which distribution fits?
description: How to compare normal, lognormal, Weibull, gamma and other fits with Anderson-Darling statistics and probability plots, with a surface roughness example.
slug: individual-distribution-identification
category: capability
tools: stat.quality.distribution-id
related: capability-analysis-nonnormal, probability-plot, normality-test, box-cox-transformation, johnson-transformation, capability-automated
updated: 2026-12-27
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

1. **Fit each candidate** by maximum likelihood: the parameters that make the data at hand most likely. The candidates are the normal, lognormal, exponential, Weibull, smallest and largest extreme value, gamma, logistic and loglogistic, plus versions of five of them with a threshold (a shifted lower bound).
2. **Compute the Anderson-Darling statistic** for each fit. With the data sorted and F the fitted cumulative distribution:

```formula
A² = −n − (1/n) Σ (2i − 1) [ln F(x₍ᵢ₎) + ln(1 − F(x₍ₙ₊₁₋ᵢ₎))]
```

A² measures the distance between the data and the fitted curve, with extra weight on the tails. Smaller is better.

3. **Turn A² into a p-value.** Because the parameters were estimated from the same data, what counts as a large A² depends on the candidate distribution and, a little, on the number of values. The p-values come from published tables (D'Agostino and Stephens, 1986), so past the ends of a table they are bounds, such as "> 0.25". A small p-value (below 0.05) is evidence that the distribution does not fit.
4. **Look at the probability plots.** Each plot is scaled so that a perfect fit lies on a straight line. Curvature, an S-shape or a few points peeling away in a tail show where the fit fails.

5. **Ask whether a threshold earns its place.** A third parameter always brings the curve closer to the data. The likelihood-ratio test says whether it brings it closer than chance would: a small p-value there is evidence that the threshold belongs.

## How to do it in StatLab

1. Put the values in one column. Subgroups may also run across columns; all their values are taken together.
2. Choose **Stat › Quality Tools › Individual distribution identification…** and the column. Leave every distribution ticked, or keep only those that make sense for what you measured.
3. Give the **percentiles** you want, for example 0.135; 50; 99.865, the three a [nonnormal capability analysis](learn:capability-analysis-nonnormal) uses.
4. StatLab gives each distribution's A² with its p-value, the threshold's test, the parameters, the percentiles with their intervals, and the probability plots four to a panel. A distribution that needs values above 0 is left out, with the reason, when the data have others.

## Example

A honing machine finishes hydraulic cylinder bores. Surface roughness Ra must not exceed 0.40 µm. These are 30 bores, in µm:

0.114, 0.092, 0.144, 0.191, 0.258, 0.168, 0.127, 0.115, 0.219, 0.318, 0.179, 0.095, 0.107, 0.313, 0.174, 0.077, 0.154, 0.098, 0.123, 0.130, 0.119, 0.202, 0.156, 0.125, 0.190, 0.227, 0.080, 0.144, 0.106, 0.149

| Distribution | Parameters | A² | P | P of the threshold | 99.865th percentile |
| --- | --- | --- | --- | --- | --- |
| Normal | mean 0.15647, standard deviation 0.062316 | 0.889 | 0.020 |  | 0.343 |
| Lognormal | location −1.9238, scale 0.37099 | 0.183 | 0.902 |  | 0.444 |
| 3-parameter lognormal | location −2.3998, scale 0.57417, threshold 0.050011 | 0.103 | — | 0.247 | 0.558 |
| Exponential | mean 0.15647 | 5.709 | < 0.0025 |  | 1.034 |
| 2-parameter exponential | scale 0.082207, threshold 0.074260 | 0.824 | 0.134 | < 0.001 | 0.617 |
| Weibull | shape 2.6792, scale 0.17626 | 0.728 | 0.051 |  | 0.357 |
| 3-parameter Weibull | shape 1.2938, scale 0.087406, threshold 0.075426 | 0.152 | > 0.5 | 0.002 | 0.452 |
| Smallest extreme value | location 0.19000, scale 0.072867 | 1.960 | < 0.01 |  | 0.328 |
| Largest extreme value | location 0.12943, scale 0.044003 | 0.227 | > 0.25 |  | 0.420 |
| Gamma | shape 7.4214, scale 0.021083 | 0.350 | > 0.25 |  | 0.385 |
| 3-parameter gamma | shape 1.6366, scale 0.050735, threshold 0.073435 | 0.134 | — | 0.044 | 0.485 |
| Logistic | location 0.14891, scale 0.033353 | 0.605 | 0.076 |  | 0.369 |
| Loglogistic | location −1.9393, scale 0.21192 | 0.190 | > 0.25 |  | 0.583 |
| 3-parameter loglogistic | location −2.5025, scale 0.37410, threshold 0.058524 | 0.126 | — | 0.226 | 1.028 |
| Box-Cox transformation | λ = −0.5 | 0.101 | 0.995 |  | 0.670 |
| Johnson transformation | SB, z = 0.34 | 0.094 | 0.997 |  | 0.486 |

The normal and the lognormal take the usual standard deviation, divided by n − 1; the rest are maximum likelihood fits. No p-value of A² has been published for the 3-parameter lognormal, gamma and loglogistic, so StatLab gives only the test of their threshold.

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

The bell curve (most values near the middle, fewer far out) and the exponential shape clearly do not fit these 30 roughness values, and the Weibull shape is borderline. The lognormal and gamma shapes both fit well, and both suit a measurement that is always positive with a long upper tail; the lognormal is the natural first pick. But the choice matters far out in the tail, where the 0.40 micrometer limit sits: the expected share above it ranges from about 47 to 2,870 parts per million depending on the shape. Thirty values cannot settle that, so measure more bores before quoting a figure, or quote the more cautious one.

### The details

- **Rule out the clear misfits.** The exponential (p < 0.0025), the smallest extreme value (p < 0.01) and the normal (p = 0.020) do not fit. The Weibull (p = 0.051) and the logistic (p = 0.076) are borderline.
- **Choose among the ones that fit.** The lognormal, gamma, largest extreme value and loglogistic all pass with two parameters. All four suit roughness, which is positive and right-skewed. The lognormal has the smallest A² of them and is the natural first choice here.
- **Weigh the thresholds.** A threshold improves the Weibull a good deal (p = 0.002) and the gamma a little (p = 0.044), which says the values start well above zero. It does not improve the lognormal beyond chance (p = 0.247), so the lognormal needs only its two parameters.
- **Check what the choice does to your answer.** The fits agree in the middle of the data but not in the far tail, where the specification limit sits: the 99.865th percentile runs from 0.343 µm for the normal to 0.444 µm for the lognormal and 0.583 µm for the loglogistic. A capability analysis with each one expects about 47 PPM above 0.40 µm with the normal, 125 PPM with the Weibull, 845 PPM with the gamma and 2,870 PPM with the lognormal. Thirty values cannot settle a factor of three between the lognormal and the gamma, so collect more data before you commit to a PPM figure, or report the more cautious one.
- **Do not chase decimals.** A p-value of 0.902 does not mean the lognormal is right, only that these 30 values give no reason to reject it.

## Common mistakes

- **Picking the distribution with the best capability.** Pick by fit and physics, then accept the PPM it gives.
- **Fitting an unstable process.** A shift halfway through the data can make a normal process look skewed. Check a [control chart](learn:i-mr-chart) first.
- **Comparing A² across very different families too literally.** A² is a good guide, but distributions with a threshold parameter have one more parameter to bend toward the data. Prefer the simpler model when the fits are close.
- **Taking a transformation because its p-value is the highest.** Box-Cox and Johnson are built to make the data look normal, so their p-values (0.995 and 0.997 here) nearly always come out on top. They are a tool for when no distribution serves, not proof of a better model.
- **Ignoring zero or negative values.** Lognormal, Weibull, gamma and exponential need positive data. A zero in the column usually means a rounding or recording problem worth fixing, not a reason to switch distributions.

## Frequently asked questions

### What p-value means a distribution fits?

A p-value above 0.05 means the test found no evidence against the distribution. It does not prove a good fit. Use the p-values to rule distributions out, and the probability plots and physics to choose among the rest.

### Why do some distributions have no p-value, or only a bound?

The p-values come from tables worked out for each family. For the 3-parameter lognormal, gamma and loglogistic no table has been published, so StatLab shows A² and the test of the threshold only. For the others the table has ends, and past them the p-value is a bound such as "> 0.25" or "< 0.0025".

### How exact are the p-values?

StatLab's tests draw thousands of samples from each family, fit them and count how often each p-value falls below 0.05: between 4% and 6% of the time from 10 values up, close to the 5% it should be. The 3-parameter Weibull is the exception: with few values its p-values are on the high side, so it is rejected less often than 5%.

### Where does StatLab differ from common quality software?

StatLab follows the same methods and published tables, so A² and the p-values should be close. Three choices are StatLab's own. Where the likelihood of a threshold fit climbs without limit toward the smallest value, StatLab holds the threshold at the place where the fitted distribution would expect the smallest value to be, and says so. The threshold of the 2-parameter exponential is tested by its exact distribution rather than by chi-square. And for a gamma with a shape below 1 the table is StatLab's own, worked out from the same theory.

### Should I use a transformation instead?

If a transformation makes the data normal, you can use normal-based tools such as control charts on the transformed values. Distribution fitting keeps the original units. Both routes should give similar capability when they fit well; when they disagree, you need more data.

### How many values do I need?

At least 30 to rule out poor fits. To tell similar distributions apart in the tails, where it matters for PPM, 100 or more values are much better.
