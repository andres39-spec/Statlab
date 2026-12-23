---
title: VDA 5 study: measurement uncertainty and capability ratios
description: How a VDA 5 study builds an uncertainty budget for a measurement process and compares the expanded uncertainty with the tolerance as Q_MS and Q_MP.
slug: vda-5-study
category: msa
tools: stat.quality.gage.vda-5
related: type-1-gage-study, gage-linearity-and-bias, gage-rr-crossed, measurement-system-analysis-explained, chunky-data-check
updated: 2026-12-02
---

A **VDA 5 study** judges a measurement process by its **measurement uncertainty**, following volume 5 of the German automotive industry association's (VDA) quality series, "Capability of Measurement Processes". Instead of comparing a gauge's spread with the process variation, it lists every source of uncertainty, from the reference standard's calibration to temperature, combines them into one expanded uncertainty U, and compares 2U with the tolerance. The same approach appears in ISO 22514-7 and rests on the general rules for expressing uncertainty in the GUM (the Guide to the Expression of Uncertainty in Measurement). This article gives the idea at a high level; the standard itself defines which components to include and how to assess each one.

## In plain words

Every measurement carries some doubt: the reference it was set against, the gauge's own scatter, the person, the temperature, the part's shape. A VDA 5 study lists every source of doubt, adds them up into one overall uncertainty, and compares it with the tolerance, like a budget that shows where every dollar of doubt goes. The smaller the share of the tolerance the doubt uses, the more you can trust a pass or fail decision.

## When to use it

- A customer, typically in the automotive supply chain, asks for measurement capability according to VDA 5 or ISO 22514-7.
- You need to know the uncertainty of a measured value, for example to decide whether a part near a limit conforms.
- Influences such as temperature, part form or fixturing matter, and a gage R&R study would not capture them.
- You want one framework that uses results you already have, such as a [type 1 gage study](learn:type-1-gage-study), a linearity study and a gage R&R, as inputs.

## How it works

The study has two stages.

**1. The measurement system (MS).** Using a reference standard, you assess the gauge's own contributions: calibration uncertainty of the reference, resolution, repeatability on the reference, bias and linearity.

**2. The measurement process (MP).** You add what happens in real use: repeatability on production parts, differences between operators or fixtures, interactions, temperature, the parts' own form deviations, and stability over time.

Each component becomes a **standard uncertainty** u, in measurement units:

- **From repeated readings** (evaluated statistically): the standard deviation, such as s from a type 1 study.
- **From a calibration certificate:** the stated expanded uncertainty divided by its coverage factor, usually U/2.
- **From known limits** with no preferred value inside them, such as bias or a temperature range: the half-width a divided by √3 (a rectangular distribution).
- **Resolution:** u_RE = RE/√12, the same rule for a step of width RE.

The components are combined as the square root of the sum of squares. Resolution and repeatability overlap, since both show in the scatter of repeat readings, so only the larger of the two is used. Then:

```formula
u = √(u₁² + u₂² + … + u_k²)
U = k × u,   k = 2
Q_MS = 2 × U_MS / TOL × 100%
Q_MP = 2 × U_MP / TOL × 100%
```

The coverage factor k = 2 gives roughly 95% coverage. Commonly cited maximum values are 15% for Q_MS and 30% for Q_MP, and a resolution of no more than 5% of the tolerance; check the edition of the standard and your customer's requirements, since limits can be set differently for each characteristic.

## Example

A shaft diameter of 20.000 ± 0.020 mm (TOL = 40 µm) is measured with a digital micrometer that reads in 1 µm steps (2.5% of the tolerance).

**Measurement system.** The setting standard has a calibration uncertainty of 0.8 µm (k = 2). A type 1 study on that standard gives s = 0.9 µm and a bias of 0.6 µm.

| Component | How it is assessed | u (µm) |
| --- | --- | --- |
| Reference calibration | 0.8/2 | 0.400 |
| Resolution | 1/√12 | 0.289 |
| Repeatability on the reference | s | 0.900 |
| Bias | 0.6/√3 | 0.346 |

Resolution (0.289) is smaller than repeatability (0.900), so only repeatability enters:

- u_MS = √(0.400² + 0.900² + 0.346²) = 1.044 µm; U_MS = 2 × 1.044 = 2.09 µm.
- Q_MS = 2 × 2.09/40 = **10.4%**, below the common 15% limit.

**Measurement process.** A gage R&R with production shafts gives a repeatability of 1.1 µm and an operator component of 0.7 µm. Part and micrometer may differ by up to ±2 K, which for steel (11.5 × 10⁻⁶ per K) over 20 mm is a half-width of 0.46 µm. The shafts' out-of-roundness gives a half-width of 0.6 µm.

| Component | u (µm) | Share of u_MP² |
| --- | --- | --- |
| Repeatability on parts (larger than on the reference) | 1.100 | 55.7% |
| Operators | 0.700 | 22.6% |
| Reference calibration | 0.400 | 7.4% |
| Bias | 0.346 | 5.5% |
| Part form (0.6/√3) | 0.346 | 5.5% |
| Temperature (0.46/√3) | 0.266 | 3.2% |

- u_MP = 1.473 µm; U_MP = 2.95 µm.
- Q_MP = 2 × 2.95/40 = **14.7%**, below the common 30% limit.

Stat › Quality Tools › Gage study › VDA 5 study takes the budget's rows as they are and prints u_MS = 1.044 µm, Q_MS = 10.4%, u_MP = 1.473 µm and Q_MP = 14.7%, with each component's share of u_MP² as in the table above, and the conformance zone from 19.9829 to 20.0171 mm.

```chart
{"type": "pareto", "title": "Uncertainty budget: share of the measurement process variance by component", "categories": ["Repeatability", "Operators", "Reference calibration", "Bias", "Part form", "Temperature"], "counts": [55.7, 22.6, 7.4, 5.5, 5.5, 3.2], "yLabel": "Share of u² (%)"}
```

## How to read the results

### In plain words

Both stages pass: the micrometer alone uses about 10% of the tolerance against a usual limit of 15%, and the whole measuring process, with real shafts, people and temperature, about 15% against a limit of 30%. The budget shows where to act: the micrometer's scatter on real parts and the differences between operators make up nearly 80% of the doubt, so a fixture or a set measuring force would help more than a better reference. To guard decisions at the limits, accept a shaft only if it measures at least the uncertainty inside each limit, here between 19.9829 and 20.0171 mm.

### The details

- **Both stages pass.** The micrometer itself uses about 10% of the tolerance, and the full process about 15%.
- **The budget shows where to act.** Repeatability on parts and operator differences make up nearly 80% of the variance. A fixture or a defined measuring force would help more than a better reference standard.
- **U also guards the decision at the limits.** A common rule, from ISO 14253-1, is to accept a part only if its measured value lies at least U_MP inside each limit: here between 19.9829 and 20.0171 mm, which leaves about 85% of the tolerance as the conformance zone.
- **Small components still count.** Temperature looks minor here because the part is short and made of the same material as the micrometer frame; for long aluminum parts it can dominate.

## Common mistakes

- **Leaving out components that were not measured.** A missing component makes U look better than it is. If a source exists, estimate it, even roughly with a rectangular distribution.
- **Adding resolution and repeatability.** They describe the same scatter; use the larger.
- **Using U_MS when the decision needs U_MP.** The gauge's uncertainty alone ignores operators, parts and the environment.
- **Comparing Q values with %Tolerance from a gage R&R.** Q uses 2U, roughly 4 standard uncertainties, while %Tolerance uses 6σ of the gage R&R. The numbers are on different scales.

## Frequently asked questions

### How is a VDA 5 study different from a gage R&R?

A gage R&R splits the observed variation into repeatability, reproducibility and parts. A VDA 5 study builds an uncertainty budget that also includes components a gage R&R cannot see, such as the reference's calibration, temperature and part form, and uses gage R&R results as some of its inputs.

### Why divide by √3?

When you only know that a value lies within ±a, with no value more likely than another, the standard deviation of that rectangular distribution is a/√3.

### Why is the resolution rule RE/√12?

A reading rounded to a step of RE can be off by up to RE/2 either way. That is a rectangular distribution with half-width RE/2, whose standard deviation is (RE/2)/√3 = RE/√12.

### Where do the 15% and 30% limits come from?

They are the values commonly cited from the standard for the measurement system and the measurement process. They are conventions, and a customer may set different limits.
