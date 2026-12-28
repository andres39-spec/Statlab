---
title: Chunky data: when measurements are too coarse for SPC
description: How to tell when a measurement increment is too large for a control chart, with Wheeler's range chart rule, a worked example and what to do about it.
slug: chunky-data-check
category: quality-tools
tools: stat.quality.chunky-data
related: i-mr-chart, r-chart, xbar-r-chart, measurement-system-analysis-explained, gage-rr-crossed, run-chart
updated: 2026-12-03
---

**Chunky data** are measurements recorded in steps that are too large compared with the variation of the process. When most readings land on two or three values, a control chart's limits come out too tight, and the chart flags points that are perfectly normal. The **chunky-data check** compares the measurement increment with the range chart and tells you whether the data can support control limits at all.

## In plain words

If you measure to the nearest centimeter something that only varies by millimeters, most readings come out the same and the small, normal differences vanish. Data recorded in steps that are too coarse for the process are called chunky. On a control chart, which plots values in time order, they draw the warning lines too tight, so normal parts set off false alarms. The chunky-data check compares the recording step with the process's own variation and tells you whether the readings are fine enough for a chart at all.

## When to use it

- Before you trust the limits of any [I-MR chart](learn:i-mr-chart), [Xbar-R chart](learn:xbar-r-chart) or capability study.
- When a worksheet column shows only a handful of distinct values, or many identical readings in a row.
- When a control chart keeps flagging points and nobody can find a cause.
- When you are choosing a gage for a new characteristic and want to know whether its resolution is enough.

## How it works

Chunky data come from a gage that reads in large steps or from rounding when values are written down. Either way, the problem shows up on the range chart, because ranges can only take whole multiples of the measurement increment: 0, one increment, two increments and so on.

The rule used here follows Donald Wheeler's chunky-data rule:

1. Find the **measurement increment**, the smallest step between recorded values.
2. List the values a range can take: 0, 1 increment, 2 increments, and so on.
3. Count how many of these possible values lie within the limits of the range chart (or moving range chart), counting zero. Up to subgroups of 6 the lower limit is zero; from 7 on it is above zero, and the count starts there.
4. With moving ranges, or subgroups of 2, the data are chunky if **three or fewer** possible values lie within the limits, and four is the borderline. With subgroups of 3 or more, they are chunky if **four or fewer** do, and five is the borderline.

For moving ranges of two, the upper range limit is 3.267 MR̄, and the process standard deviation is estimated as σ̂ = MR̄ / 1.128. So the limit sits at about 3.7σ̂, and the rule flags data whose increment is larger than about 1.2σ̂. In plain terms: if the gage steps are bigger than the short-term standard deviation of the process, the chart cannot see the process.

```formula
Possible range values = number of k = 0, 1, 2, … with LCL(R) ≤ k × increment ≤ UCL(R)
```

## Example

A grinding cell finishes pins to a diameter of 12.000 mm. The operator checks one pin every 15 minutes with a snap gage graduated in 0.01 mm and writes the reading on an I-MR chart. These are 20 readings:

| Pins 1–5 | Pins 6–10 | Pins 11–15 | Pins 16–20 |
| --- | --- | --- | --- |
| 12.00 | 12.00 | 12.00 | 12.00 |
| 12.00 | 12.00 | 12.00 | 12.00 |
| 12.00 | 12.00 | 12.00 | 12.02 |
| 12.01 | 12.00 | 12.00 | 12.00 |
| 12.00 | 12.01 | 12.00 | 12.00 |

The I-MR calculations give a mean of 12.0020 mm, MR̄ = 0.00421 mm and σ̂ = 0.00421 / 1.128 = 0.00373 mm. The individuals limits are 11.9908 and 12.0132 mm, and the upper moving range limit is 3.267 × 0.00421 = 0.0138 mm.

```chart
{"type": "control", "title": "Individuals chart from the 0.01 mm snap gage", "y": [12.00, 12.00, 12.00, 12.01, 12.00, 12.00, 12.00, 12.00, 12.00, 12.01, 12.00, 12.00, 12.00, 12.00, 12.00, 12.00, 12.00, 12.02, 12.00, 12.00], "center": 12.002, "ucl": 12.0132, "lcl": 11.9908, "xLabel": "Pin", "yLabel": "Diameter (mm)"}
```

Pin 18 is above the upper limit, and the two moving ranges around it (0.02 mm) are above the moving range limit. The operator stops the grinder, checks the wheel and the coolant, and finds nothing.

**The check.** The increment is 0.01 mm. The possible moving ranges are 0, 0.01, 0.02 mm and so on. Only two of them, 0 and 0.01 mm, lie within the limits, which run from zero to 0.0138 mm. Three or fewer means chunky data, and two is below even that: the data are severely chunky. Another sign: 13 of the 19 moving ranges are exactly zero.

The quality engineer measures the same 20 pins again with a digital gage that reads to 0.001 mm:

| Pins 1–5 | Pins 6–10 | Pins 11–15 | Pins 16–20 |
| --- | --- | --- | --- |
| 12.003 | 12.001 | 12.002 | 11.999 |
| 11.998 | 12.004 | 11.995 | 12.002 |
| 12.002 | 11.996 | 12.001 | 12.016 |
| 12.008 | 12.003 | 12.004 | 12.000 |
| 11.997 | 12.012 | 12.003 | 12.004 |

Now the mean is 12.0025 mm, MR̄ = 0.00658 mm, σ̂ = 0.00583 mm, the limits are 11.9850 and 12.0200 mm, and the upper moving range limit is 0.0215 mm. That leaves 22 possible range values (0 to 0.021 mm) within the limits, far more than three.

```chart
{"type": "control", "title": "Individuals chart from the 0.001 mm digital gage", "y": [12.003, 11.998, 12.002, 12.008, 11.997, 12.001, 12.004, 11.996, 12.003, 12.012, 12.002, 11.995, 12.001, 12.004, 12.003, 11.999, 12.002, 12.016, 12.000, 12.004], "center": 12.0025, "ucl": 12.02, "lcl": 11.985, "xLabel": "Pin", "yLabel": "Diameter (mm)"}
```

All 20 pins are inside the limits. Pin 18 was the largest pin, but not a signal.

Wheeler shows the same effect with 27 subgroups of 5 rheostat knob measurements in his article "What is Chunky Data?". Recorded to 0.001 inch, 19 possible ranges lie within the range chart's limits, and the average and range chart shows a process in control. Rounded to 0.01 inch, the upper range limit falls to 0.0102 inch, only 2 possible ranges (0 and 0.01) lie within it, and the chart now shows 4 averages and 2 ranges outside their limits. The parts did not change; the chart lost its view of them.

## How to read the results

### In plain words

With the gage reading to 0.01 mm, 13 of the 19 jumps between neighboring pins were exactly zero, and pin 18 looked like an alarm, though nothing was wrong with the grinder. Measured again to 0.001 mm, the same 20 pins all fall within the chart's ordinary range, and pin 18 is simply the largest pin. A step of 0.01 mm was about 1.7 times the process's typical variation, too coarse for a chart. Fix the measurement, not the warning lines: use a finer gage, or record every digit it gives.

### The details

- **Chunky data make limits too tight.** Rounding to 0.01 mm turned most small differences into zero, so MR̄ shrank from 0.00658 to 0.00421 mm and the limits moved in. A normal pin then looked like a special cause.
- **Compare the increment with σ̂.** Here the increment (0.01 mm) is about 1.7 times the process standard deviation measured with the fine gage (0.00583 mm). That is too coarse for a control chart.
- **The check is about the chart, not the parts.** The pins were fine all along. What changed is how well the measurements describe them.
- **Fix the measurement, not the limits.** Widening the limits by hand or ignoring signals only hides the problem. Use a gage with finer resolution, or record every digit the gage already gives.

## Common mistakes

- **Rounding when recording.** Many gages read finer than the numbers people write down. Rounding at the clipboard is the most common source of chunky data.
- **Judging resolution against the tolerance only.** A gage can be fine for accepting parts against a wide tolerance and still too coarse to chart a capable process, whose variation is much smaller than the tolerance.
- **Chasing false alarms.** When a chart signals often and no cause is ever found, run this check before you stop the line again.
- **Assuming more data will help.** More chunky readings do not add resolution. The limits stay too tight however many points you collect.

## Frequently asked questions

### What does "chunky data" mean?

Data whose recorded values move in steps that are large compared with the process variation, so the readings pile up on a few values. The term comes from Donald Wheeler's writing on process behavior charts.

### How fine should the measurement increment be?

For charting, the increment should be smaller than the short-term standard deviation of the process, and preferably much smaller. A common guideline in measurement system work is that the resolution should be no more than one-tenth of the process spread (about 6σ). For the full picture of measurement error, run a [measurement system analysis](learn:measurement-system-analysis-explained).

### Does chunky data affect capability indices?

Yes, but less directly. Cp and Cpk based on within-subgroup sigma use the same ranges as the chart, so chunky data distort them too. The overall standard deviation is less affected, but a histogram of chunky data shows tall spikes with gaps between them.

### Can I fix chunky data after the fact?

Not really. The lost digits cannot be recovered. You can re-measure retained parts with a finer gage, as in the example, and change the data collection so it records full resolution from now on.
