---
title: Moving average forecast: how to choose the length, with example
description: How a moving average forecasts the next period from the last few observations, how to choose its length with MAPE, MAD and MSD, and where it lags behind.
slug: moving-average-forecast
category: time-series
tools: stat.time-series.moving-average
related: single-exponential-smoothing, trend-analysis, moving-average-chart, time-series-plot
updated: 2026-12-02
---

A **moving average forecast** predicts the next period as the average of the last k observations. Each new observation enters the average and the oldest one drops out, so the forecast follows the level of the series while smoothing out random ups and downs. It suits series that wander around a level without a clear trend or season, such as weekly demand for a spare part, and it is easy to explain to anyone who plans from it.

## In plain words

A moving average forecast predicts next week as the average of the last few weeks. Each new week enters the average and the oldest drops out, so the forecast follows the level of the series while smoothing out random ups and downs. It suits series that wander around a level without a clear trend or season, such as weekly use of a spare part, and it is easy to explain to anyone who plans from it.

## When to use it

- The series has no strong trend or seasonal pattern on a [time series plot](learn:time-series-plot).
- You need a short-term forecast (the next period or a few) for inventory, staffing or material planning.
- You want a method anyone can check with a calculator.
- You want a baseline to compare more elaborate methods against.

If the series trends, a moving average will lag behind it; use [trend analysis](learn:trend-analysis) or double exponential smoothing. If you want recent weeks to count more than older ones, use [single exponential smoothing](learn:single-exponential-smoothing).

## How it works

With a moving average of length k, the forecast for period t + 1 is the mean of periods t − k + 1 through t:

```formula
F(t+1) = (yₜ + yₜ₋₁ + … + yₜ₋ₖ₊₁) / k
```

Each of the last k observations gets weight 1/k, and older ones get none. The forecast for every future period is the same flat value, because the method has no trend term.

The fitted values are the one-step-ahead forecasts, so the first k periods have none. Accuracy is measured on the errors eₜ = yₜ − F(t):

```formula
MAPE = (100/m) · Σ |eₜ / yₜ|    MAD = (1/m) · Σ |eₜ|    MSD = (1/m) · Σ eₜ²
```

where m is the number of periods with a forecast. A short length reacts quickly to real changes but also chases noise; a long length is smooth but slow. Compare lengths on the same set of periods, since a longer average has fewer forecasts.

A trailing average is not the same as a centered one. A centered moving average, used in [decomposition](learn:decomposition), puts the average in the middle of its window to show the trend; it cannot forecast, because it needs future values.

The forecast's 95% prediction limits are F ± 1.96·√MSD: √MSD estimates the standard deviation of the one-step errors, and 1.96 of them on each side hold about 95% of normal errors. They are the same width for every period ahead, a rough guide that assumes the series keeps behaving as it did.

## How to do it in StatLab

Put the observations in one column in time order, one per period, with no gaps. Choose **Stat › Time Series › Moving average**, pick the column and give the length. Tick **Center the moving averages** to show each average in the middle of its window, as a picture of the level; the fits and the forecasts are the trailing averages either way. Give the number of forecasts, and a period to forecast from if you want to see how the method would have done from an earlier point (leave it empty for the last period). StatLab shows each period's moving average, fit and residual (the error), MAPE, MAD and MSD over the periods it could fit, the forecasts with their 95% prediction limits, and a chart of the data, the fits and the forecasts. On the seal kits below with length 4 it forecasts 131 kits for week 21, with limits from 118.9 to 143.1 kits.

## Example

A maintenance storeroom tracks weekly use of a hydraulic seal kit for 20 weeks:

| Weeks | Kits used |
| --- | --- |
| 1–5 | 124, 130, 124, 104, 131 |
| 6–10 | 125, 114, 127, 124, 124 |
| 11–15 | 120, 127, 126, 133, 129 |
| 16–20 | 142, 135, 131, 126, 132 |

With k = 4, the forecast for week 5 is (124 + 130 + 124 + 104) / 4 = 120.5. Week 5 used 131, an error of +10.5. Continuing:

```chart
{"type": "lines", "title": "Weekly seal kit use and 4-week moving average forecast", "x": ["5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20"], "series": [{"name": "Kits used", "y": [131, 125, 114, 127, 124, 124, 120, 127, 126, 133, 129, 142, 135, 131, 126, 132]}, {"name": "Forecast, k = 4", "y": [120.5, 122.25, 121.0, 118.5, 124.25, 122.5, 122.25, 123.75, 123.75, 124.25, 126.5, 128.75, 132.5, 134.75, 134.25, 133.5]}], "xLabel": "Week", "yLabel": "Kits"}
```

Over weeks 5 to 20, the 4-week forecast has MAPE 3.81%, MAD 4.92 kits and MSD 38.19. The forecast for week 21, and for every week after it until new data arrive, is the mean of weeks 17 to 20: (135 + 131 + 126 + 132) / 4 = 131.0 kits.

The chart shows the main weakness. Use averaged 122.8 kits a week in weeks 1 to 12 and 131.8 in weeks 13 to 20, after a second production line started using the same kit. The forecast stayed below the actual use for weeks 13 to 16 and needed about four weeks, one full window, to catch up. The 95% prediction limits, 131 ± 1.96·√38.19, run from 118.9 to 143.1 kits.

To choose the length, the storeroom compares several on the same weeks (7 to 20):

| Length k | MAPE | MAD | MSD |
| --- | --- | --- | --- |
| 2 | 4.20 | 5.32 | 42.52 |
| 3 | 3.52 | 4.52 | 33.17 |
| 4 | 3.62 | 4.68 | 35.23 |
| 6 | 4.12 | 5.30 | 41.45 |

StatLab gives each length's measures over all the periods that length can fit, weeks 5 to 20 for length 4 (3.81, 4.92 and 38.19 above); the table takes the residuals of weeks 7 to 20 from StatLab's table for every length, so each is judged on the same weeks.

Lengths 3 and 4 do about equally well. Length 2 chases noise, such as the dip in week 7, and length 6 is slow to follow the step up. The storeroom keeps k = 4 because it smooths a little more with almost the same accuracy, and sets the reorder point from the 131-kit forecast plus safety stock.

## How to read the results

### In plain words

Averaging the last four weeks, the forecast for next week, and every week after until new data arrive, is 131 kits. On past weeks the forecasts missed by about 5 kits on average, under 4%. The chart shows the method's weakness: when a second line started using the kit in week 13, use jumped by about 9 kits a week, and the forecast took about four weeks, one full window, to catch up. Averaging three weeks did about as well, two weeks chased noise and six weeks lagged. Set the reorder point from 131 kits plus safety stock, and watch for a run of misses on one side, the sign that the level has moved.

### The details

- **The forecast** is a flat line at the last moving average. It says "about this much per period", not "rising" or "falling".
- **The accuracy measures** describe one-step-ahead errors on the past data. MAD in the data's units is often the easiest to use for safety stock.
- **A run of same-signed errors** means the level has shifted or the series trends; the forecast is lagging.

## Common mistakes

- **Using it on trending data.** Every forecast lags the trend by about (k + 1)/2 periods, so it is always behind.
- **Comparing lengths on different periods.** Longer averages skip more early periods; compare them on a common window.
- **Picking the length with the lowest MSD by a hair.** Small differences are noise; prefer the length that matches how fast real changes happen.
- **Confusing it with a moving average control chart.** A [moving average chart](learn:moving-average-chart) adds control limits to detect shifts; this method only forecasts.

## Frequently asked questions

### How long should the moving average be?

Long enough to smooth the noise and short enough to follow real changes. Try several lengths on the same periods and pick one with low error that also makes sense for the process, such as 4 weeks for a monthly rhythm.

### Why is the forecast the same for every future period?

The method only estimates the current level. Without a trend or a season, the best guess for week 22 is the same as for week 21.

### How does it compare with single exponential smoothing?

Both forecast a flat level. Exponential smoothing weights all past data, with weights that shrink with age, so it reacts smoothly and never drops an observation abruptly. In practice their accuracy is often similar.

### Can I use a weighted moving average?

Yes. Giving recent periods larger weights makes the forecast react faster. Exponential smoothing is the most common version of that idea.
