---
title: Variability chart: compare spread across nested factors
description: What a variability chart shows, how to read cell means and the standard deviation chart, and a worked example with fill volume by filler and nozzle.
slug: variability-chart
category: quality-tools
tools: stat.quality.variability
related: multi-vari-chart, boxplot, test-for-equal-variances, one-way-anova, gage-rr-crossed
updated: 2026-12-24
---

A **variability chart** plots every observation grouped by a hierarchy of factors, such as machine, then head, then part. For each combination of factor levels (a cell) it shows the individual values, their mean and their spread, usually with a second chart of the cell standard deviations underneath. It shows at a glance which groups differ in level, which differ in spread, and at which level of the hierarchy the variation enters.

## In plain words

When values pass through several layers, such as a filler, then a nozzle, then a bottle, it helps to see where the variation comes in. A variability chart groups every value by those layers and shows each group's values, average and spread side by side, like a family tree where each branch shows its own members. At a glance you see which groups sit higher or lower and which scatter more.

## When to use it

- Your data come from a structure of nested or crossed factors: lines and stations, fillers and nozzles, molds and cavities, operators and parts.
- You want to see differences in spread, not only differences in averages.
- You are looking at a gage study and want to see each operator's readings on each part.
- You want a picture to go with an [ANOVA](learn:one-way-anova) or a [test for equal variances](learn:test-for-equal-variances), so nobody has to trust the p-values blindly.

## How it works

1. **Arrange the factors from the outside in.** Put the broadest factor first (filler), then the factor inside it (nozzle). The x-axis lists every cell, grouped by the outer factor.
2. **Plot each observation** in its cell, so you can see every value, not just a summary.
3. **Mark the cell means** and, if helpful, the means of the outer groups.
4. **Plot the cell standard deviations** in a second chart below, on the same x-axis. A cell with a tall bar varies more than the others.

For each cell with values x₁ … xₙ:

```formula
Cell mean = (x₁ + … + xₙ) / n
Cell SD = √( Σ (xᵢ − x̄)² / (n − 1) )
```

The chart answers three questions in order. Do the outer groups differ in level? Do the inner groups within each outer group differ in level? Does any cell differ in spread?

## Example

A juice plant fills 500 mL bottles on two rotary fillers, each with many nozzles. The line target is 501.0 mL, but the plant uses more juice than the bottles shipped can explain, a sign of overfilling. The quality technician takes 5 consecutive bottles from each of three nozzles on each filler and measures the fill volume (mL).

| Filler | Nozzle | Bottles (mL) | Mean | SD |
| --- | --- | --- | --- | --- |
| 1 | 1 | 500.8, 501.3, 500.5, 501.0, 500.9 | 500.90 | 0.29 |
| 1 | 2 | 501.2, 500.7, 501.0, 501.4, 500.8 | 501.02 | 0.29 |
| 1 | 3 | 500.6, 501.1, 500.9, 500.4, 501.0 | 500.80 | 0.29 |
| 2 | 1 | 501.5, 501.0, 501.3, 501.7, 501.2 | 501.34 | 0.27 |
| 2 | 2 | 501.1, 501.6, 501.4, 500.9, 501.3 | 501.26 | 0.27 |
| 2 | 3 | 502.9, 500.8, 503.6, 501.4, 504.1 | 502.56 | 1.42 |

```chart
{"type": "boxplot", "title": "Fill volume by filler and nozzle", "groups": [{"name": "F1 N1", "values": [500.8, 501.3, 500.5, 501.0, 500.9]}, {"name": "F1 N2", "values": [501.2, 500.7, 501.0, 501.4, 500.8]}, {"name": "F1 N3", "values": [500.6, 501.1, 500.9, 500.4, 501.0]}, {"name": "F2 N1", "values": [501.5, 501.0, 501.3, 501.7, 501.2]}, {"name": "F2 N2", "values": [501.1, 501.6, 501.4, 500.9, 501.3]}, {"name": "F2 N3", "values": [502.9, 500.8, 503.6, 501.4, 504.1]}], "yLabel": "Fill volume (mL)"}
```

```chart
{"type": "bar", "title": "Standard deviation of fill volume by filler and nozzle", "categories": ["F1 N1", "F1 N2", "F1 N3", "F2 N1", "F2 N2", "F2 N3"], "values": [0.29, 0.29, 0.29, 0.27, 0.27, 1.42], "yLabel": "Standard deviation (mL)"}
```

Filler 1 averages 500.91 mL; filler 2 averages 501.72 mL. All 30 bottles together have a standard deviation of 0.83 mL. Without nozzle 3 of filler 2, the other 25 bottles have a standard deviation of 0.33 mL, and the five ordinary nozzles share a pooled within-nozzle standard deviation of about 0.28 mL.

## How to read the results

### In plain words

One nozzle stands out: nozzle 3 on filler 2 scatters about five times as much as the others, jumping from 500.8 to 504.1 mL, typical of a worn or sticky fill valve, and it makes up most of the variation in the whole sample. Apart from it, filler 2 runs about 0.4 mL higher than filler 1, a setting problem rather than chance. The ordinary nozzles on each filler agree with each other. That calls for two actions: repair nozzle 3's valve, then bring filler 2 back to its 501.0 mL target. Five bottles per nozzle show only big differences like these.

### The details

- **One cell has a different spread.** Nozzle 3 on filler 2 has a standard deviation of 1.42 mL, about five times the others. Its values jump from 500.8 to 504.1 mL. A worn or sticky fill valve behaves like this. That one nozzle makes up most of the variation in the whole sample.
- **The fillers differ in level.** Even leaving out the bad nozzle, filler 2 runs about 0.4 mL higher than filler 1 (nozzles 1 and 2 average about 501.3 mL against about 500.9 mL). That is a setting, not a random effect.
- **Within a filler, the good nozzles agree.** Nozzle means on filler 1 range from 500.80 to 501.02 mL, a span smaller than the bottle-to-bottle spread, so there is no evidence of nozzle-to-nozzle differences there.
- **Two separate actions.** Repair the fill valve on nozzle 3 of filler 2, which attacks the spread. Then bring filler 2 back to the 501.0 mL target, which attacks the level. Both changes reduce the overfill.
- **Five bottles per cell is a small sample.** A standard deviation from 5 values is rough. A difference of five times is clear, but a difference of 20% would not be. Use a [test for equal variances](learn:test-for-equal-variances) when the gap is less obvious.
- **What StatLab prints.** Stat › Quality Tools › Variability chart with Volume as the response, Filler and Nozzle as nested factors and the standard deviation chart below gives each nozzle's mean and standard deviation (nozzle 3 of filler 2: 502.5600 and 1.4153 mL; the others 0.2702 to 0.2915 mL), the fillers' means 500.9067 and 501.7200 mL, and the nested model's variance components: filler 28.88%, nozzle within filler 23.01% and bottles within a nozzle 48.10%. The bad nozzle's swings swell both the bottle-to-bottle share and the nozzle's, which is why the chart, not the shares alone, shows where the problem is.

## Common mistakes

- **Looking only at the means.** A cell whose mean is on target can still be the worst one, because its values swing both ways. Always read the standard deviation chart.
- **Mixing the order of factors.** Putting nozzle outside filler makes "nozzle 1" look like one thing when it is really two different nozzles on two machines. Nest the factors the way the process is built.
- **Too few values per cell.** With 2 or 3 values per cell, the standard deviations jump around and the chart can mislead. Aim for at least 5.
- **Treating the chart as proof.** It shows where to look. Confirm a suspected cause by fixing it and checking that the spread drops.

## Frequently asked questions

### What is the difference between a variability chart and a boxplot?

A boxplot summarizes each group by its quartiles. A variability chart arranges groups in a hierarchy of factors, shows individual values and adds a chart of standard deviations. With few values per cell, the individual points are more honest than a box.

### What is the difference between a variability chart and a multi-vari chart?

They are close relatives. A [multi-vari chart](learn:multi-vari-chart) is organized around families of variation (within-piece, piece-to-piece, time-to-time) and connects averages to show shifts. A variability chart focuses on comparing every cell's level and spread across nested factors.

### Can I use a variability chart for a gage study?

Yes, and it is a common use. Put operator outside and part inside, plot each operator's repeat readings for each part, and read the standard deviation chart for repeatability. For the numbers, run a [crossed gage R&R study](learn:gage-rr-crossed).

### Does a variability chart need balanced data?

No. Cells can have different numbers of values. The standard deviations of small cells are less reliable, so give them less weight when you compare.
