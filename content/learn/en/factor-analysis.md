---
title: Factor analysis with varimax rotation: a worked example
description: How factor analysis finds the hidden factors behind correlated variables, how varimax rotation makes them readable, and how to read loadings and communalities.
slug: factor-analysis
category: multivariate
tools: stat.multivariate.factor
related: principal-components, item-analysis-cronbachs-alpha, cluster-variables, correlation
updated: 2026-12-26
---

**Factor analysis** explains the correlations among many observed variables with a few unobserved **factors**. Each variable is modeled as a combination of the common factors plus a part unique to it. When six survey questions really measure two things, say product quality and service, factor analysis finds those two factors and shows which questions belong to each. A **rotation**, most often varimax, turns the solution so that each variable loads strongly on as few factors as possible, which makes the factors easy to name.

## In plain words

When people answer many survey questions, their answers usually come in bundles: someone happy with the product tends to rate all the product questions high. Factor analysis finds those bundles, the few hidden themes that drive the answers, and shows which questions belong to each theme. It is like noticing that a dozen symptoms come down to two underlying illnesses.

## When to use it

- You have a questionnaire (customer, employee, supplier audit) and want to know which questions measure the same thing.
- You want to build a few summary scores from many correlated measurements.
- You want to check that a survey designed around certain themes really measures them.
- You have many correlated test results and suspect a few underlying causes.

## How it works

The factor model for standardized variables z with m common factors F is:

```formula
zᵢ = ℓᵢ₁F₁ + ℓᵢ₂F₂ + … + ℓᵢₘFₘ + εᵢ
```

The ℓ's are **loadings**, the correlations between variables and factors when the factors are uncorrelated. The **communality** of a variable, hᵢ² = Σ ℓᵢⱼ², is the share of its variance explained by the common factors; 1 − hᵢ² is its unique variance.

The steps:

1. **Choose the number of factors.** Look at the eigenvalues of the correlation matrix: a common rule keeps factors with eigenvalues above 1, checked against a scree plot and against what makes sense.
2. **Extract.** This example uses the principal component method: the loadings for factor j are the j-th eigenvector times the square root of its eigenvalue. Maximum likelihood and principal axis factoring are common alternatives and give somewhat different loadings.
3. **Rotate.** Any rotation of the factors fits the correlations equally well, so you choose the one easiest to interpret. **Varimax** (Kaiser, 1958) is an orthogonal rotation that maximizes the variance of the squared loadings within each factor, pushing each loading toward 0 or toward ±1. This example applies Kaiser normalization (rows scaled by their communality during rotation). Communalities do not change with rotation.
4. **Name the factors** from the variables with large rotated loadings.

## How to do it in StatLab

Put one row per person, part or lot and one column per variable. Choose **Stat › Multivariate › Factor analysis** and pick 3 to 50 columns; rows with a missing value in any of them are left out. If all you have is a correlation or covariance matrix, as in the example below, type it in the worksheet, one row for each column (half of it is enough), and choose **A correlation or covariance matrix**, with the number of rows behind it if you know it. Then choose:

- the **Extraction**: **Principal components**, or **Maximum likelihood**, which also tests whether the factors are enough;
- the **Number of factors**, or nothing for one factor for each eigenvalue above the average;
- the **Rotation**: varimax, quartimax, equimax, orthomax with a gamma of your own, or none, with Kaiser's normalization ticked unless you clear it.

StatLab gives the rotated and the unrotated loadings with the communalities, the variance each factor explains, the eigenvalues with a scree plot, the score coefficients, a loading plot and, from rows of data, each row's scores on the first two factors as a plot (all of them listed if you ask). It can sort the variables by the factor they load on most, and show what the factors leave of the matrix.

Some conventions to know when comparing with other software. StatLab finds the best rotation from several starts and finishes it to the last digit, lists the rotated factors by the variance they explain, the largest first, and makes each factor's largest loading positive; another program can list them in another order or with signs flipped, and it is the same solution. When maximum likelihood wants a variable to have no variance of its own (a Heywood case), StatLab solves for exactly that and says so, where common quality software holds it at 0.005 while it searches, so other loadings can differ in the third decimal. It offers no oblique rotations.

## Example

A fastener distributor surveys 120 industrial customers with six statements, each answered on a 1 to 7 agreement scale:

- Q1: Parts meet specification on arrival.
- Q2: Surface finish is consistent from lot to lot.
- Q3: Parts last as long as we expect.
- Q4: Complaints are answered quickly.
- Q5: Technical support is helpful.
- Q6: We are told about delivery changes in time.

Correlation matrix:

| | Q1 | Q2 | Q3 | Q4 | Q5 | Q6 |
| --- | --- | --- | --- | --- | --- | --- |
| Q1 | 1 | 0.58 | 0.60 | 0.34 | 0.27 | 0.19 |
| Q2 | 0.58 | 1 | 0.48 | 0.33 | 0.26 | 0.20 |
| Q3 | 0.60 | 0.48 | 1 | 0.29 | 0.19 | 0.17 |
| Q4 | 0.34 | 0.33 | 0.29 | 1 | 0.52 | 0.60 |
| Q5 | 0.27 | 0.26 | 0.19 | 0.52 | 1 | 0.60 |
| Q6 | 0.19 | 0.20 | 0.17 | 0.60 | 0.60 | 1 |

The eigenvalues are 2.879, 1.402, 0.523, 0.472, 0.382 and 0.342. Two are above 1, so the analysis keeps two factors, which together explain (2.879 + 1.402) / 6 = 71.4% of the variance.

| Item | Unrotated F1 | Unrotated F2 | Rotated: Product | Rotated: Service | Communality |
| --- | --- | --- | --- | --- | --- |
| Q1 | 0.720 | −0.493 | 0.857 | 0.162 | 0.761 |
| Q2 | 0.685 | −0.432 | 0.789 | 0.180 | 0.656 |
| Q3 | 0.650 | −0.517 | 0.825 | 0.095 | 0.690 |
| Q4 | 0.751 | 0.357 | 0.278 | 0.784 | 0.692 |
| Q5 | 0.683 | 0.483 | 0.140 | 0.825 | 0.700 |
| Q6 | 0.662 | 0.587 | 0.052 | 0.883 | 0.783 |
| Variance | 2.879 | 1.402 | 2.138 | 2.143 | 4.281 |

Before rotation, every item loads 0.65 or more on the first factor (a general satisfaction factor), and the second factor contrasts Q1 to Q3 with Q4 to Q6. That is correct but hard to use. After varimax rotation (about 45° here), the picture is clean: Q1, Q2 and Q3 load on one factor, **product quality**, and Q4, Q5 and Q6 on the other, **service**.

```chart
{"type": "scatter", "title": "Rotated factor loadings of the six survey items", "x": [0.857, 0.789, 0.825, 0.278, 0.14, 0.052], "y": [0.162, 0.18, 0.095, 0.784, 0.825, 0.883], "xLabel": "Loading on product quality", "yLabel": "Loading on service"}
```

The three points at the lower right are Q1 to Q3; the three at the upper left are Q4 to Q6. Q4 ("complaints answered quickly") has a small secondary loading on product quality (0.278), which makes sense: complaints usually concern product problems.

## How to read the results

### In plain words

Two themes explain about 71% of how the answers vary. The three questions about the parts, meeting the specification, consistent finish and lasting as long as expected, form one theme, product quality. The three about responses, support and notice of delivery changes form the other, service. The question about answering complaints leans slightly toward product quality too, which makes sense, since complaints are mostly about parts. The distributor can now track two scores instead of six answers, after checking that each group of questions is consistent.

### The details

- **Read rotated loadings.** Loadings above about 0.5 in absolute value usually define a factor; below 0.3 are usually ignored.
- **Check communalities.** A variable with a low communality (say below 0.3) is not explained by the common factors and may measure something else.
- **Look for cross-loadings.** An item that loads similarly on two factors is ambiguous; consider rewording it.
- **Name factors from content, then check reliability.** Once items are grouped, use [item analysis](learn:item-analysis-cronbachs-alpha) to check that each group forms a consistent scale.

## Common mistakes

- **Reading unrotated loadings.** The first unrotated factor is often a general factor that loads on everything.
- **Too few respondents.** With fewer than about 5 to 10 respondents per item, and fewer than about 100 overall, loadings are unstable.
- **Keeping factors because of the eigenvalue rule alone.** A factor with one item, or one you cannot name, is usually noise.
- **Treating factor analysis and PCA as the same thing.** [PCA](learn:principal-components) summarizes total variance; factor analysis models shared variance. They often agree, as here, but not always.

## Frequently asked questions

### What is the difference between varimax and oblique rotations?

Varimax keeps the factors uncorrelated. Oblique rotations, such as promax or oblimin, let factors correlate, which is often realistic (customers happy with the product tend to be happier with service too). Then you read a pattern matrix and a factor correlation matrix.

### How many factors should I keep?

Use several guides together: eigenvalues above 1, the scree plot, the share of variance explained and, most important, whether each factor is interpretable and has at least three items.

### What are factor scores?

They estimate each respondent's position on each factor, for example a product-quality score and a service score. You can then chart, compare or regress them like any other variable.

### Can I use factor analysis on process data?

Yes, when many measurements are driven by a few causes, such as temperature zones or raw material properties. In process work, PCA is more common because it needs fewer assumptions.
