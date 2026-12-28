---
title: Multiple regression analysis explained, with an example
description: How to fit a multiple linear regression, read the coefficients, p-values, R² and ANOVA table, check residuals and choose terms with stepwise, AICc or BIC.
slug: regression-analysis
category: regression
tools: stat.regression.fit
related: fitted-line-plot, best-subsets, correlation, general-linear-model, response-optimizer
updated: 2026-12-02
---

**Regression analysis** fits an equation that predicts a response, such as surface roughness, from one or more predictors, such as feed rate and cutting speed. Each coefficient tells you how much the response changes when one predictor moves by one unit and the others stay put, and its p-value tells you whether that change is distinguishable from noise. With more than one predictor it is called multiple regression.

## In plain words

Regression fits an equation that predicts a result, such as the roughness of a machined surface, from the settings that might drive it, such as feed rate and cutting speed. Each number in the equation says how much the result moves when one setting moves by one unit and the others stay put, much as a recipe says how much sweeter a cake gets per spoonful of sugar. It also says which settings make a difference you can tell apart from noise.

## When to use it

- You want to know which process settings drive a quality characteristic, and by how much.
- You need a prediction equation, for example to choose settings that hit a target or to estimate a value you cannot measure directly.
- You have historical data with several candidate inputs and want to separate their effects, which separate [scatterplots](learn:scatterplot) cannot do.
- You ran a designed experiment and want a model for the [response optimizer](learn:response-optimizer).

For one predictor, the [fitted line plot](learn:fitted-line-plot) shows the same fit as a picture. For categorical factors with unbalanced data, see the [general linear model](learn:general-linear-model).

## How it works

The model says the response is a constant plus a weighted sum of the predictors plus random error:

```formula
y = β₀ + β₁x₁ + β₂x₂ + … + βₖxₖ + ε
```

Least squares chooses the coefficients b₀ to bₖ that make the sum of squared residuals (observed minus fitted) as small as possible. In matrix form, with X holding a column of ones and one column per predictor:

```formula
b = (XᵀX)⁻¹ Xᵀy
```

From the residuals you get the error sum of squares SSE, with n − p degrees of freedom (n rows, p coefficients including the constant). Everything else follows:

- **S**, the standard deviation of the residuals, is √(SSE / (n − p)). It is the typical prediction error, in the response's units.
- **SE Coef** is each coefficient's standard error; **T** = Coef / SE Coef, and the **p-value** comes from the t distribution with n − p degrees of freedom.
- **R²** is the share of the variation explained, and **R²(adj)** penalizes extra terms:

```formula
R² = 1 − SSE/SST        R²(adj) = 1 − (SSE/(n − p)) / (SST/(n − 1))
```

- The **ANOVA table** tests all predictors at once: F = (SSR / (p − 1)) / (SSE / (n − p)).
- **VIF** (variance inflation factor) shows how much correlation between predictors inflates each standard error. Values near 1 are ideal; above 5 to 10, the coefficients become unstable.

To choose which terms to keep, **stepwise** methods add or remove one term at a time, either by p-value (a common choice is α = 0.15 to enter and to remove) or by an information criterion. This article uses these forms, which drop a constant that cancels when you compare models fitted to the same data:

```formula
AICc = n·ln(SSE/n) + 2p + 2p(p + 1)/(n − p − 1)        BIC = n·ln(SSE/n) + p·ln(n)
```

Lower is better. BIC penalizes extra terms more than AICc, so it tends to pick smaller models. To compare every possible model at once, use [best subsets](learn:best-subsets).

**In StatLab**, **Stat › Regression › Fit regression model…** takes the response, the continuous predictors, any categorical ones (each compared with its first level) and the model: each predictor's own effect, every pair's interaction too, or those and the continuous predictors' squares. It gives the equation (one for each group), the coefficients with their tests and VIF, S, R², R²(adj), R²(pred), AICc and BIC, the analysis of variance with each term's adjusted sum of squares, a lack-of-fit test when settings repeat, and the unusual rows. Its AICc and BIC keep the full likelihood and count the error's standard deviation as a parameter (−2 ln L = n·ln(SSE/n) + n + n·ln 2π, with p + 1 parameters), so for the example below it prints AICc −38.22 and BIC −38.77 for the full model and −41.97 and −41.49 without coolant: other numbers than the forms above, the same choice.

## Example

A turning cell wants to predict surface roughness Ra (µm) on a shaft. An engineer runs 18 parts at different feed rates (mm/rev), cutting speeds (m/min) and coolant concentrations (%):

| Run | Feed | Speed | Coolant | Ra | Run | Feed | Speed | Coolant | Ra |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 0.10 | 150 | 4 | 0.93 | 10 | 0.30 | 250 | 6 | 2.32 |
| 2 | 0.15 | 200 | 6 | 1.28 | 11 | 0.10 | 150 | 8 | 0.99 |
| 3 | 0.20 | 250 | 8 | 1.56 | 12 | 0.15 | 200 | 4 | 1.28 |
| 4 | 0.25 | 150 | 6 | 2.05 | 13 | 0.20 | 250 | 6 | 1.58 |
| 5 | 0.30 | 200 | 8 | 2.42 | 14 | 0.25 | 150 | 8 | 2.06 |
| 6 | 0.10 | 250 | 4 | 0.68 | 15 | 0.30 | 200 | 4 | 2.44 |
| 7 | 0.15 | 200 | 8 | 1.27 | 16 | 0.15 | 150 | 6 | 1.40 |
| 8 | 0.20 | 250 | 4 | 1.69 | 17 | 0.20 | 200 | 4 | 1.53 |
| 9 | 0.25 | 150 | 6 | 2.09 | 18 | 0.25 | 250 | 8 | 1.94 |

The model with all three predictors:

| Term | Coef | SE Coef | T | P | VIF |
| --- | --- | --- | --- | --- | --- |
| Constant | 0.3833 | 0.0976 | 3.93 | 0.002 | |
| Feed | 7.666 | 0.229 | 33.41 | < 0.001 | 1.08 |
| Speed | −0.001488 | 0.000368 | −4.04 | 0.001 | 1.04 |
| Coolant | 0.0034 | 0.0093 | 0.37 | 0.717 | 1.06 |

S = 0.0626 µm, R² = 98.83%, R²(adj) = 98.58%.

| Source | DF | SS | MS | F | P |
| --- | --- | --- | --- | --- | --- |
| Regression | 3 | 4.6195 | 1.5398 | 393.46 | < 0.001 |
| Error | 14 | 0.0548 | 0.00391 | | |
| Total | 17 | 4.6743 | | | |

Coolant has a p-value of 0.717: within this range it adds nothing you can detect. Removing it gives:

```formula
Ra = 0.4034 + 7.685·Feed − 0.001505·Speed
```

with S = 0.0607 µm, R² = 98.82% and R²(adj) = 98.66%. Both criteria prefer the smaller model: AICc falls from −93.23 to −96.41 and BIC from −92.74 to −95.46. For a part cut at 0.20 mm/rev and 200 m/min, the model predicts Ra = 1.639 µm, with a 95% prediction interval of 1.506 to 1.772 µm for a single part.

```chart
{"type": "scatter", "title": "Residuals versus fitted values, model with feed and speed", "x": [0.946, 1.255, 1.564, 2.099, 2.408, 0.796, 1.255, 1.564, 2.099, 2.333, 0.946, 1.255, 1.564, 2.099, 2.408, 1.33, 1.639, 1.948], "y": [-0.016, 0.025, -0.004, -0.049, 0.012, -0.116, 0.015, 0.126, -0.009, -0.013, 0.044, 0.025, 0.016, -0.039, 0.032, 0.07, -0.109, -0.008], "xLabel": "Fitted Ra (µm)", "yLabel": "Residual (µm)"}
```

## How to read the results

### In plain words

Feed rate drives roughness: each extra 0.01 mm per turn adds about 0.077 micrometers. Faster cutting smooths the surface a little: 100 m/min faster lowers it by about 0.15. Coolant strength makes no difference you can detect in this range, so the simpler equation without it predicts just as well. A prediction typically misses by about 0.06 micrometers; at 0.20 mm per turn and 200 m/min, a single part is expected between 1.51 and 1.77. The leftover errors look like plain noise. Use that range for a single part, not the narrower one for the average, when you compare with a specification.

### The details

- **Coefficients are rates.** Feed's 7.685 means each extra 0.01 mm/rev adds about 0.077 µm of Ra. Speed's −0.001505 means 100 m/min faster lowers Ra by about 0.15 µm. Compare predictors by their effect over the range you use, not by raw coefficient size.
- **The p-value tests one term, given the others.** A large p-value means the data cannot separate that term's effect from zero, given the others; it does not mean the input never matters.
- **S beats R² for practical use.** R² near 99% sounds impressive; S = 0.06 µm tells you how far a prediction is likely to miss.
- **Check the residuals.** The residuals-versus-fits plot should show a shapeless band around zero. Here two of 18 standardized residuals are slightly beyond ±2 (runs 6 and 8, at −2.28 and 2.23), about what chance produces. A curve means a missing term (such as Feed²); a funnel means the spread changes with the level. Also look at a [normal probability plot](learn:probability-plot) of the residuals and at their order in time.
- **Prediction interval versus confidence interval.** The confidence interval for the mean Ra at these settings (1.609 to 1.670 µm) is much narrower than the prediction interval for one part. Use the prediction interval when you compare against a specification.

## Common mistakes

- **Extrapolating.** The equation holds only inside the region you tested. At 0.40 mm/rev it may be badly wrong.
- **Reading cause from happenstance data.** Historical data can link a predictor to the response because both follow a third variable. A designed experiment settles cause.
- **Ignoring correlated predictors.** With high VIFs, coefficients can flip sign from one sample to the next. Remove one of the related predictors, or use [partial least squares](learn:partial-least-squares).
- **Dropping terms by p-value alone.** Keep a term that physics or a hierarchy (a squared term needs its linear term) says belongs.
- **Skipping the residual plots.** A high R² does not show that the model's form is right.

## Frequently asked questions

### What is a good R² value?

It depends on the process and measurement noise. Compare S with the tolerance or the gage repeatability instead: a model cannot predict better than the gage measures.

### What is the difference between R², adjusted R² and predicted R²?

R² never falls when you add a term. Adjusted R² falls when a term adds less than its cost in degrees of freedom. Predicted R² refits the model with each row left out and checks how well it predicts that row (98.22% here), so it exposes overfitting best.

### Should I use stepwise, AICc or BIC?

All three are aids, not answers. Stepwise by p-value is simple but can miss good combinations. AICc favors prediction; BIC favors a smaller model. When they disagree, prefer the model that makes engineering sense and validate it on new data.

### How many data points do I need?

A rough rule is 10 to 15 rows per estimated term, more when the noise is large. Spread the predictors over the range of interest.
