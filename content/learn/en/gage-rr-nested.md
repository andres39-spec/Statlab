---
title: Nested gage R&R: measurement study for destructive tests
description: How a nested gage R&R evaluates a measurement system when each part can be tested only once, with a worked tensile test example and how to read it.
slug: gage-rr-nested
category: msa
tools: stat.quality.gage.nested
related: gage-rr-crossed, gage-study-worksheet, measurement-system-analysis-explained, gage-rr-expanded, type-1-gage-study
updated: 2026-12-02
---

A **nested gage R&R study** evaluates a measurement system when the same part cannot be measured twice, as in destructive tests (tensile, peel, burst, chemical assay) or when the item changes during the test. Each operator tests a different set of parts, so parts are "nested" within operators. To estimate repeatability, each part is replaced by a small batch of specimens assumed to be identical, such as neighboring pieces cut from one coil. The analysis then splits the variation into repeatability, reproducibility and part-to-part, as a [crossed gage R&R](learn:gage-rr-crossed) does.

## In plain words

Some tests destroy the part, like pulling a wire until it breaks, so no one can measure the same piece twice. The nested study gets around this by cutting a few pieces side by side from the same source, assumed to be alike, and giving each operator their own sources. It then splits the variation in the results into the test not repeating itself, the operators differing, and real differences between sources. Because the "repeats" are really neighboring pieces, some real variation in the material ends up counted as test error.

## When to use it

- The test destroys or changes the item: tensile and pull tests, hardness at one spot, burst pressure, titration of a sample.
- You can make several specimens that are as alike as possible from one source: one coil, one sheet, one mixing batch, one molded shot.
- Each operator gets his or her own sources, because there is not enough material from one source for all operators.
- If each operator could test specimens from the same sources, the design would be crossed instead; that is usually better, because it separates operator differences from source differences more cleanly.

## How it works

The model has operators, parts within operators and repeat specimens within parts:

```formula
yᵢⱼₖ = μ + Oᵢ + Pⱼ₍ᵢ₎ + eₖ₍ᵢⱼ₎
```

With o operators, p parts per operator and r specimens per part, a nested ANOVA gives three mean squares. The variance components are:

```formula
σ²_repeatability = MS_error
σ²_part = (MS_part(operator) − MS_error) / r
σ²_operator = (MS_operator − MS_part(operator)) / (p·r)
```

Negative estimates are set to zero. Note the F test for operators: it divides MS_operator by MS_part(operator), not by MS_error, because operators are compared through different parts. There is no operator-by-part interaction, since no part is seen by two operators.

Gage R&R is σ²_repeatability + σ²_operator, and the summary measures (%Contribution, %Study Var, %Tolerance, number of distinct categories) are computed exactly as in a crossed study.

The key assumption is that the specimens from one part are identical. Any real difference between them, such as variation along a coil, is counted as repeatability, so a nested study tends to make the measurement system look worse than it is.

## Example

A wire mill tests the tensile strength of aluminum wire; the specification is 160 to 200 MPa. A test breaks the specimen, so for the study 15 coils are taken from production, and two specimens are cut next to each other from each coil. Three lab technicians each test five coils:

| Technician | Coil | Specimen 1 | Specimen 2 |
| --- | --- | --- | --- |
| A | 1 | 180.6 | 181.6 |
| A | 2 | 176.9 | 178.1 |
| A | 3 | 176.9 | 179.7 |
| A | 4 | 170.5 | 170.8 |
| A | 5 | 187.9 | 185.6 |
| B | 6 | 187.3 | 189.4 |
| B | 7 | 177.6 | 177.4 |
| B | 8 | 182.2 | 185.9 |
| B | 9 | 182.8 | 184.4 |
| B | 10 | 180.4 | 179.6 |
| C | 11 | 183.4 | 182.6 |
| C | 12 | 179.1 | 176.0 |
| C | 13 | 177.0 | 178.1 |
| C | 14 | 178.7 | 174.6 |
| C | 15 | 179.1 | 179.9 |

```chart
{"type": "boxplot", "title": "Tensile strength by technician", "groups": [{"name": "A", "values": [180.6, 181.6, 176.9, 178.1, 176.9, 179.7, 170.5, 170.8, 187.9, 185.6]}, {"name": "B", "values": [187.3, 189.4, 177.6, 177.4, 182.2, 185.9, 182.8, 184.4, 180.4, 179.6]}, {"name": "C", "values": [183.4, 182.6, 179.1, 176.0, 177.0, 178.1, 178.7, 174.6, 179.1, 179.9]}], "yLabel": "Tensile strength (MPa)"}
```

The technician averages are A 178.86, B 182.70 and C 178.85 MPa. The nested ANOVA:

| Source | DF | SS | MS | F | P |
| --- | --- | --- | --- | --- | --- |
| Technician | 2 | 98.561 | 49.280 | 1.28 | 0.314 |
| Coil (technician) | 12 | 463.174 | 38.598 | 17.57 | < 0.001 |
| Repeatability | 15 | 32.955 | 2.197 | | |
| Total | 29 | 594.690 | | | |

Variance components: σ²_repeatability = 2.197; σ²_technician = (49.280 − 38.598)/(5 × 2) = 1.068; σ²_coil = (38.598 − 2.197)/2 = 18.200.

| Source | Variance | %Contribution | StdDev | %Study Var | %Tolerance |
| --- | --- | --- | --- | --- | --- |
| Total gage R&R | 3.265 | 15.21 | 1.807 | 39.00 | 27.11 |
| Repeatability | 2.197 | 10.23 | 1.482 | 31.99 | 22.23 |
| Reproducibility | 1.068 | 4.98 | 1.034 | 22.31 | 15.50 |
| Coil-to-coil | 18.200 | 84.79 | 4.266 | 92.08 | 63.99 |
| Total variation | 21.466 | 100.00 | 4.633 | 100.00 | 69.50 |

ndc = floor(1.41 × 4.266 / 1.807) = floor(3.33) = 3.

## How to read the results

### In plain words

Against the 40 MPa tolerance, the test uses up about 27% of it, which is marginal but usable. Against the process it is weak: it can sort coils into only about three groups, too few to follow small changes in coil strength. Most of the test's error comes from the two specimens of a coil disagreeing, by up to 4.1 MPa, and part of that may be real variation along the wire rather than the tester. Technician B reads about 3.8 MPa higher, but with only five coils each that could easily be the coils. Test a uniform reference material on the tensile tester to see how much of the scatter is the instrument.

### The details

- **Against the tolerance, the test is marginal.** Gage R&R is 27% of the 40 MPa tolerance, inside the 10% to 30% band of the common automotive guidelines.
- **Against the process, it is weak.** At 39% of study variation and ndc = 3, the test can sort coils into only about three groups. That limits its use for SPC on coil strength.
- **Repeatability is the bigger part, and it may not all be the test.** The two specimens from a coil differ by up to 4.1 MPa (coil 14). Some of that is real variation along the wire, which the nested design cannot separate from the tensile tester. A [Type 1 gage study](learn:type-1-gage-study) on a reference material, or specimens taken even closer together, would show how much belongs to the instrument.
- **Technician differences are not significant.** B's average is about 3.8 MPa higher, but with only five coils each, coil differences could explain that (p = 0.314). The estimate of 1.07 for σ²_technician is uncertain.

## Common mistakes

- **Using specimens that are not alike.** If the "identical" specimens come from opposite ends of a coil, repeatability absorbs real product variation and the study fails for the wrong reason.
- **Testing operators with F against the error term.** In a nested design that test is wrong; it would call coil differences operator differences.
- **Choosing a nested design when a crossed one is possible.** If enough material exists to give each operator specimens from the same sources, do so.
- **Reading %Study Var with very few parts per operator.** Five coils per operator give few degrees of freedom; all the components are rough.

## Frequently asked questions

### What does "nested" mean?

Each part belongs to one operator only. Part 6 is tested by B and never by A or C. In a crossed study, every operator tests every part.

### Why is there no interaction term?

An interaction would mean that an operator measures some parts differently from others. To see it, two operators must test the same parts. In a nested design they never do.

### How can I make a destructive test look as good as it really is?

Make the specimens within a part as alike as possible (adjacent cuts, the same mixing batch, the same shot), and add a separate check of the instrument on a stable reference material.

### Can I use the results for capability studies?

Yes, with care. The coil-to-coil standard deviation (4.27 MPa) estimates the product variation better than the total (4.63 MPa), which still includes the measurement error.
