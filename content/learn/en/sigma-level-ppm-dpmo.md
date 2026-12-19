---
title: Sigma level, PPM and DPMO explained, with a conversion table
description: What sigma level, PPM, DPU and DPMO mean, how to convert between them with and without the 1.5 sigma shift, and why six sigma is quoted as 3.4 defects per million.
slug: sigma-level-ppm-dpmo
category: capability
tools:
related: six-sigma-explained, process-capability-explained, cp-cpk-pp-ppk, normal-distribution-explained, capability-binomial
updated: 2026-12-02
---

**PPM is the number of defective parts per million, DPMO is the number of defects per million opportunities for a defect, and the sigma level translates either one into the number of standard deviations that fit between the process mean and the nearest specification limit.** By the convention used in Six Sigma, the sigma level assumes the process mean will drift by 1.5 standard deviations over time. That is why a "six sigma" process is quoted as 3.4 defects per million opportunities, even though a perfectly centered process with limits at ±6σ would produce only about 0.002 per million. This article explains each measure and gives a conversion table computed from the normal distribution.

## In plain words

Quality is often reported as a count per million: defective parts per million, or defects per million chances for a defect, which matters when one board has hundreds of places to go wrong. A third way to say the same thing is a level: how many spreads of the process, measured as the typical distance of a part from the average, fit between the average and the nearest limit, much like counting how many car widths fit between a car and the edge of the road. This article shows how to move between the three and why the usual tables assume the process will drift a little over time.

## PPM: defective parts per million

PPM counts **units** that fail, scaled to a million:

```formula
PPM = (defective units / units inspected) × 1,000,000
```

If 18 of 12,000 brackets fail the final check, PPM = 18 / 12,000 × 1,000,000 = 1,500. PPM is what most customers track on a supplier scorecard, and it is what a [capability analysis](learn:process-capability-explained) estimates from the fitted distribution.

## DPU, DPO and DPMO: defects and opportunities

Complex products can have several defects on one unit. A circuit board can have a missing component, a solder bridge and a wrong part all at once. Counting defects rather than defective units uses three related measures:

- **DPU**, defects per unit: total defects divided by units inspected.
- **DPO**, defects per opportunity: total defects divided by (units × opportunities per unit).
- **DPMO**, defects per million opportunities: DPO × 1,000,000.

```formula
DPMO = defects / (units × opportunities per unit) × 1,000,000
```

An **opportunity** is a place where a defect that matters to the customer could occur and that you actually check: each solder joint, each component placement, each field on an invoice. Opportunities let you compare a simple part with a complex one, but only if they are counted honestly. Inflating the number of opportunities (counting every surface as a place for a scratch, say) makes DPMO look better without any change in the process.

## Sigma level (Z)

For a normal process, the sigma level is the distance from the mean to the specification limit measured in standard deviations, often written Z:

```formula
Z = (USL − x̄) / σ
```

With limits on both sides, use the nearest one, or convert the total fraction defective into an equivalent one-sided Z, sometimes called **Z.bench**. A process with the nearest limit 3σ away has Z = 3, which is the same as Cpk = 1.00. In general Z = 3 × Cpk.

To go from a fraction defective p to a sigma level, you invert the normal distribution: Z = Φ⁻¹(1 − p), where Φ⁻¹ is the inverse standard normal cumulative distribution function.

## The 1.5σ shift and why six sigma means 3.4 DPMO

The Six Sigma method, developed at Motorola in the 1980s, adds a convention: over the long term, a process mean is assumed to drift by up to 1.5 standard deviations from where it was in a short-term study. So a process whose short-term data put the nearest limit 6σ away is assumed to deliver, in the long run, a mean only 4.5σ from that limit:

```formula
long-term defect rate = Φ(−(Z_short-term − 1.5))
6σ process: Φ(−4.5) = 0.0000034 = 3.4 DPMO
```

Only the tail nearer the shifted mean counts in this convention; the far tail is negligible from about 3σ upward.

The shift is a rule of thumb, not a law. Some processes drift more, others hardly at all, and the 1.5 figure has been debated since it was introduced. What matters in practice is to say which convention you use: a sigma level quoted "with the 1.5σ shift" and one computed directly from long-term data are not the same number.

## Conversion table

The table uses the standard normal distribution. The second and third columns follow the Six Sigma convention (1.5σ shift, nearer tail only). The last column is the centered process with limits at ±Z, both tails, no shift.

| Sigma level (Z) | DPMO with 1.5σ shift | Yield with shift | PPM, centered, no shift |
| --- | --- | --- | --- |
| 1.0 | 691,462 | 30.85% | 317,311 |
| 1.5 | 500,000 | 50.00% | 133,614 |
| 2.0 | 308,538 | 69.15% | 45,500 |
| 2.5 | 158,655 | 84.13% | 12,419 |
| 3.0 | 66,807 | 93.32% | 2,700 |
| 3.5 | 22,750 | 97.72% | 465 |
| 4.0 | 6,210 | 99.38% | 63 |
| 4.5 | 1,350 | 99.865% | 6.8 |
| 5.0 | 233 | 99.977% | 0.57 |
| 5.5 | 32 | 99.9968% | 0.038 |
| 6.0 | 3.4 | 99.99966% | 0.002 |

```chart
{"type": "bar", "title": "DPMO at each sigma level, with the 1.5 sigma shift", "categories": ["2σ", "3σ", "4σ", "5σ", "6σ"], "values": [308538, 66807, 6210, 233, 3.4], "yLabel": "Defects per million opportunities"}
```

Two things stand out. Each extra sigma cuts the defect rate by a large and growing factor, which is why moving from 3σ to 4σ is often achievable and moving from 5σ to 6σ is hard. And the two conventions give very different numbers at the same sigma level: 3σ means 66,807 DPMO with the shift but 2,700 PPM without it. Always check which one a figure uses.

## Worked example: circuit board assembly

A line builds 1,200 control boards in a week. Each board has 40 opportunities checked by automated optical inspection and test (component placements and solder joints that matter). The inspection records 57 defects, found on 52 boards; a few boards had more than one.

- **DPU** = 57 / 1,200 = **0.0475** defects per board.
- **DPO** = 57 / (1,200 × 40) = 57 / 48,000 = **0.0011875**.
- **DPMO** = 0.0011875 × 1,000,000 = **1,187.5**.
- **Sigma level**, with the shift: Z = Φ⁻¹(1 − 0.0011875) + 1.5 = 3.04 + 1.5 = **4.54**.

Now look at the same week from the customer's side:

- **PPM defective** = 52 / 1,200 × 1,000,000 = **43,333**: about 4.3% of boards needed repair.
- **First-pass yield** = 1,148 / 1,200 = **95.7%**. The Poisson model, which estimates the fraction of units with no defects as e^(−DPU), gives e^(−0.0475) = 95.4%, close to the observed value.
- The equivalent sigma level for 43,333 PPM, with the shift, is Φ⁻¹(1 − 0.04333) + 1.5 = **3.21**.

The same week is "4.5 sigma" counted per opportunity and "3.2 sigma" counted per board. Neither is wrong; they answer different questions. DPMO compares processes of different complexity; PPM and yield tell you how many boards need rework. Report the one that fits the decision, and say which it is.

## Sigma level and capability indices

For a normal, stable process with the mean x̄ and short-term σ:

- Z_short-term = 3 × Cpk.
- Z_long-term = 3 × Ppk, computed with the overall standard deviation.
- Under the 1.5σ convention, a sigma level of 6 corresponds to Cp = 2.00 and a long-term Cpk of 1.5 (6σ − 1.5σ = 4.5σ = 3 × 1.5).

The [Cp, Cpk, Pp and Ppk](learn:cp-cpk-pp-ppk) article explains the difference between short-term and long-term standard deviations, which is what the 1.5σ shift tries to approximate when you only have short-term data.

## Common mistakes

- **Mixing conventions.** Comparing a sigma level computed with the shift against one computed without it.
- **Counting opportunities generously.** Doubling the opportunities halves the DPMO and raises the sigma level without any real improvement.
- **Applying normal-based tables to skewed data.** For nonnormal data, compute the fraction defective from the right distribution or from the counts, then convert.
- **Quoting a sigma level from a handful of defects.** Three defects in 10,000 units gives an estimate with a very wide confidence interval; report the counts too.

## Frequently asked questions

### Why is six sigma 3.4 defects per million and not 0.002?

Because the Six Sigma convention assumes the process mean drifts 1.5σ over the long term. With the nearest limit then 4.5σ away, the tail beyond it is 3.4 per million. A centered process with limits at ±6σ and no drift would give about 0.002 per million, counting both tails.

### What is the difference between PPM and DPMO?

PPM counts defective units per million units. DPMO counts defects per million opportunities, where each unit has several opportunities. A unit with three defects adds one to the PPM count and three to the DPMO count.

### How do I convert Cpk to a sigma level?

Multiply by 3 for the short-term Z: a Cpk of 1.33 is Z = 4. Under the Six Sigma convention, that short-term Z is the sigma level, and the expected long-term defect rate is Φ(−(Z − 1.5)), about 6,210 DPMO for Z = 4.

### Is a 3 sigma process good enough?

It depends on the cost of a defect and on how many steps the product goes through. With the shift convention, 3σ means about 6.7% defective per opportunity, which compounds quickly over many opportunities or process steps. For a single, non-critical characteristic of a centered stable process, 3σ means about 0.27% outside the limits.
