---
title: Principal component analysis (PCA) explained, with an example
description: What principal components are, how PCA finds them from the correlation matrix, and how to read eigenvalues, loadings and scores, with a resin quality example.
slug: principal-components
category: multivariate
tools: stat.multivariate.principal-components
related: factor-analysis, cluster-variables, matrix-plot, t-squared-chart, correlation
updated: 2026-12-02
---

**Principal component analysis** (PCA) replaces a set of correlated variables with a few new variables, the principal components, that are uncorrelated and capture most of the variation. Each component is a weighted sum of the original variables. When five quality tests on a material all move together because of one or two underlying causes, PCA shows those causes as one or two components, so you can watch two numbers instead of five.

## In plain words

When you track many measurements that tend to rise and fall together, such as five lab tests on each lot of material, they often reflect just one or two hidden causes. Principal components find those few underlying directions and turn the many measurements into a couple of summary scores, much as height and build summarize most of what a tailor measures. You can then watch two numbers instead of five and spot the lots that are unusual overall.

## When to use it

- You measure many correlated characteristics on each part, lot or batch and want to see the main patterns.
- You want to reduce many variables to a few before plotting, clustering or regression.
- You want to find unusual lots that look normal on each variable alone but odd in combination.
- You want inputs for a multivariate control chart, such as a [T² chart](learn:t-squared-chart) on component scores.

## How it works

1. **Standardize.** When the variables are in different units (g/10 min, MPa, %), PCA works on the correlation matrix R, which is the covariance matrix of the standardized variables. Use the covariance matrix only when all variables share the same unit and scale.
2. **Eigen-decomposition.** Solve R·v = λ·v. Each eigenvector v holds the coefficients of one component; its eigenvalue λ is the variance of that component. With p standardized variables, the eigenvalues sum to p.
3. **Proportion of variation.** Component k explains λₖ / p of the total variation.
4. **Scores.** Each observation gets a score on each component:

```formula
PCₖ = vₖ₁·z₁ + vₖ₂·z₂ + … + vₖₚ·zₚ
```

where z are the standardized values. The **loading** of a variable on a component, v·√λ, is its correlation with that component.

In NumPy the core is one line: `w, V = np.linalg.eigh(R)`, then sort the eigenvalues from largest to smallest.

The sign of an eigenvector is arbitrary: multiplying a whole component by −1 gives the same solution, so different programs may show opposite signs.

## How to do it in StatLab

Put one row per part, lot or batch and one column per measurement. Choose **Stat › Multivariate › Principal components**, pick 2 to 50 columns, and choose the **correlation** matrix (the default, for columns in different units) or the **covariance** matrix (for columns in the same units). Rows with a missing value in any chosen column are left out, and StatLab says how many. Optionally give the number of components to describe and tick **List every row's scores**. StatLab gives the eigenvalues with their proportions and cumulative proportions, the eigenvectors, each column's mean and standard deviation, the matrix itself, a scree plot with a line at the average eigenvalue, a plot of the first two components' scores and a loading plot of each column's coefficients on them.

StatLab makes the largest coefficient of each eigenvector positive (the first one, if two are equally large), so the signs are fixed from run to run; another program may show any component with all its signs flipped, which is the same component. Its scores are worked from the centred values (standardized for the correlation matrix), so each component's scores average 0; a program that scores the raw values gives scores that differ from these by one constant for each component. When two eigenvalues are equal, any direction in their plane is as good as another, so StatLab gives no eigenvectors or scores for those components rather than an arbitrary pair.

## Example

A compounding plant tests 30 lots of a polypropylene resin for melt flow index (MFI, g/10 min), density (g/cm³), tensile strength (MPa), elongation at break (%) and notched impact strength (kJ/m²):

| Lot | MFI | Density | Tensile | Elongation | Impact |
| --- | --- | --- | --- | --- | --- |
| 1 | 11.5 | 0.9060 | 34.2 | 437 | 4.42 |
| 2 | 12.0 | 0.9054 | 32.8 | 429 | 4.72 |
| 3 | 12.2 | 0.9074 | 34.4 | 397 | 3.85 |
| 4 | 11.8 | 0.9038 | 32.9 | 487 | 4.70 |
| 5 | 10.4 | 0.9063 | 33.1 | 460 | 4.87 |
| 6 | 10.1 | 0.9051 | 33.4 | 471 | 5.42 |
| 7 | 15.5 | 0.9033 | 30.2 | 441 | 3.79 |
| 8 | 11.5 | 0.9024 | 31.1 | 482 | 4.83 |
| 9 | 13.2 | 0.9058 | 34.1 | 403 | 4.07 |
| 10 | 13.8 | 0.9095 | 36.3 | 331 | 3.44 |
| 11 | 11.0 | 0.9073 | 34.4 | 422 | 4.27 |
| 12 | 11.7 | 0.9021 | 31.0 | 475 | 5.03 |
| 13 | 12.4 | 0.9068 | 34.2 | 427 | 4.20 |
| 14 | 11.1 | 0.9044 | 33.9 | 488 | 4.62 |
| 15 | 13.1 | 0.9069 | 33.5 | 405 | 4.15 |
| 16 | 11.7 | 0.9061 | 34.8 | 449 | 4.57 |
| 17 | 10.8 | 0.9050 | 34.9 | 468 | 4.65 |
| 18 | 13.7 | 0.9036 | 32.2 | 426 | 3.95 |
| 19 | 10.1 | 0.9055 | 34.2 | 489 | 5.13 |
| 20 | 12.6 | 0.9042 | 32.7 | 452 | 4.30 |
| 21 | 11.6 | 0.9044 | 31.5 | 483 | 4.79 |
| 22 | 13.2 | 0.9060 | 32.5 | 378 | 3.81 |
| 23 | 11.6 | 0.9053 | 34.2 | 453 | 4.49 |
| 24 | 10.8 | 0.9053 | 33.3 | 505 | 5.04 |
| 25 | 12.1 | 0.9035 | 31.1 | 463 | 4.18 |
| 26 | 11.2 | 0.9038 | 30.4 | 500 | 4.63 |
| 27 | 11.4 | 0.9063 | 35.2 | 450 | 4.36 |
| 28 | 11.6 | 0.9086 | 35.9 | 403 | 3.99 |
| 29 | 11.6 | 0.9039 | 33.4 | 450 | 4.53 |
| 30 | 11.6 | 0.9050 | 33.0 | 469 | 4.59 |

The tests are in different units, so the analysis uses the correlation matrix:

| | MFI | Density | Tensile | Elongation | Impact |
| --- | --- | --- | --- | --- | --- |
| MFI | 1 | 0.02 | −0.20 | −0.60 | −0.79 |
| Density | 0.02 | 1 | 0.82 | −0.69 | −0.45 |
| Tensile | −0.20 | 0.82 | 1 | −0.46 | −0.22 |
| Elongation | −0.60 | −0.69 | −0.46 | 1 | 0.82 |
| Impact | −0.79 | −0.45 | −0.22 | 0.82 | 1 |

Its eigenvalues:

| Component | Eigenvalue | Proportion | Cumulative |
| --- | --- | --- | --- |
| PC1 | 2.973 | 0.595 | 0.595 |
| PC2 | 1.658 | 0.332 | 0.926 |
| PC3 | 0.169 | 0.034 | 0.960 |
| PC4 | 0.116 | 0.023 | 0.983 |
| PC5 | 0.084 | 0.017 | 1.000 |

```chart
{"type": "bar", "title": "Scree plot of the resin test correlation matrix", "categories": ["PC1", "PC2", "PC3", "PC4", "PC5"], "values": [2.973, 1.658, 0.169, 0.116, 0.084], "yLabel": "Eigenvalue"}
```

Two components explain 92.6% of the variation, and they are the only two above the average eigenvalue of 1; the other three are small. Their coefficients (eigenvectors):

| Variable | PC1 | PC2 |
| --- | --- | --- |
| MFI | −0.341 | 0.602 |
| Density | −0.453 | −0.439 |
| Tensile | −0.338 | −0.587 |
| Elongation | 0.553 | −0.061 |
| Impact | 0.507 | −0.312 |

- **PC1** is high for lots with high elongation and impact strength and low density and tensile strength: a tough-versus-stiff axis, consistent with lot-to-lot differences in crystallinity.
- **PC2** is high for lots with a high melt flow and low tensile strength and density: a flow axis, consistent with differences in molecular weight.

Plotting each lot's scores on the two components shows the lots in one picture:

```chart
{"type": "scatter", "title": "Scores of 30 resin lots on the first two components", "x": [-0.43, 0.11, -2.25, 1.37, 0.88, 1.99, -0.66, 2.3, -1.72, -5.08, -1.05, 2.47, -1.29, 1.12, -1.74, -0.31, 0.58, -0.68, 1.64, 0.13, 1.62, -2.07, 0.03, 1.81, 0.83, 2.19, -0.58, -2.48, 0.58, 0.71], "y": [-0.69, 0.05, -0.32, 0.25, -1.27, -1.62, 4.0, 1.05, 0.56, -0.37, -1.24, 1.14, -0.27, -0.59, 0.4, -0.97, -1.27, 2.15, -1.86, 0.96, 0.46, 1.33, -0.54, -1.07, 1.56, 0.91, -1.18, -1.61, 0.1, -0.1], "xLabel": "PC1 (tough vs stiff)", "yLabel": "PC2 (flow)"}
```

Two lots stand apart. Lot 10 (PC1 = −5.08) is the stiffest and most brittle: density 0.9095 g/cm³, elongation 331% and impact 3.44 kJ/m², against averages of 0.9053, 446% and 4.45. Lot 7 (PC2 = 4.00) has the highest flow, MFI 15.5 g/10 min against an average of 11.9, with the lowest tensile strength, 30.2 MPa. Both deserve a call to the supplier.

## How to read the results

### In plain words

Two summary scores carry 93% of the differences among the 30 lots; the other three add little. The first score sets tough, stretchy lots against stiff, strong, dense ones, likely a matter of how the resin crystallized. The second sets lots that flow easily against strong ones, likely a matter of the length of the plastic's molecules. On the plot of the two scores, lot 10 stands apart as the stiffest and most brittle, and lot 7 as the most free-flowing and weakest. Both are worth a call to the supplier. Remember that the scores are patterns in the data; what causes them is for you to confirm.

### The details

- **Decide how many components to keep.** Common rules: keep components with eigenvalues above the average (1 for a correlation matrix, Kaiser's rule), look for the elbow in the scree plot, or keep enough to explain 80 to 90% of the variation. Here all three point to two.
- **Name components from their large coefficients.** Look for variables with large coefficients of the same or opposite sign and ask what physical cause would move them that way.
- **Use the score plot to find unusual observations.** Points far from the center in any direction combine values that are rare together.
- **Remember components are not causes.** They are directions of joint variation; the physical meaning is your interpretation.

## Common mistakes

- **Running PCA on the covariance matrix with mixed units.** Elongation, in hundreds of percent, would dominate density, in thousandths.
- **Over-reading small components.** The last components often capture measurement noise.
- **Treating signs as meaningful across programs.** A component and its negative are the same solution.
- **Using too few observations.** With fewer observations than about five per variable, the correlation matrix and its eigenvectors are unstable.

## Frequently asked questions

### What is the difference between PCA and factor analysis?

PCA rewrites the data exactly as uncorrelated components and keeps the ones that carry most of the variance. [Factor analysis](learn:factor-analysis) assumes a model with a few hidden factors plus unique error for each variable, and usually rotates the solution to make it easier to interpret.

### Should I use the correlation or covariance matrix?

Use the correlation matrix when the variables have different units or very different spreads, which is the usual case in quality data. Use the covariance matrix when all variables are the same kind of measurement on the same scale, such as several diameters in mm.

### What is a loading?

The loading of a variable on a component is the correlation between them, the eigenvector coefficient times √λ. Here density has a loading of −0.453 × √2.973 = −0.78 on PC1.

### Can PCA be used for process monitoring?

Yes. Scores on the first few components can be charted with a T² chart, and the distance of each observation from the component space (the squared prediction error) flags new kinds of variation.
