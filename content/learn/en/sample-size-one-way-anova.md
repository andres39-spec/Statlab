---
title: Sample size for one-way ANOVA: power with several groups
description: How many units per group a one-way ANOVA needs to detect a given difference between the largest and smallest means, using the noncentral F distribution.
slug: sample-size-one-way-anova
category: power
tools: stat.power.one-way
related: one-way-anova, sample-size-2-sample-t, analysis-of-means, how-many-samples, test-for-equal-variances
updated: 2026-12-02
---

**Sample size for one-way ANOVA** is the number of units per group needed so that a [one-way ANOVA](learn:one-way-anova) detects a given difference among several group means, such as cavities, machines or suppliers, with a chosen power. The power comes from the **noncentral F distribution**. Because many patterns of means are possible, the usual planning value is the difference between the largest and smallest means, taken in the least favorable arrangement.

## In plain words

Before comparing several groups at once, such as the cavities of a mold or several suppliers, decide how many units to measure from each. This calculation finds the number per group that gives a good chance of noticing a gap of a given size between the highest and lowest group averages. It plans for the least helpful arrangement of the other groups, so the chance is at least what it promises, like packing for the worst weather the forecast allows.

## When to use it

- You plan to compare three or more groups on a measured characteristic: mold cavities, spindles, operators, material lots.
- You can state the smallest difference between two group means that would matter.
- You want to know whether a proposed number of parts per group is enough, or how much the number of groups changes the answer.

## How it works

With k groups of n units each and a common standard deviation σ, the ANOVA F statistic follows a noncentral F distribution with k − 1 and k(n − 1) degrees of freedom, and noncentrality

```formula
λ = n Σ (μᵢ − μ̄)² / σ²
```

The power is P(F′ > F₁₋α, k−1, k(n−1)). Increase n until the power reaches the target.

You rarely know all k means in advance. The standard planning choice is the **maximum difference** Δ: two means differ by Δ and all the others sit halfway between them. That is the arrangement with the least power for a given Δ, so a design sized for it has at least the stated power for any pattern with the same spread. In that case Σ(μᵢ − μ̄)² = Δ²/2, and

```formula
λ = n Δ² / (2σ²)
```

Only Δ/σ, k and n matter. With k = 2, the ANOVA is the [2-sample t test](learn:sample-size-2-sample-t) and gives the same answer.

## Example

A four-cavity mold makes a plastic clip. Within each cavity, the critical width varies with σ ≈ 0.04 mm. A difference of 0.06 mm between any two cavities (Δ/σ = 1.5) would force a cavity-specific tool correction. Plan: one-way ANOVA at α = 0.05 with 80% power.

For n = 11 parts per cavity, λ = 11 × 0.06² / (2 × 0.04²) = 12.38, the degrees of freedom are 3 and 40, and F₀.₉₅,₃,₄₀ = 2.839. The power is P(F′ > 2.839) = 0.812. With 10 parts per cavity it is 0.765, so the answer is **11 parts per cavity, 44 in all**.

A simulation of 200,000 experiments with cavity means at −0.03, +0.03, 0 and 0 mm and σ = 0.04 mm (NumPy, seed 31) rejected in 81.2% of them.

The least favorable pattern is the pessimistic case. If the four cavity means were evenly spread over the same 0.06 mm, the same 11 parts would give power 0.855; if two cavities sat at each extreme, 0.987.

```chart
{"type": "lines", "title": "Power of one-way ANOVA with 4 groups, σ = 0.04 mm, α = 0.05", "x": ["4", "6", "8", "10", "12", "14", "16", "18", "20", "24"], "series": [{"name": "Δ = 0.04 mm", "y": [0.151, 0.231, 0.316, 0.399, 0.479, 0.554, 0.623, 0.683, 0.737, 0.823]}, {"name": "Δ = 0.06 mm", "y": [0.299, 0.485, 0.644, 0.765, 0.851, 0.909, 0.946, 0.969, 0.982, 0.995]}, {"name": "Δ = 0.08 mm", "y": [0.504, 0.755, 0.894, 0.958, 0.985, 0.995, 0.998, 0.999, 1.0, 1.0]}], "xLabel": "Parts per group", "yLabel": "Power"}
```

## How to read the results

### In plain words

Eleven clips from each of the four cavities, 44 in all, give at least an 81% chance of noticing a 0.06 mm gap between the widest and narrowest cavity, if clips scatter about 0.04 mm within a cavity; a simulation of 200,000 experiments agrees. If the other cavities spread out evenly or sit at the extremes, the chance is higher. Smaller gaps cost much more: a 0.04 mm gap would need 23 clips per cavity. A positive result only says that some cavities differ, so plan now which follow-up comparisons will show which ones.

### The details

- **Eleven parts per cavity** give at least an 81% chance of detecting a 0.06 mm spread between cavities, whatever the other two cavities do.
- **More groups need more per group.** For the same Δ/σ = 1.5, two groups need 9 per group, four need 11 and six need 13. The extra groups add little signal but use degrees of freedom and raise the critical F.
- **Smaller differences cost much more.** At Δ = 0.04 mm (Δ/σ = 1), 11 parts per cavity give only 44% power; 80% takes 23 per cavity.
- **A significant ANOVA says only that some means differ.** Plan the follow-up comparisons (Tukey, or an [analysis of means](learn:analysis-of-means) against the overall mean) at the same time.

## Common mistakes

- **Using the standard deviation of all parts pooled together.** That σ includes the cavity differences you are trying to detect. Use the within-group σ.
- **Planning for the evenly spread pattern without saying so.** It gives a smaller n, but less protection if the difference comes from one odd cavity.
- **Unequal groups by accident.** Losing parts from one cavity lowers power and makes the test more sensitive to unequal variances. Plan a few spares.
- **Ignoring unequal variances.** If one cavity is much more variable, check with a [test for equal variances](learn:test-for-equal-variances) and consider Welch's ANOVA.

## Frequently asked questions

### What does "maximum difference" mean in a sample size calculation?

It is the difference between the largest and smallest group means you want to detect. The calculation assumes the worst arrangement of the other means for that spread, so the stated power is a minimum.

### Why does the answer depend on the number of groups?

The test spreads its attention over all k − 1 comparisons. With more groups, a single large difference is diluted, and the critical F value changes with the degrees of freedom.

### Can I use effect size f instead of Δ?

Yes. Cohen's f is √(Σ(μᵢ − μ̄)²/k)/σ, so λ = k n f². For the maximum-difference pattern, f = Δ/(σ√(2k)). Both describe the same thing; Δ is easier to relate to a specification.

### How do I size a test on cavities when parts come in shots?

Each shot gives one part per cavity, so 11 shots give 11 parts per cavity. Spread the shots over time so that the within-cavity σ includes normal shot-to-shot variation.
