---
title: Stability study: how to estimate shelf life with regression
description: How a stability study sets shelf life from the regression of assay on time, where the 95% confidence bound crosses the specification, with batch pooling tests.
slug: stability-study
category: reliability
tools: stat.reliability.stability, stat.reliability.stability-worksheet
related: regression-analysis, fitted-line-plot, confidence-intervals-explained, general-linear-model
updated: 2026-12-27
---

A **stability study** measures a product attribute, such as the assay of a drug, the viscosity of an adhesive or the strength of a sealant, at several times during storage, and estimates the **shelf life**: the time up to which you can be confident the average product still meets its specification. The standard method fits a regression line of the attribute against time and finds where the one-sided 95% confidence bound for the mean crosses the specification limit. The approach follows the ICH Q1E guideline, "Evaluation of Stability Data", used for pharmaceuticals and widely copied elsewhere.

## In plain words

Products change on the shelf: a medicine slowly loses strength, a glue slowly thickens. A stability study tests a product at several ages and works out its shelf life, the time up to which you can be sure the average product still meets its specification. It fits a line to how the product ages and, to be safe, uses the pessimistic edge of the range where that line could be, not the line itself, much as a careful driver plans the trip with the fuel gauge's lowest reading.

## When to use it

- You must set or confirm an expiry date for a drug, a food, a reagent, an adhesive or a coating.
- You have measurements of several batches at planned time points (for example 0, 3, 6, 9, 12 and 18 months).
- The attribute changes roughly linearly over time, or becomes linear after a transformation.
- You need to decide whether batches can be combined into one shelf-life estimate.

## How it works

**1. Fit the regression.** For each batch, fit attribute = intercept + slope × time.

**2. Test whether batches can be pooled.** An analysis of covariance compares three models: separate slopes and intercepts, a common slope with separate intercepts, and a single line. Q1E tests these at a significance level of 0.25 instead of 0.05, so that real batch differences are not hidden by a test with little power:

- If the slopes may differ (p < 0.25), each batch gets its own line.
- If the slopes are equal but the intercepts differ, use a common slope with separate intercepts.
- If both are equal, pool all data into one line.

**3. Find where the confidence bound crosses the limit.** For a lower specification limit, compute the one-sided 95% lower confidence bound for the mean at each time t. For a single line with n points:

```formula
LCB(t) = ŷ(t) − t₀.₉₅,df · s · √( 1/n + (t − t̄)² / Sxx )
```

where s is the residual standard deviation, Sxx = Σ(tᵢ − t̄)² and df the residual degrees of freedom. The shelf life is the earliest time at which the bound reaches the limit. When batches keep separate lines, compute it for each and take the shortest. For an attribute that rises, such as a degradation product, use the upper bound against an upper limit.

**4. Decide what the batches stand for.** The steps above answer for the batches you measured: **fixed** batches. With six or more, you can take them as a **random** sample of all the batches to come. The model then has one average line, a variance between the batches' levels and another between their slopes, estimated by restricted maximum likelihood, and the shelf life is the time up to which a given percent of the units of any batch, such as 95%, stays within the limits. That answer leans on how well a handful of batches shows how batches vary: in our simulations of studies of 3 to 10 batches, 91% to 93% of the shelf lives worked out at 95% confidence held.

## How to do it in StatLab

1. Put one row per value measured, with three columns: the response, the time in storage and the batch. To plan a new study, **Stat › Reliability/Survival › Create stability study worksheet…** writes those rows for the batches and times you give, with the batches shuffled within each time so that none is always tested first, and an empty column for the response.
2. Choose **Stat › Reliability/Survival › Stability study…** and those three columns. Say whether the batches are the ones the shelf life is for or a sample of all the batches to come.
3. Type the lower limit, the upper limit or both. With both, say whether the response can only fall or only rise; otherwise each side takes half of the error.
4. Leave the percent of the units empty for each batch's mean, as Q1E does, or type one, such as 95, for the time up to which that share of the units stays within the limits. The significance level for pooling starts at 0.25.

StatLab prints the pooling tests with the model they lead to, each batch's line, the time at which its mean reaches the limit and its shelf life, the shortest of them as the study's, each value's fit and residual, and a graph of the batches with the line and bound of the batch that sets the shelf life. For the tablets below, with a lower limit of 95, it gives 25.13, 23.01 and 26.33 months, so 23.01 for the study.

## Example

A plant makes a tablet with an assay specification of at least 95.0% of label claim. Three production batches are stored at long-term conditions and tested at 0, 3, 6, 9, 12 and 18 months:

| Month | 0 | 3 | 6 | 9 | 12 | 18 |
| --- | --- | --- | --- | --- | --- | --- |
| Batch 1 | 100.7 | 99.8 | 99.2 | 97.9 | 98.7 | 97.2 |
| Batch 2 | 100.0 | 99.7 | 98.9 | 98.0 | 97.9 | 96.2 |
| Batch 3 | 100.8 | 100.0 | 99.8 | 99.0 | 98.6 | 96.9 |

```chart
{"type": "lines", "title": "Assay of three tablet batches during storage", "x": ["0", "3", "6", "9", "12", "18"], "series": [{"name": "Batch 1", "y": [100.7, 99.8, 99.2, 97.9, 98.7, 97.2]}, {"name": "Batch 2", "y": [100.0, 99.7, 98.9, 98.0, 97.9, 96.2]}, {"name": "Batch 3", "y": [100.8, 100.0, 99.8, 99.0, 98.6, 96.9]}, {"name": "Lower limit", "y": [95, 95, 95, 95, 95, 95]}], "xLabel": "Months in storage", "yLabel": "Assay (% of label claim)"}
```

**Pooling tests** (residual from the separate-lines model: 12 degrees of freedom):

| Test | F | p | Decision at 0.25 |
| --- | --- | --- | --- |
| Equal slopes | 0.45 | 0.650 | Slopes can be pooled |
| Equal intercepts | 6.62 | 0.012 | Intercepts differ |

The batches lose assay at the same rate, but batch 2 started lower. The model is a common slope with separate intercepts:

| | Batch 1 | Batch 2 | Batch 3 |
| --- | --- | --- | --- |
| Intercept (%) | 100.52 | 100.06 | 100.79 |
| Common slope | −0.2010% per month (SE 0.0135) | | |

The residual standard deviation is s = 0.339 with 14 degrees of freedom, and t₀.₉₅,₁₄ = 1.761.

**Shelf life.** The lower 95% bound for each batch's mean reaches 95.0% at:

| Batch | Mean reaches 95.0% | Lower bound reaches 95.0% |
| --- | --- | --- |
| 1 | 27.5 months | 25.1 months |
| 2 | 25.2 months | 23.0 months |
| 3 | 28.8 months | 26.3 months |

Batch 2 limits the shelf life to 23.0 months. For example, at 24 months batch 2's predicted mean is 95.23% but its lower bound is 94.78%, below the limit. Had the team ignored the intercept test and pooled all 18 points into one line, it would have claimed 24.4 months, overstating the shelf life of the weakest batch.

The data end at 18 months, so 23 months is an extrapolation. Q1E limits how far beyond the available long-term data a shelf life may be proposed, and the claim is confirmed as later time points come in.

## How to read the results

### In plain words

All three batches lose strength at the same pace, about 0.2 percentage points a month, but batch 2 started lower, so it sets the shelf life: 23 months. Its average is still expected to be above 95% at 24 months, but the cautious edge of its range is already below, so 24 months cannot be claimed. Lumping the batches into one line would have claimed 24.4 months and overstated the weakest batch. The tests stop at 18 months, so 23 months is a forecast beyond the data: confirm it as the later tests come in.

### The details

- **Check the pooling decisions first.** They decide which line, or which batch, sets the shelf life.
- **Read the bound, not the mean line.** The mean line crosses the limit later; the shelf life is where the confidence bound crosses.
- **Look at the residuals.** Curvature, an outlying time point or an analytical shift at one test date can bias the slope.
- **Note the extrapolation.** A shelf life beyond the last time point depends on the line staying straight.

## Common mistakes

- **Using 0.05 for the pooling tests.** With few batches, real differences often have p-values between 0.05 and 0.25; pooling them overstates the shelf life.
- **Using a prediction interval when the guideline asks for a confidence bound on the mean**, or the reverse. Know which your protocol specifies.
- **Fitting a line through curved data.** If the attribute drops fast at first and then levels off, transform it or use a suitable model.
- **Mixing storage conditions.** Accelerated and long-term data need separate analyses.

## Frequently asked questions

### Why does the guideline use a significance level of 0.25?

Stability studies usually have three batches and few time points, so the pooling tests have little power. A high significance level makes it harder to pool batches that really differ, which protects against an optimistic shelf life.

### Why one-sided?

The specification is one-sided: only a low assay is a problem. A one-sided 95% bound puts all 5% of the risk on that side.

### What if the attribute can move in either direction?

For an attribute with both lower and upper limits that could go either way, such as pH, use a two-sided 95% interval, each bound with half of the error, and take the earlier crossing. If you know it can only fall, or only rise, a one-sided 95% bound on that side is enough. StatLab asks which, and takes the two-sided interval unless you say otherwise.

### Where does StatLab differ from common quality software?

In three places. For the shelf life that keeps a percent of the units within the limits, StatLab takes the exact bound from the noncentral t distribution, where common quality software takes normal quantiles, which gives a somewhat longer shelf life from few values. It does the same for random batches, with degrees of freedom worked out from the variances (Satterthwaite's). And it gives a shelf life even when the slope is not significant, where common quality software gives none: if the bound never meets the limit, the table says so. For fixed batches and their means, as in the example, the two agree.

### Can I use this method outside pharmaceuticals?

Yes. Adhesives, coatings, reagents, food and batteries all use the same idea: model the change with time and find where a confidence bound crosses the limit. Your industry may set its own confidence level and time points.
