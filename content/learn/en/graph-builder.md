---
title: Graph builder: explore data by dragging variables into a graph
description: What an interactive graph builder does, how roles such as X, Y, group and panel work, and an exploration of coating thickness by line, shift and temperature.
slug: graph-builder
category: graphs
tools: graph.builder
related: boxplot, scatterplot, histogram, multi-vari-chart, heatmap, statistics-for-engineers
updated: 2026-12-25
---

A **graph builder** is an interactive way to make graphs: instead of choosing a graph type first and filling in a dialog, you assign variables to roles such as X, Y, color and panel, and the graph redraws at once. You can switch the same assignment between a boxplot, a dotplot, a scatterplot or a bar chart, split it by a factor, and add a table of summary statistics. It is built for exploration, when you do not yet know which picture will tell the story.

## In plain words

A graph builder lets you explore data by dragging columns into roles, such as the vertical axis, the horizontal axis, color or panels, and the graph redraws at once. You can switch the same choice between a boxplot, a dotplot, a scatterplot or a bar chart, and split it by a factor, in seconds. It is for exploring, when you do not yet know which picture will tell the story.

## When to use it

- You have a new dataset with several columns and want to look at it from many angles quickly.
- You suspect that one or two factors (line, shift, supplier, cavity) explain much of the variation, and want to see which.
- You need to try a few graph types on the same data before choosing one for a report.
- You want summary statistics by group, such as means by line and shift, next to the graph that shows them.

Once you know which graph you need, a dedicated command such as a [boxplot](learn:boxplot) or [scatterplot](learn:scatterplot) gives it with all its options. In StatLab, **Open in** turns the picture you built into that command's own result.

## How it works

A graph builder separates what you plot from how you draw it:

1. **Roles.** Each variable goes to a role: Y (the response), X (a factor or a second measurement), group or color (a factor drawn with different colors or symbols), panel (a factor that splits the graph into small pictures side by side on shared axes) and, for a scatterplot, size (a number that makes each point larger or smaller).
2. **Graph type.** The same roles can be drawn as different graphs. A numeric Y with a categorical X suits boxplots, individual values or interval plots; two numeric variables suit a scatterplot; Y alone suits a histogram or dotplot.
3. **Summaries.** Counts, means, medians or standard deviations can be computed for each combination of factors and shown as a table, often called tabulated statistics.
4. **Live update.** Every change of role, type or filter redraws the graph immediately, so you compare views in seconds.

In StatLab, open **Graph › Graph builder**. Put a column in a role by dragging it there, by pressing it and choosing from its menu, or from the role's own list; the last two work with the keyboard alone. Until you pick a kind of picture, StatLab draws the plainest one that fits the roles, and the kinds that do not fit say what they need. **Keep it** puts the picture in the output as a result like any other: it draws again when the data change, goes into the project and its reports, and explains itself.

The roles mirror how variation is usually explored in quality work: start with the response alone, then split it by the factors one at a time, as a [multi-vari chart](learn:multi-vari-chart) does.

## Example

A coating plant runs two lines, A and B, on three shifts. An engineer pulls 4 panels per line and shift (24 in all) and records the cured coating thickness (µm) and the oven temperature (°C) at the time. Overall, thickness averages 52.40 µm with a standard deviation of 1.90 µm and runs from 49.8 to 57.1 µm. The target is 52 ± 3 µm, and three panels exceed 55 µm.

**Step 1: Y = thickness, X = line, drawn as a boxplot,** which is what StatLab picks for these roles. Line B is thicker and more variable: mean 53.73 µm and standard deviation 1.77 µm, against 51.08 µm and 0.77 µm for line A.

```chart
{"type": "boxplot", "title": "Coating thickness by line", "groups": [{"name": "Line A", "values": [51.7, 49.8, 50.2, 52.1, 52.2, 51.0, 51.9, 50.7, 50.4, 51.2, 50.8, 50.9]}, {"name": "Line B", "values": [52.0, 53.1, 54.5, 51.2, 53.6, 53.3, 53.2, 51.3, 55.4, 55.5, 57.1, 54.5]}], "yLabel": "Thickness (µm)"}
```

**Step 2: add shift as a second factor.** Move Line to Color, put Shift in X and choose **Line of means**: one line per coating line, a point per shift. The table under the picture gives the count, mean, median and standard deviation of each combination; its means are:

| Line | Shift 1 | Shift 2 | Shift 3 | All shifts |
| --- | --- | --- | --- | --- |
| A | 50.95 | 51.45 | 50.83 | 51.08 |
| B | 52.70 | 52.85 | 55.63 | 53.73 |

Line A is flat across shifts. On line B, shift 3 stands out at 55.63 µm, about 2.8 µm above B's other shifts, and its four panels (54.5 to 57.1 µm) include all three above 55 µm. With 4 panels per cell, the engineer switches the view to **Individual values** rather than boxes, with Line in Panel, to see each one.

**Step 3: Y = thickness, X = oven temperature, color = line, as a scatterplot,** with **Draw a fitted line for each group** ticked. The chart here shows the single line through all 24 points, to compare with the lines within each group.

```chart
{"type": "scatter", "title": "Coating thickness versus oven temperature", "x": [182.8, 181.9, 182.6, 183.4, 183.2, 182.4, 181.5, 181.1, 180.9, 181.5, 181.6, 181.1, 184.0, 188.0, 185.9, 184.5, 185.4, 189.1, 186.9, 185.1, 187.5, 186.4, 188.8, 184.3], "y": [51.7, 49.8, 50.2, 52.1, 52.2, 51.0, 51.9, 50.7, 50.4, 51.2, 50.8, 50.9, 52.0, 53.1, 54.5, 51.2, 53.6, 53.3, 53.2, 51.3, 55.4, 55.5, 57.1, 54.5], "fit": true, "xLabel": "Oven temperature (°C)", "yLabel": "Thickness (µm)"}
```

Line B's oven runs hotter, 186.3 °C on average against 182.0 °C, and thicker coatings go with higher temperatures. Within each line, thickness rises by about 0.5 µm per °C (0.46 on A, 0.53 on B). The least-squares line through all 24 points is steeper, 0.59 µm per °C, because it also absorbs the difference between the lines. So temperature accounts for much of B's extra thickness. It does not explain shift 3: B's shift 3 ran at 186.8 °C on average, about the same as shift 2 (186.6 °C), yet came out almost 2.8 µm thicker.

What does StatLab say of these pictures when they are kept? It tells a difference from luck only where a check supports it. Thickness by line is one it stands behind (p = 0.0003): averages this far apart would turn up about 3 times in ten thousand if the lines were alike. So is the rise with temperature inside the lines (p = 0.011, read against 0.025 because that picture makes two comparisons). The three shifts taken alone, both lines together, are not (p = 0.47), and StatLab says not to read anything into them. That line B's third shift stands apart from its others is something only the eye sees here: a lead to follow, not a finding.

Three views, a few minutes, and two concrete leads: bring line B's oven down toward line A's setting, and find out what shift 3 does differently on line B, such as the spray settings or the paint mixing.

## How to read the results

### In plain words

Three quick views gave two leads. First, line B coats thicker and less evenly than line A. Second, split by shift, line A is steady while line B's third shift runs about 2.8 micrometers thicker than its other shifts and holds all three panels above 55. Third, thicker coatings go with a hotter oven, about 0.5 micrometers more per degree, and line B's oven runs about 4 degrees hotter, which explains much of B's extra thickness but not its third shift. The first and the third are more than luck would easily make; the second is a lead still to be checked. So bring line B's oven toward line A's setting, and find out what the third shift does differently, such as spray settings or paint mixing.

### The details

- **Start with Y alone,** then add one factor at a time and watch how much of the spread each one explains.
- **Compare within-group and between-group variation.** A factor matters when its groups differ by more than the scatter inside them.
- **What StatLab checks:** the means of each factor in the picture by [Welch's test](learn:one-way-anova), one factor at a time; the rise with a numeric X by one slope for every group; counts by the chi-square test. With several checks in one picture, each is read against 0.05 divided by how many there are. No check is made of a time series, or of a median, a standard deviation or another statistic.
- **One factor at a time cannot untangle two.** Line and oven temperature go together here; a [general linear model](learn:general-linear-model) weighs both at once.
- **Check the counts** in the table; a striking mean from 2 values is weak evidence.
- **Look for factors that travel together,** like line and oven temperature here. A graph cannot separate their effects if they always move together.

## Common mistakes

- **Fishing.** Try enough combinations and some pattern will appear by chance. Treat what you find as a lead and confirm it with new data or a test.
- **Too many roles at once.** Color, symbol, panel and size on one graph overload it. Two factors at a time is usually the limit.
- **Keeping a graph type that does not fit.** Boxes for 4 values, bars for means and 3D effects hide the data. Switch to individual values or intervals.
- **Forgetting the axis ranges across panels.** Panels should share scales, or the comparison misleads. StatLab shares them unless you untick it.

## Frequently asked questions

### What is a graph builder?

An interactive tool where you assign variables to roles (X, Y, color, panel) and pick a graph type, with the graph updating as you go. It speeds up exploring data before you settle on a final graph.

### What are tabulated statistics?

A table of summaries (counts, means, standard deviations and so on) for each combination of one or more factors, such as mean thickness by line and shift.

### Is a graph builder a replacement for statistical tests?

No. It helps you find what to test. Use tests such as [one-way ANOVA](learn:one-way-anova) to judge whether a difference you see is larger than chance.

### Can I use the graph builder without a mouse?

Yes. Press <kbd>Enter</kbd> on a column to open its menu and choose where it goes, or choose a column from a role's list. Each change is spoken to a screen reader, and <kbd>Ctrl</kbd>+<kbd>Z</kbd> undoes it.

### How many panels can one picture have?

Up to 24. With more, StatLab draws the first 24 and names the ones it leaves out; a filter brings them in.

### How is it different from a multi-vari chart?

A [multi-vari chart](learn:multi-vari-chart) is one specific graph that shows variation across nested factors. A graph builder lets you assemble that kind of view, and many others, interactively.
