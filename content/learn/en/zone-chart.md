---
title: Zone chart: scoring points to detect process shifts
description: How a zone control chart scores each subgroup mean by its zone and signals when the running score reaches 8, with a bakery example worked point by point.
slug: zone-chart
category: control-charts
tools: stat.control-charts.subgroups.zone
related: xbar-r-chart, special-cause-tests, cusum-chart, ewma-chart, control-charts-explained
updated: 2026-12-02
---

A **zone chart** is a control chart for subgroup means that replaces the usual list of run rules with a single scoring system. The area around the center line is split into zones 1σ wide; each point earns a score depending on its zone, the scores add up while points stay on the same side of the center line, and the chart signals when the running total reaches 8. It packs several [tests for special causes](learn:special-cause-tests) into one number that operators can follow without memorizing rules.

## In plain words

Most charts of group averages come with a list of rules to remember about patterns. A zone chart replaces them with one score. The area around the center line is divided into bands; a point in a band farther out earns more points, the points add up while the averages stay on the same side of the center, and the total starts over when they cross to the other side. When the total reaches 8, something has probably changed. It works like penalty points on a driving license: one big offense or several small ones in a row add up to the same warning.

## When to use it

- You chart subgroup means, as on an [Xbar-R chart](learn:xbar-r-chart), and want to catch moderate shifts sooner than Test 1 alone would.
- The people reading the chart are better served by one simple rule ("a score of 8 means stop and look") than by eight tests.
- You want something between a plain Shewhart chart and a time-weighted chart such as [CUSUM](learn:cusum-chart) or [EWMA](learn:ewma-chart), which are more sensitive to small sustained shifts but harder to explain.

## How it works

Compute the center line and σ for the plotted means exactly as on the Xbar chart. With R̄ and subgroup size n, the standard error of the means is σ̂_x̄ = A₂R̄/3. Then:

1. Mark four zones on each side of the center line: zone 1 within 1σ̂_x̄, zone 2 from 1 to 2σ̂_x̄, zone 3 from 2 to 3σ̂_x̄, and zone 4 beyond 3σ̂_x̄.
2. Give each point the weight of its zone. The common weights are 0, 2, 4 and 8 for zones 1 to 4. Some versions score zone 1 as 1, so that a long run on one side also signals.
3. Add the weight to a running score as long as consecutive points stay on the same side of the center line. When a point falls on the other side, the score restarts at that point's own weight.
4. Signal when the score reaches 8 or more. After a signal, the score starts again from zero at the next point.

With weights 0, 2, 4, 8, the chart signals for one point beyond 3σ (like Test 1), two points in zone 3 on the same side before the center line is crossed (close to Test 5), four points in zone 2 (close to Test 6), or combinations such as one zone 3 point and two zone 2 points. The zone chart takes the place of the eight tests; do not apply both, or you multiply the false alarms.

## Example

A bakery's divider cuts dough for 500 g loaves. Every 20 minutes a supervisor weighs 4 baked loaves. From 20 subgroups, x̄̄ = 501.725 g and R̄ = 12.0 g. With n = 4, A₂ = 0.729, so σ̂_x̄ = 0.729 × 12.0 / 3 = 2.916 g. The zone boundaries are:

| | Lower side (g) | Upper side (g) |
| --- | --- | --- |
| 1σ | 498.81 | 504.64 |
| 2σ | 495.89 | 507.56 |
| 3σ (control limits) | 492.98 | 510.47 |

The last eight subgroups, scored:

| Subgroup | Mean (g) | Side | Zone | Weight | Running score |
| --- | --- | --- | --- | --- | --- |
| 13 | 499.00 | below | 1 | 0 | 0 |
| 14 | 496.50 | below | 2 | 2 | 2 |
| 15 | 509.25 | above | 3 | 4 | 4 |
| 16 | 503.25 | above | 1 | 0 | 4 |
| 17 | 503.50 | above | 1 | 0 | 4 |
| 18 | 503.25 | above | 1 | 0 | 4 |
| 19 | 505.75 | above | 2 | 2 | 6 |
| 20 | 506.25 | above | 2 | 2 | 8 |

```chart
{"type": "control", "title": "Xbar chart of loaf weight", "y": [501.25, 501.75, 500.5, 499.0, 499.25, 501.0, 498.0, 500.5, 499.5, 505.25, 498.25, 503.5, 499.0, 496.5, 509.25, 503.25, 503.5, 503.25, 505.75, 506.25], "center": 501.73, "ucl": 510.47, "lcl": 492.98, "xLabel": "Subgroup", "yLabel": "Mean weight (g)"}
```

```chart
{"type": "bar", "title": "Cumulative zone score", "categories": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20"], "values": [0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 0, 0, 2, 4, 4, 4, 4, 6, 8], "lines": [{"value": 8, "label": "Signal = 8"}], "yLabel": "Cumulative score"}
```

No mean leaves the control limits, and none of the eight standard tests has fired by subgroup 20: subgroup 15 is the only point beyond 2σ, and only six points in a row sit above the center line. The zone score, however, reaches 8 at subgroup 20. The production log shows that a new flour lot, which absorbs more water, came into use just before subgroup 15. The loaves were running about 5 g heavier than before; the divider setting was adjusted.

## How to read the results

### In plain words

No loaf average left the ordinary range, and none of the usual pattern rules had fired by subgroup 20, the 20th small group of loaves measured together. Yet the score climbed: 4 points for subgroup 15's average of 509.25 g, far above center, then 2 more each for subgroups 19 and 20 in the second band, reaching 8 at subgroup 20, about 4.5 g above the center line. The production log showed a new flour lot, which absorbs more water, in use since just before subgroup 15, and the loaves were about 5 g heavier. Adjust the divider, and keep a chart of the spread beside this one, since the zone chart watches only the average.

### The details

- **A score of 8 or more** is the signal. Look at the points that built it: one far point, or several moderate ones on the same side.
- **Scores that build slowly** in zone 2 point to a sustained shift of about 1 to 2σ̂_x̄.
- **A score that keeps resetting** means points cross the center line often, which is what a stable process does.
- **Check the spread separately.** The zone chart watches the mean only; keep an [R chart](learn:r-chart) or [S chart](learn:s-chart) alongside it.
- **What StatLab prints.** Stat › Control Charts › Variables charts for subgroups › Zone chart, with subgroups of 4 and σ by Rbar, centers the chart at 501.725 with zone 4 beyond 492.98 and 510.47, and the cumulative score reaches 8 at subgroup 20, its first signal.

## Common mistakes

- **Using the zone chart and the eight tests together.** Each adds false alarms; choose one system.
- **Changing weights after the fact.** Pick the weights before you start and keep them, or the chart's false-alarm rate is unknown.
- **Forgetting to reset after a signal.** Carrying the score forward makes the next signal come too soon.
- **Estimating σ from all values together.** As on any Xbar chart, σ must be the within-subgroup estimate, or the zones are too wide.

## Frequently asked questions

### What are the zones on a zone chart?

They are bands 1σ̂_x̄ wide on each side of the center line: within 1σ, 1 to 2σ, 2 to 3σ and beyond 3σ. They are the same zones the run rules use (often called C, B and A on other charts).

### Why does the score reset when a point crosses the center line?

The score measures evidence that the mean has moved to one side. A point on the other side is evidence against that, so the count starts over.

### Is a zone chart better than an Xbar chart with run rules?

It detects roughly the same patterns. Its advantage is simplicity on the shop floor: one number and one threshold. For small shifts that persist, a [CUSUM chart](learn:cusum-chart) or an [EWMA chart](learn:ewma-chart) is more sensitive.

### Can I use a zone chart for individual values?

Yes. Use the individuals chart's σ̂ = MR̄/1.128 to set the zones, and score each value the same way.
