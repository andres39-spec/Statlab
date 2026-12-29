---
title: Z-MR chart: control charts for short production runs
description: How a Z-MR chart standardizes measurements from different products so short runs share one control chart, with a three-bottle filling example and its limits.
slug: z-mr-chart
category: control-charts
tools: stat.control-charts.individuals.z-mr
related: i-mr-chart, individuals-chart, moving-range-chart, choosing-a-control-chart, spc-implementation-guide
updated: 2026-12-02
---

A **Z-MR chart** is an individuals and moving range chart for standardized values. Each measurement is converted to a z-score, the number of standard deviations it lies from its own product's mean, so that parts with different targets and different spreads can share one chart. It is the standard answer to short production runs, where no single product makes enough parts in a row to fill a chart of its own.

## In plain words

A line that makes several products in short runs never makes enough of one product in a row to fill a chart of its own. This chart puts them all on one chart by turning each measurement into a score: how far it sits from its own product's usual average, counted in that product's usual spread. A score of 0 is right on that product's usual value, and a score of 1 is one usual spread above it. It is like comparing runners of different ages by how they do against others their age rather than by raw times. A second chart below tracks the jumps between consecutive scores.

## When to use it

- One machine or line makes several products in small batches: different bottle sizes, different part numbers, different recipes.
- Each product has a known or estimable mean and standard deviation, but none runs long enough for its own [I-MR chart](learn:i-mr-chart).
- You want to watch the process (the machine, the filler, the oven) rather than each product, so that a problem common to all products shows up as one pattern.

If all products have about the same standard deviation, a simpler difference chart (each value minus its product's target) works too. If one product runs long enough, give it its own [I-MR chart](learn:i-mr-chart).

## How it works

For each measurement x from product j, with mean μⱼ and standard deviation σⱼ:

```formula
z = (x − μⱼ) / σⱼ
```

μⱼ and σⱼ come from history (past runs of that product), or from the current data for each product, for example the product's average moving range divided by 1.128. Use the historical mean or the target as μⱼ, but choose one and keep it: if you use the target, an off-target product shows up as a shift.

Once every value is a z-score, the charts are an I-MR chart with fixed, known parameters:

```formula
Z chart:   CL = 0    UCL = +3    LCL = −3
MR chart:  CL = d₂ = 1.128    UCL = D₂ = 3.686    LCL = 0
```

D₂ = d₂ + 3d₃ = 1.128 + 3 × 0.8525 is the upper limit for the range of two values when σ = 1. If you estimate σ from the z values themselves instead, use UCL = 3.267 MR̄ as on any MR chart.

The Z chart is an individuals chart in standard-deviation units, so all eight [tests for special causes](learn:special-cause-tests) apply, with zones at ±1 and ±2. Runs may cross product changes; that is the point. On the MR chart, use only Test 1.

## Example

A contract plant fills liquid detergent on one time-pressure filling line in three bottle sizes. Fill volumes are checked once per pallet. From earlier runs, the plant knows each size's mean and standard deviation:

| Samples | Size | μ (mL) | σ (mL) | Measured volumes (mL) |
| --- | --- | --- | --- | --- |
| 1–6 | 1 L | 1005.0 | 2.5 | 1005.6, 1006.7, 1003.5, 1002.7, 1000.0, 1007.4 |
| 7–13 | 250 mL | 252.0 | 1.0 | 252.0, 252.2, 251.2, 253.2, 252.9, 251.9, 251.4 |
| 14–19 | 500 mL | 503.0 | 1.6 | 504.5, 503.8, 505.1, 504.1, 506.0, 504.5 |
| 20–24 | 1 L | 1005.0 | 2.5 | 1007.4, 1012.1, 1006.4, 1004.3, 1009.2 |

Sample 1 becomes z = (1005.6 − 1005.0) / 2.5 = 0.24; sample 7 becomes (252.0 − 252.0) / 1.0 = 0; sample 14 becomes (504.5 − 503.0) / 1.6 = 0.94.

```chart
{"type": "control", "title": "Z chart of fill volume, three bottle sizes", "y": [0.24, 0.68, -0.6, -0.92, -2.0, 0.96, 0.0, 0.2, -0.8, 1.2, 0.9, -0.1, -0.6, 0.94, 0.5, 1.31, 0.69, 1.88, 0.94, 0.96, 2.84, 0.56, -0.28, 1.68], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, "2", null, null], "center": 0, "ucl": 3, "lcl": -3, "xLabel": "Sample", "yLabel": "Z (standard deviations)"}
```

```chart
{"type": "control", "title": "MR chart of Z values", "y": [0.44, 1.28, 0.32, 1.08, 2.96, 0.96, 0.2, 1.0, 2.0, 0.3, 1.0, 0.5, 1.54, 0.44, 0.81, 0.62, 1.19, 0.94, 0.02, 1.88, 2.28, 0.84, 1.96], "x": ["2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24"], "center": 1.128, "ucl": 3.686, "lcl": 0, "xLabel": "Sample", "yLabel": "Moving range of Z"}
```

No point leaves the ±3 limits, and the MR chart is in control. But from sample 14 to sample 22, nine z-values in a row are above zero, across the change from 500 mL to 1 L bottles. Test 2 signals at sample 22. Neither product's own short run would have shown it: the 500 mL run had only six samples, and the second 1 L run had only three by then. Something common to the line was pushing all fills up. The maintenance log shows that the buffer-tank level sensor was replaced before sample 14 and the new level setpoint was too high; a time-pressure filler delivers more liquid when the head pressure rises.

## How to read the results

### In plain words

No score went past 3 either way, and the jumps between scores stayed ordinary. But from sample 14 to sample 22, nine scores in a row were above 0, across the change from 500 mL to 1 L bottles, a run a steady line would rarely make by chance. Neither product's own short run could have shown it, since the 500 mL run had only six samples. Something shared by the line was pushing every fill up: the buffer tank's level sensor had been replaced before sample 14 with its level set too high, which raises the pressure and the fill. Correct the level setting, and check each product's usual average and spread before blaming the line for a jump at a product change.

### The details

- **A z beyond ±3** is a single fill far from its own product's normal, whatever the product.
- **Runs across product changes** (Tests 2, 5, 6) point to the shared equipment, not to one product's setup.
- **Runs within a single product** point to that product's setup: a wrong target, a wrong recipe.
- **A large moving range at a product change** can mean the μⱼ for one product is wrong. Check the historical values before blaming the process.
- **What StatLab prints.** Stat › Control Charts › Variables charts for individuals › Z-MR chart, with the bottle size as the part column and the historical means and standard deviations given in columns, gives the z values above; none passes ±3, and the moving range chart runs about 1.128 with an upper limit of 3.686. Without the known values, the standard deviation can be estimated the same for every size, by size, by run or relative to size.

## Common mistakes

- **Wrong or stale σⱼ.** If a product's σ is underestimated, its points look extreme on the Z chart. Update each product's parameters as runs accumulate.
- **Standardizing with the target when the process never runs on target.** Then every value of that product sits off center. Either fix the setup or use the historical mean.
- **Mixing processes.** Standardizing data from different machines on one chart hides machine differences. Use one Z-MR chart per process.
- **Forgetting the order.** The chart must follow production order across product changes, or the run tests and moving ranges lose their meaning.

## Frequently asked questions

### What is the difference between a Z-MR chart and a difference chart?

A difference chart subtracts each product's target but leaves the values in their original units. It works when all products have similar standard deviations. The Z-MR chart also divides by each product's σ, so products with different spreads can share one chart.

### How many past values do I need for each product's σ?

As many as you can get; 20 or more is a good goal. With fewer, estimate σ from the moving ranges within each product's runs and treat the limits as provisional.

### Why are the Z chart's limits always ±3?

Because each z-score is already measured in standard deviations of its own product. Three standard deviations is 3 on this scale for every product.

### Can I compute capability from a Z-MR chart?

Not directly. Capability depends on each product's own specification, so compute it per product, using its own data, in a [capability analysis](learn:capability-analysis-normal).
