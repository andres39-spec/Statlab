---
title: Poisson capability analysis: defects per unit (DPU) explained
description: How to measure capability when you count defects: mean DPU with an exact confidence interval, a U chart and first-pass yield, with a soldering example.
slug: capability-poisson
category: capability
tools: stat.quality.capability.poisson
related: u-chart, c-chart, capability-binomial, sigma-level-ppm-dpmo, one-sample-poisson-rate-test, poisson-goodness-of-fit-test
updated: 2026-12-02
---

A **Poisson capability analysis** measures the capability of a process when you count defects rather than measure a dimension. A unit can have zero, one or several defects, and the analysis estimates the mean defects per unit (DPU), gives it a confidence interval, and checks with a U chart and a cumulative plot that the process was stable and that the estimate has settled. It is the counterpart, for counts, of a capability analysis for measurements.

## In plain words

When you count flaws, such as bad solder joints on a board, a unit can have none, one or several. A Poisson capability analysis judges how well such a process fits inside its goal: it works out the average number of flaws per unit, with a range for the true average, and turns it into shop-floor figures such as how many units come out with no flaw at all. It first checks that the flaw rate stayed steady from day to day and that enough data were collected for the running average to settle.

## When to use it

- You count flaws on each unit or each inspection area: solder defects per board, paint defects per car body, knots per square meter of fabric, errors per invoice.
- A unit with several defects counts more than a unit with one, so a defective/good split would lose information.
- Defects occur independently of each other at a steady average rate, which is what the Poisson distribution assumes. A [goodness-of-fit test for Poisson](learn:poisson-goodness-of-fit-test) checks this.
- If each unit is only good or bad, use [binomial capability](learn:capability-binomial).

## How it works

For k samples, where sample i covers nᵢ units (or area, or length) and contains cᵢ defects:

```formula
DPU = Σcᵢ / Σnᵢ
```

The exact confidence interval for the rate uses the chi-square distribution. With C = Σcᵢ total defects on N = Σnᵢ units, the 95% interval is:

```formula
lower = χ²₀.₀₂₅(2C) / (2N)
upper = χ²₀.₉₇₅(2C + 2) / (2N)
```

where χ²ₚ(ν) is the p quantile of the chi-square distribution with ν degrees of freedom.

Two useful conversions follow from the Poisson model:

- **First-pass yield**, the share of units with zero defects, is e^(−DPU).
- **DPMO**, defects per million opportunities, is DPU divided by the number of defect opportunities per unit, times 10⁶. Counting opportunities is a convention you must define and keep fixed; see [sigma level, PPM and DPMO](learn:sigma-level-ppm-dpmo).

A complete report adds a [U chart](learn:u-chart) of the defects per unit in each sample, to show stability, and a cumulative DPU plot, which should level off.

## Example

A wave-soldering line builds a controller board with 120 solder joints. Each day, an inspector examines 40 boards under magnification and counts all solder defects (bridges, insufficient fill, voids). The customer's goal is a DPU below 0.20. Twenty days:

| Day | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Defects | 8 | 5 | 4 | 8 | 7 | 6 | 8 | 7 | 4 | 8 |

| Day | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Defects | 6 | 5 | 5 | 5 | 9 | 5 | 9 | 3 | 10 | 5 |

There are 127 defects on 800 boards, so DPU = 127 / 800 = 0.159.

The U chart limits are DPU ± 3√(DPU/40): UCL = 0.348 and LCL = 0. The highest day is 10/40 = 0.250, so every day is within the limits.

```chart
{"type": "control", "title": "U chart of solder defects per board", "y": [0.2, 0.125, 0.1, 0.2, 0.175, 0.15, 0.2, 0.175, 0.1, 0.2, 0.15, 0.125, 0.125, 0.125, 0.225, 0.125, 0.225, 0.075, 0.25, 0.125], "center": 0.159, "ucl": 0.348, "lcl": 0, "xLabel": "Day", "yLabel": "Defects per board"}
```

The cumulative DPU starts at 0.200, dips to 0.142 by day 3 and stays between 0.15 and 0.17 from day 4 on:

```chart
{"type": "lines", "title": "Cumulative defects per board", "x": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20"], "series": [{"name": "Cumulative DPU", "y": [0.2, 0.1625, 0.1417, 0.1562, 0.16, 0.1583, 0.1643, 0.1656, 0.1583, 0.1625, 0.1614, 0.1583, 0.1558, 0.1536, 0.1583, 0.1562, 0.1603, 0.1556, 0.1605, 0.1588]}], "xLabel": "Day", "yLabel": "Defects per board"}
```

With C = 127 and N = 800, the chi-square quantiles give a 95% interval of 0.132 to 0.189 defects per board.

| Statistic | Estimate | 95% confidence interval |
| --- | --- | --- |
| DPU | 0.159 | 0.132 to 0.189 |
| First-pass yield, e^(−DPU) | 85.3% | 82.8% to 87.6% |
| DPMO (120 joints per board) | 1,323 | 1,103 to 1,574 |

## How to read the results

### In plain words

The boards averaged 0.159 defects each, 127 defects on 800 boards, and no day was unusual. Even the high end of the range for the true average, 0.189, is below the customer's goal of 0.20, so the line meets the goal. In shop-floor terms, about 85 boards in 100 come out with no solder defect and about 15 need touch-up. To do better, sort the defects by type and by location; usually a few joints cause most of them.

### The details

- **Stable process.** No day falls outside the U chart limits, so the DPU describes the line as it runs, not a mixture of good and bad days.
- **The goal is met.** The whole confidence interval (up to 0.189) lies below the goal of 0.20, so these data support the claim, not just the point estimate.
- **Yield tells the shop floor what it means.** About 85 boards in 100 pass with no solder defect; about 15 go to touch-up.
- **DPMO depends on the opportunity count.** Counting 120 joints per board gives 1,323 DPMO. Counting each joint as two opportunities (bridge and fill) would halve it without any change on the line, so always state the definition.
- **Next step.** Split the defects by type and by board location; a [Pareto chart](learn:pareto-chart) or a [concentration chart](learn:concentration-chart) usually shows that a few joints cause most of them.

## Common mistakes

- **Treating defectives as defects.** If you record only whether a board needed rework, you have binomial data, and the Poisson rate will be wrong.
- **Ignoring overdispersion.** When defects cluster (a bad solder pot setting affects a whole day), the counts vary more than Poisson predicts, many days fall outside the U chart limits, and the confidence interval is too narrow. A [Laney U′ chart](learn:laney-u-chart) and a goodness-of-fit test help diagnose this.
- **Comparing DPMO across plants with different opportunity counts.** Compare DPU for the same product instead.
- **Changing the unit size silently.** If some days inspect 40 boards and others 20, the U chart limits must vary with the sample size; using one fixed limit misjudges the small samples.

## Frequently asked questions

### What is the difference between DPU and PPM?

DPU counts defects per unit, and one unit can have several. PPM counts defective units per million. A DPU of 0.159 corresponds to a share of boards with at least one defect of 1 − e^(−0.159) = 14.7%, or 147,000 PPM defective.

### Can the area of each sample differ?

Yes. Use the area or length as nᵢ (for example, square meters of fabric). DPU then becomes defects per square meter, and the U chart limits vary with each sample's area.

### How many defects do I need for a good estimate?

The precision depends on the total count C, not on the number of units. With 127 defects the interval runs from about 17% below to 19% above the estimate; with 30 defects it would run from about 33% below to 43% above.

### Why use the chi-square distribution for a Poisson interval?

Because the Poisson cumulative probabilities can be written exactly in terms of the chi-square distribution. The formula above gives the exact interval without any normal approximation, which matters when the total count is small.
