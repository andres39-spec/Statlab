---
title: Individual value plot: show every data point by group
description: What an individual value plot shows, why it beats a boxplot or bar of means for small groups, and a worked example comparing bond strength from three suppliers.
slug: individual-value-plot
category: graphs
tools: graph.individual-value
related: boxplot, dotplot, interval-plot, one-way-anova, two-sample-t-test
updated: 2026-12-03
---

An **individual value plot** shows every observation as a point, in one vertical column per group, on a common scale. Nothing is summarized away: you see how many values each group has, where they sit, how they spread, and whether any group splits into clusters or carries a stray value. It is the most honest graph for comparing groups when each one holds only a handful of values.

## In plain words

An individual value plot shows every measurement as a dot, in one column per group, on a common scale. Nothing is averaged away, so you see how many values each group has, where they sit, how they spread, and whether a group splits into clumps or carries a stray value. It is the most honest way to compare groups that hold only a handful of values each.

## When to use it

- You compare a few groups with small samples, roughly 3 to 30 values each: trial runs, suppliers, fixtures, operators.
- You are about to run a [2-sample t-test](learn:two-sample-t-test) or a [one-way ANOVA](learn:one-way-anova) and want to see the raw data first.
- A [boxplot](learn:boxplot) would be built from too few points to mean much.
- You want to show a non-statistical audience exactly what was measured.

## How it works

1. Put the groups along the horizontal axis and the measurement on the vertical axis.
2. Plot each value as a point above its group.
3. When several values are equal or nearly equal, move them sideways so they do not hide each other: set them side by side, centred on the group, or nudge each by a small random amount (jitter). Either way points move only horizontally, so their values never change.
4. Optionally add a symbol for each group's mean or median, a line connecting the means, or a [confidence interval](learn:interval-plot).

Because no quartiles or bins are computed, the plot works with any group size, including groups of two or three, and with unequal group sizes.

## Example

A plant bonds aluminum brackets with a structural adhesive and wants to qualify a second source. The lab bonds 8 test coupons with adhesive from each of three suppliers and measures lap-shear strength in MPa. The minimum requirement is 11.0 MPa.

| Supplier | Strength (MPa) |
| --- | --- |
| A | 12.6, 12.1, 12.9, 12.3, 11.8, 12.5, 12.7, 12.2 |
| B | 11.5, 12.0, 11.2, 12.3, 11.7, 11.9, 11.4, 12.1 |
| C | 12.9, 10.6, 13.1, 10.4, 12.8, 10.9, 13.0, 10.7 |

```chart
{"type": "scatter", "title": "Individual value plot of lap-shear strength by supplier", "x": [1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3], "y": [12.6, 12.1, 12.9, 12.3, 11.8, 12.5, 12.7, 12.2, 11.5, 12.0, 11.2, 12.3, 11.7, 11.9, 11.4, 12.1, 12.9, 10.6, 13.1, 10.4, 12.8, 10.9, 13.0, 10.7], "xLabel": "Supplier (1 = A, 2 = B, 3 = C)", "yLabel": "Lap-shear strength (MPa)"}
```

The summary statistics:

| Supplier | Mean | Median | StDev | Min | Max |
| --- | --- | --- | --- | --- | --- |
| A | 12.39 | 12.40 | 0.356 | 11.8 | 12.9 |
| B | 11.76 | 11.80 | 0.378 | 11.2 | 12.3 |
| C | 11.80 | 11.85 | 1.240 | 10.4 | 13.1 |

On the numbers alone, B and C look alike: their means differ by 0.04 MPa. The plot shows they are nothing alike. B is one tight group. C is two groups: four coupons between 12.8 and 13.1 MPa, stronger than anything from B, and four between 10.4 and 10.9 MPa, all below the 11.0 MPa requirement. No coupon from C falls between 10.9 and 12.8 MPa, so C's median of 11.85 MPa describes a value that never occurred.

The lab checked the coupon records: supplier C had shipped two drums, and the four weak coupons were all bonded from the second drum. The finding goes back to the supplier as a lot-to-lot problem; averaging the two drums would have hidden it. A boxplot of C would also have hidden it, showing an ordinary wide box from 10.6 to 13.0 MPa.

## How to read the results

### In plain words

By their averages, suppliers B and C look the same, but the dots tell a different story. B is one tight group. C is two clumps: four coupons stronger than anything from B, and four below the 11.0 MPa requirement, with nothing in between. The records showed that the four weak coupons all came from C's second drum. So C has a drum-to-drum problem that an average, or even a boxplot, would hide. Send the finding back to supplier C, and look for hidden clumps like this before averaging any group.

### The details

- **Count the points.** Make sure each group holds the number of values you expect; missing or duplicated results show up immediately.
- **Compare centers and spreads.** Do the groups overlap heavily, or does one sit clearly above another?
- **Look for clusters within a group.** Two clumps in one column mean a hidden factor, such as a lot, a fixture or an operator. Find it before you average anything.
- **Check stray points.** One point far from its group can move a small-sample mean a lot. Trace it to its record.
- **Compare with requirements.** Draw the specification or requirement as a reference line and count the points beyond it.

## Common mistakes

- **Showing only a bar of the means.** With 8 values per group, a bar chart of means hides the spread and the clusters that matter most.
- **Overlapping points.** Without an offset, equal values sit on top of each other and the group looks smaller than it is.
- **Reading the offset as data.** The sideways position within a column means nothing.
- **Concluding from the picture alone.** The plot shows what to test; use a [2-sample t-test](learn:two-sample-t-test) or [ANOVA](learn:one-way-anova) to judge whether a difference in means is larger than chance, and only after checking that each group is one population.

## Frequently asked questions

### What is the difference between an individual value plot and a dotplot?

A [dotplot](learn:dotplot) stacks values along a horizontal axis, with one row per group. An individual value plot puts each group in a vertical column, which makes it easier to compare many groups side by side and to add means or intervals.

### When should I use a boxplot instead?

When each group has more than about 20 to 30 values, the columns of points become crowded, and a [boxplot](learn:boxplot) summarizes them more clearly. Below that, show the individual values.

### What is jitter?

A small random horizontal offset added to each point so that equal values do not overlap. It changes only the position across the column, never the measured value. Setting equal values side by side does the same job without randomness, so the picture is the same every time it is drawn.

### Can I add the mean or a confidence interval?

Yes. A symbol for the mean, or an interval for the mean as in an [interval plot](learn:interval-plot), helps the eye, as long as the individual points stay visible.
