---
title: Binomial capability analysis: percent defective and process Z
description: How to measure capability for pass/fail data: percent defective with a confidence interval, PPM and process Z, with a worked 20-day inspection example.
slug: capability-binomial
category: capability
tools: stat.quality.capability.binomial
related: p-chart, capability-poisson, sigma-level-ppm-dpmo, one-proportion-test, np-chart
updated: 2026-12-02
---

A **binomial capability analysis** measures the capability of a process whose output is judged pass or fail. Each unit is either defective or not, and the analysis estimates the proportion defective, gives it a confidence interval, and converts it to parts per million and a process Z value. It also checks, with a P chart and a cumulative plot, that the process was stable and that you collected enough data for the estimate to settle.

## In plain words

When each part is judged simply good or bad, capability means how small a share of bad parts the process makes, how often it keeps parts inside the specification. A binomial capability analysis adds up the bad parts over many days and gives the share of bad parts with a range for the true share. It first checks two things: that the share stayed steady from day to day, and that enough days were collected for the running total to settle.

## When to use it

- Inspection records units as good or defective: visual checks, go/no-go gages, leak tests, functional tests.
- You want a baseline defect rate for a project, or a comparison with a goal such as "below 1% defective".
- Each sample has a known number of units inspected, and units are independent (one defective does not make the next one more likely).
- When you count defects per unit rather than defective units (several scratches can occur on one panel), use [Poisson capability](learn:capability-poisson) instead.

## How it works

For k samples with nᵢ units inspected and dᵢ defectives in sample i:

```formula
p̄ = Σdᵢ / Σnᵢ
PPM defective = p̄ × 1,000,000
Process Z = Φ⁻¹(1 − p̄)
```

Process Z (sometimes called the benchmark Z) is the distance, in standard deviations, from the mean of a normal process to a single specification limit that would produce the same fraction defective. Dividing it by 3 gives an equivalent Ppk, which some reports use to put attribute and variable characteristics on one scale.

The confidence interval for p̄ comes from the binomial distribution. This article uses the exact (Clopper-Pearson) interval on the total count. The interval's limits translate directly into limits for PPM and Z.

A good binomial capability report also shows:

- a [P chart](learn:p-chart) of the proportion defective per sample, because the estimate only predicts the future if the process is stable;
- a **cumulative % defective** plot, which should flatten out as samples accumulate; if it is still moving, you need more data;
- a plot of % defective against sample size, to check that large and small samples behave alike.

## Example

A molding line makes plastic closures. Each day an inspector checks 250 closures from the line for short shots, flash and color streaks, and counts the defective ones. Twenty days:

| Day | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Defectives | 3 | 6 | 1 | 6 | 2 | 3 | 5 | 2 | 3 | 0 |

| Day | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Defectives | 4 | 3 | 2 | 4 | 2 | 3 | 1 | 2 | 2 | 2 |

In total, 56 of 5,000 closures were defective: p̄ = 56 / 5,000 = 0.0112, or 1.12%.

The P chart limits are p̄ ± 3√(p̄(1 − p̄)/250): UCL = 3.12% and LCL = 0 (the lower value would be negative). The highest day is 2.4%, so all days are within the limits.

```chart
{"type": "control", "title": "P chart of closures, percent defective", "y": [1.2, 2.4, 0.4, 2.4, 0.8, 1.2, 2.0, 0.8, 1.2, 0.0, 1.6, 1.2, 0.8, 1.6, 0.8, 1.2, 0.4, 0.8, 0.8, 0.8], "center": 1.12, "ucl": 3.12, "lcl": 0, "xLabel": "Day", "yLabel": "Defective (%)"}
```

The cumulative percent defective swings at first (1.8% after two days), then settles between about 1.1% and 1.3% from day 10 on:

```chart
{"type": "lines", "title": "Cumulative percent defective", "x": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20"], "series": [{"name": "Cumulative % defective", "y": [1.2, 1.8, 1.333, 1.6, 1.44, 1.4, 1.486, 1.4, 1.378, 1.24, 1.273, 1.267, 1.231, 1.257, 1.227, 1.225, 1.176, 1.156, 1.137, 1.12]}], "xLabel": "Day", "yLabel": "Defective (%)"}
```

| Statistic | Estimate | 95% confidence interval |
| --- | --- | --- |
| % defective | 1.12% | 0.85% to 1.45% |
| PPM defective | 11,200 | 8,471 to 14,520 |
| Process Z | 2.28 | 2.18 to 2.39 |

## How to read the results

### In plain words

Over 20 days, 56 of 5,000 closures were bad, a rate of 1.12%. No day was unusually bad, and the running total settled after about ten days, so 1.12% is a fair picture of the line. The true rate could still be anywhere from about 0.85% to 1.45%, so these data cannot show that the line meets a goal of under 1%. To lower the rate, sort the defects by type and start with the most common.

### The details

- **Stable first.** The P chart shows no points outside the limits, so 1.12% is a fair description of what this line does day to day, not an average of good and bad periods.
- **Enough data.** The cumulative curve has leveled off, so more days would refine the estimate but probably not change it much.
- **The interval matters.** With 5,000 units the true rate could be anywhere from 0.85% to 1.45%. If the goal is "below 1%", these data cannot confirm it, even though some days look good.
- **Z puts it on a familiar scale.** A process Z of 2.28 corresponds to an equivalent Ppk of 0.76. A capable variable process at Ppk 1.33 has a Z of 4 and about 32 PPM beyond one limit. See [sigma level, PPM and DPMO](learn:sigma-level-ppm-dpmo) for conversions, including the 1.5σ shift convention.
- **Next step.** A [Pareto chart](learn:pareto-chart) of the defect types (short shot, flash, streaks) shows where to start reducing the rate.

## Common mistakes

- **Using it for defects instead of defectives.** If you count every scratch, a panel can have several; that is Poisson data.
- **Ignoring the sample size.** Twenty samples of 250 give an interval about ±0.3 percentage points wide. Low defect rates need large totals: to see a rate of 0.1% with any confidence you need tens of thousands of units.
- **Reporting Z without the stability check.** A process Z computed across a period with special causes describes none of it.
- **Mixing inspection methods.** A change in inspector, lighting or acceptance criteria changes the measured rate. Check agreement first with an [attribute agreement analysis](learn:attribute-agreement-analysis).

## Frequently asked questions

### What is the difference between binomial and Poisson capability?

Binomial capability counts defective units, each either good or bad, out of a known number inspected. Poisson capability counts defects, which can occur several times on one unit or along a length or area.

### Why is the lower control limit zero?

Because p̄ − 3√(p̄(1 − p̄)/n) is negative for this p̄ and n, and a proportion cannot be negative. With a zero lower limit, an unusually good day cannot show up as a signal.

### How do I compare the result with a target?

Look at the confidence interval. If the whole interval is below the target, the data show the target is met. For a formal test, use the [1-proportion test](learn:one-proportion-test).

### Can I compute a Cpk from attribute data?

Not directly, since there are no measurements or specification limits. The equivalent Ppk, process Z divided by 3, is the closest comparison, and it assumes that a normal process with that fraction defective is a fair comparison.
