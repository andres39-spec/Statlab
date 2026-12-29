---
title: Analysis of means (ANOM): decision limits explained
description: How analysis of means compares each group mean with the overall mean on a chart with decision limits, how the limits are set, and how ANOM differs from ANOVA.
slug: analysis-of-means
category: anova
tools: stat.anova.means
related: one-way-anova, xbar-r-chart, control-charts-explained, test-for-equal-variances, p-chart
updated: 2026-12-14
---

**Analysis of means (ANOM)** compares each group's mean with the overall mean and plots the result like a control chart: a center line at the grand mean and two decision limits. A group whose mean falls outside the limits differs significantly from the average of all groups. It answers the same broad question as [one-way ANOVA](learn:one-way-anova), whether the groups differ, but it also shows at a glance which groups are responsible and in which direction.

## In plain words

Suppose a mold has six cavities that all make the same part, and you want to know whether any of them makes parts heavier or lighter than the rest. Analysis of means compares each group's average with the average of all the groups and draws two lines around it, like guard rails. A group whose average lands outside the rails really differs from the rest, by more than chance alone would explain; a group inside the rails cannot be told apart from the rest with the data you have. You see at once which groups stand out and in which direction.

## When to use it

- You compare several machines, cavities, operators, suppliers or lots and want to know which ones stand out from the rest.
- You need a result that people on the floor can read without statistical training: "cavity 3 runs heavy, cavity 5 runs light".
- You want a formal test with a known false alarm rate, not just a [control chart](learn:control-charts-explained) of group means.
- Your data are measurements (normal ANOM), proportions defective (binomial ANOM) or defect counts (Poisson ANOM); the idea is the same.

The method goes back to Ellis Ott, who designed it for engineers in the 1960s.

## How it works

For k groups of equal size n, with group means ȳᵢ, grand mean ȳ̄ and pooled standard deviation S (the square root of the ANOVA error mean square, with ν = k(n − 1) degrees of freedom), the decision limits are:

```formula
UDL, LDL = ȳ̄ ± h(α; k, ν) · S · √((k − 1) / (k·n))
```

The factor √((k − 1)/(kn)) is the standard error of the difference between one group mean and the grand mean, which includes that group. The critical value h is larger than a t value because it covers all k comparisons at once, so the chance that any group falls outside by chance alone is α. The k deviations from the grand mean are correlated (the correlation is −1/(k − 1) for equal sizes), so h comes from the multivariate t distribution. Tables of h exist; StatLab's **Stat › ANOVA › Analysis of means** computes it for any α, k and ν, and gives the numbers below.

Compared with one-way ANOVA:

- ANOVA asks "is there any difference among the means?" and gives one p-value.
- ANOM asks "which means differ from the overall mean?" and puts every group on one picture.
- The two usually agree. ANOM is more sensitive when one or two groups stand out from a pack of similar ones; ANOVA is more sensitive when the means are spread out evenly.

ANOM assumes, like ANOVA, roughly normal data within groups and equal variances. To check the variances, use a [test for equal variances](learn:test-for-equal-variances) (there is also an ANOM for variances).

## Example

A six-cavity injection mold makes a polypropylene closure with a nominal weight of 12.40 g. The process engineer weighs five closures from each cavity taken from the same shots:

| Cavity | Weights (g) | Mean |
| --- | --- | --- |
| 1 | 12.41, 12.37, 12.38, 12.25, 12.51 | 12.384 |
| 2 | 12.49, 12.40, 12.47, 12.44, 12.39 | 12.438 |
| 3 | 12.58, 12.50, 12.50, 12.47, 12.55 | 12.520 |
| 4 | 12.37, 12.41, 12.34, 12.39, 12.33 | 12.368 |
| 5 | 12.35, 12.31, 12.32, 12.32, 12.24 | 12.308 |
| 6 | 12.46, 12.53, 12.31, 12.31, 12.32 | 12.386 |

Grand mean ȳ̄ = 12.4007 g. Pooled S = 0.0656 g with ν = 6 × 4 = 24 degrees of freedom. For α = 0.05, k = 6 and ν = 24, h = 2.834, so:

```formula
Half-width = 2.834 × 0.0656 × √(5/30) = 0.0759 g
UDL = 12.4766 g    LDL = 12.3248 g
```

```chart
{"type": "control", "title": "Analysis of means for closure weight by cavity, α = 0.05", "y": [12.384, 12.438, 12.52, 12.368, 12.308, 12.386], "center": 12.4007, "ucl": 12.4766, "lcl": 12.3248, "x": ["1", "2", "3", "4", "5", "6"], "limitNames": ["UDL", "LDL"], "xLabel": "Cavity", "yLabel": "Mean weight (g)"}
```

Cavity 3 (12.520 g) is above the upper decision limit and cavity 5 (12.308 g) is below the lower one. The other four are inside. For comparison, a one-way ANOVA on the same data gives F = 5.99 with 5 and 24 degrees of freedom, p = 0.001: it agrees that the cavities differ but does not say which.

## How to read the results

### In plain words

Cavity 3 makes the closures heavy, averaging 12.520 grams, above the upper rail at 12.4766, and cavity 5 makes them light, at 12.308, below the lower rail at 12.3248. The other four cavities sit between the rails, so five parts from each cannot tell them apart from the average cavity. Look for what is different about cavities 3 and 5, such as how plastic flows into them or how they cool. Being inside the rails does not mean the parts meet the weight specification; check that separately.

### The details

- **Points outside the limits are the findings.** Cavity 3 fills heavy and cavity 5 fills light, relative to the average cavity. Typical causes are unbalanced runners, a partly blocked gate or a cooling difference.
- **Points inside the limits are not proven equal.** Cavities 1, 2, 4 and 6 cannot be told apart from the average with five parts each.
- **Change α and the limits move.** At α = 0.01, h = 3.521 and the limits are 12.3064 and 12.4950 g. Cavity 3 is still out; cavity 5, at 12.308, sits just inside. Choose α before you look.
- **Compare with the specification separately.** ANOM tells you whether cavities differ from each other, not whether they meet the weight tolerance.
- **Look at the spread too.** Cavities 1 and 6 have the largest ranges; a cavity can have a normal mean and still produce bad parts.

## Common mistakes

- **Using control chart limits (±3σ) instead of decision limits.** Control limits ignore how many groups you compare and the uncertainty in S. Decision limits set the overall false alarm rate at α.
- **Treating ANOM as process monitoring.** ANOM compares groups in one study. A control chart watches a process over time.
- **Mixing time effects with group effects.** Take the samples from the same shots, as here, so a drift over time does not look like a cavity difference.
- **Ignoring unequal variances.** If one group is much more variable, the pooled S misrepresents all of them.
- **Using it with very unequal group sizes without adjusting.** The limits then differ by group; a good tool computes a pair for each.

## Frequently asked questions

### What is the difference between ANOM and ANOVA?

ANOVA tests whether any means differ and gives one p-value. ANOM tests each mean against the grand mean and shows the result as a chart, so you see which groups differ and in which direction.

### Where does the h value come from?

From the multivariate t distribution of the group deviations, which depends on α, the number of groups and the error degrees of freedom. Published tables list it; software computes it numerically.

### Can I use ANOM for proportions defective?

Yes. Binomial ANOM uses the overall proportion as the center line and its standard error for the limits, much like a [p chart](learn:p-chart) with decision limits instead of control limits. It needs enough defectives per group for the normal approximation to hold.

### Is ANOM the same as an Xbar chart?

They look alike, but an [Xbar chart](learn:xbar-r-chart) uses ±3 standard errors and watches a process over time. ANOM uses h, chosen so the whole set of comparisons has a false alarm rate of α.
