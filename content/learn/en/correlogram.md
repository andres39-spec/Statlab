---
title: Correlogram: a correlation matrix shown as a color grid
description: What a correlogram shows, how correlations are colored and ordered, which ones are significant, and a coating-line example with six variables and 30 runs.
slug: correlogram
category: graphs
tools: graph.advanced.correlogram
related: correlation, matrix-plot, heatmap, principal-components, autocorrelation, cluster-variables
updated: 2026-12-25
---

A **correlogram** shows a correlation matrix as a grid of colored cells: one row and one column per variable, and in each cell a color for the correlation between that pair. Strong positive correlations take one hue, strong negative ones another, and values near zero stay pale, so a table of 15, 45 or 100 correlations can be scanned at a glance. It is a screening tool: it tells you which pairs to look at in a [scatterplot](learn:scatterplot) and which variables travel together. In time series work, "correlogram" also names a different plot: the [autocorrelation](learn:autocorrelation) of one series against its own past, by lag. This article covers the correlation-matrix version.

## In plain words

When you have many measurements, checking how each pair rises and falls together means dozens of numbers. A correlogram shows them all as a grid of colored squares, one row and one column per measurement: a square is dark in one color when the pair rises together, dark in another color when one rises as the other falls, and pale when the two are not linked. You can scan the whole grid at a glance and pick the few pairs worth a closer look.

## When to use it

- You have five or more numeric variables measured on the same items and want an overview of how they relate.
- You need to pick candidates for a [regression](learn:regression-analysis) or a [matrix plot](learn:matrix-plot) from a long list of process variables.
- You want to find groups of variables that move together, which may measure the same underlying thing, before a [principal components](learn:principal-components) analysis.
- You check for collinearity between inputs before a model.

## How it works

1. Compute the Pearson [correlation](learn:correlation) r for every pair of variables, using the rows where both are present.
2. Arrange them in a square matrix. The diagonal is 1 and the matrix is symmetric, so many correlograms show only one triangle.
3. Color each cell on a diverging scale: for example, dark blue at −1, pale gray at 0 and dark orange at +1. Some versions draw a circle or ellipse in each cell, sized or shaped by |r|.
4. Print r in each cell, and optionally mark which correlations differ significantly from zero.
5. Order the variables so related ones sit next to each other, by subject or by a clustering of the correlations.

A correlation is significantly different from zero at the 5% level (two-sided) when |r| exceeds a critical value that depends on the number of rows n:

```formula
r_crit = t / √(t² + n − 2),   with t = t(0.975, n − 2)
```

For n = 30, t(0.975, 28) = 2.048 and r_crit = 0.361.

**Allow for how many pairs you looked at.** Every extra pair is another chance for luck to look like a link: with m pairs tested at level α and nothing related, about m·α of them pass anyway. Holm's method corrects for it. Sort the p-values from the smallest, multiply the smallest by m, the next by m − 1 and so on, never letting one fall below the one before it (or rise above 1):

```formula
p̃₍ᵢ₎ = max over j ≤ i of min( (m − j + 1) · p₍ⱼ₎, 1 )
```

A pair whose Holm p-value is below α is a finding even after looking at all m; a pair that passes only on its own p-value is a lead to check with new data.

## Example

A painting line logs six variables for each of 30 runs: shop humidity (%), shop temperature (°C), paint viscosity (cP), coating thickness (µm), cure time (min) and adhesion (MPa). The runs, invented for this lesson, are listed at the end of the example. The correlation matrix (lower triangle):

| | Humidity | Shop temp. | Viscosity | Thickness | Cure time |
| --- | --- | --- | --- | --- | --- |
| Shop temp. | 0.11 | | | | |
| Viscosity | −0.20 | **−0.58** | | | |
| Thickness | 0.05 | **−0.45** | **0.84** | | |
| Cure time | 0.15 | 0.03 | 0.21 | 0.15 | |
| Adhesion | **−0.70** | −0.25 | **0.53** | **0.38** | 0.00 |

Bold values exceed 0.361 in absolute value, so they are significant at the 5% level. As a correlogram, the grid shows two orange cells (viscosity with thickness at 0.84, the darkest, and viscosity with adhesion at 0.53), three blue ones (humidity with adhesion at −0.70, shop temperature with viscosity at −0.58 and with thickness at −0.45) and a mostly pale cure-time row and column.

The pattern suggests two separate stories:

- **A temperature chain.** A warmer shop thins the paint (−0.58), thinner paint gives a thinner coat (0.84), and the thinner coat goes with lower adhesion (0.38). Shop temperature's direct correlation with adhesion (−0.25) is weaker, as you would expect at the far end of a chain.
- **Humidity on its own.** Humidity has the strongest link to adhesion (−0.70) but is almost unrelated to the other inputs, so it is a separate cause to investigate.
- **Cure time** shows no relation to anything, within the range the line ran.

With 15 pairs tested at 5%, you would expect about 0.75 false alarms by chance alone. Holm's method says which links stand even so: viscosity with thickness, humidity with adhesion, shop temperature with viscosity, and viscosity with adhesion (p = 0.003, Holm's p = 0.032). Two pass only on their own: shop temperature with thickness (p = 0.012, Holm's 0.135) and thickness with adhesion (0.38: p = 0.037, Holm's 0.37). The last is a step of the temperature chain above, so that step is a lead to check with new runs, not a finding. The strong correlations deserve a scatterplot too: a single odd run can create or hide a correlation.

| Run | Humidity | Shop temp. | Viscosity | Thickness | Cure time | Adhesion |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 49.1 | 21.7 | 90.0 | 43.7 | 21.7 | 6.70 |
| 2 | 53.6 | 23.0 | 78.4 | 36.4 | 19.9 | 5.18 |
| 3 | 50.3 | 24.3 | 86.7 | 41.5 | 20.4 | 6.47 |
| 4 | 42.1 | 25.0 | 76.7 | 35.7 | 19.0 | 6.59 |
| 5 | 50.4 | 22.1 | 91.6 | 41.2 | 21.6 | 5.81 |
| 6 | 54.0 | 21.5 | 92.7 | 44.7 | 18.2 | 6.41 |
| 7 | 54.1 | 23.6 | 91.0 | 43.7 | 21.0 | 6.56 |
| 8 | 53.2 | 22.2 | 90.8 | 42.8 | 20.8 | 7.26 |
| 9 | 55.0 | 21.7 | 87.6 | 42.2 | 19.7 | 5.29 |
| 10 | 45.5 | 23.5 | 83.9 | 38.7 | 20.6 | 6.15 |
| 11 | 62.1 | 22.2 | 84.9 | 43.2 | 18.9 | 5.34 |
| 12 | 49.9 | 20.0 | 87.7 | 41.5 | 19.9 | 6.51 |
| 13 | 57.6 | 27.7 | 86.1 | 38.8 | 22.4 | 6.16 |
| 14 | 51.5 | 21.8 | 87.7 | 40.1 | 18.6 | 6.89 |
| 15 | 57.9 | 21.9 | 79.8 | 40.0 | 19.9 | 6.07 |
| 16 | 48.4 | 27.6 | 82.2 | 40.6 | 17.8 | 6.70 |
| 17 | 47.1 | 18.9 | 91.6 | 40.0 | 18.9 | 6.35 |
| 18 | 42.8 | 23.1 | 90.8 | 41.7 | 19.3 | 7.05 |
| 19 | 60.5 | 22.6 | 84.6 | 39.9 | 20.7 | 5.90 |
| 20 | 54.6 | 23.3 | 88.2 | 41.6 | 21.1 | 5.74 |
| 21 | 52.2 | 24.1 | 78.2 | 38.3 | 19.9 | 5.32 |
| 22 | 41.9 | 18.7 | 86.6 | 39.8 | 19.3 | 7.60 |
| 23 | 60.8 | 25.3 | 75.5 | 34.2 | 18.3 | 4.43 |
| 24 | 49.1 | 26.4 | 74.5 | 34.9 | 19.3 | 5.77 |
| 25 | 49.9 | 27.1 | 78.7 | 37.5 | 20.5 | 6.21 |
| 26 | 59.8 | 21.0 | 86.9 | 40.6 | 20.1 | 6.03 |
| 27 | 46.2 | 18.6 | 92.2 | 41.0 | 20.6 | 7.01 |
| 28 | 64.3 | 23.9 | 76.8 | 38.4 | 20.8 | 4.89 |
| 29 | 51.8 | 22.4 | 82.9 | 38.1 | 21.0 | 6.22 |
| 30 | 44.4 | 24.7 | 84.5 | 39.3 | 19.8 | 7.39 |

## How to read the results

### In plain words

Two separate stories show up. A warmer shop thins the paint, thinner paint gives a thinner coat, and thinner coats go with weaker adhesion. Humidity, on its own, has the strongest link to weak adhesion and is barely linked to anything else, so it is a separate cause to look into. Cure time is linked to nothing, at least within the range the line ran. With this many pairs, one or two links can appear by luck. Allowing for that, the link between a thinner coat and weaker adhesion is only a lead to check with new runs, while the others in the story stand. Look at a scatterplot of each before acting.

### The details

- **Color intensity** shows strength; **hue** shows direction. Pale cells mean little linear relationship.
- **Blocks of strong color** among neighboring variables mark groups that move together.
- **The row of the output** shows which inputs relate to it; the cells among inputs show collinearity.
- **Significance** depends on n. With 300 runs, r = 0.12 is significant but tiny in practice; with 10 runs, r = 0.6 may not be significant.

## Common mistakes

- **Skipping the scatterplots.** r measures only straight-line relationships and is sensitive to outliers. A curve can give r near 0.
- **Treating every significant cell as a finding.** With many pairs, some will pass by chance. Confirm the important ones.
- **Reading cause into correlation.** The temperature chain above is a hypothesis, not a proof.
- **Using a rainbow scale.** A diverging scale with a neutral middle makes sign and strength readable.
- **Mixing very different sample sizes.** If missing values differ by variable, each cell may rest on a different number of rows.

## Frequently asked questions

### What does StatLab give?

Graph › Advanced plots › Correlogram takes 2 to 50 columns and draws one triangle or the full square, by Pearson's r or Spearman's ρ, in the worksheet's order or clustered. Bold marks a pair whose own p-value is below the level of significance, and a dot one that stays below it by Holm's method. Tables give the number of pairs below the level beside the number expected by chance alone, the critical |r|, and each pair's correlation, interval, p-value and Holm p-value, the strongest first.

### What is a correlogram?

A graphical correlation matrix: a grid of colored cells, one per pair of variables, with color showing the sign and strength of the correlation. In time series analysis, the same word also names the plot of a series' autocorrelations by lag.

### How do I know which correlations are significant?

Compare |r| with the critical value for your sample size, r_crit = t / √(t² + n − 2), or use the p-values from a [correlation](learn:correlation) analysis. For 30 rows, |r| above 0.361 is significant at the 5% level.

### What is the difference between a correlogram and a matrix plot?

A correlogram gives one number and color per pair, so it scales to many variables. A [matrix plot](learn:matrix-plot) shows the full scatterplot for each pair, which reveals curves and outliers but only works for a handful of variables. Use the correlogram to choose which pairs to plot.

### Why are the variables reordered?

Placing correlated variables next to each other turns scattered cells into visible blocks. Ordering by clustering does this automatically.
