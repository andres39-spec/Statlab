---
title: Statistics formulas for SPC, capability and graphs
description: The formulas behind StatLab's results, from the mean and quartiles to tests of means, control limits, Cp and Cpk, run chart tests, the chunky-data check and probability plots.
slug: formulas
category: reference
tools:
related: control-chart-constants, glossary, descriptive-statistics, control-charts-explained, cp-cpk-pp-ppk, run-chart
updated: 2026-12-14
---

This page collects the formulas StatLab uses, one section per group of tools, so you can check a result by hand or see exactly what a number means. N is the number of values, x̄ their mean and s their sample standard deviation; x₍ᵢ₎ is the i-th smallest value; Φ is the standard normal cumulative distribution and Φ⁻¹ its inverse. **Show code** under any result gives the same calculation as runnable Python, with your data written in.

## In plain words

This page is the recipe book behind StatLab's numbers. For each group of tools it writes out how each result is worked out, so you can redo a calculation by hand or see exactly what a number means. You do not need it to use StatLab; it is for when you want to check a result or compare it with another program. Show code under any result gives the same calculation as a short program with your own data in it.

## Descriptive statistics

```formula
x̄ = Σx / N
s = √( Σ(x − x̄)² / (N − 1) )
SE Mean = s / √N
```

- **Quartiles**: Q1, the median and Q3 sit at rank (N + 1)p of the sorted data for p = 0.25, 0.5 and 0.75, interpolating between the two nearest values. With N = 10, Q1 sits at rank 2.75: three quarters of the way from the 2nd value to the 3rd.
- **Skewness and kurtosis**, adjusted for sample size, with zᵢ = (xᵢ − x̄)/s:

```formula
G₁ = N / ((N − 1)(N − 2)) × Σzᵢ³
G₂ = N(N + 1) / ((N − 1)(N − 2)(N − 3)) × Σzᵢ⁴ − 3(N − 1)² / ((N − 2)(N − 3))
```

- **Confidence intervals**: for the mean, x̄ ± t × s/√N, with t from Student's t distribution on N − 1 degrees of freedom. For the standard deviation, from s√((N − 1)/χ²) with the chi-square quantiles for each end. For the median, from the sorted values, interpolated between the two nearest (Hettmansperger and Sheather).

The [descriptive statistics](learn:descriptive-statistics) article works an example through.

## Normality tests

The data are standardized with their own mean and standard deviation, zᵢ = (x₍ᵢ₎ − x̄)/s.

- **Anderson-Darling** gives extra weight to the tails. The p-value comes from the adjusted A*² by D'Agostino and Stephens' formula:

```formula
A² = −N − (1/N) Σ (2i − 1) [ ln Φ(zᵢ) + ln(1 − Φ(z₍N+1−i₎)) ]
A*² = A² × (1 + 0.75/N + 2.25/N²)
```

- **Ryan-Joiner** is the correlation between the sorted data and their normal scores bᵢ = Φ⁻¹((i − 0.375)/(N + 0.25)); values close to 1 fit a normal distribution.
- **Kolmogorov-Smirnov** is the largest gap between the data's cumulative proportion and Φ(z), in Lilliefors' version, since the mean and standard deviation come from the data.

The normal probability plot puts the i-th smallest value at (i − 0.3)/(N + 0.4), Benard's approximation of the median rank. See the [normality test](learn:normality-test).

## Tests of means

Each test divides an estimate's distance from the hypothesized value μ₀ by its standard error, then reads the p-value from the normal distribution (Z) or Student's t (T). A two-sided test doubles the tail beyond |Z| or |T|; a one-sided test takes the tail in the direction of the alternative.

```formula
1-sample Z:  Z = (x̄ − μ₀) / (σ / √N)
1-sample t:  T = (x̄ − μ₀) / (s / √N),  DF = N − 1
Paired t:    the same as the 1-sample t, on the differences dᵢ = xᵢ − yᵢ
```

- **2-sample t**, of the difference x̄₁ − x̄₂ against δ₀. Welch's test, the default, does not assume equal variances, and its degrees of freedom are not rounded; the pooled test does:

```formula
Welch:   SE = √(s₁²/N₁ + s₂²/N₂),  DF = (s₁²/N₁ + s₂²/N₂)² / ( (s₁²/N₁)²/(N₁ − 1) + (s₂²/N₂)²/(N₂ − 1) )
Pooled:  sₚ = √( ((N₁ − 1)s₁² + (N₂ − 1)s₂²) / (N₁ + N₂ − 2) ),  SE = sₚ √(1/N₁ + 1/N₂),  DF = N₁ + N₂ − 2
T = (x̄₁ − x̄₂ − δ₀) / SE
```

- **Confidence interval**: the estimate ± t₁₋α/₂ × SE (z for the Z test), with α = 1 − the confidence level. A one-sided test gives one bound: estimate + t₁₋α × SE for "less", estimate − t₁₋α × SE for "greater".

See the [1-sample t-test](learn:one-sample-t-test), the [1-sample Z test](learn:one-sample-z-test), the [2-sample t-test](learn:two-sample-t-test) and the [paired t-test](learn:paired-t-test).

## Tests of proportions, rates and variances

With x events in n trials the estimate is p̂ = x/n; with a total of s occurrences in N units of length t it is the rate λ̂ = s/(N·t); and the standard deviation s comes from N values. Each test below gives a p-value and a confidence interval or bound; a one-sided alternative takes one bound at level 1 − α, a two-sided one both ends at α/2.

- **1 proportion, exact** (the default). A one-sided test sums the binomial tail, P(X ≤ x) for "less" and P(X ≥ x) for "greater", and its bound is Clopper and Pearson's, from the beta distribution's quantiles. A two-sided test uses Blaker's acceptability, adjusted by Klaschka and Reiczigel (2021) so that it never falls towards the estimate: the observed tail plus the other tail's outcomes that are no more probable than x. Its interval holds every p whose acceptability is above α, and lies within Clopper and Pearson's.

```formula
Clopper-Pearson:  lower = B(α; x, n − x + 1),  upper = B(1 − α; x + 1, n − x)   (B the beta quantile)
```

- **1 proportion, normal methods**: the score test Z = (p̂ − p₀)/√(p₀(1 − p₀)/n), with Wilson's interval (the p whose score test is not rejected), Agresti and Coull's (p̃ = (x + z²/2)/(n + z²) ± z √(p̃(1 − p̃)/(n + z²))) or Wald's (p̂ ± z √(p̂(1 − p̂)/n)).
- **2 proportions**, of the difference p̂₁ − p̂₂ against δ₀. The interval and, by default, the test use separate estimates; a pooled estimate, for δ₀ = 0 only, puts p̂ = (x₁ + x₂)/(n₁ + n₂) in both terms. Fisher's exact test of δ₀ = 0 reads x₁ from the hypergeometric distribution given x₁ + x₂; its two-sided p-value adds, on the other side of the mode, the outcomes no more probable than x₁.

```formula
Separate:  SE = √( p̂₁(1 − p̂₁)/n₁ + p̂₂(1 − p̂₂)/n₂ ),  Z = (p̂₁ − p̂₂ − δ₀) / SE
Pooled:    Z = (p̂₁ − p̂₂) / √( p̂(1 − p̂)(1/n₁ + 1/n₂) )
```

- **1-sample Poisson rate, exact** (the default). The total s is Poisson with mean μ₀ = N·t·λ₀. A one-sided test sums its tail; a two-sided one adds both tails beyond the counts as unlikely, by the likelihood ratio, as s. Garwood's interval comes from the chi-square distribution. The normal method uses Z = (λ̂ − λ₀)/√(λ₀/(N·t)) and λ̂ ± z √(λ̂/(N·t)).

```formula
Garwood:  lower = χ²(α; 2s) / (2N·t),  upper = χ²(1 − α; 2s + 2) / (2N·t)
```

- **2-sample Poisson rate**, of λ̂₁ − λ̂₂, with SE = √(λ̂₁/(N₁t) + λ̂₂/(N₂t)), or the pooled rate in both terms for δ₀ = 0. The exact test of equal rates reads s₁ from the binomial distribution with s₁ + s₂ trials and p = N₁/(N₁ + N₂).
- **1 variance**, of σ against σ₀. The chi-square method assumes normal data; Bonett's (2006) does not, and widens its interval with the sample's kurtosis. Its p-value is the level at which the interval reaches σ₀. Bonett's method needs the data, since its kurtosis uses the mean trimmed of N/(2√(N − 4)) values at each end, m.

```formula
Chi-square:  X² = (N − 1)s² / σ₀²,  interval √( (N − 1)s² / χ²(1 − α; N − 1) ) to √( (N − 1)s² / χ²(α; N − 1) )
Bonett:      γ̂ = N Σ(xᵢ − m)⁴ / ((N − 1)s²)²,  SE = √( (γ̂ − (N − 3)/N) / (N − 1) ),  c = N/(N − z)
             σ² from c·s²·exp(−c·z·SE) to c·s²·exp(c·z·SE)
```

- **2 variances**, of the ratio σ₁/σ₂ against ρ₀. Bonett's method (the default) pools the kurtosis of both samples; Levene's test compares the mean absolute deviations from each sample's median, the second's multiplied by ρ₀, with a 2-sample pooled t (its square, F with 1 and N₁ + N₂ − 2 degrees of freedom, when two-sided); the F test assumes normal data.

```formula
F test:  F = (s₁² / s₂²) / ρ₀²  with N₁ − 1 and N₂ − 1 degrees of freedom
```

See the [1 proportion test](learn:one-proportion-test), the [2 proportions test](learn:two-proportions-test), the [1-sample Poisson rate test](learn:one-sample-poisson-rate-test), the [2-sample Poisson rate test](learn:two-sample-poisson-rate-test), the [1 variance test](learn:one-variance-test) and the [2 variances test](learn:two-variances-test).

## Correlation, covariance, outliers and Poisson fit

Each pair of columns uses the rows where both have a value.

- **Correlation**: Pearson's r of the pairs, or Spearman's ρ, Pearson's r of their ranks (ties take their average rank). The p-value tests ρ = 0 with Student's t on n − 2 degrees of freedom; the interval comes from Fisher's z, with Bonett and Wright's standard error for Spearman's ρ. Near r = ±1, 1 − r² is worked out from the residuals of the line, so it keeps its digits.

```formula
r = Σ(x − x̄)(y − ȳ) / √( Σ(x − x̄)² Σ(y − ȳ)² ),  t = r √( (n − 2) / (1 − r²) )
z = artanh r,  interval tanh( z ± z(1 − α/2) · SE ),  SE = 1/√(n − 3)  (Spearman: √( (1 + r²/2) / (n − 3) ))
```

- **Covariance**: s_xy = Σ(x − x̄)(y − ȳ)/(n − 1), with each column's variance on the diagonal.
- **Outlier test** (Grubbs'): G is the largest distance of the smallest or the largest value from the mean, in standard deviations; its p-value is exact for normal data, from the t distribution, and doubled when either end is tested.

```formula
G = max |xᵢ − x̄| / s,   w = N G² / (N − 1)²,   p = min( k · N · I(1 − w; (N − 2)/2, 1/2) / 2, 1 )   (k = 2 for either end)
```

- **Outlier test** (Dixon's): the gap between the tested value and its nearest neighbor (r₁ⱼ) or the one after it (r₂ⱼ), over the range with j values left out at the other end; its p-value is the exact chance of a larger ratio from N normal values, a double integral over the order statistics, doubled when either end is tested (the end with the larger ratio), a bound a little above the exact chance.

```formula
r_ij = (x₍N₎ − x₍N−i₎) / (x₍N₎ − x₍j+1₎)   (the largest; the smallest mirrors it),   p = min( k · P(R_ij > r), 1 )
P(R_ij > r) = N! / (j! m! i!) ∫∫ Φ(u)ʲ φ(u) [Φ(v) − Φ(u)]ᵐ φ(v) Sᵢ dv du,   m = N − i − j − 2
S₁ = Q(w),   S₂ = Q(w)(2Q(v) − Q(w)),   w = u + (v − u)/(1 − r),   Q = 1 − Φ
```

- **Goodness-of-fit test for Poisson**: λ is the mean of the counts, or a historical mean. The first category holds every count up to the first value that expects at least 2; the last, every count from the largest value that expects more than 2; the integers between are grouped until each group expects at least 2. The chi-square statistic has k − 2 degrees of freedom with λ from the data, k − 1 with a historical mean, and the result warns when more than 20% of the categories expect fewer than 5.

```formula
Eⱼ = N · P(category j),   χ² = Σ (Oⱼ − Eⱼ)² / Eⱼ
```

- **Correlogram**: every pair of k columns, m = k(k − 1)/2 tests. The critical |r| is the smallest that n rows tell from 0 for one pair alone; with no correlation anywhere, m·α pairs pass by chance. Holm's p-values, taken with the p-values sorted, hold the chance of even one false finding among the m at α whatever the dependence among the pairs. The clustered order is the dendrogram's, by average linkage on 1 − r.

```formula
r* = t / √(t² + n − 2),   t = t(1 − α/2; n − 2),   expected by chance: m · α
p̃₍ᵢ₎ = max over j ≤ i of min( (m − j + 1) · p₍ⱼ₎, 1 )
```

See [correlation](learn:correlation), the [correlogram](learn:correlogram), [covariance](learn:covariance), the [outlier test](learn:outlier-test) and the [goodness-of-fit test for Poisson](learn:poisson-goodness-of-fit-test).

## One-way ANOVA

k levels with nᵢ values each, N in all; ȳᵢ and sᵢ are each level's mean and standard deviation, ȳ the mean of all.

```formula
SS_factor = Σ nᵢ(ȳᵢ − ȳ)²,   SS_error = Σ (y − ȳᵢ)²,   SS_total = Σ (y − ȳ)²
F = (SS_factor/(k − 1)) / (SS_error/(N − k)),   S = √( SS_error/(N − k) )
R² = SS_factor/SS_total,   R²(adj) = 1 − S² (N − 1)/SS_total,   R²(pred) = 1 − Σ (nᵢ/(nᵢ − 1))² (nᵢ − 1)sᵢ² / SS_total
```

- **Each level's interval**: ȳᵢ ± t·S/√nᵢ on N − k degrees of freedom; without equal variances, ȳᵢ ± t·sᵢ/√nᵢ on nᵢ − 1.
- **Welch's test**, when the variances are not assumed equal, with wᵢ = nᵢ/sᵢ², W = Σwᵢ and ȳw = Σwᵢȳᵢ/W:

```formula
Λ = Σ (1 − wᵢ/W)² / (nᵢ − 1)
F = Σ wᵢ(ȳᵢ − ȳw)² / (k − 1) / (1 + 2(k − 2)Λ/(k² − 1)),   on k − 1 and (k² − 1)/(3Λ) degrees of freedom
```

- **Tukey's method** compares every pair with SE = S√(1/nᵢ + 1/nⱼ) and T = (ȳⱼ − ȳᵢ)/SE. Its p-value is P(Q > |T|√2) for the studentized range Q of k means on N − k degrees of freedom, and its simultaneous interval (ȳⱼ − ȳᵢ) ± q·SE/√2, with q the range's upper α point.
- **Fisher's method** gives each pair an ordinary t-test and interval on N − k degrees of freedom, and says how confident all of its intervals are together, P(Q ≤ √2·t).
- **Games-Howell's method**, without equal variances, takes SE = √(sᵢ²/nᵢ + sⱼ²/nⱼ) and each pair's own Welch degrees of freedom, then reads Tukey's p-value and interval on them.
- **Dunnett's method** compares each level only with the control, level 0, with the same SE and T. The k − 1 values of T share the control's mean, so their correlations are λᵢλⱼ with λᵢ = √(nᵢ/(nᵢ + n₀)); the p-value is the chance that the largest |T| of them (T itself when only a higher or a lower mean counts) passes this one, and the interval (ȳᵢ − ȳ₀) ± d·SE, with d that distribution's upper α point.
- **Hsu's comparisons with the best** take Tᵢ = minⱼ (ȳᵢ − ȳⱼ)/SEᵢⱼ and dᵢ, Dunnett's one-sided critical value with level i as the control. The interval for a mean less the best (largest) of the others stops at 0: its upper end is max(0, minⱼ(ȳᵢ − ȳⱼ + dᵢSEᵢⱼ)), and its lower end min(0, minⱼ(ȳᵢ − ȳⱼ − dⱼSEᵢⱼ)) over the levels j whose upper end is above 0, or 0 when level i is the only one of those. A level's p-value is Dunnett's one-sided chance of −Tᵢ or more with that level as the control, and the best mean's the largest of the others'. When the smallest mean is the best, the signs turn around.
- **Grouping**: the levels from the largest mean down; two levels share a letter exactly when their difference is not significant at α.

```formula
P(Q ≤ q) = ∫₀^∞ f_ν(s) · k ∫ φ(z) [Φ(z + qs) − Φ(z)]^(k−1) dz ds,   f_ν the density of √(χ²_ν/ν)
```

```formula
Dunnett:  P(max Tᵢ ≤ d) = ∫₀^∞ f_ν(s) ∫ φ(z) Πᵢ Φ((ds − λᵢz)/√(1 − λᵢ²)) dz ds
          P(max |Tᵢ| ≤ d), with Φ((ds − λᵢz)/√(1 − λᵢ²)) − Φ((−ds − λᵢz)/√(1 − λᵢ²)) for each level
```

StatLab integrates both numerically, the upper tails on their own so that small p-values keep their digits. Dunnett's is exact for any group sizes. See [one-way ANOVA](learn:one-way-anova).

## Analysis of means

Each point is compared with a center line, and a point beyond its decision limits differs from it at α for the chart as a whole. h is the critical value.

```formula
Normal, one factor:     ȳ ± h · S · √((N − nᵢ)/(N·nᵢ)),   S pooled on N − k degrees of freedom
Normal, two factors:    ȳ ± h · √(MSE (a − 1)/(a·b·n)) for the first factor, likewise for the second,
                        0 ± h · √(MSE (a − 1)(b − 1)/(a·b·n)) for the effects ȳᵢⱼ − ȳᵢ. − ȳ.ⱼ + ȳ
Binomial:               p̄ ± h · √(p̄(1 − p̄)/n) · √((k − 1)/k),   within 0 and 1
Poisson:                c̄ ± h · √c̄ · √((k − 1)/k),   not below 0
```

- **The exact h** is the upper α point of the largest |ȳᵢ − ȳ| over its standard error, for k equal-sized levels on ν degrees of freedom (ν = ∞ for binomial and Poisson data, whose spread is known from p̄ or c̄). With Δᵢ = Zᵢ − Z̄ for k independent standard normals, P(maxᵢ |Δᵢ| > e) is Bonferroni's sum less a correction that StatLab integrates numerically:

```formula
P(maxᵢ |Δᵢ| > e) = 2k · Φ̄(e/w) − √(2k/π) ∫ [(G + O)ᵏ − Gᵏ − k Gᵏ⁻¹ O] dτ,   w = √((k − 1)/k)
G(τ) = e^(−τ²/2),   G(τ) + O(τ) = ∫₋ₑ^ₑ φ(u) cos(τu) du
P(M > h) = ∫₀^∞ f_ν(s) · P(maxᵢ |Δᵢ| > h·w·s) ds,   f_ν the density of √(χ²_ν/ν)
```

  The integral, Fourier's form of the plane Σ Δᵢ = 0, runs from 0 to 10 by adaptive quadrature and beyond by the asymptotic series of Mills' ratio, so small tails keep their digits; h is found by Brent's method. With two levels h is Student's t(α/2).
- **Šidák's bound**, t((1 − (1 − α)^(1/m))/2), a little wider than the exact value, replaces it for unequal sizes (m = k) and on the interaction chart (m = b, a or ab, as many effects as are free to differ; with two levels each, m = 1, which is exact).
- **The normal approximation** of binomial and Poisson data needs n·p̄ and n(1 − p̄) above 5, or c̄ of at least 5; the result warns otherwise.

See [analysis of means](learn:analysis-of-means).

## Test for equal variances

Each level's standard deviation Sᵢ comes with an interval, and the tests ask whether all the σᵢ are equal. Each interval is at 1 − α/k, so the k of them hold together with confidence of at least 1 − α (Bonferroni).

```formula
Bonferroni interval, any shape:   √(c·Sᵢ² · e^(∓ z·c·se)),   z = z(α/(2k)),   c = nᵢ/(nᵢ − z),
                                  se = √((γ̂ᵢ − (nᵢ − 3)/nᵢ)/(nᵢ − 1)),   γ̂ᵢ = nᵢ·Σ(y − m)⁴/((nᵢ − 1)Sᵢ²)²
Bonferroni interval, normal:      Sᵢ·√((nᵢ − 1)/χ²(α/(2k))) to Sᵢ·√((nᵢ − 1)/χ²(1 − α/(2k)))
Multiple comparisons:             √(cᵢ·Sᵢ²) · e^(± z·Vᵢ/2),   z = q(α; k, ∞)/√2 (z(α/2) for two levels)
Levene (Brown-Forsythe):          one-way ANOVA's F on |y − median of its level|
Bartlett:                         [(N − k) ln S²ₚ − Σ(nᵢ − 1) ln Sᵢ²] / [1 + (Σ 1/(nᵢ − 1) − 1/(N − k))/(3(k − 1))],   χ² on k − 1
```

- **The multiple comparisons test** (Banga and Fox, 2013) compares every pair of levels with Bonett's test of two standard deviations, its kurtosis pooled from the pair (γ̂ᵢⱼ from both samples' fourth moments about their trimmed means, m the mean trimmed by 1/(2√(nᵢ − 4))), and Vᵢ shares the pairs' standard errors bᵢⱼ out among the levels, so that two levels' intervals miss each other exactly when their pair's test is significant at α for all pairs together, by Tukey's studentized range q. Its p-value is the smallest pair's, from the range's upper tail; with two levels it is Bonett's test.
- **Levene's test** holds its level for any shape; **Bartlett's** is exact only for normal data, and with two levels the F test of S₁²/S₂² takes its place.

See [test for equal variances](learn:test-for-equal-variances).

## Main effects and interaction plots

The plots draw means; they have no test. A row counts when its response and every factor have a value.

```formula
Level mean:          ȳᵢ = Σ y / nᵢ over the rows at level i of the factor
Spread:              largest ȳᵢ − smallest ȳᵢ
Combination mean:    ȳᵢⱼ over the rows at level i of the first factor and level j of the second
Interaction effect:  [(ȳ₂₂ − ȳ₁₂) − (ȳ₂₁ − ȳ₁₁)] / 2   (two levels each)
```

- **Each mean is taken in two passes**, the second adding the mean of the departures from the first, so values near 10¹⁵ that differ in their last digits keep them.
- **The interaction effect** is half the change in one factor's effect between the two levels of the other; parallel lines give 0. StatLab gives it when both factors have two levels, every combination has the same number of rows and that holds across all the factors (a balanced experiment), as in a two-level factorial.
- **The dashed line** is the overall mean of the rows used.

See [main effects plot](learn:main-effects-plot) and [interaction plot](learn:interaction-plot).

## Tables

A tally counts each category; a cross tabulation counts the rows by two variables, each row weighted by its frequency when one is given. N is the total count, Rᵢ and Cⱼ a row's and a column's totals, and Oᵢⱼ a cell's count.

```formula
Percent:               100 · count / N,   cumulative percent: 100 · (running count) / N
Expected count:        Eᵢⱼ = Rᵢ · Cⱼ / N
Contribution:          (Oᵢⱼ − Eᵢⱼ)² / Eᵢⱼ
Standardized residual: (Oᵢⱼ − Eᵢⱼ) / √Eᵢⱼ
Adjusted residual:     (Oᵢⱼ − Eᵢⱼ) / √(Eᵢⱼ (1 − Rᵢ/N)(1 − Cⱼ/N))
Pearson chi-square:    χ² = Σ (Oᵢⱼ − Eᵢⱼ)² / Eᵢⱼ,   DF = (r − 1)(c − 1)
Likelihood ratio:      G² = 2 Σ Oᵢⱼ ln(Oᵢⱼ / Eᵢⱼ),   cells with Oᵢⱼ = 0 adding nothing
Goodness of fit:       Eᵢ = N · wᵢ / Σw,   χ² = Σ (Oᵢ − Eᵢ)² / Eᵢ,   DF = k − 1
```

- **The p-values** are the chi-square distribution's upper tail at χ² or G².
- **Each cell's Oᵢⱼ·N − Rᵢ·Cⱼ is exact**, in whole numbers, so a count near its expected one keeps its digits; G² is summed as 2 Σ [O ln(O/E) − (O − E)], whose terms are never negative.
- **Fisher's exact test** (2 × 2 tables) adds the hypergeometric probabilities of the tables with the same margins that are no more likely than the observed one, ties included, summed outward from the most likely table.
- **The test proportions wᵢ** are 1 for equal proportions, the proportions given (which must add up to 1) or the historical counts, each divided by their total.
- **The reading warns** when the chi-square approximation may be rough: in a cross tabulation when any expected count is below 5, and again when one is below 1; in the goodness-of-fit test when more than 20% of them are below 5.

- **Tabulated statistics** gives each combination of one to three factors the statistics of its own values, as Descriptive statistics does (n − 1 in the standard deviation, quartiles at rank (n + 1)p). A margin takes all its rows together, so its mean weighs each cell by its count, Σnᵢx̄ᵢ/Σnᵢ, and is not the mean of the cells' means. The percents are of the values present: a cell's N over its row's, its column's or its table's.

See [tally](learn:tally), [tabulated statistics](learn:tabulated-statistics), [cross tabulation and chi-square](learn:cross-tabulation-chi-square) and [chi-square goodness-of-fit test](learn:chi-square-goodness-of-fit-test).

## Nonparametric tests

These tests rank the data rather than assume a normal distribution. h is the hypothesized median, n the values other than h, N all the values, and ties take their average rank. Each test gives the normal or chi-square approximation commercial packages print, and where the sizes allow, the exact p-value too, which its reading takes.

```formula
Sign test:        S = values above h,   p from binomial(n, ½), exactly for any n
Wilcoxon:         W = Σ ranks of |x − h| over the values above h,   E(W) = n(n + 1)/4,   Var = n(n + 1)(2n + 1)/24
Estimate:         median of the Walsh averages (xᵢ + xⱼ)/2, i ≤ j
Mann-Whitney:     W = the first sample's rank sum,   E(W) = n₁(N + 1)/2,   Var = n₁n₂(N + 1)/12
With ties:        Var = n₁n₂/12 · [(N + 1) − Σ(t³ − t)/(N(N − 1))]
Estimate:         median of the differences xᵢ − yⱼ
Normal p-value:   z = (W − E(W) ± 0.5)/√Var,   the 0.5 toward E(W)
Kruskal-Wallis:   H = 12/(N(N + 1)) · Σ nⱼ(R̄ⱼ − (N + 1)/2)²,   DF = k − 1
Mood's median:    χ² of the 2 × k table of counts at or below and above the overall median
Friedman:         S = 12/(bk(k + 1)) · Σ (Rⱼ − b(k + 1)/2)²,   DF = k − 1
Tie adjustment:   H / (1 − Σ(t³ − t)/(N³ − N)),   S / (1 − Σ(t³ − t)/(b(k³ − k)))
Runs test:        E(R) = 2AB/N + 1,   Var = 2AB(2AB − N)/(N²(N − 1)),   z = (R − E(R))/√Var
```

- **The sign test's intervals** are the order statistics whose binomial confidence lies just below and just above the level, and Hettmansperger and Sheather's (1986) nonlinear interpolation between them.
- **Wilcoxon's and Mann-Whitney's exact p-values** count the statistic's distribution given the ties (up to 400 values other than h, and 100 values in both samples), and their intervals are the order statistics of the Walsh averages or the differences whose achieved confidence is the least at or above the level; that confidence is printed beside them.
- **The ranks compare values exactly as they are written**: x − h and x − δ are worked in decimal from each value's digits, so 0.8 − 0.1 ties with 0.7 as it does on paper, and values a unit in the last place apart never tie.
- **Mood's median test** counts the values at or below the overall median against those above, and gives each level's median with its sign test interval at 95%.
- **The Friedman test** ranks within each block (one value for each treatment and block); each treatment's median is Doksum's estimate, its effect the mean of its median differences with the other treatments, added to the median of the blocks' medians.
- **The runs test** counts runs above and at or below K, the mean unless a value is given (A values above, B at or below); its exact p-value sums the probabilities of the numbers of runs at least as far from E(R).

See [sign test](learn:sign-test), [Wilcoxon signed rank test](learn:wilcoxon-signed-rank-test), [Mann-Whitney test](learn:mann-whitney-test), [Kruskal-Wallis test](learn:kruskal-wallis), [Mood's median test](learn:moods-median-test), [Friedman test](learn:friedman-test) and [runs test](learn:runs-test).

## Equivalence tests

An equivalence test turns the usual question round: the null hypothesis is that the difference D reaches a limit set beforehand, δ₁ below or δ₂ above, and rejecting it shows the difference lies within them. Each limit gets its own one-sided t test (TOST, Schuirmann's two one-sided tests), at α each.

```formula
Lower test:       t₁ = (D − δ₁)/SE,   p₁ = P(T > t₁),   H₀: D ≤ δ₁
Upper test:       t₂ = (D − δ₂)/SE,   p₂ = P(T < t₂),   H₀: D ≥ δ₂
Equivalence:      p = max(p₁, p₂);   D > δ₁ takes p₁, D < δ₂ takes p₂
1-sample:         D = x̄ − target,   SE = s/√n,   DF = n − 1
Paired:           D = mean of the differences,   SE = s_d/√n,   DF = n − 1
2-sample:         D = x̄_T − x̄_R,   SE = √(s_T²/n_T + s_R²/n_R) with Welch's DF, or s_p·√(1/n_T + 1/n_R), DF = n_T + n_R − 2
Ratio (Fieller):  at each limit ρ, t = (x̄_T − ρ·x̄_R)/SE(ρ),   SE(ρ)² = s_T²/n_T + ρ²s_R²/n_R
Ratio by logs:    the difference test on ln y, its estimate and bounds given back by exp
2×2 crossover:    each subject's half difference (period 1 − period 2)/2, d̄₁ and d̄₂ by sequence
                  D = d̄_TR − d̄_RT,   SE = s_pd·√(1/n₁ + 1/n₂),   DF = n₁ + n₂ − 2
Interval:         [min(C, D_L), max(C, D_U)] at 100(1 − α)%,   D_L, D_U the 100(1 − 2α)% bounds
```

- **The interval for equivalence** is Berger and Hsu's: C is 0 (1 for a ratio), or the nearer limit when the limits do not hold 0; the difference is equivalent exactly when this interval lies within the limits. "Between the limits" also prints the 100(1 − 2α)% interval [D_L, D_U].
- **Limits as multiples of the target** (1-sample) are δ·target.
- **Fieller's bounds** are the ratios ρ at which a one-sided test just rejects; with Welch's degrees of freedom each ρ has its own.
- **The crossover's period effect** is period 2 minus period 1, −(d̄_RT + d̄_TR), and its carryover test compares the subjects' totals between the sequences, with SE from the totals' pooled standard deviation; both are two-sided t tests with n₁ + n₂ − 2 degrees of freedom. A subject missing a period is left out.

See [1-sample equivalence test](learn:equivalence-test-one-sample), [2-sample equivalence test](learn:equivalence-test-two-sample), [paired equivalence test](learn:equivalence-test-paired) and [2×2 crossover equivalence test](learn:equivalence-test-crossover).

## Power and sample size

The power of a test is the chance it rejects the null hypothesis when the true effect is e: 1 − β at size n and level α. Given two of sample sizes, effects and power values, StatLab works out the third. A two-sided test adds the chance of rejecting on each side, each at α/2.

```formula
1-sample Z:       λ = e·√n/σ,   power = Φ(λ − z_α)  (greater),   Φ(−z_α − λ)  (less)
1-sample t:       λ = e·√n/σ,   DF = n − 1,   power = P(T′ > t_α; DF, λ),   T′ noncentral t
Paired t:         the 1-sample t on the differences, σ their standard deviation
2-sample t:       λ = e·√(n/2)/σ,   DF = 2n − 2,   n in each group
1 proportion:     power = Φ((p − p₀ − z_α·√(p₀(1 − p₀)/n)) / √(p(1 − p)/n))  (greater)
2 proportions:    p̄ = (p₁ + p₂)/2,   power = Φ((p₁ − p₂ − z_α·√(2p̄(1 − p̄)/n)) / √((p₁(1 − p₁) + p₂(1 − p₂))/n))
1 variance:       r = σ²/σ₀²,   power = P(χ²_{n−1} > χ²_{α, n−1}/r)  (greater)
2 variances (F):  r = σ₁²/σ₂²,   power = P(F_{n−1, n−1} > F_α/r)  (greater)
2 variances (Levene): ρ = σ₁/σ₂,   w = √(π/2 − 1)·√((ρ² + 1)/n),   power = Φ((ρ − 1)/w − t_{α, 2n−2})  (greater)
One-way ANOVA:    k levels,   λ = n·D²/(2σ²),   power = P(F′ > F_α; k − 1, k(n − 1), λ),   F′ noncentral F
Sample size:      the smallest whole n whose power reaches the target
Effect:           the e where the power equals the target, by Brent's method
```

- **One-way ANOVA's** D is the largest difference between two level means; its power is the least it can be for that D, with the other means halfway between the two.
- **Ratios** of standard deviations are squared for the variance's formulas; with "variances" they are taken as they are.
- **The actual power** is shown beside the target when the size is worked out: the smallest whole size reaches the target or just passes it.
- **A two-sided test** of a difference has the same power on either side, so its effect is given as positive; for proportions and variances both sides are given.
- **The noncentral t and F** are computed by StatLab itself: the noncentral t as an integral over the scale's distribution, in logarithms, so far tails keep their digits, and the noncentral F as a Poisson mixture of incomplete beta functions.

See [sample size for a 1-sample Z test](learn:sample-size-1-sample-z), [1-sample t](learn:sample-size-1-sample-t), [2-sample t](learn:sample-size-2-sample-t), [paired t](learn:sample-size-paired-t), [1 proportion](learn:sample-size-1-proportion), [2 proportions](learn:sample-size-2-proportions), [1 variance](learn:sample-size-1-variance), [2 variances](learn:sample-size-2-variances) and [one-way ANOVA](learn:sample-size-one-way-anova).

## Power and sample size for designs

The power of a 2-level design is the chance its t test of one effect, a factor's mean at its high level less its mean at its low level, rejects at level α when the effect is Δ. A design of c corner runs, r replicates and m center points (in each block when each replicate is a block, else in the whole design) estimates p terms besides the mean: for a factorial, the distinct effects up to the model's order once aliases are merged; for a Plackett-Burman design, the factors' main effects.

```formula
Runs:            N = r·c + m·(r if blocks, else 1)
Error DF:        ν = N − p − 1 − (r − 1 if blocks) − (1 if curvature and m > 0)
Effect's SE:     SE(Δ̂) = 2σ/√(r·c)
Noncentrality:   δ = Δ/SE(Δ̂) = (Δ/σ)·√(r·c)/2
Power:           P(T′ > t_{1−α/2, ν}; ν, δ) + P(T′ < −t_{1−α/2, ν}; ν, δ),   T′ noncentral t
Replicates:      the smallest whole r whose power reaches the target
Effect:          the Δ where the power equals the target, by Brent's method
```

- **Center points** add error degrees of freedom but not precision: the effect is a difference between the corner runs' means, so only replicates sharpen it.
- **No error left:** when ν is 0 or less, the design has no runs left to judge the effects by, and there is no power.
- **The curvature term** takes one degree of freedom for the center points' own mean; leave it out when the model will not test curvature.

See [sample size for a 2-level factorial design](learn:sample-size-2-level-factorial-design) and [a Plackett-Burman design](learn:sample-size-plackett-burman-design).

## Resampling

The bootstrap draws B resamples, each the size of its sample, with replacement, and works the statistic θ̂ out on each; the randomization test splits the pooled values into groups of the original sizes. The draws are NumPy's: `default_rng(seed)`, PCG64 seeded by SeedSequence, its `integers` for the bootstrap and `permutation` for shuffles.

```formula
Bootstrap SE:      SE* = √(Σ(θ̂*ᵦ − θ̄*)²/(B − 1))
Percentile:        θ̂*₍ₖ₎ the k-th smallest of the B resampled statistics, interpolated between neighbors
Two-sided:         [θ̂*₍B·α/2₎, θ̂*₍B(1 − α/2)₎]
Lower bound:       θ̂*₍B·α₎;   upper bound: θ̂*₍B(1 − α)₎
2-sample:          θ̂ = θ̂₁ − θ̂₂, each sample resampled on its own
Randomization:     D = statistic of the first group − statistic of the second
Exact:             every one of the C(n₁ + n₂, n₁) splits,   p = #{splits as extreme as D}/C
Sampled:           R shuffles,   p = #{shuffles as extreme as D}/R,   SE(p) = √(p(1 − p)/R)
As extreme:        |D*| ≥ |D| (not equal),   D* ≤ D (less),   D* ≥ D (greater)
```

- **The interval** has no end when its position is below 1, which happens when B·α/2 < 1: more resamples are needed.
- **Exact or sampled:** by default every split is tried when there are at most a million of them (and the work stays within 20 million values); otherwise, or when shuffles are chosen, R random shuffles.
- **Ties** in "as extreme" are taken within 2⁻⁴⁶ of the largest value, so a split that equals D in exact arithmetic counts even when rounding parts them.
- **The seed** fixes the draws: the same data, settings and seed give the same resamples, in the app and in Show code's NumPy.

See [1-sample bootstrap](learn:bootstrap-one-sample), [2-sample bootstrap](learn:bootstrap-two-sample) and [randomization test](learn:randomization-test).

## Control charts

Each chart has a center line and limits 3 standard deviations away. The constants d₂, d₃ and c₄ depend on the subgroup size n; StatLab computes them exactly, and the [control chart constants](learn:control-chart-constants) page tabulates them.

### Charts for subgroups

μ is the mean of all the observations and σ the standard deviation within subgroups. For a subgroup of n values:

| Chart | Center line | Limits |
| --- | --- | --- |
| Xbar | μ | μ ± 3σ/√n |
| R | d₂σ | d₂σ ± 3d₃σ, not below 0 |
| S | c₄σ | c₄σ ± 3σ√(1 − c₄²), not below 0 |

With subgroups of equal size these are the familiar x̄̄ ± A₂R̄, D₃R̄ to D₄R̄, and so on. σ within comes from one of three estimates; each subgroup i has nᵢ values, range Rᵢ and standard deviation sᵢ, and only subgroups of 2 or more values count:

```formula
Rbar:   σ̂ = Σ fᵢRᵢ/d₂(nᵢ) / Σ fᵢ
        fᵢ = d₂(nᵢ)² / d₃(nᵢ)²
Sbar:   σ̂ = Σ hᵢsᵢ/c₄(nᵢ) / Σ hᵢ
        hᵢ = c₄(nᵢ)² / (1 − c₄(nᵢ)²)
Pooled: σ̂ = sₚ / c₄(d + 1)
        sₚ = √(Σ(nᵢ − 1)sᵢ² / d)
        d = Σ(nᵢ − 1)
```

When every subgroup has the same size, the weights cancel: Rbar gives σ̂ = R̄/d₂ and Sbar gives σ̂ = s̄/c₄.

### Charts for individuals

The moving range is the absolute difference between each value and the one before, MRᵢ = |xᵢ − xᵢ₋₁|. With μ the mean of the values:

```formula
σ̂ = MR̄ / 1.128
I chart: μ ± 3σ̂
MR chart: center MR̄, upper limit 3.267MR̄
```

### Attributes charts

For a subgroup of size n:

| Chart | Plots | Center line | Limits |
| --- | --- | --- | --- |
| P | proportion defective | p̄ = total defective / total inspected | p̄ ± 3√(p̄(1 − p̄)/n), within 0 and 1 |
| NP | number defective | np̄ | np̄ ± 3√(np̄(1 − p̄)), within 0 and n |
| C | number of defects | c̄, the mean count | c̄ ± 3√c̄, not below 0 |
| U | defects per unit | ū = total defects / total units | ū ± 3√(ū/n), not below 0 |

The patterns that signal a special cause are in [tests for special causes](learn:special-cause-tests).

### Time-weighted charts

Each subgroup mean x̄ᵢ (a single value when every subgroup has one) is weighed against a target μ₀, given or the mean of every value, and a standard deviation σ, given or estimated within subgroups as the Shewhart charts do (for single values, the average moving range over d₂(2) = 1.128):

```formula
Moving average of span w:  Mᵢ = (x̄ᵢ + x̄ᵢ₋₁ + … + x̄ᵢ₋ᵥ₊₁)/wᵢ,   limits μ₀ ± L·σ·√(Σ 1/nⱼ)/wᵢ
EWMA of weight λ:  zᵢ = λx̄ᵢ + (1 − λ)zᵢ₋₁ from z₀ = μ₀,   Var(zᵢ) = λ²σ²/nᵢ + (1 − λ)²Var(zᵢ₋₁) from 0,   limits μ₀ ± L√Var(zᵢ)
CUSUM:  Zᵢ = (x̄ᵢ − μ₀)/(σ/√nᵢ),   Sᴴᵢ = max(0, Sᴴᵢ₋₁ + Zᵢ − k),   Sᴸᵢ = max(0, Sᴸᵢ₋₁ − Zᵢ − k),   a signal past h
```

wᵢ is the number of means in Mᵢ, fewer than w at the start, so the first limits are wider. With subgroups of one size n the EWMA's variance is (σ²/n)·λ/(2 − λ)·[1 − (1 − λ)²ⁱ], and its limits widen toward μ₀ ± Lσ√(λ/((2 − λ)n)). The CUSUM's sums are drawn times σ/√n against ±h·σ/√n when every subgroup has n values, and in standard deviations against ±h when they differ; where Sᴴ first passes h after N periods above 0, the new mean is estimated as μ₀ + kσ/√n + Sᴴσ/(N√n), and likewise below. Defaults: w = 3, λ = 0.2, L = 3, k = 0.5 and h = 4. See the [moving average chart](learn:moving-average-chart), the [EWMA chart](learn:ewma-chart) and the [CUSUM chart](learn:cusum-chart).

### Charts for large samples, short runs and between/within variation

```formula
Laney P′:  zᵢ = (pᵢ − p̄)/√(p̄(1 − p̄)/nᵢ),   σ_z = MR̄_z/d₂(2),   limits p̄ ± 3·σ_z·√(p̄(1 − p̄)/nᵢ)
Laney U′:  zᵢ = (uᵢ − ū)/√(ū/nᵢ),   σ_z = MR̄_z/d₂(2),   limits ū ± 3·σ_z·√(ū/nᵢ)
Z-MR:  zᵢ = (xᵢ − x̄ₚ)/σ̂ₚ for row i of part p,   limits 0 ± 3;   moving ranges of z within runs, limits d₂(2) ± 3d₃(2)
I-MR-R/S:  σ̂_x̄ = MR̄(x̄)/d₂(2),   limits x̄̄ ± 3σ̂_x̄;   σ̂_between = √max(0, σ̂²_x̄ − σ̂²_within·mean(1/nᵢ))
Zone:  zᵢ = (x̄ᵢ − μ)/(σ/√nᵢ),   score 0, 2, 4, 8 for |z| ≤ 1, ≤ 2, ≤ 3, > 3, summed on one side of μ;   a signal at 8
```

MR̄_z is the average moving range of the z-scores, and d₂(2) = 2/√π = 1.12838. σ_z = 1 gives the ordinary P or U chart. Z-MR's σ̂ₚ is one σ for every part from every run's moving ranges (constant), the same on the logarithms of the data (relative to size), each part's own (by part) or each run's own (by run), each MR̄/d₂(2), or given. I-MR-R/S draws the subgroup means on an I chart, their moving ranges on an MR chart and the ranges or standard deviations within on an R or S chart with σ̂_within by Rbar, Sbar or the pooled standard deviation. The zone chart's score restarts when a point crosses μ, and after a signal unless asked not to. See the [Laney P′ chart](learn:laney-p-chart), the [Laney U′ chart](learn:laney-u-chart), the [Z-MR chart](learn:z-mr-chart), the [I-MR-R/S chart](learn:i-mr-r-s-chart) and the [zone chart](learn:zone-chart).

### Charts for rare events and for several variables

```formula
G chart:  p̂ = 1/(ḡ + 1) from the baseline's gaps g;   q(P) = ln(1 − P)/ln(1 − p̂) − 1;   LCL = max(0, q(a)), CL = q(½), UCL = q(1 − a), a = Φ(−K)
T chart:  Weibull fit by maximum likelihood (shape β, scale η);   q(P) = η·(−ln(1 − P))^(1/β) at P = a, ½ and 1 − a;   exponential: β = 1, η = t̄
T²:  T²ᵢ = n(x̄ᵢ − x̄̄)ᵀS⁻¹(x̄ᵢ − x̄̄);   individuals in Phase I: UCL = (m − 1)²/m · Beta(1 − α; p/2, (m − p − 1)/2);   Phase II: p(m + 1)(m − 1)/(m² − mp) · F(1 − α; p, m − p)
Generalized variance:  |Sᵢ| of each subgroup;   CL = b₁|Σ|,   limits |Σ|(b₁ ± K√b₂), the lower at least 0
MEWMA:  Zᵢ = λ(xᵢ − μ) + (1 − λ)Zᵢ₋₁,   T²ᵢ = Zᵢᵀ Σ_Zᵢ⁻¹ Zᵢ,   Σ_Zᵢ = λ[1 − (1 − λ)²ⁱ]/(2 − λ) · Σ;   a signal above h
```

ḡ is the mean of the baseline's gaps (every point's when no baseline is given), the opportunities between events; K = 3 gives each tail Φ(−3) = 0.00135, as an ordinary chart's. b₁ = ∏ⱼ(n − j)/(n − 1)ᵖ and b₂ = ∏ⱼ(n − j)·[∏ⱼ(n − j + 2) − ∏ⱼ(n − j)]/(n − 1)²ᵖ over j = 1 to p, as Montgomery gives them; |Σ| is given, or the mean of the subgroups' |S| over b₁. With subgroups, T²'s Phase I limit is p(m − 1)(n − 1)/(mn − m − p + 1) · F(1 − α; p, mn − m − p + 1); with μ and Σ known exactly it is χ²(1 − α; p), and the center line is each limit's median, at ½ in place of 1 − α. The MEWMA's h for an in-control average run length is found by Runger and Prabhu's Markov chain on the noncentral chi-square; each signal names the variable whose standardized deviation is largest. See the [G chart](learn:g-chart), the [T chart](learn:t-chart-rare-events), the [T² chart](learn:t-squared-chart), the [generalized variance chart](learn:generalized-variance-chart) and the [MEWMA chart](learn:mewma-chart).

## Acceptance control chart

With σ the standard deviation within subgroups (given, or estimated as for the Xbar chart) and n a subgroup's size, the acceptable process levels sit z(p₁)σ inside each specification limit, and the acceptance control limits a further z(α)σ/√n out:

```formula
UAPL = USL − z(p₁)σ,   LAPL = LSL + z(p₁)σ
UACL = UAPL + z(α)σ/√n,   LACL = LAPL − z(α)σ/√n
n = ⌈((z(α) + z(β)) / (z(p₁) − z(p₂)))²⌉
```

z(q) is the upper q point of the standard normal. With a rejectable fraction p₂ and a risk β of missing it, the rejectable levels sit z(p₂)σ inside the limits and n is the subgroup size that meets both risks. Each mean's expected fraction beyond the specification is Φ((LSL − x̄)/σ) + Φ((x̄ − USL)/σ). With one limit the chart has one line. See [the acceptance control chart](learn:acceptance-control-chart).

## Pre-Control

With the tolerance T = USL − LSL, the Pre-Control lines sit at LSL + T/4 and USL − T/4: green between them, yellow out to the limits, red beyond. With an upper limit alone the line is halfway from the target m (0 if none) to the limit, m + (USL − m)/2; with a lower limit alone, halfway from the limit to the target. For a normal process with zone chances g, y_L, y_U, r_L and r_U and r = r_L + r_U, a pair of consecutive pieces:

```formula
P(continue) = g² + 2g(y_L + y_U)
P(adjust) = y_L² + y_U²
P(stop) = 2·y_L·y_U + 1 − (1 − r)²
P(qualify at once) = g⁵
```

Centered at a given Cpk c, σ = T/(6c), or (USL − m)/(3c) and (m − LSL)/(3c) for one limit. The chance of catching a drift puts the mean on the nearer Pre-Control line: 1 − P(continue) there. The guidance aims for about six pairs between signals. See [Pre-Control](learn:pre-control).

## Process capability

LSL and USL are the specification limits, T the target and μ the process mean. Capability indices (Cp, Cpk) use σ within; performance indices (Pp, Ppk) use the overall standard deviation s. With K = 6, the usual process spread:

```formula
Cp = (USL − LSL) / (K σ)
CPL = (μ − LSL) / (K/2 σ)
CPU = (USL − μ) / (K/2 σ)
Cpk = min(CPL, CPU)
Cpm = min(T − LSL, USL − T) / (K/2 τ)
τ = √(Σ(x − T)² / N)
```

Pp, PPL, PPU and Ppk are the same formulas with s in place of σ. With a single specification limit, only that side's index is computed.

- **Expected PPM** out of specification, from the normal tails: 10⁶ × Φ((LSL − μ)/σ) below and 10⁶ × (1 − Φ((USL − μ)/σ)) above. **Observed PPM** counts the values beyond each limit, per million.
- **Z.Bench** = Φ⁻¹(1 − P), where P is the expected total proportion out of specification (no 1.5 shift).
- **σ within for single values**: the average moving range divided by 1.128 (the default), the median moving range divided by 0.954, or the square root of the mean squared successive difference, √(½ Σdᵢ²/m) over the m differences, divided by its own unbiasing constant.
- **Confidence intervals**, with ν the degrees of freedom of the σ used (N − 1 for s) and α split between the two ends. Cp and Pp use the chi-square distribution, Cpk and Ppk Bissell's normal approximation with z from the standard normal, and Cpm the chi-square with its own ν:

```formula
Cp lower = Cp √(χ²(α/2, ν) / ν)
Cp upper = Cp √(χ²(1 − α/2, ν) / ν)
Cpk ± z √(1/(9N) + Cpk²/(2ν))
Cpm: ν = N(1 + a²)² / (1 + 2a²)
     a = (x̄ − T) / s
```

[Cp, Cpk, Pp and Ppk](learn:cp-cpk-pp-ppk) explains what the indices mean and when they differ.

### Capability beyond the normal

**Nonnormal.** The fitted distribution's percentiles X_p take the place of μ ± 3σ:

```formula
Pp = (USL − LSL) / (X₀.₉₉₈₆₅ − X₀.₀₀₁₃₅)
PPL = (X₀.₅ − LSL) / (X₀.₅ − X₀.₀₀₁₃₅)
PPU = (USL − X₀.₅) / (X₀.₉₉₈₆₅ − X₀.₅)
```

Expected PPM is 10⁶ F(LSL) below and 10⁶ (1 − F(USL)) above, from the fitted distribution F. **Nonparametric** uses the same formulas with the data's own percentiles, at rank p(N + 1) between the sorted values, and bounds the share outside with the Clopper-Pearson upper limit for the x values observed outside: the p where P(X ≤ x) = 1 − level for X binomial with N trials.

**Between/within.** With k subgroup means x̄ᵢ of nᵢ values each, their average moving range MR̄ and σ_W within:

```formula
σ_B = √max(0, (MR̄/d₂(2))² − σ_W² · mean(1/nᵢ))
σ_B/W = √(σ_B² + σ_W²)
```

and Cp, Cpk take σ_B/W. **Batch** takes the one-way random-effects analysis of variance, with n₀ = (N − Σnᵢ²/N)/(k − 1):

```formula
σ_W² = MSW
σ_B² = max(0, (MSB − MSW) / n₀)
σ_total = √(σ_B² + σ_W²)
```

**Binomial.** With d defectives in N items, p̂ = d/N, the Clopper-Pearson interval from the beta distribution and the process Z = Φ⁻¹(1 − p̂). **Poisson.** With c defects on U units, DPU = c/U, its exact interval χ²(α/2, 2c)/(2U) to χ²(1 − α/2, 2c + 2)/(2U), the yield e^(−DPU) and DPMO = 10⁶ DPU/m for m opportunities on each unit.

**Box-Cox.** For λ ≠ 0, y = (x^λ − 1)/λ, and y = ln x for λ = 0. The best λ maximizes the profile log-likelihood:

```formula
ℓ(λ) = −(N/2) ln(σ̂²(λ)) + (λ − 1) Σ ln x
```

where σ̂²(λ) is the variance (divided by N) of the transformed values; the 95% interval holds the λ with ℓ(λ) ≥ ℓ(λ̂) − χ²(0.95, 1)/2. By default λ̂ is rounded to the nearest 0.5, and the capability is that of x^λ (ln x at 0) against the limits transformed the same way. See [the Box-Cox transformation](learn:box-cox-transformation).

### Distribution identification, Johnson and automated capability

**Individual distribution identification.** Each distribution is fitted by maximum likelihood, except that the normal and the lognormal take the n − 1 standard deviation. A threshold ε (the 3-parameter forms, and the exponential's second parameter) is the highest maximum of the likelihood inside its range; where the likelihood only climbs without limit toward the smallest value, ε is held where its own fit expects the smallest of n values to fall. The goodness of fit is the Anderson-Darling statistic, F being the fitted distribution:

```formula
A² = −n − (1/n) Σᵢ (2i − 1) [ln F(x₍ᵢ₎) + ln(1 − F(x₍ₙ₊₁₋ᵢ₎))]
```

Its p-value is read, by a straight line in A², from the tables of D'Agostino and Stephens (Goodness-of-Fit Techniques, 1986), after their correction for the size:

```formula
Weibull and extreme values   A²(1 + 0.2/√n)
exponential                  A²(1 + 0.6/n)        2-parameter   A²(1 + 5.4/n − 11/n²)
logistic and loglogistic     A²(1 + 0.25/n)       gamma         A², by its shape
```

The normal, the lognormal and the transformations take the formula of the [normality test](learn:normality-test), and the 3-parameter Weibull the table of Lockhart and Stephens (1994) by 1/shape. Beyond a table's ends the p-value is a bound, such as "> 0.25". Whether a threshold earns its place is tested by twice the rise in the log-likelihood it brings, against χ² with 1 degree of freedom, and for the exponential by the exact chance P = ((x̄ − x₍₁₎)/x̄)ⁿ⁻¹. See [individual distribution identification](learn:individual-distribution-identification).

**Johnson transformation.** For a z, take the data's values at −3z, −z, z and 3z on the normal scale (the value for ζ is that of rank nΦ(ζ) + ½, interpolated), and m = x₃ − x₁, n = x₋₁ − x₋₃ and p = x₁ − x₋₁. Below 1 the ratio mn/p² gives the bounded curve SB, above 1 the unbounded curve SU, and at 1 the lognormal curve SL:

```formula
SB:  y = γ + η ln((x − ε)/(λ + ε − x)),   A = (1 + p/m)(1 + p/n),   r = p²/(mn) − 1
     η = z / cosh⁻¹(½√A)                  γ = η sinh⁻¹((p/n − p/m) √(A − 4) / (2r))
     λ = p √((A − 2)² − 4) / r            ε = (x₋₁ + x₁)/2 − λ/2 + p(p/n − p/m)/(2r)

SU:  y = γ + η sinh⁻¹((x − ε)/λ),         s = (m + n)/p,            r = mn/p² − 1
     η = 2z / cosh⁻¹(s/2)                 γ = η sinh⁻¹((n − m)/(2p√r))
     λ = 2p√r / ((s − 2)√(s + 2))         ε = (x₋₁ + x₁)/2 + (n − m)/(2(s − 2))

SL:  y = γ + η ln(x − ε)
     η = 2z / ln(m/p)                     γ = η ln((m/p − 1)/(p√(m/p)))
     ε = (x₋₁ + x₁)/2 − (p/2)(m/p + 1)/(m/p − 1)
```

StatLab tries z from 0.25 to 1.25 by 0.01, passes over a z whose outer values lie beyond the data or whose curve does not cover them all, and keeps the curve whose values have the smallest A² against a normal, if its p-value is above the criterion (0.1 by default). See [the Johnson transformation](learn:johnson-transformation).

**Automated capability.** The method is the first whose Anderson-Darling p-value is above α, in this order: normal, Weibull, lognormal, smallest and largest extreme value, gamma, logistic, loglogistic, exponential, 3-parameter Weibull, 2-parameter exponential, Box-Cox (λ rounded to 0.5) and Johnson; when none is, the data's own percentiles. A distribution's Pp and Ppk come from its percentiles as in [capability beyond the normal](learn:capability-analysis-nonnormal), and a transformation's from the normal formulas on the transformed values and limits. The I chart of a method other than the normal is drawn on the normal scores Φ⁻¹(F(x)), so that a skewed but steady process does not look unsteady. See [automated capability](learn:capability-automated).

## Tolerance intervals and acceptance sampling

**Tolerance intervals.** With N values, mean x̄ and standard deviation s, the normal method's interval x̄ ± k₂s covers at least a proportion P of the population with confidence γ. k₂ is exact, solved from Odeh, Chou and Owen's integral, with ν = N − 1 and r(z) the half-width with Φ(z + r) − Φ(z − r) = P:

```formula
γ = √(2N/π) ∫₀^∞ Q_χ²(ν r(z)² / k₂², ν) e^(−N z²/2) dz
```

Most tables print Howe's approximation k₂ ≈ z₍₁₊P₎/₂ √(ν(1 + 1/N)/χ²(1 − γ, ν)), a little narrower for small N. A one-sided bound x̄ − k₁s (or x̄ + k₁s) takes k₁ = t′(γ; ν, z_P √N)/√N, the γ quantile of the noncentral t. The nonparametric interval runs from the r-th smallest to the r-th largest value, the largest r whose coverage, a beta variable Beta(N + 1 − 2r, 2r), reaches P with chance at least γ:

```formula
P(coverage ≥ P) = I₁₋P(2r, N + 1 − 2r)
```

and a one-sided bound takes the r-th value from its end with Beta(N + 1 − r, r). When even r = 1 falls short, the interval is the smallest to the largest value, with the confidence that gives. See [tolerance intervals](learn:tolerance-intervals).

**Acceptance sampling by attributes.** A plan takes n items and accepts the lot with c or fewer defectives. The chance of acceptance at a fraction defective p is binomial, hypergeometric for a lot of N items holding round(pN) defectives, or Poisson with mean np for defects per unit:

```formula
Pa(p) = Σ_{d ≤ c} C(n, d) pᵈ (1 − p)ⁿ⁻ᵈ
AOQ(p) = p Pa(p) (N − n) / N
ATI(p) = n + (1 − Pa(p)) (N − n)
```

The plan StatLab creates is the smallest c, and for it the smallest n, with Pa(RQL) ≤ β and Pa(AQL) ≥ 1 − α. The AOQL is the largest AOQ, where Pa(p) = n p f(p) with f the chance of exactly c defectives in n − 1 (Poisson: at np).

**By variables**, against one specification limit, the lot is accepted when (limit − x̄)/σ, or (limit − x̄)/s, is at least k:

```formula
k = (z_AQL z_β + z_RQL z_α) / (z_α + z_β)
n = ((z_α + z_β) / (z_AQL − z_RQL))²
Pa(p) = Φ(√n (z_p − k))
```

with z_p the upper p point of the standard normal, when σ is known. When σ is estimated, Pa(p) = P(T′ > k√n) exactly, T′ the noncentral t with n − 1 degrees of freedom and noncentrality z_p√n; the plan is the smallest n whose k with Pa(AQL) = 1 − α gives Pa(RQL) ≤ β, searched from Wallis's approximation n ≈ ((z_α + z_β)/(z_AQL − z_RQL))² (1 + k²/2). See [acceptance sampling](learn:acceptance-sampling).

## OEE calculator

With the planned production time P, the downtime D, the run time R = P − D, the ideal cycle time c, the total count N and the good count G, each count of parts turned into time at the ideal cycle:

```formula
Availability = R / P
Performance = c·N / R
Quality = c·G / (c·N)  (G / N with one ideal cycle time)
OEE = availability × performance × quality = c·G / P
```

The overall figures sum P, R, c·N and c·G over the rows before dividing. The losses in time: breakdowns and setups (D); speed losses R − c·N, of which the small stops given and reduced speed the rest; quality losses c·(N − G), of which the startup rejects given and production rejects the rest; and the fully productive time c·G. See [the OEE calculator](learn:oee-calculator).

## Run chart

The center line is the median of the points. With m points above the median and n on or below it, N in all, the expected number of runs E and its variance V are, about the median:

```formula
E = 1 + 2mn/N
V = 2mn(2mn − N) / (N²(N − 1))
```

and up or down:

```formula
E = (2N − 1) / 3
V = (16N − 29) / 90
```

Each test turns its count of runs into z = (runs − E)/√V and gives two one-sided p-values: few runs about the median point to clustering, many to mixtures; few runs up or down point to trends, many to oscillation. The normal approximation needs about 10 points or more. See the [run chart](learn:run-chart).

## Chunky-data check

A recorded value is a whole number of measurement increments δ, so a range can only be 0, δ, 2δ, 3δ… The check counts how many of these possible values fall within the range chart's limits, from 0 (or from the lower limit, for subgroups of 7 or more) up to the upper limit, D₄R̄ for subgroups of equal size or 3.267MR̄ for moving ranges. Following Wheeler, the data are chunky when the count is 3 or fewer for moving ranges and subgroups of 2, or 4 or fewer for subgroups of 3 or more. See the [chunky-data check](learn:chunky-data-check).

## Gage R&R (crossed)

A crossed study has a parts, b operators and n trials: every operator measures every part n times. The ANOVA method fits the two-way analysis of variance of parts, operators and their interaction and turns its mean squares into variance components; a negative one is 0:

```formula
Repeatability:   σ²(repeatability) = MS(error)
Interaction:     σ²(part × operator) = (MS(part × operator) − MS(error)) / n
Operator:        σ²(operator) = (MS(operator) − MS(part × operator)) / (a·n)
Part:            σ²(part) = (MS(part) − MS(part × operator)) / (b·n)
Gage:            σ²(gage) = σ²(repeatability) + σ²(operator) + σ²(part × operator)
```

When the interaction's p-value is at least α (0.05 by default) it is pooled into the error and the table is fitted again without it, so the operator's and part's components subtract MS(error). The Xbar and R method takes the ranges instead, with d₂*(g, m) the constant for g ranges of m values:

```formula
Repeatability:   R̄ / d₂*(a·b, n)
Reproducibility: √((R(operators) / d₂*(1, b))² − σ²(repeatability)/(a·n))
Part:            R(parts) / d₂*(1, a)
```

- **Study Var** is k standard deviations (k = 6 by default), **%Study Var** = 100·σ(source)/σ(total), **%Contribution** = 100·σ²(source)/σ²(total), and **%Tolerance** = 100·k·σ(source)/(USL − LSL), or with one limit 100·(k/2)·σ(source) over the limit's distance from the mean.
- **With a historical σ** at least σ(gage), σ(total) is the historical σ and σ(part) = √(σ²(total) − σ²(gage)), so %Study Var compares the gage with the process's own variation.
- **Number of distinct categories** = ⌊1.41·σ(part)/σ(gage)⌋, at least 1.

See [gage R&R (crossed)](learn:gage-rr-crossed).

## Gage R&R (nested)

A nested study has o operators, each measuring p parts of their own n times; in a destructive test the n readings of a part are separate pieces taken to be alike. The nested analysis of variance has no interaction, and tests operators over the parts' mean square:

```formula
Operator:        SS = p·n·Σ(ȳᵢ − ȳ)²,          DF = o − 1,         F = MS(operator) / MS(part(operator))
Part(operator):  SS = n·ΣΣ(ȳᵢⱼ − ȳᵢ)²,         DF = o·(p − 1),     F = MS(part(operator)) / MS(error)
Repeatability:   SS = ΣΣΣ(yᵢⱼₖ − ȳᵢⱼ)²,       DF = o·p·(n − 1)
Repeatability:   σ²(repeatability) = MS(error)
Reproducibility: σ²(reproducibility) = (MS(operator) − MS(part(operator))) / (p·n)
Part:            σ²(part) = (MS(part(operator)) − MS(error)) / n
```

A negative component is 0. Study variation, %Study Var, %Contribution, %Tolerance, a historical σ and the number of distinct categories follow the crossed study's rules above. See [gage R&R (nested)](learn:gage-rr-nested).

## Expanded gage R&R

The study's factors (parts, operators and any others, each random or fixed, crossed or nested) and the terms chosen make a linear model of the readings, fitted by least squares. Each term s has its adjusted sum of squares, y′Hₛy, what the fit loses without it, on dfₛ degrees of freedom; with Zₜ the columns of ones and zeros that say which level of term t each reading is at, and a term random when it holds a random factor:

```formula
E(MSₛ) = σ² + Σ cₛₜ·σ²(t) over the random terms t,     cₛₜ = tr(Zₜ′HₛZₜ) / dfₛ     (plus its own effects, if s is fixed)
MS(error) = σ²(repeatability);   MSₛ = E(MSₛ) for every random term, solved for the σ²(t)
fixed term with a combinations of levels:   φ = Σα² / a     in place of a variance
F = MSₛ / M,   M = Σaᵢ·MSᵢ with the same expectation as MSₛ when s does nothing
DF of M = M² / Σ[(aᵢ·MSᵢ)² / dfᵢ]     (Satterthwaite; exact when M is one mean square)
```

Interactions whose p-value is at least α leave together, unless one that stays contains them, and the rest are fitted again. A negative variance is 0. Part-to-part is the sum over the terms made of the process's factors alone, reproducibility the sum over the others, and the evaluation follows the crossed study's rules above; a balanced study of parts and operators gives the crossed or the nested study's numbers. See [expanded gage R&R](learn:gage-rr-expanded).

## EMP crossed

Wheeler's EMP method judges a crossed study (b operators each measuring a parts n times) by how well the measurement can follow the process. The variance components are the crossed study's (ANOVA with the interaction pooled when its p-value is at least α, or Xbar and R), with σₑ the test-retest (repeatability) standard deviation on ν degrees of freedom (the error's, or Patnaik's for Xbar and R):

```formula
Probable error:        PE = Φ⁻¹(0.75)·σₑ = 0.6745·σₑ
No bias:               ICC = σ²(part) / (σ²(part) + σₑ²)
With bias:             ICC = σ²(part) / (σ²(part) + σₑ² + σ²(operator))
With interaction:      ICC = σ²(part) / (σ²(part) + σₑ² + σ²(operator) + σ²(part × operator))
Attenuation:           1 − √ICC
Classes:               first ICC ≥ 0.8, second ≥ 0.5, third ≥ 0.2, fourth below
Effective increments:  0.1·PE, 0.22·PE (smallest), 2.2·PE (largest)
```

The recommended increment is the power of ten at or above 0.22·PE; without a given increment, the data's increment is one unit of the last decimal place they use. The repeatability chart plots each operator's range for each part between D₃R̄ and D₄R̄ (or, from 9 trials, the standard deviation between B₃s̄ and B₄s̄); the signal-to-noise chart plots the averages against x̄ ± 3σ̂/√n, with σ̂ = R̄/d₂ or s̄/c₄. The analysis of main effects puts each operator's average against x̄ ± h·σₑ·√((b − 1)/(b·a·n)), with h the exact critical value of the analysis of means (Nelson, 1983) for b operators on ν degrees of freedom; the analysis of mean ranges puts each operator's mean range against the α/(2b) and 1 − α/(2b) points of Beta(ν′/2, (b − 1)ν′/2) for R̄ⱼ²/ΣR̄ᵢ² (Wludyka and Nelson, 1997), with ν′ Patnaik's degrees of freedom of one operator's ranges (with two operators, α/2 on each side; from 9 trials, s²ⱼ on a(n − 1) degrees of freedom). See [EMP crossed](learn:emp-crossed).

## Gage run chart

The chart plots each reading by part, each operator's in the order taken, about the mean of all N readings. With yᵢⱼₖ the k-th reading of part i by operator j:

```formula
Range:        Rᵢⱼ = max_k yᵢⱼₖ − min_k yᵢⱼₖ     (2 or more readings)
Average:      R̄ = mean of the Rᵢⱼ
Upper limit:  D₄R̄,  D₄ = 1 + 3·d₃(m)/d₂(m)      (m readings of every part by every operator)
Trial mean:   mean over i and j of yᵢⱼₖ, for each k
```

A range above D₄R̄ is a repeat that disagrees more than the rest of the study explains. There is no test. See the [gage run chart](learn:gage-run-chart).

## Gage linearity and bias

Each of n readings yᵢ of a reference part with value xᵢ has a bias dᵢ = yᵢ − xᵢ, worked in decimal as the values are written. The biases are regressed on the references by least squares:

```formula
Line:          d = a + b·x,   s = √(SSE / (n − 2)),   t = b / SE(b) and a / SE(a),  DF = n − 2
Band (95%):    a + b·x ± t(0.975, n − 2)·s·√(1/n + (x − x̄)²/Sxx)
Range method (the default, for k references of m readings each):
Level j:       d̄ⱼ = mean of its m biases,    t = d̄ⱼ / ((Rⱼ/d₂*(1, m))/√m),   DF = Patnaik's ν(1, m)
Average bias:  d̄ = mean of all n biases,     t = d̄ / (s_r/√n),    s_r = R̄/d₂*(k, m),   DF = ν(k, m)
Standard deviation method (and the average when the counts differ):
Level j:       d̄ⱼ = mean of its mⱼ biases,   t = d̄ⱼ / (sⱼ/√mⱼ),   DF = mⱼ − 1
Average bias:  d̄ = mean of all n biases,     t = d̄ / (s_r/√n),    s_r² = ΣΣ(dᵢⱼ − d̄ⱼ)² / (n − k)
With the process variation PV:  linearity = |b|·PV,   %linearity = 100·|b|,   %bias = 100·|d̄|/PV
```

A slope that differs from 0 means the bias changes over the range. See [gage linearity and bias](learn:gage-linearity-and-bias).

## Type 1 gage study

From n readings of one reference part with value x_m, their mean x̄ and standard deviation s, a tolerance T, a share K percent of it (20 by default) and a spread of L standard deviations (6 by default):

```formula
Bias:     x̄ − x_m,   t = (x̄ − x_m) / (s/√n),   DF = n − 1
Cg  = (K/100·T) / (L·s)
Cgk = (K/200·T − |x̄ − x_m|) / (L/2·s)
%Var(repeatability) = K / Cg,   %Var(repeatability and bias) = K / Cgk
%Resolution = 100·resolution / T
```

A common rule asks for Cg and Cgk of at least 1.33 and a resolution of at most 5% of T. See the [type 1 gage study](learn:type-1-gage-study).

## Attribute gage study

Each part with true value xⱼ was accepted aⱼ times in mⱼ checks. Its share is moved half a count toward 0.5 and turned into a normal score, and a line is fitted by least squares over the K parts accepted some of the time and the nearest part never and always accepted:

```formula
Pa′ = (a + 0.5)/m if 2a < m,   (a − 0.5)/m if 2a > m,   0.5 if 2a = m
z = Φ⁻¹(Pa′),   z = a₀ + b·x,   switch point x₅₀ = −a₀/b
Bias = L − x₅₀   (L the limit)
Width = (Φ⁻¹(0.995) − Φ⁻¹(0.005)) / |b|,   Repeatability = Width / 1.08
AIAG test (20 checks, 6 parts between, one each never and always):   t = 31.3·|Bias| / Repeatability,   DF = 19
Regression test:   t = (a₀ + b·L) / (s·√(1/K + (L − x̄)²/Sxx)),   DF = K − 2
Performance curve:   P(accept at x) = Φ(a₀ + b·x)
```

A positive bias puts the switch point below the limit. See the [attribute gage study](learn:attribute-gage-study).

## Attribute agreement analysis

Each of the appraisers rates each of n samples m times into k categories. For a set of n samples each rated m times, let x_sj be the ratings of sample s in category j and S_j = Σ_s x_sj. Fleiss' kappa for category j and overall, with the standard error under no agreement beyond chance:

```formula
κ_j = 1 − Σ_s x_sj(m − x_sj) / (nm(m − 1)·p_j(1 − p_j)),   p_j = S_j / (nm)
κ = 1 − Σ_s Σ_j x_sj(m − x_sj) / (nm(m − 1)·Σ_j p_j(1 − p_j))
SE(κ_j) = √(2/(nm(m − 1))),   SE(κ) = √(2/(nm(m − 1))·[(Σ p_j q_j)² − Σ p_j q_j(q_j − p_j)]) / Σ p_j q_j,   q_j = 1 − p_j
z = κ / SE(κ),   p = P(Z > z)
```

Within an appraiser the m ratings are their trials; between appraisers every rating of every appraiser counts. Against the standard, each trial is paired with the standard as two ratings (m = 2), and the kappas of the T trials averaged, Var = Σ Var / T². The percent of samples matched comes with Clopper and Pearson's interval, one-sided when every sample or none matched (then the lower bound at 100% is α^(1/n)). For ordered categories, Kendall's coefficient of concordance of the trials, with Rᵢ the sum of a sample's mid-ranks over the J trials and T the ties' Σ(t³ − t):

```formula
W = (12 Σ Rᵢ² − 3J²n(n + 1)²) / (J²n(n² − 1) − J·T),   χ² = J(n − 1)·W,   DF = n − 1
```

and against the standard each trial's Kendall's tau-b, averaged over the J trials, with z = τ̄/SE after τ̄ is moved 2/(Jn(n − 1)) toward 0 (but not past it), its p-value one-sided, P(Z ≥ z), and SE = √(2(2n + 5)) / (3√(Jn(n − 1))). See [attribute agreement analysis](learn:attribute-agreement-analysis).

## VDA 5 study

Each component becomes a standard uncertainty u: a standard deviation as it is, an expanded uncertainty U as U/k, limits ±a as a/√3, a resolution RE as RE/√12. Readings of a reference x_ref add their standard deviation s, a repeatability, and the bias |x̄ − x_ref|/√3. Of the resolution and repeatability components only the largest counts, among the system's for u_MS and among all for u_MP:

```formula
u_MS = √(Σ u² over the system's components),   U_MS = k·u_MS,   Q_MS = 2·U_MS / TOL
u_MP = √(Σ u² over every component),   U_MP = k·u_MP,   Q_MP = 2·U_MP / TOL
%RE = RE / TOL,   conformance zone from LSL + U_MP to USL − U_MP
```

TOL is USL − LSL, or the tolerance given; k is 2 by default, about 95% coverage. The study passes at Q_MS ≤ 15%, Q_MP ≤ 30% and %RE ≤ 5% unless other limits are given. See [the VDA 5 study](learn:vda-5-study).

## Multi-vari and variability charts

The values are grouped by the factors, outermost first, into cells, one for each combination of levels that has values. The families of variation are, at each factor, the range of its levels' centers (means or medians) within each level of the factor above it, averaged over the groups with two levels or more, and within the cells the average range of their values. On balanced data the variance components come from the random-effects analysis of variance, every factor random: each term's effect is its cell means less the effects of the terms inside it, and

```formula
SS_T = Σ over the rows of e_T²,   MS_T = SS_T / DF_T
E(MS_T) = σ²_e + Σ over the terms U that contain T of (N / cells_U)·σ²_U
```

solved from the innermost term out; nested, each factor is within the ones before it, and crossed, every factor and interaction is a term. With one value a cell, the deepest term stands in for the error. An estimate below 0 is shown as 0, and each share is of the total of the components so kept. See the [multi-vari chart](learn:multi-vari-chart) and the [variability chart](learn:variability-chart).

## Measurement agreement plot

Each pair of readings x₁ and x₂ is turned onto the line of agreement: u = (x₁ + x₂)/√2 along it and v = (x₂ − x₁)/√2 across it.

```formula
Band enclosing every point:   Δp = max u − min u,   Δm = max v − min v
Band of ±3 standard deviations:   Δp = 6·s_u,   Δm = 6·s_v
σ_m = s_d / √2,   σ_p = √(s_ā² − σ_m²/2),   t = d̄ / (s_d / √n) on n − 1 degrees of freedom
```

with d = x₂ − x₁ and ā the pairs' averages; Bhote's World Class Quality asks for Δp/Δm of 6 or more. See the [measurement agreement plot](learn:measurement-agreement-plot).

## Realistic tolerance parallelogram

The output Y is fitted on the cause X by least squares, ŷ = b₀ + b₁x with s on n − 2 degrees of freedom, and two lines are drawn parallel to it at ± h: h = k·s, the largest residual in size (enclosing every point), or the prediction interval's half-width at x̄, t(1 − α/2, n − 2)·s·√(1 + 1/n). With b₁ > 0

```formula
X_low = x̄ + (LSL + h − ȳ) / b₁,   X_high = x̄ + (USL − h − ȳ) / b₁
```

and with b₁ < 0 the limits swap ends. When 2h is at least the specification's width, no X keeps the band inside. See the [realistic tolerance parallelogram](learn:realistic-tolerance-parallelogram).

## Fitted line plot

A polynomial of degree d = 1, 2 or 3 in x fitted by least squares to the n rows where both columns have a number, with p = d + 1 coefficients:

```formula
ŷ = b₀ + b₁x + … + b_d x^d,   b = (XᵀX)⁻¹Xᵀy
SSE = Σ(yᵢ − ŷᵢ)²,   SST = Σ(yᵢ − ȳ)²,   SSR = SST − SSE
S = √(SSE / (n − p)),   R² = SSR / SST,   R²(adj) = 1 − (SSE / (n − p)) / (SST / (n − 1))
F = (SSR / d) / (SSE / (n − p)),   DF = d and n − p
SE(bₖ) = S·√[(XᵀX)⁻¹]ₖₖ,   t = bₖ / SE(bₖ),   DF = n − p
```

The sequential analysis of variance adds the powers one at a time, each term's F its drop in SSE over the error mean square of the fit it completes. With hᵢ the leverage of row i, the diagonal of X(XᵀX)⁻¹Xᵀ:

```formula
PRESS = Σ(eᵢ / (1 − hᵢ))²,   R²(pred) = 1 − PRESS / SST
rᵢ = eᵢ / (S·√(1 − hᵢ))
ŷ(x₀) ± t(1 − α/2, n − p)·S·√h₀   (the mean response)
ŷ(x₀) ± t(1 − α/2, n − p)·S·√(1 + h₀)   (one new observation),   h₀ = x₀ᵀ(XᵀX)⁻¹x₀
```

A row is flagged R when |rᵢ| > 2 and X when hᵢ > 3p/n. StatLab solves the fit by Householder QR in double-double arithmetic on x centred and scaled by a power of two, which reproduces the certified values of NIST's linear regression datasets to at least 13 digits. See [fitted line plot](learn:fitted-line-plot).

## Fit regression model

A linear model in k predictors fitted by least squares to the n rows where the response, every predictor and the weight have a value. A categorical predictor with levels L₁…L_m enters as m − 1 columns, (1, 0) indicators of L₂…L_m against L₁; squares and products are taken of the predictors as recorded, and a product with a categorical predictor multiplies by each of its indicator columns. With weights wᵢ (W = diag(w)) and p the coefficients kept:

```formula
b = (XᵀWX)⁻¹XᵀWy,   SSE = Σwᵢ(yᵢ − ŷᵢ)²,   SST = Σwᵢ(yᵢ − ȳ_w)²
S = √(SSE / (n − p)),   R² = 1 − SSE / SST,   R²(adj) = 1 − (SSE / (n − p)) / (SST / (n − 1))
SE(bⱼ) = S·√[(XᵀWX)⁻¹]ⱼⱼ,   t = bⱼ / SE(bⱼ),   VIFⱼ = [(XᵀWX)⁻¹]ⱼⱼ·Σwᵢ(xᵢⱼ − x̄ⱼ)²
Adj SS(term) = SSE(without the term's columns) − SSE = b_Jᵀ[(XᵀWX)⁻¹]_JJ⁻¹ b_J,   F = Adj MS / MSE
```

A column that, within 1e-9 of its spread, is a combination of the columns before it is aliased and left out. When rows repeat a setting of every predictor in the model, the m distinct settings split SSE into pure error and lack of fit:

```formula
SSPE = Σwᵢ(yᵢ − ȳ_setting)²,  DF = n − m;   SSLOF = SSE − SSPE,  DF = m − p;   F = MS(LOF) / MS(PE)
−2 ln L = n·ln(SSE / n) + n + n·ln 2π − Σ ln wᵢ
AICc = −2 ln L + 2(p + 1) + 2(p + 1)(p + 2)/(n − p − 2),   BIC = −2 ln L + (p + 1)·ln n
PRESS = Σwᵢ(eᵢ / (1 − hᵢ))²,   R²(pred) = 1 − PRESS / SST,   rᵢ = √wᵢ·eᵢ / (S·√(1 − hᵢ))
```

A row is flagged R when |rᵢ| > 2 and X when hᵢ > 3p/n. StatLab solves the fit by Householder QR in double-double arithmetic, each column scaled by a power of two. See [regression analysis](learn:regression-analysis).

Stepwise selection (Efroymson's method) tests each term of the current model by its adjusted F and each candidate by the F of the model with it; each step removes the term with the largest p-value when it is above α to remove, or else adds the candidate with the smallest p-value when it is at most α to enter (0.15 and 0.15; forward selection only adds, at 0.25, and backward elimination only removes, from every term, at 0.1). Kept hierarchical, a product or square enters only after its predictors and a predictor leaves only after its products and squares. Forward selection by AICc or BIC adds the candidate that lowers the criterion most, to the last step, and keeps the step with the lowest. Each step's model reports:

```formula
F(enter) = (SSE(without) − SSE(with)) / df_term / MSE(with),   F(remove) = Adj MS(term) / MSE
Cp = SSE / MSE(every candidate) − n + 2p
```

A row with every predictor but no response can be predicted at its setting x₀ (with t the 1 − α/2 point of Student's t on n − p degrees of freedom); it is beyond the data when x₀ᵀ(XᵀX)⁻¹x₀ is above every row's leverage. StatLab takes x₀ᵀ(XᵀWX)⁻¹x₀ as the sum of squares of R⁻ᵀx₀ from the QR, in double-double, so predictors far from 0 lose no digits.

```formula
ŷ₀ = x₀ᵀb,   SE(ŷ₀) = S·√(x₀ᵀ(XᵀWX)⁻¹x₀)
CI = ŷ₀ ± t·SE(ŷ₀),   PI = ŷ₀ ± t·S·√(1 + x₀ᵀ(XᵀWX)⁻¹x₀)
```

## General linear model

A response on factors, their interactions and covariates, fitted by least squares as in Fit regression model, but with each factor of m levels coded as m − 1 columns (1, 0, −1): the column of level j is 1 at level j, −1 at the last level and 0 elsewhere, so each coefficient is a level's departure from the unweighted average of its factor's levels, and the last level's is minus the sum of the others'. An interaction's columns are the products of its factors' columns, one for each combination of their levels but the last. The covariates come first, then each factor, then the interactions by size.

```formula
Adj SS(term) = SSE(without the term's columns) − SSE,   Seq SS(term) = SSE(terms above it) − SSE(with it)
F = (SS / DF) / MSE,   DF = the term's columns kept
```

A fitted (least squares) mean of a term's levels takes x₀ with every other factor's columns 0, so their levels count alike, and each covariate at its mean; with t the 1 − α/2 point of Student's t on the error's n − p degrees of freedom:

```formula
μ̂ = x₀ᵀb,   SE(μ̂) = S·√(x₀ᵀ(XᵀX)⁻¹x₀),   CI = μ̂ ± t·SE(μ̂)
```

Tukey's comparisons of a factor's k fitted means take each pair's difference d with its own SE(d) = S·√(dᵀ(XᵀX)⁻¹d) (Tukey-Kramer when the data are unbalanced) and the studentized range Q of k means on n − p degrees of freedom; the letters of the grouping follow Piepho's algorithm:

```formula
T = d / SE(d),   p = P(Q > |T|·√2),   d ± q(1 − α; k, n − p)·SE(d)/√2
```

Dunnett's comparisons take only the differences dⱼ of a factor's fitted means less the control's, each cⱼᵀb with cⱼ = xⱼ − x₀, and the largest of their T (or |T|). The correlations of the dⱼ are

```formula
ρᵢⱼ = cᵢᵀ(XᵀX)⁻¹cⱼ / √(cᵢᵀ(XᵀX)⁻¹cᵢ · cⱼᵀ(XᵀX)⁻¹cⱼ)
```

and when they are products ρᵢⱼ = λᵢλⱼ with every |λᵢ| ≤ 1, one-way ANOVA's integral for Dunnett's method gives the p-values and the critical value d exactly, with the interval dⱼ ± d·SE(dⱼ). One comparison is Student's t; two comparisons are products always (one-sided, when ρ ≥ 0); three are when √(ρ₁₂ρ₁₃/ρ₂₃) and its like are at most 1; any number are in a balanced design without covariates, where every ρ is ½, and with one factor alone. Where the correlations are not products within 10⁻¹², StatLab gives no comparison with the control rather than an approximate one.

When a column is aliased (a combination of the factors' levels never run, for example) the fitted means are not estimable and StatLab gives neither them nor their comparisons. See [general linear model](learn:general-linear-model).

## Mixed effects model

A response on fixed terms, coded as in the general linear model, and random terms, each a set of levels whose effects are normal draws with a variance of their own. A term that holds a random factor is random:

```formula
y = Xβ + Z₁u₁ + … + Z_r u_r + e,   uᵢ ~ N(0, σᵢ²I),   e ~ N(0, σ²I),   V = σ²I + Σ σᵢ²ZᵢZᵢᵀ
```

REML picks the variances that maximize the likelihood of the n − p contrasts of the data that do not depend on β, and ML those that maximize the full likelihood:

```formula
REML:  −2 ln L = (n − p)·ln 2π + ln|V| + ln|XᵀV⁻¹X| + (y − Xb)ᵀV⁻¹(y − Xb)
ML:    −2 ln L = n·ln 2π + ln|V| + (y − Xb)ᵀV⁻¹(y − Xb),   b = (XᵀV⁻¹X)⁻¹XᵀV⁻¹y
AICc = −2 ln L + 2dN/(N − d − 1),   BIC = −2 ln L + d·ln N
```

with d the variances above 0 and N = n − p under REML, and d those and the p coefficients and N = n under ML. A variance whose estimate would be negative is put at 0, and the rest is as if its term were left out. Each other variance's standard error comes from W, twice the inverse of the second derivatives of −2 ln L at its minimum:

```formula
Z = σ̂ᵢ² / SE(σ̂ᵢ²),   p = 1 − Φ(Z),   CI: exp(ln σ̂ᵢ² ± z·SE(σ̂ᵢ²)/σ̂ᵢ²)
```

A fixed term of ℓ coefficients Lb is tested by Kenward and Roger's F, whose covariance Φ_A allows for the variances' being estimated, or by Satterthwaite's. With Φ = (XᵀV⁻¹X)⁻¹ and one derivative Vᵢ = ZᵢZᵢᵀ (or I) for each variance:

```formula
Pᵢ = −XᵀV⁻¹VᵢV⁻¹X,   Qᵢⱼ = XᵀV⁻¹VᵢV⁻¹VⱼV⁻¹X,   Φ_A = Φ + 2Φ[ΣΣ Wᵢⱼ(Qᵢⱼ − PᵢΦPⱼ)]Φ
Kenward and Roger:  F = (λ/ℓ)·(Lb)ᵀ(LΦ_A Lᵀ)⁻¹(Lb),   λ and the denominator's DF from its first two moments
Satterthwaite:      F = (1/ℓ)·(Lb)ᵀ(LΦLᵀ)⁻¹(Lb),   for one coefficient DF = 2v²/(gᵀWg),   v = LΦLᵀ,   gᵢ = ∂v/∂σᵢ²
```

Each coefficient, fitted mean and difference takes its own degrees of freedom 2v²/(gᵀWg), and Tukey's comparisons the studentized range on each pair's. The random effects are the best linear unbiased predictions, the fits printed the conditional ones:

```formula
ûᵢ = σ̂ᵢ²ZᵢᵀV⁻¹(y − Xb),   fit = Xb + Σ Zᵢûᵢ,   S = σ̂,   R² = 1 − Σ(y − fit)² / Σ(y − ȳ)²
```

See [mixed effects model](learn:mixed-effects-model).

## Best subsets

Every subset of the k free predictors, 2ᵏ − 1 in all, each with the predictors chosen for every model, is fitted by least squares to the n rows where every value is present; for each number of free predictors the models with the smallest SSE are kept, ties in the order the subsets are taken. With p the model's coefficients (the constant among them) and MSE(full) the mean square error of the model of every predictor:

```formula
R² = 1 − SSE / SST,   R²(adj) = 1 − (SSE / (n − p)) / (SST / (n − 1)),   R²(pred) = 1 − PRESS / SST
Cp = SSEₚ / MSE(full) − n + 2p,   S = √(SSE / (n − p))
```

AICc and BIC are those of Fit regression model. StatLab ranks the subsets by their SSE from the centred cross-products, factored as LDLᵀ in double-double arithmetic (a column within 1e-9 of its spread a combination of the ones before it is left out), and refits each model kept by Householder QR. See [best subsets regression](learn:best-subsets).

## Binary logistic and Poisson regression

Both fit a generalized linear model by maximum likelihood: a link g makes the mean a straight-line combination of the predictors, coded as in Fit regression model. For events out of mᵢ trials (one a row: mᵢ = 1) with chance πᵢ, the link is the logit, normit or gompit; for counts with mean μᵢ over an exposure tᵢ, the log:

```formula
logit: ln(π / (1 − π)) = Xβ,   normit: Φ⁻¹(π) = Xβ,   gompit: ln(−ln(1 − π)) = Xβ
Poisson: ln μ = ln t + Xβ
```

Fisher's scoring refits weighted least squares until no coefficient moves by more than 10⁻¹² of its standard error, with weights wᵢ = mᵢ(dπ/dη)² / (π(1 − π)) or μᵢ. The deviance compares the fit with the saturated model, and the tests and criteria follow from it and from ln L, which keeps the binomial coefficients (ln yᵢ! for counts):

```formula
D = 2 Σ [yᵢ ln(yᵢ / ŷᵢ) + (mᵢ − yᵢ) ln((mᵢ − yᵢ) / (mᵢ − ŷᵢ))]   (counts: 2 Σ [yᵢ ln(yᵢ / μ̂ᵢ) − (yᵢ − μ̂ᵢ)])
R²(deviance) = 1 − D / D₀,   LR χ²(term) = D(without it) − D,   z = b / SE(b),   SE(b) = √[(XᵀWX)⁻¹]ⱼⱼ
AIC = −2 ln L + 2p,   AICc = AIC + 2p(p + 1) / (n − p − 1),   BIC = −2 ln L + p ln n
odds or rate ratio = exp(b),   interval = exp(b ± z₁₋α/₂ SE(b))
```

The goodness-of-fit tests take the k covariate patterns (rows with the same value of every predictor): the deviance and Pearson's χ² = Σ(yᵢ − ŷᵢ)²/V̂ᵢ on k − p degrees of freedom, and for events Hosmer and Lemeshow's test on about ten groups of the patterns sorted by fitted chance, on g − 2. The area under the ROC curve is the share of event and nonevent pairs the fitted chances order correctly, ties counted half. A pattern is flagged R when its standardized deviance residual is beyond ±2 and X when its leverage is above 3p/k. A row with every predictor but no response is predicted on the link's scale and turned back, so its interval stays within the mean's range:

```formula
η₀ = x₀ᵀb (+ ln t₀),   SE(η₀) = √(x₀ᵀ(XᵀWX)⁻¹x₀),   fit = g⁻¹(η₀),   SE(fit) = |dμ/dη|·SE(η₀)
interval = g⁻¹(η₀ ± z₁₋α/₂ SE(η₀))
```

StatLab solves each step by Householder QR in double-double arithmetic and refuses data whose predictors separate the outcomes. See [binary logistic regression](learn:binary-logistic-regression) and [Poisson regression](learn:poisson-regression).

## Ordinal and nominal logistic regression

For a response of K categories, nⱼₖ observations of category k at setting j and mⱼ in all. The ordinal model gives each cumulative chance a constant of its own and one set of slopes, by the logit, normit or gompit link g; the nominal model gives every category but the reference event r an equation of its own:

```formula
ordinal: g(P(Y ≤ k)) = θₖ + xᵀβ,  k = 1, …, K − 1
nominal: ln(P(Y = k) / P(Y = r)) = θₖ + xᵀβₖ,  k ≠ r
```

A positive β makes the first categories more likely, as common quality software writes it; programs that write θₖ − xᵀβ give −β. Predictors are coded as in Fit regression model. StatLab maximizes ln L by Newton's method on its exact gradient and Hessian, each step halved while it overshoots, and takes the standard errors from the expected (Fisher) information V⁻¹:

```formula
ln L = Σⱼₖ nⱼₖ ln πⱼₖ,   z = b / SE(b),   Wald χ²(term) = b′V⁻¹b,   G(term) = 2[ln L − ln L(without it)]
R²(McFadden) = 1 − ln L / ln L₀,   AIC = −2 ln L + 2p,   AICc = AIC + 2p(p + 1) / (n − p − 1),   BIC = −2 ln L + p ln n
odds ratio = exp(b),   interval = exp(b ± z₁₋α/₂ SE(b))
```

On the J settings with observations and J(K − 1) − p degrees of freedom, the goodness-of-fit tests are:

```formula
Pearson χ² = Σⱼₖ (nⱼₖ − mⱼπ̂ⱼₖ)² / (mⱼπ̂ⱼₖ),   deviance = 2 Σⱼₖ nⱼₖ ln(nⱼₖ / (mⱼπ̂ⱼₖ))
```

Proportional odds is tested by the score test of one β for every cut against one for each (Peterson and Harrell, 1990), χ² = U′I⁻¹U on (K − 2) times the slopes. Of the pairs of observations in different categories, the concordant ones (n_c) are those whose fitted linear predictors order them as they came out, the discordant ones (n_d) the other way round, and the rest (n_t) tie; N is every observation:

```formula
Somers' D = (n_c − n_d) / (n_c + n_d + n_t),   gamma = (n_c − n_d) / (n_c + n_d),   tau-a = (n_c − n_d) / (N(N − 1) / 2)
```

A row to predict gets each category's chance with its standard error by the delta method and an interval on the logit of that chance: logit(π̂) ± z₁₋α/₂ SE(π̂) / (π̂(1 − π̂)), turned back. Before it reports a fit StatLab proves that a finite one exists (Albert and Anderson, 1984), and refuses data whose predictors separate the categories. See [ordinal logistic regression](learn:ordinal-logistic-regression) and [nominal logistic regression](learn:nominal-logistic-regression).

## Nonlinear regression

The response is Y = f(x, θ) + error, with f a curve of the list or your own formula, fitted by least squares over the p parameters that are not locked, within any limits given:

```formula
SSE(θ) = Σ (yᵢ − f(xᵢ, θ))²,   J = ∂f(xᵢ, θ)/∂θⱼ
Gauss–Newton: θ ← θ + λ(JᵀJ)⁻¹Jᵀe,   λ halved while SSE does not fall
Levenberg–Marquardt: θ ← θ + (JᵀJ + λD)⁻¹Jᵀe,   D the diagonal of JᵀJ
S = √(SSE/(n − p)),   SE(θ̂ⱼ) = S·√[(JᵀJ)⁻¹]ⱼⱼ,   Wald: θ̂ⱼ ± t₁₋α/₂ SE(θ̂ⱼ) on n − p degrees of freedom
profile likelihood interval: every θⱼ whose least SSE, the others fitted anew, is at most SSE + t²₁₋α/₂ S²
```

The derivatives are exact, written from the formula. At a setting x₀ with derivatives v₀ and h₀ = v₀ᵀ(JᵀJ)⁻¹v₀, the confidence interval is f(x₀, θ̂) ± t·S·√h₀ and the prediction interval f(x₀, θ̂) ± t·S·√(1 + h₀). When settings repeat, SSE splits into pure error, the scatter within them, and lack of fit, tested by their mean squares' F. The search ends with Newton's method in double-double arithmetic, and a fit is accepted only where the gradient of SSE is 0 to rounding and its second derivatives are positive definite. See [nonlinear regression](learn:nonlinear-regression).

## Orthogonal regression

Y and X are both read with error, with δ = σ²(error of Y)/σ²(error of X) given or estimated from repeated readings (each instrument's variance pooled within the parts). With s²x, s²y and sxy the sample variances and covariance:

```formula
slope b₁ = [s²y − δs²x + √((s²y − δs²x)² + 4δs²xy)] / (2sxy),   constant b₀ = ȳ − b₁x̄
error of X: σ²ᵤ = [s²y + δs²x − √((s²y − δs²x)² + 4δs²xy)] / (2δ),   error of Y: δσ²ᵤ,   true X: σ²ₓ = s²x − σ²ᵤ
s²ᵥ = (n − 1)(δ + b₁²)σ²ᵤ / (n − 2)
V(b₁) = [σ²ₓs²ᵥ + σ²ᵤs²ᵥ − b₁²σ⁴ᵤ] / ((n − 1)σ⁴ₓ),   V(b₀) = s²ᵥ/n + x̄²V(b₁)
b ± t₁₋α/₂,ₙ₋₂√V(b),   t = b₁/√V(b₁),   (b₁ − 1)/√V(b₁),   (b₀ − 0)/√V(b₀)
line at x: b₀ + b₁x ± t₁₋α/₂,ₙ₋₂√(s²ᵥ/n + (x − x̄)²V(b₁))
jackknife: SE = √((n − 1)/n · Σ (b₍ᵢ₎ − b̄₍·₎)²),   b ± t₁₋α/₂,ₙ₋₂ SE
```

b₍ᵢ₎ is the estimate without part i. With kx and ky readings a part, the line is fitted to the averages, whose errors have the ratio δkx/ky. A part's standardized residual is (y − b₀ − b₁x)/√((δ + b₁²)σ²ᵤ). See [orthogonal regression](learn:orthogonal-regression).

## Partial least squares

X holds the predictors (a categorical one as columns of 1 and 0) and Y the responses, each column centered and divided by its standard deviation. For each component in turn:

```formula
weights w: the direction, of length 1, with the largest |Yᵀ(Xw)|   (one response: w = Xᵀy/‖Xᵀy‖)
scores t = Xw,   loadings p = Xᵀt/tᵀt,   q = Yᵀt/tᵀt,   then X − tpᵀ and Y − tqᵀ go on
standardized coefficients B = W(PᵀW)⁻¹Qᵀ,   raw bⱼ = Bⱼ·s(y)/s(xⱼ),   b₀ = ȳ − Σ bⱼx̄ⱼ
s = √(SSE/(n − m − 1)),   F = (SSR/m)/s²,   leverage h = 1/n + Σ t²/tᵀt
PRESS = Σ (y − ŷ without its part)²,   R²(pred) = 1 − PRESS/SST,   typical error = √(PRESS/n)
VIPⱼ = √(k·Σₐ SSₐwₐⱼ² / Σₐ SSₐ),   SSₐ = qₐ²·tₐᵀtₐ
new row: ŷ ± t₁₋α/₂,ₙ₋ₘ₋₁·s√h for the mean,   s√(1 + h) for one value
```

m is the number of components, k the number of predictor columns, and SSₐ is added over the responses. The number of components is the one with the largest R²(pred), averaged over the responses. See [partial least squares](learn:partial-least-squares).

## Response optimizer

Each response is fitted by least squares on the chosen model, with each continuous predictor coded to u = (x − m)/h over its range in the data (m its middle, h half its width) and each categorical one by (1, 0) indicators, so at each combination of levels a model is a quadratic ŷ = c + bᵀu + uᵀQu. Each fit is scored by Derringer and Suich's desirability between its limits L and U and its target T, with r its weight, and the scores are combined with the importances wᵢ:

```formula
maximize: d = ((ŷ − L) / (T − L))ʳ  for L ≤ ŷ ≤ T  (0 below L, 1 above T)
minimize: d = ((U − ŷ) / (U − T))ʳ  for T ≤ ŷ ≤ U  (1 below T, 0 above U)
target:   the rising side below T, the falling side above it
D = (Π dᵢ^wᵢ)^(1 / Σ wᵢ)
```

The search covers the data's range of each continuous predictor and every combination of the categorical levels: D on a grid, Nelder and Mead's simplex from the best grid points, then Newton's method on the Karush-Kuhn-Tucker conditions of Σ wᵢ ln dᵢ, with the responses that reach their targets and the predictors at an end of their range held there; when those conditions solve exactly and no other start reaches as high a D, the point is the one best (unique). When no grid point gives every response some desirability, the search climbs the smallest margin, min over the responses of (ŷᵢ − Lᵢ)/(Tᵢ − Lᵢ) or (Uᵢ − ŷᵢ)/(Uᵢ − Tᵢ), to find a setting inside every limit that the grid stepped over; when it finds none, the importance-weighted mean of the dᵢ is maximized instead. At the solution x₀ each fit comes with its intervals:

```formula
SE fit = S·√h₀,   h₀ = x₀ᵀ(XᵀX)⁻¹x₀
confidence interval = fit ± t₁₋α/₂ SE fit,   prediction interval = fit ± t₁₋α/₂ S·√(1 + h₀)
```

StatLab solves each least squares by Householder QR in double-double arithmetic. See [the response optimizer](learn:response-optimizer).

## Analyze factorial design

Each factor is coded to −1 at its low level and +1 at its high (0 at a center point); with planned levels given, a run set off them is coded as it was run, x_coded = (2x − low − high) / (high − low). The model, the constant, the blocks coded (1, 0, −1), every term up to the order chosen as a product of its factors' codes, and an indicator of the center points for curvature, is fitted by least squares. A term whose column is a combination of the columns before it is aliased and left out, named with what it is aliased with. Each term's effect is twice its coefficient, the change from the low level to the high:

```formula
effect = 2b,   SE effect = 2·S·√cⱼⱼ,   t = b / SE coef,   cⱼⱼ the term's diagonal of (XᵀX)⁻¹
SS(term) = b̂ᵀV⁻¹b̂ over its columns' block V of (XᵀX)⁻¹,   F = MS(term) / MS(error)
curvature = mean(center points) − mean(corner runs)
```

When runs repeat a setting, the error splits into pure error and lack of fit. With no runs left for the error, the effects are judged by Lenth's pseudo standard error, on m effects:

```formula
s₀ = 1.5 · median |eᵢ|,   PSE = 1.5 · median { |eᵢ| : |eᵢ| < 2.5 s₀ }
ME = t₁₋α/₂, m/3 · PSE,   SME = t_γ, m/3 · PSE,   γ = (1 + (1 − α)^(1/m)) / 2
```

The Pareto chart draws |effect| (or |t| when there is error) against the margin; the normal and half-normal plots draw each effect against Φ⁻¹((i − 0.5)/m) and Φ⁻¹(0.5 + 0.5(i − 0.5)/m). The equation in uncoded units substitutes (x − m)/h for each numeric factor. StatLab solves the least squares by Householder QR in double-double arithmetic. See [effects plots](learn:effects-plots) and [factorial designs](learn:factorial-design).

## Analyze binary response

A factorial design whose response is an event (a part passes or fails, a weld holds or breaks), one a row or as events out of each run's trials. The design is coded as in Analyze factorial design (planned levels and botched runs too) and each term, a product of its factors' codes, the blocks (1, 0, −1) and the center points' indicator are fitted as in binary logistic regression, by maximum likelihood on the logit, normit or gompit link:

```formula
g(πᵢ) = b₀ + Σ blocks + Σ bⱼ xⱼ,   effect = 2b (on the link's scale),   z = b / SE(b),   SE(b) = √[(XᵀWX)⁻¹]ⱼⱼ
odds ratio (logit, a factor in no interaction kept) = e^(2b),   interval e^(2(b ± z₁₋α/₂·SE(b)))
adjusted deviance(term) = D(without it) − D,   p = P(χ²_df > adjusted deviance)
```

The effects plots draw each z against z₁₋α/₂; the deviance and Pearson tests, deviance R², AIC, AICc, BIC and the ROC area are binary logistic regression's. Terms that separate the events from the nonevents (a level with only events, or with none) leave no finite fit, and the data are refused. See [binary logistic regression](learn:binary-logistic-regression) and [factorial designs](learn:factorial-design).

## Analyze screening design

The factors are coded as in Analyze factorial design (−1, 0 and +1 at the low level, the middle and the high). The candidates are the main effects and, as asked, the squares of the factors run at their middle and the two-factor interactions; the constant and the blocks are in every model. The terms are chosen as in Fit regression model, forward by AICc unless another method is asked for, and by default with heredity: a square or an interaction enters only after its main effects.

```formula
AICc = n ln(SSE/n) + n + n ln 2π + 2q + 2q(q + 1)/(n − q − 1),   q = coefficients + 1 (for σ)
kept: the step with the lowest AICc, or the constant and the blocks alone when no step is lower
```

Backward elimination starts from the terms that can be estimated together, each left out when it is a combination of those before it. The model kept is then fitted and judged as in Analyze factorial design, a square with its coefficient alone, since it has no change from low to high:

```formula
effect = 2b (not for a square),   t = b / SE coef,   SS(term) = b̂ᵀV⁻¹b̂
look-alike of a term = the effect left out with the largest |r| between the two columns, when |r| ≥ 0.2
```

A definitive screening design is a conference matrix C (C′C = (m − 1)I, by Paley's construction), its mirror image −C and center runs. See [definitive screening designs](learn:definitive-screening-design) and [screening designs](learn:screening-design).

## Analyze split-plot design

A term stays the same within every whole plot, or adds up to 0 within each: the first are the whole plots' (the blocks, the hard-to-change factors, their interactions and whatever is aliased with them), the second the subplots'. Unbalanced data, in which some term does neither, are refused. With w whole plots of m runs, Ȳ a whole plot's mean and each stratum's terms fitted by least squares on their own:

```formula
SS(whole-plot error) = m·Σ(Ȳᵢ − fit)²,   df = w − 1 − the whole-plot terms' df
SS(subplot error) = SSE of every term − SS(whole-plot error),   df = w(m − 1) − the subplot terms' df
F = MS(term) / MS(its own stratum's error)
```

The effect of a two-level factor or interaction is twice its coefficient, with its own stratum's error in its standard error:

```formula
SE effect = 2·√(MS(own error) / n),   t = effect / SE effect
σ̂² = MS(subplot error),   σ̂²_WP = max(0, (MS(whole-plot error) − MS(subplot error)) / m)
R² = 1 − (both errors' SS) / SS(total),   R²(WP) = 1 − SS(whole-plot error) / (SS between whole plots − SS(blocks)),   R²(SP) = 1 − SS(subplot error) / SS within them
```

When a stratum has no error left, its effects are judged by Lenth's pseudo standard error among themselves, if there are three or more. Each stratum has its own normal, half-normal and Pareto plot. Replicate-by-subplot interactions are part of the subplot error. See [split-plot designs](learn:split-plot-design).

## Analyze response surface design

Each factor is coded (x − m)/h, m the midpoint and h half the distance between the levels coded ±1: a factor with five values set evenly about its middle (a central composite design's −α, −1, 0, +1, +α) takes its second and fourth values as ±1, any other its lowest and highest. The model, the constant, the blocks coded (1, 0, −1), the linear terms, the squares and the two-factor interactions as the model chosen asks, is fitted by least squares; a term whose column is a combination of the columns before it is aliased and left out.

```formula
y = b₀ + Σ bᵢxᵢ + Σ bᵢᵢxᵢ² + Σᵢ<ⱼ bᵢⱼxᵢxⱼ + ε
SE coef = S·√cⱼⱼ,   t = b / SE coef,   VIFⱼ = cⱼⱼ·Σ(xᵢⱼ − x̄ⱼ)²,   cⱼⱼ the diagonal of (XᵀX)⁻¹
SS(group or term) = b̂ᵀV⁻¹b̂ over its columns' block V of (XᵀX)⁻¹,   F = MS / MS(error)
```

When runs repeat a setting (in the same block), the error splits into pure error and lack of fit. With every linear term and square in the model, the stationary point solves the gradient's equations:

```formula
x_s = −½ B⁻¹b,   ŷ_s = b₀ + ½ x_sᵀb
B = the squares' coefficients on its diagonal, half the interactions' off it
```

The eigenvalues of B say what the point is: all below 0 a maximum, all above 0 a minimum, mixed signs a saddle. The equation in uncoded units substitutes (x − m)/h for each factor. StatLab solves the least squares by Householder QR in double-double arithmetic and B's eigenvalues by Jacobi's rotations. See [response surface designs](learn:response-surface-design).

## Analyze mixture design

Each run's amounts are divided by the run's own total, so the proportions x₁ … x_q add up to 1 (every run must have about the same total). With pseudo-components, each component's lowest proportion in the runs, Lᵢ, is taken off and the rest rescaled, so they still add up to 1. Scheffé's polynomials have no constant, since the linear terms hold it:

```formula
zᵢ = (xᵢ − Lᵢ) / (1 − ΣL)   (pseudo-components; otherwise zᵢ = xᵢ)
y = Σ bᵢzᵢ + Σᵢ<ⱼ bᵢⱼzᵢzⱼ + Σᵢ<ⱼ δᵢⱼzᵢzⱼ(zᵢ − zⱼ) + Σᵢ<ⱼ<ₖ bᵢⱼₖzᵢzⱼzₖ + ε
```

The linear model keeps the first sum, the quadratic the first two, the special cubic adds the last and the full cubic all four; the blocks enter coded (1, 0, −1). Each bᵢ is the fitted response of the pure component (or the corner of the pseudo-components' region), and bᵢⱼ/4 is how far the half-and-half blend of i and j sits from the straight line between them. The linear terms are tested by whether their coefficients are all equal, with the error the fit gains when a constant takes their place; each blending group and term by its adjusted sum of squares:

```formula
SS(linear) = SSE(constant and the other terms) − SSE,   on (q − 1) degrees of freedom
SS(group or term) = b̂ᵀV⁻¹b̂ over its columns' block V of (XᵀX)⁻¹,   F = MS / MS(error)
SS(regression) = Σ(y − ȳ)² − SSE,   R² = 1 − SSE / Σ(y − ȳ)²
```

Cox's response trace starts from s, the average of the different blends run, and moves one component while the others keep their ratios: xᵢ = sᵢ + Δ and xⱼ = sⱼ − Δ·sⱼ/(1 − sᵢ), over the Δ that keep every component within the proportions run. StatLab solves the least squares by Householder QR in double-double arithmetic. See [mixture designs](learn:mixture-design).

## Analyze Taguchi design

Each run holds one value yᵢ for each of its n noise conditions (the response columns). Its signal-to-noise ratio, in decibels, follows the goal; a larger ratio is always better:

```formula
Larger is better:    S/N = −10 log₁₀( Σ (1/yᵢ²) / n )
Smaller is better:   S/N = −10 log₁₀( Σ yᵢ² / n )
Nominal is best:     S/N = 10 log₁₀( ȳ² / s² )
Nominal by spread:   S/N = −10 log₁₀( s² )
```

A run has no ratio where it cannot be taken (a value of 0 for larger is better, no spread, or a mean of 0 for nominal is best). Each response table averages the runs' ratios, means or standard deviations at each level of each factor; a factor's delta is its largest level average less its smallest, and its rank orders the deltas. The linear model of the ratios (and of the means) codes each factor against its last level, 1 at a level, −1 at the last and 0 elsewhere, and is fitted by least squares; each factor's sequential sum of squares is what its columns add after those before, and its adjusted one what they add after all the others:

```formula
F = (SS / df) / MS(error),   S = √MS(error),   R² = 1 − SSE / Σ(S/N − mean S/N)²
best level = the level with the highest average ratio
prediction = T̄ + Σ (Ā_best − T̄),   T̄ the overall average of the runs
```

With as many coefficients as runs no error is left, and the model gives no tests. The prediction adds the factors' gains, so it holds only when they do not interact. StatLab takes each run's sums correctly rounded, with the values scaled by the smallest or largest of them so that none overflows, and solves the least squares by Householder QR in double-double arithmetic. See [Taguchi designs](learn:taguchi-design).

## MANOVA

p responses Y (n × p) on factors coded (1, 0, −1), their interactions and covariates, fitted as in the general linear model with the same design X of rank r. E holds the error's sums of squares and cross products on ν = n − r degrees of freedom, and a term's H, on q degrees of freedom, what E gains when the term's columns are left out (adjusted, Type III):

```formula
E = (Y − XB)ᵀ(Y − XB),   H = E(without the term) − E,   E⁻¹H·a = λ·a,   λ₁ ≥ λ₂ ≥ … ≥ λₛ
s = min(p, q),   m = (|p − q| − 1)/2,   n = (ν − p − 1)/2
```

The four criteria and their F statistics:

```formula
Wilks:             Λ = Π 1/(1 + λᵢ),   F = (1 − Λ^(1/t))/Λ^(1/t) · (rt − 2u)/(pq)   on pq and rt − 2u
                   r = ν − (p − q + 1)/2,   u = (pq − 2)/4,   t = √((p²q² − 4)/(p² + q² − 5)), 1 when p² + q² ≤ 5
Lawley-Hotelling:  U = Σλᵢ,   F = 2(sn + 1)U/(s²(2m + s + 1))   on s(2m + s + 1) and 2(sn + 1)
Pillai:            V = Σλᵢ/(1 + λᵢ),   F = (2n + s + 1)V/((2m + s + 1)(s − V))   on s(2m + s + 1) and s(2n + s + 1)
Roy:               λ₁,   F = λ₁(ν − d + q)/d   on d = max(p, q) and ν − d + q, an upper bound
```

Rao's F for Wilks' Λ is exact when s ≤ 2; the other three only when s = 1. Each eigenvector is scaled so that aᵀ(E/ν)a = 1, and its standardized coefficients are aⱼ·√(eⱼⱼ/ν). The partial correlations of the error are eᵢⱼ/√(eᵢᵢ·eⱼⱼ). Two levels of a factor, with d the difference of their fitted means and h = cᵀ(XᵀX)⁻¹c that of the design:

```formula
T² = dᵀ(E/ν)⁻¹d / h,   F = T²·(ν − p + 1)/(pν)   on p and ν − p + 1
```

with p-values multiplied by the factor's number of pairs (Bonferroni). See [MANOVA](learn:manova).

## Factor analysis

The model Σ = ΛΛᵀ + Ψ for the correlation matrix R (or the covariance matrix S) of p variables, with m common factors, Λ the p × m loadings and Ψ the diagonal of specific variances. The communality of variable i is hᵢ² = Σⱼ λᵢⱼ².

By principal components, with λⱼ and eⱼ the matrix's eigenvalues and unit eigenvectors:

```formula
Λ = [√λ₁·e₁  √λ₂·e₂  …  √λₘ·eₘ],   ψᵢ = 1 − hᵢ²
```

By maximum likelihood, Λ and Ψ minimize

```formula
F = ln|Σ| + tr(Σ⁻¹R) − ln|R| − p
```

For a given Ψ the best loadings are Ψ^½Ωₘ(Θₘ − I)^½, with θ₁ ≥ … ≥ θₚ and ω the eigenvalues and eigenvectors of Ψ^(−½)RΨ^(−½), which leaves F = Σ(θⱼ − ln θⱼ − 1) over j > m, minimized over ln ψ by Newton's method. A ψ that reaches 0 is held there (a Heywood case). With the covariance matrix, each loading is the correlation matrix's times its variable's standard deviation. Bartlett's test that m factors are enough:

```formula
χ² = (n − 1 − (2p + 4m + 5)/6)·F,   DF = ((p − m)² − p − m)/2
```

An orthogonal rotation B = ΛT maximizes the orthomax criterion, with γ = 1 for varimax, 0 for quartimax and m/2 for equimax:

```formula
Q = Σⱼ [ Σᵢ bᵢⱼ⁴ − (γ/p)·(Σᵢ bᵢⱼ²)² ]
```

on rows divided by hᵢ when Kaiser's normalization is asked for (the T found is then applied to Λ itself). The variance factor j explains is Σᵢ bᵢⱼ², its share that over p (or over the trace of S). The score coefficients are C = R⁻¹B, which for principal components equal Λ(ΛᵀΛ)⁻¹T, and a row's scores its standardized values (departures from the means with S) times C. See [factor analysis](learn:factor-analysis).

## Decision tree

A node t with rows of weights wᵢ, in all w. For classes, a row of class k weighs πₖ·N/Nₖ (1 when the chances are the rows' own shares), and pₖ is the class's share of the node's weight; for numbers, every row weighs 1. The impurity, and the question that lowers it most, over each threshold and each set of levels:

```formula
classes:  i(t) = w·Σₖ pₖ(1 − pₖ)        numbers:  i(t) = Σᵢ (yᵢ − ȳₜ)²
gain = i(t) − i(left) − i(right)
```

A threshold is the midpoint between two values next to each other. With two classes, or numbers, the levels of a category are cut in order of their shares or means, which includes the best set of all of them; with three classes or more, every set of up to 10 levels is tried. A missing value goes to the side that gains more.

Pruning takes the branch that saves least for each leaf it adds, one price α after another, with R(t) the weighted share of the rows the node's own prediction gets wrong (classes) or its sum of squares over the total (numbers):

```formula
g(t) = [R(t) − R(leaves below t)] / (leaves below t − 1),   α = min g(t)
```

The tree of size k is optimal for α from αₖ to αₖ₊₁. Its error is judged on each fold by a tree grown without it and pruned at √(αₖ·αₖ₊₁), with Lᵢ the loss of each row (its weight when wrong, or its squared error over that of guessing the mean):

```formula
error = Σ Lᵢ / Σ wᵢ,   SE from the spread of the rows' losses
one-standard-error rule: the smallest tree with error ≤ least error + its SE
```

The SE is over whole groups when the folds are groups. What judges the tree is worked without the rows that chose its size: with fold f out, the size is chosen by the same rule on the other folds, each held back in turn, and that tree predicts fold f (nested cross-validation; with rows held back, folds among the others choose the size and the rows held back judge). With Lᵢ⁰ the loss of the root's answer on the same row:

```formula
gain = (1/n)·Σᵢ (Lᵢ⁰ − Lᵢ),   SE from the spread of the rows' (or the groups') differences
more than luck: gain > 2·SE
```

A predictor's importance is the gain of all its questions over the gain of every question. See [decision tree](learn:decision-tree).

## Random forest

B trees, each grown on n rows drawn with replacement from the n there are (whole groups when rows go together). At every node, m predictors are drawn from those that still vary there and the best question about any of them is asked, by the [decision tree](learn:decision-tree)'s own impurity; the trees are not pruned. The forest's answer for a row x is the mean of its trees' answers, a number's mean or each class's share p_bk in the leaf x comes to:

```formula
ŷ(x) = (1/B)·Σ_b t_b(x)        p_k(x) = (1/B)·Σ_b p_bk(x),  the class with the largest
m = ⌊p/3⌋ for a number, ⌊√p⌋ for classes, at least 1;   smallest leaf 5 and 1
```

Out of bag, a row is predicted by the trees whose sample left it out, about a share (1 − 1/n)ⁿ ≈ 0.368 of them, and the error is that of those predictions:

```formula
R² = 1 − Σ (yᵢ − ŷᵢ)² / Σ (yᵢ − ȳ)²       RMSE = √(Σ (yᵢ − ŷᵢ)²/n)       MAE = Σ |yᵢ − ŷᵢ|/n
log loss = −(1/n)·Σ ln p_own(xᵢ),  a chance of 0 taken as 1/(2n)
```

Importance: in each tree, the values of predictor j are shuffled among the rows out of its bag, and every row's out-of-bag answer is averaged again, with them and without. With Lᵢ the row's squared error over the mean square about ȳ (a number), or less its margin, the share of its own class less the largest of the others' (classes):

```formula
importance_j = (1/n)·Σᵢ (Lᵢ shuffled − Lᵢ),   SE from the spread of the rows' (or the groups') differences
```

The p-value of importance/SE is one-sided from Student's t on n − 1 (or the groups − 1) degrees of freedom, and a predictor stands out when Holm's adjusted value over all the predictors stays below 0.025; one past 2·SE alone is marked "perhaps". With each class counted the same, a row of class k weighs N/(K·Nₖ), and the shares pₖ are scores for ranking rows, not chances. The fall in impurity beside it adds up the gain of the predictor's questions over all trees. Partial dependence is the mean of the forest's answers over the rows with predictor j set to v in all of them:

```formula
f_j(v) = (1/n)·Σᵢ ŷ(xᵢ with x_ij = v)
```

See [random forest](learn:random-forest).

## Discriminant analysis

With g groups of nₖ rows and means x̄ₖ on p predictors, Sₖ each group's covariance matrix and S the pooled one, on n − g degrees of freedom, and pₖ the prior probabilities. A row x goes to the group with the highest score:

```formula
linear:     sₖ(x) = x̄ₖᵀS⁻¹x − ½·x̄ₖᵀS⁻¹x̄ₖ + ln pₖ
quadratic:  sₖ(x) = −½·ln|Sₖ| − ½·D²ₖ(x) + ln pₖ
D²ₖ(x) = (x − x̄ₖ)ᵀSₖ⁻¹(x − x̄ₖ), with S for Sₖ in the linear rule
```

The linear rule's scores part from −½·D²ₖ(x) + ln pₖ by the same amount for every group. The posterior probabilities:

```formula
P(k | x) = exp(sₖ(x)) / Σₕ exp(sₕ(x))
```

Cross-validation leaves each row out of its own group (n rows there, ν the degrees of freedom of its covariance matrix) without refitting. With d = x − x̄, q = dᵀS⁻¹d, c = n/((n − 1)·ν) and a = x − x̄ₕ its distance vector from another group:

```formula
own group:      D² → (n/(n − 1))²·((ν − 1)/ν)·q/(1 − c·q)
another group:  D²ₕ → ((ν − 1)/ν)·[aᵀS⁻¹a + c·(aᵀS⁻¹d)²/(1 − c·q)]
```

and by the quadratic rule only its own group's distance changes, with ln|S| moved by p·ln(ν/(ν − 1)) + ln(1 − c·q). The discriminant axes are the eigenvectors a of W⁻¹B, the matrices of sums of squares and products within and between the groups, scaled so that aᵀSa = 1. See [discriminant analysis](learn:discriminant-analysis).

## Gradient boosting

The model is F₀ plus ν times the leaves of M small trees, ν the learning rate. For a number, F is the prediction; for two classes, the log-odds of the event; for K classes, a score for each, with p the chances they give:

```formula
number:     F₀ = ȳ                 gᵢ = yᵢ − Fᵢ
2 classes:  F₀ = ln(n₁/n₀)         gᵢ = yᵢ − pᵢ       p = 1/(1 + e⁻ᶠ)
K classes:  F₀ₖ = ln(nₖ/n)         gᵢₖ = yᵢₖ − pᵢₖ     pₖ = eᶠᵏ/Σₕ eᶠʰ
```

Each round draws a share of the rows without replacement and fits a tree by least squares to their gradients g (K classes: one tree each, all from the same round's start), splitting where S²(left)/W(left) + S²(right)/W(right) − S²/W is largest, with S = Σ w·g and W = Σ w. Each leaf then adds ν times its step:

```formula
number:     Σ g / n
2 classes:  Σ w·g / Σ w·p·(1 − p)
K classes:  ((K − 1)/K)·Σ w·gₖ / Σ w·pₖ·(1 − pₖ),   kept within ±4 for classes
```

The weights w are 1, or n/(K·nₖ) when every class counts the same. The loss is the mean of (y − F)², shown as its root, or of −ln p of each row's own class. With folds, the number of trees kept has the least loss over the folds, L(m); fold k's own rows are judged by the model without fold k at the number of trees with the least loss over the other folds j, each by a model without folds j and k.

In judging, a chance below 1/(2n) counts as 1/(2n), n the rows held out. The model beats the simple guess (F₀ alone) when the falls d = guess's loss − model's loss over the n held-out rows pass a one-sided t test at 0.025, and, for classes, its loss stays below the guess's without that bound. With rows in groups g, the departures are added up within each of the G groups first:

```formula
rows:    t = d̄/√(Σ(d − d̄)²/(n(n − 1)))                       n − 1 degrees of freedom
groups:  t = d̄/√(G/(G − 1)·Σ_g[Σ_{i in g}(dᵢ − d̄)]²/n²)      G − 1 degrees of freedom
```

A predictor's relative importance is the sum of its splits' falls in squared error as a percentage of the largest; its values are also shuffled s = 1, …, 10 times on the held-out rows, and its mean rise in loss is more than noise when the same test's p-value, adjusted by Holm's method over the predictors, stays below 0.025 (perhaps, when it does only unadjusted). The partial dependence of predictors S, and how much a pair works together beyond adding up, on the scale of F and centered:

```formula
f_S(x) = mean over rows i of F(x_S = x, the rest as in row i)
H²ⱼₖ = Σᵢ [fⱼₖ − fⱼ − fₖ]² / Σᵢ fⱼₖ²
```

Trees leave some H² even where effects only add up. So a pair whose H² reaches 5% is said to work together only when the same validation with trees of one split, which can only add effects up, does worse on the held-out rows by the same one-sided test at 0.025.

See [gradient boosting](learn:gradient-boosting).

## Automated model comparison

The rows are dealt into K folds. Model c, fitted without fold k, predicts fold k's rows, and its loss ℓ is averaged over all n rows, each judged by a model that never saw it:

```formula
number:             ℓ = (y − ŷ)²                  shown as RMSE = √(mean of ℓ)
classes, log loss:  ℓ = −ln max(p̂, 1/(2n))        p̂ the chance given to the row's own class
classes, error:     ℓ = 1 if the class of the largest chance is wrong, 0 if it is right
CV R² = 1 − Σ(y − ŷ)²/Σ(y − ȳ)²
```

By the class error, guessing names the commonest class of all n rows. With d the difference in loss between two models on each row, d̄ its mean, and V the estimated variance of that mean, over the rows or, when rows come in G groups, over the groups' sums:

```formula
rows:               V = Σ(d − d̄)²/(n(n − 1))                      n − 1 degrees of freedom
groups:             V = G/(G − 1)·Σ_g[Σ_{i in g}(dᵢ − d̄)]²/n²     G − 1 degrees of freedom
against the best:   t = d̄/√(V·(1 + K/(K − 1)))                    two-sided
against guessing:   t = d̄/√V                                      one-sided
```

The factor 1 + K/(K − 1) is Nadeau and Bengio's (2003) correction for models that learned from nearly the same rows. A p-value is never below what m differences all on one side would give, ½ᵐ one-sided and 2·½ᵐ two-sided, with m the rows (or groups) whose losses differ. Each family of p-values is adjusted by Holm's method. A model ranked by the log loss beats guessing only if its loss without the bound on p̂ is below guessing's too. The model suggested is the simplest that beats guessing and is not told from the best at level α. The figure of the choice itself judges fold k by the model this same rule suggests on the other folds, or by guessing when it suggests none.

See [automated model comparison](learn:automated-model-comparison).

## Correspondence analysis

A table of counts nᵢⱼ with total n: the cells' shares pᵢⱼ = nᵢⱼ/n, the masses of the rows rᵢ = Σⱼ pᵢⱼ and of the columns cⱼ = Σᵢ pᵢⱼ. The standardized residuals and the total inertia:

```formula
sᵢⱼ = (pᵢⱼ − rᵢ·cⱼ)/√(rᵢ·cⱼ),   inertia = Σᵢⱼ sᵢⱼ² = χ²/n
```

The singular value decomposition S = UΔVᵀ gives the axes; axis k's inertia is λₖ = δₖ². The standard coordinates of row i and column j, and their principal ones:

```formula
standard:   uᵢₖ/√rᵢ,       vⱼₖ/√cⱼ
principal:  fᵢₖ = √λₖ·uᵢₖ/√rᵢ,   gⱼₖ = √λₖ·vⱼₖ/√cⱼ
```

For a row (and in the same way for a column), with its squared chi-square distance from the center dᵢ² = Σₖ fᵢₖ² over every axis:

```formula
share of the inertia = rᵢ·dᵢ²/(χ²/n)
contribution to axis k = uᵢₖ²
squared correlation with axis k = fᵢₖ²/dᵢ²,   quality = their sum over the axes kept
```

A supplementary row with profile hⱼ (its counts over their total) is placed at fₖ = Σⱼ hⱼ·vⱼₖ/√cⱼ.

Multiple correspondence analysis is the same analysis of the indicator matrix of Q variables with J categories in all, whose total inertia is J/Q − 1. With λₖ its inertias, those adjusted by Greenacre's method, for λₖ > 1/Q, are shares of the average inertia between different variables:

```formula
λₖ(adjusted) = [Q/(Q − 1)·(λₖ − 1/Q)]²
total(adjusted) = Q/(Q − 1)·(Σₖ λₖ² − (J − Q)/Q²)
```

See [correspondence analysis](learn:correspondence-analysis).

## Principal components

With n complete rows of p columns, S is the covariance matrix with divisor n − 1 and R = D⁻¹SD⁻¹ the correlation matrix, D holding the standard deviations. The analysis solves

```formula
A·vₖ = λₖ·vₖ,  λ₁ ≥ λ₂ ≥ … ≥ λₚ,  ‖vₖ‖ = 1
```

for A = R or S, by Jacobi's rotations in double-double arithmetic. Component k carries λₖ / Σλ of the variation (Σλ = p for R), and each vₖ is signed so that its largest coefficient is positive. Row i's score on component k is

```formula
scoreᵢₖ = Σⱼ vₖⱼ·zᵢⱼ
```

with zᵢⱼ = (xᵢⱼ − x̄ⱼ)/sⱼ for R and xᵢⱼ − x̄ⱼ for S, so each component's scores average 0 and have variance λₖ. The loading of column j on component k is vₖⱼ·√λₖ. Eigenvalues within 10⁻⁹·λ₁ of each other are tied, and their eigenvectors and scores are not given. See [principal components](learn:principal-components).

## Item analysis

With k items, their covariance matrix S (divisor n − 1) and the total T, the sum of the items for each row, whose variance is the sum of every entry of S:

```formula
α = k/(k − 1) · (1 − Σ sᵢᵢ / s²_T)
α_std = k·r̄ / (1 + (k − 1)·r̄)
```

where r̄ is the mean of the k(k − 1)/2 correlations between items. For each item i, the total of the others T − xᵢ gives the adjusted mean and standard deviation, the correlation of xᵢ with T − xᵢ, and alpha of the other k − 1 items; the squared multiple correlation is R² of xᵢ regressed on the other items with a constant. Standardizing the items replaces S by the correlation matrix, so α = α_std. See [Cronbach's alpha](learn:item-analysis-cronbachs-alpha).

## Components search and variables search

Stage 1 gives m readings of each side, the best unit or all best settings and the worst unit or all marginal settings. With their medians and ranges:

```formula
D = | median(best) − median(worst) |,   d = (R_best + R_worst) / 2
stage 1 passes when every best reading beats every worst one and D / d ≥ 1.25
σ̂ = d / d₂*,   d₂* = √(d₂² + d₃²/2),   ν = 2(m − 1)
decision limits = median ± t(0.975, ν) · σ̂
```

d₂ and d₃ are the range constants for m values, so d₂* is Duncan's constant for the average of two ranges (1.81 for three readings, with t = 2.776 on 4 degrees of freedom). A swap is unimportant when both results stay inside their own side's limits, important when one or both leave them, and a dominant cause when the units trade places: the best side's result at or past the worst side's band, and the worst side's at or past the best's. A group of members that stays inside clears every member; a member takes the verdict of its own swap. With k = 1 to 4 important members, each result is a run of a 2ᵏ factorial in them (+ from the best side, − from the worst); when every cell has a result:

```formula
effect = Σ ± ȳ_cell / 2ᵏ⁻¹,   SE = σ̂ · √(Σ 1/n_cell) / 2ᵏ⁻¹,   t = effect / SE on ν degrees of freedom
```

See [components search](learn:components-search) and [variables search](learn:variables-search).

## Concentration chart

With k zones (or cells of a grid), pᵢ each one's share of the area (equal shares when no areas are given), Oᵢ its count and N all the defects:

```formula
Eᵢ = N · pᵢ,   density = Oᵢ / Eᵢ,   standardized deviation = (Oᵢ − Eᵢ) / √Eᵢ
χ² = Σ (Oᵢ − Eᵢ)² / Eᵢ   on k − 1 degrees of freedom
```

A grid's cells split the part's extent (given, or the data's range) evenly; a point on the far edge falls in the last cell, and points outside are counted apart. When an expected count is below 5, the p-value is also worked out exactly, as the multinomial chance of a table whose χ² is at least the observed one's, summed over every way of putting N defects in k zones when there are few enough; otherwise by simulation, p = (1 + tables at least as extreme) / (1 + simulations), each table N defects dropped at random by the shares from the seed given. The densest places, by density, are named until they hold at least half the defects. See [concentration charts](learn:concentration-chart).

## Contour, surface and wireframe plots

The rows with X, Y and Z all present are drawn. When they cover every pairing of X's and Y's values (up to 101 of each), each node is the mean of its rows. Otherwise Z is spread over a regular mesh of m × m nodes by Shepard's inverse-distance weighting, with X and Y each scaled to [0, 1] by its range:

```formula
uᵢ = (xᵢ − x_min)/(x_max − x_min),   vᵢ = (yᵢ − y_min)/(y_max − y_min)
dᵢ² = (uᵢ − u)² + (vᵢ − v)²,   wᵢ = 1/dᵢ²
ẑ(u, v) = Σ wᵢzᵢ / Σ wᵢ,   or the mean of the rows at the node when some dᵢ = 0
```

Every ẑ lies between the smallest and largest Z, and the surface passes through each row. The contour levels are the multiples of the smallest step 1, 2, 2.5 or 5 × 10ᵏ that puts at most 6 levels strictly between the lowest and highest node, or the number asked for spaced evenly between them. StatLab takes every sum with a correctly rounded sum and each weight as the nearest row's d² over this row's, so none overflows. See the [contour plot](learn:contour-plot).

## Parallel coordinates plot

Each axis runs over its own column's range, over all the columns' common range, or in standard deviations from the column's mean, and a flipped axis takes 1 less its place:

```formula
place = (x − x_min)/(x_max − x_min)          by each column's range
z = (x − x̄)/s                               by z-scores, all axes on one scale
```

Each pair of neighboring axes is compared by Pearson's r over the rows with both values, with its t test on N − 2 degrees of freedom; a pattern is named only when p < 0.05/(axes − 1). For a group of k rows against the other n − k, each axis gives the share of pairs in which the group's row is the higher, ties counting a half (Mann-Whitney's U over k(n − k)), and whether the two ranges stay apart. Luck alone keeps them apart on one axis unrelated to the groups with probability

```formula
P = 2 / C(n, k)
```

and the sum of these over the axes bounds the chance that at least one does. See [parallel coordinates plots](learn:parallel-coordinates-plot).

## Binned scatterplot

Automatic bins take Scott's width for two variables on each axis, rounded down to 1, 2, 2.5 or 5 × 10ᵏ, with the edges at its whole multiples:

```formula
h = 3.5·s / n^(1/4)
bin of x = ⌊(x − start)/h⌋
nearest hexagon: least (Δx/w)² + ¾(Δy/h)²
```

A value on an edge, or within a billionth of a width of it, belongs to the bin above. Hexagons' centers stand in rows h apart, every second row half a width w along. The correlation, the least-squares line and each strip's mean and standard error s/√n come from the points themselves, not from the bins. See [binned scatterplots](learn:binned-scatterplot).

## Wafer plot

With the sites' values v at (x, y) mm from the wafer's center, r their distance from it and R the wafer's radius:

```formula
Non-uniformity by range = (v_max − v_min)/(2·v̄) × 100%,   by σ = s/v̄ × 100%
v = b₀ + b₁(x/R) + b₂(y/R) + b₃(r/R)²
edge less center = b₃,   side to side = 2√(b₁² + b₂²) toward atan2(b₂, b₁)
```

The bowl and the tilt are fitted together by least squares, each tested by the F test of what the fit loses without it, and named only when p < 0.05 over the patterns looked at (two for each map). The rings have equal widths, and a site on a border belongs to the outer one. For dies, the yield is the passing dies over all of them; the lowest ring and the lowest quadrant are each compared with the rest of the wafer by Fisher's exact test, its p-value multiplied by how many rings or quadrants were compared. The shading is Shepard's inverse-distance mean of the sites, as for the contour plot. See [wafer plots](learn:wafer-plot).

## End-count and B vs C tests

Tukey's end count compares two groups of n₁ and n₂ values. The group holding the highest value alone (its maximum above the other's) is the high group, provided the other holds the lowest value alone; otherwise the count is 0. With the high group's values xᵢ and the other's yⱼ:

```formula
T = #{xᵢ > max y} + ½·#{xᵢ = max y} + #{yⱼ < min x} + ½·#{yⱼ = min x}
```

StatLab gives the exact two-sided chance P(T ≥ t) when the groups do not differ: every way of choosing which n₁ of the N = n₁ + n₂ pooled values belong to the first group is equally likely, and the splits whose count reaches t, with either group on top, are counted over the blocks of tied values and divided by C(N, n₁). Past 500 values it takes Tukey's (1959) form for large groups, with p = n₁/N and q = 1 − p:

```formula
P(T ≥ t) ≈ 2pq · Σ(s ≥ t) Σ(a = 1 to s − 1) pᵃ q^(s − a)      (t/2ᵗ when p = q)
```

Tukey's critical counts are 7, 10 and 13 for two-sided levels near 0.05, 0.01 and 0.001. With n₁ the smaller size, when 3 + 4n₁/3 < n₂ < 2n₁ his correction takes one off the count before comparing it, and from n₂ = 2n₁ on ⌊(n₂ − n₁ + 1)/n₁⌋ (as Sachs gives it); StatLab's verdict takes the exact P. Bhote's confidence reads the same count (after Tukey's correction): 6 as 90%, 7 as 95%, 10 as 99% and 13 as 99.9%. Paired comparisons and product/process search work out T for each column between the good and the bad units and rank the columns by T, then by P.

The B vs C test ranks the n_B better and n_C current units together. If every B beats every C, the chance of that when B and C are alike is

```formula
P = 1 / C(n_B + n_C, n_B)      (1/20 for 3 and 3)
```

Otherwise StatLab gives the exact one-sided Mann-Whitney test of B's rank sum W (average ranks for ties), P(W ≥ w) where higher is better and P(W ≤ w) where lower is, from the exact distribution of the rank sums given the ties. See the [Tukey end-count test](learn:tukey-end-count-test) and the [B vs C test](learn:b-vs-c-test).

## Trend analysis

With the periods numbered t = 1, 2, …, n, the models are

```formula
Linear:       ŷₜ = b₀ + b₁·t
Quadratic:    ŷₜ = b₀ + b₁·t + b₂·t²
Exponential:  ŷₜ = b₀ · b₁ᵗ
S-curve:      ŷₜ = 10ᵃ / (b₀ + b₁·b₂ᵗ)
```

each fitted by least squares on the data's own scale, Σ(yₜ − ŷₜ)² as small as it can be: the linear and quadratic directly, the exponential and S-curve by Gauss-Newton steps finished by Newton's method. In the S-curve a is the smallest whole number with 10ᵃ at or above the largest value; with b₀ > 0 the curve tends to 10ᵃ/b₀. The accuracy measures, over the n periods fitted, with eₜ = yₜ − ŷₜ:

```formula
MAPE = (100/n) · Σ |eₜ / yₜ|   (over the yₜ ≠ 0)
MAD  = (1/n) · Σ |eₜ|
MSD  = (1/n) · Σ eₜ²
```

A forecast is the fitted curve at t = n + 1, n + 2, … (or after the origin). See [trend analysis](learn:trend-analysis).

## Decomposition

For a season of L periods, the centered moving average is the mean of L values about each period, and for an even L the mean of two such means:

```formula
CMAₜ = (½yₜ₋L/2 + yₜ₋L/2+1 + … + yₜ+L/2−1 + ½yₜ+L/2) / L
```

The ratios yₜ/CMAₜ (multiplicative) or differences yₜ − CMAₜ (additive) are grouped by season; each season's median, rescaled to average 1 (or shifted to sum to 0), is its index Sⱼ. The trend Tₜ = b₀ + b₁·t is the least-squares line through the adjusted data yₜ/Sⱼ (or yₜ − Sⱼ), and

```formula
Multiplicative:  ŷₜ = Tₜ · Sⱼ     Additive:  ŷₜ = Tₜ + Sⱼ
```

With seasonal only, Tₜ is replaced by the mean of the adjusted data. MAPE, MAD and MSD are as in trend analysis. See [decomposition](learn:decomposition).
## Cluster observations and cluster variables

Between two observations x and y on p variables (each standardized to z = (x − x̄)/s with s on n − 1 when asked):

```formula
Euclidean:   d = √Σ (xⱼ − yⱼ)²,   squared Euclidean:   d = Σ (xⱼ − yⱼ)²
Manhattan:   d = Σ |xⱼ − yⱼ|
Pearson:   d = √Σ (xⱼ − yⱼ)² / sⱼ²,   squared Pearson:   d = Σ (xⱼ − yⱼ)² / sⱼ²
```

and between two variables, from Pearson's r, d = 1 − r or d = 1 − |r|. The two closest clusters k and l are joined into m, and every other cluster j's distance to m follows Lance and Williams's recursion d(m, j) = α_k d(k, j) + α_l d(l, j) + β d(k, l) + γ |d(k, j) − d(l, j)|:

```formula
single:   α = ½, ½,   β = 0,   γ = −½
complete:   α = ½, ½,   β = 0,   γ = ½
average:   α = N_k/N_m, N_l/N_m,   β = γ = 0
McQuitty:   α = ½, ½,   β = γ = 0
centroid:   α = N_k/N_m, N_l/N_m,   β = −N_k N_l / N_m²,   γ = 0
median:   α = ½, ½,   β = −¼,   γ = 0
Ward:   α = (N_j + N_k)/(N_j + N_m), (N_j + N_l)/(N_j + N_m),   β = −N_j/(N_j + N_m),   γ = 0
```

Each join's similarity level is s = 100(1 − d/d_max), d_max the largest distance between two items (2 for 1 − r and 1 for 1 − |r|); Ward's, centroid and median linkage can join past d_max, below 0. Distances within 10⁻¹² · d_max of the smallest are tied, and the pair with the lowest numbers joins first. For the final partition, each cluster's centroid c is its members' mean, its within-cluster sum of squares Σ ‖x − c‖², and the distances from members to centroids and between centroids are by the chosen distance. See [cluster observations](learn:cluster-observations) and [cluster variables](learn:cluster-variables).
## Autocorrelation and cross correlation

For a series x₁, …, xₙ in time order with mean x̄ (after differences at lag d, xₜ − xₜ₋d, when asked), the autocorrelation at lag k, its standard error by Bartlett's formula and the limits are:

```formula
rₖ = Σₜ₌₁ⁿ⁻ᵏ (xₜ − x̄)(xₜ₊ₖ − x̄) / Σₜ₌₁ⁿ (xₜ − x̄)²
SEₖ = √((1 + 2·Σₘ₌₁ᵏ⁻¹ rₘ²) / n),   t = rₖ / SEₖ,   limits ± t(n − 1; 0.975)·SEₖ
```

Ljung and Box's Q at lag k is compared with chi-square on k degrees of freedom:

```formula
Q = n(n + 2) · Σⱼ₌₁ᵏ rⱼ² / (n − j)
```

The partial autocorrelations φₖₖ come from the rₖ by the Durbin–Levinson recursion, with standard error 1/√n and limits ± t(n − 1; 0.975)/√n:

```formula
φₖₖ = (rₖ − Σⱼ₌₁ᵏ⁻¹ φₖ₋₁,ⱼ rₖ₋ⱼ) / (1 − Σⱼ₌₁ᵏ⁻¹ φₖ₋₁,ⱼ rⱼ),   φₖⱼ = φₖ₋₁,ⱼ − φₖₖ·φₖ₋₁,ₖ₋ⱼ
```

The cross correlation of two series of one length pairs the first at time t + k with the second at time t, so a peak at a negative lag means the first series leads; the limits are ±2/√n:

```formula
rₓᵧ(k) = Σₜ (xₜ₊ₖ − x̄)(yₜ − ȳ) / √(Σₜ (xₜ − x̄)² · Σₜ (yₜ − ȳ)²)
```

The default lags are n/4 for up to 240 values and √n + 45 above, and √n + 10 each way for cross correlation, all at most n/2 and 1,000. Each series is centered on its first value plus the mean of the departures from it, and every sum is correctly rounded or compensated, so values far from 0 keep their digits. See [autocorrelation](learn:autocorrelation), [partial autocorrelation](learn:partial-autocorrelation) and [cross correlation](learn:cross-correlation).
## Moving average and exponential smoothing

The series y₁ … yₙ has a value in every period. Each method gives a fit for period t, its forecast made one period earlier, and the error eₜ = yₜ − ŷₜ. Over the m periods with a fit:

```formula
MAPE = (100/m′) · Σ |eₜ/yₜ|  (over the m′ periods with yₜ ≠ 0)    MAD = Σ |eₜ| / m    MSD = Σ eₜ² / m
```

**Moving average** of length k: Mₜ = (yₜ + … + yₜ₋ₖ₊₁)/k from t = k. The fit for t is Mₜ₋₁, so the first fit is period k + 1; the forecasts from origin o are all Mₒ, with 95% limits Mₒ ± 1.96·√MSD. Centered averages, shown when asked, put each average in the middle of its window, an even length averaging two neighbouring averages; the fits and forecasts stay the trailing ones.

**Single exponential smoothing** with weight α: L₀ is the mean of the first six values (all of them when there are fewer), Lₜ = α·yₜ + (1 − α)·Lₜ₋₁, and the fit for t is Lₜ₋₁, so every period has one. The forecasts from origin o are all Lₒ, with 95% limits Lₒ ± 1.96·1.25·MAD.

**Double exponential smoothing** (Holt's method) with weights α and γ:

```formula
Lₜ = α·yₜ + (1 − α)·(Lₜ₋₁ + Tₜ₋₁)    Tₜ = γ·(Lₜ − Lₜ₋₁) + (1 − γ)·Tₜ₋₁    ŷₜ = Lₜ₋₁ + Tₜ₋₁
F(o + h) = Lₒ + h·Tₒ,   limits F ± 1.96·dₕ·MAD,   dₕ = 1.25·cₕ/c₁
cₕ² = 1 + β/(1 + δ)³ · [(1 + 4δ + 5δ²) + 2β(1 + 3δ)h + 2β²h²],   β = max(α, γ),  δ = 1 − β
```

L₀ and T₀ are the intercept at period 0 and the slope of the least-squares line through every period when the weights are given, and through the first six periods when StatLab chooses them.

**Optimal weights** minimize the sum of squared one-step errors Σ eₜ² over 0 ≤ α ≤ 1 (and 0 ≤ γ ≤ 1): for single smoothing the root of the sum's derivative, bracketed by a scan and solved by Brent's method; for double smoothing Newton's method on the box from the four best points of a 21 × 21 scan, with the exact gradient and second derivatives carried through the recursion. Common quality software estimates the weights from an ARIMA(0,1,1) or ARIMA(0,2,2) fit instead, so its weights can differ; given weights must lie above 0 and at most 1. The values are taken less the first value before smoothing, so a series a billion off keeps its digits. See the [moving average forecast](learn:moving-average-forecast), [single exponential smoothing](learn:single-exponential-smoothing) and [double exponential smoothing](learn:double-exponential-smoothing).
## Winters' method

With seasonal length p, weights α, γ and δ from 0 to 1 and the series y₁, …, yₙ, the multiplicative model starts from L₀ and T₀, the intercept and slope of the least-squares line of y₁, …, yₚ on 1, …, p, and the seasonal indices S₁₋ₚ, …, S₀, each the mean over its season of yₜ / (a + b·t), a + b·t the least-squares line of the whole series on 1, …, n (the additive model takes yₜ − (a + b·t)). Then, for t = 1, …, n:

```formula
fitₜ = (Lₜ₋₁ + Tₜ₋₁) · Sₜ₋ₚ                     additive: Lₜ₋₁ + Tₜ₋₁ + Sₜ₋ₚ
Lₜ = α·yₜ/Sₜ₋ₚ + (1 − α)(Lₜ₋₁ + Tₜ₋₁)            additive: α(yₜ − Sₜ₋ₚ) + (1 − α)(Lₜ₋₁ + Tₜ₋₁)
Tₜ = γ(Lₜ − Lₜ₋₁) + (1 − γ)Tₜ₋₁
Sₜ = δ·yₜ/Lₜ + (1 − δ)Sₜ₋ₚ                       additive: δ(yₜ − Lₜ) + (1 − δ)Sₜ₋ₚ
eₜ = yₜ − fitₜ,   MAPE = 100·mean |eₜ/yₜ| (yₜ ≠ 0),   MAD = mean |eₜ|,   MSD = mean eₜ²
```

The smoothed value is Lₜ·Sₜ (Lₜ + Sₜ). From the origin o, the forecast m periods ahead is (Lₒ + m·Tₒ)·S, S the latest index of its season, within Brown's (1963) limits as common quality software's help gives them:

```formula
F ± z·dₘ·ΔW,   ΔW = mean over t = 1, …, o of |eₜ|   (multiplicative: |yₜ/Sₜ₋ₚ − (Lₜ₋₁ + Tₜ₋₁)|)
dₘ = 1.25·√((1 + θ/(1 + ν)³·(1 + 4ν + 5ν² + 2θ(1 + 3ν)m + 2θ²m²)) / (1 + θ/(1 + ν)³·(1 + 4ν + 5ν² + 2θ(1 + 3ν) + 2θ²)))
θ = max(α, γ, δ),   ν = 1 − θ
```

The optimal weights, a StatLab option, minimize Σ eₜ² over [0, 1]³: the best three points of a grid of step 0.1 start Nelder and Mead's simplex, kept inside the cube. StatLab works in units of (y − c)/2ᵏ, c the first value for the additive model and 0 for the multiplicative, so values a billion off or near 1e±200 keep their digits. See [Winters' method](learn:winters-method).

## ARIMA models

With B the step back (Byₜ = yₜ₋₁), an ARIMA(p, d, q)(P, D, Q)ₛ model of the series y₁, …, yₙ is a model of its m = n − d − D·s differences w, with shocks aₜ that are independent and normal with standard deviation σ:

```formula
wₜ = (1 − B)ᵈ (1 − Bˢ)ᴰ yₜ
φ(B) Φ(Bˢ) (wₜ − μ) = θ(B) Θ(Bˢ) aₜ
φ(B) = 1 − φ₁B − … − φₚBᵖ,   Φ(Bˢ) = 1 − Φ₁Bˢ − … − Φ_P Bᴾˢ
θ(B) = 1 − θ₁B − … − θ_q B^q,   Θ(Bˢ) = 1 − Θ₁Bˢ − … − Θ_Q B^Qs
constant = μ·φ(1)·Φ(1)
```

Moving average terms are subtracted, as Box and Jenkins and common quality software write them; R and statsmodels print them with the opposite sign. With eₜ the error of the best one-step prediction from the values before and σ²·Vₜ its variance, both from a Kalman filter that starts from the series' own long-run distribution:

```formula
S = Σ eₜ²/Vₜ,   −2 ln L = m·ln(2πσ²) + Σ ln Vₜ + S/σ²
MS = S/(m − k),   t = coefficient/SE on m − k degrees of freedom
AIC = −2 ln L + 2c,   AICc = AIC + 2c(c + 1)/(m − c − 1),   BIC = −2 ln L + c·ln m,   c = k + 1
Q = m(m + 2) · Σⱼ₌₁ʰ rⱼ²/(m − j),   on h − (p + q + P + Q) degrees of freedom
```

k counts the terms and the constant, and c counts σ² too. **Maximum likelihood** makes −2 ln L smallest over the stationary, invertible models, with σ² = S/m; **least squares** makes S smallest. Both are found by Newton's method on exact derivatives from several starting points, and the standard errors come from the second derivatives at the best one. A moving average root the likelihood puts on the unit circle is held there, with no standard error. The residuals are eₜ/√Vₜ.

The forecast h periods after the origin is the best prediction from the values up to it, summed back through the differences, and its limits are

```formula
ŷ ± z·√(MS·vₕ),   vₕ ≈ 1 + ψ₁² + … + ψₕ₋₁²
```

with vₕ the exact variance of the h-step error over σ² for a series of this length, which the sum of the model's ψ weights approaches. The limits take the model as known.

**The best ARIMA** fits every model with p, q, P and Q up to the limits given, and no more terms in all than asked, on the same differences by maximum likelihood, and keeps the one with the smallest AICc (or AIC or BIC). With two differences or more no model has a constant. See [ARIMA](learn:arima) and [forecast with best ARIMA](learn:forecast-with-best-arima).

## Augmented Dickey-Fuller test

The change of the series from one period to the next is regressed by least squares on the value before, k lagged changes and the terms chosen (none, α, α + δt or α + δt + ζt²):

```formula
Δyₜ = α + δt + ζt² + γ·yₜ₋₁ + β₁Δyₜ₋₁ + … + βₖΔyₜ₋ₖ + eₜ
τ = γ̂/SE(γ̂),   H₀: γ = 0 (a unit root),   H₁: γ < 0
critical value = b₀ + b₁/T + b₂/T² + b₃/T³   for T rows (MacKinnon, 2010)
p ≈ Φ(c₀ + c₁τ + c₂τ² + c₃τ³)   (MacKinnon, 1994)
```

k is the one with the smallest AIC (or BIC) from 0 to the most tried, each on the rows the largest leaves; or the largest whose last lagged change is significant at 5% by its t test; or given. The most tried is the smaller of ⌊12·(n/100)^¼⌋ (Schwert's rule) and ⌊n/2⌋ − 3 unless given. At α = 0.01, 0.05 and 0.10 the verdict takes the critical value for T rows, and at any other level the approximate p-value. See the [augmented Dickey-Fuller test](learn:augmented-dickey-fuller-test).

## Cox regression

A unit's hazard, the rate at which units still running fail at age t, is a baseline free to take any shape times a factor of its predictors, coded as in Fit regression model:

```formula
h(t | x) = h₀(t)·exp(x₁b₁ + x₂b₂ + …) = h₀(t)·exp(xᵀb),   relative risk of x₁ against x₂ = exp((x₁ − x₂)ᵀb)
```

With R(t) the units at risk just before t (those that started before t and had not failed or been removed), D the d units that failed at t and rᵢ = exp(xᵢᵀb), b maximizes the partial likelihood, in which h₀ cancels. Ties go by Efron's method unless another is chosen:

```formula
ln L = Σₜ [Σ_D xᵢᵀb − Σₗ₌₀..d₋₁ ln(Σ_R rᵢ − (l/d)·Σ_D rᵢ)]      (Efron)
ln L = Σₜ [Σ_D xᵢᵀb − d·ln Σ_R rᵢ]                                (Breslow)
ln L = Σₜ [Σ_D xᵢᵀb − ln Σ_S exp(Σ_S xᵢᵀb)],   S every set of d units of R(t)   (exact)
```

With strata each stratum has risk sets and a baseline of its own, and the ln L add up. From the score U = ∂ln L/∂b and the information I = −∂²ln L/∂b∂bᵀ, with U₀, I₀ and L₀ at b = 0, e failures and k coefficients:

```formula
SE(b) = √[I⁻¹]ⱼⱼ,   z = b/SE(b),   interval = exp(b ± z₁₋α/₂ SE(b))
LR χ² = 2(ln L − ln L₀),   Wald χ² = bᵀI b,   score χ² = U₀ᵀI₀⁻¹U₀   on k degrees of freedom
R² = [1 − (L₀/L)^(2/n)] / [1 − L₀^(2/n)],   AIC = −2 ln L + 2k,   AICc = AIC + 2k(k + 1)/(e − k − 1),   BIC = −2 ln L + k ln e
with clusters: V = I⁻¹(Σ_c U_c U_cᵀ)I⁻¹,   U_c the sum of the cluster's score residuals
```

The baseline cumulative hazard is a step at each time of failure, given at the reference setting (continuous predictors at their means, categorical ones at their first level), and the survival at another setting follows from it:

```formula
H(t) = Σₛ≤ₜ Σₗ₌₀..d₋₁ 1/(Σ_R rᵢ − (l/d)·Σ_D rᵢ)   (Breslow and exact: d/Σ_R rᵢ),   S(t | x) = exp(−H(t)·exp(xᵀb))
```

The test of proportional hazards is Grambsch and Therneau's: the score test of θ in b(t) = b + θ·(g(t) − ḡ), with g(t) 1 less the Kaplan-Meier survival, t, ln t or the rank of t. The residuals are Cox-Snell rᵢ = Ĥ(tᵢ | xᵢ), martingale Mᵢ = δᵢ − rᵢ (δᵢ = 1 for a failure), deviance sign(Mᵢ)·√(−2[Mᵢ + δᵢ ln(δᵢ − Mᵢ)]) and scaled Schoenfeld b + e·I⁻¹(x_failed − x̄(t)), x̄(t) the average of the units at risk weighted by rᵢ.

StatLab finds the maximum by Newton's method with step halving, with the sums over the risk sets in double-double arithmetic, and refuses predictors that put the failures in perfect order, since b then grows without end. See [Cox regression](learn:cox-regression).

## Repairable systems

System i of m is watched over (0, Tᵢ] and repaired at the ages tᵢ₁ ≤ tᵢ₂ ≤ …; N counts the repairs of all of them. The mean cumulative function adds, at each age of repair t, the mean number (or cost) of repairs d̄(t) over the n(t) systems still watched, with Lawless and Nadeau's robust variance:

```formula
M̂(t) = Σₛ≤ₜ d̄(s),   d̄(s) = Σᵢ dᵢ(s)/n(s),   SE² = Σᵢ [Σₛ≤ₜ (dᵢ(s) − d̄(s))/n(s)]²
interval = M̂(t)·exp(±z₁₋α/₂·SE/M̂(t)),   one system: no SE
```

For two groups, the difference M̂₁ − M̂₂ has SE² = SE₁² + SE₂², and one function for both is tested by Cook and Lawless's pseudo-score, U = Σ w(d̄₁ − d̄₂) with w = n₁n₂/(n₁ + n₂): χ² = U²/V on 1 degree of freedom, V the sum over the systems of the squares of their own parts of U.

The power law process has the intensity u(t), the rate of repair at age t, and Λ(t) repairs expected by then:

```formula
u(t) = (β/θ)(t/θ)^(β − 1),   Λ(t) = (t/θ)^β,   time between repairs at t = 1/u(t)
maximum likelihood:  1/β = Σᵢⱼ ln(L/tᵢⱼ)/N − Σᵢ Tᵢ^β ln(L/Tᵢ)/Σᵢ Tᵢ^β,   L = max Tᵢ,   Σᵢ Λ(Tᵢ) = N
conditional:  β = M/S,   S = Σᵢⱼ ln(Tᵢ/tᵢⱼ),   M the repairs that did not end a watch
least squares:  the line of ln(Nᵢ(t)/t) on ln t, with slope β − 1
```

The standard errors come from the information matrix by the delta method, with limits estimate·exp(±z·SE/estimate). Given the repairs, 2βS follows a chi-square on 2M degrees of freedom, which gives β's exact limits. For one system so do the limits of u(T) at the end of its watch (Crow): with ψ = T·u(T), n repairs have a chance proportional to (ψS)ⁿ/(n!(n − 1)!) when the watch ended at a set age, and 4ψS is a product of chi-squares on 2n and 2(n − 1) degrees of freedom when it ended at a repair. The repairs to expect over the next h are Σᵢ [Λ(Tᵢ + h) − Λ(Tᵢ)].

At a constant rate, the rate is N/ΣTᵢ, with limits χ²(α/2; 2N)/(2ΣTᵢ) and χ²(1 − α/2; 2N + 2)/(2ΣTᵢ), or 2N in both when every watch ended at a repair. The tests of trend take that rate as constant:

```formula
MIL-HDBK-189:  χ² = 2 Σ ln(Tᵢ/tᵢⱼ) on 2M degrees of freedom,   Laplace:  z = Σ (tᵢⱼ − Tᵢ/2)/√(Σ Tᵢ²/12)
total time on test:  the same on T(t) = Σᵢ min(t, Tᵢ), with A² = −M − (1/M) Σₖ (2k − 1)[ln uₖ + ln(1 − u₍M₊₁₋ₖ₎)],   u = T(t)/ΣTᵢ
```

The systems' shapes are compared by Bartlett's modified likelihood ratio on their conditional estimates Mᵢ/Sᵢ, and their constant rates by the likelihood ratio 2Σ nᵢ ln(nᵢ/eᵢ), eᵢ = N·Tᵢ/ΣT. See [repairable systems](learn:repairable-systems).

## Life data and their distributions

Each unit on test either failed at a time t, was still running at t (right-censored), had failed by t (left-censored) or failed between two looks a and b. With F the chance of having failed, R = 1 − F the chance of still running, f the density and w the units a row stands for, **maximum likelihood** chooses the parameters with the largest

```formula
ln L = Σ w · ln f(t)  +  Σ w · ln R(t)  +  Σ w · ln F(t)  +  Σ w · ln (F(b) − F(a))
       failed            still running      failed by t        failed between looks
z = (ln t − μ)/σ      (t − μ)/σ for the normal, logistic and extreme values;  ln(t − λ) with a threshold λ
Weibull R = exp(−eᶻ), scale η = e^μ, shape β = 1/σ;   lognormal R = 1 − Φ(z);   loglogistic R = 1/(1 + eᶻ);   exponential: Weibull with β = 1
```

ln L is concave in μ/σ and 1/σ, so Newton's method finds its one maximum; standard errors come from the matrix of second derivatives there, those of what follows from the parameters by the delta method. **Least squares** instead fits ln t on z(F̂ᵢ) through the points of the probability plot, F̂ᵢ = (rᵢ − 0.3)/(n + 0.4) at the median rank by default, rᵢ the order of failure i adjusted for the units taken off before it.

```formula
percentile  t(p) = exp(μ + σ·z(p)),   B10 = t(0.10) = η·(−ln 0.9)^(1/β)
mean life   Weibull η·Γ(1 + 1/β);   lognormal exp(μ + σ²/2);   loglogistic e^μ·Γ(1 + σ)·Γ(1 − σ)
hazard      h(t) = f(t)/R(t);       Weibull (β/η)·(t/η)^(β − 1)
intervals   θ̂·exp(± z·se/θ̂) for lives, scales, shapes and hazards;  R at z(R̂) ± z·se;  θ̂ ± z·se for μ, λ and lives that may fall below 0
AIC         2k − 2·ln L,  k the parameters estimated
```

A threshold is the λ of the highest likelihood inside the data; where the likelihood only rises toward the first failure, StatLab takes the λ whose own fit expects the first of the n units to fail when it did, and holds it. The adjusted **Anderson-Darling** distance is measured from the plot's points, and the correlation is that of ln t with z(F̂ᵢ).

**No distribution assumed.** Kaplan and Meier's estimate steps down at each failure time tⱼ, with dⱼ failures among the nⱼ units still at risk, with Greenwood's standard error; the actuarial table counts the units taken off within an interval as at risk for half of it; and looks now and then take Turnbull's (1976) estimate, the chances of the innermost intervals with the largest likelihood:

```formula
R̂(t) = Π (1 − dⱼ/nⱼ) over tⱼ ≤ t,    se² = R̂² · Σ dⱼ/(nⱼ(nⱼ − dⱼ)),    limits R̂ ± z·se within 0 and 1
actuarial  q̂ = d/(n − w/2),  R̂ the product of 1 − q̂;   mean = area under R̂ up to the last failure
```

The log-rank and Wilcoxon tests compare each sample's failures with those expected if all shared one curve, E = Σ dⱼ·nᵢⱼ/nⱼ, each time weighted by 1 or by nⱼ, as χ² on the samples less 1 degrees of freedom.

**Several samples.** That m samples share a parameter is tested by Wald's χ² = Σ (θ̂ᵢ − θ̄)ᵀVᵢ⁻¹(θ̂ᵢ − θ̄) from their separate fits, on m − 1 degrees of freedom for one parameter and 2(m − 1) for both; the intervals of all their pairs hold together by Bonferroni's method, z(1 − α/(2c)) for c pairs.

**Several ways to fail.** Each way k is fitted with the failures of the others counted as still running then. A unit lasts until the first strikes, R(t) = Π Rₖ(t), and without a way its factor is left out; the ways are taken to act independently.

**The shape assumed** (Weibayes). With β known and r failures, η̂ = (Σ tᵢ^β/r)^(1/β) over every unit, failed or not. With the confidence C, and even with no failure, η is at least

```formula
η ≥ (2·Σ tᵢ^β / χ²(C; 2r + 2))^(1/β)        no failure:  (Σ tᵢ^β / −ln(1 − C))^(1/β)
```

See [distribution analysis of life data](learn:reliability-distribution-analysis).

## Accelerated life testing

The logarithm of life (life itself for the normal, logistic and extreme value distributions) moves in a straight line with each stress x, transformed by its relation, and one scale σ holds at every stress:

```formula
ln T = β₀ + β₁·x + σε,     x = 1/(k(°C + 273.15))  (Arrhenius),   1/(°C + 273.15)  (inverse temperature),
                              ln(stress)  (power),   stress  (linear)
k = 8.617333262 × 10⁻⁵ eV/K,   Weibull: ε smallest extreme value, shape = 1/σ, scale = exp(β₀ + β₁x)
AF = exp(β₁·(x_use − x_test)),   t_p = exp(β₀ + β₁x + σ·ε_p),   S(t) = 1 − F((ln t − β₀ − β₁x)/σ)
```

β₀, β₁ and ln σ maximize ln L = Σ ln f over the failures + Σ ln S over the units still running + Σ ln(F(b) − F(a)) over those found failed between two looks. For Arrhenius β₁ is the activation energy. Intervals come from the information matrix, on ln t, ln σ and ln AF. With ln L of a scale for each stress, or of a location for each stress, against one for all:

```formula
equal shapes: χ² = 2·(Σ ln Lᵢ − ln L_common) on k − 1 degrees of freedom
relation:     χ² = 2·(ln L_free locations − ln L_model) on k − (coefficients) degrees of freedom
```

Each check is given when its k stresses have about five failures each. See [accelerated life testing](learn:accelerated-life-testing).

## Regression with life data

The same model with predictors in place of stresses, each categorical one coded (1, 0) against its first level:

```formula
ln T = β₀ + β₁x₁ + β₂x₂ + … + σε,     z = b/SE(b),     time ratio = exp(b ± z₁₋α/₂·SE(b))
term: Wald χ² = bᵀV⁻¹b,   likelihood ratio χ² = 2·(ln L − ln L without the term)
standardized residual = (ln t − xᵀb)/σ,     Cox-Snell residual = −ln S(t)
```

Cox-Snell residuals follow the exponential distribution of mean 1 when the model holds. See [regression with life data](learn:regression-with-life-data).

## Probit analysis

With r of n units giving way at stress x (its logarithm for the lognormal, loglogistic and Weibull), F the distribution of the strengths, C the share that gives way with no stress, and one slope for every group i:

```formula
P(x) = C + (1 − C)·F(β₀ᵢ + β₁x),     ln L = Σ ln C(n, r) + r ln P + (n − r) ln(1 − P)
x_p = (F⁻¹(p) − β₀)/β₁,   σ = 1/β₁,   μ = −β₀/β₁
Pearson χ² = Σ (r − nP)²/(nP(1 − P)),     deviance = 2Σ [r ln(r/nP) + (n − r) ln((n − r)/(n(1 − P)))]
```

The fiducial interval of x_p is every x where (β₀ + β₁x − F⁻¹(p))² ≤ z²·Var(β₀ + β₁x), finite while g = z²·Var(β₁)/β₁² < 1. The variances are the inverse of the expected information. See [probit analysis](learn:probit-analysis).


## Reliability test plans

A life T with a location μ and a scale σ: y = ln T for the Weibull, exponential, lognormal and loglogistic (Weibull: μ = ln η, σ = 1/β), y = T for the normal, logistic and extreme value distributions; F and f the standard distribution of z = (y − μ)/σ.

```formula
demonstration        μ₀ from the requirement;  q = F((y(t) − μ₀)/σ)
                     smallest n (or t) with Σᵢ₌₀..ₘ C(n, i) qⁱ (1 − q)ⁿ⁻ⁱ ≤ 1 − C
no failure allowed   n = ln(1 − C) / ln(1 − q)
chance of passing    the same sum at q(r) = F((y(t) − μ₀ − ln r)/σ), lives r times the required ones
total time           T = θ·χ²(C; 2(m + 1))/2 (exponential, failed units replaced)
estimation           n = ⌈ V·(z/d)² ⌉,  V = c′ I(μ, σ)⁻¹ c
                     I the Fisher information one unit gives when the test ends as planned
accelerated          μ(x) = β₀ + β₁·x;  V = c′ (Σ wⱼ Iⱼ)⁻¹ c over the levels' shares wⱼ
                     best shares: u′ Iⱼ u = V at every level in use and ≤ V at the others, u = M⁻¹c
Arrhenius            x = 1/(k·(°C + 273.15)),  k = 8.617333262 × 10⁻⁵ eV/K
```

m is the failures allowed, C the confidence, z the normal quantile of the bound asked for, d the distance from the estimate to its bound on ln T, T or z, and c the gradient of what is estimated. See [reliability test plans](learn:reliability-test-plans).

## Warranty analysis

Batch i shipped Nᵢ units; those back in their period k failed in (k − 1, k], and the rest are in use at their age aᵢ, or at the warranty's end L if that comes first.

```formula
ln L       = Σ rᵢₖ ln[F(k) − F(k − 1)] + Σ nᵢ ln[1 − F(aᵢ)]
so far     = Σ Nᵢ F(aᵢ)
to come    s(D) = Σ nᵢ [1 − R(aᵢ + D)/R(aᵢ)] + Σⱼ dⱼ [1 − R(D + 1 − j)],   R = 1 − F
Poisson    ½χ²(α/2; 2s)  to  ½χ²(1 − α/2; 2(s + 1))
wider      c·½χ²(α/2; 2s/c)  to  c·½χ²(1 − α/2; 2(s/c + 1)),   c = 1 + Var(ŝ)/s
```

dⱼ units ship in period j to come, and Var(ŝ) follows from the inverse of the observed information by the delta method. The parameters' intervals are on ln for those above 0, and F(t)'s on z = (ln t − μ)/σ. See [warranty analysis](learn:warranty-analysis).

## Stability study

Fixed batches, i = 1…b, by least squares; the slopes are tested first, then the levels, and the test stops at the first p below α (0.25):

```formula
separate lines   yᵢⱼ = aᵢ + bᵢ xᵢⱼ + ε      SSE₁ on N − 2b degrees of freedom, MSE = SSE₁/(N − 2b)
one slope        yᵢⱼ = aᵢ + b xᵢⱼ + ε       F = (SSE₂ − SSE₁)/(b − 1)/MSE
one line         yᵢⱼ = a + b xᵢⱼ + ε        F = (SSE₃ − SSE₂)/(b − 1)/MSE
bound of a mean        ŷᵢ(x) ∓ t(C; ν)·S·√hᵢ(x)
bound of a percentile  ŷᵢ(x) ∓ t′(C; ν, z_P/√hᵢ(x))·S·√hᵢ(x)
```

hᵢ(x) is the variance of the line at x over σ², t′ the noncentral t's quantile, z_P the normal quantile of the share P of the units, and C the one-sided confidence (half of the error on each side when there are two limits and the change could go either way). The shelf life is the first x at which the bound meets the limit; the study's is the shortest batch's.

Random batches, by restricted maximum likelihood:

```formula
y = β₀ + β₁ x + bᵢ + dᵢ x + ε,   bᵢ ~ N(0, σ²_b), dᵢ ~ N(0, σ²_d), ε ~ N(0, σ²)
p = ½ P(χ²(1) > d),  d the difference of −2 ln L without the component
v(x) = σ̂²_b + x² σ̂²_d + σ̂²,   ν(x) = 2v²/(g′ A g)
bound   ŷ(x) ∓ t′(C; ν(x), z_P √v(x)/se(ŷ(x)))·se(ŷ(x))
```

A is the covariance matrix of the variances' estimates and g the gradient of v. See [stability study](learn:stability-study).

## Probability plots

Each value is plotted at its median rank (i − 0.3)/(N + 0.4), on axes stretched so that a sample from the chosen distribution falls on a straight line. The fitted line is:

- **Normal**: μ = x̄ and σ = s; the p-th percentile is μ + σΦ⁻¹(p).
- **Lognormal**: the mean and standard deviation of ln x.
- **Exponential**: the maximum likelihood mean, θ̂ = x̄; the p-th percentile is −θ̂ ln(1 − p).
- **Weibull**: shape β and scale η by maximum likelihood; the p-th percentile is η(−ln(1 − p))^(1/β).

The percentiles' confidence intervals use the normal approximation of each estimate, on the log scale for the Weibull. See the [probability plot](learn:probability-plot).

## Graphs

- **Interval plot**: x̄ ± t × s/√n, or the mean ± 1 standard error, s/√n. The groups' pooled standard deviation is √(Σ(nᵢ − 1)sᵢ² / Σ(nᵢ − 1)), on Σ(nᵢ − 1) degrees of freedom.
- **Scatterplot**: the least-squares line ŷ = b₀ + b₁x, with

```formula
b₁ = Σ(x − x̄)(y − ȳ) / Σ(x − x̄)²
b₀ = ȳ − b₁x̄
r = Σ(x − x̄)(y − ȳ) / √(Σ(x − x̄)² Σ(y − ȳ)²)
S = √(SSE / (n − 2))
R-sq = 1 − SSE / Σ(y − ȳ)² = r²
```

- **Bar chart**: a percent of all bars is a bar's value divided by the total of every bar; a percent within a category divides by that category's total, so each category's bars add up to 100%.
- **Pie chart**: each slice's angle is 360° × its value / the pie's total.
- **Graph builder**: its pictures use the formulas of the graphs above. To tell what stands out from luck, it tests the means of one factor at a time by Welch's test (see [One-way ANOVA](learn:one-way-anova)), counts by Pearson's chi-square where every expected count is at least 5, and a numeric X by one slope for every group, b = Σ(x − x̄ᵢ)(y − ȳᵢ) / Σ(x − x̄ᵢ)² with x̄ᵢ and ȳᵢ each group's own means, by Student's t on N − g − 1 degrees of freedom for g groups. With m tests in one picture, each is read against 0.05/m.
- **Heatmap**: each cell is the chosen statistic of its rows; the mean of a row, a column or the map is the mean of its cells, every cell alike. The color bands part at multiples of the smallest round step (1, 2, 2.5 or 5 × a power of 10) that puts at most 6 breaks strictly between the lowest and the highest cell, or, with a center, at even steps either side of it. Clustered lines follow average linkage on the distances between their cells.
- **Histogram**: about √N bars of equal width, from 5 to 25, centred on round numbers and never narrower than the data's resolution.

## The Assistant's report cards

Each check runs the command it names on the data; these are the numbers a card adds. A check of k hypothesis tests cautions when k·(smallest p) < 0.01. Of N points, up to 1 + ⌊N/50⌋ outside the limits are allowed; 3 or more that make over a tenth of them say Stop.

```formula
margin of a standard deviation (95%)     1.96/√(2(n − 1))
farthest residual                        tᵢ = rᵢ√((ν − 1)/(ν − rᵢ²)),   p = 2·m·P(t(ν − 1) > |tᵢ|)
Cook's distance                          Dᵢ = rᵢ²/p · hᵢ/(1 − hᵢ)
points that follow one another           r₁ > 2.576/√n
between subgroups                        σ̂(means)/(σ̂(within)/√n̄) above max(1.5, 1 + 2.6·0.91/√k)
                                         or below min(0.6, 1 − 2.6·0.91/√k)
two samples as one size                  n = ⌊2/(1/n₁ + 1/n₂)⌋
```

rᵢ is the standardized residual of m rows, ν the error's degrees of freedom, p the number of coefficients, hᵢ the leverage, n̄ the mean size of k subgroups. The other thresholds are in [the Assistant and its report cards](learn:assistant-report-cards).

## Frequently asked questions

### Why can StatLab's limits differ from a hand calculation in the last digit?

Printed tables round d₂, d₃ and c₄ to three or four decimals. StatLab uses the exact values, so its limits and indices can differ from a hand calculation in the fourth or fifth significant digit.

### Which σ does StatLab use by default?

For Xbar-R and R charts, Rbar; for Xbar-S and S charts, Sbar; for the Xbar chart alone and for capability with subgroups, the pooled standard deviation; for individuals, the average moving range. Every dialog lets you choose another.

### Where are these formulas checked?

Each analysis is tested against published reference answers: NIST's Statistical Reference Datasets, the NIST/SEMATECH e-Handbook's examples, textbook examples cited by page, and values computed independently with high-precision arithmetic.
