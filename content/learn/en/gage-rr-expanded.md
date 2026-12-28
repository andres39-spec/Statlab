---
title: Expanded gage R&R: adding gages, fixtures or labs to the study
description: How an expanded gage R&R handles more than two factors, missing data and fixed or random effects, with a worked example of two gauges and two operators.
slug: gage-rr-expanded
category: msa
tools: stat.quality.gage.expanded
related: gage-rr-crossed, gage-rr-nested, mixed-effects-model, measurement-system-analysis-explained, general-linear-model
updated: 2026-12-27
---

An **expanded gage R&R study** extends the standard parts-and-operators study to more sources of measurement variation: several gauges, fixtures, labs, shifts or test positions, in any combination of crossed and nested factors. It fits a general linear model and splits the variation from its analysis of variance, so it can also handle unbalanced data and missing cells. The question stays the same as in a [crossed gage R&R](learn:gage-rr-crossed): how much of the observed variation is measurement error, and where does it come from?

## In plain words

A standard gauge study looks at parts and operators. Real measuring often has more sources of difference: two gauges on two lines, several fixtures, labs or shifts. The expanded study includes any of these and splits the variation in the readings among all of them, so you can see which source adds the most noise. It also copes with studies where some combinations are missing.

## When to use it

- More than one gauge or fixture of the same type is used in production, and you need to know whether they agree.
- Measurements are made in several labs, on several shifts or at several stations, and those could add variation.
- A planned crossed study lost some measurements, or one operator could not measure every part.
- Some factors are random (operators drawn from a larger pool) and others fixed (the only two fixtures that exist), and you want the analysis to respect that.

## How it works

1. **Define the factors.** Parts are always one factor. Add operators, gauges and any other source, and say for each whether it is crossed with the others or nested within one, and whether it is random (a sample from a larger population, such as operators) or fixed (all the levels you care about).
2. **Fit the full model** with main effects and interactions, and look at the interactions first. An interaction such as part × gauge means the gauges disagree more on some parts than others, which is worth knowing in itself. Interactions whose p-value is at least α (0.05 by default) are pooled into the error term and the model is refit; one that a kept interaction contains stays.
3. **Estimate variance components.** Each term's mean square is expected to equal the repeatability plus a multiple of the variance of every random term that holds it, its **expected mean square**. Setting the mean squares equal to what they are expected to be and solving gives the variances. For a balanced design with random factors and no interactions left, each main-effect component is

```formula
σ²_factor = (MS_factor − MS_error) / (number of observations per level)
```

and σ²_repeatability = MS_error. With interactions left, a main effect is measured against its interactions rather than against repeatability, and with missing readings the multiples are no longer whole counts: they are worked out from the study as it was run. A fixed factor has no variance; the mean of its levels' squared effects takes its place.
4. **Summarize.** Gage R&R is repeatability plus every measurement-related component (operators, gauges, their interactions). Part-to-part is the part component. %Contribution, %Study Var, %Tolerance and the number of distinct categories follow as in a crossed study.

## How to do it in StatLab

1. Put the readings in one column and the part, the operator and each other factor in columns of their own, one row per reading, in the order taken.
2. Choose **Stat › Quality Tools › Gage study › Expanded gage R&R…**, the parts, the operators if there are any, the measurement data and up to 8 **other factors**.
3. Under **Fixed factors**, tick those whose levels are all there are, such as the only two gauges; the others count as random. Under **Factors of the process**, tick any whose differences belong to the parts, such as a mold's cavities: they count as part-to-part variation, not as measurement error. If each level of a factor belongs to one level of another, say so under **Nested factors**.
4. Choose the terms: the factors alone, their two-way interactions too (the default), every interaction, or the ones you tick. Leave out the interaction of every factor when each combination was read only once.
5. Give the specification or the tolerance's width for %Tolerance.

StatLab prints the analysis of variance with every term and again without the interactions left out, each line's expected mean square, the variance components with %Contribution, the gage evaluation, each factor's means, and the charts of a crossed study. A study of parts and operators alone, balanced, gives the numbers of the [crossed](learn:gage-rr-crossed) or the [nested](learn:gage-rr-nested) study.

## Example

A molding plant measures the wall thickness of a housing (3.00 ± 0.10 mm) with dial gauges on two lines. Are the two gauges interchangeable? Five housings spanning the process are each measured twice by two operators on each gauge: 5 × 2 × 2 × 2 = 40 measurements, in random order.

| Housing | Op 1, gauge 1 | Op 1, gauge 1 | Op 1, gauge 2 | Op 1, gauge 2 | Op 2, gauge 1 | Op 2, gauge 1 | Op 2, gauge 2 | Op 2, gauge 2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 2.964 | 2.960 | 2.972 | 2.972 | 2.965 | 2.964 | 2.974 | 2.969 |
| 2 | 2.984 | 2.983 | 2.995 | 2.993 | 2.986 | 2.984 | 2.994 | 2.995 |
| 3 | 3.001 | 3.007 | 3.014 | 2.999 | 2.996 | 3.003 | 3.010 | 3.013 |
| 4 | 3.013 | 3.021 | 3.016 | 3.019 | 3.022 | 3.017 | 3.025 | 3.020 |
| 5 | 3.039 | 3.046 | 3.054 | 3.049 | 3.045 | 3.047 | 3.052 | 3.055 |

The full three-factor ANOVA, with every interaction (**Full factorial**) and each term tested against the mean squares that expect the same when it does nothing:

| Source | DF | SS | MS | F | P |
| --- | --- | --- | --- | --- | --- |
| Housing | 4 | 0.029849 | 0.0074622 | 631.72 | 0.034 |
| Operator | 1 | 0.000031 | 0.0000306 | | |
| Gauge | 1 | 0.000511 | 0.0005112 | 43.14 | 0.118 |
| Housing × Operator | 4 | 0.000017 | 0.0000042 | 0.33 | 0.843 |
| Housing × Gauge | 4 | 0.000081 | 0.0000202 | 1.61 | 0.328 |
| Operator × Gauge | 1 | 0.000004 | 0.0000042 | 0.34 | 0.593 |
| Three-way | 4 | 0.000050 | 0.0000125 | 0.86 | 0.503 |
| Repeatability | 20 | 0.000290 | 0.0000145 | | |
| Total | 39 | 0.030833 | | | |

The two-way interactions are tested against the three-way one, and the main effects against a combination of interactions with about one degree of freedom, so their tests here say little; for the operators that combination comes out below zero and there is no test at all. That is the usual state of a full table: read its interactions, and the main effects once the idle interactions are out.

No interaction comes close to significance, so all four are pooled with repeatability and the model is fitted again:

| Source | DF | SS | MS | F | P |
| --- | --- | --- | --- | --- | --- |
| Housing | 4 | 0.029849 | 0.0074622 | 556.78 | < 0.001 |
| Operator | 1 | 0.000031 | 0.0000306 | 2.29 | 0.140 |
| Gauge | 1 | 0.000511 | 0.0005112 | 38.14 | < 0.001 |
| Repeatability | 33 | 0.000442 | 0.0000134 | | |
| Total | 39 | 0.030833 | | | |

Each main effect level has 8 (housing) or 20 (operator, gauge) observations:

- σ²_gauge = (0.0005112 − 0.0000134)/20 = 0.0000249
- σ²_operator = (0.0000306 − 0.0000134)/20 = 0.0000009
- σ²_housing = (0.0074622 − 0.0000134)/8 = 0.0009311

| Source | Variance | %Contribution | StdDev | %Study Var | %Tolerance |
| --- | --- | --- | --- | --- | --- |
| Total gage R&R | 0.0000392 | 4.04 | 0.00626 | 20.09 | 18.77 |
| Repeatability | 0.0000134 | 1.38 | 0.00366 | 11.75 | 10.98 |
| Operator | 0.0000009 | 0.09 | 0.00093 | 2.98 | 2.78 |
| Gauge | 0.0000249 | 2.57 | 0.00499 | 16.02 | 14.97 |
| Housing-to-housing | 0.0009311 | 95.96 | 0.03051 | 97.96 | 91.54 |
| Total variation | 0.0009702 | 100.00 | 0.03115 | 100.00 | 93.45 |

ndc = floor(1.41 × 0.03051 / 0.00626) = 6.

```chart
{"type": "lines", "title": "Average reading per housing on each gauge", "x": ["1", "2", "3", "4", "5"], "series": [{"name": "Gauge 1", "y": [2.9632, 2.9843, 3.0018, 3.0182, 3.0442]}, {"name": "Gauge 2", "y": [2.9717, 2.9942, 3.009, 3.02, 3.0525]}], "xLabel": "Housing", "yLabel": "Wall thickness (mm)"}
```

## How to read the results

### In plain words

The biggest measurement problem is the gauges: gauge 2 reads about 0.007 mm higher than gauge 1, on every one of the five housings, which is more than the gauges' own repeat scatter and far more than the operators' differences. A study with only one gauge would have rated this system good and missed the offset completely. A steady offset like this usually means the gauge was set to the wrong master, not that it is worn. Reset gauge 2 against its master, then check it again with a short study.

### The details

- **The gauges are the largest measurement problem.** Gauge 2 reads 0.007 mm higher on average (3.0095 against 3.0024), higher on all five housings. The gauge component (16% of study variation) is bigger than repeatability (12%) and dwarfs the operators (3%).
- **A two-factor study would have missed it.** With one gauge, this system would look good: repeatability plus operators come to about 12% of study variation. The gauge-to-gauge offset only appears when both gauges are in the study.
- **The fix is simple.** A consistent offset with no housing × gauge interaction points to mastering or zero setting, not to a worn mechanism. Re-master gauge 2, then re-check with a short study.
- **Fixed or random?** With only two gauges, the gauge variance rests on 1 degree of freedom and is very uncertain. If these two are the only gauges, tick gauge as a fixed factor and report the offset directly (0.007 mm). Its line then holds the mean of the two gauges' squared effects, 0.0000128, or 11.55% of the study variation, and the total gage R&R falls to 16.80%, since nothing is added for gauges nobody has seen.

## Common mistakes

- **Adding factors without enough levels.** A factor with two levels contributes one degree of freedom; its variance component can be far off. Use three or more levels for factors you want as variance components.
- **Pooling interactions automatically.** Look at them. A part × gauge interaction means a gauge is non-linear or misaligned on certain sizes, a finding in its own right.
- **Ignoring imbalance.** With missing cells, the simple formula above no longer holds: dividing by the number of readings per level gives the wrong variances. StatLab works the multiples out from the readings there are.
- **Forgetting the tolerance.** A statistically significant gauge difference may still be small compared with the tolerance. Here it is 15% of tolerance, enough to matter.

## Frequently asked questions

### How is an expanded study different from a crossed gage R&R?

A crossed gage R&R has exactly two factors, parts and operators, fully crossed and balanced. An expanded study allows more factors, nesting, fixed factors and missing data.

### Can I include a nested factor?

Yes. For example, test stands nested within labs: each stand belongs to one lab. The model then estimates a lab component and a stand-within-lab component, as a [nested gage R&R](learn:gage-rr-nested) does for parts within operators.

### What if a variance component comes out negative?

It counts as zero, as in the crossed study, and StatLab says which one it was. It means the factor's levels differed no more than the repeatability alone would make them, not that the factor is proven harmless. A [mixed effects model](learn:mixed-effects-model) on the same data estimates the variances by likelihood instead, which never go below zero; the two agree on balanced data when no estimate is negative.

### Do I need more measurements than in a standard study?

Usually yes. Each added factor multiplies the runs in a full crossing. A fractional or partly nested plan can reduce the load, at the cost of not estimating some interactions.
