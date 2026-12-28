---
title: Repairable systems analysis: Crow-AMSAA model and MCF
description: How to analyze repeated failures of repaired machines with the power-law (Crow-AMSAA) process, a trend test and the mean cumulative function.
slug: repairable-systems
category: reliability
tools: stat.reliability.repairable
related: reliability-distribution-analysis, warranty-analysis, cox-regression, trend-analysis
updated: 2026-12-27
---

**Repairable systems analysis** studies the sequence of failures of a machine that is fixed and put back into service, such as a compressor, a press or a fleet of vehicles. The question is not "how long until it fails?" but "is the failure rate rising, falling or steady, and how many repairs should we expect next?". The usual tools are the **mean cumulative function (MCF)**, a nonparametric plot of repairs per system against age, and the **power-law process**, also known as the Crow-AMSAA model.

## In plain words

A machine that is repaired and put back to work, such as a compressor or a delivery van, fails again and again over its life. The question is not when it will fail, but whether its failures are coming faster, slower or at a steady pace, like an old car that visits the garage more each year. This analysis tracks the running count of repairs against age, shows the trend and forecasts how many repairs to expect next.

## When to use it

- A machine or a fleet has a maintenance log with dates or operating hours of each repair.
- You want to know whether a system is wearing out (repairs coming faster) or improving (reliability growth after fixes).
- You need to forecast repairs, spare parts or downtime for the next period.
- You want to compare two fleets, sites or maintenance policies on repair rate.

## How it works

A repair usually restores a machine to about the condition it was in just before the failure, not to new. So the times between failures are not independent draws from one distribution, and fitting a Weibull to them is a common mistake. Instead, model the **rate of occurrence of failures**, the intensity u(t), as a function of system age t.

**Mean cumulative function.** For a fleet, the MCF at age t is the average number of repairs per system up to t. At each repair, the MCF rises by 1 divided by the number of systems still under observation at that age. A straight MCF means a steady rate; a curve that bends upward means repairs are coming faster. This needs no model.

**Power-law process (Crow-AMSAA).** The expected number of failures by age t, and the intensity, are:

```formula
E[N(t)] = λ · t^β        u(t) = λ · β · t^(β − 1)
```

β > 1 means deterioration, β < 1 means improvement (reliability growth) and β = 1 is a constant rate (a homogeneous Poisson process). For one system observed from 0 to T with failures at t₁ … tₙ (time-truncated data), the maximum likelihood estimates are:

```formula
β̂ = n / Σ ln(T / tᵢ)        λ̂ = n / T^β̂
```

The statistic 2n/β̂ follows a chi-square distribution with 2n degrees of freedom when β = 1, which gives a test for trend and confidence bounds on β. When the observation stops at the last failure instead of at a fixed time, use tₙ for T and 2(n − 1) degrees of freedom.

## Example

A plant logs the unscheduled repairs of one air compressor over its first 6,000 operating hours. Repairs occurred at:

1,850; 2,270; 2,890; 3,120; 3,130; 3,320; 3,570; 3,620; 3,640; 4,020; 4,410; 4,800; 4,880; 5,560; 5,980 hours.

There are n = 15 repairs and the record ends at T = 6,000 hours. The sum of ln(6000/tᵢ) is 7.517, so:

```formula
β̂ = 15 / 7.517 = 2.00        λ̂ = 15 / 6000^2.00 = 4.34 × 10⁻⁷
```

The fitted curve λt^β follows the observed count closely:

```chart
{"type": "lines", "title": "Cumulative repairs of the compressor", "x": ["1850", "2270", "2890", "3120", "3130", "3320", "3570", "3620", "3640", "4020", "4410", "4800", "4880", "5560", "5980"], "series": [{"name": "Observed", "y": [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]}, {"name": "Power-law fit", "y": [1.43, 2.16, 3.49, 4.07, 4.09, 4.61, 5.32, 5.47, 5.53, 6.75, 8.11, 9.61, 9.93, 12.89, 14.9]}], "xLabel": "Operating hours at repair", "yLabel": "Cumulative repairs"}
```

**Is there a trend?** The test statistic is 2n/β̂ = 30 / 2.00 = 15.03, with 30 degrees of freedom. The chance of a value this low under a constant rate is 0.0105, so the two-sided p-value is 0.021. A 95% confidence interval for β, from the chi-square quantiles, is 1.12 to 3.12. The compressor is deteriorating. (The Laplace test, another common trend test, gives p = 0.072 on the same data; it is less sensitive to this kind of trend.)

**What does that mean in practice?**

- The cumulative MTBF, 6,000 / 15 = 400 hours, describes the past average.
- The current intensity is u(6000) = 4.34 × 10⁻⁷ × 2.00 × 6000^1.00 = 0.0050 per hour, an instantaneous MTBF of about 200 hours. The machine now fails twice as often as its lifetime average.
- Expected repairs in the next 1,000 hours: λ(7000^β − 6000^β) = 5.4.

That supports an overhaul decision: compare the cost of about five repairs per 1,000 hours, and rising, with the cost of an overhaul or a replacement.

### What StatLab prints

**Stat › Reliability/Survival › Repairable systems** takes one row per repair, with the compressor's hours at that moment, and one more row with the 6,000 hours at which the record ends, marked *End* in a second column. It prints the shape, 2.00, with two intervals: one from the model's standard error, 1.20 to 3.31, and the exact one above, 1.12 to 3.12. The scale is θ = 1,544 hours, the age by which one repair is expected, and λ = 1/θ^β. The rate at 6,000 hours has an exact interval too: 0.0021 to 0.0101 repairs an hour, so one repair every 99 to 477 hours, which shows how little 15 repairs pin down the current pace.

Beside the MIL-HDBK-189 test (the chi-square of 15.03) and Laplace's, it gives the Anderson-Darling test, p = 0.059 here, which also notices repairs that bunch in the middle of the record. With several machines it draws their mean cumulative function with its limits, tests whether they share one shape, and prints the tests of trend in two forms: pooled, which lets each machine have a rate of its own, and on the total time on test, which takes one rate for all. With two groups it draws the difference of their mean cumulative functions and tests whether they need repairs alike. The limits of the mean cumulative function use Lawless and Nadeau's variance, which allows for machines that differ from one another.

## How to read the results

### In plain words

The compressor is wearing out: repairs are coming faster as it ages, a trend too clear to be chance. It has averaged one repair every 400 hours since new, but it now fails about every 200 hours, twice as often, and about 5 repairs are expected in the next 1,000 hours, with more after that. Plan with the current pace, not the lifetime average, which looks better than the machine now is. Compare the cost of about five repairs per 1,000 hours, and rising, with the cost of an overhaul or a new compressor.

### The details

- **Read β first.** It tells you the direction: wearing out (β > 1), improving (β < 1) or steady (β ≈ 1). Check its confidence interval before acting.
- **Use the current intensity, not the cumulative average.** For a deteriorating system, the average MTBF since new is optimistic.
- **Plot the data.** A cumulative plot that is straight on log-log scales supports the power-law model; a sudden change of slope suggests an event, such as a design change or a new operator.
- **For fleets, start with the MCF.** It shows the average behavior and the spread between systems before you fit any model.

## Common mistakes

- **Fitting a Weibull to times between failures.** That assumes each repair renews the machine and that gaps are independent, which hides the trend you are looking for.
- **Mixing calendar time and operating hours.** A machine idle for a month did not age; use operating hours or cycles when you have them.
- **Pooling systems of different ages without an MCF.** Older machines in the fleet may dominate the counts.
- **Counting planned maintenance as failures.** Keep scheduled replacements out, or analyze them separately.

## Frequently asked questions

### Why is it called Crow-AMSAA?

The power-law process was applied to reliability growth during development testing by Larry Crow at the US Army Materiel Systems Analysis Activity (AMSAA). Duane's earlier growth plots are closely related.

### What is the difference between a repairable and a non-repairable item?

A non-repairable item, such as a bearing, fails once and is replaced; you analyze its life distribution with [Weibull analysis](learn:reliability-distribution-analysis). A repairable system, such as the compressor that contains the bearing, keeps running after repairs; you analyze its failure rate over age.

### Can β be less than 1 for a machine?

Yes. During a development or debugging program, each fix removes a failure cause and the intensity falls. That is reliability growth, and the same model tracks it.

### How do I compare two fleets?

Plot their MCFs on the same axes and look at their difference with its confidence limits: where the limits stay off zero, the fleets differ. StatLab draws both when you give a column with the two groups, and tests the whole curves at once. You can also fit the power-law model to each and compare their β and λ.
