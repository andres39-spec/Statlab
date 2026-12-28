---
title: Test for equal variances: multiple comparisons, Levene and Bartlett
description: How to test whether several groups have the same spread with the multiple comparisons test, Levene's (Brown-Forsythe) test and Bartlett's test, and read which groups differ, with an example.
slug: test-for-equal-variances
category: anova
tools: stat.anova.equal-variances
related: one-way-anova, two-variances-test, one-variance-test, boxplot, normality-test
updated: 2026-12-14
---

A **test for equal variances** checks whether several groups have the same spread. In quality work the spread is often the real problem: four filling heads can share the same average fill while one of them scatters twice as much. The test also checks an assumption of [one-way ANOVA](learn:one-way-anova), which pools the variances of all groups. The common versions are Bartlett's test, Levene's test and its median-based form, the Brown–Forsythe test.

## In plain words

Four filling heads can share the same average fill while one of them scatters twice as much, and the scatter is what makes underfilled bottles. This test checks whether several groups have the same spread, the typical distance of a value from its group's average, and shows which groups differ. Comparing the averages of several groups often assumes equal spreads, so this test is also a check before that comparison.

## When to use it

- You compare machines, heads, cavities, operators or suppliers on consistency rather than on average.
- You plan a one-way ANOVA and want to know whether pooling the variances is reasonable.
- You want to confirm that a change (a new valve, a new fixture) reduced variation across several lines.
- You have two groups only? The [2 variances test](learn:two-variances-test) is the same idea for a pair.

## How it works

All three tests have the same hypotheses: H₀, every group has the same variance, against H₁, at least one differs.

**Bartlett's test** compares the pooled variance with the individual ones on a log scale. With k groups, nᵢ values and variance sᵢ² in group i, N values in all and pooled variance sₚ²:

```formula
T = [ (N − k)·ln(sₚ²) − Σ (nᵢ − 1)·ln(sᵢ²) ] / C,    C = 1 + [ Σ 1/(nᵢ − 1) − 1/(N − k) ] / (3(k − 1))
```

T is compared with a chi-square distribution with k − 1 degrees of freedom. Bartlett's test is the most powerful of the three when the data are normal, but it is very sensitive to non-normality: heavy tails or an outlier can make it reject even when the variances are equal.

**Levene's test** turns spread into a mean: for each value it computes the absolute deviation from its group mean, zᵢⱼ = |yᵢⱼ − ȳᵢ|, and runs a one-way ANOVA on those deviations. A group with more spread has larger deviations on average.

**The Brown–Forsythe test** does the same with deviations from the group median, zᵢⱼ = |yᵢⱼ − ỹᵢ|. Using the median makes it robust to skewed data and outliers, and it is the usual default when you do not know whether the data are normal.

**The multiple comparisons test** (Banga and Fox, 2013) compares every pair of groups with Bonett's test of two standard deviations, which holds up whatever the shape of the data, and keeps the chance of any false difference among all the pairs at α. It also tells you which groups differ: each group gets an interval for its standard deviation, and two groups whose intervals do not overlap differ at α. Its p-value is the smallest pair's, adjusted for the number of pairs; with two groups it is Bonett's test itself.

StatLab reports the multiple comparisons test and Levene's test in its Brown–Forsythe form, both valid for any shape; with **Assume normal data** it reports Bartlett's test (the F test for two groups) and Levene's instead. Beside each standard deviation it shows a **Bonferroni confidence interval**: each at 1 − α/k, so that all k hold together with confidence of at least 1 − α; it is Bonett's interval, or the chi-square interval for normal data.

## Example

A bottling line has four filling heads on a 500 mL product. A technician weighs ten consecutive bottles from each head and converts to volume (mL):

| Head | Fill volume (mL) | StDev |
| --- | --- | --- |
| 1 | 501.3, 501.9, 498.5, 500.4, 501.3, 501.6, 501.0, 501.7, 500.7, 500.9 | 0.972 |
| 2 | 500.7, 499.5, 499.7, 500.8, 500.0, 501.6, 501.7, 502.1, 500.5, 501.7 | 0.918 |
| 3 | 498.9, 499.0, 500.6, 501.0, 497.6, 497.4, 501.1, 498.9, 502.7, 501.2 | 1.732 |
| 4 | 500.8, 500.7, 501.3, 500.4, 501.4, 500.1, 500.3, 499.9, 501.0, 500.5 | 0.495 |

```chart
{"type": "boxplot", "title": "Fill volume by filling head", "groups": [{"name": "Head 1", "values": [501.3, 501.9, 498.5, 500.4, 501.3, 501.6, 501.0, 501.7, 500.7, 500.9]}, {"name": "Head 2", "values": [500.7, 499.5, 499.7, 500.8, 500.0, 501.6, 501.7, 502.1, 500.5, 501.7]}, {"name": "Head 3", "values": [498.9, 499.0, 500.6, 501.0, 497.6, 497.4, 501.1, 498.9, 502.7, 501.2]}, {"name": "Head 4", "values": [500.8, 500.7, 501.3, 500.4, 501.4, 500.1, 500.3, 499.9, 501.0, 500.5]}], "yLabel": "Fill volume (mL)"}
```

| Test | Statistic | DF | P |
| --- | --- | --- | --- |
| Multiple comparisons | | | 0.004 |
| Levene (Brown–Forsythe, medians) | F = 6.14 | 3, 36 | 0.002 |
| Bartlett (normal data) | 12.51 | 3 | 0.006 |

All three agree: the heads do not share one variance. (Levene's original test, with deviations from the means, gives F = 6.52 and p = 0.001.)

**Which heads differ?** The multiple comparisons intervals for each head's standard deviation, at 95% for all four together:

| Head | StDev | Multiple comparisons interval | Bonferroni interval (any shape) | Bonferroni interval (normal) |
| --- | --- | --- | --- | --- |
| 1 | 0.972 | 0.48 to 2.64 | 0.29 to 4.40 | 0.61 to 2.15 |
| 2 | 0.918 | 0.78 to 1.45 | 0.61 to 1.83 | 0.57 to 2.03 |
| 3 | 1.732 | 1.50 to 2.68 | 1.09 to 3.67 | 1.08 to 3.83 |
| 4 | 0.495 | 0.30 to 1.11 | 0.30 to 1.07 | 0.31 to 1.09 |

Head 3's interval misses those of heads 2 and 4, so head 3 scatters more than both. Head 1's interval is wide, since one low bottle (498.5 mL) gives its data heavy tails, and it overlaps all the others.

## How to read the results

### In plain words

The heads do not scatter alike: the p-value, the chance of spreads this different if all four heads scattered the same, is 0.004 by the method that works for any shape of data, and the other methods agree. Head 3 is the problem: it scatters about 3.5 times as much as head 4 and twice as much as head 2. Ten bottles cannot tell head 1 apart from the others, partly because of one low bottle. Inspect head 3 first, a worn valve seal or a dripping nozzle being typical causes, and when you compare the heads' averages, use the method that allows unequal spreads.

### The details

- **Start with the tests that hold for any shape.** The multiple comparisons test's p = 0.004 and Levene's p = 0.002 do not depend on normality, so the difference in spread is real.
- **Bartlett agrees here.** When Bartlett rejects and the other two do not, suspect outliers or heavy tails before you suspect the variances.
- **The intervals point to head 3.** It scatters about 3.5 times as much as head 4 and about twice as much as head 2. Head 1 cannot be separated from any of them with ten bottles.
- **Act on the worst head.** Head 3's standard deviation of 1.7 mL is what drives underfills. A worn valve seal or a nozzle drip is a typical cause; inspect it first.
- **For the ANOVA on means,** unequal variances like these call for Welch's ANOVA rather than the classic F test.

## Common mistakes

- **Using Bartlett's test on non-normal data.** It reacts to the shape of the distribution as much as to the spread. Check with a [normality test](learn:normality-test) or use the multiple comparisons or Levene's test.
- **Reading a large p-value as proof of equal variances.** With five or six values per group, even a threefold difference in standard deviation can go undetected.
- **Comparing ranges by eye on a boxplot and stopping there.** A [boxplot](learn:boxplot) is a good start, but one outlier can make a box look wide.
- **Running unadjusted pairwise tests.** Six pairs at 5% each give a much higher chance of a false difference.
- **Forgetting the time order.** A head whose variation comes from drift needs a control chart, not just a variance test.

## Frequently asked questions

### Which test should I use: Bartlett or Levene?

Use the multiple comparisons test or Levene's (with medians) by default, because they hold up when the data are not normal; the multiple comparisons test also says which groups differ, and is usually the more powerful of the two. Use Bartlett when you are confident the data are normal; it then has more power.

### What is the difference between Levene's test and Brown–Forsythe?

Levene's original test uses absolute deviations from the group means; Brown–Forsythe uses deviations from the group medians, which makes it more robust to skewness and outliers. Many people call both "Levene's test".

### Do I need equal variances for one-way ANOVA?

The classic F test assumes them, but it tolerates moderate differences when group sizes are equal. With clearly unequal variances, and especially with unequal group sizes, use Welch's ANOVA.

### How many observations per group do I need?

More than for comparing means. For two normal groups compared with an F test at α = 0.05, ten values each give about 88% power to detect a threefold ratio between standard deviations, while a ratio of 1.5 needs about 50 per group for 80% power.
