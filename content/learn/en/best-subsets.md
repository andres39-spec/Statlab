---
title: Best subsets regression: choosing predictors with Mallows' Cp
description: How best subsets regression compares every combination of predictors, how to read R², adjusted R², predicted R², S and Mallows' Cp, with a worked example.
slug: best-subsets
category: regression
tools: stat.regression.best-subsets
related: regression-analysis, fitted-line-plot, partial-least-squares, correlation, matrix-plot
updated: 2026-12-02
---

**Best subsets regression** fits a regression model for every combination of your candidate predictors and lists the best few of each size, so you can see which inputs earn their place before you settle on one model. It does not pick the final model for you. It gives you a short list, with statistics such as adjusted R² and Mallows' Cp, to choose from with engineering judgment.

## In plain words

When five settings might each affect a result, which ones belong in your formula? Best subsets tries every combination, each setting alone, every pair, every trio and so on, and lists the few best of each size. You see how much each extra setting really adds, so you can stop where adding more no longer helps. It gives you a short list to choose from with your knowledge of the process, not a final answer.

## When to use it

- You have five to fifteen candidate predictors, often from historical process records, and do not know which ones matter.
- Several predictors are related to each other, and you want to see which one of a related group works best.
- You want a check on stepwise regression, which adds or removes one term at a time and can miss a good combination.
- You want a small model that predicts nearly as well as the full one, because every predictor in the model is one more thing to control and measure.

With k candidates there are 2ᵏ − 1 models, so the method suits a modest number of predictors. With dozens of correlated predictors, look at [partial least squares](learn:partial-least-squares) instead.

## How it works

For each model size (1 predictor, 2 predictors, and so on), the method fits every combination by least squares, as in [regression analysis](learn:regression-analysis), and keeps the one or two with the highest R². For each, it reports:

- **R²**: the share of variation explained. It always rises with more terms, so use it only to compare models of the same size.
- **R²(adj)**: R² penalized for the number of terms. It can fall when a term adds little.
- **R²(pred)**: how well the model predicts each row when that row is left out of the fit. It exposes overfitting.
- **S**: the standard deviation of the residuals, in the response's units.
- **Mallows' Cp**: compares the model's error with the error of the full model, which serves as the estimate of pure noise:

```formula
Cp = SSEₚ / MSE(full) − (n − 2p)
```

Here SSEₚ is the error sum of squares of the candidate model, p the number of its coefficients including the constant, and MSE(full) the mean square error of the model with all predictors. A model that leaves out nothing important has Cp close to p. A Cp far above p means the model is biased: it misses a term that matters. The full model always has Cp = p exactly, so Cp cannot judge it.

## Example

A molding cell has 20 runs of process records for a polypropylene cover, with five candidate predictors and the measured warpage (mm):

| Run | Melt (°C) | Mold (°C) | Hold pressure (MPa) | Hold time (s) | Cooling (s) | Warpage (mm) |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 216 | 45 | 51 | 2.7 | 25 | 1.92 |
| 2 | 221 | 60 | 58 | 3.7 | 24 | 1.79 |
| 3 | 235 | 65 | 64 | 3.4 | 15 | 2.01 |
| 4 | 214 | 40 | 69 | 3.9 | 17 | 2.10 |
| 5 | 209 | 45 | 86 | 5.2 | 15 | 1.90 |
| 6 | 234 | 75 | 78 | 4.0 | 21 | 1.41 |
| 7 | 218 | 45 | 64 | 4.0 | 11 | 2.29 |
| 8 | 214 | 45 | 51 | 2.8 | 11 | 2.54 |
| 9 | 233 | 80 | 56 | 3.5 | 16 | 1.84 |
| 10 | 233 | 65 | 90 | 4.9 | 14 | 1.63 |
| 11 | 232 | 55 | 68 | 4.5 | 23 | 1.87 |
| 12 | 229 | 60 | 78 | 4.8 | 21 | 1.71 |
| 13 | 229 | 65 | 52 | 2.8 | 18 | 2.15 |
| 14 | 226 | 50 | 51 | 3.2 | 20 | 2.12 |
| 15 | 225 | 45 | 84 | 5.6 | 20 | 1.77 |
| 16 | 234 | 70 | 74 | 5.3 | 22 | 1.47 |
| 17 | 236 | 65 | 62 | 2.6 | 24 | 1.79 |
| 18 | 236 | 60 | 63 | 4.1 | 12 | 2.35 |
| 19 | 238 | 75 | 54 | 3.3 | 19 | 1.79 |
| 20 | 225 | 60 | 57 | 3.2 | 12 | 2.16 |

In these records melt and mold temperature move together (correlation 0.82), and so do hold pressure and hold time (0.87), because operators tend to change them as a pair. The best two models of each size:

| Vars | Predictors | R² (%) | R²(adj) (%) | R²(pred) (%) | Cp | S (mm) |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | Cooling | 40.1 | 36.8 | 25.6 | 137.1 | 0.2285 |
| 1 | Hold pressure | 30.7 | 26.9 | 16.3 | 161.1 | 0.2457 |
| 2 | Hold pressure, Cooling | 71.5 | 68.2 | 61.7 | 58.7 | 0.1620 |
| 2 | Hold time, Cooling | 61.5 | 57.0 | 48.8 | 84.3 | 0.1884 |
| 3 | Mold, Hold pressure, Cooling | 92.4 | 91.0 | 88.6 | 7.4 | 0.0862 |
| 3 | Mold, Hold time, Cooling | 84.5 | 81.5 | 76.7 | 27.7 | 0.1234 |
| 4 | Melt, Mold, Hold pressure, Cooling | 94.5 | 93.0 | 89.8 | 4.1 | 0.0759 |
| 4 | Mold, Hold pressure, Hold time, Cooling | 92.4 | 90.4 | 86.2 | 9.4 | 0.0890 |
| 5 | All five | 94.5 | 92.6 | 88.4 | 6.0 | 0.0783 |

```chart
{"type": "lines", "title": "Adjusted and predicted R² of the best model of each size", "x": ["1", "2", "3", "4", "5"], "series": [{"name": "R²(adj)", "y": [36.8, 68.2, 91.0, 93.0, 92.6]}, {"name": "R²(pred)", "y": [25.6, 61.7, 88.6, 89.8, 88.4]}], "xLabel": "Number of predictors", "yLabel": "Percent"}
```

The four-predictor model with melt temperature, mold temperature, hold pressure and cooling time stands out: it has the highest adjusted and predicted R², the smallest S, and Cp = 4.1, close to its p = 5. Fitted on its own, it gives:

```formula
Warpage = 2.536 + 0.00845·Melt − 0.01634·Mold − 0.01372·Hold pressure − 0.03705·Cooling
```

All four terms have p-values below 0.05 (melt temperature is the weakest, at 0.031), and the VIFs of melt and mold temperature are about 3.2 because of their correlation. The AICc and BIC criteria described in [regression analysis](learn:regression-analysis) point to the same model.

## How to read the results

### In plain words

Three settings explain most of the warpage: mold temperature, hold pressure and cooling time together account for about 92% of it, where the best single setting explains only about 40%. Adding melt temperature lifts that a little, to about 94.5%, and is still worth it; adding the fifth setting helps no more. Hold pressure and hold time rise and fall together in these records, so the data cannot say which one really acts; settle that with an experiment.

### The details

- **Look for the elbow.** R²(adj) climbs steeply up to three predictors, then barely moves. A model past the elbow buys little prediction for an extra input to control.
- **Compare Cp with p.** The three-predictor model has Cp = 7.4 against p = 4, a sign that it leaves out something real (melt temperature). The four-predictor model's 4.1 is close to its 5.
- **Read pairs of similar models.** Hold pressure and hold time compete for the same slot: once hold pressure is in, hold time adds nothing (compare the two four-predictor rows). The data cannot fully separate them, so confirm which one acts with an experiment.
- **Prefer R²(pred) to R²(adj) when they disagree.** The full model's R²(adj) is close to the best, but its R²(pred) drops, a typical sign of a term that fits noise.
- **Refit and check the chosen model.** Best subsets does not show residual plots. Fit the model you picked with [regression analysis](learn:regression-analysis) and look at its residuals.

## Common mistakes

- **Taking the top row as the answer.** Two models a hair apart in R² can differ greatly in cost and in sense. Choose among the close ones with process knowledge.
- **Judging the full model by Cp.** Its Cp always equals p, by construction.
- **Feeding in too many candidates for the data.** With 20 rows and 15 candidates, some combination will fit noise well by chance.
- **Reading cause from records.** Melt temperature earns its place here, but it moves with mold temperature in these records. Only a designed experiment can separate them with confidence.

## Frequently asked questions

### What is a good Mallows' Cp?

A value close to p, the number of coefficients including the constant, and preferably small. A Cp much larger than p means the model misses an important term. A Cp below p is usually just random variation.

### Is best subsets better than stepwise regression?

It looks at every combination, so it cannot miss the best model of each size the way stepwise can. Stepwise is faster with many predictors. Many engineers run both and look at where they agree.

### Can best subsets handle squared terms or interactions?

Yes, if you add them as candidate columns. Keep the hierarchy in mind: a model with a squared term should also contain the linear term.

### Why does a coefficient change from one model to another?

Correlated predictors share credit. Here mold temperature's coefficient is −0.0126 mm/°C on its own and −0.0163 mm/°C in the four-predictor model, because melt temperature, which rises with mold temperature in these records, pushes warpage the other way. Compare coefficients only within the model you chose.
