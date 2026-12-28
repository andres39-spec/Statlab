---
title: Tabulated statistics: means and spreads by group in one table
description: How to summarize measurements by one, two or three factors, why margins are not averages of averages, and a coating example by line and shift.
slug: tabulated-statistics
category: basic-statistics
tools: stat.tables.tabulated
related: descriptive-statistics, tally, cross-tabulation-chi-square, graph-builder, heatmap, one-way-anova
updated: 2026-12-25
---

**Tabulated statistics** arranges summary statistics, such as the count, mean and standard deviation, in a table with one line or cell for each group: by production line, by line and shift, or by line, shift and supplier. It answers the everyday question "how does each group look?" with numbers you can quote, and it adds margins, the same statistics for all groups together.

## In plain words

You have a pile of measurements and want to see them sorted: this machine's average, that shift's average, how many parts each one rests on. Tabulated statistics sorts the rows into groups and works out the same few numbers for each, like a report card with one line per student and one for the whole class. It shows how the groups look; it does not say whether their differences are more than luck.

## When to use it

- You want the count, average and spread of a measurement for every machine, shift, supplier or product.
- You want to see two factors at once: does the third shift run high on every line, or on one?
- You need figures for a report beside a graph such as a [boxplot](learn:boxplot) or a [heatmap](learn:heatmap).
- You are about to run an ANOVA and want to check how many values each group has.

To count categories instead of summarizing measurements, use a [tally](learn:tally) or a [cross tabulation](learn:cross-tabulation-chi-square).

## How it works

1. Choose one to three factors: columns of categories, as text or numbers. One factor gives one line per group; two give a grid of rows by columns; three give one grid per level of the third, and one for all of them.
2. Choose the columns to summarize and the statistics: count, missing values, sum, mean, standard deviation, variance, minimum, quartiles, median, maximum, and each cell's percent of its row, column or table.
3. Each cell takes the values of its own rows, and each margin takes the values of all of its rows together.

The margin is not the average of the cells' averages. It weighs each cell by how many values it holds:

```formula
x̄(margin) = Σ nᵢ x̄ᵢ / Σ nᵢ
```

With equal groups the two agree. With unequal ones they can part, enough even to turn a comparison round: a machine that is better on every product can look worse overall because it was given more of the hard one. That is Simpson's paradox, and the cells beside the margins are how you catch it.

## Example

A coating plant runs two lines, A and B, on three shifts. An engineer measures 4 panels per line and shift, 24 in all, and records the coating thickness (µm) and the oven temperature (°C):

| Line | Shift | Thickness (µm) | Oven temperature (°C) |
| --- | --- | --- | --- |
| A | 1 | 51.7 · 49.8 · 50.2 · 52.1 | 182.8 · 181.9 · 182.6 · 183.4 |
| A | 2 | 52.2 · 51.0 · 51.9 · 50.7 | 183.2 · 182.4 · 181.5 · 181.1 |
| A | 3 | 50.4 · 51.2 · 50.8 · 50.9 | 180.9 · 181.5 · 181.6 · 181.1 |
| B | 1 | 52.0 · 53.1 · 54.5 · 51.2 | 184.0 · 188.0 · 185.9 · 184.5 |
| B | 2 | 53.6 · 53.3 · 53.2 · 51.3 | 185.4 · 189.1 · 186.9 · 185.1 |
| B | 3 | 55.4 · 55.5 · 57.1 · 54.5 | 187.5 · 186.4 · 188.8 · 184.3 |

Mean thickness by line and shift:

| Line | Shift 1 | Shift 2 | Shift 3 | All |
| --- | --- | --- | --- | --- |
| A | 50.95 | 51.45 | 50.83 | 51.08 |
| B | 52.70 | 52.85 | 55.63 | 53.73 |
| All | 51.83 | 52.15 | 53.23 | 52.40 |

Standard deviation of the thickness:

| Line | Shift 1 | Shift 2 | Shift 3 | All |
| --- | --- | --- | --- | --- |
| A | 1.12 | 0.71 | 0.33 | 0.77 |
| B | 1.43 | 1.05 | 1.08 | 1.77 |
| All | 1.51 | 1.12 | 2.67 | 1.90 |

Line B coats 2.65 µm thicker than line A on average. The cells say where: shifts 1 and 2 of line B average 52.70 and 52.85 µm, while its shift 3 averages 55.63. Line A shows nothing of the kind, 50.83 µm on shift 3. So the "All" row, where shift 3 looks only about 1 µm high, hides a problem that belongs to one line on one shift.

The spreads tell the same story from another side. Within a cell the standard deviation is about 1 µm, but all of shift 3 together has 2.67 µm, because it mixes two lines that sit almost 5 µm apart.

## How to read the results

### In plain words

Line B lays a thicker coat than line A, 53.73 against 51.08 micrometers on average. Most of that comes from one place: line B on its third shift, at 55.63, while its other two shifts sit near 53. Line A's third shift is no thicker than the rest, so the cause is something line B does on that shift, not the shift itself. Each group holds only 4 panels, so measure more before changing anything, and run a test that tells a real difference from luck.

### The details

- **Read the cells before the margins.** A margin averages over the other factor and can hide or invent a difference.
- **Look at N in every cell.** A mean of 4 values with a standard deviation of 1 µm moves by about 0.5 µm by chance alone (s/√n).
- **Compare the spread within cells with the spread of a margin.** A margin's standard deviation adds the differences between its cells to the scatter within them, so a margin much wider than its cells is a sign that the cells sit at different levels.
- **Test before acting.** For one factor, [one-way ANOVA](learn:one-way-anova) compares the means and the [test for equal variances](learn:test-for-equal-variances) the spreads. For two or three, the [general linear model](learn:general-linear-model) separates each factor's effect from their interaction, and stays fair when the groups differ in size.

## Common mistakes

- **Averaging the averages.** The mean of the cells' means equals the overall mean only when every cell holds the same number of values.
- **Quoting a mean with no count.** An average of 2 parts and one of 200 look the same in a table.
- **Slicing until something stands out.** Three factors of five levels make 125 cells, and the highest of 125 is high by luck alone. Decide what to compare before looking.
- **Forgetting the missing values.** Add N* to see which groups lost readings; if one lost many, ask why.

## Frequently asked questions

### What is the difference between tabulated statistics and descriptive statistics?

[Descriptive statistics](learn:descriptive-statistics) summarizes whole columns. Tabulated statistics gives the same numbers for every group and combination of groups, arranged so you can compare them.

### What does StatLab give?

Stat › Tables › Tabulated statistics takes one to three factors, up to 20 numeric columns and any of 14 statistics. One factor gives one table per column, a line for each level and a statistic in each column; two factors one table per statistic, rows by columns with the margins; three factors those tables for each level of the third and for all of them. Rows missing a factor are left out and counted.

### Why is a cell shown as a star?

It has no value to work from: the combination never occurred, or a standard deviation was asked of a single value.

### How many factors should I use?

One or two, most of the time. With three, each cell rests on few values and the tables are hard to read; a [heatmap](learn:heatmap) or an [interaction plot](learn:interaction-plot) shows two factors faster.
