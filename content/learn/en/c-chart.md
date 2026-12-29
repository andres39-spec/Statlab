---
title: C chart: control chart for count of defects
description: How a C chart tracks the number of defects per unit when every unit is the same size, why its limits are c̄ ± 3√c̄, and a paint-finish example with 30 doors.
slug: c-chart
category: control-charts
tools: stat.control-charts.attributes.c
related: u-chart, np-chart, laney-u-chart, pareto-chart, special-cause-tests
updated: 2026-12-02
---

A **C chart** plots the number of defects found on each inspection unit over time, when every unit offers the same opportunity for defects: the same part, the same area, the same length. Unlike a pass/fail count, one unit can have many defects. The chart's limits come from the Poisson distribution, whose standard deviation is the square root of its mean.

## In plain words

Some items can have many defects at once: a door can have three dust specks and a run in its paint. A C chart plots how many defects each item has, one item after another, when every item is the same size and kind. Its lines show the range of counts that ordinary, everyday variation produces, so a count outside them, or a long streak on one side of the average, means something has changed.

## When to use it

- You count defects (flaws, blemishes, errors), and a unit can have any number of them.
- The inspection unit is the same size every time: one cabinet door of a given model, one 50 m roll of fabric, one standard form.
- Defects occur independently and at a steady rate when the process is stable, which is what the Poisson model assumes.

If the size of the inspection unit varies (rolls of different lengths, batches of different sizes), use the [U chart](learn:u-chart). If each item is simply good or bad, use the [NP chart](learn:np-chart) or [P chart](learn:p-chart). If counts are large and the chart flags far too many points, the data may be overdispersed; see the [Laney U′ chart](learn:laney-u-chart).

## How it works

With cᵢ defects on unit i, for m units:

```formula
c̄ = Σcᵢ / m
UCL = c̄ + 3√c̄    CL = c̄    LCL = max(0, c̄ − 3√c̄)
```

For a Poisson count, the variance equals the mean, so √c̄ is the estimated standard deviation. The lower limit is 0 whenever c̄ is below 9, so for low defect rates only an upward change can produce a point beyond a limit; a run below the center line is the only way the chart shows an improvement.

Use Tests 1 to 4 of the [tests for special causes](learn:special-cause-tests). With small c̄ the Poisson distribution is skewed and discrete, so the zone tests are not used. Counts exactly on the center line are rare unless c̄ is a whole number; when they happen, they neither break nor extend a run.

## Example

A kitchen cabinet plant sprays a lacquer finish on MDF doors of one model, 600 × 400 mm. Every half hour, an auditor takes one door to a light booth and counts the finish defects: dust nibs, craters and runs. The first 20 doors set the baseline:

| Doors 1–5 | 6–10 | 11–15 | 16–20 |
| --- | --- | --- | --- |
| 2, 5, 2, 4, 3 | 1, 7, 5, 1, 2 | 8, 9, 2, 6, 9 | 4, 5, 3, 4, 5 |

The 20 doors have 87 defects in total: c̄ = 87/20 = 4.35.

- UCL = 4.35 + 3√4.35 = 4.35 + 6.26 = 10.61.
- LCL = 4.35 − 6.26 is negative, so LCL = 0.

The audit continues with the same limits. Doors 21 to 30 have 7, 6, 6, 5, 6, 6, 7, 7, 5 and 3 defects.

```chart
{"type": "control", "title": "C chart of paint blemishes per door", "y": [2, 5, 2, 4, 3, 1, 7, 5, 1, 2, 8, 9, 2, 6, 9, 4, 5, 3, 4, 5, 7, 6, 6, 5, 6, 6, 7, 7, 5, 3], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, "2", "2", null], "center": 4.35, "ucl": 10.61, "lcl": 0, "xLabel": "Door", "yLabel": "Blemishes"}
```

No door exceeds 10 defects, so Test 1 never fires. But from door 20 to door 28, nine doors in a row are above the center line of 4.35, and Test 2 signals at door 28. Doors 21 to 30 average 5.8 defects, a third more than the baseline. Most of the extra defects were dust nibs. The booth's intake filter was close to clogged, so the booth had lost the slight positive pressure that keeps dust out. The filter was changed, and the auditor recorded the cause on the chart.

## How to read the results

### In plain words

No door had more than 10 defects, the highest count ordinary variation explains, but from door 20 to door 28 nine doors in a row had more defects than the usual 4.35. A streak like that rarely happens by chance, and it signaled that the defect rate had gone up: doors 21 to 30 averaged 5.8 defects, about a third more. Most of the extra defects were dust, and the cause was a nearly clogged booth filter, which was changed.

### The details

- **A count above the UCL** means far more defects than usual on that unit: a contamination event, a material problem, a skipped step.
- **A run above the center line** means the defect rate has risen, as in the example, even if no single unit looks alarming.
- **A run below the center line** means the rate has fallen. With LCL = 0, this is the only way an improvement shows.
- **The center line is the process's defect rate.** If 4.35 defects per door is too many, use a [Pareto chart](learn:pareto-chart) of defect types to decide which cause to work on first.

## Common mistakes

- **Unequal inspection units.** If some doors are larger, or the auditor sometimes checks two doors together, the counts are not comparable. Use the U chart with the area as the unit size.
- **Counting defectives instead of defects.** A door with 7 nibs is 7 defects, not 1.
- **Clustered defects.** If defects come in bursts (a single splatter creates ten spots), counts vary more than the Poisson model allows, and the C chart flags too many points. Count the burst as one event, or use a model that allows overdispersion.
- **Using the C chart when defects are very rare.** If most units have zero defects, the chart says little. Chart the time or units between defects with a [T chart](learn:t-chart-rare-events) or a [G chart](learn:g-chart).

## Frequently asked questions

### What is the difference between a C chart and a U chart?

The C chart plots the defect count per unit and needs units of the same size. The [U chart](learn:u-chart) plots defects per unit of size (per m², per 100 m, per board) and allows the inspected amount to vary from sample to sample.

### Why is the standard deviation √c̄?

The C chart assumes the defect count follows a Poisson distribution. For that distribution the variance equals the mean, so the standard deviation is the square root of the mean.

### How can I check whether my data follow a Poisson distribution?

Compare the variance of the counts with their mean; for Poisson data they should be similar. A [Poisson goodness-of-fit test](learn:poisson-goodness-of-fit-test) gives a formal check.

### Why is there no lower control limit?

Because c̄ − 3√c̄ is negative whenever c̄ is below 9. The lower limit is then set to zero, since a count cannot be negative.
