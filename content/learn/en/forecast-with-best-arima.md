---
title: Best ARIMA forecast: choose a model by AIC, AICc or BIC
description: How automatic ARIMA selection compares candidate models by AIC, AICc and BIC, how to check the chosen model, and how to read its forecast intervals.
slug: forecast-with-best-arima
category: time-series
tools: stat.time-series.best-arima
related: arima, augmented-dickey-fuller-test, winters-method, partial-autocorrelation
updated: 2026-12-27
---

**Forecasting with the best ARIMA** fits a set of candidate [ARIMA](learn:arima) models to a series and picks the one with the best information criterion, then forecasts with it. It replaces most of the hand work of reading the ACF and PACF with a systematic comparison, while keeping the same final checks. It is useful when you forecast many series, or when the ACF and PACF do not point clearly to one model.

## In plain words

There are many ways to model a series that wanders over time, and picking one by hand takes practice. This tool tries a set of candidate models on your data, scores each one on how well it fits with a penalty for being complicated, keeps the best, and forecasts with it. It is like trying on several jackets and keeping the one that fits best without extra bulk. You still check the winner before trusting it.

## When to use it

- The ACF and [PACF](learn:partial-autocorrelation) suggest more than one plausible model.
- You need forecasts with prediction intervals for many series and cannot identify each by hand.
- You want a documented, repeatable way to choose the model.
- You want to compare an ARIMA forecast with a smoothing method such as [Winters' method](learn:winters-method).

## How it works

**1. Choose the differencing.** Decide d first, because criteria computed on differently differenced data are not comparable. A unit root test such as the [augmented Dickey–Fuller test](learn:augmented-dickey-fuller-test), together with a plot, guides the choice.

**2. Fit the candidates.** Fit every ARIMA(p, d, q) in a range, for example p and q from 0 to 2, by maximum likelihood, with and without a constant where it makes sense. StatLab tries every model up to the limits you set for p and q, for the seasonal orders P and Q if there is a season, and for all of them together, with a constant in every model, in none, or both ways.

**3. Compare by information criteria.** Each criterion rewards a high log-likelihood (LL) and penalizes the number of estimated parameters k (coefficients plus the noise variance), for n observations after differencing:

```formula
AIC  = −2·LL + 2k
AICc = AIC + 2k(k + 1) / (n − k − 1)
BIC  = −2·LL + k·ln(n)
```

Smaller is better. AICc corrects AIC for small samples; BIC penalizes extra terms more and tends to choose smaller models. Differences under about 2 are small: such models have similar support.

**4. Check the winner.** Its coefficients should be clearly nonzero, its residuals should pass the Ljung–Box test, and it should not contain AR and MA terms that cancel each other.

**5. Forecast** with prediction intervals.

StatLab uses exact Gaussian maximum likelihood and writes MA terms with a minus sign, as Box and Jenkins do (wₜ = … + eₜ − θ·eₜ₋₁).

## Example

A heat-treat shop logs the daily average temperature of a water quench tank (°C) for 60 days:

| Days | Temperature (°C) |
| --- | --- |
| 1–12 | 30.8, 30.5, 30.5, 30.7, 30.7, 31.1, 31.2, 31.6, 32.5, 32.6, 32.7, 32.5 |
| 13–24 | 32.5, 31.9, 31.3, 31.0, 31.3, 32.0, 31.6, 31.1, 31.2, 30.2, 29.5, 29.2 |
| 25–36 | 29.7, 30.2, 30.3, 30.2, 30.0, 30.6, 30.7, 30.6, 30.7, 30.7, 30.6, 30.0 |
| 37–48 | 29.8, 29.4, 29.8, 30.4, 30.6, 31.0, 31.0, 31.6, 31.8, 32.2, 31.8, 31.7 |
| 49–60 | 30.9, 29.5, 28.7, 27.9, 27.6, 28.6, 28.6, 28.3, 28.3, 28.5, 28.5, 28.4 |

The level wanders without returning to a fixed mean, and the ACF of the level decays slowly (0.910, 0.767, 0.605, …). The Dickey–Fuller test cannot reject a unit root, so d = 1. The differences have ACF 0.423, 0.131, −0.017 and PACF 0.423, −0.059, −0.062 (bounds ±0.260 with 59 differences): both suggest an AR(1) or MA(1) term.

Nine candidates without a constant, n = 59:

| Model | LL | AIC | AICc | BIC |
| --- | --- | --- | --- | --- |
| (0,1,0) | −38.639 | 79.28 | 79.35 | 81.35 |
| (0,1,1) | −33.228 | 70.46 | 70.67 | 74.61 |
| (0,1,2) | −32.753 | 71.51 | 71.94 | 77.74 |
| **(1,1,0)** | **−32.762** | **69.52** | **69.74** | **73.68** |
| (1,1,1) | −32.686 | 71.37 | 71.81 | 77.60 |
| (1,1,2) | −32.666 | 73.33 | 74.07 | 81.64 |
| (2,1,0) | −32.668 | 71.34 | 71.77 | 77.57 |
| (2,1,1) | −31.286 | 70.57 | 71.31 | 78.88 |
| (2,1,2) | −31.183 | 72.37 | 73.50 | 82.75 |

```chart
{"type": "bar", "title": "AICc of candidate ARIMA(p,1,q) models for quench tank temperature", "categories": ["(0,1,0)", "(0,1,1)", "(0,1,2)", "(1,1,0)", "(1,1,1)", "(1,1,2)", "(2,1,0)", "(2,1,1)", "(2,1,2)"], "values": [79.35, 70.67, 71.94, 69.74, 71.81, 74.07, 71.77, 71.31, 73.5], "yLabel": "AICc"}
```

ARIMA(1,1,0) has the lowest value on all three criteria. For it, LL = −32.762 and k = 2 (φ and σ²), so AIC = 65.52 + 4 = 69.52, AICc = 69.52 + 12/56 = 69.74 and BIC = 65.52 + 2·ln 59 = 73.68. ARIMA(0,1,1) is close (AICc 70.67), so the data cannot strongly separate the two. ARIMA(2,1,1) has a higher log-likelihood (φ₁ = 1.341, φ₂ = −0.468, θ = 0.926), but its two extra terms do not earn their place: its AICc is 1.57 higher. Adding a constant (drift) gives −0.044 °C per day with a standard error of 0.093 and a worse AICc (71.73), so the model has no drift.

**Check.** The chosen model is

```formula
wₜ = 0.423·wₜ₋₁ + eₜ,   wₜ = yₜ − yₜ₋₁,   σ̂² = 0.1772
```

with φ = 0.423 (SE 0.117, t = 3.62, p < 0.001). Residual Ljung–Box tests: Q(12) = 13.65 (df 11, p = 0.253), Q(24) = 20.42 (df 23, p = 0.616), Q(36) = 39.33 (df 35, p = 0.282), Q(48) = 51.29 (df 47, p = 0.309). No remaining autocorrelation.

**Forecast.** The last reading is 28.4 and the last change −0.1, so day 61 is 28.4 + 0.423 × (−0.1) = 28.36 °C:

```chart
{"type": "lines", "title": "ARIMA(1,1,0) forecast of quench tank temperature with 95% limits", "x": ["61", "62", "63", "64", "65", "66", "67"], "series": [{"name": "Forecast", "y": [28.36, 28.34, 28.33, 28.33, 28.33, 28.33, 28.33]}, {"name": "Lower 95% limit", "y": [27.53, 26.89, 26.37, 25.92, 25.53, 25.18, 24.87]}, {"name": "Upper 95% limit", "y": [29.19, 29.79, 30.3, 30.74, 31.13, 31.47, 31.79]}], "xLabel": "Day", "yLabel": "Temperature (°C)"}
```

The limits use the residual mean square, 0.1802 with 58 degrees of freedom, a little larger than σ̂². The forecast levels off at 28.33 °C, but the interval keeps widening, from ±0.8 °C tomorrow to about ±3.5 °C a week out. That is the honest message of a wandering series: the next day or two are predictable, a week is not. The shop uses the model for next-day chiller planning and watches the actual temperature rather than relying on week-ahead forecasts.

## How to read the results

### In plain words

The best model says that each day's change in tank temperature carries over a little of the previous day's change. A slightly different model scores almost as well, so the data cannot strongly tell the two apart, but they forecast much the same. The winner leaves no pattern behind in its errors. Tomorrow's temperature is forecast at 28.36 °C, good to within about 0.8 °C; a week out the forecast levels off near 28.3 °C, but the range widens to about 3.5 °C either way. Use the model to plan tomorrow's chilling, and watch the real temperature rather than trusting forecasts a week ahead.

### The details

- **The criteria table** ranks models; look at the gaps, not only the winner.
- **The chosen model's coefficients and residual checks** confirm that the winner is adequate, not just the best of a weak set.
- **Prediction intervals** show how fast uncertainty grows. For differenced models they grow without limit.

## Common mistakes

- **Comparing models with different d by AIC.** The likelihoods are for different data; choose d first.
- **Trusting the winner blindly.** A model with near-cancelling AR and MA terms, or with failing residual checks, should be rejected even if its AIC is lowest. StatLab says so when the winner has either problem.
- **Searching too wide.** Large p and q on short series overfit; a range of 0 to 2 or 3 is usually enough.
- **Reading a flat forecast as certainty.** The point forecast may be flat while the interval grows quickly.

## Frequently asked questions

### AIC, AICc or BIC?

AICc is a good default for short series. BIC favors smaller models and is useful when you want the simplest adequate one. When they agree, as here, the choice is easy.

### Why does the forecast level off?

In ARIMA(1,1,0) the predicted changes shrink geometrically (by 0.423 each step), so the level settles after a few days. The uncertainty does not settle, because each future change adds its own error.

### Can the search include seasonal models?

Yes. Give the seasonal length (12 for monthly data) and how many seasonal AR and MA terms to allow; the comparison works the same way. Decide the seasonal difference first, as you decide d: a series whose yearly pattern repeats usually needs one.

### What do the notes in the table of models mean?

Some models have no best fit for a series: the fit keeps improving while an AR and an MA part become alike and cancel out. StatLab gives such a model at its best point inside and marks it "better still at the edge", or says that it could not be fitted. "A root on the unit circle" marks a moving average part at its edge, often a sign of one difference too many. No model is left out without a word.

### Is the best model the true model?

No. It is the best of the candidates by one criterion on this sample. Models with close criteria give similar forecasts and are equally defensible.
