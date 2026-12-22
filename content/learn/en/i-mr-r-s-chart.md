---
title: I-MR-R/S chart (between/within): a three-way control chart
description: When subgroup means vary more than the within-subgroup spread predicts, the I-MR-R/S chart gives honest limits. Formulas and a film-thickness example.
slug: i-mr-r-s-chart
category: control-charts
tools: stat.control-charts.subgroups.i-mr-r-s
related: xbar-r-chart, i-mr-chart, capability-between-within, multi-vari-chart, common-vs-special-cause-variation
updated: 2026-12-02
---

An **I-MR-R/S chart**, also called a between/within or three-way chart, monitors a process in which each subgroup is a set of readings that share a source of variation. It plots three things: the subgroup means on an individuals (I) chart, the moving ranges of those means on an MR chart, and the spread within each subgroup on an R or S chart. Its purpose is to give realistic limits when the subgroup means vary more than the within-subgroup spread alone would predict.

## In plain words

Sometimes each group of readings shares a source of variation, like five thickness readings across one roll of film. The rolls then differ from each other more than the readings within a roll do, and an ordinary chart of averages raises false alarms all the time. This three-part chart fixes that: it charts the roll averages with lines based on how much the rolls really vary, the jumps from roll to roll, and the spread within each roll, so each kind of variation is judged on its own terms.

## When to use it

- Each subgroup comes from one unit of something larger: several thickness readings across one roll, several sites on one wafer, several bottles from one filling head cycle, several measurements of one batch.
- On an [Xbar-R chart](learn:xbar-r-chart), many subgroup means fall outside the limits, but nothing in the process seems to have changed. That usually means a real, ever-present source of variation between subgroups that the within-subgroup range does not capture.
- You want to see within-unit and between-unit variation separately, as you would in a [between/within capability analysis](learn:capability-between-within).

If the subgroups are truly rational, with no systematic variation between them, a plain [Xbar-R chart](learn:xbar-r-chart) is the right tool. If you have only one value per unit, use the [I-MR chart](learn:i-mr-chart).

## How it works

For m subgroups of n readings, compute each subgroup's mean x̄ᵢ and range Rᵢ (or standard deviation sᵢ for n ≥ 10).

1. **I chart of the means.** Treat the means as individual values. Their moving ranges MRᵢ = |x̄ᵢ − x̄ᵢ₋₁| give σ̂ for the means:

```formula
σ̂_x̄ = MR̄ / 1.128
UCL = x̄̄ + 3σ̂_x̄    CL = x̄̄    LCL = x̄̄ − 3σ̂_x̄
```

2. **MR chart of the means.** UCL = 3.267 MR̄, LCL = 0.
3. **R chart within subgroups.** UCL = D₄R̄, LCL = D₃R̄, as on an ordinary [R chart](learn:r-chart) (or B₃s̄ and B₄s̄ on an [S chart](learn:s-chart)).

The key difference from the Xbar-R chart is step 1: the limits for the means come from how much the means actually move from one subgroup to the next, not from R̄. The variation splits into parts:

```formula
σ̂_within = R̄ / d₂
σ̂_between = √( σ̂_x̄² − σ̂_within² / n )
σ̂_total = √( σ̂_between² + σ̂_within² )
```

Apply all eight [tests for special causes](learn:special-cause-tests) to the I chart, Tests 1 to 4 to the R chart, and only Test 1 to the MR chart, whose points are correlated.

## Example

A blown-film line makes 50 µm packaging film. At the end of each roll, a technician measures the thickness at 5 positions across the web. The first two rolls:

| Roll | Thickness (µm) | x̄ | R |
| --- | --- | --- | --- |
| 1 | 48.6, 48.5, 49.6, 49.1, 50.7 | 49.30 | 2.2 |
| 2 | 48.0, 49.8, 48.9, 50.6, 47.7 | 49.00 | 2.9 |

After 20 rolls: x̄̄ = 49.933 µm, R̄ = 2.25 µm, and the average moving range of the roll means MR̄ = 1.871 µm.

An Xbar-R chart would put the limits at 49.933 ± 0.577 × 2.25, that is 48.63 to 51.23 µm, and 7 of the 20 roll means fall outside them. The three-way chart instead uses σ̂_x̄ = 1.871 / 1.128 = 1.658 µm:

- I chart: UCL = 49.933 + 3 × 1.658 = 54.91 µm; LCL = 44.96 µm.
- MR chart: UCL = 3.267 × 1.871 = 6.11 µm.
- R chart: UCL = 2.114 × 2.25 = 4.76 µm; LCL = 0.

```chart
{"type": "control", "title": "I chart of roll mean thickness", "y": [49.3, 49.0, 51.92, 50.8, 47.92, 50.14, 49.04, 50.3, 48.6, 49.98, 50.72, 51.18, 50.6, 50.06, 47.92, 53.1, 48.12, 51.46, 49.74, 48.76], "center": 49.93, "ucl": 54.91, "lcl": 44.96, "xLabel": "Roll", "yLabel": "Mean thickness (µm)"}
```

```chart
{"type": "control", "title": "MR chart of roll means", "y": [0.3, 2.92, 1.12, 2.88, 2.22, 1.1, 1.26, 1.7, 1.38, 0.74, 0.46, 0.58, 0.54, 2.14, 5.18, 4.98, 3.34, 1.72, 0.98], "x": ["2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20"], "center": 1.871, "ucl": 6.11, "lcl": 0, "xLabel": "Roll", "yLabel": "Moving range (µm)"}
```

```chart
{"type": "control", "title": "R chart within rolls", "y": [2.2, 2.9, 2.5, 2.0, 1.7, 2.7, 1.4, 2.6, 1.0, 2.5, 3.2, 3.0, 3.5, 2.5, 2.5, 1.1, 1.2, 2.8, 0.8, 2.9], "center": 2.25, "ucl": 4.76, "lcl": 0, "xLabel": "Roll", "yLabel": "Range (µm)"}
```

All three charts are in control. The roll-to-roll variation is consistent and predictable; it is simply larger than the variation across a roll. Splitting it: σ̂_within = 2.25 / 2.326 = 0.967 µm, σ̂_between = √(1.658² − 0.967²/5) = 1.600 µm, and σ̂_total = 1.870 µm. The biggest lever for thinner, more even film is the roll-to-roll component, which points to slow changes in melt temperature or haul-off speed rather than to the die gap.

## How to read the results

### In plain words

All three charts show only ordinary variation. An ordinary chart of averages would have flagged 7 of the 20 rolls, all false alarms, because it judges the rolls by the much smaller spread within a roll. The roll-to-roll variation is steady and predictable; it is simply larger than the variation across a roll. That points improvement work at what changes slowly from roll to roll, such as melt temperature or haul-off speed, rather than at the die gap, which sets the spread across the web.

### The details

- **I chart:** a point outside the limits means one roll's average was unusual even allowing for normal roll-to-roll variation.
- **MR chart:** a large moving range flags a sudden jump between two consecutive subgroups.
- **R or S chart:** a high point means one roll was unusually uneven across the web, for example from a die-lip deposit.
- **Compare σ̂_between with σ̂_within.** Whichever is larger is where improvement work pays off first.
- **What StatLab prints.** Stat › Control Charts › Variables charts for subgroups › I-MR-R/S chart (between/within), on the 20 rolls by Rbar, gives x̄̄ 49.933, MR̄ 1.871, σ̂ of the means 1.658, σ̂_within 0.967, σ̂_between 1.600 and σ̂_total 1.870; the I chart's limits from 44.96 to 54.91, the MR chart's upper limit 6.11, and the R chart about R̄ 2.25 up to 4.76, with no point outside.

## Common mistakes

- **Using the three-way chart to hide special causes.** Wider limits are justified only when the between-subgroup variation is a stable, routine part of the process. If it comes from something you can fix, fix it.
- **Mixing within-subgroup positions with time.** The readings in a subgroup must belong to the same unit or moment; readings from different rolls in one subgroup make the R chart meaningless.
- **Reading the MR chart for runs.** Consecutive moving ranges share a value, so only points above the UCL count.
- **Forgetting that the I chart plots means.** Individual readings spread more widely than the I chart's limits.

## Frequently asked questions

### Why are there so many points out on my Xbar-R chart?

The Xbar limits come from the within-subgroup range. If there is a consistent source of variation between subgroups (rolls, batches, cavities), the range never sees it, so the limits are too narrow. The I-MR-R/S chart sizes the limits from the actual variation of the means.

### When should I use R and when S for the within part?

Use the range for subgroups of up to about 9 readings and the standard deviation for 10 or more, the same rule as for the [Xbar-S chart](learn:xbar-s-chart).

### What if σ̂_x̄² is smaller than σ̂_within²/n?

Then the estimate of between-subgroup variation is zero: the means vary no more than the within-subgroup spread predicts, and an ordinary Xbar-R chart is appropriate.

### Is this chart related to a multi-vari chart?

Both look at variation within and between units. A [multi-vari chart](learn:multi-vari-chart) is a graphical tool for finding which family of variation dominates; the three-way chart puts limits on each family for ongoing monitoring.
