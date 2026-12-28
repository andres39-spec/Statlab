---
title: Type 1 gage study: Cg and Cgk from repeated readings
description: How a type 1 gage study measures one reference part many times and turns repeatability and bias into Cg and Cgk, with the formula variants and a worked example.
slug: type-1-gage-study
category: msa
tools: stat.quality.gage.type-1
related: gage-linearity-and-bias, gage-rr-crossed, vda-5-study, measurement-system-analysis-explained, one-sample-t-test, run-chart
updated: 2026-12-02
---

A **type 1 gage study** is the first and simplest check of a measuring system. One operator measures a single reference part, whose true value is known, many times in a row. From those readings come two indices: **Cg** compares the gauge's repeatability with the tolerance, and **Cgk** also takes its bias into account. If the gauge fails here, under the best possible conditions, there is no point in running a full [crossed gage R&R](learn:gage-rr-crossed) yet.

## In plain words

Before trusting a gauge, check it under the easiest conditions: one person measures one reference part, whose true size is known, many times in a row. If the readings scatter too much for the tolerance, or sit off the true size, the gauge is not ready, like a kitchen scale that gives a different weight each time you put the same bag of flour on it. This study scores both: how tightly the readings cluster, and how close they sit to the true value.

## When to use it

- When a new gauge is delivered or installed, before it is released for production.
- After repair, recalibration or a change of probe, fixture or software.
- As the first step of a measurement system analysis, before studies with operators and production parts.
- When you need a quick, controlled answer: one part, one operator, 25 to 50 readings.

## How it works

1. **Choose a reference part** close to the middle of the tolerance, with a reference value x_m known from a more accurate method.
2. **Measure it repeatedly**, usually 25 or 50 times. Remove and replace the part between readings, as in normal use.
3. **Compute** the mean x̄, the standard deviation s and the bias x̄ − x_m.

The most common form of the indices compares a share K of the tolerance T with a spread of L standard deviations. With K = 20% and L = 6:

```formula
Cg = (0.2 × T) / (6 × s)
Cgk = (0.1 × T − |x̄ − x_m|) / (3 × s)
```

A common acceptance criterion is Cg ≥ 1.33 and Cgk ≥ 1.33. The same results are sometimes expressed as percentages: %Var(repeatability) = 20/Cg and %Var(repeatability and bias) = 20/Cgk, where 1.33 corresponds to 15%.

**Variants exist.** Some company standards use L = 4 (a spread of 4s) instead of 6s, or K = 15% instead of 20%. These change the numbers a lot, so always state which formula you used. The criterion of 1.33 is a convention, not a statistical law.

Two more checks belong to the study:

- **A t-test for bias**, t = (x̄ − x_m)/(s/√n) with n − 1 degrees of freedom, as in a [1-sample t-test](learn:one-sample-t-test). It shows whether the bias is real or just noise.
- **Resolution.** The gauge's smallest step should be no more than 5% of the tolerance; otherwise the readings are too coarse to estimate s.

A run chart of the readings with a line at x_m shows drift, steps or outliers during the study.

**In StatLab**, **Stat › Quality Tools › Gage study › Type 1 gage study…** takes the column of readings in the order taken, the reference value, the tolerance (or both specification limits), K (20% by default), L (6 by default) and, optionally, the gauge's resolution. It gives the mean, s, the bias with its t-test, Cg and Cgk, both %Var values and the resolution as a percent of the tolerance, with the run chart of the readings between the lines x_m ± K/2 of the tolerance. Each reading's bias is worked as the values are written, so a reading equal to x_m has a bias of exactly 0.

## Example

A transmission plant checks a new air gauge for a bore of 25.000 ± 0.020 mm (T = 0.040 mm). A setting master with a reference value of x_m = 25.0020 mm, measured by the calibration lab, is placed in the gauge 30 times. The gauge resolution is 0.0005 mm, 1.25% of the tolerance.

| Readings | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1–10 | 25.0035 | 25.0030 | 25.0030 | 25.0010 | 25.0045 | 25.0040 | 25.0030 | 25.0040 | 25.0035 | 25.0030 |
| 11–20 | 25.0040 | 25.0030 | 25.0030 | 25.0025 | 25.0035 | 25.0030 | 25.0035 | 25.0025 | 25.0035 | 25.0025 |
| 21–30 | 25.0040 | 25.0035 | 25.0035 | 25.0035 | 25.0025 | 25.0040 | 25.0050 | 25.0020 | 25.0020 | 25.0020 |

```chart
{"type": "run", "title": "Readings of the setting master, with the reference value as center line", "y": [25.0035, 25.003, 25.003, 25.001, 25.0045, 25.004, 25.003, 25.004, 25.0035, 25.003, 25.004, 25.003, 25.003, 25.0025, 25.0035, 25.003, 25.0035, 25.0025, 25.0035, 25.0025, 25.004, 25.0035, 25.0035, 25.0035, 25.0025, 25.004, 25.005, 25.002, 25.002, 25.002], "center": 25.002, "xLabel": "Reading", "yLabel": "Diameter (mm)"}
```

The results:

- x̄ = 25.00318 mm, s = 0.000835 mm, bias = +0.00118 mm (1.18 µm).
- Cg = (0.2 × 0.040)/(6 × 0.000835) = 0.008/0.00501 = **1.60**.
- Cgk = (0.004 − 0.00118)/(3 × 0.000835) = 0.00282/0.00251 = **1.12**.
- Bias test: t = 0.00118/(0.000835/√30) = 7.76, p < 0.001.
- %Var(repeatability) = 12.5%; %Var(repeatability and bias) = 17.8%.

## How to read the results

### In plain words

The gauge repeats well: its scatter uses only a small part of the tolerance, and the first score, 1.60, clears the usual minimum of 1.33. But it reads about 1.2 micrometers high: 26 of the 30 readings sit above the true value, far too many to be chance, and that offset drags the second score down to 1.12, a fail. The fix is to reset the gauge against its master, not to buy a new one; with the offset gone, the second score would rise to 1.60. Agree on the scoring formula with your customer before the study, since other formulas pass or fail the same data.

### The details

- **Repeatability passes, accuracy does not.** Cg = 1.60 clears 1.33, so the gauge's scatter is small enough for this tolerance. Cgk = 1.12 fails because of the bias.
- **The bias is real.** Twenty-six of the 30 readings lie above the reference value, and the t-test gives p < 0.001. The gauge reads about 1.2 µm high.
- **The fix is mastering, not a new gauge.** A constant offset usually comes from the setting procedure or the master's value entered in the gauge. If the bias were removed, Cgk would rise to the value of Cg, 1.60.
- **The formula choice matters.** With L = 4, the same data give Cg = 2.39 and Cgk = 1.69, both passing. With K = 15%, they give 1.20 and 0.72, both failing. Agree on the formula with your customer before the study.
- **The run chart is stable.** There is no trend or step; the last three readings at 25.0020 are within the normal scatter.

## Common mistakes

- **Using a production part as the reference without a calibrated value.** Without a known x_m, there is no bias and no Cgk.
- **Not reloading the part.** Readings taken without removing the part only show the electronics' noise, and Cg will look better than in real use.
- **Treating a passed type 1 study as the full answer.** It shows the gauge's best case. Operators, fixtures and part variation still need a gage R&R study.
- **Comparing Cg values computed with different formulas.** A Cg with L = 4 and one with L = 6 are not on the same scale.

## Frequently asked questions

### Why only 20% of the tolerance?

The convention is that the gauge's own spread, 6s, should use no more than a fifth of the tolerance, so that most of the tolerance stays for the process. With Cg = 1.33, 6s is 15% of the tolerance.

### How many readings do I need?

At least 25; 50 is common. With fewer readings, s is uncertain and Cg can vary by 20% or more between repeated studies.

### What if the gauge resolution is too coarse?

If the smallest step is more than 5% of the tolerance, many readings will be identical and s will be poorly estimated. Use a gauge with finer resolution.

### How is a type 1 study related to linearity?

A type 1 study checks bias at one size. A [gage linearity and bias study](learn:gage-linearity-and-bias) repeats the check at several sizes across the range. The [VDA 5 study](learn:vda-5-study) also uses repeated readings of a reference part, as one input to its uncertainty budget.
