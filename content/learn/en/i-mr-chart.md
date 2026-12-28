---
title: I-MR chart: individuals and moving range chart explained
description: How to build an I-MR chart for one measurement at a time, why σ is MR̄/1.128, and a paint-batch example with computed limits and an out-of-control batch.
slug: i-mr-chart
category: control-charts
tools: stat.control-charts.individuals.i-mr
related: individuals-chart, moving-range-chart, xbar-r-chart, choosing-a-control-chart, special-cause-tests, capability-analysis-normal
updated: 2026-12-02
---

An **I-MR chart** is a pair of control charts for data that come one value at a time: one measurement per batch, per day or per shift. The I (individuals) chart plots each value against limits three standard deviations from the mean. The MR (moving range) chart plots the difference between consecutive values, which shows the short-term variation and supplies the σ used for both charts. It is the most widely used chart for chemical batches, lab results and any process where subgroups do not make sense.

## In plain words

When a process gives one value at a time, such as one reading per batch or per day, an I-MR chart watches it. The top chart plots each value with two lines that mark how far ordinary batch-to-batch variation reaches. The bottom chart plots how much each value jumped from the one before. A point beyond a line, or a suspicious pattern, says something changed that is worth investigating; everything else is ordinary noise you should leave alone.

## When to use it

- Each data point is a single measurement: one viscosity per batch, one assay per lot, one daily reading from a utility meter.
- Measurements are slow or expensive, so collecting several per sample is not practical.
- The process is homogeneous at a point in time: repeated readings of the same batch would differ only by measurement error, so a subgroup would add nothing.

If you can take several parts close together, an [Xbar-R chart](learn:xbar-r-chart) is more sensitive to shifts. For counts of defects or defectives, use an attribute chart such as the [P chart](learn:p-chart) or the [C chart](learn:c-chart). The [individuals chart](learn:individuals-chart) and [moving range chart](learn:moving-range-chart) articles go deeper into each half.

## How it works

For values x₁ to xₙ, compute the moving ranges MRᵢ = |xᵢ − xᵢ₋₁| (there are n − 1 of them), their average MR̄, and the mean x̄.

The short-term standard deviation comes from the average moving range, divided by d₂ for subgroups of 2:

```formula
σ̂ = MR̄ / 1.128
```

The individuals chart:

```formula
UCL = x̄ + 3σ̂ = x̄ + 2.66 MR̄    CL = x̄    LCL = x̄ − 3σ̂
```

The moving range chart:

```formula
UCL = 3.267 MR̄    CL = MR̄    LCL = 0
```

The moving range is used instead of the overall standard deviation on purpose. Shifts and trends inflate the overall standard deviation, which widens the limits and hides the very changes you want to see. Consecutive differences are much less affected.

On the I chart, apply all eight [tests for special causes](learn:special-cause-tests). On the MR chart, use only Test 1: each moving range shares a value with the next one, so runs on the MR chart are not independent.

## Example

A paint plant makes 2,000 L batches of interior latex paint. The viscosity of each batch, in Krebs units (KU), is measured before filling; the target is 95 KU. The last 25 batches:

| Batches 1–5 | 6–10 | 11–15 | 16–20 | 21–25 |
| --- | --- | --- | --- | --- |
| 94.1, 95.9, 96.6, 96.5, 97.7 | 94.4, 95.8, 94.5, 92.9, 93.9 | 95.2, 93.6, 94.7, 96.7, 95.9 | 95.9, 89.0, 94.7, 92.2, 96.5 | 92.7, 95.3, 94.8, 95.2, 95.4 |

The mean is x̄ = 94.804 KU. The 24 moving ranges add up to 46.1, so MR̄ = 1.921 KU and σ̂ = 1.921 / 1.128 = 1.703 KU.

- I chart: UCL = 94.804 + 3 × 1.703 = 99.91 KU; LCL = 89.70 KU.
- MR chart: UCL = 3.267 × 1.921 = 6.28 KU (StatLab, working from the unrounded MR̄, prints 6.274).

```chart
{"type": "control", "title": "Individuals chart of paint viscosity", "y": [94.1, 95.9, 96.6, 96.5, 97.7, 94.4, 95.8, 94.5, 92.9, 93.9, 95.2, 93.6, 94.7, 96.7, 95.9, 95.9, 89.0, 94.7, 92.2, 96.5, 92.7, 95.3, 94.8, 95.2, 95.4], "center": 94.8, "ucl": 99.91, "lcl": 89.7, "xLabel": "Batch", "yLabel": "Viscosity (KU)"}
```

```chart
{"type": "control", "title": "Moving range chart of paint viscosity", "y": [1.8, 0.7, 0.1, 1.2, 3.3, 1.4, 1.3, 1.6, 1.0, 1.3, 1.6, 1.1, 2.0, 0.8, 0.0, 6.9, 5.7, 2.5, 4.3, 3.8, 2.6, 0.5, 0.4, 0.2], "x": ["2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24", "25"], "center": 1.921, "ucl": 6.28, "lcl": 0, "xLabel": "Batch", "yLabel": "Moving range (KU)"}
```

Batch 17 (89.0 KU) is below the lower limit, and the moving range into it (6.9 KU) is above the MR limit. The batch record shows that one bag of thickener was missed during the charge. After the batch was corrected and the charging checklist changed, batch 17 is removed and the limits recomputed from the other 24 batches: x̄ = 95.046 KU, MR̄ = 1.509 KU, σ̂ = 1.337 KU, I-chart limits 91.03 to 99.06 KU, and MR UCL 4.93 KU.

## How to read the results

### In plain words

Batch 17, at 89.0 Krebs units, falls below the lower line, and the jump into it is also bigger than ordinary. The batch record showed a missed bag of thickener. Once the batch was corrected and the charging checklist changed, batch 17 was left out and the lines worked out again from the other 24 batches: ordinary batches now run from about 91.0 to 99.1 Krebs units around an average of 95.0, right on the 95 target. Use these new lines for the next batches, and investigate any point outside them or any long run on one side.

### The details

- **Read the MR chart first.** A moving range above its limit marks a sudden jump. One unusual value creates two large moving ranges, into it and out of it, as with batches 17 and 18 here.
- **A point outside the I-chart limits** is a single unusual result. Check the record for that batch or day.
- **Runs and trends on the I chart** (Tests 2, 3, 5, 6) show gradual changes: a raw material drifting, an instrument aging, a seasonal effect.
- **σ̂ is the short-term standard deviation.** It is what you use for Cp and Cpk in a [capability analysis](learn:capability-analysis-normal) of individual values. Here it was 1.70 KU before the cleanup, while the overall standard deviation of all 25 batches was 1.80 KU.

Try it: move the sliders to shift the process mean, widen its spread or add a slow drift, and watch which points the chart flags.

```demo
{"type": "control-shift", "title": "Tool wear: a slow drift on an individuals chart", "mean": 12.5, "sigma": 0.02, "drift": 0.1, "unit": "mm", "xLabel": "Part", "yLabel": "Bore diameter (mm)"}
```

## Common mistakes

- **Using the overall standard deviation for the limits.** It treats the shifts as noise and widens the limits.
- **Charting data out of time order.** Moving ranges only make sense between consecutive values. Sorting the data destroys the chart.
- **Ignoring strong non-normality.** The I chart is more sensitive to skewness than an Xbar chart, since there is no averaging. For skewed data such as times or impurity levels, check the shape first and consider a transformation.
- **Autocorrelated data.** Readings taken every few seconds from a continuous process often follow each other closely. MR̄ is then too small, and the chart shows false alarms. Sample less often or use a time-series model.

## Frequently asked questions

### Why divide the moving range by 1.128?

1.128 is d₂ for subgroups of two: the expected range of two values from a normal distribution with σ = 1. Dividing MR̄ by it turns the average moving range into an estimate of σ.

### Where does 2.66 come from?

It is 3 / 1.128. Multiplying MR̄ by 2.66 gives the distance from the center line to each limit in one step.

### How many values do I need?

At least 20 to 25 for limits you can rely on. You can start with fewer and recompute as data arrive, but treat early limits as provisional.

### What is the difference between an I-MR chart and a run chart?

A [run chart](learn:run-chart) plots the data with a median line and looks for runs; it has no control limits. The I-MR chart adds limits based on short-term variation, so it can say when a single point is unusual.
