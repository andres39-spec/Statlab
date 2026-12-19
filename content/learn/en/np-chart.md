---
title: NP chart: control chart for number of defectives
description: How an NP chart tracks the count of defective items in samples of constant size, the formulas for its limits, and a molding example with 25 shifts of 500 caps.
slug: np-chart
category: control-charts
tools: stat.control-charts.attributes.np
related: p-chart, c-chart, laney-p-chart, pareto-chart, special-cause-tests
updated: 2026-12-02
---

An **NP chart** plots the number of defective items found in each sample, when every sample has the same size. Each item is judged good or bad, and the chart shows whether the count of bad items stays within the range that chance alone would produce. It is the [P chart](learn:p-chart) in counts instead of proportions, which is often easier for people on the floor: "26 bad caps" means more to them than "0.052".

## In plain words

An NP chart plots how many bad items turn up in each sample, when every sample is the same size, such as 500 caps per shift. Each item is either good or bad, and the chart shows whether the count of bad ones stays within the range that chance alone would ordinarily give. A count outside that range says something changed in that period and is worth investigating.

## When to use it

- Items are classified as defective or not (pass/fail, go/no-go).
- Every sample has the same size: 500 caps per shift, 50 boards per lot, 100 forms per audit.
- You want a chart that operators can update by hand with a simple count.

If sample sizes vary by more than about 25%, use the [P chart](learn:p-chart). If you count defects, and one item can have several, use the [C chart](learn:c-chart) or the [U chart](learn:u-chart).

## How it works

With m samples of n items each, and xᵢ defectives in sample i:

```formula
p̄ = Σxᵢ / (m · n)
CL = n·p̄
UCL = n·p̄ + 3√( n·p̄(1 − p̄) )
LCL = max(0, n·p̄ − 3√( n·p̄(1 − p̄) ))
```

The limits come from the binomial distribution: a count of defectives out of n has mean np and standard deviation √(np(1 − p)). The ±3σ limits use the normal approximation, which is adequate when np̄ is at least about 5.

Because counts are whole numbers, a point is beyond a limit only if it is strictly above the UCL or strictly below the LCL. Use Tests 1 to 4 of the [tests for special causes](learn:special-cause-tests); the binomial distribution is skewed and discrete, so the zone tests do not keep their usual false-alarm rates.

## Example

A molding plant makes polypropylene closures for water bottles. Each shift, an inspector pulls 500 caps from the conveyor and counts those with any defect: short shots, flash, or a deformed thread. A cap with two defects still counts once. The counts for 25 shifts:

| Shifts 1–5 | 6–10 | 11–15 | 16–20 | 21–25 |
| --- | --- | --- | --- | --- |
| 8, 14, 8, 7, 13 | 7, 8, 7, 10, 15 | 10, 8, 15, 9, 8 | 26, 15, 14, 9, 7 | 10, 3, 11, 6, 7 |

The total is 255 defectives in 25 × 500 = 12,500 caps, so p̄ = 0.0204.

- CL = 500 × 0.0204 = 10.2 caps.
- σ = √(10.2 × 0.9796) = 3.161 caps.
- UCL = 10.2 + 3 × 3.161 = 19.68; LCL = 10.2 − 9.48 = 0.72.

```chart
{"type": "control", "title": "NP chart of defective caps", "y": [8, 14, 8, 7, 13, 7, 8, 7, 10, 15, 10, 8, 15, 9, 8, 26, 15, 14, 9, 7, 10, 3, 11, 6, 7], "center": 10.2, "ucl": 19.68, "lcl": 0.72, "xLabel": "Shift", "yLabel": "Defective caps per 500"}
```

Shift 16, with 26 defective caps, is above the upper limit; every other shift is within the limits. Shift 16 was the first after a weekend shutdown, and the mold had been started before it reached its working temperature, which caused short shots. The startup instruction now requires a mold temperature check. Without shift 16, p̄ = 229/12,000 = 0.0191, the center line is 9.54, and the limits become 0.36 to 18.72.

Note the lower limit. Since it is above zero, a shift with no defective caps at all would fall below it. That would deserve a look: a real improvement, or a lapse in inspection.

## How to read the results

### In plain words

Shift 16, with 26 bad caps, is above the upper line; every other shift is within the ordinary range of about 1 to 20. Shift 16 was the first after a weekend shutdown, and the mold had been started before it was warm, which caused short shots; the startup instruction now requires a temperature check. Without shift 16, the process makes about 2% bad caps, about 10 per 500, and that rate is built into how the process runs: only a change to the process will lower it. A chart of defect types sorted by count is a good next step.

### The details

- **A count above the UCL** is more defectives than the process normally produces. Find what was different in that sample's period.
- **A count below the LCL** is unusually good. Confirm that the inspection was done the usual way before celebrating.
- **Points scattered within the limits** mean the defective rate is stable. About 2% of caps are defective because of how the process is designed and run, and only a change to the process will lower that rate. A [Pareto chart](learn:pareto-chart) of defect types is a good next step.
- **A run of 9 on one side** means the rate itself has shifted, even if no point leaves the limits.

## Common mistakes

- **Using the NP chart with varying sample sizes.** The center line and limits assume a constant n. Use the P chart instead.
- **Counting defects instead of defective items.** If a cap with two defects is counted twice, the data are defects, which follow a different distribution.
- **Samples too small to see anything.** With n·p̄ below about 1, most samples show zero defectives and the chart can hardly signal. Increase n, or chart the time or count between defectives with a [G chart](learn:g-chart).
- **Reacting to every high point within the limits.** Chasing common-cause variation makes a process worse, not better.

## Frequently asked questions

### When should I use an NP chart instead of a P chart?

Use the NP chart when the sample size is constant and you want people to read counts directly. Use the P chart when sample sizes vary. With a constant sample size, both charts show exactly the same pattern.

### What is a defective, as opposed to a defect?

A defective is an item that fails, whatever the number of problems it has. A defect is a single problem, so one item can have several defects. NP and P charts count defectives; C and U charts count defects.

### Why do my limits have decimals when counts are whole numbers?

The limits are computed values, not counts. A count is out of control only if it is strictly beyond the limit, so with UCL = 19.68, a count of 20 or more signals.

### How many samples do I need to set the limits?

Twenty to twenty-five samples is the usual starting point. The more defectives they contain in total, the more stable the estimate of p̄ and the limits.
