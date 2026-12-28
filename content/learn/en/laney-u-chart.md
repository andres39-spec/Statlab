---
title: Laney U′ chart: defects-per-unit limits for large samples
description: How the Laney U′ chart corrects U chart limits that are too narrow for large samples, using σ_z from the moving range of z-scores, with a bottling-line example.
slug: laney-u-chart
category: control-charts
tools: stat.control-charts.attributes.laney-u
related: u-chart, laney-p-chart, c-chart, individuals-chart, poisson-goodness-of-fit-test
updated: 2026-12-02
---

A **Laney U′ chart** (read "U prime") is a U chart for defects per unit whose limits account for overdispersion, the extra variation in the true defect rate from one sample to the next. When each sample covers a very large amount of product, the Poisson-based limits of an ordinary [U chart](learn:u-chart) become so narrow that ordinary day-to-day changes look like special causes. The U′ chart measures that extra variation with an individuals chart of the z-scores and widens the limits to match. It is the defects-per-unit counterpart of the [Laney P′ chart](learn:laney-p-chart).

## In plain words

A chart of defects per unit, such as label defects per thousand bottles, normally sets its lines from counting chance alone. When each day covers tens of thousands of bottles those lines become very narrow, and ordinary changes in conditions from day to day look like alarms. The Laney chart measures how much the daily rates really vary and widens the lines to match, so only days that are unusual even by that standard stand out.

## When to use it

- You chart defects per unit (per 1,000 bottles, per km of cable, per 100 invoices) with large samples, so expected counts per sample are in the dozens or hundreds.
- Your U chart shows many points outside the limits, above and below, and most of them have no identifiable cause.
- A [Poisson goodness-of-fit test](learn:poisson-goodness-of-fit-test) or a simple comparison of variance and mean suggests the counts vary more than the Poisson model allows.

With small samples (a few defects per point), the U chart usually works as it is, and the U′ chart gives almost the same limits.

## How it works

Start from the U chart: uᵢ = cᵢ/nᵢ, ū = Σcᵢ/Σnᵢ, and the Poisson standard deviation σ_uᵢ = √(ū/nᵢ).

1. Standardize each rate: zᵢ = (uᵢ − ū) / σ_uᵢ.
2. Compute the moving ranges of the z-scores and their average, then:

```formula
σ_z = MR̄_z / 1.128
```

3. Widen each sample's limits by σ_z:

```formula
UCLᵢ = ū + 3 σ_uᵢ σ_z    CL = ū    LCLᵢ = max(0, ū − 3 σ_uᵢ σ_z)
```

σ_z is the ratio of the actual sample-to-sample variation to what the Poisson model predicts. With σ_z = 1, the U′ chart is the U chart. Larger σ_z means larger between-sample variation, which the limits now include.

Use the same tests as the U chart, Tests 1 to 4 of the [tests for special causes](learn:special-cause-tests).

## Example

A juice bottling line uses a camera to reject bottles with label defects: skewed or wrinkled labels, glue smears, missing labels. Production varies from about 39,000 to 62,000 bottles a day, so the quality engineer charts defects per 1,000 bottles. Twenty days (n in thousands of bottles, c in defects):

| Day | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| n | 61 | 55 | 55 | 58 | 44 | 46 | 43 | 39 | 49 | 52 |
| c | 144 | 211 | 173 | 127 | 135 | 160 | 140 | 139 | 161 | 212 |

| Day | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| n | 62 | 41 | 62 | 55 | 49 | 46 | 55 | 49 | 44 | 62 |
| c | 222 | 239 | 142 | 118 | 129 | 126 | 188 | 125 | 125 | 162 |

ū = 3,178 / 1,027 = 3.094 defects per 1,000 bottles. For day 1, σ_u1 = √(3.094/61) = 0.225, so the U chart limits are 3.094 ± 0.676, from 2.42 to 3.77.

```chart
{"type": "control", "title": "U chart of label defects per 1,000 bottles", "y": [2.36, 3.84, 3.15, 2.19, 3.07, 3.48, 3.26, 3.56, 3.29, 4.08, 3.58, 5.83, 2.29, 2.15, 2.63, 2.74, 3.42, 2.55, 2.84, 2.61], "center": 3.094, "ucl": [3.77, 3.81, 3.81, 3.79, 3.89, 3.87, 3.9, 3.94, 3.85, 3.83, 3.76, 3.92, 3.76, 3.81, 3.85, 3.87, 3.81, 3.85, 3.89, 3.76], "lcl": [2.42, 2.38, 2.38, 2.4, 2.3, 2.32, 2.29, 2.25, 2.34, 2.36, 2.42, 2.27, 2.42, 2.38, 2.34, 2.32, 2.38, 2.34, 2.3, 2.42], "xLabel": "Day", "yLabel": "Defects per 1,000 bottles"}
```

The U chart flags 7 of 20 days: 2, 10 and 12 above, and 1, 4, 13 and 14 below. The z-scores' moving ranges average MR̄_z = 3.149, so σ_z = 3.149 / 1.1284 = 2.79: the daily rates vary almost three times as much as Poisson counting alone explains. With the U′ adjustment, day 1's limits become 3.094 ± 3 × 0.225 × 2.79, from 1.21 to 4.98.

```chart
{"type": "control", "title": "Laney U′ chart of label defects per 1,000 bottles", "y": [2.36, 3.84, 3.15, 2.19, 3.07, 3.48, 3.26, 3.56, 3.29, 4.08, 3.58, 5.83, 2.29, 2.15, 2.63, 2.74, 3.42, 2.55, 2.84, 2.61], "center": 3.094, "ucl": [4.98, 5.08, 5.08, 5.03, 5.31, 5.27, 5.34, 5.45, 5.2, 5.14, 4.96, 5.39, 4.96, 5.08, 5.2, 5.27, 5.08, 5.2, 5.31, 4.96], "lcl": [1.21, 1.11, 1.11, 1.16, 0.87, 0.92, 0.85, 0.74, 0.99, 1.05, 1.22, 0.79, 1.22, 1.11, 0.99, 0.92, 1.11, 0.99, 0.87, 1.22], "xLabel": "Day", "yLabel": "Defects per 1,000 bottles"}
```

Only day 12 stays outside: 239 defects in 41,000 bottles, a rate of 5.83 against a U′ upper limit of 5.39. That day the labeler's glue heater controller failed and the glue ran cold, smearing labels. The other six days were part of the routine variation, which comes from bottle and label lot changes, line speeds and product mix. After the repair, day 12 is dropped from the baseline: ū = 2.981 and σ_z = 2.21.

## How to read the results

### In plain words

The ordinary chart flagged 7 of the 20 days, but the daily rates vary almost three times more than counting chance alone explains. With the lines widened to match, only day 12 stays outside, at 5.8 defects per thousand bottles: the day the glue heater failed and the glue ran cold. The other six days were part of the routine variation that comes from changes of bottle and label lots, line speed and product. After the repair, set new lines without day 12. The large day-to-day variation is itself worth a project: finding which conditions raise the defect rate would lower it every day.

### The details

- **Check σ_z first.** Near 1, the Poisson model fits and the U chart is fine. Well above 1, the U′ chart gives the honest limits.
- **Points outside the U′ limits** are unusual even after allowing for routine day-to-day variation, so investigate them.
- **A large σ_z is information in itself.** It says the defect rate depends on conditions that change from day to day. Finding those conditions is an improvement project, not a firefight.
- **Limits still vary with nᵢ**, because the Poisson part of the variation still depends on the amount inspected.
- **What StatLab prints.** Stat › Control Charts › Attributes charts › Laney U′ chart, with the defects as the counts and the thousands of bottles as the subgroup sizes in a column, gives ū 3.0945, MR̄_z 3.149 and σ_z 2.79, the limits of day 1 from 1.21 to 4.98, and day 12 alone past its upper limit of 5.39. Without day 12 it gives ū 2.981 and σ_z 2.21.

## Common mistakes

- **Shrugging off a large σ_z.** Wide limits are honest, not good. A rate that moves by a factor of two between days costs money.
- **Keeping special causes in the baseline.** They inflate MR̄_z. Remove days with known causes and recompute, as in the example.
- **Charting in any order other than time.** The moving range assumes consecutive samples.
- **Mixing very different products in one chart.** If two products have different defect rates, alternating them inflates σ_z. Chart them separately, or use a [Z-MR chart](learn:z-mr-chart) style standardization.

## Frequently asked questions

### When is a Laney U′ chart better than a U chart?

When samples are large and the counts vary more than the Poisson model predicts. A quick check is the U chart itself: if a third of the points are outside the limits, on both sides, and causes cannot be found, overdispersion is likely.

### What does σ_z = 2.79 mean?

The standardized rates vary 2.79 times more than they would if each day's defects were only Poisson noise around one fixed rate. The U′ limits are 2.79 times further from the center line than the U chart limits.

### Is the Laney U′ chart the same as an individuals chart of the rates?

Not quite. An [individuals chart](learn:individuals-chart) of uᵢ ignores the sample sizes. The U′ chart keeps the Poisson part, so small samples still get wider limits, and multiplies it by σ_z for the between-sample part.
