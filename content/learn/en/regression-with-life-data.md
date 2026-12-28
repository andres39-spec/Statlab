---
title: Regression with life data: Weibull regression with censoring
description: How to model failure times against factors such as supplier and load when some units survive, with a Weibull regression example and how to read time ratios.
slug: regression-with-life-data
category: reliability
tools: stat.reliability.life-regression
related: accelerated-life-testing, cox-regression, reliability-distribution-analysis, regression-analysis
updated: 2026-12-27
---

**Regression with life data** models how the life of a product depends on predictors, such as supplier, material, load or temperature, when the response is a time to failure and some units have not failed yet. It works like ordinary [regression](learn:regression-analysis), but the errors follow a life distribution (Weibull, lognormal, exponential) and censored units enter the fit as "survived at least this long". The output tells you how much each factor stretches or shrinks life.

## In plain words

When you test how long products last, some fail during the test and some are still working when you stop; those survivors still tell you something, namely that they lasted at least that long. Regression with life data links life to the conditions that might shorten or stretch it, such as the supplier or the load, and uses the failures and the survivors together. Its answer is a life multiplier for each condition, like saying that a tire lasts twice as long when properly inflated.

## When to use it

- You tested units under several conditions and want one model that covers them all.
- You want to know whether a design change or a second supplier really changes life, while accounting for another factor such as load.
- Some units were still running when the test ended, so ordinary regression on failure times would be biased.
- You need predicted life (B10, median) at a combination of conditions you did not test.

## How it works

The model is written on the log scale of time:

```formula
ln(T) = β₀ + β₁x₁ + β₂x₂ + … + σ · ε
```

The x's are predictors: numbers (pressure, temperature) or indicator columns for categories (0 for supplier A, 1 for supplier B). ε is a standard error term whose distribution sets the life model: the smallest extreme value distribution gives a Weibull model for T, the normal gives a lognormal. For the Weibull case, the shape parameter is β = 1/σ, and the Weibull scale for a given set of predictors is η = exp(β₀ + β₁x₁ + …).

The coefficients are estimated by maximum likelihood. Each failure contributes its density and each censored unit its survival probability, exactly as in [distribution analysis](learn:reliability-distribution-analysis). Standard errors come from the curvature of the likelihood, and each coefficient gets a z test (estimate / standard error).

Because the model is on log time, coefficients read as **time ratios**: a coefficient b multiplies life by eᵇ for a one-unit increase in that predictor, at every percentile. [Accelerated life testing](learn:accelerated-life-testing) is the special case with one stress variable, often transformed (1/kT for Arrhenius, ln V for the inverse power law).

## How to do it in StatLab

1. Put one unit on each row: its time, whether it failed or was still running, and a column for each predictor.
2. Choose **Stat › Reliability/Survival › Regression with life data…**. Pick the **Times**, the **Status** and the **Distribution**, then the **Continuous predictors** and the **Categorical predictors**, with their interactions or squares if you want them.
3. To predict life at settings you did not test, type them below the data with no time and tick **Give the times for the rows that have every predictor but no life**.

StatLab gives the coefficients with their z tests, each term's Wald and likelihood-ratio tests, how many times as long life lasts for each predictor, the shape or scale, each new row's lives and chances, a plot of the standardized residuals and another of the Cox-Snell residuals and, when settings repeat with about five failures each, a test of lack of fit and a test of equal shapes. Predictors that repeat one another are left out and named.

## Example

A hydraulics plant compares hose assemblies from its current supplier (A) and a new one (B) on an impulse test rig, at two peak pressures, five assemblies per cell. Life is in thousands of impulse cycles; the test stops at 400 thousand cycles (+ = still intact).

| Supplier | Pressure | Life (thousand cycles) |
| --- | --- | --- |
| A | 21 MPa | 54, 195, 228, 293, 354 |
| A | 28 MPa | 38, 52, 95, 113, 139 |
| B | 21 MPa | 210, 400+, 400+, 400+, 400+ |
| B | 28 MPa | 71, 150, 162, 169, 298 |

The Weibull regression, ln(T) = β₀ + β₁·SupplierB + β₂·Pressure + σε, fitted by maximum likelihood:

| Term | Coefficient | SE | z | p |
| --- | --- | --- | --- | --- |
| Constant | 8.757 | 0.772 | 11.34 | < 0.001 |
| Supplier B | 0.773 | 0.214 | 3.61 | < 0.001 |
| Pressure (MPa) | −0.1506 | 0.0308 | −4.89 | < 0.001 |

The scale σ is 0.400, so the Weibull shape is 1/0.400 = 2.50 (approximate 95% CI 1.68 to 3.72), a clear wear-out pattern.

Reading the coefficients as time ratios:

- **Supplier B:** e^0.773 = 2.17. At the same pressure, B's hoses last about 2.2 times as long as A's (95% CI 1.42 to 3.29 times).
- **Pressure:** e^−0.1506 = 0.860. Each extra MPa cuts life by about 14%; going from 21 to 28 MPa cuts it to 0.860⁷ = 0.35 of its value.

Predicted B10 life (thousand cycles) from the model, B10 = η · (−ln 0.9)^σ:

```chart
{"type": "lines", "title": "Predicted B10 life of hose assemblies by pressure", "x": ["21 MPa", "24 MPa", "28 MPa"], "series": [{"name": "Supplier A", "y": [109.2, 69.5, 38.1]}, {"name": "Supplier B", "y": [236.5, 150.5, 82.4]}], "xLabel": "Peak pressure", "yLabel": "B10 life (thousand cycles)"}
```

At 24 MPa, a pressure that was not tested, the model predicts a B10 of 69.5 thousand cycles for A and 150.5 thousand for B.

## How to read the results

### In plain words

Hoses from supplier B last about 2.2 times as long as supplier A's at the same pressure, and the range of likely values, 1.4 to 3.3 times, stays well above one. Pressure shortens life: each extra MPa cuts it by about 14%, so going from 21 to 28 MPa leaves about a third of the life. Both effects are far too strong to be luck. Failures grow more frequent with age, a wear-out pattern. The model's forecast for an untested middle pressure, 24 MPa, is that 1 in 10 of B's hoses would fail by about 150,000 cycles. Before relying on it, check that each group's failures follow the same pattern.

### The details

- **Start with the p-values of the terms.** Here both supplier and pressure matter. A term with a large p-value can usually be dropped and the model refitted.
- **Translate coefficients into time ratios.** A ratio of 2.17 is easier to act on than a coefficient of 0.773, and it holds for B10, the median and every other percentile.
- **Check the shape assumption.** The model assumes the same Weibull shape in every cell. Plot each cell on a probability plot; parallel lines support the model.
- **Check the residuals.** Standardized residuals (with censored ones marked) should look like a sample from the chosen error distribution.

## Common mistakes

- **Running ordinary least squares on the failure times.** Treating the 400+ values as 400 understates supplier B's life; deleting them is worse.
- **Predicting far outside the tested range.** The pressure effect is estimated between 21 and 28 MPa; at 10 MPa a different failure mode may dominate.
- **Reading coefficients as hours.** They act on log time; a coefficient of 0.773 is a ratio, not 0.773 thousand cycles.
- **Ignoring interactions.** If supplier B's advantage shrinks at high pressure, the model needs a supplier × pressure term.

## Frequently asked questions

### How is this different from Cox regression?

[Cox regression](learn:cox-regression) does not assume a life distribution and reports hazard ratios. Weibull regression assumes a distribution, which lets it predict life percentiles such as B10 and extrapolate, but makes it depend on that assumption.

### Can I use lognormal instead of Weibull?

Yes; change the error distribution to normal. Compare the log-likelihoods and the residual plots of both fits and use the one that describes the data better.

### What does the scale σ tell me?

σ is the spread of log life around the model. For the Weibull model, 1/σ is the shape: a small σ means a steep, wear-out distribution with tight lives.

### Where does StatLab differ from common quality software?

The estimates, z tests and intervals are the usual ones. StatLab adds the likelihood-ratio test of each term beside the Wald test, which is the one to trust when they disagree, the time ratios with their intervals (a number's for a round step its range holds, such as 10 or 100, named in the table), the lack-of-fit test when settings repeat, and a warning when a predicted row lies beyond the data. It does not print an adjusted Anderson-Darling statistic; compare distributions by the log-likelihood and AIC and by the residual plots.

### How many failures do I need?

As with any regression, you need several failures per coefficient. With heavy censoring in some cells, the estimates for those cells rest on few failures and their intervals are wide.
