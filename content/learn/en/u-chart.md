---
title: U chart: control chart for defects per unit
description: How a U chart tracks defects per unit when the amount inspected varies, how its limits change with each sample's size, and a fabric example with rolls of different length.
slug: u-chart
category: control-charts
tools: stat.control-charts.attributes.u
related: c-chart, p-chart, laney-u-chart, poisson-goodness-of-fit-test, special-cause-tests
updated: 2026-12-02
---

A **U chart** plots the number of defects per unit of inspection, such as flaws per 100 m of fabric or errors per 100 orders, when the amount inspected changes from sample to sample. It divides each sample's defect count by its size so that samples are comparable, and gives each sample its own control limits: narrower for large samples, wider for small ones.

## In plain words

When the amount inspected changes from sample to sample, such as fabric rolls of different lengths, raw defect counts are not comparable: a long roll naturally has more flaws. This chart divides each count by the amount inspected, for example flaws per 100 meters, and gives each sample its own lines marking how high that rate ordinarily gets: wider for small samples, tighter for large ones, since a short roll's rate swings more by chance.

## When to use it

- You count defects, and an inspected item or area can have any number of them.
- The amount inspected varies: rolls of different lengths, lots of different sizes, days with different numbers of orders.
- You want a fair comparison between samples, so that a big roll with many flaws is not blamed just for being big.

If every sample is the same size, the [C chart](learn:c-chart) plots raw counts and is simpler. If items are just good or bad, use the [P chart](learn:p-chart). For very large samples, where even small real changes in the rate push points outside the limits, see the [Laney U′ chart](learn:laney-u-chart).

## How it works

For sample i, with cᵢ defects found in nᵢ units of size (here, units of 100 m):

```formula
uᵢ = cᵢ / nᵢ
ū = Σcᵢ / Σnᵢ
UCLᵢ = ū + 3√(ū / nᵢ)    LCLᵢ = max(0, ū − 3√(ū / nᵢ))
```

The model is Poisson: the count in nᵢ units has mean and variance ūnᵢ, so the rate uᵢ has standard deviation √(ū/nᵢ). Note that ū is the total defects over the total size, not the average of the uᵢ.

The choice of unit (per meter, per 100 m, per km) changes the numbers on the axis but not which points signal.

Use Tests 1 to 4 of the [tests for special causes](learn:special-cause-tests), computed on the standardized values (uᵢ − ū)/√(ū/nᵢ) when the limits vary.

## Example

A weaving mill inspects every roll of cotton twill on an inspection frame and records the flaws: broken ends, slubs and floats. Rolls are cut at different lengths to fit customer orders. Twenty consecutive rolls:

| Roll | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Length (m) | 250 | 270 | 370 | 180 | 290 | 260 | 310 | 360 | 230 | 180 |
| Flaws | 5 | 8 | 6 | 7 | 6 | 12 | 10 | 7 | 4 | 3 |

| Roll | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Length (m) | 400 | 150 | 390 | 190 | 230 | 160 | 160 | 210 | 400 | 250 |
| Flaws | 14 | 10 | 8 | 2 | 6 | 3 | 3 | 7 | 5 | 5 |

In total there are 131 flaws in 5,240 m, or 52.4 units of 100 m: ū = 131 / 52.4 = 2.50 flaws per 100 m.

- Roll 11 (n = 4.0): u = 14 / 4.0 = 3.50. UCL = 2.50 + 3√(2.50/4.0) = 4.87.
- Roll 12 (n = 1.5): u = 10 / 1.5 = 6.67. UCL = 2.50 + 3√(2.50/1.5) = 6.37.

```chart
{"type": "control", "title": "U chart of weaving flaws per 100 m", "y": [2.0, 2.96, 1.62, 3.89, 2.07, 4.62, 3.23, 1.94, 1.74, 1.67, 3.5, 6.67, 2.05, 1.05, 2.61, 1.88, 1.88, 3.33, 1.25, 2.0], "center": 2.5, "ucl": [5.5, 5.39, 4.97, 6.04, 5.29, 5.44, 5.19, 5.0, 5.63, 6.04, 4.87, 6.37, 4.9, 5.94, 5.63, 6.25, 6.25, 5.77, 4.87, 5.5], "lcl": [0.0, 0.0, 0.03, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.13, 0.0, 0.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.13, 0.0], "xLabel": "Roll", "yLabel": "Flaws per 100 m"}
```

Roll 11 had the most flaws (14), but it was also one of the longest rolls, and its rate is within its limits. Roll 12 had fewer flaws (10) in only 150 m, and its rate is above its limit. The loom log shows that roll 12 was woven while a warp stop motion was faulty, so broken ends ran on for several meters before the loom stopped. After the repair, roll 12 is removed from the baseline: ū = 121 / 50.9 = 2.38 flaws per 100 m.

## How to read the results

### In plain words

The mill averages 2.5 flaws per 100 meters. Roll 11 had the most flaws, 14, but it was also one of the longest, and its rate stays inside its own range. Roll 12 had only 10 flaws, but in just 150 meters, and its rate is above its upper line. The loom log explains it: a faulty warp stop let broken threads run on. With roll 12 set aside after the repair, the usual rate is 2.38. If that rate is too high for the customer, reacting to single rolls will not fix it; the weaving system itself has to change.

### The details

- **A rate above its own UCL** means that sample had more defects than its size explains. Compare it with its own limit, not with its neighbors' limits.
- **Steps in the limits** come from the sample sizes. Short rolls get wide limits because a few flaws change their rate a lot.
- **Runs on one side of the center line** show a change in the underlying defect rate.
- **ū is the process's defect rate.** For the customer, 2.5 flaws per 100 m may be the real issue; reducing it is a system change, not a reaction to single rolls.

## Common mistakes

- **Comparing raw counts across samples of different size.** Roll 11 looked worst by count and was not; roll 12 looked ordinary and was not.
- **Averaging the uᵢ to get ū.** That gives short rolls as much weight as long ones. Use total defects over total size.
- **Using one set of limits for all samples.** With sizes from 150 m to 400 m, the limits differ by a large amount.
- **Ignoring overdispersion.** If many points are outside the limits and the process seems normal, the defects may cluster or the rate may drift slightly day to day. Check the counts against the Poisson model with a [goodness-of-fit test](learn:poisson-goodness-of-fit-test), and consider the [Laney U′ chart](learn:laney-u-chart).

## Frequently asked questions

### What is the difference between a U chart and a C chart?

The [C chart](learn:c-chart) plots the defect count and needs a constant inspection unit. The U chart plots defects per unit and allows the inspected amount to vary. With equal sizes, they show the same pattern.

### What unit size should I choose?

Any convenient one: per meter, per 100 m, per board, per 1,000 orders. Choose a size that gives easy-to-read numbers, often around one to a few defects per unit. The signals do not change.

### Can a U chart have a lower control limit?

Yes, when ū × nᵢ is greater than 9, the lower limit is above zero. In the example, the longest rolls get small positive lower limits (0.13 for 400 m).

### What is the difference between a U chart and a P chart?

A P chart counts defective items, each either good or bad, out of a known number of items. A U chart counts defects, with no upper bound per item. Use the one that matches how you count.
