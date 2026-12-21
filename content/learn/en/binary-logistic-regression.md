---
title: Binary logistic regression explained, with odds ratios
description: How binary logistic regression models a pass/fail outcome, how to read coefficients, odds ratios, deviance and fit tests, with a solder defect example.
slug: binary-logistic-regression
category: regression
tools: stat.regression.binary-logistic
related: ordinal-logistic-regression, nominal-logistic-regression, poisson-regression, regression-analysis, two-proportions-test
updated: 2026-12-02
---

**Binary logistic regression** models the probability of a yes/no outcome, such as defective or good, pass or fail, as a function of one or more predictors. It fits a straight line on the log-odds scale, which keeps every predicted probability between 0 and 1. Each coefficient converts to an **odds ratio**: how many times the odds of the event multiply when the predictor rises by one unit.

## In plain words

Some results are yes or no: a board has a defect or it does not. Binary logistic regression finds how the chance of a yes changes with a setting, such as how the chance of a defective board falls as the oven runs hotter. It draws an S-shaped curve that always stays between never and always, and it tells you how strongly each setting pushes that chance up or down.

## When to use it

- The response is binary: a part passes or fails a test, a joint has a void or not, a customer returns a unit or not.
- You want to know which process settings change the defect probability, and by how much.
- You want to predict the defect probability at a setting, or find the setting that brings it below a goal.
- Your data are either one row per unit (0 or 1) or one row per setting with the number of events and the number of trials.

For an outcome with more than two ordered levels (good, marginal, bad), use [ordinal logistic regression](learn:ordinal-logistic-regression); for unordered categories, [nominal logistic regression](learn:nominal-logistic-regression). For counts of defects per unit, use [Poisson regression](learn:poisson-regression). To compare just two groups, a [two-proportions test](learn:two-proportions-test) is enough.

## How it works

The model links the probability p of the event to the predictors through the logit, the log of the odds:

```formula
ln( p / (1 − p) ) = β₀ + β₁x₁ + … + βₖxₖ        p = 1 / (1 + e^−(β₀ + β₁x₁ + … + βₖxₖ))
```

The coefficients are estimated by maximum likelihood. There is no closed formula, so the fit uses **iteratively reweighted least squares** (IRLS): starting from b = 0, it repeats a weighted least-squares step until the coefficients stop changing. With mᵢ trials, yᵢ events and the current fitted pᵢ and ηᵢ (the linear predictor) in row i:

```formula
wᵢ = mᵢpᵢ(1 − pᵢ)    zᵢ = ηᵢ + (yᵢ − mᵢpᵢ) / wᵢ    b(new) = (XᵀWX)⁻¹ XᵀWz
```

The standard errors come from (XᵀWX)⁻¹ at convergence. The output to expect:

- **Coefficients, SE and Z** (Coef / SE), with p-values from the normal distribution (Wald tests).
- **Odds ratio** = e^(b·Δx) for a change Δx in the predictor, with a confidence interval from e^((b ± 1.96·SE)·Δx).
- **Deviance**: twice the gap in log-likelihood between your model and a perfect fit. The drop in deviance from the constant-only model gives a **likelihood-ratio test** of all predictors, compared with a chi-square distribution.
- **Goodness of fit**: with grouped data, the deviance and Pearson statistics compared with chi-square on (groups − coefficients) degrees of freedom. A small p-value means the model does not describe the data well. With one row per unit, use the Hosmer–Lemeshow test instead.

## Example

An SMT line sees non-wetting defects on a connector after reflow. The process engineer runs 40 boards at each of six peak temperatures and counts the boards with at least one defect:

| Peak temperature (°C) | 232 | 236 | 240 | 244 | 248 | 252 |
| --- | --- | --- | --- | --- | --- | --- |
| Boards | 40 | 40 | 40 | 40 | 40 | 40 |
| Defective boards | 18 | 10 | 12 | 2 | 3 | 1 |
| Proportion | 0.450 | 0.250 | 0.300 | 0.050 | 0.075 | 0.025 |

IRLS converges in six iterations:

| Term | Coef | SE Coef | Z | P | Odds ratio | 95% CI |
| --- | --- | --- | --- | --- | --- | --- |
| Constant | 36.54 | 7.38 | 4.95 | < 0.001 | | |
| Peak temperature | −0.15833 | 0.03099 | −5.11 | < 0.001 | 0.854 | 0.803 to 0.907 |

```formula
ln( p / (1 − p) ) = 36.54 − 0.15833 · Temperature
```

| Test | Chi-square | DF | P |
| --- | --- | --- | --- |
| Likelihood ratio (all terms) | 33.62 | 1 | < 0.001 |
| Deviance goodness of fit | 5.47 | 4 | 0.243 |
| Pearson goodness of fit | 5.49 | 4 | 0.241 |

The deviance drops from 39.09 for the constant-only model to 5.47.

| Peak temperature (°C) | 232 | 236 | 240 | 244 | 248 | 252 |
| --- | --- | --- | --- | --- | --- | --- |
| Fitted probability | 0.452 | 0.305 | 0.189 | 0.110 | 0.061 | 0.034 |

```chart
{"type": "lines", "title": "Proportion of defective boards by peak temperature, observed and fitted", "x": ["232", "236", "240", "244", "248", "252"], "series": [{"name": "Observed", "y": [0.45, 0.25, 0.3, 0.05, 0.075, 0.025]}, {"name": "Fitted", "y": [0.452, 0.3045, 0.1886, 0.1098, 0.0615, 0.0336]}], "xLabel": "Peak temperature (°C)", "yLabel": "Proportion defective"}
```

## How to read the results

### In plain words

Hotter ovens give fewer defective boards. At 232 °C about 45 boards in 100 have a defect; at 252 °C about 3 in 100. Each extra degree cuts the odds of a defect, the defective boards for each good one, by about 15%, and every 5 degrees roughly halves them. The curve fits all six temperatures well. Getting down to 1 board in 100 would take about 260 °C, hotter than anything tested and close to what the parts may stand, so try it with confirmation runs before changing the profile.

### The details

- **The sign tells the direction.** The negative coefficient means hotter profiles give fewer defects.
- **The odds ratio tells the size.** Each extra 1 °C multiplies the odds of a defective board by 0.854, a 15% cut in the odds. Over 5 °C the factor is e^(5 × −0.15833) = 0.453 (95% CI 0.334 to 0.614): the odds roughly halve.
- **Odds are not probabilities.** The same 5 °C step takes the fitted probability from 0.452 to 0.272 when you start at 232 °C, but from 0.061 to 0.029 when you start at 248 °C. Read the fitted probabilities for practical decisions.
- **The goodness-of-fit p-values (0.24) are large,** so the logistic curve describes the six groups adequately. The 240 °C group (0.300 observed against 0.189 fitted) is the biggest gap, still within chance.
- **Watch the range.** The model predicts 4.6% defective at 250 °C. Reaching 1% would take about 260 °C, beyond the tested range and close to what the components may tolerate, so it needs confirmation runs before anyone changes the profile.

## Common mistakes

- **Reading the coefficient as a change in probability.** It is a change in log-odds. Convert to an odds ratio, then look at fitted probabilities.
- **Using ordinary regression on proportions.** It can predict probabilities below 0 or above 1 and gives wrong standard errors.
- **Too few events.** With only a handful of defects, estimates are unstable. A common guide is at least 10 events (and 10 non-events) per coefficient.
- **Complete separation.** If every board above some temperature is good and every one below is bad, the coefficient runs off to infinity and the fit fails to converge. Report the separation itself.
- **Ignoring overdispersion.** If boards come in panels that share a cause, the spread can exceed what the binomial allows. A goodness-of-fit p-value near 0 is the warning sign.

## Frequently asked questions

### What is the difference between odds and probability?

Probability is events divided by trials; odds are events divided by non-events. A probability of 0.2 is odds of 0.25 (1 to 4). For rare events, odds and probability are nearly equal.

### How do I interpret an odds ratio below 1?

The event becomes less likely as the predictor rises. An odds ratio of 0.854 per °C means the odds fall by about 15% for each degree.

### Can I use logistic regression with one row per part?

Yes. Code the response as 0 and 1 (or two labels). The coefficients come out the same as with grouped data; only the goodness-of-fit tests change, because the deviance is not meaningful for single 0/1 rows.

### What does the likelihood-ratio test tell me?

Whether the predictors, taken together, explain the outcome better than a constant probability. Here, chi-square = 33.62 on 1 degree of freedom, p < 0.001.
