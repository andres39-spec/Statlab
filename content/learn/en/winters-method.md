---
title: Winters' method: forecast seasonal data with trend
description: How Winters' method (Holt-Winters) smooths level, trend and seasonal factors to forecast seasonal series, with a worked quarterly example.
slug: winters-method
category: time-series
tools: stat.time-series.winters
related: decomposition, double-exponential-smoothing, forecast-with-best-arima, time-series-plot
updated: 2026-12-24
---

**Winters' method**, also called Holt-Winters exponential smoothing, forecasts series that have both a trend and a seasonal pattern. It extends [double exponential smoothing](learn:double-exponential-smoothing) with a third smoothed quantity: one seasonal factor for each season of the cycle. Every period updates the level, the trend and the factor for the current season, so the forecast follows changes in growth and in the shape of the season.

## In plain words

Some numbers grow over the years and also follow the same pattern every year, like ice cream sales or air conditioners: high in summer, low in winter, a little higher each year. Winters' method forecasts such a series by keeping three running estimates, updated with every new period: the current size of the business, how fast it is growing, and how much each season usually runs above or below that size. Each update leans more on recent periods and less on old ones, the way you trust last month's weather more than last decade's when packing for a trip.

## When to use it

- A [time series plot](learn:time-series-plot) shows a repeating seasonal pattern and a trend.
- The trend or the seasonal pattern may change slowly over the years, so fixed indices from a [decomposition](learn:decomposition) would go stale.
- You need forecasts for the next cycle (the next four quarters or twelve months) that update with each new period.
- You have at least two full cycles of data; StatLab needs two to set its starting values, and three or more give the seasonal indices more to rest on.

## How it works

Choose the form first. In the **multiplicative** form the seasonal indices are ratios (1.30 means 30% above the level), suitable when the seasonal swings grow with the level. In the **additive** form they are amounts added to the level, suitable when the swings stay the same size.

For the multiplicative form with seasonal length p and weights α (level), γ (trend) and δ (seasonal), each period t updates:

```formula
fitₜ = (Lₜ₋₁ + Tₜ₋₁) · Sₜ₋ₚ
Lₜ = α·(yₜ / Sₜ₋ₚ) + (1 − α)·(Lₜ₋₁ + Tₜ₋₁)
Tₜ = γ·(Lₜ − Lₜ₋₁) + (1 − γ)·Tₜ₋₁
Sₜ = δ·(yₜ / Lₜ) + (1 − δ)·Sₜ₋ₚ
F(t+m) = (Lₜ + m·Tₜ) · S        S the latest index of that season
```

The level update deseasonalizes the new observation with last cycle's index for this season. The trend update is the same as in Holt's method. The seasonal update mixes this period's ratio to the level with last cycle's index. The additive form subtracts and adds where the multiplicative divides and multiplies. The fit of period t is the forecast made one period earlier, before yₜ was known, and the error is yₜ − fitₜ.

**Starting values.** StatLab sets them as common quality software's help describes: L₀ and T₀ are the intercept and slope of the least-squares line of the first p values on the periods 1, …, p, and each seasonal index is the mean, season by season, of the data less the least-squares line of the whole series on 1, …, n (the additive form). For the multiplicative form StatLab takes the data over that line instead, which the help does not spell out; the indices then average 1. Updating starts with period 1.

**Weights.** StatLab's default is 0.2 for all three. It can also search for the weights from 0 to 1 that make the sum of squared one-step errors smallest: a grid with steps of 0.1, then Newton's method from the two best points and the best on each face of the cube, so a weight that belongs at 0 or 1 is found there, a StatLab option that common quality software does not offer. With the level's weight at 0 the level never follows the data, so the trend never changes and its weight has no effect; the search then gives it as 0.

**Accuracy.** MAPE is the mean of |eₜ/yₜ| as a percentage (over the values that are not 0, which StatLab leaves out), MAD the mean of |eₜ| and MSD the mean of eₜ².

**Prediction limits.** From the origin, the last period used, the forecast m periods ahead has limits F ± z·dₘ·ΔW, after Brown (1963), as common quality software's help gives them: ΔW is the mean absolute one-step error through the origin (for the multiplicative form, of yₜ/Sₜ₋ₚ − (Lₜ₋₁ + Tₜ₋₁), on the deseasonalized scale), z the normal quantile of the level, and dₘ, 1.25 at m = 1, grows with m through the largest weight θ:

```formula
dₘ = 1.25 · √( (1 + θ/(1 + ν)³ · (1 + 4ν + 5ν² + 2θ(1 + 3ν)m + 2θ²m²)) / (1 + θ/(1 + ν)³ · (1 + 4ν + 5ν² + 2θ(1 + 3ν) + 2θ²)) ),   ν = 1 − θ
```

## Example

A maker of air-conditioning compressors ships most units in spring and summer. Quarterly shipments for five years:

| Year | Q1 | Q2 | Q3 | Q4 |
| --- | --- | --- | --- | --- |
| 1 | 438 | 592 | 687 | 351 |
| 2 | 506 | 684 | 751 | 428 |
| 3 | 522 | 699 | 850 | 446 |
| 4 | 551 | 747 | 898 | 483 |
| 5 | 610 | 806 | 951 | 502 |

The swings grow with the level, so the multiplicative form fits. Starting values: the line through year 1's four quarters has intercept L₀ = 558.5 and slope T₀ = −16.6 a quarter, falling because year 1 ends on its low fourth quarter. The line through all 20 quarters is 509.41 + 11.018·t, and the mean ratio of each quarter to it gives the seasonal indices 0.8631, 1.1390, 1.3098 and 0.6876.

With α = γ = δ = 0.2, the first update (year 1, Q1):

- Fit: (558.5 − 16.6) × 0.8631 = 467.7. Actual: 438.
- Level: 0.2 × (438 / 0.8631) + 0.8 × 541.9 = 535.01.
- Trend: 0.2 × (535.01 − 558.5) + 0.8 × (−16.6) = −17.98.
- Q1 index: 0.2 × (438 / 535.01) + 0.8 × 0.8631 = 0.8542.

```chart
{"type": "lines", "title": "Quarterly compressor shipments and Winters' one-step fits", "x": ["Y1 Q1", "Y1 Q2", "Y1 Q3", "Y1 Q4", "Y2 Q1", "Y2 Q2", "Y2 Q3", "Y2 Q4", "Y3 Q1", "Y3 Q2", "Y3 Q3", "Y3 Q4", "Y4 Q1", "Y4 Q2", "Y4 Q3", "Y4 Q4", "Y5 Q1", "Y5 Q2", "Y5 Q3", "Y5 Q4"], "series": [{"name": "Shipments", "y": [438, 592, 687, 351, 506, 684, 751, 428, 522, 699, 850, 446, 551, 747, 898, 483, 610, 806, 951, 502]}, {"name": "Fit, α = γ = δ = 0.2", "y": [467.7, 588.9, 654.5, 335.4, 406.9, 556.6, 665.0, 355.0, 472.7, 645.3, 754.2, 415.2, 538.7, 729.4, 855.4, 462.6, 594.4, 808.7, 949.8, 508.9]}], "xLabel": "Quarter", "yLabel": "Compressors shipped"}
```

The falling start drags the fits of years 1 and 2 low, and the method takes until year 3 to catch up; over all 20 quarters the one-step errors have MAPE 6.82%, MAD 40.77 and MSD 2970.9. At the end of year 5 the level is 697.18, the trend 12.34 a quarter, and the seasonal indices 0.9075, 1.1993, 1.3845 and 0.7263.

Forecasts for year 6, with 95% prediction limits:

| Quarter | Q1 | Q2 | Q3 | Q4 |
| --- | --- | --- | --- | --- |
| α = γ = δ = 0.2 | 643.9 | 865.8 | 1016.5 | 542.3 |
| 95% limits | 543.9 to 743.8 | 763.7 to 967.8 | 912.3 to 1120.8 | 435.6 to 648.9 |
| weights searched: α = 0.818, γ = 0.207, δ = 0 | 639.7 | 855.5 | 996.8 | 530.1 |

For Q1: (697.18 + 12.34) × 0.9075 = 643.9, and the limits are 643.9 ± 1.96 × 1.25 × 40.79, ΔW = 40.79 being the mean absolute one-step error on the deseasonalized scale. The weights StatLab's search finds bring MSD down to 794.6; with δ = 0 they keep the starting indices for good. The two sets of forecasts differ by 20 units at most, well inside the limits, so the plan does not depend on the exact weights. The plant schedules about 1,000 to 1,020 compressors for the third quarter.

## How to read the results

### In plain words

Shipments now run at about 700 compressors a quarter, growing by about 12 a quarter, and the third quarter runs about 38% above that level while the fourth runs about a quarter below it. Each guess one quarter ahead, made before the quarter was known, missed by about 7% on average, mostly in the first two years, when the method was still finding its feet. For year 6 the method expects about 644, 866, 1,017 and 542 compressors. For the third quarter it gives a range from about 912 to 1,121 that should catch the actual number about 95 out of every 100 times, and the ranges widen the further ahead they look. A second set of weights changes the guesses by 20 at most, so the plan does not depend on that choice. Plan for about 1,000 to 1,020 units in the third quarter, and update the forecast each quarter as actual shipments arrive.

### The details

- **Seasonal indices** read like decomposition indices: 1.3845 means Q3 runs about 38% above the level.
- **Level and trend** give the deseasonalized size of the business and its current growth per period.
- **Weights** show what adapts fast. A large δ means the seasonal shape changes from cycle to cycle; a small one means it is stable.
- **Accuracy measures** describe one-step errors from period 1 on, the start included; forecasts a full cycle ahead carry more error, which dₘ widens the limits for.
- **Prediction limits** are a rule of thumb rather than an exact interval: they take the one-step errors as independent and the model as right.

## Common mistakes

- **Too little history.** With fewer than two cycles StatLab refuses; with only two or three, each seasonal index rests on two or three values.
- **Using the additive form when swings grow.** The forecasts then understate the peaks and overstate the troughs as the level rises. Here the additive form misses by 8.08% on average against 6.82%.
- **Over-fitting the weights.** With 20 errors, a three-way search can fit noise; check that the weights found give sensible forecasts, as here, where δ = 0 freezes the seasonal shape.
- **Forgetting the starting values.** The start from the first cycle can be poor, as year 1's falling line is here; it changes the early fits, the accuracy measures and, in short series, the weights that look best.

## Frequently asked questions

### Multiplicative or additive?

Look at how the seasonal swings change as the level rises. Here the gap between Q3 and Q4 grew from 336 units in year 1 to 449 in year 5, so multiplicative fits. If the gap stays about the same, use additive.

### How is Winters' method different from decomposition?

Decomposition estimates one trend line and one fixed set of seasonal indices from the whole history. Winters' method updates all three parts every period, so recent years count more. With a stable pattern they give similar forecasts.

### How far ahead can I forecast?

Mechanically, as far as you like: the trend line continues and the seasonal indices repeat. In practice, one or two cycles ahead is reasonable; beyond that, the assumption that the trend continues dominates, and the limits grow only through dₘ.

### Does Winters' method give prediction intervals?

The smoothing equations alone give point forecasts. StatLab adds Brown's limits, as common quality software's help gives them: a rule of thumb built from the mean absolute one-step error, not an interval from a statistical model. For the multiplicative form they are not scaled by the seasonal index, so they are the same width in a high season and a low one. An exact interval needs a model behind the method, such as a state space form of exponential smoothing or a seasonal [ARIMA](learn:arima) model.

### Where does StatLab differ from common quality software?

The help does not say how it starts the multiplicative indices; StatLab takes the mean ratio of the data to the line of the whole series. MAPE leaves out the values that are 0, where it would divide by 0. ΔW is the mean absolute error over periods 1 to the origin. Searching for the weights is StatLab's own option. Choosing a forecast origin inside the series lets the values after it check the forecasts.
