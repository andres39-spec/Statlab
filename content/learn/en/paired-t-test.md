---
title: Paired t-test: when to use it, formula and worked example
description: How the paired t-test compares two measurements on the same units, why it beats a 2-sample test for method comparisons, with a lab analyzer example.
slug: paired-t-test
category: basic-statistics
tools: stat.basic.paired-t
related: two-sample-t-test, wilcoxon-signed-rank-test, equivalence-test-paired, sample-size-paired-t, gage-linearity-and-bias, one-sample-t-test
updated: 2026-12-02
---

The **paired t-test** compares two measurements taken on the same units: the same parts before and after a treatment, or the same samples measured by two methods. It works on the differences within each pair, so the large variation between units cancels out. It is a [1-sample t-test](learn:one-sample-t-test) on the differences, with a target difference of zero.

## In plain words

When the same items are measured twice, such as the same samples on two machines or the same parts before and after a change, this test looks at the difference within each pair. Comparing each item with itself removes the large differences between items, so a small, steady shift stands out, like weighing the same people on two bathroom scales instead of weighing different people on each.

## When to use it

- **Method comparison**: two gauges, two analyzers or two labs measure the same set of parts or samples.
- **Before and after**: the same parts are measured before and after heat treatment, aging or a process change.
- **Matched units**: two treatments applied to the two halves of the same panel, or to the left and right cavity of the same shot.
- Whenever each value in one column belongs to a specific value in the other. If the groups are made of different units, use the [2-sample t-test](learn:two-sample-t-test).

## How it works

For each pair i, compute the difference dᵢ = xᵢ(second) − xᵢ(first). Then:

- H₀: μ_d = 0 (no systematic difference between the two measurements).
- H₁: μ_d ≠ 0, or > 0, or < 0.

The test statistic, with d̄ and s_d the mean and standard deviation of the n differences:

```formula
t = d̄ / (s_d / √n),   df = n − 1
```

The confidence interval for the mean difference is:

```formula
d̄ ± t(1 − α/2, n − 1) · s_d / √n
```

Assumptions: the pairs are independent of each other, and the differences (not the raw values) are roughly normal. The raw values can spread over a wide range; that is exactly the situation where pairing helps.

## Example

A hospital laboratory is bringing in a new chemistry analyzer. Before it goes live, 10 patient samples covering the reporting range are run on both the current analyzer (A) and the new one (B). Glucose results, in mg/dL:

| Sample | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Analyzer A | 72 | 75 | 179 | 199 | 235 | 243 | 226 | 237 | 204 | 227 |
| Analyzer B | 73 | 78 | 180 | 203 | 232 | 245 | 230 | 242 | 210 | 231 |
| B − A | 1 | 3 | 1 | 4 | −3 | 2 | 4 | 5 | 6 | 4 |

```chart
{"type": "lines", "title": "Glucose on two analyzers, same 10 samples", "x": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"], "series": [{"name": "Analyzer A", "y": [72, 75, 179, 199, 235, 243, 226, 237, 204, 227]}, {"name": "Analyzer B", "y": [73, 78, 180, 203, 232, 245, 230, 242, 210, 231]}], "xLabel": "Sample", "yLabel": "Glucose (mg/dL)"}
```

The lab tests H₀: μ_d = 0 against a two-sided alternative.

- Mean difference: d̄ = 2.70 mg/dL.
- Standard deviation of the differences: s_d = 2.584.
- Standard error: 2.584/√10 = 0.817.
- t = 2.70/0.817 = 3.30, with 9 degrees of freedom.
- p-value = 0.0092.
- t(0.975, 9) = 2.262, so the 95% CI is 2.70 ± 2.262 × 0.817 = 0.85 to 4.55 mg/dL.

An Anderson–Darling test on the 10 differences gives p = 0.29, so normality of the differences is reasonable.

**What happens if you ignore the pairing?** A 2-sample t-test on the same two columns gives p = 0.93. The samples range from 72 to 245 mg/dL, and that spread between patients (standard deviation about 64 mg/dL) swamps a 2.7 mg/dL offset. Pairing removes it.

## How to read the results

### In plain words

The new analyzer reads higher than the current one by 2.7 mg/dL on average. The p-value, the chance of a gap this steady if the two analyzers really agreed, is 0.009, so the offset is real, not noise. The range of likely values for the true offset is about 0.9 to 4.5 mg/dL, entirely inside the lab's allowance of 6 mg/dL either way, so the difference is real but acceptable. Ignoring the pairing would hide it, because the patients' own glucose levels differ far more than the analyzers do. Before going live, plot each difference against its level to check that the offset does not grow at high values.

### The details

- **The p-value** of 0.0092 says the new analyzer reads systematically higher than the current one. The offset is real, not noise.
- **The interval** says the offset is between about 0.9 and 4.5 mg/dL. That is the number the lab needs.
- **Compare it with what matters clinically.** Suppose the lab's acceptance limit for a systematic difference between analyzers is ±6 mg/dL. The whole interval sits inside that limit, so the difference is real but acceptable. Statistical significance and practical importance are separate questions; the interval answers both.
- **Check for a trend.** A constant offset and a proportional one (larger at high values) call for different fixes. Plot the differences against the average of each pair; if they grow with the level, study [linearity and bias](learn:gage-linearity-and-bias) across the range.

## Common mistakes

- **Analyzing paired data as two independent samples.** As the example shows, that can hide a clear difference completely.
- **Pairing data that are not really paired.** Sorting two columns separately and lining them up creates false pairs. Pairs must come from the same unit.
- **Checking normality on the raw values.** Only the differences need to be roughly normal.
- **Using a significant p-value to reject a method.** A tiny but consistent offset can be highly significant and still acceptable. To show two methods agree within a margin, use an [equivalence test for paired data](learn:equivalence-test-paired).

## Frequently asked questions

### What is the difference between a paired t-test and a 2-sample t-test?

The paired test uses the differences within each unit, so variation between units drops out. The 2-sample test compares two separate groups and must carry all of that variation in its standard error. Use paired whenever each value has a natural partner.

### What are the degrees of freedom for a paired t-test?

The number of pairs minus one. Ten pairs give 9 degrees of freedom.

### What if the differences are not normal?

With 20 or more pairs the test is robust to moderate skewness. For fewer pairs with outliers or skewed differences, use the [1-sample Wilcoxon test](learn:wilcoxon-signed-rank-test) on the differences.

### How many pairs do I need?

It depends on the smallest difference you need to detect and the spread of the differences. See [sample size for the paired t](learn:sample-size-paired-t).
