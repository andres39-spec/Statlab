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

## Example

A compounding plant tests 30 lots of a polypropylene resin for melt flow index (MFI), density, tensile strength, elongation at break and notched impact strength. The correlation matrix of the five tests:

| | MFI | Density | Tensile | Elongation | Impact |
| --- | --- | --- | --- | --- | --- |
| MFI | 1 | −0.01 | −0.27 | −0.54 | −0.62 |
| Density | −0.01 | 1 | 0.77 | −0.66 | −0.51 |
| Tensile | −0.27 | 0.77 | 1 | −0.46 | −0.36 |
| Elongation | −0.54 | −0.66 | −0.46 | 1 | 0.86 |
| Impact | −0.62 | −0.51 | −0.36 | 0.86 | 1 |

The eigenvalues of this matrix:

| Component | Eigenvalue | Proportion | Cumulative |
| --- | --- | --- | --- |
| PC1 | 2.947 | 0.589 | 0.589 |
| PC2 | 1.571 | 0.314 | 0.904 |
| PC3 | 0.222 | 0.044 | 0.948 |
| PC4 | 0.149 | 0.030 | 0.978 |
| PC5 | 0.111 | 0.022 | 1.000 |

```chart
{"type": "bar", "title": "Scree plot of the resin test correlation matrix", "categories": ["PC1", "PC2", "PC3", "PC4", "PC5"], "values": [2.947, 1.571, 0.222, 0.149, 0.111], "yLabel": "Eigenvalue"}
```

Two components explain 90.4% of the variation; the other three are small. Their coefficients (eigenvectors):

| Variable | PC1 | PC2 |
| --- | --- | --- |
| MFI | 0.263 | 0.679 |
| Density | 0.469 | −0.378 |
| Tensile | 0.375 | −0.559 |
| Elongation | −0.549 | −0.138 |
| Impact | −0.518 | −0.255 |

- **PC1** is high for dense, strong lots with low elongation and low impact: a stiff-versus-tough axis, consistent with lot-to-lot differences in crystallinity.
- **PC2** is high for lots with a high melt flow and low tensile strength: a flow axis, consistent with differences in molecular weight.

Plotting each lot's scores on the two components shows the lots in one picture:

```chart
{"type": "scatter", "title": "Scores of 30 resin lots on the first two components", "x": [2.64, -3.79, -0.44, -0.71, -0.88, -1.61, 0.27, -0.92, -0.04, 5.59, 0.07, -1.48, 0.17, -0.08, -1.36, -0.67, -0.25, -1.45, 1.12, -1.31, -0.02, 2.92, -0.12, -1.26, -0.35, 1.1, 1.88, 1.73, -0.43, -0.31], "y": [-0.45, 1.8, -1.46, -0.15, -0.63, -0.59, 4.29, -0.8, 0.42, -0.46, -0.45, -0.6, 1.32, 1.29, 0.55, -0.13, -1.11, -0.73, -0.88, -1.8, 0.54, -0.01, -0.93, 0.17, 0.76, 0.51, -0.67, 2.19, -0.49, -1.48], "xLabel": "PC1 (stiff vs tough)", "yLabel": "PC2 (flow)"}
```

Two lots stand apart. Lot 10 (PC1 = 5.59) is the stiffest and most brittle: density 0.9106 g/cm³, elongation 318% and impact 2.92 kJ/m², against averages of 0.9051, 449% and 4.48. Lot 7 (PC2 = 4.29) has the highest flow, MFI 15.7 g/10 min against an average of 12.0, with low tensile strength. Both deserve a call to the supplier.

## How to read the results

### In plain words

Two summary scores carry 90% of the differences among the 30 lots; the other three add little. The first score sets stiff, strong, dense lots against tough, stretchy ones, likely a matter of how the resin crystallized. The second sets lots that flow easily against strong ones, likely a matter of the length of the plastic's molecules. On the plot of the two scores, lot 10 stands apart as the stiffest and most brittle, and lot 7 as the most free-flowing and weakest. Both are worth a call to the supplier. Remember that the scores are patterns in the data; what causes them is for you to confirm.

### The details

- **Decide how many components to keep.** Common rules: keep components with eigenvalues above 1 (for a correlation matrix), look for the elbow in the scree plot, or keep enough to explain 80 to 90% of the variation. Here all three point to two.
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

The loading of a variable on a component is the correlation between them, the eigenvector coefficient times √λ. Here density has a loading of 0.469 × √2.947 = 0.80 on PC1.

### Can PCA be used for process monitoring?

Yes. Scores on the first few components can be charted with a T² chart, and the distance of each observation from the component space (the squared prediction error) flags new kinds of variation.
