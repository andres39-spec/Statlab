---
title: ARIMA model: identify, fit, check and forecast, with example
description: How to build an ARIMA model step by step: identify the order from the ACF and PACF, estimate the coefficients, check the residuals with Ljung–Box and forecast.
slug: arima
category: time-series
tools: stat.time-series.arima
related: autocorrelation, partial-autocorrelation, forecast-with-best-arima, augmented-dickey-fuller-test
updated: 2026-12-27
---

An **ARIMA model** describes a time series by how each value depends on its own past values and past random shocks. The name lists its three parts: **AR**, autoregressive terms (past values); **I**, integration (how many times the series is differenced to make it stationary); and **MA**, moving average terms (past shocks). A model is written ARIMA(p, d, q) with the order of each part. ARIMA models give forecasts with prediction intervals and describe autocorrelated processes that simple smoothing methods only approximate.

## In plain words

Many process readings remember their past: if a plating bath is a little high this hour, it is likely to be a little high next hour too. An ARIMA model describes that memory, how much each reading leans on the ones before it and on the random bumps that hit the process. Once it has learned the pattern, it forecasts the next readings with a range around each forecast, and it can take the memory out so that what is left can go on an ordinary control chart, which plots values in time order.

## When to use it

- The series is autocorrelated, as shown by its [autocorrelation function](learn:autocorrelation), and you want a model of that dependence.
- You need forecasts with prediction intervals.
- You want residuals that are close to independent, for example to put on a control chart instead of the autocorrelated raw data.
- Smoothing methods leave patterns in their errors.

## How it works

The usual approach, after Box and Jenkins, has four steps.

**1. Identify.** Make the series stationary: it should vary around a constant mean with constant spread. A series that wanders or trends is differenced (d = 1 uses yₜ − yₜ₋₁); the [augmented Dickey–Fuller test](learn:augmented-dickey-fuller-test) helps decide. Then read the ACF and the [partial autocorrelation](learn:partial-autocorrelation) (PACF) of the stationary series: a PACF that cuts off after lag p suggests AR(p); an ACF that cuts off after lag q suggests MA(q).

**2. Estimate.** Fit the coefficients. For an AR(1) model with a constant:

```formula
yₜ = c + φ·yₜ₋₁ + eₜ        mean μ = c / (1 − φ)
```

Three estimation methods are common. **Exact maximum likelihood** finds the coefficients that make the series, its first values included, most likely; it is StatLab's default. **Exact least squares** minimizes the sum of squared errors, with the errors before the first value worked out backward from the series; common quality software uses it, and StatLab offers it. **Conditional least squares** starts from the first value as given and leaves it out of the sum, so it can be done by hand or in a spreadsheet. In long series the three give close answers.

A moving average term is written with a minus sign, as Box and Jenkins write it: an MA(1) model is yₜ = μ + eₜ − θ·eₜ₋₁. R and Python's statsmodels write it with a plus sign, so their θ is StatLab's with the opposite sign.

**3. Check.** The residuals should look like independent noise. Look at their ACF and use the Ljung–Box statistic Q on the residuals, with degrees of freedom equal to the number of lags minus the number of AR and MA coefficients. StatLab prints it at lags 12, 24, 36 and 48, as far as the series allows. Common quality software takes one more degree of freedom off when the model has a constant, so its p-values are a little smaller.

**4. Forecast.** For AR(1), the forecast h steps ahead returns gradually to the mean:

```formula
ŷₙ₊ₕ = μ + φʰ·(yₙ − μ)
Var(errorₕ) = σ² · (1 + φ² + φ⁴ + … + φ²⁽ʰ⁻¹⁾)
```

The approximate 95% prediction interval is the forecast ± 1.96 times the square root of that variance. It ignores the uncertainty in the estimated coefficients, so it is slightly too narrow in short series. StatLab's limits are worked this way too.

## Example

This uses the hourly brightener readings from the [autocorrelation](learn:autocorrelation) article: 50 readings (g/L) from a nickel plating bath, mean 3.998, last reading 3.77.

**Identify.** The series varies around a stable level, and its ACF decays quickly (0.627, 0.343, 0.140), so no differencing is needed (d = 0). The PACF is 0.627 at lag 1 and then small (−0.083, −0.068, 0.012), within ±2/√50 = ±0.283. That points to ARIMA(1, 0, 0) with a constant.

**Estimate.** StatLab's exact maximum likelihood gives:

| Term | Coefficient | SE | t | p |
| --- | --- | --- | --- | --- |
| AR(1) φ | 0.6622 | 0.1084 | 6.11 | < 0.001 |
| Constant | 1.3497 | 0.4339 | 3.11 | 0.003 |
| Mean | 3.9954 | 0.0448 | | |

The mean is the constant over 1 − φ: 1.3497 / (1 − 0.6622) = 3.995 g/L. The squared errors add up to 0.6160, so the residual mean square is 0.01283 with 48 degrees of freedom and σ̂ = 0.113 g/L. The log-likelihood is 38.68, which gives AICc −70.83.

The other two methods agree closely: exact least squares gives φ = 0.677 (SE 0.114) with the same mean of 3.995, and conditional least squares on 49 pairs gives φ = 0.661 with a mean of 3.979. As a check against an under-fitted model, a second autoregressive term has a coefficient of −0.116 with a standard error of 0.146 (t = −0.79, p = 0.432) and raises AICc to −69.09, so it is not needed.

**Check.** The residual autocorrelations at lags 1 to 6 are 0.059, −0.006, −0.085, −0.050, −0.028 and −0.017, all well within ±2/√50 = ±0.283.

```chart
{"type": "bar", "title": "Residual autocorrelation of the AR(1) model", "categories": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12"], "values": [0.059, -0.006, -0.085, -0.05, -0.028, -0.017, -0.046, 0.181, 0.022, -0.103, -0.235, -0.141], "lines": [{"value": 0.283, "label": "+0.283"}, {"value": -0.283, "label": "−0.283"}], "yLabel": "Autocorrelation"}
```

| Lags | Q | df | p-value |
| --- | --- | --- | --- |
| 12 | 8.72 | 11 | 0.648 |
| 24 | 13.75 | 23 | 0.934 |
| 36 | 22.00 | 35 | 0.957 |
| 48 | 31.37 | 47 | 0.961 |

No evidence of remaining autocorrelation: the model captures the dependence.

**Forecast.** The last reading, 3.77, is below the mean, so the forecasts climb back toward 3.995. For one hour ahead: 3.9954 + 0.6622 × (3.77 − 3.9954) = 3.846.

```chart
{"type": "lines", "title": "AR(1) forecasts of brightener concentration with 95% limits", "x": ["51", "52", "53", "54", "55", "56"], "series": [{"name": "Forecast", "y": [3.846, 3.897, 3.93, 3.952, 3.967, 3.976]}, {"name": "Lower 95% limit", "y": [3.624, 3.63, 3.646, 3.661, 3.673, 3.681]}, {"name": "Upper 95% limit", "y": [4.068, 4.163, 4.214, 4.243, 4.261, 4.272]}], "xLabel": "Hour", "yLabel": "Brightener (g/L)"}
```

The interval widens from ±0.22 g/L one hour ahead to about ±0.30 g/L six hours ahead, approaching the spread of the process itself. The residuals, with σ̂ = 0.113 g/L, can now go on an individuals chart: they are close to independent, so the chart's limits will be valid where limits on the raw readings were too narrow.

## How to read the results

### In plain words

Each hour the bath keeps about two thirds of how far it was from its usual level of about 4 grams per liter. The last reading, 3.77, was low, so the forecasts climb back toward the usual level, starting at about 3.85 next hour. Each forecast comes with a range: about 0.22 either way one hour ahead, widening to about 0.3 six hours ahead, because the further ahead you look, the less you know. The checks on what the model leaves over found no memory left, so the model has caught the pattern.

### The details

- **Coefficients and their p-values** show which terms matter. A coefficient whose interval includes 0 is usually dropped.
- **φ** measures persistence. Near 0, shocks vanish within one period; near 1, they linger and the series behaves almost like a random walk.
- **The residual Ljung–Box p-values** should be large. Small values mean the model misses some dependence.
- **Forecast intervals** grow with the horizon. For a stationary model they level off at the process spread; for a differenced model they keep growing.

## Common mistakes

- **Fitting ARIMA to a non-stationary series without differencing.** The AR coefficient lands near 1 and forecasts and intervals are misleading.
- **Over-differencing.** Differencing a stationary series creates an artificial MA pattern, with an MA coefficient at or near 1; check whether d = 1 is really needed. StatLab says so when a moving average part ends exactly at that edge.
- **Terms that cancel.** An AR and an MA term of about the same size undo each other, and the data cannot pin either one down. StatLab warns when two such terms nearly cancel; take one of each out and compare.
- **Gaps in the series.** The model needs a value in every period. StatLab leaves out empty cells before the first value and after the last, and refuses gaps inside.
- **Adding terms until everything is significant.** Prefer the simplest model whose residuals pass the checks, or compare candidates by AIC or BIC, as in [forecast with best ARIMA](learn:forecast-with-best-arima).
- **Using short series.** ARIMA needs about 50 observations or more; with fewer, the ACF and PACF are too noisy to identify the order.

## Frequently asked questions

### What do p, d and q mean?

p is the number of autoregressive terms (past values), d is the number of differences, and q is the number of moving average terms (past shocks). ARIMA(1, 0, 0) is a plain AR(1) model; ARIMA(0, 1, 1) is the model behind single exponential smoothing.

### Should the model include a constant?

For d = 0, the constant sets the mean and is usually needed. For d = 1, a constant means a steady drift up or down; include it only if the differenced series has a nonzero mean.

### Which estimation method should I use?

Exact maximum likelihood, unless you need to compare with a program that uses least squares. It uses every observation, and it gives the log-likelihood that AIC, AICc and BIC need to compare models. Here the methods differ by less than 0.02 in φ and in the mean.

### Can ARIMA handle seasonal data?

Yes, with seasonal terms at the seasonal lag (for example lag 12 in monthly data), written ARIMA(p, d, q)(P, D, Q)ₛ. Identification follows the same steps at the seasonal lags. In StatLab, enter the seasonal length (12 for monthly data) and the three seasonal orders. ARIMA(0, 1, 1)(0, 1, 1)₁₂, which Box and Jenkins fitted to airline passengers, suits many monthly series with a trend and a yearly pattern.
