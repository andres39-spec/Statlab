---
title: Dotplot: how to make and read a dot plot of your data
description: What a dotplot shows, how dots are stacked along a number line, a worked example with 25 cycle times, and when a dotplot beats a histogram.
slug: dotplot
category: graphs
tools: graph.dotplot
related: histogram, individual-value-plot, boxplot, descriptive-statistics, run-chart
updated: 2026-12-02
---

A **dotplot** places one dot for each value along a number line and stacks dots that land on the same spot. It shows every observation, so you see the center, the spread, clusters, gaps and stray values at once, with nothing hidden inside a bar. It works best for small and medium samples, from about 10 to 100 values.

## In plain words

A dotplot puts one dot for each value along a number line and stacks dots that land on the same spot, like marbles piling up in slots. Because every value stays visible, you see at once where most values sit, how widely they spread, and any clusters, gaps or stray values. It works best with about 10 to 100 values.

## When to use it

- You have too few values for a reliable [histogram](learn:histogram), say under 30 to 50.
- You want to see each individual result, for example the last 20 measurements from a first-article inspection.
- You want to compare a few groups on the same scale, such as cycle times from two operators or two fixtures, with one row of dots per group.
- You need to spot repeated values, which often reveal rounding or a coarse gauge.

## How it works

1. Draw a horizontal axis covering the range of the data.
2. Divide the axis into narrow intervals. For data recorded to a fixed resolution, the natural interval is that resolution, so each possible value gets its own column.
3. Place a dot above the axis for each value, stacking it on top of any dot already in the same interval.

A dotplot is a histogram with very narrow bins in which every unit of height is a visible dot. With large samples the stacks grow too tall, so a dotplot may let each dot stand for several observations; the plot should say so in its legend. When you plot several groups, each gets its own row (or panel) with the same horizontal scale, which makes the comparison fair.

A different chart, also called a dot plot, shows one summary value per category as a dot on a line, as a lighter alternative to a [bar chart](learn:bar-chart). This article covers the distribution version.

## Example

An assembly station has a takt time of 48 seconds. A supervisor times 25 consecutive cycles, in seconds:

| Cycle time (s) | | | | |
| --- | --- | --- | --- | --- |
| 44 | 45 | 43 | 46 | 44 |
| 45 | 47 | 44 | 45 | 43 |
| 46 | 45 | 44 | 52 | 45 |
| 46 | 44 | 43 | 45 | 47 |
| 45 | 44 | 58 | 46 | 45 |

Because the stopwatch reads whole seconds, each second gets its own column of dots:

```chart
{"type": "scatter", "title": "Dotplot of cycle time", "x": [43, 43, 43, 44, 44, 44, 44, 44, 44, 45, 45, 45, 45, 45, 45, 45, 45, 46, 46, 46, 46, 47, 47, 52, 58], "y": [1, 2, 3, 1, 2, 3, 4, 5, 6, 1, 2, 3, 4, 5, 6, 7, 8, 1, 2, 3, 4, 1, 2, 1, 1], "xLabel": "Cycle time (s)", "yLabel": "Count"}
```

The counts per second are 3, 6, 8, 4 and 2 for 43 to 47 s, then one cycle at 52 s and one at 58 s. The plot shows two different things at a glance:

- A tight main group from 43 to 47 s, centered at 45 s, comfortably inside the 48 s takt.
- Two long cycles, at 52 and 58 s, separated from the rest by a clear gap.

The summary statistics blur this picture. The mean of all 25 cycles is 45.64 s and the standard deviation 3.15 s. Without the two long cycles, the mean is 44.83 s and the standard deviation only 1.15 s. The two long cycles nearly triple the standard deviation, so a capacity plan based on 3.15 s would treat ordinary cycles as far more variable than they are. The supervisor's next question is not "why is the station variable?" but "what happened in cycles 14 and 23?" In this case the operator recalled a jammed screw feeder both times.

## How to read the results

### In plain words

Most cycles pile up between 43 and 47 seconds, centered at 45, comfortably inside the 48-second takt time. Two cycles, at 52 and 58 seconds, sit apart behind a clear gap. Those two alone nearly triple the typical spread: with them the standard deviation, the typical distance of a cycle from the average, is 3.15 seconds; without them it is 1.15. So the useful question is not why the station varies, but what happened in those two cycles. Trace them back to their records before planning capacity on the wider spread.

### The details

- **Center and spread of the main group.** Where do most dots pile up, and how wide is the pile?
- **Gaps.** An empty stretch between groups of dots suggests two different conditions, not one process with a long tail.
- **Isolated dots.** A lone dot far from the rest is worth tracing back to its record. In time-ordered data, note its position and look at a [run chart](learn:run-chart) too.
- **Tall single columns with empty neighbors.** Values that pile up on a few positions with gaps between them point to rounding or a coarse gauge rather than to the process.
- **Group comparisons.** With rows for each group on one scale, compare their centers and spreads directly, and check whether one group carries all the unusual dots.

## Common mistakes

- **Using a dotplot for hundreds of values.** The stacks become towers and dots start to stand for several values. Switch to a histogram or a [boxplot](learn:boxplot).
- **Plotting groups on different scales.** Two rows only compare fairly when they share the same axis.
- **Reading clusters into rounding.** If values were recorded to 0.5 mm, the dots can only fall on half-millimeter positions; the regular columns are a feature of the gauge, not of the process.
- **Ignoring time order.** A dotplot, like a histogram, discards the order of the data. A drift and a stable process can look alike.
- **Deleting the stray dots.** Outlying values are often the most informative ones. Remove a value only when you know it is a recording or measurement error.

## Frequently asked questions

### What is the difference between a dotplot and a histogram?

Both show the distribution of one variable. A histogram groups values into bins and draws bars; a dotplot keeps each value visible as a dot. Use a dotplot for small samples and a histogram once you have more than about 50 to 100 values.

### How many data points can a dotplot show?

It is clearest with about 10 to 100 values. Beyond that, stacks get tall and each dot may represent several values, which makes the plot harder to read than a histogram.

### What is the difference between a dotplot and an individual value plot?

A dotplot stacks dots along a horizontal axis. An [individual value plot](learn:individual-value-plot) shows each group as a vertical column of points, usually with a little sideways jitter, and makes it easy to compare many groups side by side.

### Why do my dots form evenly spaced columns?

Because the data were recorded to a fixed resolution, such as whole seconds or 0.01 mm. Each column is one possible reading. If only three or four columns appear, the measurement may be too coarse to show the process variation.
