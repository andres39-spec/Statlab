---
title: Moving average chart: detect small shifts in individual data
description: How a moving average control chart averages the last w values to catch small shifts, why its first limits are wider, and a dairy example where it beats an I chart.
slug: moving-average-chart
category: control-charts
tools: stat.control-charts.time-weighted.moving-average
related: ewma-chart, cusum-chart, individuals-chart, i-mr-chart, special-cause-tests
updated: 2026-12-02
---

A **moving average chart** plots, at each point in time, the average of the most recent w observations, called the span. Averaging smooths out point-to-point noise, so the chart's limits are tighter than those of an individuals chart and it detects small, sustained shifts in the mean sooner. Each plotted point shares w − 1 values with the one before it, which is why the chart reads differently from a Shewhart chart.

## In plain words

A moving average chart plots, at each point, the average of the last few readings, such as the last four batches. Averaging smooths out the ordinary ups and downs, so its lines can sit closer to the target than on a chart of single readings, and it notices a small, lasting shift sooner. Because each point shares most of its readings with the one before, neighboring points look alike, so judge it by points beyond the lines, not by runs.

## When to use it

- You measure one value at a time (one result per batch, per hour or per day), and the shifts that matter are small, around 1 to 1.5σ.
- The process changes in steps or slow drifts rather than in sudden single-point upsets.
- You want something easier to explain than a CUSUM: "the average of the last four batches" needs no theory.

For large, sudden upsets, the [individuals chart](learn:individuals-chart) reacts faster. For small shifts, the [EWMA chart](learn:ewma-chart) and the [CUSUM chart](learn:cusum-chart) are usually more efficient, because they weight the data more smoothly; the moving average chart is the simplest of the three time-weighted charts.

## How it works

Pick a span w (3 to 5 is common). For observation i:

```formula
Mᵢ = (xᵢ + xᵢ₋₁ + … + xᵢ₋w₊₁) / w     for i ≥ w
Mᵢ = (x₁ + … + xᵢ) / i                 for i < w
```

The center line is the process mean μ₀ (a target, or the mean from a stable baseline). An average of k independent values has standard deviation σ/√k, so the limits are

```formula
UCLᵢ = μ₀ + 3σ / √min(i, w)    LCLᵢ = μ₀ − 3σ / √min(i, w)
```

The first w − 1 points average fewer values and get wider limits. σ is the short-term standard deviation of the individual values, usually MR̄/1.128 from an [I-MR chart](learn:i-mr-chart) of a stable period.

Use only Test 1 (a point beyond the limits). Consecutive moving averages share most of their data, so they are strongly correlated, and runs or zone patterns appear by construction. The [tests for special causes](learn:special-cause-tests) based on runs do not apply.

## Example

A dairy standardizes milk to 3.00% fat for a customer contract. Each silo batch is tested once. Last month's I-MR chart of a stable period gave μ₀ = 3.000% and σ = MR̄/1.128 = 0.030%. The plant charts a moving average with span w = 4. The fat results for 20 batches (%):

| Batches 1–5 | 6–10 | 11–15 | 16–20 |
| --- | --- | --- | --- |
| 2.998, 2.970, 3.027, 2.987, 3.042 | 2.956, 3.014, 2.999, 3.022, 2.975 | 3.008, 3.046, 2.966, 2.987, 3.031 | 3.018, 3.081, 3.020, 3.025, 3.065 |

- Batch 1: M₁ = 2.998, limits 3.000 ± 3 × 0.030 / √1 = 2.910 to 3.090.
- Batch 2: M₂ = (2.998 + 2.970)/2 = 2.984, limits 3.000 ± 0.0636.
- Batch 3: M₃ = 2.9983, limits 3.000 ± 0.052.
- From batch 4 on: limits 3.000 ± 3 × 0.030 / 2 = 2.955 to 3.045.
- Batch 20: M₂₀ = (3.081 + 3.020 + 3.025 + 3.065)/4 = 3.0478.

```chart
{"type": "control", "title": "Moving average chart of milk fat, span 4", "y": [2.998, 2.984, 2.9983, 2.9955, 3.0065, 3.003, 2.9997, 3.0027, 2.9977, 3.0025, 3.001, 3.0127, 2.9988, 3.0017, 3.0075, 3.0005, 3.0293, 3.0375, 3.036, 3.0477], "center": 3.0, "ucl": [3.09, 3.0636, 3.052, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045], "lcl": [2.91, 2.9364, 2.948, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955], "xLabel": "Batch", "yLabel": "Moving average of fat (%)"}
```

The moving average crosses the upper limit at batch 20. For comparison, here are the same values on an individuals chart with limits 3.000 ± 0.090:

```chart
{"type": "control", "title": "Individuals chart of milk fat", "y": [2.998, 2.97, 3.027, 2.987, 3.042, 2.956, 3.014, 2.999, 3.022, 2.975, 3.008, 3.046, 2.966, 2.987, 3.031, 3.018, 3.081, 3.02, 3.025, 3.065], "center": 3.0, "ucl": 3.09, "lcl": 2.91, "xLabel": "Batch", "yLabel": "Fat (%)"}
```

No single batch is beyond the individuals limits, and none of the eight tests has fired by batch 20. Yet batches 16 to 20 average 3.042%, about 1.4σ above target. The standardizer's density sensor had been recalibrated after batch 15 with a wrong reference value, so the line was leaving extra cream in the milk. The sensor was recalibrated again.

## How to read the results

### In plain words

The four-batch average crossed the upper line at batch 20, while no single batch was out of the ordinary on its own. Batches 16 to 20 average 3.042% fat, above the 3.00% target, a small shift that single readings hide. The cause was a density sensor recalibrated after batch 15 with a wrong reference value, so extra cream stayed in the milk; it was recalibrated again. Look back over the last four batches to see when a shift began, and keep an eye on the single values too, since a lone spike is diluted in the average.

### The details

- **A point beyond the limits** means the recent average has moved: a shift of the mean that started up to w points earlier. Look back over the last w observations for the start.
- **Do not read runs.** Several consecutive points on one side are expected even with no change, because each point reuses the previous data.
- **The signal lags a sudden change** by up to w points, and a single spike is diluted by w. Keep the raw values in view.
- **Larger spans** detect smaller shifts but react more slowly and smear the timing of a change.
- **What StatLab prints.** Stat › Control Charts › Time-weighted charts › Moving average chart with Target 3.000, σ 0.030, span 4 and L 3 gives these averages and limits and marks batch 20, at 3.04775 against the upper limit 3.045.

## Common mistakes

- **Using the individuals limits on the moving averages.** The averages need limits divided by √w; with the ±3σ individuals limits, the chart almost never signals.
- **Forgetting the wider limits at the start.** The first w − 1 points average fewer values; giving them the full-span limits causes false alarms.
- **Estimating σ from the moving averages.** σ must come from the individual values, through MR̄/1.128 or a stable baseline.
- **Restarting the averages after every adjustment without saying so.** If you reset the average after a process change, mark it on the chart so readers know which points share data.

## Frequently asked questions

### How do I choose the span w?

Larger spans detect smaller shifts. A rough guide is that a span of w makes the chart about as sensitive to a shift of 3σ/√w as an individuals chart is to a 3σ shift. Spans of 3 to 5 are common; above about 8, an EWMA chart is usually a better choice.

### What is the difference between a moving average chart and an EWMA chart?

The moving average gives equal weight to the last w values and none to older ones. The [EWMA chart](learn:ewma-chart) gives every past value a weight that shrinks gradually with age. EWMA responds more smoothly and usually detects small shifts with fewer false alarms.

### Can I use a moving average chart for subgroup means?

Yes. Replace σ with the standard error of the subgroup means, σ/√n, and average the last w subgroup means. The rest is the same.

### Why are the first limits wider?

Because the first points average fewer than w values. An average of one value has the full σ; an average of two has σ/√2, and so on until the span is full.
