---
title: Partial least squares (PLS) regression for correlated predictors
description: How PLS regression predicts a response from many correlated process variables, how to pick the number of components by cross-validation, and how to read it.
slug: partial-least-squares
category: regression
tools: stat.regression.pls
related: regression-analysis, best-subsets, principal-components, correlation, matrix-plot
updated: 2026-12-27
---

**Partial least squares (PLS) regression** predicts a response from many predictors that are strongly correlated with each other, or that outnumber the observations. Instead of using the predictors directly, it builds a few new variables, called components, as weighted sums of the predictors chosen to explain the response, and regresses the response on those. You choose how many components to keep by checking how well the model predicts data it has not seen.

## In plain words

Sometimes you want to predict a result from many signals that all rise and fall together, such as five heater zones that always run hot or cold as a group. An ordinary fitted equation gets confused there and can give nonsense, like crediting one heater and blaming its neighbor. Partial least squares first combines the signals into a few summary scores, chosen because they help predict the result, and then predicts from those. You keep only as many scores as improve predictions on data the model has not seen.

## When to use it

- Your predictors move together: zone temperatures along a barrel, readings from neighboring sensors, absorbances at nearby wavelengths in a spectrum.
- [Regression analysis](learn:regression-analysis) gives a high R² but no significant coefficients, huge variance inflation factors (VIF) and coefficients with signs that make no physical sense.
- You have more predictors than rows, which ordinary least squares cannot handle at all.
- Prediction is the goal (a soft sensor, a quick release test) more than isolating the effect of each input.

If the predictors are only mildly correlated and you want to know which ones matter, [best subsets](learn:best-subsets) is easier to read. If you want to describe the structure of the predictors alone, with no response, use [principal components](learn:principal-components).

## How it works

PLS works on standardized predictors (each centered and divided by its standard deviation) and a response treated the same way. One common algorithm, NIPALS for a single response, repeats these steps for each component:

1. Compute a weight vector w proportional to Xᵀy, the covariance of each predictor with the response, scaled to length 1.
2. Form the component scores t = Xw: one number per row, a weighted sum of the predictors.
3. Regress y on t, and regress each predictor column on t.
4. Remove what t explains from X and from y (deflation), and start again for the next component.

After A components, the model can be written back as ordinary coefficients on the standardized predictors, or in original units:

```formula
ŷ = ȳ + s(y)·(b₁z₁ + b₂z₂ + … + bₖzₖ),    zⱼ = (xⱼ − x̄ⱼ) / sⱼ
```

The difference from [principal components](learn:principal-components) regression is in step 1: principal components summarize X without looking at y, while PLS weights the predictors by how they relate to y.

With every possible component, PLS gives the same fit as least squares, collinearity problems and all. The benefit comes from stopping early. To choose A, use **leave-one-out cross-validation**: refit the model n times, each time leaving out one row, predict that row, and add up the squared prediction errors into PRESS. Then:

```formula
R²(pred) = 1 − PRESS / SST
```

Pick the number of components with the highest R²(pred), or the smallest one that comes close to it.

## How to do it in StatLab

1. Put one row per batch (or sample): a column for each signal and one for the response. Leave the response empty in rows you want predicted.
2. Choose **Stat › Regression › Partial least squares…**, then the **Responses (Y)** and the **Continuous predictors** (and **Categorical predictors**, such as a machine, if any).
3. Under **To choose the number of components, leave out**, keep **One row at a time**, or choose runs of rows or the groups of a column when neighboring rows are alike (several samples of one batch).
4. Check **Predict the rows that have every predictor but no response** if you typed any, and choose **OK**.

StatLab gives R² and R²(pred) for each number of components, the analysis of variance, the coefficients raw and standardized with their VIP, the weights and loadings, the rows far from the rest, the predictions, and plots of the selection, the predictions made without each row, the coefficients, the scores, the loadings and the residuals.

## Example

A compounding line wants to predict the melt flow index (MFI, g/10 min) of each polypropylene batch from eight extruder signals, so it can adjust before the lab result arrives. It has 20 batches with the average of each signal and the lab MFI:

| Batch | Zone 1 (°C) | Zone 2 (°C) | Zone 3 (°C) | Zone 4 (°C) | Die (°C) | Screw (rpm) | Motor (A) | Melt pressure (MPa) | MFI |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 194.0 | 203.1 | 215.0 | 218.8 | 221.6 | 81 | 47.4 | 16.0 | 10.67 |
| 2 | 194.0 | 204.1 | 215.0 | 218.4 | 224.6 | 83 | 45.0 | 15.6 | 10.56 |
| 3 | 193.3 | 205.4 | 215.6 | 219.3 | 222.2 | 67 | 38.5 | 13.5 | 11.84 |
| 4 | 197.5 | 208.3 | 218.2 | 223.3 | 227.0 | 80 | 45.5 | 14.9 | 11.41 |
| 5 | 190.7 | 202.2 | 212.2 | 215.9 | 220.1 | 78 | 44.7 | 15.5 | 9.66 |
| 6 | 200.8 | 211.2 | 221.4 | 226.3 | 230.8 | 84 | 46.5 | 15.7 | 12.49 |
| 7 | 185.4 | 196.3 | 207.0 | 211.8 | 214.2 | 71 | 41.4 | 14.5 | 9.67 |
| 8 | 191.6 | 201.1 | 211.6 | 215.3 | 220.6 | 72 | 41.7 | 14.8 | 10.15 |
| 9 | 197.4 | 209.1 | 218.8 | 223.6 | 226.1 | 67 | 38.9 | 13.9 | 13.04 |
| 10 | 193.2 | 202.5 | 213.7 | 217.4 | 221.0 | 68 | 38.4 | 13.7 | 11.40 |
| 11 | 197.4 | 208.3 | 218.7 | 221.9 | 225.4 | 83 | 46.3 | 15.8 | 11.13 |
| 12 | 197.4 | 207.6 | 218.1 | 222.0 | 224.9 | 70 | 40.5 | 14.2 | 12.23 |
| 13 | 197.3 | 207.7 | 218.1 | 221.8 | 225.6 | 82 | 44.7 | 15.5 | 11.81 |
| 14 | 194.5 | 204.9 | 215.7 | 219.2 | 223.8 | 77 | 44.8 | 15.2 | 11.22 |
| 15 | 194.1 | 203.6 | 214.3 | 218.1 | 221.8 | 82 | 47.2 | 15.7 | 10.75 |
| 16 | 204.1 | 214.5 | 224.7 | 228.5 | 231.9 | 71 | 39.3 | 14.0 | 13.97 |
| 17 | 194.1 | 203.3 | 214.9 | 218.9 | 222.1 | 81 | 47.1 | 15.9 | 10.30 |
| 18 | 192.9 | 203.4 | 214.1 | 218.8 | 222.0 | 82 | 48.5 | 15.9 | 10.07 |
| 19 | 190.1 | 200.2 | 211.0 | 215.1 | 218.9 | 75 | 44.8 | 15.1 | 10.01 |
| 20 | 196.2 | 206.2 | 216.5 | 220.5 | 225.2 | 68 | 39.7 | 13.9 | 12.28 |

The five temperatures correlate with each other at 0.97 to 0.99, and motor current with melt pressure at 0.97. MFI ranges from 9.66 to 13.97, with a standard deviation of 1.170 g/10 min.

**Least squares on all eight predictors** gives R² = 96.2%, but none of the eight predictors has a p-value below 0.16, the VIFs run from 21 to 224, and die temperature gets a negative coefficient although hotter melt flows more easily (its correlation with MFI is +0.83). R²(pred) drops to 86.3%.

**PLS**, with leave-one-out cross-validation:

| Components | R² (%) | R²(pred) (%) |
| --- | --- | --- |
| 1 | 92.55 | 90.23 |
| 2 | 95.23 | 93.41 |
| 3 | 95.75 | 90.83 |
| 4 | 96.07 | 86.79 |
| 5 | 96.15 | 87.17 |
| 6 | 96.16 | 87.52 |

```chart
{"type": "lines", "title": "Fitted and cross-validated R² by number of PLS components", "x": ["1", "2", "3", "4", "5", "6"], "series": [{"name": "R²", "y": [92.55, 95.23, 95.75, 96.07, 96.15, 96.16]}, {"name": "R²(pred)", "y": [90.23, 93.41, 90.83, 86.79, 87.17, 87.52]}], "xLabel": "Number of components", "yLabel": "Percent"}
```

Two components give the best predictions. Their standardized coefficients:

| Predictor | Zone 1 | Zone 2 | Zone 3 | Zone 4 | Die | Screw | Motor | Melt pressure |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Coefficient | 0.171 | 0.176 | 0.174 | 0.176 | 0.158 | −0.131 | −0.160 | −0.162 |
| VIP | 1.148 | 1.175 | 1.161 | 1.164 | 1.105 | 0.547 | 0.726 | 0.742 |

The cross-validated prediction error, √(PRESS/n), is 0.293 g/10 min for the two-component model and 0.422 g/10 min for least squares.

For a batch with the zones at 196.0, 206.0, 216.5 and 220.5 °C, the die at 224.5 °C, the screw at 75 rpm, 43.0 A and 15.0 MPa, the model predicts an MFI of 11.51, and a new measurement likely between 10.93 and 12.10 g/10 min.

## How to read the results

### In plain words

Two summary scores predict the melt flow best: a third or fourth score fits the 20 batches a little more closely but predicts new batches worse, because it starts fitting noise. The weights make physical sense: all five temperatures push the flow up by similar amounts, and the three load signals push it down, where the ordinary fitted equation had a hotter die lowering the flow. Its typical prediction error, tested on batches left out, is about 0.29 g/10 min, smaller than the ordinary equation's 0.42. That may be good enough to steer the line, but not to release product without the lab result.

### The details

- **Choose components by R²(pred), not R².** R² keeps rising with each component; R²(pred) peaks at two and then falls away, as later components start to fit noise.
- **Read the coefficients as a pattern.** All five temperatures get similar positive weights, and the three throughput signals get negative ones. The model says "hotter melt flows more, heavier load flows less", which matches the physics, instead of crediting one zone and penalizing its neighbor.
- **Do not read p-values into PLS coefficients.** PLS has no t-tests of its coefficients, and the F test of the whole model is hopeful, since the components were built by looking at the response. To judge which predictors matter, look at the size of the standardized coefficients or at VIP (variable importance in the projection), whose squares average 1: here the five temperatures are above 1. Then confirm with new data.
- **Check the prediction error against the need.** An error of about 0.29 g/10 min against a specification of, say, ±1.0 g/10 min may be good enough to steer the line, not to release product.

## Common mistakes

- **Keeping too many components.** With all of them, PLS turns back into least squares, with the same unstable coefficients.
- **Skipping standardization.** Without it, a predictor in large units (rpm) outweighs one in small units (MPa) for no reason.
- **Validating on the same data.** Cross-validation is the minimum; a test on later batches is better, because processes drift.
- **Using PLS to prove cause.** It predicts well from correlated signals but cannot say which zone actually drives MFI. An experiment can.
- **Ignoring outliers.** One bad sensor reading can bend a component. Plot the scores and residuals.

## Frequently asked questions

### What is the difference between PLS and principal components regression?

Both compress correlated predictors into a few components. Principal components are chosen to explain X alone; PLS components are chosen to explain y. PLS usually needs fewer components for the same prediction.

### How many components should I use?

The number that maximizes cross-validated R²(pred), or the smallest number that comes within a point or two of it. Here, two.

### Can PLS handle more predictors than observations?

Yes. That is one of its main uses, for example with hundreds of wavelengths from a spectrometer and a few dozen samples. StatLab takes up to 300 predictor columns.

### Does PLS need normally distributed data?

No for fitting and prediction. The normal distribution matters only for the prediction intervals, which are approximate anyway.

### Where does StatLab differ from common quality software?

The model is the same. StatLab centers and scales the remaining rows anew each time it leaves some out, so a row has no say in its own prediction; it shows an R²(pred) below 0 as it is, where others print 0; and it gives each predictor's VIP. With two or more responses it finds each component's weights exactly rather than by repeating a step until it settles.
