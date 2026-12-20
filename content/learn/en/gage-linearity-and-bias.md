---
title: Gage linearity and bias: accuracy across the measuring range
description: How a gage linearity and bias study measures reference parts, regresses bias on the reference value and shows whether a gauge reads true across its range.
slug: gage-linearity-and-bias
category: msa
tools: stat.quality.gage.linearity-bias
related: type-1-gage-study, gage-rr-crossed, measurement-system-analysis-explained, fitted-line-plot, one-sample-t-test, vda-5-study
updated: 2026-12-02
---

A **gage linearity and bias study** checks whether a gauge reads the true value. **Bias** is the difference between the average reading and a reference value. **Linearity** is how that bias changes across the measuring range. A gauge can be perfectly repeatable and still read 2% high at the top of its range; a [crossed gage R&R](learn:gage-rr-crossed) will not show that, because it only compares readings with each other, never with a known value.

## In plain words

A gauge can give the same reading every time and still be wrong, like a bathroom scale that always shows two kilos too much. This study measures reference pieces whose true size is known, spread across the gauge's range. Bias is how far the average reading is from the true value; linearity is whether that error changes from small pieces to large ones. A gauge that is off by a fixed amount needs its zero reset; one whose error grows across the range needs a full recalibration.

## When to use it

- When a gauge is used over a wide range of sizes, such as one coating gauge for several products.
- After calibration, repair or a change of probe, to confirm the gauge reads true at the low, middle and high end.
- When parts at one end of the range fail more often than expected, or two gauges agree on small parts but not on large ones.
- As part of a full measurement system analysis, together with a study of precision (repeatability and reproducibility).

## How it works

1. **Choose reference parts.** Pick at least five parts or standards that span the range the gauge is used for, and determine each one's reference value with a more accurate method (a calibration lab, a coordinate measuring machine, certified standards).
2. **Measure each one repeatedly.** One operator measures every reference part several times in random order. The automotive MSA reference manual's example uses 12 readings per part; 6 or more gives a usable picture.
3. **Compute the bias of every reading**, and the average bias at each reference value.
4. **Fit a straight line of bias against reference value** using all readings, and test the slope and intercept.

```formula
bias = reading − reference value
bias = a + b × reference
t = b / SE(b),   df = n − 2
```

A slope b that differs from zero means the bias changes across the range: the gauge has a **linearity** problem, usually a span or gain error. An intercept a that differs from zero with a flat slope means a constant offset, usually a zero error.

Each reference level's average bias is also tested with a [1-sample t-test](learn:one-sample-t-test): t = average bias / (s/√m), with m − 1 degrees of freedom. The automotive MSA reference manual takes each level's repeatability from its range instead, R/d₂*, with Patnaik's degrees of freedom, and tests the average bias of all readings with R̄/d₂*.

The manual's graphical check is a 95% confidence band around the fitted line: if the line "bias = 0" falls inside the band over the whole range, the gauge is accepted as linear and unbiased. Common summaries are linearity = |b| × process variation, %linearity = |b| × 100, and %bias = |average bias| / process variation × 100.

**In StatLab**, **Stat › Quality Tools › Gage study › Gage linearity and bias…** takes a column of reference values and a column of readings, one reading a row, and optionally the process variation. It gives the regression of bias on reference with its tests, s and R², each reference's average bias and the average bias of all readings tested against 0, and, with the process variation, linearity, %linearity and each %bias; the chart shows every bias, each level's average, the fitted line and its 95% band, and the line of no bias. Each bias is worked as the values are written, so 24.981 − 24.98 is exactly 0.001. **Repeatability for the bias tests** chooses how: **Sample range**, the default, as the MSA manual does (each level's range over d₂*, and the average range over d₂* for the average, when every reference has the same number of readings), or **Sample standard deviation** (each level's own s, and the pooled one for the average). The example below uses the sample standard deviation.

## Example

A finishing line checks a magnetic coating-thickness gauge with five certified reference foils (20, 40, 60, 80 and 100 µm). One technician places each foil six times on the reference block, in random order:

| Reference (µm) | Reading 1 | Reading 2 | Reading 3 | Reading 4 | Reading 5 | Reading 6 |
| --- | --- | --- | --- | --- | --- | --- |
| 20 | 20.8 | 18.5 | 20.0 | 19.5 | 19.6 | 19.7 |
| 40 | 39.2 | 40.1 | 39.8 | 41.9 | 40.3 | 40.0 |
| 60 | 60.5 | 60.3 | 60.1 | 60.4 | 60.8 | 60.5 |
| 80 | 81.5 | 80.9 | 81.0 | 81.8 | 81.3 | 80.7 |
| 100 | 101.3 | 101.7 | 102.4 | 101.3 | 101.3 | 101.9 |

```chart
{"type": "scatter", "title": "Bias against reference value, with fitted line", "x": [20, 20, 20, 20, 20, 20, 40, 40, 40, 40, 40, 40, 60, 60, 60, 60, 60, 60, 80, 80, 80, 80, 80, 80, 100, 100, 100, 100, 100, 100], "y": [0.8, -1.5, 0.0, -0.5, -0.4, -0.3, -0.8, 0.1, -0.2, 1.9, 0.3, 0.0, 0.5, 0.3, 0.1, 0.4, 0.8, 0.5, 1.5, 0.9, 1.0, 1.8, 1.3, 0.7, 1.3, 1.7, 2.4, 1.3, 1.3, 1.9], "fit": true, "xLabel": "Reference value (µm)", "yLabel": "Bias (µm)"}
```

The regression of bias on reference, from all 30 readings:

| Term | Coefficient | SE | t | P |
| --- | --- | --- | --- | --- |
| Intercept | −0.838 | 0.247 | −3.39 | 0.002 |
| Slope | 0.02458 | 0.00373 | 6.60 | < 0.001 |

The residual standard deviation is s = 0.577 µm and R² = 60.9%. Bias at each reference value:

| Reference (µm) | Average bias | SD | t | P |
| --- | --- | --- | --- | --- |
| 20 | −0.317 | 0.747 | −1.04 | 0.35 |
| 40 | 0.217 | 0.906 | 0.59 | 0.58 |
| 60 | 0.433 | 0.234 | 4.54 | 0.006 |
| 80 | 1.200 | 0.410 | 7.17 | < 0.001 |
| 100 | 1.650 | 0.446 | 9.06 | < 0.001 |
| Average | 0.637 | | | |

The 95% confidence band of the fitted line contains zero at 20 µm (−0.72 to 0.03) and 40 µm (−0.12 to 0.41), but not from 60 µm up (0.42 to 0.85 at 60 µm, 1.25 to 1.99 at 100 µm).

## How to read the results

### In plain words

The gauge reads true on thin coatings and high on thick ones: its error grows by about 0.25 micrometers for every 10 micrometers of thickness. Near 20 to 40 micrometers the error is lost in the ordinary scatter of readings, but at 100 micrometers the gauge reads 1.65 micrometers high on average. The average error, 0.64 micrometers, hides this pattern, and resetting the zero by that amount would make thin coatings read low. Recalibrate the gauge at two points, such as 20 and 100 micrometers, then repeat the study.

### The details

- **The gauge has a linearity problem.** The slope is clearly not zero (p < 0.001): bias grows by about 0.25 µm for every 10 µm of thickness. Over the range from 20 to 100 µm, that is a change of about 2.0 µm.
- **It reads true on thin coatings and high on thick ones.** Near 20 to 40 µm the bias is within the noise. At 100 µm the gauge reads 1.65 µm high on average.
- **The average bias hides the pattern.** An average of 0.64 µm sounds like a small constant offset. Adjusting the zero by that amount would make thin coatings read low and still leave thick ones high.
- **The fix is a span adjustment.** A slope with an offset at the low end calls for a two-point calibration (for example at 20 and 100 µm), not a single zero setting. Then repeat the study.
- **Put the size in context.** For a product whose process variation (6σ) is 24 µm, linearity = 0.0246 × 24 = 0.59 µm, %linearity = 2.5% and %bias = 0.64/24 = 2.7%. Whether that matters depends on how close the product runs to its limits.

## Common mistakes

- **Using reference values that are not more accurate than the gauge.** A reference should have an uncertainty several times smaller than the bias you hope to detect.
- **Checking only one size.** A single reference part shows bias at one point and says nothing about linearity.
- **Reading R² as a quality score.** A low R² with a flat slope is good news: little systematic change, mostly repeatability scatter.
- **Ignoring a curved pattern.** If the averages bend, a straight line understates the problem. Plot the averages and look.

## Frequently asked questions

### What is the difference between bias and linearity?

Bias is the offset at one reference value. Linearity is the change in bias across the range. A gauge can have zero average bias and still poor linearity, if it reads low at one end and high at the other.

### How many reference parts and readings do I need?

At least five reference values spread across the operating range, each measured at least six times; the automotive MSA reference manual's example uses 12 readings per part.

### Should I use several operators?

The standard study uses one operator, so operator differences do not blur the bias estimate. Operator effects belong to a gage R&R study.

### How is this related to a type 1 gage study?

A [type 1 gage study](learn:type-1-gage-study) measures one reference part many times and combines bias and repeatability into Cg and Cgk. A linearity study repeats that idea at several sizes.
