---
title: Hotelling T² chart: multivariate control, Phase I and II
description: How the Hotelling T² chart watches correlated variables with one statistic, how Phase I and Phase II limits differ, and a molding example it catches.
slug: t-squared-chart
category: control-charts
tools: stat.control-charts.multivariate.t-squared
related: generalized-variance-chart, mewma-chart, individuals-chart, correlation, control-charts-explained
updated: 2026-12-02
---

A **T² chart** (Hotelling's T²) monitors two or more correlated quality characteristics with a single statistic. For each part it measures how far the vector of measurements sits from the process mean, taking into account the spread of each variable and how they move together. A part can be inside the limits for every variable on its own and still be unusual as a combination; the T² chart catches that. This chart is not the [T chart for time between rare events](learn:t-chart-rare-events): there the "T" means time.

## In plain words

Some measurements naturally go together: when a molded part runs long, it usually runs wide too. Watching each one on its own chart can miss a part whose combination is odd, long but narrow, even though each size alone looks fine, like a person of ordinary height and ordinary weight who is still unusually thin for that height. This chart turns several measurements into one score of how unusual the combination is, with a line marking how high that score ordinarily gets.

## When to use it

- You measure several characteristics on each unit, and they are correlated: length and width of a molded part, two diameters turned in one setup, temperature and pressure in a reactor.
- You want one chart with one false-alarm rate instead of a separate chart for each variable. With p separate charts the overall chance of a false alarm grows with p.
- The variables are roughly normal, and you have a stable baseline to estimate the mean vector and covariance matrix.

For small, sustained shifts the [MEWMA chart](learn:mewma-chart) reacts sooner. To watch the spread and correlation structure rather than the mean, pair the T² chart with the [generalized variance chart](learn:generalized-variance-chart). If the variables are nearly independent, separate [individuals charts](learn:individuals-chart) are simpler and easier to explain.

## How it works

For an observation vector x, with mean vector x̄ and sample covariance matrix S from the baseline:

```formula
T² = (x − x̄)′ S⁻¹ (x − x̄)
```

With two variables the formula can be written with standardized values z₁ = (x₁ − x̄₁)/s₁, z₂ = (x₂ − x̄₂)/s₂ and their correlation r:

```formula
T² = (z₁² − 2r·z₁·z₂ + z₂²) / (1 − r²)
```

When r is strongly positive, a part with z₁ and z₂ of the same sign is ordinary, while a part with opposite signs gets a large T².

The chart is used in two phases, and the limits differ because of how x̄ and S relate to the plotted point.

- **Phase I** checks the baseline itself. Each point is one of the m observations used to compute x̄ and S, so the limit for individual observations comes from a Beta distribution. Remove points with an assignable cause, recompute, and repeat until the baseline is clean.
- **Phase II** monitors new observations against the frozen x̄ and S. The new point is independent of the estimates, so the limit comes from an F distribution and is wider for small m.

For p variables, m baseline observations and α = 0.00135 (the share a 3-sigma chart leaves above its upper limit; T² has only an upper limit, and StatLab takes this rate by default, as common quality software's help does):

```formula
Phase I:   UCL = ((m − 1)² / m) · B(1 − α; p/2, (m − p − 1)/2)
Phase II:  UCL = p(m + 1)(m − 1) / (m(m − p)) · F(1 − α; p, m − p)
LCL = 0
```

As m grows, both limits approach the chi-square quantile χ²(1 − α; p), which is 13.22 for p = 2. With small baselines that approximation is too narrow in Phase II and gives false alarms. With subgroups, T² is computed from subgroup means and the limits change; the idea is the same.

Use only Test 1, a point above the UCL. T² is never negative and its distribution is strongly skewed, so the zone and run tests from the [tests for special causes](learn:special-cause-tests) do not apply. The center line drawn below is the median of the T² distribution, a visual reference only.

## Example

A molding cell makes a polypropylene housing with a nominal length of 120.00 mm and width of 60.00 mm. Both dimensions depend on mold temperature and packing pressure, so they shrink and grow together. In Phase I the team measured 20 parts from a stable week:

| Variable | Mean | Standard deviation |
| --- | --- | --- |
| Length (mm) | 120.0135 | 0.0485 |
| Width (mm) | 60.0079 | 0.0372 |

The correlation between length and width is r = 0.862. With p = 2 and m = 20, the Phase I limit is 18.05 × B(0.99865; 1, 8.5) = 18.05 × 0.5404 = 9.75. All 20 Phase I values of T² fall below it, the largest being 5.86, so x̄ and S were frozen. The Phase II limit is (2 × 21 × 19)/(20 × 18) × F(0.99865; 2, 18) = 2.2167 × 9.7540 = 21.62.

The next ten parts:

| Part | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 28 | 29 | 30 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Length (mm) | 119.957 | 120.040 | 120.044 | 120.013 | 119.902 | 120.011 | 120.080 | 119.993 | 120.055 | 120.016 |
| Width (mm) | 59.992 | 60.010 | 60.013 | 60.004 | 59.938 | 60.014 | 59.961 | 60.011 | 60.054 | 60.012 |
| T² | 2.66 | 0.96 | 1.03 | 0.03 | 5.33 | 0.17 | 25.02 | 0.96 | 1.71 | 0.02 |

For part 27, z₁ = (120.080 − 120.0135)/0.0485 = 1.37 and z₂ = (59.961 − 60.0079)/0.0372 = −1.26. Then T² = (1.371² + 2 × 0.862 × 1.371 × 1.259 + 1.259²)/(1 − 0.862²) = 6.44/0.257 = 25.0.

```chart
{"type": "control", "title": "T² chart of housing length and width", "y": [0.29, 5.86, 2.19, 0.12, 1.83, 3.64, 0.97, 4.12, 2.53, 0.96, 0.98, 0.42, 3.97, 0.79, 4.04, 0.03, 1.48, 1.69, 1.59, 0.5, 2.66, 0.96, 1.03, 0.03, 5.33, 0.17, 25.02, 0.96, 1.71, 0.02], "center": [1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.41, 1.6, 1.6, 1.6, 1.6, 1.6, 1.6, 1.6, 1.6, 1.6, 1.6], "ucl": [9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 9.75, 21.62, 21.62, 21.62, 21.62, 21.62, 21.62, 21.62, 21.62, 21.62, 21.62], "lcl": 0, "xLabel": "Part", "yLabel": "T²"}
```

Part 27 is far above the Phase II limit. Yet on individuals charts built from the Phase I moving ranges, its length (limits 119.853 to 120.174 mm) and width (59.896 to 60.120 mm) are both in control. Compare part 25: it is further from the mean on each dimension (z of −2.30 and −1.88), but both are low together, as the correlation predicts, so its T² is only 5.33. Part 27 was long and narrow at the same time. An ejector pin had stuck on that shot and stretched the part as it left the mold; the pin was freed and the parts from that shot were quarantined.

## How to read the results

### In plain words

Part 27 scores 25, far above the line at 21.6, though its length and width each sit inside their own ordinary ranges. It was long and narrow at once, a combination this process does not produce, because length and width normally grow and shrink together. Part 25 sits further from the average on both sizes, but both small together, as usual, so its score is only 5.3. The chart says the part is unusual, not which size caused it; the opposite directions of its two sizes point to the cause, here an ejector pin that stuck and stretched the part.

### The details

- **A point above the UCL** says the observation is unusual as a whole. It does not say which variable caused it; look at the standardized values, the sign pattern and a scatter plot of the variables against the baseline.
- **Same-sign deviations on positively correlated variables** usually give a modest T². Opposite signs break the correlation and give a large one.
- **A rising level of T² values** without crossing the limit can mean a small shift; a [MEWMA chart](learn:mewma-chart) confirms that sooner.
- **Phase I signals** should be investigated and removed only with an assignable cause, then the limits recomputed.
- **What StatLab prints.** Stat › Control Charts › Multivariate charts › T² chart, with the length and width columns, the Phase I means and covariance (0.0485², 0.862 × 0.0485 × 0.0372 and 0.0372²) as the given parameters and 20 as the observations they were estimated from, gives the Phase II limit 21.62 and part 27 above it alone. Worked from the summary as printed, rounded to four digits, part 27's T² is 25.10 rather than 25.02, part 21's 2.65 rather than 2.66 and part 22's 0.97 rather than 0.96; the summary’s rounding moves them in the second decimal, and every verdict is the same.

## Common mistakes

- **Using Phase II limits in Phase I, or the chi-square limit for both.** In Phase I the point helped estimate x̄ and S, so the Beta limit applies. Using the chi-square limit with 20 or 30 baseline points gives too many false alarms in Phase II.
- **Estimating S from data with a shift in them.** A shift inflates S and hides later signals. Some practitioners estimate S from successive differences, which resists a shift in the baseline.
- **Charting variables that are not correlated.** T² still works, but separate charts are easier to read and to act on.
- **Stopping at the signal.** The chart tells you something is wrong with the combination; you still need to find which variable moved and why.

## Frequently asked questions

### Is the T² chart the same as the T chart?

No. The T² chart is Hotelling's multivariate chart for correlated measurements. The [T chart](learn:t-chart-rare-events) plots the time between rare events, and its "T" stands for time.

### How many baseline observations do I need?

More is better. The Phase II limit depends on m, and with p = 2 it falls from 21.62 at m = 20 toward 13.22 as m grows. A common guide is at least 20 to 25 observations, and more when p is larger, since m must exceed p by a good margin to estimate S well.

### How do I find which variable caused a signal?

Look at each variable's standardized deviation and at the pairwise correlations. A decomposition of T² into the contribution of each variable, given the others, is another option, as is a scatter plot of the two variables with the baseline points.

### Can T² detect a change in correlation?

Partly: points that break the usual relationship get large T² values, as part 27 did. For a sustained change in the spread or correlation, use the [generalized variance chart](learn:generalized-variance-chart).
