---
title: Moving range chart: monitor short-term variation
description: What a moving range (MR) chart shows, why its upper limit is 3.267 MR̄, which tests apply, and a molding example where shot-to-shot variation jumps.
slug: moving-range-chart
category: control-charts
tools: stat.control-charts.individuals.mr
related: i-mr-chart, individuals-chart, r-chart, special-cause-tests, chunky-data-check
updated: 2026-12-02
---

A **moving range chart**, or MR chart, plots the absolute difference between each value and the one before it. It watches the short-term, point-to-point variation of a process measured one value at a time. It is the bottom half of the [I-MR chart](learn:i-mr-chart): the same role the [R chart](learn:r-chart) plays for subgroups, with each "subgroup" made of two consecutive values.

## In plain words

A moving range chart plots how much each value jumped from the one before. It watches the short-term, value-to-value steadiness of a process measured one value at a time. Ordinary jumps stay below a line; a jump above it means something changed suddenly between two readings, worth looking into even if every value itself looks fine.

## When to use it

- You chart individual values and want to know whether the process has become more erratic, even if the average has not moved.
- You are setting limits for an [individuals chart](learn:individuals-chart) and need to check that MR̄, which sets those limits, is not inflated by a few unusual jumps.
- You suspect intermittent problems: a valve that sticks now and then, a feeder that skips, a sensor with a loose connection.

## How it works

For values x₁ to xₙ in time order:

```formula
MRᵢ = |xᵢ − xᵢ₋₁|,   i = 2 … n
MR̄ = (MR₂ + … + MRₙ) / (n − 1)
```

The moving range is the range of a subgroup of two, so the R-chart constants for n = 2 apply: d₂ = 1.128, D₃ = 0, D₄ = 3.267.

```formula
UCL = 3.267 MR̄    CL = MR̄    LCL = 0
σ̂ = MR̄ / 1.128
```

The first point has no moving range, so the MR chart has one point fewer than the data.

Use only Test 1 (a point above the UCL). Each moving range shares a value with its neighbors, so consecutive points are correlated; run tests such as "9 in a row above the center line" would fire far more often than their nominal rate. The distribution of moving ranges is also very skewed, which rules out the zone tests.

## Example

An injection molding cell makes a nylon housing. Every 10 minutes the operator weighs one shot (part plus runner). The first 20 samples form the baseline, and 10 more follow (grams):

| Samples 1–6 | 7–12 | 13–18 | 19–24 | 25–30 |
| --- | --- | --- | --- | --- |
| 41.83, 41.95, 41.92, 42.08, 42.03, 41.84 | 42.03, 41.96, 42.03, 42.20, 42.03, 41.85 | 41.93, 42.12, 42.08, 41.83, 42.09, 41.92 | 41.88, 42.12, 42.14, 41.86, 41.89, 41.97 | 42.26, 41.75, 42.27, 42.24, 42.25, 42.13 |

The 19 moving ranges of the baseline add up to 2.67 g, so MR̄ = 0.1405 g.

- MR chart: UCL = 3.267 × 0.1405 = 0.459 g; LCL = 0.
- σ̂ = 0.1405 / 1.128 = 0.1246 g, which gives individuals limits of 41.986 ± 0.374, from 41.612 to 42.360 g.

```chart
{"type": "control", "title": "Moving range chart of shot weight", "y": [0.12, 0.03, 0.16, 0.05, 0.19, 0.19, 0.07, 0.07, 0.17, 0.17, 0.18, 0.08, 0.19, 0.04, 0.25, 0.26, 0.17, 0.04, 0.24, 0.02, 0.28, 0.03, 0.08, 0.29, 0.51, 0.52, 0.03, 0.01, 0.12], "x": ["2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28", "29", "30"], "center": 0.141, "ucl": 0.459, "lcl": 0, "xLabel": "Shot sample", "yLabel": "Moving range (g)"}
```

```chart
{"type": "control", "title": "Individuals chart of shot weight", "y": [41.83, 41.95, 41.92, 42.08, 42.03, 41.84, 42.03, 41.96, 42.03, 42.2, 42.03, 41.85, 41.93, 42.12, 42.08, 41.83, 42.09, 41.92, 41.88, 42.12, 42.14, 41.86, 41.89, 41.97, 42.26, 41.75, 42.27, 42.24, 42.25, 42.13], "center": 41.986, "ucl": 42.36, "lcl": 41.612, "xLabel": "Shot sample", "yLabel": "Shot weight (g)"}
```

Every shot weight stays inside the individuals limits, yet the moving ranges into samples 26 (0.51 g) and 27 (0.52 g) are above the MR limit: the weight dropped by half a gram and came straight back. The dryer log shows a heater fault around sample 24. Damp nylon changes its melt viscosity from shot to shot, so the cushion and the shot weight became erratic. The dryer was repaired and the damp material purged.

## How to read the results

### In plain words

Every shot weight stayed within its ordinary range, yet the jumps into samples 26 and 27, about half a gram each, were above the line: the weight dropped by half a gram and came straight back. The dryer log showed a heater fault around sample 24; damp nylon flows differently from shot to shot, so the shot weight turned erratic. The dryer was repaired and the damp material purged. When the jump chart signals, look at the values around it: two high jumps in a row mean one odd value, and a single high jump means the level moved.

### The details

- **A point above the UCL** marks a jump between two consecutive values. One odd value produces two high moving ranges in a row (into it and out of it); a step change produces only one.
- **Look at the individual values around a signal** to tell a one-off spike from a level change.
- **Many moving ranges of exactly zero** suggest that the measurement resolution is too coarse for the process; see the [chunky-data check](learn:chunky-data-check).
- **An MR chart in control** is what makes the individuals limits trustworthy, because those limits come from MR̄.

## Common mistakes

- **Reading runs on the MR chart.** Consecutive moving ranges overlap, so runs above or below the center line do not mean what they mean on an I chart.
- **Leaving large moving ranges in the baseline.** A few big jumps from known special causes inflate MR̄ and widen both charts. Remove them when their causes are found, then recompute.
- **Charting data out of order.** If the values are sorted or regrouped, the moving ranges measure nothing useful.
- **Using moving ranges for autocorrelated data.** When each value closely follows the last (readings every second from a slow process), MR̄ is too small and both charts give false alarms.

## Frequently asked questions

### Why does the moving range chart have no lower limit?

For a range of two values, the formula MR̄ − 3σ_MR is negative, so the lower limit is set to zero. A moving range cannot be negative.

### Can I use a moving range of more than two values?

Yes, with the matching constants (for example d₂ = 1.693 and D₄ = 2.574 for spans of 3). Spans of 2 are the standard because they react fastest and have the simplest interpretation.

### Should I show the MR chart in reports?

For day-to-day review, many people show only the [individuals chart](learn:individuals-chart). Keep the MR chart for setting and checking limits, and look at it whenever the I chart signals.
