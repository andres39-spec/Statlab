---
title: Scatterplot: how to plot and read the relation of two variables
description: How a scatterplot shows the relationship between two variables, how to read direction, strength and curvature, and an example of feed rate versus roughness.
slug: scatterplot
category: graphs
tools: graph.scatterplot
related: correlation, fitted-line-plot, regression-analysis, matrix-plot, bubble-plot, binned-scatterplot
updated: 2026-12-02
---

A **scatterplot** plots pairs of measurements as points: one variable on the horizontal axis, the other on the vertical axis, one point per row of data. It is the basic picture of a relationship. In a few seconds it shows whether the two variables move together, how tightly, whether the pattern is straight or curved, and whether any points break the pattern.

## In plain words

A scatterplot puts one dot per item on a chart, with one measurement across and the other up, like plotting each person's height against their shoe size. In a few seconds it shows whether the two measurements rise and fall together, how tightly, whether the pattern is straight or curved, and whether any dots break away from it.

## When to use it

- You suspect that a process input drives an output: temperature and hardness, feed rate and roughness, humidity and adhesion.
- You want to check a relationship before you compute a [correlation](learn:correlation) or fit a [regression](learn:regression-analysis), since both summarize a pattern that may not be there.
- You compare two measurements of the same parts, such as an in-line gauge against the lab.
- You look for groups or outliers that only appear when two variables are viewed together.

## How it works

1. Put the variable you control or suspect is the cause (X) on the horizontal axis and the result (Y) on the vertical axis.
2. Draw one point per row at (x, y).
3. Optionally add a least-squares line, ŷ = b₀ + b₁x, which minimizes the sum of squared vertical distances from the points to the line.
4. Optionally mark groups (machine, shift, lot) with different symbols or colors.

The Pearson correlation r summarizes how close the points lie to a straight line, from −1 to +1:

```formula
r = Σ (xᵢ − x̄)(yᵢ − ȳ) / √( Σ (xᵢ − x̄)² × Σ (yᵢ − ȳ)² )
```

r² is the share of the variation in Y that the straight line accounts for. Both are only meaningful when the picture shows a roughly straight pattern without extreme points.

## Example

A machine shop finishes steel shafts on a CNC lathe. The drawing allows a surface roughness of at most Ra 1.6 µm. To choose the finishing feed, a programmer turns two shafts at each of eight feed rates and measures Ra:

| Feed (mm/rev) | 0.10 | 0.12 | 0.14 | 0.16 | 0.18 | 0.20 | 0.22 | 0.24 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Ra, shaft 1 (µm) | 1.07 | 1.53 | 1.31 | 1.62 | 1.68 | 2.08 | 2.27 | 2.23 |
| Ra, shaft 2 (µm) | 1.13 | 1.41 | 1.51 | 1.71 | 1.90 | 2.24 | 2.29 | 2.68 |

```chart
{"type": "scatter", "title": "Scatterplot of roughness versus feed rate", "x": [0.10, 0.10, 0.12, 0.12, 0.14, 0.14, 0.16, 0.16, 0.18, 0.18, 0.20, 0.20, 0.22, 0.22, 0.24, 0.24], "y": [1.07, 1.13, 1.53, 1.41, 1.31, 1.51, 1.62, 1.71, 1.68, 1.9, 2.08, 2.24, 2.27, 2.29, 2.23, 2.68], "fit": true, "xLabel": "Feed (mm/rev)", "yLabel": "Ra (µm)"}
```

The points rise steadily from left to right with a modest scatter around the line. The numbers agree with the picture:

- Correlation r = 0.957, so r² = 0.917: the straight line accounts for about 92% of the variation in roughness over this range.
- Least-squares line: Ra = 0.181 + 9.470 × feed. Each extra 0.01 mm/rev of feed adds about 0.095 µm of roughness.
- The points scatter around the line with a standard deviation of 0.140 µm.

The line reaches 1.6 µm at a feed of 0.150 mm/rev. That feed would put the average shaft right at the limit, so about half the shafts would fail. At 0.12 mm/rev the line predicts 1.32 µm, two residual standard deviations below the limit, which is a safer choice. Note that one shaft at 0.12 already read 1.53 µm: individual parts vary around the line, and the margin has to cover that.

Machining theory says roughness grows with the square of the feed, so the true curve bends upward. Over this narrow range a straight line is a fair approximation, but it should not be extended to feeds outside 0.10 to 0.24 mm/rev.

## How to read the results

### In plain words

Roughness climbs steadily as the feed increases, and the straight line explains about 92% of the differences in roughness over the tested range: each extra 0.01 mm per turn adds about 0.095 micrometers. The line reaches the 1.6 micrometer limit at 0.15 mm per turn, but there about half the shafts would fail, because single shafts scatter around the line. At 0.12 mm per turn the line predicts 1.32, a safer margin, though one shaft there already read 1.53. Roughness truly bends upward with feed, so do not stretch the line beyond the feeds tested.

### The details

- **Direction.** Points rising to the right mean a positive relationship; falling, a negative one.
- **Strength.** A narrow band means a strong relationship; a round cloud means little or none.
- **Form.** Look for curves, plateaus or thresholds. A straight line and r describe only straight patterns.
- **Spread along X.** A fan that widens as X grows means the variation depends on X, which matters for predictions.
- **Unusual points.** A point far from the pattern, especially at an extreme X, can change the line and r a great deal on its own.
- **Groups.** Two separate clouds, for example one per machine, can create a correlation that exists within neither group. Mark the groups and look again.

## Common mistakes

- **Equating correlation with cause.** Here the feed was set deliberately, so a causal reading is reasonable. With data collected as it came, a third variable such as tool wear or material lot may drive both.
- **Extrapolating the line.** The fit only describes the range you tested.
- **Trusting r without the plot.** Very different pictures, including a curve or one extreme point, can share the same r.
- **Overplotting.** With thousands of rows, points pile up and hide the density. Use a [binned scatterplot](learn:binned-scatterplot) or transparency.
- **Swapping the axes for a fit.** Regressing Y on X is not the same as X on Y. Put the response on the vertical axis.

## Frequently asked questions

### What does a scatterplot show?

The relationship between two numeric variables measured on the same items: direction, strength, form, and unusual points.

### What is a good correlation value?

It depends on the purpose. For a calibration check you may need r above 0.99; for a process input among several, r = 0.5 can matter. Always look at the plot, and test whether r differs from zero with the [correlation](learn:correlation) analysis.

### How do I plot more than two variables?

Use a [matrix plot](learn:matrix-plot) for every pair at once, a [bubble plot](learn:bubble-plot) to add a third variable as point size, or different symbols for a grouping variable.

### What is the difference between a scatterplot and a fitted line plot?

A scatterplot shows the points, optionally with a simple line. A [fitted line plot](learn:fitted-line-plot) is part of a regression analysis: it shows the fitted equation, R², and can add confidence and prediction bands and curved (quadratic or cubic) fits.
