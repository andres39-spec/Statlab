---
title: Control chart constants: A₂, d₂, c₄, D₄ and more, n = 2 to 25
description: A table of the control chart constants A₂, A₃, c₄, B₃, B₄, d₂, d₃, D₃, D₄ and E₂ for subgroups of 2 to 25, what each one does and how it is calculated.
slug: control-chart-constants
category: reference
tools:
related: xbar-r-chart, xbar-s-chart, i-mr-chart, control-charts-explained, formulas, glossary
updated: 2026-12-03
---

**Control chart constants** turn the average range or standard deviation of your subgroups into control limits and estimates of σ. Each depends only on the subgroup size n, so they are tabulated once. The table below gives them to four decimals for n = 2 to 25, computed from the exact values StatLab uses; StatLab computes them for any size, so subgroups of unequal size are handled exactly.

## In plain words

Control charts, which plot values in time order, need a few fixed numbers, called constants, to turn the typical spread of small samples into warning lines. A sample of five parts shows a smaller range than the whole process really has, and the constants correct for that by an amount that depends only on how many parts are in each sample. So they are worked out once and kept in a table, which you read by your sample size.

## What each constant does

| Constant | Used for | Formula |
| --- | --- | --- |
| d₂ | σ from the average range | σ̂ = R̄ / d₂ |
| c₄ | σ from the average standard deviation | σ̂ = s̄ / c₄ |
| d₃ | The spread of the range | σ of R = d₃σ |
| A₂ | Xbar chart limits from R̄ | x̄̄ ± A₂R̄ |
| A₃ | Xbar chart limits from s̄ | x̄̄ ± A₃s̄ |
| D₃, D₄ | R chart limits | LCL = D₃R̄, UCL = D₄R̄ |
| B₃, B₄ | S chart limits | LCL = B₃s̄, UCL = B₄s̄ |
| E₂ | Individuals limits from moving ranges of n values | x̄ ± E₂MR̄ |

With moving ranges of two consecutive values, the usual I-MR chart, n = 2: E₂ = 2.6587 (often printed 2.66) and D₄ = 3.2665 (3.267).

## The table

```constants
{"from": 2, "to": 25}
```

A lower factor (B₃ or D₃) is 0 when the formula would give a negative number: a range or standard deviation cannot be negative, so the chart has no lower limit for those sizes.

## How they are calculated

Every constant comes from three numbers for samples of n values from a normal distribution:

- **d₂**, the average range in units of σ: the expected value of max − min for n standard normal values. It has no closed form; it is the integral of 1 − (1 − Φ(x))ⁿ − Φ(x)ⁿ over all x, where Φ is the standard normal cumulative distribution.
- **d₃**, the standard deviation of that range, from a double integral of the same kind.
- **c₄**, the average sample standard deviation in units of σ:

```formula
c₄ = √(2 / (n − 1)) × Γ(n / 2) / Γ((n − 1) / 2)
```

The others follow from these:

```formula
A₂ = 3 / (d₂√n)
A₃ = 3 / (c₄√n)
E₂ = 3 / d₂
D₃ = max(0, 1 − 3d₃/d₂)
D₄ = 1 + 3d₃/d₂
B₃ = max(0, 1 − 3√(1 − c₄²)/c₄)
B₄ = 1 + 3√(1 − c₄²)/c₄
```

StatLab's d₂ and d₃ come from numerical integration to 15 significant digits and are checked against high-precision values; the table agrees with published tables. A few printed tables differ by one in the last decimal where they derived one constant from others already rounded: D₄ for n = 3 is 2.5746, while 1 + 3(0.888)/1.693 gives 2.574.

## Example

A machining line measures 5 shafts every hour. Over 25 subgroups the grand mean is x̄̄ = 25.002 mm and the average range is R̄ = 0.012 mm. For n = 5, A₂ = 0.5768, D₄ = 2.1145 and d₂ = 2.3259:

- Xbar chart: 25.002 ± 0.5768 × 0.012, so the limits are 24.9951 mm and 25.0089 mm.
- R chart: the upper limit is 2.1145 × 0.012 = 0.0254 mm; D₃ = 0, so there is no lower limit.
- The short-term standard deviation is σ̂ = 0.012 / 2.3259 = 0.00516 mm.

## Frequently asked questions

### Why does StatLab not round the constants?

Rounded constants add small errors to the limits and to Cp and Cpk. StatLab uses the exact values, so its results match the formulas to many digits rather than to the three decimals of a printed table.

### What happens when subgroups have different sizes?

Each subgroup gets the constants for its own size: its limits widen or narrow with n, and σ is estimated by weighting the subgroups as described in the [formulas](learn:formulas#control-charts).

### Where do E₂ and the 2.66 for individuals charts come from?

E₂ = 3/d₂ for moving ranges of n values. For the usual moving range of two consecutive values, d₂ = 1.1284, so the individuals limits are x̄ ± 2.66 MR̄.
