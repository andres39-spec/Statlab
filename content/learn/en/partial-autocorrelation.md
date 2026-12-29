---
title: Partial autocorrelation (PACF): identify the AR order
description: What the partial autocorrelation function measures, how it differs from the ACF, and how its cutoff identifies the order of an autoregressive model.
slug: partial-autocorrelation
category: time-series
tools: stat.time-series.partial-autocorrelation
related: autocorrelation, arima, forecast-with-best-arima
updated: 2026-12-24
---

The **partial autocorrelation** at lag k is the correlation between yₜ and yₜ₋ₖ after removing the effect of the observations in between (yₜ₋₁ through yₜ₋ₖ₊₁). The **partial autocorrelation function (PACF)** lists it for lags 1, 2, 3 and so on. Where the [autocorrelation function](learn:autocorrelation) mixes direct and indirect links, the PACF keeps only the direct one, so it shows how many past values a process actually "remembers". Its main use is to choose the order of an autoregressive (AR) model.

## In plain words

Readings taken one after another often echo their recent past: a warm oven stays warm for a while. But an echo can be direct, or just passed along, like a rumor that reaches you through a friend rather than from the source. This tool measures how strongly each reading is tied directly to the reading 1, 2, 3 or more steps back, once the steps in between are accounted for. The number of steps with a real direct tie tells you how far back the process actually remembers.

## When to use it

- You are identifying an [ARIMA](learn:arima) model and need the AR order p.
- The ACF decays slowly or oscillates, and you want to know whether one or two lags explain it.
- You want to check that the residuals of a fitted model have no remaining direct dependence.
- You are studying a feedback process, such as a control loop, where the current value depends on the last few values.

## How it works

The partial autocorrelation at lag k, written φₖₖ, is the last coefficient when you fit an autoregressive model of order k:

```formula
yₜ = c + φₖ₁·yₜ₋₁ + φₖ₂·yₜ₋₂ + … + φₖₖ·yₜ₋ₖ + eₜ
```

Fit AR(1) and take its coefficient: that is φ₁₁, which equals r₁. Fit AR(2) and take the coefficient of yₜ₋₂: that is φ₂₂. In practice the values come from the autocorrelations through the Durbin–Levinson recursion, which solves the Yule–Walker equations one order at a time. For lag 2 it reduces to:

```formula
φ₂₂ = (r₂ − r₁²) / (1 − r₁²)
```

For a random series, the PACF values are approximately normal with standard error 1/√n, so the usual bounds are ±2/√n. StatLab, as common quality software does, takes Student's t on n − 1 degrees of freedom in place of the 2, so its limits are ±t(n − 1; 0.975)/√n, a hair wider for short series.

The identification rules:

| Process | ACF | PACF |
| --- | --- | --- |
| AR(p) | Decays gradually (possibly oscillating) | Cuts off after lag p |
| MA(q) | Cuts off after lag q | Decays gradually |
| ARMA(p, q) | Decays after lag q | Decays after lag p |

## How to do it in StatLab

Type the readings into one column in time order, taken at even intervals. Choose **Stat › Time Series › Partial autocorrelation** and pick the column. Leave **Number of lags** blank for the default, n/4 for up to 240 values and √n + 45 above, or give a number from 1 to half the values, at most 1,000; past about n/4 lags the values lean on few pairs and wander. **Differences at lag** takes each value less the one that many steps before it first (1 for a trend, 12 for a monthly season; 0 leaves the series as it is). Empty cells at the ends of the column are left out; a gap inside the series is refused. StatLab works the partial autocorrelations out from the autocorrelations by the Durbin–Levinson recursion and gives each with its t, the limits, a correlogram with the limits dashed, and both explanations. On the oven's readings below it gives the article's ten values and limits of ±0.258.

## Example

A curing oven runs under a temperature controller. The deviation from setpoint (°C) is logged every 30 seconds; 60 consecutive readings:

−0.3, −0.6, 0.7, 1.7, 1.6, 1.3, −0.1, −0.3, −1.6, 0.0, 0.9, 1.0, 1.0, 0.4, −0.4, 0.6, 0.9, −0.4, −0.4, −1.8, 0.2, 0.9, 0.8, 2.5, 4.0, 2.5, 0.8, 0.6, 1.8, 1.2, 0.3, 0.9, 0.9, 1.1, 1.2, −0.7, −2.0, −4.1, −3.0, 0.7, 1.0, 1.8, 2.1, 0.9, −0.2, −0.6, −1.3, −1.1, −0.4, 0.8, 1.7, 0.4, 0.3, −0.7, −0.9, −0.1, 0.3, 0.2, 0.3, −0.4

The mean deviation is 0.315 °C. The ACF swings from positive to negative and back: 0.656, 0.191, −0.150, −0.336, −0.294, −0.145, 0.040, 0.178, 0.143, 0.099. That damped wave says the temperature oscillates around setpoint, but not how many lags drive it. The PACF does:

```chart
{"type": "bar", "title": "Partial autocorrelation of oven temperature deviation", "categories": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"], "values": [0.656, -0.421, -0.112, -0.15, 0.085, -0.033, 0.091, 0.027, -0.124, 0.15], "lines": [{"value": 0.258, "label": "+0.258"}, {"value": -0.258, "label": "−0.258"}], "yLabel": "Partial autocorrelation"}
```

The bounds are ±2/√60 = ±0.258 (StatLab's 2.0010/√60 gives the same three decimals). Lag 1 (0.656) and lag 2 (−0.421) are beyond them; every lag from 3 to 10 is inside. For lag 2, (0.191 − 0.656²) / (1 − 0.656²) = −0.42.

The PACF cuts off after lag 2, so an AR(2) model is the natural candidate. A least-squares fit gives:

```formula
ŷₜ = 0.164 + 0.940·yₜ₋₁ − 0.428·yₜ₋₂
```

The positive first coefficient carries the temperature forward; the negative second one pulls it back, which produces the oscillation. With these coefficients the model implies a cycle of about 8 readings, or 4 minutes, which matches the swings in the ACF. The residuals of this model show no remaining pattern: the Ljung–Box statistic for 10 lags is 6.63 with 8 degrees of freedom, p = 0.58. An AR(1) model would not be enough: its residuals still have a lag-1 autocorrelation of 0.278 and a lag-4 autocorrelation of −0.336.

For the process engineer, the result points to an underdamped control loop. Reducing the controller's gain or adding derivative action would be the next experiment, checked by repeating the PACF on new data.

## How to read the results

### In plain words

The oven's temperature has a direct tie to the reading just before it and, in the opposite direction, to the one before that; from three steps back on, every tie is small enough to be chance. So the process remembers two readings: the first carries the temperature onward and the second pulls it back, which makes it swing around the setpoint in cycles of about 4 minutes. A model built on those two steps leaves nothing but noise behind. For the engineer this points to a control loop that overshoots: try a lower controller gain, then repeat the check on new data.

### The details

- **Count the significant lags before the cutoff.** That count is the candidate AR order.
- **Look at the sign.** A negative φ₂₂ after a positive φ₁₁ means overshoot and correction, typical of feedback loops.
- **Read the ACF and PACF together.** If neither cuts off, consider an ARMA model and compare candidates by AIC or BIC, as in [forecast with best ARIMA](learn:forecast-with-best-arima).
- **Expect an occasional stray bar.** With ten lags at 95% bounds, one value outside by chance is not unusual.

## Common mistakes

- **Computing the PACF on a non-stationary series.** A trend or random walk gives a PACF of nearly 1 at lag 1 and little else; difference the series first.
- **Choosing the order from one borderline lag.** A value just past the bound at lag 7 rarely justifies an AR(7) model.
- **Forgetting to check the residuals.** The PACF only suggests a model; the residual ACF and Ljung–Box test confirm it.
- **Using too short a series.** With fewer than about 50 points, the bounds are wide and the cutoff is hard to see.

## Frequently asked questions

### Why does the PACF at lag 1 equal the ACF at lag 1?

There are no observations between yₜ and yₜ₋₁ to remove, so the partial and ordinary correlations are the same.

### Can partial autocorrelations be larger than 1?

Not when computed from the autocorrelations of a stationary series. Values near ±1 at lag 1 usually mean the series is not stationary.

### Do I need the PACF if I use automatic model selection?

Automatic selection compares candidates by an information criterion, which is quicker. The PACF still helps you understand why a model was chosen and spot problems such as a missing seasonal lag.

### How is the PACF different from cross correlation?

The PACF relates a series to its own past. Cross correlation relates one series to the past or future of another, such as a process input and its output.
