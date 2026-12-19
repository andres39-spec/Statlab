---
title: T chart: time between rare events, not Hotelling's T²
description: How the T chart plots the time between rare events with exponential limits and a median center line, with a drill-breakage example from PCB drilling.
slug: t-chart-rare-events
category: control-charts
tools: stat.control-charts.rare-events.t
related: g-chart, c-chart, u-chart, t-squared-chart, special-cause-tests
updated: 2026-12-02
---

A **T chart** monitors rare events by plotting the time that passes between one event and the next: hours between machine breakdowns, days between lost-time injuries, hours between alarms on a line. The "T" stands for time. It is unrelated to the [Hotelling T² chart](learn:t-squared-chart), which monitors several correlated measurements at once. Each event adds one point; shorter times mean events are coming more often, longer times mean less often.

## In plain words

When problems are rare, such as a machine breakdown every few weeks, counting them per day gives a chart full of zeros. This chart plots instead the time between one event and the next, with lines marking how short or long that gap ordinarily gets. Shorter gaps mean the events are coming more often, longer gaps mean less often, like noticing that the smoke alarm, which used to go off monthly, now goes off weekly.

## When to use it

- Events are rare, so counting them per day or week on a [C chart](learn:c-chart) or [U chart](learn:u-chart) gives mostly zeros and an LCL of zero.
- You record when each event happens, so the time between events can be measured on a continuous scale.
- The exposure is roughly steady over time: the machine runs the same way, the unit has a similar workload.

If you count opportunities between events (procedures, units, batches) rather than time, use the [G chart](learn:g-chart). When events are common, a C or U chart is simpler.

## How it works

If events happen at random at a constant rate, the times between them follow an exponential distribution. Estimate its mean θ from a stable baseline as the average time between events, t̄. The rate is 1/θ.

The exponential distribution is strongly skewed, so the limits are its 0.135% and 99.865% points, the same tail areas as 3-sigma limits on a normal chart, and the center line is its median:

```formula
θ̂ = t̄
UCL = −θ̂ · ln(0.00135) = 6.6077 θ̂
CL  = θ̂ · ln 2 = 0.6931 θ̂
LCL = −θ̂ · ln(0.99865) = 0.001351 θ̂
```

The LCL is tiny: about a thousandth of the mean time. One short gap rarely crosses it, so an increase in the event rate usually shows up as a run of short times rather than a single point. With the center line at the median, each point has a 50% chance of falling below it, and Test 2 from the [tests for special causes](learn:special-cause-tests), 9 points in a row on one side, keeps its usual meaning. Around the mean, about 63% of exponential values fall below the line, so runs below the mean are common by chance.

Use Test 1 and Test 2:

- A point below the LCL, or nine in a row below the center line: events are more frequent.
- A point above the UCL, or nine in a row above the center line: events are rarer, a sign of improvement.

The other tests assume a symmetric distribution and are not used.

If the times are clearly not exponential, for example when events cluster after a restart, there are two common alternatives: fit a Weibull distribution and take its 0.135% and 99.865% points, or raise each time to the power 1/3.6, which makes exponential data close to normal, and use an [individuals chart](learn:individuals-chart) on the transformed values.

## Example

A printed circuit board shop drills vias with 0.25 mm carbide drills. A broken drill scraps the panel in the machine, so the shop logs the spindle run hours between breakages. The 20 breakages in the baseline period came after these intervals (hours):

| Breakages 1–5 | 6–10 | 11–15 | 16–20 |
| --- | --- | --- | --- |
| 37.1, 46.3, 22.0, 3.4, 37.2 | 71.4, 108.0, 52.8, 3.8, 11.9 | 56.6, 17.9, 47.9, 32.3, 100.8 | 4.1, 28.3, 87.3, 12.2, 63.7 |

- θ̂ = 845.0 / 20 = 42.25 hours, about 24 breakages per 1,000 run hours.
- UCL = 6.6077 × 42.25 = 279.2 hours.
- CL = 0.6931 × 42.25 = 29.3 hours.
- LCL = 0.001351 × 42.25 = 0.06 hours, about 3.4 minutes.

After breakage 22, maintenance replaced the spindle collet, which had been letting the drill run off-center. The next intervals were 214.4, 168.4 and 588.8 hours.

```chart
{"type": "control", "title": "T chart of run hours between drill breakages", "y": [37.1, 46.3, 22.0, 3.4, 37.2, 71.4, 108.0, 52.8, 3.8, 11.9, 56.6, 17.9, 47.9, 32.3, 100.8, 4.1, 28.3, 87.3, 12.2, 63.7, 38.8, 45.0, 214.4, 168.4, 588.8], "center": 29.3, "ucl": 279.2, "lcl": 0.06, "xLabel": "Breakage", "yLabel": "Hours since previous breakage"}
```

Breakage 25 came 588.8 hours after the one before, above the UCL of 279.2 hours: Test 1 signals an improvement. The shop did not have to wait for that breakage to know it: once the open interval passed 279.2 hours with no breakage, the gap was already beyond the limit. The three intervals since the collet change average 323.9 hours, against 42.25 before. The team made the collet check part of the weekly maintenance and planned to recompute the limits once enough new breakages had accumulated.

## How to read the results

### In plain words

Before the repair, a drill broke about every 42 run hours. After the spindle collet was replaced, the gaps grew to 214, 168 and then 589 hours, above the upper line of 279 hours: a gap that long would rarely come from luck alone, so the repair very probably helped. The shop did not need to wait for that breakage: once the time since the last one passed 279 hours, the signal was already there. On this chart short gaps are bad news and long gaps good news. Make the collet check part of routine maintenance, and work out new lines once enough breakages have built up under the new conditions.

### The details

- **Low points mean more events.** On a T chart, short times are bad news and long times are good news, the reverse of a C chart.
- **Watch the open interval.** The time since the last event keeps growing until the next one; if it passes the UCL, you already have a signal of improvement.
- **A run below the center line** is the usual sign of deterioration, because the LCL is so close to zero.
- **Recompute after a confirmed change**, using only the data from the new period.

## Common mistakes

- **Confusing it with the T² chart.** The [T² chart](learn:t-squared-chart) is for correlated measurements; the T chart is for times between events.
- **Using the mean as the center line.** Most exponential values fall below the mean, so runs below it mean nothing.
- **Measuring calendar time when the exposure varies.** If the machine sits idle on weekends, count run hours, not elapsed hours, or the times mix exposure with performance.
- **Ignoring clustering.** If events tend to come in bursts, the exponential model is wrong and the chart gives false signals. Check the fit, or use the Weibull or transformed-data approach.

## Frequently asked questions

### What does the T in T chart mean?

Time: the chart plots the time between events. It has nothing to do with Hotelling's T², which is a multivariate statistic.

### Is the T chart the same as the G chart?

They are close relatives. The [G chart](learn:g-chart) counts discrete opportunities between events and uses the geometric distribution; the T chart measures continuous time and uses the exponential distribution. Choose by what you can record.

### How do I convert the chart to an event rate?

The rate is 1/θ̂. In the example, 1/42.25 hours is 0.0237 breakages per hour, or about 24 per 1,000 run hours.

### Why not just use a C chart of breakages per week?

When most weeks have several events, a C chart works. When events come one every few weeks, it shows mostly zeros and cannot signal an increase until many weeks have passed. The T chart adds a point at every event, so it reacts as soon as the times change.
