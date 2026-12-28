---
title: MANOVA: multivariate analysis of variance and Wilks' lambda
description: How MANOVA tests several correlated responses at once, how to read Wilks' lambda and the other multivariate tests, and why it finds what separate ANOVAs miss.
slug: manova
category: anova
tools: stat.anova.manova
related: one-way-anova, general-linear-model, discriminant-analysis, principal-components, mixed-effects-model
updated: 2026-12-26
---

**MANOVA** (multivariate analysis of variance) compares group means on two or more responses at the same time. Instead of asking "do the grades differ in strength?" and then "do they differ in elongation?", it asks one question: do the grades differ in the pair (strength, elongation)? Because it uses the correlation between the responses, it can detect differences that no single-response ANOVA sees, and it controls the overall false-alarm rate with one test.

## In plain words

Sometimes groups differ not in any one property but in the balance between two. This test compares groups on two or more results at once, such as strength and stretch, and asks one question: do the groups differ in the pair? It is like judging a dish by taste and texture together: two dishes may score the same on each alone yet be clearly different in how the two combine. One combined test also keeps the overall risk of a false alarm in check.

## When to use it

- Each unit gives several related measurements: strength and elongation, length and width, two dimensions of the same feature, several properties of one batch.
- The responses are correlated, so separate tests double count shared information and miss differences in combinations.
- You want one overall test before looking at individual responses, so the chance of a false alarm stays at 5% rather than growing with each extra response.

For one response, use [one-way ANOVA](learn:one-way-anova) or the [general linear model](learn:general-linear-model). To find which combination of responses separates the groups and use it to classify new units, see [discriminant analysis](learn:discriminant-analysis). To summarize many correlated responses without groups, see [principal components](learn:principal-components).

## How it works

One-way ANOVA splits the variation of one response into between-group and within-group sums of squares. MANOVA does the same with matrices. With p responses and g groups, the **H** matrix (hypothesis) holds the between-group sums of squares and cross-products, and the **E** matrix (error) holds the within-group ones. The diagonals are the ordinary ANOVA sums of squares; the off-diagonals carry the correlations.

The most common test statistic is **Wilks' lambda**, the share of the generalized variance that the groups leave unexplained:

```formula
Λ = det(E) / det(E + H)
```

Λ is near 1 when the group means are equal and near 0 when they are far apart relative to the within-group scatter. For two responses there is an exact F test:

```formula
F = [(1 − √Λ) / √Λ] · (N − g − 1) / (g − 1),   with 2(g − 1) and 2(N − g − 1) degrees of freedom
```

Three other statistics come from the eigenvalues λᵢ of E⁻¹H: **Pillai's trace** V = Σ λᵢ/(1 + λᵢ), the **Hotelling–Lawley trace** U = Σ λᵢ, and **Roy's largest root** λ₁. Wilks' lambda is Π 1/(1 + λᵢ). With two groups all four give the same p-value; otherwise they differ a little. Pillai's trace is the most robust when the assumptions are shaky.

The assumptions are those of ANOVA extended to several responses: independent units, responses roughly multivariate normal within each group, and similar covariance matrices across groups. The within-group degrees of freedom (N − g) must exceed the number of responses, and in practice each group should have more units than responses.

## How to do it in StatLab

Put one row per part or batch, with one column per response and one column per factor. Choose **Stat › ANOVA › MANOVA**, pick 2 to 20 **Responses**, at least one column under **Factors** (text or numbers taken as groups, up to 50 levels each) and, if a measured quantity also moves the responses, the **Covariates**. **Terms** is **Main effects**, **Two-way interactions** or **Full factorial**, as in the general linear model. Rows with a missing value in any column used are left out.

For each term StatLab gives Wilks' lambda, the Lawley-Hotelling trace, Pillai's trace and Roy's largest root, each with its F, its degrees of freedom and whether that F is exact, and the numbers s, m and n behind them; the eigenvalues and eigenvectors of E⁻¹H, the combinations of the responses that set the levels apart; the H and E matrices and the partial correlations of the error; each response's own analysis of variance; and the fitted means, with every pair of a factor's levels compared by Hotelling's T² and Bonferroni's adjustment.

Three things differ from common quality software. When s = 2, only Wilks' F is exact, so StatLab calls the other two approximate. It gives Roy's root an F as well, which is an upper bound (its p-value is a lower bound), where others leave you to a chart. And it scales each eigenvector so that its combination has a standard deviation of 1 within the groups, as in the example below, where others scale it √ν times shorter (ν the error's degrees of freedom); the direction is the same.

## Example

A molder compares three grades of ABS for a snap-fit clip. Six tensile bars of each grade are molded in random order and tested for tensile strength (MPa) and elongation at break (%):

| Grade | Strength (MPa) | Elongation (%) |
| --- | --- | --- |
| A | 53.4, 49.9, 49.8, 54.2, 51.1, 53.8 | 19.4, 16.4, 15.6, 19.3, 17.1, 17.2 |
| B | 49.7, 52.5, 53.9, 51.8, 54.1, 54.9 | 13.9, 15.7, 18.0, 14.9, 17.0, 17.6 |
| C | 52.1, 48.5, 51.0, 51.8, 49.5, 51.9 | 17.2, 14.4, 19.3, 18.5, 17.9, 19.8 |

Values are listed in the same bar order, so the first bar of grade A had 53.4 MPa and 19.4%. The grade means are A (52.03, 17.50), B (52.82, 16.18) and C (50.80, 17.85). Within a grade, bars that are strong also stretch more: the pooled within-grade correlation is 0.81.

Separate one-way ANOVAs find nothing:

| Response | F (2, 15) | P |
| --- | --- | --- |
| Strength | 1.90 | 0.184 |
| Elongation | 1.59 | 0.236 |

The matrices are E = [[49.02, 37.58], [37.58, 43.64]] and H = [[12.40, −9.65], [−9.65, 9.27]]. MANOVA on both responses together:

| Test | Statistic | F | DF | P |
| --- | --- | --- | --- | --- |
| Wilks' lambda | 0.2944 | 5.90 | 4, 28 | 0.001 |
| Pillai's trace | 0.7145 | 4.17 | 4, 30 | 0.008 |
| Hotelling–Lawley trace | 2.3668 | 7.69 | 4, 26 | < 0.001 |

Roy's largest root is 2.354, and it carries 99.5% of the separation, so one combination of the responses does almost all the work. Scaled to a within-grade standard deviation of 1, that combination is 0.908·strength − 0.953·elongation, close to strength minus elongation.

```chart
{"type": "boxplot", "title": "Discriminant score by ABS grade", "groups": [{"name": "A", "values": [-0.74, -1.06, -0.39, 0.08, -0.64, 1.72]}, {"name": "B", "values": [1.14, 1.97, 1.05, 2.09, 2.18, 2.34]}, {"name": "C", "values": [0.18, -0.42, -2.82, -1.34, -2.85, -2.48]}], "yLabel": "Score (0.908·strength − 0.953·elongation, centered)"}
```

## How to read the results

### In plain words

Looked at one property at a time, the three grades seem the same in both strength and stretch. Looked at together, they clearly differ, with only about 1 chance in 1,000 of a difference this clear from luck alone. Within each grade, stronger bars also stretch more, so the balance between the two properties varies little within a grade, and against that small scatter the grades stand apart: grade B is a little stronger but stretches less than its strength would suggest, and grade C is the opposite. The clearest difference is between B and C. For a snap-fit clip that might crack during assembly, stretch matters most, so watch grade B's trade-off.

### The details

- **The grades differ, but not in either property alone.** Wilks' Λ = 0.294 (p = 0.001): the grades explain about 70% of the generalized variance of the pair, while each ANOVA alone sees nothing.
- **The difference lies in the balance of the two properties.** Grade B is a little stronger and less ductile than its strength would suggest; grade C is the opposite. Since strength and elongation rise together from bar to bar, the difference between them scatters little within a grade: its pooled standard deviation is 1.08, against 1.81 MPa for strength and 1.71% for elongation alone. Against that small scatter, the trade-off between grades stands out.
- **Follow up with pairwise tests.** Two-grade Hotelling T² tests with Bonferroni adjustment give B versus C p < 0.001, A versus B p = 0.053 and A versus C p = 0.24. The clearest contrast is B, the stiffer grade, against C, the more ductile one.
- **Do not reuse the score as a test.** The discriminant score is chosen to separate these 18 bars as well as possible, so its own ANOVA p-value is far too optimistic. The MANOVA tests above already account for that choice.
- **For the clip,** the decision depends on which property limits the design: a snap fit that cracks during assembly needs elongation, so grade B's trade-off is the one to watch.

## Common mistakes

- **Running only separate ANOVAs.** They miss differences in combinations, as here, and with many responses they inflate the false-alarm rate.
- **Adding responses that do not matter.** Every response costs degrees of freedom. Include the ones that answer the question.
- **Ignoring unequal covariance matrices with unequal group sizes.** The tests are fairly robust with equal group sizes; with unequal ones, check the group covariances and prefer Pillai's trace.
- **Stopping at the overall test.** A significant MANOVA says the groups differ somewhere. Look at the discriminant combination and pairwise tests to see where.
- **Too few units.** Each group needs more units than responses, and power falls quickly as responses are added.

## Frequently asked questions

### What does Wilks' lambda mean?

The share of the generalized variance of the responses that the groups do not explain. Values near 1 mean no group effect; values near 0 mean strong separation. Here Λ = 0.294.

### Which MANOVA test should I report?

Wilks' lambda is the most common. Pillai's trace is the most robust to unequal covariances and is a good default for unbalanced data. When they disagree, the data sit near the decision line.

### Why can MANOVA be significant when every ANOVA is not?

Because the groups can differ along a combination of responses in which the within-group scatter is small. Each ANOVA looks at one response with its full scatter and misses it.

### Is MANOVA the same as running a Bonferroni-adjusted ANOVA per response?

No. Bonferroni controls the false-alarm rate but still looks at one response at a time. MANOVA uses the correlations and tests combinations of responses.
