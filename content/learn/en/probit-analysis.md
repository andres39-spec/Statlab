---
title: Probit analysis for stress-response (go/no-go) data
description: How probit analysis fits the probability of failure against stress level from pass/fail tests, with a drop-test example and the stress for 5% and 10% failures.
slug: probit-analysis
category: reliability
tools: stat.reliability.probit
related: binary-logistic-regression, accelerated-life-testing, reliability-distribution-analysis, normal-distribution-explained
updated: 2026-12-27
---

**Probit analysis** models the probability that a unit fails as a function of the stress applied to it, when each test gives only a pass or a fail. You cannot see the exact stress at which each unit would have failed, only whether it survived the level you applied. Probit analysis assumes those unseen strengths follow a normal (or another) distribution and estimates it, so you can read off the stress at which 1%, 10% or 50% of units fail.

## In plain words

Some tests only tell you pass or fail: a dropped housing cracks or it does not. You never see the exact height that would have broken each unit, only whether it survived the one you chose. Probit analysis pieces together, from many such pass-or-fail results at several levels, how strength varies from unit to unit, so you can say at what level 1, 10 or 50 units in 100 would fail.

## When to use it

- Drop, impact, burst or shock tests where each unit is tested once at a set level and you record pass or fail.
- Fuses, airbag initiators, detonators or relays tested for "operates / does not operate" at several input levels.
- Dielectric or insulation tests at fixed voltages, recording breakdown or no breakdown.
- Any go/no-go test where you want a stress limit with a stated failure probability, not just a pass rate.

## How it works

Think of each unit as having a strength S. A unit tested at stress x fails if S ≤ x. If strength is normal with mean μ and standard deviation σ, the probability of failure at stress x is:

```formula
P(x) = Φ( (x − μ) / σ )
```

where Φ is the standard normal cumulative distribution. Equivalently, Φ⁻¹(P) = β₀ + β₁x is a straight line, with β₁ = 1/σ and β₀ = −μ/σ. Φ⁻¹ is the "probit" that gives the method its name.

At each stress level i you test nᵢ units and see rᵢ failures. The parameters are found by maximum likelihood, from the binomial probability of each observed count:

```formula
ln L = Σ [ rᵢ · ln P(xᵢ) + (nᵢ − rᵢ) · ln(1 − P(xᵢ)) ]
```

Once μ and σ are known, the stress at which a fraction p of units fail is:

```formula
x_p = μ + z_p · σ
```

with z_p the standard normal quantile (z = −1.645 for 5%, −1.282 for 10%). Other distributions give related models: the logistic gives logit analysis ([binary logistic regression](learn:binary-logistic-regression)), and using ln(x) as the stress gives a lognormal strength. A goodness-of-fit test compares observed and expected failures at each level.

The interval of x_p is a **fiducial** one, by Fieller's method: every x for which the fitted line is not significantly different from z_p at that level. It is not centered on the estimate, and it widens faster on the side where the data thin out. When the slope is too uncertain (g = z²·Var(b₁)/b₁² at 1 or more) no finite interval exists, and StatLab says so.

## How to do it in StatLab

1. Put one stress on each row, with how many units were tried there and how many gave way; or one unit on each row, with its stress and its outcome.
2. Choose **Stat › Reliability/Survival › Probit analysis…**. Pick the **Stress**, the **Units that gave way** and the **Units tried** (none when each row is one unit).
3. Pick the **Distribution**: normal for the classic probit, logistic for logit, or lognormal, loglogistic or Weibull for strengths that cannot be negative.
4. To compare kinds of unit, such as two suppliers, give **Groups**. If some units give way with no stress at all, give the share you know or have it estimated.

StatLab gives the coefficients, the mean or location and the spread, the stress of each percent with its fiducial interval, the chance of holding at the stresses you ask for, each group's strength against the others', tests of equal slopes and of equal groups, the Pearson and deviance tests of fit, and two plots: the share that gave way at each stress, and the same on probability paper.

## Example

A maker of handheld scanners tests the housing by dropping units onto concrete. Fifteen new units are dropped once from each of six heights, and the inspector records whether the housing cracks:

| Height (m) | 0.6 | 0.8 | 1.0 | 1.2 | 1.4 | 1.6 |
| --- | --- | --- | --- | --- | --- | --- |
| Units dropped | 15 | 15 | 15 | 15 | 15 | 15 |
| Cracked | 0 | 2 | 3 | 9 | 11 | 14 |

The normal probit fit by maximum likelihood:

| Estimate | Value | SE |
| --- | --- | --- |
| Mean strength μ (50% height) | 1.184 m | 0.047 |
| Standard deviation σ | 0.283 m | 0.049 |

In regression form, probit(P) = −4.185 + 3.535 × height. The fitted line against the observed fractions:

```chart
{"type": "lines", "title": "Fraction of housings cracked by drop height", "x": ["0.6", "0.8", "1.0", "1.2", "1.4", "1.6"], "series": [{"name": "Observed", "y": [0, 0.133, 0.2, 0.6, 0.733, 0.933]}, {"name": "Probit fit", "y": [0.02, 0.087, 0.258, 0.523, 0.778, 0.929]}], "xLabel": "Drop height (m)", "yLabel": "Fraction cracked"}
```

Expected cracks at each height (15 × fitted P) are 0.29, 1.31, 3.87, 7.84, 11.67 and 13.94. The Pearson goodness-of-fit statistic is 1.49 with 6 − 2 = 4 degrees of freedom, p = 0.83, so nothing here speaks against the normal model. (Five of the six heights expect fewer than 5 cracks or fewer than 5 intact housings, so the test is approximate.)

The heights at which chosen fractions crack, with 95% fiducial intervals:

| Fraction cracked | Height | 95% fiducial interval |
| --- | --- | --- |
| 50% | 1.184 m | 1.088 to 1.285 m |
| 10% | 0.821 m | 0.613 to 0.940 m |
| 5% | 0.718 m | 0.463 to 0.857 m |
| 1% | 0.526 m | 0.178 to 0.706 m |

For 10%: 1.184 − 1.282 × 0.283 = 0.821 m. If the requirement is that no more than 5% of housings crack in a 0.75 m drop from a counter, the estimate (0.718 m) falls short, and the lower end of the interval (0.46 m) shows how far from the requirement the design could be. At 0.8 m the model expects 91.3% of housings to hold (79.2% to 97.1%).

## How to read the results

### In plain words

Half of the housings would crack in a drop of about 1.18 m, and one in ten at about 0.82 m. The model fits the cracks seen at every height well. The requirement, no more than 5 cracks in 100 from 0.75 m, is not met: 5 in 100 would crack from about 0.72 m, and allowing for the uncertainty it could be as low as 0.46 m. The heights for small shares rest on the far end of the model, so they carry the most uncertainty. Strengthen the housing, then test again with more drops at the lower heights, where the answer matters.

### The details

- **Check the goodness-of-fit test first.** A small p-value means the normal curve does not describe the data; try ln(stress) or a logistic model.
- **Report percentiles with intervals.** The 1% height rests on the tail of the model, far below most of the data, and its interval is wide.
- **Interpret σ as the spread of strength.** A small σ means units are consistent and fail over a narrow band of stress; a large σ points to variation in material or assembly.
- **Look at the levels you tested.** Most information comes from levels where some units pass and some fail. All-pass or all-fail levels add little.

## Common mistakes

- **Retesting the same unit at increasing levels.** Damage accumulates, so the strength is no longer that of a new unit. Each unit should see one test, unless the method is designed for step tests.
- **Using too few units per level.** With 3 units per level, the observed fractions jump in steps of 33% and the fit is very uncertain.
- **Extrapolating to 0.1% or 1 ppm.** The normal tail is an assumption; data at 15 units per level cannot confirm it there.
- **Putting all levels at one end.** If nearly everything cracks at every height tested, μ and σ cannot be separated.

## Frequently asked questions

### What is the difference between probit and logit analysis?

They use different curves for P(x): the normal for probit, the logistic for logit. The two are very close between 10% and 90% and differ mainly in the tails, where the logistic is heavier.

### Should I use the stress or the log of the stress?

Use the one that fits better and makes physical sense. Strength that cannot be negative and is skewed, such as burst pressure, often fits better with ln(stress).

### What are fiducial limits?

The bounds StatLab puts on a stress percentile, by Fieller's method, as probit software usually does. The simple normal approximation, estimate ± z × standard error, would give 0.672 to 0.970 m for the 10% height; the fiducial interval, 0.613 to 0.940 m, reaches further down, where the data say less, and is the more honest of the two in the tails.

### Where does StatLab differ from common quality software?

StatLab's standard errors come from the expected information and are not widened when the fit is poor (common quality software may multiply them by a heterogeneity factor); it says that the fit is poor instead. The fiducial intervals and the tests are the usual ones. The normit and logit models agree with [binary logistic regression](learn:binary-logistic-regression) on the same data.

### How do I choose the stress levels?

Spread them across the range where failure goes from rare to common, ideally from about 10% to 90%. A short pilot run, or the up-and-down (staircase) method, helps find that range first.
