---
title: Gage R&R study (crossed): ANOVA method with a worked example
description: How a crossed gage R&R splits variation into repeatability, reproducibility and parts, with %Study Var, %Tolerance and ndc worked out by ANOVA.
slug: gage-rr-crossed
category: msa
tools: stat.quality.gage.crossed
related: measurement-system-analysis-explained, gage-study-worksheet, gage-run-chart, gage-rr-nested, emp-crossed, gage-rr-expanded
updated: 2026-12-02
---

A **crossed gage R&R study** measures how much of the variation you see comes from the measurement system rather than from the parts. Several operators each measure the same parts several times, in random order. The analysis splits the variation into **repeatability** (the gage measuring the same part again), **reproducibility** (differences between operators) and **part-to-part** variation, and compares the measurement error with the total variation and with the tolerance. "Crossed" means every operator measures every part.

## In plain words

When parts look different, you want to know whether they really are, or whether the measuring is adding noise. In this study several operators each measure the same parts several times, in random order. The analysis splits the variation you see into three shares: the gauge not repeating itself, the operators reading differently from each other, and real differences between parts. A good measurement system leaves almost all the variation to the parts.

## When to use it

- Before a capability study, a control chart or an experiment, to make sure the gage can see the differences you care about.
- When a new gage, fixture, method or operator group goes into use, and periodically afterward.
- When the measurement is not destructive, so each part can be measured again. For destructive tests, use a [nested gage R&R](learn:gage-rr-nested).
- A typical study uses 10 parts, 3 operators and 2 or 3 trials, set up with a [gage study worksheet](learn:gage-study-worksheet).

## How it works

**ANOVA method.** Fit a two-way analysis of variance with parts, operators and their interaction. With p parts, o operators and r trials, the mean squares give the variance components:

```formula
σ²_repeatability = MS_error
σ²_part×operator = (MS_PO − MS_error) / r
σ²_operator = (MS_operator − MS_PO) / (p·r)
σ²_part = (MS_part − MS_PO) / (o·r)
```

Negative estimates are set to 0. If the interaction is not significant, it is commonly pooled into the error term and the model is refit without it (a cutoff of α = 0.05 is common). Reproducibility is σ²_operator + σ²_part×operator, and total gage R&R is repeatability plus reproducibility.

**Xbar-R method.** The older hand method estimates repeatability as R̄/d₂* from the ranges of each operator's trials on each part, reproducibility from the range of the operator averages, and part variation from the range of the part averages. d₂* is the constant the automotive MSA reference manual tabulates for a given number of ranges, a little larger than d₂ when there are few of them. It cannot estimate the interaction, so the ANOVA method is preferred.

**The summary measures:**

- **%Contribution**: each variance component as a percentage of the total variance. These add up to 100%.
- **%Study Var**: each standard deviation as a percentage of the total standard deviation (equivalently 6σ over 6σ_total). These do not add up to 100%.
- **%Tolerance**: 6σ_GRR as a percentage of USL − LSL. Older references use 5.15σ instead of 6σ.
- **Number of distinct categories**: how many groups of parts the gage can reliably tell apart.

```formula
ndc = floor(1.41 × σ_part / σ_GRR)
```

Common guidelines, from the automotive MSA reference manual, say a gage R&R under 10% of study variation or tolerance is acceptable, 10% to 30% may be acceptable depending on the application and cost, and over 30% is not acceptable; ndc should be 5 or more. They are guidelines, not laws.

## Example

A machining cell turns shafts to 25.00 ± 0.15 mm, measured with a digital micrometer (resolution 0.001 mm). Six shafts that span the process range are each measured twice by three operators, in random order. (A full study would use 10 shafts; six keep the table short.)

| Shaft | A, trial 1 | A, trial 2 | B, trial 1 | B, trial 2 | C, trial 1 | C, trial 2 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 24.929 | 24.934 | 24.952 | 24.951 | 24.945 | 24.945 |
| 2 | 24.992 | 24.972 | 24.982 | 24.997 | 24.980 | 24.980 |
| 3 | 24.997 | 24.990 | 25.008 | 25.008 | 24.990 | 24.993 |
| 4 | 25.011 | 25.005 | 25.015 | 25.016 | 25.006 | 25.003 |
| 5 | 25.041 | 25.042 | 25.046 | 25.039 | 25.040 | 25.033 |
| 6 | 25.067 | 25.055 | 25.076 | 25.070 | 25.053 | 25.059 |

The operator averages are A 25.0029, B 25.0133 and C 25.0023 mm. The two-way ANOVA with interaction:

| Source | DF | SS | MS | F | P |
| --- | --- | --- | --- | --- | --- |
| Shaft | 5 | 0.054224 | 0.0108448 | 280.35 | < 0.001 |
| Operator | 2 | 0.000927 | 0.0004636 | 11.98 | 0.002 |
| Shaft × Operator | 10 | 0.000387 | 0.0000387 | 1.30 | 0.301 |
| Repeatability | 18 | 0.000535 | 0.0000297 | | |
| Total | 35 | 0.056073 | | | |

The interaction (p = 0.301) is not significant, so it is pooled with repeatability: 28 degrees of freedom and MS = 0.0000329. Then σ²_operator = (0.0004636 − 0.0000329)/(6 × 2) = 0.0000359 and σ²_shaft = (0.0108448 − 0.0000329)/(3 × 2) = 0.0018020.

| Source | Variance | %Contribution | StdDev | %Study Var | %Tolerance |
| --- | --- | --- | --- | --- | --- |
| Total gage R&R | 0.0000688 | 3.68 | 0.00830 | 19.18 | 16.59 |
| Repeatability | 0.0000329 | 1.76 | 0.00574 | 13.27 | 11.48 |
| Reproducibility | 0.0000359 | 1.92 | 0.00599 | 13.85 | 11.98 |
| Part-to-part | 0.0018020 | 96.32 | 0.04245 | 98.14 | 84.90 |
| Total variation | 0.0018708 | 100.00 | 0.04325 | 100.00 | 86.51 |

ndc = floor(1.41 × 0.04245 / 0.00830) = floor(7.22) = 7.

```chart
{"type": "bar", "title": "Components of variation, % of study variation", "categories": ["Total gage R&R", "Repeatability", "Reproducibility", "Part-to-part"], "values": [19.18, 13.27, 13.85, 98.14], "yLabel": "% Study Var"}
```

For comparison, the Xbar-R method on the same data gives R̄ = 0.00556, repeatability σ = 0.00556/1.146 = 0.00485 (d₂* for 18 ranges of 2 readings), a gage R&R of 16.2% of study variation and 14.9% of tolerance, and ndc = 8. It differs from the ANOVA result mainly because ANOVA also folds the small interaction into the error.

## How to read the results

### In plain words

Measurement accounts for about 19% of the spread seen in this study and uses up about 17% of the tolerance, a middle zone where the micrometer is usable but worth improving. Half of the measurement problem is the operators: operator B reads about 0.01 mm higher than A and C, so check B's technique, such as how the ratchet is used and where on the shaft the reading is taken. The micrometer still tells the shafts apart into about 7 distinct groups, above the usual minimum of 5. One pair of readings on shaft 2 differs more than expected, so check that measurement before trusting the study.

### The details

- **The verdict is "marginal".** Gage R&R is 19.2% of study variation and 16.6% of tolerance, in the 10% to 30% band. The gage can be used for this tolerance, with improvement worth considering if it is used for SPC on a capable process.
- **Reproducibility is half the problem.** Operator B reads about 0.01 mm higher than A and C (operator p < 0.001 in the reduced model). Check B's technique: ratchet use, where on the shaft the reading is taken, temperature of the hands. Fixing that would leave mostly repeatability, about 13% of study variation.
- **ndc = 7 is acceptable.** The gage separates the shafts into about seven groups, above the minimum of 5.
- **Check the ranges too.** One operator's two readings on shaft 2 differ by 0.020 mm, above the range chart limit of 3.267 × R̄ = 0.018. Look at that measurement before trusting the study.

## Common mistakes

- **Choosing parts that are too alike.** If all parts come from one hour of production, part variation is small and %Study Var looks bad even for a good gage. Pick parts that span the process range, or judge the gage on %Tolerance.
- **Measuring in a fixed order.** Operators who remember their last reading are not measuring independently. Randomize the order and hide the part numbers.
- **Adding %Study Var values.** Repeatability 13.27% and reproducibility 13.85% do not add up to 19.18%; standard deviations add as squares. Use %Contribution to see shares.
- **Treating 30% as a pass mark for every purpose.** A gage that is adequate for sorting may be too coarse for SPC or for an experiment.

## Frequently asked questions

### What is the difference between %Study Var and %Tolerance?

%Study Var compares the gage with the variation of the parts in the study. %Tolerance compares it with the width of the specification. Use %Tolerance when the gage is used to accept or reject parts, and %Study Var when it is used to monitor or improve the process.

### Why 1.41 in the ndc formula?

It is √2, rounded. The formula estimates how many non-overlapping 97% confidence intervals of measurement error fit within the spread of the parts. It is a rule of thumb from the automotive MSA reference manual.

### Should I use the ANOVA or the Xbar-R method?

Use ANOVA. It uses the data more efficiently, gives the operator-by-part interaction and provides tests. The Xbar-R method remains useful for hand calculation.

### How many parts, operators and trials do I need?

Ten parts, three operators and two or three trials (60 to 90 measurements) is the common design. More parts improve the part-variation and ndc estimates the most.
