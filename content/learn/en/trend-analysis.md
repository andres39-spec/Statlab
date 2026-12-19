---
title: Trend analysis: fit linear, quadratic and exponential trends
description: How trend analysis fits a linear, quadratic or exponential curve to a time series, how to compare models with MAPE, MAD and MSD, and how to forecast.
slug: trend-analysis
category: time-series
tools: stat.time-series.trend
related: decomposition, double-exponential-smoothing, moving-average-forecast, time-series-plot, regression-analysis
updated: 2026-12-02
---

**Trend analysis** fits a smooth curve of time to a series, such as monthly orders or weekly scrap, and extends that curve to forecast the next periods. It is the simplest forecasting model: the whole history gets one equation, every point carries the same weight, and there is no seasonal pattern. Use it when the series moves steadily in one direction and you want a clear, explainable projection.

## In plain words

Trend analysis draws one smooth curve through a whole history, such as monthly orders, and extends it to forecast the next months, like extending the line of a child's growth chart. Every month counts the same and there is no seasonal pattern. It suits series that move steadily in one direction when you want a simple projection you can explain.

## When to use it

- A [time series plot](learn:time-series-plot) shows a steady rise or fall without a repeating seasonal pattern.
- You need a forecast a few periods ahead that you can explain with one equation.
- You want to compare a straight-line trend with a curved one (accelerating or slowing growth).
- You need a trend line to remove before looking at what is left, for example before a [decomposition](learn:decomposition).

If the series has seasons, use decomposition or [Winters' method](learn:winters-method). If the trend itself drifts over time, smoothing methods such as [double exponential smoothing](learn:double-exponential-smoothing) adapt better.

## How it works

Number the periods t = 1, 2, …, n and fit one of these models by least squares:

```formula
Linear:       ŷₜ = b₀ + b₁·t
Quadratic:    ŷₜ = b₀ + b₁·t + b₂·t²
Exponential:  ŷₜ = b₀ · b₁ᵗ
```

The linear model adds the same amount each period. The quadratic adds an amount that grows or shrinks by a constant step, so it can bend up or down. The exponential model grows by the same percentage each period: b₁ = 1.03 means 3% per period. This article fits the exponential model by a straight line on ln(yₜ), which is the usual approach; a direct nonlinear fit gives slightly different coefficients.

Three accuracy measures compare the fits, using the errors eₜ = yₜ − ŷₜ:

```formula
MAPE = (100/n) · Σ |eₜ / yₜ|     (mean absolute percentage error)
MAD  = (1/n) · Σ |eₜ|            (mean absolute deviation)
MSD  = (1/n) · Σ eₜ²             (mean squared deviation)
```

Smaller is better for all three. MAPE is in percent, MAD is in the data's units, and MSD punishes large misses more.

## Example

A distributor of industrial fasteners tracks orders received per month for two years:

| Months | Orders |
| --- | --- |
| 1–6 | 475, 385, 461, 451, 465, 482 |
| 7–12 | 455, 507, 505, 611, 556, 557 |
| 13–18 | 573, 579, 585, 615, 650, 650 |
| 19–24 | 693, 684, 706, 757, 753, 749 |

The three fitted models:

| Model | Equation | MAPE | MAD | MSD |
| --- | --- | --- | --- | --- |
| Linear | 393.605 + 14.858·t | 3.61 | 19.47 | 742.2 |
| Quadratic | 417.777 + 9.280·t + 0.22312·t² | 3.24 | 17.39 | 651.2 |
| Exponential | 411.947 × 1.026245ᵗ | 3.26 | 17.49 | 655.9 |

```chart
{"type": "lines", "title": "Monthly orders with linear and exponential trends", "x": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24"], "series": [{"name": "Orders", "y": [475, 385, 461, 451, 465, 482, 455, 507, 505, 611, 556, 557, 573, 579, 585, 615, 650, 650, 693, 684, 706, 757, 753, 749]}, {"name": "Linear trend", "y": [408.5, 423.3, 438.2, 453.0, 467.9, 482.8, 497.6, 512.5, 527.3, 542.2, 557.0, 571.9, 586.8, 601.6, 616.5, 631.3, 646.2, 661.1, 675.9, 690.8, 705.6, 720.5, 735.3, 750.2]}, {"name": "Exponential trend", "y": [422.8, 433.9, 445.2, 456.9, 468.9, 481.2, 493.9, 506.8, 520.1, 533.8, 547.8, 562.2, 576.9, 592.0, 607.6, 623.5, 639.9, 656.7, 673.9, 691.6, 709.8, 728.4, 747.5, 767.1]}], "xLabel": "Month", "yLabel": "Orders"}
```

The linear fit leaves a pattern: its residuals are mostly negative from month 11 to month 18 and mostly positive in the last six months, which means the growth is speeding up. The quadratic and exponential models both capture that curve and fit almost equally well (MSD 651 against 656). The exponential model reads as growth of about 2.6% per month.

Forecasts for the next six months:

| Month | 25 | 26 | 27 | 28 | 29 | 30 |
| --- | --- | --- | --- | --- | --- | --- |
| Linear | 765.1 | 779.9 | 794.8 | 809.6 | 824.5 | 839.4 |
| Quadratic | 789.2 | 809.9 | 831.0 | 852.6 | 874.5 | 897.0 |
| Exponential | 787.3 | 807.9 | 829.1 | 850.9 | 873.2 | 896.1 |

The curved models agree within a unit by month 30, and both sit about 57 orders above the straight line. The distributor plans warehouse staffing on the exponential forecast, because steady percentage growth is easier to defend than a quadratic, and it will check the forecast every month against actual orders.

## How to read the results

### In plain words

Orders are growing faster over time: the straight line misses low in the middle months and high in the last ones, so a curve fits better. The two curved models fit almost equally well; one reads as steady growth of about 2.6% a month. Both forecast about 896 orders by month 30, some 57 above the straight line. Small differences in their accuracy scores are noise; the 57-order gap between reasonable models is part of the uncertainty of the forecast. Plan on the curved forecast and compare it with real orders every month.

### The details

- **Compare the accuracy measures across models,** but do not chase small differences. A gap like 651 against 656 is noise.
- **Look at the residuals over time.** A run of same-signed residuals means the model shape is wrong, as with the linear fit here.
- **Read the coefficients in business terms.** The linear slope is the added amount per period (14.9 orders a month); the exponential b₁ is the growth factor (2.6% a month).
- **Treat forecast differences as model risk.** When reasonable models disagree by 57 orders after six months, that spread is part of the answer.

## Common mistakes

- **Extrapolating far.** A trend fitted to 24 months says little about month 48; a quadratic can turn sharply once it leaves the data.
- **Fitting a trend to seasonal data.** A seasonal swing inflates the errors and can bias the slope if the series starts and ends in different seasons.
- **Ignoring a level shift.** A new customer or a price change can create a step that a smooth curve turns into a false slope.
- **Treating the accuracy measures as forecast error.** MAPE, MAD and MSD describe the fit to past data; real forecast errors are usually larger.

## Frequently asked questions

### Which accuracy measure should I use to choose a model?

Use MSD if large misses are costly, MAD if you want an error in the data's units, and MAPE to compare series with different scales. They usually agree; when they disagree, the models are close and other reasons should decide.

### How is trend analysis different from linear regression?

It is a regression with time as the only predictor. The difference is in how you use it: the goal is a forecast, and the observations are ordered in time, so the errors are often correlated. That makes the usual regression p-values too optimistic.

### What if growth levels off?

None of the three models has a ceiling. An S-curve (logistic) model rises and then levels off toward a limit, which suits adoption or saturation, such as the share of machines converted to a new tool. Over a short horizon, a quadratic with a negative b₂ can also describe slowing growth, but it will eventually turn down.

### How many periods do I need?

At least a dozen for a straight line, and more for a curve. With fewer points, a curve fits noise and its forecasts swing widely.
