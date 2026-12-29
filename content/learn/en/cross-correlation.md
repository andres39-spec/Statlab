---
title: Cross correlation function: find the lag between two series
description: How the cross correlation function finds the delay between a process input and an output, how to read its lags and bounds, and why prewhitening matters.
slug: cross-correlation
category: time-series
tools: stat.time-series.cross-correlation
related: autocorrelation, correlation, arima, scatterplot
updated: 2026-12-24
---

The **cross correlation function (CCF)** measures the correlation between two time series at different time shifts (lags). It answers questions such as "does a change in booth humidity show up in coating weight, and how many samples later?". The lag with the strongest correlation estimates the delay between the two series, and its sign tells you whether they move together or in opposite directions. An ordinary [correlation](learn:correlation) looks only at lag 0 and can miss a strong relationship that takes time to appear.

## In plain words

Sometimes one reading affects another only after a delay: humidity in a paint booth may change the coating weight measured twenty minutes later. Cross correlation lines up two series of readings taken over time, shifts one against the other step by step, and measures at each shift how closely they move together. The shift where the link is strongest tells you the delay, and its sign tells you whether the two rise together or go in opposite directions.

## When to use it

- You suspect an input (temperature, humidity, feed rate) affects an output, but with a transport or process delay.
- You want to know which of two series leads the other.
- You are building a model with a lagged input, such as a transfer function or a regression on a lagged predictor.
- You want to align two logs recorded at different points in a line before comparing them.

## How it works

For series x and y of length n, with means x̄ and ȳ and standard deviations sₓ and s_y (computed with n in the denominator), the cross correlation at lag k is:

```formula
rₓᵧ(k) = c(k) / (sₓ · s_y)
c(k) = (1/n) · Σₜ (xₜ₊ₖ − x̄)(yₜ − ȳ)
```

StatLab, like R's ccf and common quality software, pairs x at time t + k with y at time t, so a large value at k = −2 means x leads y by two periods: what x does now shows up in y two periods later. A peak at a positive k means y leads x. Some textbooks use the opposite sign, so check which series leads at negative lags before comparing results.

For two unrelated random series, each rₓᵧ(k) falls within about ±2/√n. That bound assumes that at least one of the series is not autocorrelated. If both are, spurious cross correlations appear, and the peak spreads to the neighboring lags. The fix is **prewhitening**: fit a time series model to x (often an AR model), apply the same filter to y, and compute the CCF of the two filtered series.

## How to do it in StatLab

Type the two series into two columns, in time order and of the same length. Choose **Stat › Time Series › Cross correlation**, pick the series that may lead as the **First series** and the other as the **Second series**. Leave **Number of lags** blank for the default, √n + 10 each way, or give a number; either way at most half the values and 1,000. **Differences at lag** takes each value less the one that many steps before it in both series first: 1 removes a trend, 12 a monthly season, either of which makes every lag look linked. Empty cells at the ends of a column are left out; a gap inside a series is refused. StatLab gives the cross correlation at each lag from −k to k, the limits ±2/√n, a correlogram with the limits dashed, the pairing it uses in words, and both explanations; it does not prewhiten, so for two autocorrelated series filter them first, as the example does by hand. On the readings below, with 6 lags, it gives the article's thirteen values and the bound ±0.316.

## Example

A paint line logs booth relative humidity (%) and the coating weight (g/m²) on test panels every 10 minutes. The panels are weighed after flash-off and cure, roughly 20 minutes after they pass through the booth. Forty readings of each:

| Readings | Humidity (%) | Coating weight (g/m²) |
| --- | --- | --- |
| 1–10 | 56, 57, 54, 54, 53, 56, 56, 54, 52, 53 | 41.3, 41.5, 41.1, 40.6, 42.5, 42.1, 42.8, 42.1, 40.7, 42.5 |
| 11–20 | 54, 54, 58, 59, 49, 47, 51, 52, 55, 55 | 43.8, 42.5, 41.9, 42.8, 41.1, 41.1, 43.9, 43.9, 43.3, 42.8 |
| 21–30 | 62, 54, 54, 61, 59, 59, 55, 50, 54, 55 | 42.5, 42.1, 38.6, 41.6, 42.9, 40.3, 40.2, 40.6, 42.3, 44.0 |
| 31–40 | 51, 51, 53, 52, 53, 55, 55, 53, 56, 58 | 42.9, 42.2, 43.3, 43.2, 43.3, 41.7, 42.6, 42.0, 41.1, 42.9 |

The ordinary correlation at lag 0 is 0.015: no visible relationship. The CCF tells a different story:

```chart
{"type": "bar", "title": "Cross correlation of humidity with coating weight", "categories": ["-6", "-5", "-4", "-3", "-2", "-1", "0", "1", "2", "3", "4", "5", "6"], "values": [0.107, 0.111, 0.078, -0.394, -0.875, -0.287, 0.015, -0.134, 0.01, 0.01, 0.024, 0.106, 0.245], "lines": [{"value": 0.316, "label": "+0.316"}, {"value": -0.316, "label": "−0.316"}], "yLabel": "Cross correlation"}
```

The bound is ±2/√40 = ±0.316. The peak is at lag −2, r = −0.875: humidity leads coating weight by two readings (20 minutes), matching the cure time, and higher humidity goes with lower coating weight. Lag −3 (−0.394) is also beyond the bound and lag −1 (−0.287) is close to it.

Those side lags come partly from the autocorrelation of the humidity series, whose lag-1 autocorrelation is 0.39. Prewhitening checks this: an AR(1) model for humidity, xₜ = 32.51 + 0.403·xₜ₋₁, filters both series, and the CCF of the filtered series is −0.841 at lag −2 but only 0.027 at lag −1 and −0.148 at lag −3 (bound ±0.320 with 39 points). The relationship is a single delay of two readings.

Regressing coating weight on humidity two readings earlier gives a slope of −0.345 g/m² per percentage point (r = −0.901). The team adds the humidity reading to the booth display with a note that the coating weight responds 20 minutes later, and plans a test of a humidity setpoint to confirm the effect.

## How to read the results

### In plain words

Side by side, humidity and coating weight seem unrelated. But shifted by two readings, 20 minutes, the link is strong: higher humidity goes with a lighter coating 20 minutes later, the time the panels take to dry and cure. A check that strips out each series' own memory confirms a single delay of two readings. Each extra percentage point of humidity lowers the coating weight by about 0.345 grams per square meter, so the team now shows humidity on the booth display and will test a fixed humidity setting.

### The details

- **The lag of the peak** estimates the delay. Check that it makes physical sense, such as a transport or cure time.
- **The sign of the peak** says whether the series move together (positive) or opposite (negative).
- **Values at positive lags** would mean the output leads the input, which usually points to feedback, such as an operator adjusting the input after seeing the output.
- **A broad peak** spread over several lags often means one or both series are autocorrelated; prewhiten before concluding that the effect is spread out.

## Common mistakes

- **Using only the lag-0 correlation.** As the example shows, a strong delayed effect can have a lag-0 correlation near zero.
- **Correlating two trending series.** Two series that both rise over time show high cross correlation at every lag; detrend or difference them first.
- **Skipping prewhitening with autocorrelated series.** Spurious peaks appear, and the delay can look longer than it is.
- **Reading cause and effect from a correlation.** A CCF peak shows timing, not proof. Confirm with an experiment that changes the input.

## Frequently asked questions

### Which series should be x and which y?

Put the suspected input as x, the first series, and the output as y. Then a peak at a negative lag means the input leads, as expected.

### Why is the CCF not symmetric like the ACF?

The ACF of a series at lag k equals its value at lag −k. For two different series, x leading y is not the same as y leading x, so the two sides differ.

### How many lags should I look at?

Enough to cover the longest plausible delay, and usually no more than about n/4. With 40 readings here, lags −6 to +6 cover an hour each way.

### What do I do with the delay once I know it?

Use the lagged input in a regression or a transfer function model, align the data before a [scatterplot](learn:scatterplot), or move the control point upstream so corrections act earlier.
