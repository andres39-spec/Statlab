---
title: Selecting points in a graph: trace odd points to their rows
description: How to select points in a StatLab graph, see their rows in the worksheet and in every other graph, and trace two light parts to one cavity of a mold.
slug: select-points-in-a-graph
category: graphs
tools:
related: scatterplot, time-series-plot, parallel-coordinates-plot, outlier-test, fitted-line-plot, concentration-chart
updated: 2026-12-25
---

**Selecting points** in a graph, often called **brushing**, links the picture to the data behind it. You pick the points that look odd, and StatLab marks the same rows in every other graph and in the worksheet, and lists what else is recorded about them. A strange point stops being a dot and becomes a part: this machine, this shift, this cavity.

## In plain words

A graph shows you that something is odd, but not what. Selecting points is like pointing at two faces in a crowd photo and being handed their names. You click the dots that stand apart, and StatLab shows which lines of your table they came from, with everything else you wrote down about them. If the odd ones share something, such as the same machine or the same hour, you have a place to start looking.

## When to use it

- A few points in a [scatterplot](learn:scatterplot) or a [fitted line plot](learn:fitted-line-plot) leave the pattern, and you want to know which parts they are.
- A point falls outside the limits of a control chart, and you want to see where the same part lies in the other graphs.
- Two clouds of points appear, and you suspect a machine, a shift or a supplier tells them apart.
- You want to mark the odd rows in a column, to compare them with the rest or to set them aside with a reason.

## How it works

Each point of the graph stands for one row of the worksheet, and StatLab keeps track of which. Selecting a point selects its row, and every other graph made from the same worksheet rings the point that stands for that row.

1. Press **Select points** above the graph.
2. Click a point, or drag a box around several. Hold Shift to add points or take one out.
3. Look at the rings in the other graphs, the marked rows in the worksheet and the list above the results.
4. Add columns to the list until you find what the odd rows have in common.

The selection says nothing by itself about why the points are odd. It turns "two points look strange" into a question you can check on the shop floor.

## Example

A molding shop weighs caps from a mold with four cavities while it tries six packing pressures, one shot at each. A shot fills all four cavities, so each pressure gives four weights in grams:

| Packing pressure (bar) | Cavity 1 | Cavity 2 | Cavity 3 | Cavity 4 |
| --- | --- | --- | --- | --- |
| 600 | 11.99 | 11.98 | 12.00 | 12.01 |
| 620 | 12.12 | 12.10 | 12.09 | 12.09 |
| 640 | 12.21 | 12.23 | 12.20 | 12.18 |
| 660 | 12.28 | 12.33 | 12.30 | 12.27 |
| 680 | 12.40 | 12.38 | 12.13 | 12.39 |
| 700 | 12.49 | 12.51 | 12.19 | 12.49 |

In the worksheet each cap is a row, shot by shot, with its pressure, its weight, its cavity and its shot: 24 rows. The scatterplot of weight against pressure, with its least-squares line, shows a clean rise and two points well below it:

```chart
{"type": "scatter", "title": "Scatterplot of weight versus packing pressure", "x": [600, 600, 600, 600, 620, 620, 620, 620, 640, 640, 640, 640, 660, 660, 660, 660, 680, 680, 680, 680, 700, 700, 700, 700], "y": [11.99, 11.98, 12.0, 12.01, 12.12, 12.1, 12.09, 12.09, 12.21, 12.23, 12.2, 12.18, 12.28, 12.33, 12.3, 12.27, 12.4, 12.38, 12.13, 12.39, 12.49, 12.51, 12.19, 12.49], "fit": true, "xLabel": "Packing pressure (bar)", "yLabel": "Weight (g)"}
```

The two light caps pull the line down. With all 24 caps the slope is 0.00413 g per bar, r is 0.882 and the points scatter about the line with a standard deviation of 0.0787 g.

With **Select points** pressed, a box around the two low points selects rows 19 and 23. The list reads:

| Row | Pressure | Weight | Cavity | Shot |
| --- | --- | --- | --- | --- |
| 19 | 680 | 12.13 | 3 | 5 |
| 23 | 700 | 12.19 | 3 | 6 |

Both caps came from cavity 3, in the last two shots. A [time series plot](learn:time-series-plot) of the weights rings the same two caps near its end. Cavity 3's first four caps lie with the others, so the cavity did not start out wrong: something changed between shots 4 and 5.

The technician opened the mold and found a sliver of plastic lodged in cavity 3's gate, the small opening the plastic enters through. Without the two caps, the slope is 0.00496 g per bar, r is 0.996 and the scatter drops to 0.0164 g, a fifth of what it was. That is the line to set the pressure by, once the gate is clean and new shots confirm it.

## How to read the results

### In plain words

Weight rises with pressure, except for two caps that came out about a quarter of a gram and a third of a gram light. Selecting them shows that both were made in the same place, cavity 3 of the mold, one right after the other. Two odd caps among 24 could have come from any of the four cavities, so finding both in one is a strong hint of where to look. It is still only a hint: open the mold and check, then make new caps to see that the trouble is gone.

### The details

- **What the odd rows share is a lead.** Here it is the cavity and the order. If two of the 24 caps were picked at random, the chance that both came from the same cavity is 4 × (6 × 5) / (24 × 23) = 0.217, so the cavity alone could be luck; that they are also cavity 3's last two, and both on the low side, is what makes the lead a good one.
- **Look at what the odd rows do not share.** They come from two shots at two pressures, and the other three cavities were normal in both, which rules out a short shot or the pressure itself.
- **Points already chosen for looking odd make any later test too optimistic.** Confirm on new data, not on these.
- **Leave rows out only for a cause you found**, and say so. Marking them in a column keeps the record: the values stay in the worksheet and anyone can see what was set aside.

## Doing it in StatLab

Draw the graph from the **Graph** or **Stat** menu and press **Select points** above it. The button appears on every graph whose points are worksheet rows: scatterplots, matrix and bubble plots, time series, individual value plots, dotplots, the outliers of boxplots, probability plots, residual plots, control charts, parallel coordinates and wafer plots, among others.

- **With the mouse:** click a point, drag a box, and hold Shift or Ctrl to add or release.
- **With the keyboard:** Tab to the graph, step through the points with the arrow keys and press Space to select one. The row and its values are read out and shown under the graph.
- **On a touch screen:** tap points to add or release them, or drag a box with a finger.

The panel beside the results counts the rows, lists them with the columns you choose, and offers to **Mark** them with a 1 in a new column or in one that marks rows already, to **Keep only these rows**, as [Subset](learn:subset-worksheet) does, or to clear the selection. Marking and keeping are one step each, and Undo takes them back. With the marks in a column, choose it under **Groups** in a graph, or leave those rows out with Data › Subset worksheet.

The selection lasts while the page is open and is not saved. When the data a graph was drawn from change, its points may no longer match the rows, so StatLab clears the selection and says so.

## Common mistakes

- **Deleting the odd points because they spoil the line.** They are often the most useful points on the graph. Find out what they are first.
- **Selecting until a pattern appears.** With many columns, something will be shared by chance. Decide what would convince you, then check it on new parts.
- **Stopping at the label.** "Cavity 3" is where, not why. The cause was in the gate.
- **Selecting on an old result.** If the data changed after the graph was drawn, update the result first.

## Frequently asked questions

### What is brushing in statistics?

Brushing is selecting points in one graph and seeing the same rows highlighted in the others. It is a way to explore data with many columns, by asking of any group of points where else they stand out.

### Does selecting points change my results?

No. Nothing is computed again and nothing is saved. Only marking the rows in a column or keeping them alone changes the worksheet, and both can be undone.

### Can I select points in a bar chart or a histogram?

No. Their bars stand for many rows at once and some of their numbers are sums, so StatLab offers the selection only where a point is a row. Draw a dotplot or an individual value plot of the same column instead.

### Why does a point select more than one row?

Because the graph draws several rows there: caps with the same pressure and the same weight share a spot, and a point of an Xbar chart is the average of a whole subgroup. The reading under the graph says how many rows it stands for.
