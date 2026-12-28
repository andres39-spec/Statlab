---
title: Paired comparisons: find what differs between good and bad units
description: How to compare matched good and bad units characteristic by characteristic, rank each one with Tukey's end count, and read the exact probabilities.
slug: paired-comparisons
category: dominant-cause
tools: stat.dominant-cause.paired-comparisons
related: tukey-end-count-test, product-process-search, components-search, dominant-cause-search-explained, mann-whitney-test
updated: 2026-12-24
---

**Paired comparisons** look for the characteristic that separates good units from bad ones. You pick several good units and several bad ones, made at about the same time, measure every characteristic you can think of on each unit, and rank each characteristic with an end-count test. A characteristic where the good and bad units barely overlap is a strong clue to the dominant cause. The method is one of the clue-generating tools in Keki and Adi Bhote's *World Class Quality* (2nd ed., 2000); this article describes it in its own words.

## In plain words

When some units are good and others bad, and nobody knows why, paired comparisons hunt for the difference. You set a few good units beside a few bad ones made at about the same time, measure everything you can on each, and look for a feature where the good and the bad hardly overlap, like sorting a team photo by height and finding that every player who got injured is among the tallest. A clean split on one feature is a strong clue to the main cause.

## When to use it

- The product cannot be taken apart and reassembled (welded, molded, glued, sealed), so [components search](learn:components-search) is not possible.
- You have both good and bad units from the same process, and the bad ones are not rare enough to be impossible to collect.
- You can measure many characteristics of a unit: dimensions, weight, hardness, finish, chemistry, X-ray or cross-section features.
- You want to narrow a long list of possible differences to two or three, before running experiments.

## How it works

1. **Select the units in pairs.** Each pair is one good and one bad unit made as close together as possible: same shift, same lot, consecutive serial numbers. Pairing makes the units alike in everything except the problem. Six to eight pairs are usual.
2. **List the characteristics.** Include everything that could plausibly differ, from drawing dimensions to things nobody specifies.
3. **Measure every characteristic on every unit**, ideally without the person measuring knowing which units are bad.
4. **Look at each pair.** A difference that shows up in every pair, in the same direction, is a clue even before any arithmetic.
5. **Rank each characteristic with the end count.** Put all values of one characteristic in order. If the highest value belongs to one group and the lowest to the other, count the values of the top group above every value of the other group, and the values of the bottom group below every value of the first group. The sum is Tukey's end count (see the [Tukey end-count test](learn:tukey-end-count-test)). If the highest and lowest values belong to the same group, the end count is 0.

```formula
End count = (top-group values above the other group's maximum) + (bottom-group values below the other group's minimum)
```

6. **Judge the count.** With 6 good and 6 bad units, the exact chance of each end count or more, if the characteristic has nothing to do with the problem, is:

| End count | 6 | 7 | 8 | 10 | 12 |
| --- | --- | --- | --- | --- | --- |
| Probability by chance | 0.069 | 0.035 | 0.017 | 0.004 | 0.002 |

These come from listing all 924 ways to split 12 ranked values into two groups of 6. Tukey's rule of thumb, an end count of 7 or more for about 5% significance, agrees well here.

## How to do it in StatLab

1. Put one row per unit: a column for each characteristic you measured and a column saying whether the unit is good or bad (two values, such as Good and Leak).
2. Choose **Stat › Dominant-Cause Tools › Paired comparisons…**, choose the characteristics, the good/bad column and type the value that means good.
3. StatLab works out Tukey's end count of each characteristic between the good and the bad units, with its exact chance (see the [Tukey end-count test](learn:tukey-end-count-test)), and ranks them, largest count first. Each row gives both groups' medians, which group runs higher and Bhote's confidence: 6 for 90%, 7 for 95%, 10 for 99% and 13 for 99.9%.
4. Rank-order plots of the leading characteristics show how cleanly each one splits the good units from the bad.

## Example

A plant molds plastic fuel caps with a rubber gasket. About 3% of caps leak in a pressure test. The team takes six pairs, each a leaking cap and a good cap from the same hour, and measures five characteristics on all twelve caps. Two of them:

| Pair | Flatness, good (mm) | Flatness, leaking (mm) | Hardness, good (Shore A) | Hardness, leaking (Shore A) |
| --- | --- | --- | --- | --- |
| 1 | 0.04 | 0.12 | 62 | 67 |
| 2 | 0.06 | 0.09 | 64 | 70 |
| 3 | 0.03 | 0.15 | 61 | 63.5 |
| 4 | 0.05 | 0.11 | 65 | 69 |
| 5 | 0.07 | 0.10 | 63 | 71 |
| 6 | 0.05 | 0.13 | 66 | 65.5 |

Flatness is the flange flatness of the cap where the gasket seats. The summary for all five characteristics:

| Characteristic | Median, good | Median, leaking | End count | Probability by chance |
| --- | --- | --- | --- | --- |
| Flange flatness (mm) | 0.050 | 0.115 | 12 | 0.002 |
| Gasket hardness (Shore A) | 63.5 | 68.0 | 7 | 0.035 |
| Gasket thickness (mm) | 2.015 | 2.015 | 0 | not significant |
| Thread pitch diameter (mm) | 31.41 | 31.40 | 0 | not significant |
| Cap weight (g) | 18.65 | 18.65 | 0 | not significant |

For flatness, all six leaking caps are less flat than all six good ones: 6 values above the good maximum (0.07) plus 6 values below the leaking minimum (0.09) give 12. For hardness, the leaking caps hold the four highest values above the good maximum of 66 (67, 69, 70, 71), and three good caps (61, 62, 63) sit below the leaking minimum of 63.5, so the end count is 4 + 3 = 7.

```chart
{"type": "boxplot", "title": "Flange flatness of good and leaking fuel caps", "groups": [{"name": "Good", "values": [0.04, 0.06, 0.03, 0.05, 0.07, 0.05]}, {"name": "Leaking", "values": [0.12, 0.09, 0.15, 0.11, 0.10, 0.13]}], "yLabel": "Flatness (mm)"}
```

## How to read the results

### In plain words

Flange flatness splits the caps cleanly: all six leaking caps are less flat than all six good ones, which would happen by luck only about 2 times in 1,000, and a warped flange is a believable way for a seal to leak. Gasket hardness is a weaker second clue: the leaking caps tend to have harder gaskets, with some overlap, a split luck would give about 3 or 4 times in 100. Thickness, thread size and weight overlap completely, so they are cleared. These are clues, not proof: next, make flatter caps and compare them with current ones in a small confirmation test.

### The details

- **Flange flatness is the lead suspect.** Complete separation between good and bad caps happens by chance only 2 times in 1,000. A warped flange is also a believable way for a gasket to leak.
- **Gasket hardness is a second clue.** An end count of 7 is significant at about the 5% level, and harder gaskets conform less to an uneven flange. It may matter on its own, or only together with flatness.
- **Three characteristics are cleared.** End counts of 0 mean the good and bad caps overlap completely on thickness, thread size and weight.
- **Confirm before you act.** Paired comparisons find associations, not proof. Next, mold caps with improved flatness and compare them with current caps in a [B vs C test](learn:b-vs-c-test), or test flatness and hardness together in a small experiment such as [variables search](learn:variables-search).

## Common mistakes

- **Comparing units from different times.** If the good units come from last month and the bad ones from today, every drift between the two periods looks like a cause. Pair units made close together.
- **Measuring only what is on the drawing.** The cause is often something nobody specified. Cast a wide net.
- **Taking the most significant characteristic as the cause.** A characteristic can track the problem because both depend on a third factor. Confirm with an experiment.
- **Too few units.** With 3 good and 3 bad, even complete separation has a 1 in 10 chance (two-sided). Use at least 5 or 6 of each.
- **Ignoring ties.** Values tied across the two groups at the boundary count as one half each in the end count. Measure with enough resolution to avoid ties where you can.

## Frequently asked questions

### Why are the units chosen in pairs?

Pairing good and bad units made at about the same time makes them similar in material lot, settings and environment. Anything that still differs consistently within the pairs is more likely to be related to the problem.

### How many pairs do I need?

Six to eight pairs are common. With 6 good and 6 bad, an end count of 7 or more is significant at about 5%. More pairs make the test more sensitive and the conclusion more reliable.

### Can I use a t-test instead of the end count?

You can, but the end count has advantages here: it needs no assumption about the distribution, it is quick to compute by hand, and it rewards complete separation, which is exactly what a dominant cause produces. A [Mann-Whitney test](learn:mann-whitney-test) is another distribution-free option.

### What is the difference between paired comparisons and product/process search?

Paired comparisons measure the units themselves. A [product/process search](learn:product-process-search) compares the process conditions recorded while the good and bad units were made.
