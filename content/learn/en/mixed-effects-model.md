---
title: Mixed effects model: random factors and variance components
description: How a mixed effects model handles random factors such as batches or operators, why it changes the F tests, and how to read variance components, with an example.
slug: mixed-effects-model
category: anova
tools: stat.anova.mixed
related: general-linear-model, one-way-anova, interaction-plot, gage-rr-crossed, gage-rr-nested
updated: 2026-12-26
---

A **mixed effects model** contains both fixed factors, whose specific levels you chose and care about (two cure temperatures, three machine settings), and random factors, whose levels are a sample from a larger population (five batches out of all the batches the supplier will ever make, six operators out of the workforce). It estimates the fixed effects, splits the variation into **variance components** for each random source, and, most important, tests the fixed effects against the right error term.

## In plain words

Some things in an experiment you choose on purpose, like two cure temperatures. Others are just a sample of many, like five batches out of all the batches a supplier will ever make. A mixed effects model treats the two kinds differently. It asks whether the chosen settings make a difference that will hold for future batches too, not just the ones you happened to test, and it shows how much of the variation comes from each random source, such as batches or operators.

## When to use it

- Some factors are samples: material lots, batches, parts, operators, days, test sites. You want conclusions that hold for future batches or operators, not just the ones in the study.
- You want to know how much of the total variation each source contributes: batch to batch, within batch, measurement.
- A fixed factor is crossed with a random one, such as temperature tested on several batches, and you need a valid test of the fixed factor.
- Data are unbalanced, with missing runs, which simple ANOVA formulas cannot handle.

[Gage R&R studies](learn:gage-rr-crossed) are a special case: parts and operators are random, and the variance components are the repeatability and reproducibility. Nested random factors, such as parts that only one operator measures, appear in [nested gage R&R](learn:gage-rr-nested). With only fixed factors, use the [general linear model](learn:general-linear-model).

## How it works

Take a fixed factor A (a levels) crossed with a random factor B (b levels), with n replicates per cell:

```formula
y = μ + αᵢ + Bⱼ + (αB)ᵢⱼ + ε,    Bⱼ ~ N(0, σ²_B),  (αB)ᵢⱼ ~ N(0, σ²_AB),  ε ~ N(0, σ²)
```

The αᵢ are fixed numbers to estimate; Bⱼ and (αB)ᵢⱼ are random, described only by their variances. The ANOVA sums of squares are the same as in a fixed-effects analysis, but the **expected mean squares** differ. In the unrestricted model used here:

| Source | Expected mean square |
| --- | --- |
| A (fixed) | σ² + nσ²_AB + (fixed effect of A) |
| B (random) | σ² + nσ²_AB + a·n·σ²_B |
| A × B (random) | σ² + nσ²_AB |
| Error | σ² |

Each F test divides by the mean square whose expectation matches everything except the term tested. So **the fixed factor A is tested against the A × B interaction**, not against the error: the question is whether A's effect is consistent across batches, and the batch-to-batch variation in that effect is the yardstick.

Variance components come from setting the mean squares equal to their expectations:

```formula
σ̂²_B = (MS_B − MS_AB) / (a·n)    σ̂²_AB = (MS_AB − MS_E) / n    σ̂² = MS_E
```

This is the ANOVA (method of moments) estimator. StatLab fits mixed models by **REML** (restricted maximum likelihood) instead, which also handles unbalanced data and never gives a negative variance: one that would come out negative is put at 0. For balanced data like the example, REML gives the same components whenever none of the ANOVA estimates is negative.

With REML there are no mean squares to divide, so each fixed term is tested with an F built from its coefficients and their estimated covariance. **Kenward and Roger's method**, the default here and in common quality software, widens that covariance to allow for the variances' being estimated and works out how many denominator degrees of freedom the test deserves; for balanced data with no variance at 0 it gives exactly the F tests above. **Satterthwaite's method**, the other choice, sets the degrees of freedom alone.

## How to do it in StatLab

1. Put the response in one column and each factor in a column of its own, one row per measurement. Rows may be missing or repeated unevenly.
2. Choose **Stat › ANOVA › Mixed effects model…**, the response, the **fixed factors** and the **random factors**, and any numeric **covariates**.
3. When each level of a factor belongs to one level of another, such as lots within suppliers, say so under **Nested factors**.
4. Choose the terms: the factors alone, their two-way interactions too (the default), every interaction, or the ones you tick. A term that holds a random factor is random. A random term whose every combination has a single row cannot be told from the error, so leave it out: with one run per treatment and block, take the factors alone.
5. StatLab gives each random term's variance with its share of the total, its standard error, interval and Z test; the F tests of the fixed terms; the coefficients; each random level's effect; the fitted means with Tukey's comparisons; and the plots of the residuals. Rows with every factor but no response are predicted, a new batch included.

## Example

An assembly plant wants to raise the cure temperature of a structural adhesive from 150 to 170 °C. Since every batch of adhesive is a little different, the engineer picks five batches at random from the supplier's recent deliveries and bonds two lap-shear coupons per batch at each temperature (20 coupons, run in random order). Shear strength (MPa):

| Batch | 150 °C | 170 °C |
| --- | --- | --- |
| 1 | 26.3, 26.7 | 28.7, 29.4 |
| 2 | 19.6, 20.2 | 22.4, 22.4 |
| 3 | 24.4, 24.6 | 26.6, 25.7 |
| 4 | 23.7, 23.2 | 24.5, 25.1 |
| 5 | 25.7, 25.9 | 24.8, 24.6 |

```chart
{"type": "lines", "title": "Mean shear strength by cure temperature for each batch", "x": ["150 °C", "170 °C"], "series": [{"name": "Batch 1", "y": [26.5, 29.05]}, {"name": "Batch 2", "y": [19.9, 22.4]}, {"name": "Batch 3", "y": [24.5, 26.15]}, {"name": "Batch 4", "y": [23.45, 24.8]}, {"name": "Batch 5", "y": [25.8, 24.7]}], "xLabel": "Cure temperature", "yLabel": "Mean shear strength (MPa)"}
```

Temperature is fixed; batch and the temperature × batch interaction are random:

| Source | DF | SS | MS | F | P | Tested against |
| --- | --- | --- | --- | --- | --- | --- |
| Temperature | 1 | 9.661 | 9.661 | 4.37 | 0.105 | Temp × Batch |
| Batch | 4 | 92.315 | 23.079 | 10.43 | 0.022 | Temp × Batch |
| Temp × Batch | 4 | 8.847 | 2.212 | 17.35 | < 0.001 | Error |
| Error | 10 | 1.275 | 0.1275 | | | |
| Total | 19 | 112.098 | | | | |

Variance components:

| Source | Variance | Share | Standard deviation (MPa) |
| --- | --- | --- | --- |
| Batch | 5.217 | 81.7% | 2.284 |
| Temp × Batch | 1.042 | 16.3% | 1.021 |
| Error (coupon to coupon) | 0.128 | 2.0% | 0.357 |

The mean gain from 150 to 170 °C is 1.39 MPa. With the interaction mean square as the error term (4 degrees of freedom, t = 2.776), its 95% confidence interval is −0.46 to 3.24 MPa.

## How to read the results

### In plain words

The hotter cure raised strength by 1.39 MPa on average, but the gain varied a lot from batch to batch: from 2.55 MPa better to 1.10 MPa worse. The effect of temperature depends on the batch, so with only five batches the data cannot settle the average gain for future batches: it could plausibly be anywhere from 0.46 MPa worse to 3.24 MPa better. Treating the five batches as if they were the only ones would have claimed a sure gain, which is misleading. Batch-to-batch differences are by far the largest source of variation, about 82% of it, so work with the supplier on batch consistency and find out why batch 5 behaves differently before changing the cure.

### The details

- **The data do not settle the temperature gain for future batches.** It ranges from +2.55 MPa (batch 1) to −1.10 MPa (batch 5). The interaction is large, and far beyond what the coupons' own scatter would give, so five batches cannot pin down the average gain: p = 0.105.
- **A fixed-effects analysis would mislead.** Testing temperature against the coupon-to-coupon error (MS = 0.1275, 10 degrees of freedom) gives F = 75.8 and p < 0.001, with an interval of 1.03 to 1.75 MPa. That answer is about these five batches only, and it ignores that the next batch may respond differently.
- **Batch is the dominant source of variation.** Batch-to-batch differences account for about 82% of the variance; a single coupon's strength has a standard deviation of about 2.5 MPa from all random sources together. Working with the supplier on batch consistency matters more than the cure temperature.
- **Measurement and coupon preparation are not the problem.** Their standard deviation is only 0.36 MPa.
- **What StatLab prints.** The same F of 4.37 on 1 and 4 degrees of freedom and p = 0.105, the same components and the same interval for the gain, by REML with Kenward and Roger's method. Its Z tests of the variances give p = 0.102 for batch and 0.091 for the interaction, although the F tests above leave no doubt about either: Z leans on many levels, and with five it hardly ever shows a variance that is there. Read the interval instead: batch to batch, from 1.12 to 24.3 MPa², which says how little five batches tell.
- **Next step:** find out why batch 5 behaves differently (age, storage, a different filler lot) and test more batches before changing the cure temperature.

## Common mistakes

- **Treating a random factor as fixed.** The tests then answer a question about the specific batches in the study, and the p-values for fixed factors come out far too small.
- **Too few levels of the random factor.** With five batches, σ²_B rests on 4 degrees of freedom and is very uncertain. Aim for more levels rather than more replicates per level.
- **Reading a variance of 0 as proof of none.** With REML a component can come out at 0, where the ANOVA method would give a negative number. It means the data show no scatter beyond the error's, not that there is none; StatLab gives it no test or interval, since neither holds at that boundary.
- **Calling a factor random just because it varies.** A factor is random when its levels are a sample from a population you want to generalize to; two specific ovens you will keep using are fixed.
- **Confusing replicates with repeats.** Two readings of the same coupon are not two coupons; they measure only the gage.

## Frequently asked questions

### What is the difference between fixed and random factors?

Fixed factor levels are chosen on purpose and are the only ones you care about. Random factor levels are a sample from a larger population, and you care about the population's variation, not the individual levels.

### What are variance components?

The parts of the total variance that come from each random source. Here 5.22 MPa² from batches, 1.04 from the batch-by-temperature interaction and 0.13 from coupon to coupon.

### Why is the fixed factor tested against the interaction?

Because its effect varies from batch to batch. To claim the effect holds for batches in general, you compare it with how much it varies between batches, which is what the interaction mean square measures.

### What is REML?

Restricted maximum likelihood, the standard method for estimating variance components in mixed models. It handles unbalanced data and, for balanced data with positive estimates, agrees with the ANOVA method. Plain maximum likelihood (ML), StatLab's other choice, does not count the coefficients it estimates, so its variances run low: 4.17 for batch here instead of 5.22.

### Where does StatLab differ from common quality software?

The defaults are the same: REML, with Kenward and Roger's tests, and the variances' covariance from the observed information, the curvature of the likelihood at its top. Research software often takes the expected information instead, which gives the same tests for balanced data and slightly different degrees of freedom for unbalanced ones. For a random term at 0 StatLab gives no Z test, says that the estimate sits at its boundary, and tests the fixed terms as if it were left out.
