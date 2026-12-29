---
title: Individuals chart (I chart): limits, rules and an example
description: How an individuals control chart sets its limits from the average moving range, which tests apply, and a lab quality-control example where Test 6 flags a shift.
slug: individuals-chart
category: control-charts
tools: stat.control-charts.individuals.i
related: i-mr-chart, moving-range-chart, special-cause-tests, ewma-chart, normality-test
updated: 2026-12-02
---

An **individuals chart**, or I chart, plots single measurements in time order with a center line at their mean and control limits three standard deviations away. The standard deviation comes from the average moving range, the typical difference between consecutive values, so slow drifts and shifts do not inflate it. It is the top half of the [I-MR chart](learn:i-mr-chart), shown alone when you want a single, uncluttered picture.

## In plain words

An individuals chart plots single measurements in time order, with a center line at their average and two lines that mark how far ordinary point-to-point variation reaches. How wide that band is comes from the typical difference between neighboring values, so a slow drift does not hide itself by widening the lines. Points beyond a line, or patterns such as several points on one side, flag a change worth investigating.

## When to use it

- You get one value at a time: one result per run, per batch or per day, and there is no natural subgroup.
- You need to track a quality-control sample on an analyzer, a daily utility reading or a monthly metric.
- You want a simple display for a report or a wall chart, with the moving range used behind the scenes.

Keep the [moving range chart](learn:moving-range-chart) next to it when you set up limits, because a few very large jumps can inflate MR̄. If you need to detect shifts smaller than about 1.5σ quickly, consider an [EWMA chart](learn:ewma-chart).

## How it works

For n values in time order, compute the moving ranges MRᵢ = |xᵢ − xᵢ₋₁|, their average MR̄, and the mean x̄. Then

```formula
σ̂ = MR̄ / 1.128
UCL = x̄ + 3σ̂    CL = x̄    LCL = x̄ − 3σ̂
```

1.128 is the constant d₂ for a range of two values. Using it is the standard method for individuals data, described for example in the [NIST/SEMATECH e-Handbook](https://www.itl.nist.gov/div898/handbook/pmc/section3/pmc322.htm).

All eight [tests for special causes](learn:special-cause-tests) apply, with zones 1σ̂ wide:

| Test | Pattern |
| --- | --- |
| 1 | 1 point beyond 3σ |
| 2 | 9 points in a row on one side of the center line |
| 3 | 7 points in a row, all rising or all falling (6 steps the same way) |
| 4 | 15 points in a row, alternating up and down (14 steps) |
| 5 | 2 of 3 points beyond 2σ on the same side |
| 6 | 4 of 5 points beyond 1σ on the same side |
| 7 | 15 points in a row within 1σ |
| 8 | 8 points in a row beyond 1σ on either side |

Each extra test adds sensitivity and a few more false alarms; many sites start with Tests 1, 2, 5 and 6.

## Example

A hospital lab runs a glucose control sample on its chemistry analyzer every morning. The first 20 days give the baseline:

| Days 1–6 | 7–12 | 13–18 | 19–20 |
| --- | --- | --- | --- |
| 100.7, 100.0, 98.9, 95.4, 100.0, 101.9 | 102.1, 98.9, 104.5, 103.9, 99.5, 99.7 | 101.9, 99.5, 100.4, 102.4, 102.4, 98.9 | 99.1, 98.9 |

All values in mg/dL. The mean is x̄ = 100.45 mg/dL. The 19 moving ranges add up to 37.4, so MR̄ = 1.968 mg/dL and σ̂ = 1.968 / 1.128 = 1.745 mg/dL.

- UCL = 100.45 + 3 × 1.745 = 105.69 mg/dL; LCL = 95.21 mg/dL (StatLab, working from the unrounded mean and σ, prints 105.683 and 95.217).
- The 1σ zone runs from 98.70 to 102.20 mg/dL; the 2σ zone from 96.96 to 103.94 mg/dL.

On day 21, a new reagent lot is loaded. The next four results are 103.4, 103.5, 102.6 and 104.9 mg/dL.

```chart
{"type": "control", "title": "Individuals chart of glucose control", "y": [100.7, 100.0, 98.9, 95.4, 100.0, 101.9, 102.1, 98.9, 104.5, 103.9, 99.5, 99.7, 101.9, 99.5, 100.4, 102.4, 102.4, 98.9, 99.1, 98.9, 103.4, 103.5, 102.6, 104.9], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, "6"], "center": 100.45, "ucl": 105.69, "lcl": 95.21, "xLabel": "Day", "yLabel": "Glucose (mg/dL)"}
```

None of the four points crosses a control limit, but all four are above 102.20 mg/dL, beyond 1σ on the same side. Test 6 (4 of 5 points beyond 1σ) signals on day 24. The average of days 21 to 24 is 103.6 mg/dL, about 3 mg/dL above the baseline. The lab recalibrates the assay with the new reagent lot and reruns the patient samples from the affected days that were close to a clinical decision level.

## How to read the results

### In plain words

No result after the new reagent lot crossed a line, but all four sat above the band where most ordinary results fall, on the same side. That pattern rarely happens by chance and set off a warning on day 24. The four results average 103.6 mg/dL, about 3 mg/dL above the baseline: the new reagent lot shifted the results. The lab recalibrated the test with the new lot and reran the patient samples close to a treatment decision. After a lot change, watch for small shifts like this, which no single point reveals.

### The details

- **A point beyond the limits** is a large, sudden change, or an error in that one measurement. Rerun or recheck it before acting on the process.
- **Test 2 or Test 6** often means a step change, typical after a new lot, a recalibration or a maintenance job.
- **Test 3** (6 rises or 6 falls in a row) points to drift: a reagent aging, a tool wearing, a temperature creeping.
- **Test 7** (15 in a row hugging the center line) usually means σ̂ is too large, for example because the baseline included a special cause.

Labs that run quality control may know this layout as a Levey-Jennings chart. That chart usually takes σ from the standard deviation of the baseline values; here the baseline standard deviation is 2.09 mg/dL, larger than σ̂ because it also contains any drift in the 20 days.

## Common mistakes

- **Computing σ with the ordinary standard deviation.** It mixes long-term changes into σ and widens the limits.
- **Using the I chart for very skewed data.** Single values have no averaging to make them look normal, so a long tail produces false alarms. Check the data with a [normality test](learn:normality-test) and transform them if needed.
- **Applying all eight tests to a short series.** With only a few points the run tests have little to work with, and each added test raises the false-alarm rate.
- **Changing the limits after every new point.** Fix them from a stable baseline, as in this example, and judge new data against them.

## Frequently asked questions

### What is the difference between an individuals chart and an I-MR chart?

The limits are the same. The [I-MR chart](learn:i-mr-chart) also plots the moving ranges, which helps you see sudden jumps and check that MR̄ is not inflated. The individuals chart shows only the values.

### Why not just use ±3 standard deviations of the data?

Because the ordinary standard deviation includes shifts and trends. Limits built from it are wider, and the chart becomes worse at detecting exactly those shifts. The moving range measures point-to-point variation, which is what a stable process shows.

### Can an individuals chart detect small shifts?

Only slowly. A shift of 1σ often takes dozens of points to show up through Test 1 alone; Tests 2, 5 and 6 help. For small, persistent shifts, an [EWMA chart](learn:ewma-chart) or a [CUSUM chart](learn:cusum-chart) is faster.
