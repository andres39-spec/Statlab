---
title: Mixture design: simplex lattice and centroid, with an example
description: How mixture designs work when ingredients must add up to 100%: simplex lattice and simplex centroid designs, the Scheffé model and a worked blend example.
slug: mixture-design
category: doe
tools: stat.doe.mixture.create, stat.doe.mixture.analyze
related: doe-explained, optimal-design, response-surface-design, response-optimizer, factorial-design
updated: 2026-12-02
---

A **mixture design** is an experiment on a blend, where the response depends on the proportions of the ingredients and the proportions must add up to 1 (100%). Because raising one ingredient forces the others down, you cannot vary the components independently as in a [factorial design](learn:factorial-design). Mixture designs place the runs on a **simplex** (a triangle for three components) and fit models built for that constraint.

## In plain words

When you blend ingredients, such as three grades of rubber or the parts of a recipe, the shares must always add up to 100%: more of one means less of the others. A mixture design plans which blends to try, spread over all the possible recipes, and fits a model that respects that rule. It shows what each pure ingredient gives, which pairs work better together than either alone, and where the best blend lies.

## When to use it

- You formulate something from components: polymer blends, adhesives, paints, alloys, concrete, solder pastes, cleaning solutions, food recipes.
- The response depends on the ratios, not the total amount. (If the total amount also matters, it is a separate process factor.)
- You want to know whether two components blend linearly or show synergy or antagonism.
- You need the best blend, or the region of blends that meets several requirements at once.

## How it works

With q components x₁ to x_q, each between 0 and 1, and x₁ + … + x_q = 1:

- **Simplex lattice {q, m}:** every blend whose proportions are 0, 1/m, 2/m, …, 1. The {3, 2} lattice has the three pure components and the three 50:50 binary blends, 6 runs. The {3, 3} lattice has 10.
- **Simplex centroid:** the pure components, all 50:50 binary blends, all equal three-part blends, and so on up to the overall centroid. For three components that is 2³ − 1 = 7 runs.
- **Augmented designs** add interior check blends, such as (2/3, 1/6, 1/6), so that the model is supported away from the edges and a lack-of-fit test is possible.

Because the proportions add to 1, a model with an intercept is redundant. The standard choice is the **Scheffé quadratic model**, which has no intercept:

```formula
ŷ = b₁x₁ + b₂x₂ + b₃x₃ + b₁₂x₁x₂ + b₁₃x₁x₃ + b₂₃x₂x₃
```

Each bᵢ is the predicted response of pure component i. A binary term bᵢⱼ measures non-linear blending: at the 50:50 blend of i and j, the response differs from the straight-line average by bᵢⱼ/4. A positive bᵢⱼ means synergy; a negative one, antagonism. A special cubic model adds b₁₂₃x₁x₂x₃, which needs a blend with all three components, such as the centroid.

When components have lower or upper limits (for example, a binder between 5% and 15%), the feasible region is no longer the full simplex. Then use pseudo-components for lower bounds, or let an [optimal design](learn:optimal-design) pick the runs from the constrained region.

## Example

A compounder blends three grades of thermoplastic elastomer, A, B and C, for an extruded door seal. The response is elongation at break (%). The team runs an augmented {3, 2} lattice: the 6 lattice blends, the centroid and three interior check blends, 10 runs in random order.

| Blend | A | B | C | Elongation (%) |
| --- | --- | --- | --- | --- |
| 1 | 1 | 0 | 0 | 310 |
| 2 | 0 | 1 | 0 | 402 |
| 3 | 0 | 0 | 1 | 252 |
| 4 | 1/2 | 1/2 | 0 | 408 |
| 5 | 1/2 | 0 | 1/2 | 254 |
| 6 | 0 | 1/2 | 1/2 | 344 |
| 7 | 1/3 | 1/3 | 1/3 | 339 |
| 8 | 2/3 | 1/6 | 1/6 | 341 |
| 9 | 1/6 | 2/3 | 1/6 | 398 |
| 10 | 1/6 | 1/6 | 2/3 | 303 |

The least-squares fit of the Scheffé quadratic model is:

```formula
ŷ = 310.8 A + 401.8 B + 253.6 C + 221.4 AB − 91.2 AC + 82.8 BC
```

R² is 0.990, and the residual standard deviation is 8.6 points of elongation on 4 degrees of freedom. The standard error of each binary coefficient is 38.1, so the t-values are 5.82 for AB, −2.40 for AC and 2.18 for BC, against t₀.₉₇₅,₄ = 2.776. Only the A-B synergy is clearly established.

```chart
{"type": "lines", "title": "Elongation along the A-B edge (no C)", "x": ["0", "20", "40", "50", "60", "80", "100"], "series": [{"name": "Fitted model", "y": [401.8, 419.1, 418.6, 411.7, 400.4, 364.5, 310.8]}, {"name": "Straight-line blending", "y": [401.8, 383.6, 365.4, 356.3, 347.2, 329.0, 310.8]}], "xLabel": "Share of A in an A-B blend (%)", "yLabel": "Elongation at break (%)"}
```

## How to read the results

### In plain words

On its own, grade B stretches the most, about 402%, and grade C the least, about 254%. Grades A and B work better together than apart: a half-and-half blend stretches about 55 points more than the plain average of the two. The best blend found is about 29% A and 71% B with no C, at about 421%, and anywhere from 20% to 40% A stays above 418%, which leaves room to save money if B is the costly grade. The pairs involving C are not clearly settled with this few runs, but they do not change the best region. Confirm the chosen blend with new batches before releasing it.

### The details

- **Pure components first.** B alone gives the highest elongation (about 402%), C the lowest (about 254%).
- **Then the blending terms.** The AB coefficient of 221 means the 50:50 A-B blend runs 221/4 = 55 points above the straight-line average of A and B. The chart shows that bulge.
- **The best blend is not a pure component.** Searching the fitted surface gives a maximum of about 421% near 29% A, 71% B and no C. If B is the most expensive grade, the flat top between 20% and 40% A is worth knowing: the prediction stays above 418% there.
- **Treat the weak terms with care.** AC and BC are not significant with only 4 degrees of freedom. More runs near those edges would settle them, but they do not change the best region.
- **Confirm the chosen blend** with new batches before releasing the formulation.

## Common mistakes

- **Running a factorial on ingredients.** Changing "A high, B high" is impossible if they must add to 100%, and treating a filler as an independent factor hides the fact that something else went down.
- **Fitting an intercept.** With proportions that sum to 1, an intercept is collinear with the linear terms. Use the Scheffé form.
- **Reading bᵢ as a slope.** In a mixture model, bᵢ is the predicted response at the pure component, not the effect of adding more of it.
- **Only edge points.** A plain lattice has all runs on the boundary except the centroid; add interior blends to check the model inside the triangle.
- **Ignoring constraints.** If a component must stay between limits, design inside those limits instead of testing blends you could never use.

## Frequently asked questions

### What is the difference between a simplex lattice and a simplex centroid design?

A lattice uses an even grid of proportions (0, 1/m, …, 1) and supports polynomials up to degree m. A centroid design uses the pure components and the equal-part blends of every subset, which suits the special cubic model.

### How many runs do I need?

At least as many distinct blends as model terms (6 for a quadratic in three components), plus a few interior check blends and replicates to estimate error. Ten to fourteen runs is common for three components.

### Can I include process variables such as temperature?

Yes, by crossing the mixture design with a factorial in the process variables or by building a combined optimal design. Run counts grow quickly, so keep the number of process variables small.

### Why do the coefficients look so large?

Binary coefficients are multiplied by xᵢxⱼ, which is at most 0.25. A coefficient of 221 is therefore a 55-point effect at its largest.
