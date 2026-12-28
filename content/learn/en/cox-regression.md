---
title: Cox regression (proportional hazards) explained, with an example
description: How Cox proportional hazards regression compares failure risk across conditions without assuming a life distribution, with a pump seal example.
slug: cox-regression
category: reliability
tools: stat.reliability.cox
related: regression-with-life-data, reliability-distribution-analysis, binary-logistic-regression, repairable-systems
updated: 2026-12-27
---

**Cox regression**, or the proportional hazards model, relates the risk of failure to predictors such as operating condition, supplier or a measured variable, using times to failure that may be censored. It does not assume a Weibull or any other life distribution. Instead it estimates **hazard ratios**: how many times higher the failure rate is under one condition than another, at any point in time.

## In plain words

Some machines fail sooner than others, and you want to know what raises the risk. Cox regression compares how often units fail at any moment under different conditions, such as clean or dirty service, or high or low vibration. It answers in plain multiples: units under one condition fail so many times as often as under another. It also uses units that had not failed yet when the study ended, without needing to know when they will.

## When to use it

- You have field or test data with failure times, some censored, and several factors that may affect life.
- You care about which factors raise the risk and by how much, more than about predicting a B10 life.
- No life distribution fits well, or different units were observed over very different periods.
- You need to adjust one comparison for another factor, for example service type adjusted for installation quality.

## How it works

The model says the hazard of unit i at time t is a common baseline hazard h₀(t), multiplied by a factor that depends on its predictors:

```formula
h(t | x) = h₀(t) · exp(β₁x₁ + β₂x₂ + …)
```

The baseline h₀(t) can have any shape, since the coefficients do not depend on it. The coefficients are found by maximizing the **partial likelihood**: at each failure time, it asks how likely it was that the unit that failed, rather than any other unit still at risk, was the one to fail. Censored units count in the risk sets up to the time they leave the study. When several units fail at the same time, nobody knows in which order they did, and the risk set is shared among them; this example uses Efron's method for those ties, the default in StatLab. Once the coefficients are known, the baseline follows from the failures, and with it the share of units still running at any setting.

Each coefficient turns into a hazard ratio:

```formula
HR = exp(β)
```

An HR of 2 for a yes/no factor means units with the factor fail at twice the rate of units without it, at every age. For a numeric predictor, the HR applies per unit of that predictor. Tests use the z statistic β / SE(β) for each term and a likelihood ratio test for the whole model.

The key assumption is in the name: the hazards are **proportional**, so the ratio between two groups stays the same over time.

## Example

A refinery tracks 20 identical process pumps for two years (730 days) after a seal upgrade. Ten pumps run in clean service and ten in abrasive slurry. At installation, the maintenance crew records each pump's vibration (mm/s). The outcome is days to the first seal failure; pumps without a failure are censored (+) at the end of the study or when they were taken out of service.

| Clean: days | Vibration | Slurry: days | Vibration |
| --- | --- | --- | --- |
| 110 | 4.1 | 368 | 2.5 |
| 222 | 4.2 | 170 | 4.0 |
| 119 | 3.8 | 7 | 4.0 |
| 730+ | 1.6 | 140 | 1.7 |
| 41 | 1.7 | 5 | 4.4 |
| 632+ | 2.5 | 159 | 2.5 |
| 170 | 4.1 | 438 | 2.0 |
| 134 | 4.4 | 17 | 3.1 |
| 730+ | 3.1 | 24 | 3.4 |
| 521+ | 3.9 | 730+ | 1.6 |

There are 15 seal failures. The Kaplan-Meier survival estimates already show the difference between services:

```chart
{"type": "lines", "title": "Fraction of pumps without a seal failure", "x": ["0", "100", "200", "300", "400", "500", "600", "700"], "series": [{"name": "Clean service", "y": [1, 0.9, 0.5, 0.4, 0.4, 0.4, 0.4, 0.4]}, {"name": "Slurry service", "y": [1, 0.6, 0.3, 0.3, 0.2, 0.1, 0.1, 0.1]}], "xLabel": "Days in service", "yLabel": "Survival"}
```

The Cox model with both predictors:

| Term | Coefficient | SE | z | p | Hazard ratio | 95% CI |
| --- | --- | --- | --- | --- | --- | --- |
| Slurry service | 1.490 | 0.605 | 2.47 | 0.014 | 4.44 | 1.36 to 14.5 |
| Vibration (mm/s) | 0.880 | 0.338 | 2.60 | 0.009 | 2.41 | 1.24 to 4.67 |

The likelihood ratio test for the model is χ² = 9.39 with 2 degrees of freedom, p = 0.009, and the test of proportional hazards finds nothing against the model (p = 0.99).

- A pump in slurry service has about 4.4 times the seal failure rate of a pump in clean service with the same installed vibration.
- Each extra 1 mm/s of vibration at installation multiplies the failure rate by about 2.41. A pump installed at 4 mm/s carries 2.41² ≈ 5.8 times the risk of one installed at 2 mm/s.

Adjustment matters here. Fitted alone, service type gives an HR of only 2.04 with p = 0.18. The slurry pumps happened to be installed with lower vibration (mean 2.92 mm/s against 3.34 mm/s), which hid part of the slurry effect until vibration entered the model.

Two pumps failed at 170 days, one in each service, so the method for ties matters a little. With Breslow's method, which some programs use, the same data give 4.28 (1.31 to 13.9) for slurry and 2.35 (1.22 to 4.54) for vibration, with χ² = 9.03; choose it in the dialog when you compare with such a result.

### What StatLab prints

**Stat › Reliability/Survival › Cox regression** gives the table above with the hazard ratios under the name **relative risk**, the likelihood ratio, Wald and score tests of the model and of each term, the concordance (the share of pairs of pumps the model puts in the right order), and the survival at a reference setting: each numeric predictor at its mean and each group at its first level. It checks proportional hazards by Grambsch and Therneau's test, with each failure time's own information, where common quality software uses their average, so the p-value of that check may differ a little. The residual plots show whether the model fits (Cox-Snell), whether a predictor needs a bend (martingale), which pumps stand apart (deviance), and whether an effect changes with time (Schoenfeld).

## How to read the results

### In plain words

Pumps in slurry fail about 4.4 times as often as pumps in clean service with the same vibration at installation, and each extra 1 mm/s of vibration at installation multiplies the failure rate by about 2.4. With only 15 failures the slurry multiple is rough: it could be anywhere from about 1.4 to 14.5, so its direction is clear but its size is not. Looking at the service alone hid part of the slurry effect, because the slurry pumps happened to be installed with less vibration. Installing pumps with low vibration pays off in any service.

### The details

- **Read hazard ratios, not coefficients.** An HR above 1 raises risk; below 1 lowers it. An interval that excludes 1 means the effect is statistically clear.
- **Look at the interval width.** With 15 failures, the slurry HR could be anywhere from 1.4 to 14.5. The direction is clear; the size is not.
- **Check proportional hazards.** Plot ln(−ln S(t)) against ln(t) for each group: roughly parallel curves support the model. The formal check uses scaled Schoenfeld residuals: a p-value below 0.05 says an effect changes with time, and their plot shows when it is stronger.
- **Remember what the model does not give.** The survival it estimates stops at the last failure seen, since nothing gives the baseline a shape beyond it; for life percentiles and mission times past the data, use [Weibull regression](learn:regression-with-life-data).

## Common mistakes

- **Comparing groups without adjusting.** As the example shows, an uneven second factor can hide or exaggerate an effect.
- **Ignoring crossing survival curves.** If one group fails early and the other late, hazards are not proportional and a single HR misleads.
- **Treating censored units as failures or dropping them.** Pumps removed for other reasons count in the risk sets until they leave.
- **Fitting many predictors to few failures.** A common guide is at least ten failures per predictor; this example, with 15 failures and two predictors, is already below it, which is why its intervals are so wide.
- **Trusting a predictor that puts the failures in perfect order.** If every failed unit had the highest load of those still running, no finite ratio fits, and StatLab says so rather than print a huge one.

## Frequently asked questions

### What is the difference between a hazard ratio and a relative risk?

A hazard ratio compares instantaneous failure rates among units still running. A relative risk compares the probability of failing by a fixed time. They are close when failures are rare and drift apart as failures accumulate.

### Why is Cox regression called semi-parametric?

The effect of the predictors is parametric (the exp(βx) factor), but the baseline hazard is left completely free. That is why it is robust to the shape of the life distribution.

### Can Cox regression handle predictors that change over time?

Yes, with time-varying covariates, such as a pump's load each month. Split each unit's life into stretches in which nothing changed, one row a stretch: its start, its end, the predictors' values then, and whether it ended in a failure. In StatLab the start goes in **Start time**, the end in **Time**, and the unit in **Clusters**.

### When should I prefer a Weibull model instead?

When the data follow a Weibull well and you need predictions such as B10 life or the reliability at a mission time, or when you must extrapolate beyond the observed times.
