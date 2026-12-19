---
title: Matrix plot: scatterplots of many variables at once
description: What a matrix plot (scatterplot matrix) shows, how its grid of panels is laid out, and a molding example that reveals a strong driver and two tangled inputs.
slug: matrix-plot
category: graphs
tools: graph.matrix
related: scatterplot, correlation, correlogram, regression-analysis, parallel-coordinates-plot
updated: 2026-12-02
---

A **matrix plot**, also called a scatterplot matrix, draws a [scatterplot](learn:scatterplot) for every pair of variables in a grid. With four variables you get six distinct pairs on one page, all sharing consistent axes, so you can scan for relationships, curves, clusters and outliers before choosing what to model. It is the natural first look at a dataset with several process inputs and one or more outputs.

## In plain words

A matrix plot draws a scatterplot for every pair of columns, arranged in a grid, so with four columns you see all six pairs on one page. It is a quick first look at a table of process settings and results: which ones rise and fall together, which ones curve, where the clumps and stray points are. That tells you what is worth studying before you build any model.

## When to use it

- You have process records with three to about eight numeric variables and want to see which ones move together.
- You are about to fit a [regression](learn:regression-analysis) and need to know which inputs relate to the output, and whether the inputs relate to each other.
- You want to find points that look ordinary on each variable alone but odd in combination.
- You need a visual check on a table of [correlations](learn:correlation), which can hide curves and outliers.

## How it works

For k variables, the plot is a k × k grid:

- The panel in row i and column j is the scatterplot of variable i (vertical axis) against variable j (horizontal axis).
- All panels in a row share the same vertical scale, and all panels in a column share the same horizontal scale, so one point can be traced across the grid.
- The diagonal holds the variable names, or a histogram of each variable.
- Each panel above the diagonal is the mirror image of one below it. Many plots show only the lower triangle, which holds the k(k − 1)/2 distinct pairs: 6 for 4 variables, 15 for 6, 28 for 8.

Options often include a fitted line in each panel, different symbols for a grouping variable, and showing one output against several inputs in a single row instead of the full grid.

## Example

A molding cell's records list the settings and the average part weight for 10 production runs. The settings were adjusted by operators over several weeks, not by a designed experiment.

| Run | Melt temperature (°C) | Hold pressure (bar) | Cooling time (s) | Part weight (g) |
| --- | --- | --- | --- | --- |
| 1 | 228 | 660 | 17.4 | 24.19 |
| 2 | 232 | 660 | 15.1 | 24.22 |
| 3 | 234 | 610 | 15.8 | 24.04 |
| 4 | 224 | 580 | 15.6 | 23.87 |
| 5 | 235 | 660 | 16.0 | 24.34 |
| 6 | 232 | 550 | 18.0 | 23.82 |
| 7 | 235 | 660 | 15.5 | 24.32 |
| 8 | 232 | 590 | 12.9 | 24.00 |
| 9 | 237 | 650 | 16.2 | 24.35 |
| 10 | 224 | 530 | 16.1 | 23.56 |

The matrix plot of these four variables has six panels in its lower triangle. The correlations behind them:

| | Melt temperature | Hold pressure | Cooling time |
| --- | --- | --- | --- |
| Hold pressure | 0.59 | | |
| Cooling time | −0.09 | −0.06 | |
| Part weight | 0.76 | 0.96 | −0.09 |

Reading the panels:

- **Weight against hold pressure** is a tight, straight band rising to the right (r = 0.96). Run 10, at 530 bar, gave the lightest parts (23.56 g); the runs at 650 to 660 bar gave the heaviest.
- **Weight against melt temperature** also rises (r = 0.76), but with more scatter.
- **Hold pressure against melt temperature**, the panel engineers most often skip, rises too (r = 0.59). Runs with hotter melt also tended to run higher pressure, probably because operators adjusted both when parts came out short.
- **Every panel with cooling time** is a shapeless cloud. Over 12.9 to 18.0 s, cooling time shows no relation to weight or to the other settings.

The third panel is the important one. Because temperature and pressure moved together in these records, part of the apparent temperature effect on weight may be the pressure effect showing through, or the reverse. The data cannot separate them. A small [factorial design](learn:factorial-design) that sets temperature and pressure independently would.

## How to read the results

### In plain words

Part weight rises in a tight, straight band with hold pressure, and more loosely with melt temperature. Cooling time shows no link with anything over the range used. The panel most people skip matters most here: hold pressure and melt temperature also rose together, probably because operators raised both when parts came out short. Because the two moved together in these records, the data cannot tell how much of the weight change is due to each. A small planned experiment that sets temperature and pressure independently would settle it.

### The details

- **Scan the row of the output first.** It shows which inputs relate to the response and in what shape.
- **Then scan the panels among inputs.** Strong relations between inputs (collinearity) make their separate effects hard to estimate, in a regression or by eye.
- **Look for curves and clusters** that a correlation coefficient would not show.
- **Trace unusual points.** A point that stands out in one panel can be followed along its row and column to see whether it is unusual elsewhere too.
- **Mind the scales.** Each panel is scaled to its own variables; a steep-looking slope is not necessarily a large effect.

## Common mistakes

- **Too many variables.** With 12 variables, the grid holds 66 small panels and none is readable. Pick the candidates first, or use a [correlogram](learn:correlogram) to screen.
- **Skipping the input-against-input panels.** That is where confounding shows.
- **Concluding cause from records.** Relationships in historical data may come from how people ran the process. Confirm with an experiment.
- **Ignoring overplotting.** Many identical settings stack into single dots and hide how much data each point carries.

## Frequently asked questions

### What is the difference between a matrix plot and a correlation matrix?

A correlation matrix gives one number per pair. A matrix plot shows the full scatterplot for each pair, so you can see curves, clusters and outliers that the number hides. Use both together.

### How many variables can a matrix plot show?

About eight at most on a page. Beyond that, the panels become too small to read.

### Why are the panels above and below the diagonal the same?

They show the same pair with the axes swapped. Many plots draw only the lower triangle to save space.

### What should I do when two inputs are correlated?

Recognize that the data cannot separate their effects. Either collect data in which they vary independently, ideally with a designed experiment, or treat them as one combined factor in the analysis.
