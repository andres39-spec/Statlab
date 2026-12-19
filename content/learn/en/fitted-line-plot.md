---
title: Fitted line plot: simple linear regression with an example
description: How a fitted line plot shows a simple linear or quadratic regression, how to read the equation, S, R² and prediction bands, and when a line is not enough.
slug: fitted-line-plot
category: regression
tools: stat.regression.fitted-line
related: regression-analysis, scatterplot, correlation, nonlinear-regression, orthogonal-regression
updated: 2026-12-02
---

A **fitted line plot** draws your data as a scatterplot with the least-squares regression line through it, and prints the equation, S and R² beside it. It is simple linear regression as a picture: one predictor, one response, and a line (or a curve, if you choose a quadratic or cubic model) that you can check by eye against the points.

## In plain words

A fitted line plot draws your data as dots, one setting against one result, and puts through them the straight line that comes closest to all the dots at once. The line's equation tells you how much the result changes for each step in the setting, and the dots' scatter around the line tells you how far a single part can stray from it. You can check by eye whether a straight line really fits.

## When to use it

- You want to know how one variable changes with another: clamp force with torque, hardness with tempering temperature, drift with time.
- You need a calibration or conversion equation from one predictor.
- You want to see whether a straight line is good enough, or whether the data bend.
- You want prediction bands to show how far individual values scatter around the line.

With two or more predictors, use [regression analysis](learn:regression-analysis). When both variables carry measurement error, as when you compare two gages, use [orthogonal regression](learn:orthogonal-regression). For a curve with a known physical form, such as exponential decay, see [nonlinear regression](learn:nonlinear-regression).

## How it works

Least squares picks the slope and intercept that make the sum of squared vertical distances from the points to the line as small as possible:

```formula
b₁ = Σ(xᵢ − x̄)(yᵢ − ȳ) / Σ(xᵢ − x̄)²        b₀ = ȳ − b₁x̄
```

The plot reports:

- **The equation** ŷ = b₀ + b₁x.
- **S**, the standard deviation of the points around the line: √(SSE / (n − 2)).
- **R²**, the share of the variation in y explained by the line, and **R²(adj)**.
- An **ANOVA table** whose F test asks whether the slope differs from zero.

A good plot also draws two pairs of bands. The **confidence band** shows where the true mean line probably lies; the **prediction band** shows where a single new observation will probably fall. At a value x₀, with Sxx = Σ(xᵢ − x̄)² and t the 97.5th percentile of the t distribution with n − 2 degrees of freedom:

```formula
95% PI = ŷ₀ ± t · S · √(1 + 1/n + (x₀ − x̄)²/Sxx)
```

The confidence interval has the same form without the "1 +" under the root, so it is always narrower.

A **quadratic** model adds an x² term (ŷ = b₀ + b₁x + b₂x²). Choose it when the residuals bend and when its x² term is significant, not just because R² rises: R² always rises when you add a term.

## Example

An assembly line tightens M10 bolts by torque, but the design calls for clamp force. A technician tightens 16 bolts on a load cell, two at each torque from 20 to 55 N·m, and records the clamp force (kN):

| Torque (N·m) | 20 | 20 | 25 | 25 | 30 | 30 | 35 | 35 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Clamp force (kN) | 9.6 | 9.0 | 12.2 | 12.6 | 15.6 | 15.2 | 17.0 | 16.6 |
| **Torque (N·m)** | **40** | **40** | **45** | **45** | **50** | **50** | **55** | **55** |
| Clamp force (kN) | 20.9 | 21.9 | 22.3 | 21.0 | 23.5 | 26.9 | 27.4 | 25.1 |

```chart
{"type": "scatter", "title": "Clamp force versus tightening torque, with fitted line", "x": [20, 20, 25, 25, 30, 30, 35, 35, 40, 40, 45, 45, 50, 50, 55, 55], "y": [9.6, 9.0, 12.2, 12.6, 15.6, 15.2, 17.0, 16.6, 20.9, 21.9, 22.3, 21.0, 23.5, 26.9, 27.4, 25.1], "fit": true, "xLabel": "Torque (N·m)", "yLabel": "Clamp force (kN)"}
```

The fitted line:

```formula
Clamp force = 0.157 + 0.4905 · Torque
```

S = 1.202 kN, R² = 96.15%, R²(adj) = 95.87%.

| Source | DF | SS | MS | F | P |
| --- | --- | --- | --- | --- | --- |
| Regression | 1 | 505.19 | 505.19 | 349.62 | < 0.001 |
| Error | 14 | 20.23 | 1.445 | | |
| Total | 15 | 525.42 | | | |

The slope's standard error is 0.0262 (t = 18.70), and the intercept, 0.157 with a standard error of 1.029, is not distinguishable from zero (p = 0.881), as physics expects: no torque, no clamp force.

At the specified torque of 40 N·m the line predicts 19.78 kN. The 95% confidence interval for the mean clamp force is 19.12 to 20.44 kN, but the 95% prediction interval for a single bolt is 17.11 to 22.44 kN, with t = 2.145 for 14 degrees of freedom.

A quadratic model gives a Torque² coefficient of −0.00374 with p = 0.161 and lowers S only to 1.153 kN, so the straight line is enough.

## How to read the results

### In plain words

Each extra newton-meter of torque adds about 0.49 kilonewtons of clamp force, and with no torque the line passes close to zero force, as it should. The line accounts for 96% of how the clamp forces vary. At the specified 40 newton-meters, the average bolt clamps about 19.8 kilonewtons, but single bolts range from about 17.1 to 22.4, because friction varies from bolt to bolt and no torque setting removes it. The scatter also grows at higher torque, so single bolts there stray more than that range suggests. If clamp force matters for each bolt, tightening by torque alone is not enough.

### The details

- **The slope is the answer to most questions.** Each extra N·m adds about 0.49 kN of clamp force.
- **S and the prediction band tell you what to expect for one part.** At 40 N·m, single bolts range over about ±2.7 kN, roughly ±13% of the mean. That scatter comes from friction, and no torque setting removes it.
- **Look at the residuals, not only the line.** Here the scatter grows with torque: the residuals have a root mean square of about 0.55 kN from 20 to 35 N·m and about 1.49 kN from 40 to 55 N·m. The prediction band assumes constant spread, so it is too wide at low torque and too narrow at high torque. Bolt friction scatters in proportion to the load, which explains the funnel.
- **R² depends on the range of x.** Testing only from 38 to 42 N·m would give the same scatter but a far lower R². Judge the fit by S, not R².
- **A significant slope is not a strong relation.** With many points, even a weak slope gets a tiny p-value. Read the size of the slope and S.

## Common mistakes

- **Using the confidence band as if it held individual parts.** It describes the mean line. For a part against a limit, use the prediction band.
- **Adding a quadratic term because R² rose.** Check that its p-value is small and that the residuals of the straight line actually bend.
- **Swapping x and y.** Regressing torque on clamp force gives a different line. Put the variable you set or know on x and the one you predict on y.
- **Extrapolating past the data.** Above 55 N·m the bolt may yield and the line stops applying.
- **Fitting a line to two clouds.** If the points form two clusters, the line merely connects them; investigate the clusters instead.

## Frequently asked questions

### What is the difference between a fitted line plot and a scatterplot?

A [scatterplot](learn:scatterplot) only shows the points. A fitted line plot adds the regression line, its equation, S, R² and, optionally, confidence and prediction bands.

### How is R² related to the correlation coefficient?

For a straight line with one predictor, R² is the square of Pearson's [correlation](learn:correlation) r. Here r = 0.981 and R² = 0.9615.

### Should I force the line through zero?

Usually not, even when physics says it should pass through the origin. Fit the intercept and check whether it differs from zero, as in the example. Forcing it changes the meaning of R² and can bias the slope if the relation bends near zero.

### When should I use a quadratic or cubic model?

When the residuals of the straight line show a curve and the higher-order term is significant. Keep cubic models for cases with a clear reason; they bend wildly outside the data.
