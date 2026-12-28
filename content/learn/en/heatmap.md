---
title: Heatmap: find patterns in a table of values by color
description: How a heatmap turns a table into colored cells, how to choose the color scale and order rows, and a reject-rate example by press and weekday that averages hide.
slug: heatmap
category: graphs
tools: graph.advanced.heatmap
related: correlogram, contour-plot, wafer-plot, multi-vari-chart, cross-tabulation-chi-square, bar-chart
updated: 2026-12-25
---

A **heatmap** shows a table of numbers as a grid of colored cells: rows for one category, columns for another, and a color for each value. Darker or more intense cells stand for larger values, so the eye finds the hot spots, the stripes and the blocks in seconds, even in a table too large to read cell by cell. It works for any two-way table: defect rate by machine and hour, downtime by line and week, or the correlations between many variables.

## In plain words

A heatmap turns a table of numbers into a grid of colored squares, darker for larger values, like a weather map of a table. The eye finds hot spots, stripes and blocks in seconds, even in a table too big to read cell by cell. It works for any table with one category down the side and another across the top, such as rejects by machine and weekday.

## When to use it

- You have a value for every combination of two categories, such as press and weekday, and want to see where it is high.
- The table is too big to scan as numbers: 10 machines × 24 hours is 240 cells.
- You look for structure: a whole row (one machine), a whole column (one time slot), or a single cell standing out.
- You want a compact overview to decide where to dig, before a [multi-vari chart](learn:multi-vari-chart) or a formal test.

## How it works

1. Arrange the data as a table: one row per level of the first category, one column per level of the second, one value per cell (a count, a rate, a mean).
2. Map each value to a color through a color scale, and fill each cell.
3. Add a color legend with values, and print the numbers in the cells when there is room.

Three choices shape what the reader sees:

- **Color scale.** A sequential scale, from light to dark in one hue, suits values that run from low to high, such as rates. A diverging scale, with two hues meeting at a neutral middle, suits values with a meaningful center, such as deviations from target or correlations around zero. Rainbow scales have no natural order and create false boundaries; avoid them. Check that the scale also reads for people with color-vision deficiency.
- **Range of the scale.** One extreme cell can push every other cell into the same pale color. Consider capping the scale, or showing a second map without the outlier.
- **Order of rows and columns.** Keep natural orders (hours, days, positions). For categories without one, sorting by row and column averages, or clustering similar rows together, makes blocks visible.

## Example

A plant tracks rejects per 1,000 parts at four stamping presses. To look for patterns by day, the engineer averages eight weeks of data by press and weekday:

| Press | Mon | Tue | Wed | Thu | Fri | Sat | Mean |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | 4.2 | 3.1 | 2.8 | 2.6 | 2.3 | 3.0 | 3.00 |
| P2 | 3.9 | 3.1 | 3.3 | 3.4 | 3.0 | 4.9 | 3.60 |
| P3 | 8.4 | 3.5 | 3.0 | 2.6 | 3.3 | 2.8 | 3.93 |
| P4 | 4.2 | 3.2 | 3.6 | 3.6 | 2.9 | 3.0 | 3.42 |
| Mean | 5.18 | 3.23 | 3.18 | 3.05 | 2.88 | 3.43 | 3.49 |

Drawn as a heatmap with a sequential scale, three features appear at once:

1. **One very dark cell:** P3 on Monday, at 8.4 rejects per thousand, more than twice the plant average of 3.49.
2. **A darker Monday column.** Every press is worse on Monday: 4.2, 3.9 and 4.2 for P1, P2 and P4, against their Tuesday-to-Saturday averages of 2.76, 3.54 and 3.26. That points to restarting after the weekend shutdown, such as cold dies or dry lubrication.
3. **One mid-dark cell on Saturday:** P2 at 4.9, which suggests something specific to P2's weekend crew or end-of-week tool condition.

The row means alone would have ranked P3 as the worst press (3.93). The heatmap shows that P3 is ordinary from Tuesday to Saturday, averaging 3.04, and that its whole problem is Monday. The useful questions are about P3's Monday startup, not about P3 in general.

## How to read the results

### In plain words

Three things jump out. One very dark cell: press P3 on Mondays, at 8.4 rejects per thousand, more than twice the plant average. A darker Monday column: every press does worse on Mondays, which points to restarting after the weekend, such as cold dies or dry lubrication. And one medium-dark cell: press P2 on Saturdays. Looking only at each press's average, P3 would seem the worst press overall, but from Tuesday to Saturday it is ordinary; its whole problem is Monday. So study P3's Monday start-up rather than the press in general, and check that each dark cell rests on enough parts before acting.

### The details

- **Single cells** that stand out point to a specific combination: one machine at one time.
- **Full rows or columns** point to one factor acting everywhere: a machine that is always worse, or a time slot that is bad for all.
- **Blocks** of similar color, after sorting, show groups of rows and columns that behave alike.
- **Check the counts behind each cell.** A rate based on few parts is noisy, and a dark cell may be chance. Confirm important cells with more data or a test such as [cross tabulation and chi-square](learn:cross-tabulation-chi-square) on the counts.

## Common mistakes

- **A rainbow color scale.** Readers cannot tell whether yellow is higher than green; use a light-to-dark scale.
- **Letting one outlier set the scale.** Everything else turns the same color. Cap the scale or show the cell separately.
- **Hiding the numbers.** Colors give the pattern; print the values when the table is small enough, as here.
- **Comparing maps with different scales.** Two heatmaps side by side must share one legend.
- **Mixing very different denominators.** A cell built from 50 parts and one from 50,000 deserve different trust. Note low-volume cells.

## Frequently asked questions

### What does StatLab draw from this table?

Graph › Advanced plots › Heatmap takes the 24 averages as rows of Press, Day and Reject rate. Each cell is the mean of its rows (or their median, sum, count, minimum, maximum or standard deviation; with no value column, how many rows fall on it), written in the cell when it fits, and the color bands part at round numbers. Beside the map it gives each row's and column's mean, the highest cell, P3 on Monday at 8.4, with the averages of the rest of P3's row (3.04) and of the rest of Monday's column (4.1), so you can tell a hot cell from a hot column, and the lowest, P1 on Friday at 2.3. It warns that each cell here holds a single value; a cell resting on fewer than 5 values carries a dot when others hold more. A diverging scale about a center you give, caps on the colors, and rows and columns in the data's order, sorted, by mean or clustered are options in the dialog. The map tests nothing: follow it with [cross tabulation and chi-square](learn:cross-tabulation-chi-square) on the counts.

### What is a heatmap used for in manufacturing?

To spot where and when problems concentrate: defects by machine and shift, downtime by line and week, temperature across zones, or correlations among process variables, as in a [correlogram](learn:correlogram).

### What is the difference between a heatmap and a contour plot?

A heatmap colors the cells of a table whose rows and columns may be categories. A [contour plot](learn:contour-plot) shows a smooth response over two continuous variables, with lines of equal value.

### Which color scale should I use?

Sequential (light to dark) for values from low to high; diverging (two hues around a neutral middle) for values above and below a reference, such as a target or zero.

### Should I sort rows and columns?

Keep natural orders such as time. Otherwise, sort by averages or cluster similar rows so patterns form blocks.
