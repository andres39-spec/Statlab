---
title: Double exponential smoothing (Holt's method) for trending data
description: How double exponential smoothing tracks a level and a trend to forecast a series that grows or declines, how the two weights work, and how to read the forecast.
slug: double-exponential-smoothing
category: time-series
tools: stat.time-series.double-exponential
related: single-exponential-smoothing, winters-method, trend-analysis, arima
updated: 2026-12-02
---

**Double exponential smoothing**, also called Holt's method, forecasts a series that has a trend. It keeps two smoothed quantities, the current level and the current slope, and updates both every period. Forecasts continue the latest slope in a straight line. Unlike a fitted trend line, the slope can change over time, so the forecast adapts when growth speeds up or slows down.

## In plain words

Double exponential smoothing forecasts a series that keeps growing or shrinking. It tracks two things as each new period arrives: where the series is now, and how fast it is climbing. Recent periods count more than old ones, so if growth speeds up or slows down, the forecast follows. The forecast simply continues the latest climb in a straight line, like extending the last stretch of a road.

## When to use it

- The series grows or declines, with no seasonal pattern.
- The rate of growth may change over time, so a single straight line for the whole history is too rigid.
- You need short- to medium-term forecasts that update as each month's data arrive.
- [Single exponential smoothing](learn:single-exponential-smoothing) leaves a run of same-signed errors because it cannot follow the trend.

If the series also has seasons, use [Winters' method](learn:winters-method). If the trend is steady and you want one equation for the whole history, use [trend analysis](learn:trend-analysis).

## How it works

With a level weight α and a trend weight γ (some texts call it β), both between 0 and 1, each period updates the level Lₜ and the trend Tₜ:

```formula
Lₜ = α·yₜ + (1 − α)·(Lₜ₋₁ + Tₜ₋₁)
Tₜ = γ·(Lₜ − Lₜ₋₁) + (1 − γ)·Tₜ₋₁
F(t+h) = Lₜ + h·Tₜ
```

The level mixes the new observation with where the previous level and trend said it would be. The trend mixes the latest change in level with the previous trend. The forecast h periods ahead extends the current level by h steps of the current trend.

- **α** controls how fast the level reacts; **γ** controls how fast the slope reacts. A small γ keeps the slope stable; a large γ lets it swing with every bump.
- **Starting values.** L₀ and T₀ are the intercept at period 0 and the slope of a least-squares line. With weights you give, StatLab fits the line through all the data, as common quality software does. When it chooses the weights it fits the line through the first six periods instead: a start from all the data already knows where the series ends, so the search would favor weights near 0, a fixed straight line, over a forecast that adapts.
- **Choosing the weights.** StatLab picks the pair between 0 and 1 that minimizes the sum of squared one-step-ahead errors, solved exactly rather than on a grid. Common quality software instead estimates them from an ARIMA(0,2,2) model; the two can differ, and StatLab says which it used.

The forecast h periods ahead has 95% prediction limits of F ± 1.96·dₕ·MAD, where dₕ = 1.25·cₕ/c₁ and cₕ² = 1 + β/(1 + δ)³·[(1 + 4δ + 5δ²) + 2β(1 + 3δ)h + 2β²h²], with β the larger of α and γ and δ = 1 − β. They widen with h, since an error in the slope grows with every step.

## How to do it in StatLab

Put the observations in one column in time order, one per period, with no gaps. Choose **Stat › Time Series › Double exponential smoothing** and pick the column. Leave **Weights** at **Optimal** to let StatLab choose α and γ, or choose **Given** and type both. Give the number of forecasts, and a period to forecast from if you want to see how the method would have done from an earlier point (leave it empty for the last period). StatLab shows α and γ, the starting level and trend, MAPE, MAD and MSD, each period's level, trend, fit and residual (the error), the forecasts with their 95% prediction limits, and a chart of the data, the fits and the forecasts. On the fittings below it chooses α = 0.406 and γ = 0.144 and forecasts 403.9 orders for month 25, with limits from 386.4 to 421.4.

## Example

A distributor tracks monthly orders for a hydraulic fitting over two years:

| Months | Orders |
| --- | --- |
| 1–6 | 298, 312, 323, 302, 308, 315 |
| 7–12 | 332, 333, 343, 344, 346, 350 |
| 13–18 | 351, 361, 353, 361, 370, 383 |
| 19–24 | 371, 372, 380, 394, 391, 405 |

The line through the first six months gives L₀ = 304.47 and T₀ = 1.486. The best weights are α = 0.406 and γ = 0.144 (sum of squared errors 1790.5). The first step:

- Forecast for month 1: 304.47 + 1.486 = 305.95. Actual: 298.
- L₁ = 0.406 × 298 + 0.594 × 305.95 = 302.73.
- T₁ = 0.144 × (302.73 − 304.47) + 0.856 × 1.486 = 1.02.
- Forecast for month 2: 302.73 + 1.02 = 303.75.

```chart
{"type": "lines", "title": "Monthly fitting orders and one-step-ahead Holt forecasts", "x": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24"], "series": [{"name": "Orders", "y": [298, 312, 323, 302, 308, 315, 332, 333, 343, 344, 346, 350, 351, 361, 353, 361, 370, 383, 371, 372, 380, 394, 391, 405]}, {"name": "Forecast, α = 0.406, γ = 0.144", "y": [306.0, 303.7, 308.6, 316.8, 312.3, 311.8, 314.5, 324.0, 330.6, 339.3, 345.2, 349.5, 353.8, 356.5, 362.5, 362.2, 365.2, 371.0, 380.3, 380.5, 380.5, 383.7, 391.9, 395.5]}], "xLabel": "Month", "yLabel": "Orders"}
```

The slope starts low, because the first six months happen to be noisy, and climbs to about 4 orders a month by month 10 as the data show steady growth. By month 24 the level is 399.36 and the trend is 4.52 orders per month. Accuracy and forecasts:

| Weights | MAPE | MAD | MSD | Months 25–30 |
| --- | --- | --- | --- | --- |
| α = 0.406, γ = 0.144 (optimal) | 2.08 | 7.14 | 74.61 | 403.9, 408.4, 412.9, 417.5, 422.0, 426.5 |
| α = 0.30, γ = 0.10 (given) | 1.90 | 6.50 | 60.27 | 402.8, 407.1, 411.4, 415.6, 419.9, 424.2 |

For month 25: 399.36 + 4.52 = 403.9, with 95% prediction limits from 386.4 to 421.4; by month 30 they widen to 400.0 to 453.0. The given weights start from the line through all 24 months (L₀ = 297.78, T₀ = 4.171), which already knows where the series ends, so their smaller errors are not a fair contest with the optimal pair; compare given weights with each other. The two pairs' forecasts differ by less than 3 orders after six months, so the forecast is not sensitive to the exact weights. The distributor plans purchases of the fitting at about 404 to 427 a month over the next half year.

## How to read the results

### In plain words

At the end of the two years the orders stand at about 399 a month and are growing by about 4.5 orders a month. Continuing that climb gives forecasts of about 404 orders next month rising to about 427 in six months. One-step-ahead forecasts on the past data missed by about 2% on average. Trying other weights moved the six-month forecasts by fewer than 3 orders, so the result does not hinge on fine-tuning. Plan purchases at about 404 to 427 a month, and expect forecasts further ahead to miss by more.

### The details

- **The final level** is the smoothed current value of the series; **the final trend** is the current growth per period (4.5 orders a month here).
- **The forecast** is a straight line from the final level with the final slope. It does not curve.
- **The weights** say how quickly each part adapts. A γ near 0 means the slope barely changes; the method then behaves like a trend line that follows the level.
- **MAPE, MAD and MSD** describe one-step-ahead errors on past data. Errors several months ahead will be larger, and they grow with h.

## Common mistakes

- **Extrapolating a trend too far.** A straight-line forecast twelve or more periods out assumes growth continues unchanged; the further out, the riskier.
- **Using it on seasonal data.** The seasonal swing would be read as changes in trend; use Winters' method.
- **Large γ on noisy data.** The slope then chases noise and long-range forecasts swing from period to period.
- **Ignoring the starting values.** With short series, a poor initial slope can distort the first year of forecasts, as the low T₀ does here in the first months.

## Frequently asked questions

### What is the difference between double exponential smoothing and trend analysis?

Trend analysis fits one line to all the data, with equal weight on every period. Double exponential smoothing lets the level and slope change, giving recent data more weight. Here a line through all 24 months has a slope of 4.17 orders a month, while the current smoothed trend is 4.52.

### Should I damp the trend?

A damped trend shrinks the slope gradually in long-range forecasts, so the forecast levels off. It often gives safer forecasts many periods ahead, at the cost of one more parameter.

### How is it related to ARIMA?

Holt's method gives the same forecasts as an [ARIMA](learn:arima)(0,2,2) model with matching coefficients. Fitting that ARIMA model gives prediction intervals; common quality software chooses the weights that way, where StatLab minimizes the squared one-step errors directly.

### Why is it called "double"?

An older version, Brown's method, applies single exponential smoothing twice with one weight. Holt's version uses two weights, one for the level and one for the trend, and both names are used for the method.
