---
title: 1-sample Z test: formula, example and when to use it
description: How the 1-sample Z test compares a mean with a target when the process standard deviation is known, with the formula, an interval and a machining example.
slug: one-sample-z-test
category: basic-statistics
tools: stat.basic.one-z
related: one-sample-t-test, sample-size-1-sample-z, hypothesis-testing-explained, p-value-explained, confidence-intervals-explained, i-mr-chart
updated: 2026-12-02
---

The **1-sample Z test** checks whether the mean of a process differs from a target value when the process standard deviation σ is already known. It compares the sample mean with the target in units of the standard error σ/√n and reads the p-value from the standard normal distribution. If σ is not known and must be estimated from the same sample, use the [1-sample t-test](learn:one-sample-t-test) instead.

## In plain words

This test checks whether a process average differs from a target when you already know how much the process varies, for example from a year of stable records. It compares how far the sample average is from the target with how much an average of that many parts would wobble by chance. If you do not know the process's spread and must judge it from the same sample, use the 1-sample t test instead.

## When to use it

- A process has a long, stable history (for example a year on an [I-MR chart](learn:i-mr-chart)), so its standard deviation is well established, and you want to know whether a change moved the mean.
- You are checking a new lot or setup against a nominal value with a known measurement and process spread.
- You are learning hypothesis tests: the Z test is the simplest case, and the t-test builds on it.

In practice σ is rarely known exactly. Use the Z test only when the known σ comes from much more data than the sample you are testing and the process has stayed stable since.

## How it works

Hypotheses, with μ the process mean and μ₀ the target:

- H₀: μ = μ₀ (the mean is on target).
- H₁: μ ≠ μ₀ (two-sided), or μ > μ₀, or μ < μ₀ (one-sided, chosen before you see the data).

The test statistic:

```formula
Z = (x̄ − μ₀) / (σ / √n)
```

Under H₀, Z follows the standard normal distribution. For a two-sided test, the p-value is 2 × (1 − Φ(|Z|)), where Φ is the standard normal CDF. For H₁: μ > μ₀ it is 1 − Φ(Z).

The 95% confidence interval for the mean is:

```formula
x̄ ± z(0.975) · σ / √n,   with z(0.975) = 1.960
```

Assumptions: the observations are independent, σ is known, and either the data are roughly normal or n is large enough for the sample mean to be close to normal.

## Example

A CNC lathe turns shafts with an outer diameter of 12.000 ± 0.030 mm. A year of individuals charts shows a stable process with σ = 0.008 mm. After a tool change, the operator measures 16 consecutive shafts:

| Diameter (mm) | | | |
| --- | --- | --- | --- |
| 12.009 | 12.009 | 12.000 | 12.004 |
| 12.005 | 12.005 | 12.022 | 12.002 |
| 12.002 | 12.001 | 12.013 | 12.001 |
| 12.004 | 12.012 | 12.011 | 11.997 |

```chart
{"type": "run", "title": "Shaft diameter after the tool change", "y": [12.009, 12.009, 12.000, 12.004, 12.005, 12.005, 12.022, 12.002, 12.002, 12.001, 12.013, 12.001, 12.004, 12.012, 12.011, 11.997], "center": 12.0, "xLabel": "Shaft", "yLabel": "Diameter (mm)"}
```

The engineer tests H₀: μ = 12.000 against the two-sided H₁: μ ≠ 12.000 at α = 0.05.

- Sample mean: x̄ = 12.00606 mm.
- Standard error: σ/√n = 0.008/√16 = 0.002 mm.
- Z = (12.00606 − 12.000)/0.002 = 3.03.
- p-value = 2 × (1 − Φ(3.03)) = 0.0024.
- 95% CI: 12.00606 ± 1.960 × 0.002 = 12.0021 to 12.0100 mm.

| N | Mean | σ (known) | SE Mean | Z | p-value | 95% CI |
| --- | --- | --- | --- | --- | --- | --- |
| 16 | 12.00606 | 0.008 | 0.002 | 3.03 | 0.0024 | (12.0021, 12.0100) |

## How to read the results

### In plain words

The 16 shafts average 12.006 mm against the 12.000 target. If the average were still 12.000, a sample this far off would turn up only about once in 400: that is the p-value, the chance of so large a gap from luck alone. So the tool change moved the diameter. The range that catches the true average 95 times out of every 100 runs from 12.002 to 12.010 mm, which leaves out 12.000. The shift eats into the margin to the upper limit, so adjust the lathe's offset by about 0.006 mm down to bring it back to center.

### The details

- **The p-value** of 0.0024 is far below 0.05. If the mean were still at 12.000 mm, a sample mean this far away would happen only about 1 time in 400. The engineer concludes the tool change moved the mean.
- **The interval** says the new mean is somewhere between about 12.002 and 12.010 mm. It does not contain 12.000, which agrees with the test.
- **Translate it into engineering terms.** With σ = 0.008 mm, the shift costs capability. Centered, Cpk would be 0.030/(3 × 0.008) = 1.25. With the mean at 12.006, Cpk = (12.030 − 12.006)/(3 × 0.008) = 1.00. An offset adjustment of about −0.006 mm on the lathe brings the process back to center.
- **Check the known σ.** The sample standard deviation here is 0.0063 mm, consistent with 0.008 mm. If the sample spread were much larger than the known σ, the Z test would overstate the evidence, and the t-test would be the safer choice.

## Common mistakes

- **Using the sample standard deviation as "known" σ.** That turns the test into a t-test with the wrong distribution, and the p-value comes out too small for small samples.
- **Using a σ from before a process change.** If the tool change also changed the spread, the old σ no longer applies.
- **Testing on non-independent data.** Consecutive parts from a drifting process are correlated. The test treats them as independent and overstates the evidence.
- **Confusing significant with important.** With large samples, the test flags shifts of a micron. Always compare the interval with the tolerance.

## Frequently asked questions

### What is the difference between a Z test and a t-test?

The Z test uses a known σ and the normal distribution. The t-test estimates σ from the sample and uses the t distribution, which has heavier tails to account for that extra uncertainty. As n grows, the two give nearly the same answer.

### When is σ really "known"?

When it comes from a large amount of earlier data, collected while the process was stable, under the same conditions as the sample you are testing. A control chart with many subgroups in control is a typical source.

### Should I use a one-sided or two-sided test?

Two-sided, unless only one direction matters and you decided that before collecting data, such as testing whether a fill weight has dropped below the label. Choosing one-sided after seeing the data halves the p-value without justification.

### How many parts do I need?

It depends on the smallest shift you need to detect and the risk you accept. See [sample size for the 1-sample Z](learn:sample-size-1-sample-z).
