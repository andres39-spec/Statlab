---
title: Attribute gage study: bias and repeatability of a pass/fail gauge
description: How the analytic method uses reference parts and 20 trials each to estimate the bias and repeatability of a go/no-go gauge, with a worked example.
slug: attribute-gage-study
category: msa
tools: stat.quality.gage.attribute
related: attribute-agreement-analysis, gage-linearity-and-bias, measurement-system-analysis-explained, binary-logistic-regression, probability-plot
updated: 2026-12-20
---

An **attribute gage study** measures the bias and repeatability of a gauge that only says pass or fail, such as a go/no-go plug, a snap gauge, a leak tester with a fixed threshold or a vision check. Such a gauge does not switch sharply at the specification limit. Near the limit it accepts the same part sometimes and rejects it other times. The study maps that gray zone: where the gauge's 50% switch point sits relative to the limit (bias), and how wide the zone of uncertain verdicts is (repeatability). The method described here is the analytic method of the automotive MSA reference manual.

## In plain words

A go/no-go gauge only says pass or fail, so you cannot see how far off it is. Near the specification limit it does not switch cleanly: the same part may pass one time and fail the next. An attribute gage study measures that gray zone. It checks parts of known size many times each and finds two things: where the gauge switches from mostly failing to mostly passing, compared with the limit, and how wide the zone of mixed answers is.

## When to use it

- A pass/fail gauge decides on parts near a specification limit, and you need to know how often it accepts bad parts or rejects good ones.
- You can measure reference values for a set of parts with a variable gauge that is much more precise than the attribute gauge.
- You can repeat the pass/fail check many times on each part without changing it.
- For judgments made by people, such as visual inspection, an [attribute agreement analysis](learn:attribute-agreement-analysis) is the usual study instead.

## How it works

1. **Select reference parts near one limit.** Measure each part's reference value with a variable gauge. Parts should span the region where the gauge's verdict changes.
2. **Check each part m = 20 times** and count the acceptances a. The manual asks for at least eight parts, where the smallest part is accepted 0 times, the largest 20 times, and at least six parts fall in between (1 to 19 acceptances). Add parts until that holds.
3. **Adjust the acceptance proportion.** Raw proportions of 0 or 1 cannot be placed on a normal scale, and proportions near the ends are biased, so each is moved half a count toward 0.5:

```formula
Pa′ = (a + 0.5) / m   if a/m < 0.5
Pa′ = (a − 0.5) / m   if a/m > 0.5
Pa′ = 0.5             if a/m = 0.5
```

4. **Fit the gauge performance curve.** For the parts with 1 to 19 acceptances, together with the part accepted 0 times and the part accepted 20 times nearest them, convert Pa′ to a normal score z = Φ⁻¹(Pa′) and fit a straight line of z against the reference value by least squares. If the gauge's verdict follows a normal curve, z = (x − μ)/σ, so the line gives the switch point μ and the spread σ.
5. **Read bias and repeatability from the curve.**

```formula
bias = limit − μ
width = x at Pa = 0.995 − x at Pa = 0.005 = 5.15 σ
repeatability = width / 1.08
t = 31.3 × |bias| / repeatability,   19 degrees of freedom
```

A positive bias puts the switch point below the limit. The adjustment factor 1.08 and the constant 31.3 come from the manual's simulations of its design (20 trials, 6 parts in between, one at each end), so the t test holds only for that design; for other layouts the line's own regression test of z = 0 at the limit is the usual check. A maximum likelihood (probit) fit of the same curve, as in [binary logistic regression](learn:binary-logistic-regression) with a normal link, is a common alternative to the least-squares line.

## Example

A shaft of 10.000 ± 0.020 mm is checked for its minimum diameter (LSL = 9.980 mm) with a pass/fail snap gauge. Eight shafts were measured on a precision bench gauge, and each was then checked 20 times with the snap gauge, in random order:

| Shaft | Reference (mm) | Accepted (of 20) | a/m | Pa′ | z |
| --- | --- | --- | --- | --- | --- |
| 1 | 9.9735 | 0 | 0.00 | 0.025 | −1.960 |
| 2 | 9.9750 | 1 | 0.05 | 0.075 | −1.440 |
| 3 | 9.9765 | 3 | 0.15 | 0.175 | −0.935 |
| 4 | 9.9780 | 7 | 0.35 | 0.375 | −0.319 |
| 5 | 9.9795 | 9 | 0.45 | 0.475 | −0.063 |
| 6 | 9.9810 | 17 | 0.85 | 0.825 | 0.935 |
| 7 | 9.9825 | 19 | 0.95 | 0.925 | 1.440 |
| 8 | 9.9840 | 20 | 1.00 | 0.975 | 1.960 |

```chart
{"type": "scatter", "title": "Normal score of the adjusted acceptance proportion against reference value", "x": [9.9735, 9.975, 9.9765, 9.978, 9.9795, 9.981, 9.9825, 9.984], "y": [-1.96, -1.44, -0.935, -0.319, -0.063, 0.935, 1.44, 1.96], "fit": true, "xLabel": "Reference diameter (mm)", "yLabel": "z = Φ⁻¹(Pa′)"}
```

Shaft 1 is the part never accepted and shaft 8 the part always accepted, so all eight go on the line. The least-squares line is z = −3777.58 + 378.558 × x (R² = 99.13%), so:

- Switch point μ = 3777.58/378.558 = 9.97888 mm; σ = 1/378.558 = 0.00264 mm.
- Bias = 9.980 − 9.97888 = 0.00112 mm, about 1.1 µm, the switch point below the limit.
- The 0.5% and 99.5% points are 9.97207 and 9.98568 mm, a width of 0.01361 mm, 34% of the 0.040 mm tolerance, and the repeatability is 0.01361/1.08 = 0.01260 mm.
- t = 31.3 × 0.00112/0.01260 = 2.79 on 19 degrees of freedom, p = 0.012.

```chart
{"type": "lines", "title": "Gauge performance curve: observed and fitted acceptance proportion", "x": ["9.9735", "9.9750", "9.9765", "9.9780", "9.9795", "9.9810", "9.9825", "9.9840"], "series": [{"name": "Observed a/m", "y": [0, 0.05, 0.15, 0.35, 0.45, 0.85, 0.95, 1]}, {"name": "Fitted curve", "y": [0.021, 0.071, 0.184, 0.37, 0.593, 0.789, 0.915, 0.974]}], "xLabel": "Reference diameter (mm)", "yLabel": "Probability of acceptance"}
```

In StatLab, **Stat › Quality Tools › Gage study › Attribute gage study** takes each part's reference value with its acceptances, or each check's answer a row a check, and the limit; it prints the table above, the line, the bias, the repeatability, the test (the manual's for its design, or the regression test) and both charts.

## How to read the results

### In plain words

The snap gauge switches about 1.1 micrometers below the smallest size allowed, so it lets slightly undersize shafts through: a shaft exactly at the limit passes about 66 times in 100 instead of half the time. That gap is more than luck in 20 checks of each shaft would explain. The zone of mixed answers covers about a third of the tolerance, and a shaft 5 micrometers too small still passes about 7 times in 100. If undersize shafts matter, move the gauge's switch point above the limit, or measure parts near the limit with an instrument that gives a number.

### The details

- **The gauge accepts slightly undersize shafts.** Its 50% point is 1.1 µm below the limit, a bias of 0.00112 mm. A shaft exactly at the LSL is accepted with probability Φ(0.43) = 0.66, not the 0.5 a centered gauge would give.
- **The bias is real.** The manual's t = 2.79 on 19 degrees of freedom gives p = 0.012, below 0.05. A maximum likelihood probit fit gives a similar picture: μ = 9.9790 mm, σ = 0.0022 mm.
- **The gray zone is wide.** About a third of the tolerance lies in the zone where the verdict is uncertain. The repeatability is 0.0126 mm, and a shaft 0.005 mm below the limit is still accepted 7.1% of the time.
- **What to do.** If accepting undersize shafts matters, reset the gauge so its switch point sits above the limit (a guard band), or check parts near the limit with a variable gauge.

## Common mistakes

- **Choosing reference parts that are too far apart.** If every part is accepted 0 or 20 times, there is nothing to fit. Add parts in the transition region.
- **Using reference values from a gauge no better than the attribute gauge.** The reference must be far more precise than the width you are trying to measure.
- **Studying only one limit when both matter.** A two-sided gauge needs a study at each limit; the curves can differ.
- **Reading a small number of trials as a precise curve.** With 20 trials per part, each proportion has a standard error of up to 0.11.

## Frequently asked questions

### Why 20 trials per part?

It balances effort and precision. The manual's adjustment factor 1.08 and t-test constant 31.3 are tied to 20 trials, so with another m the regression test is the one to read.

### Why move the proportions half a count toward 0.5?

A raw proportion of 0 or 1 has an infinite normal score, and small counts are biased toward the ends. The half-count correction keeps every point finite and reduces that bias.

### How is this different from attribute agreement analysis?

This study uses a variable reference and a mechanical gauge, and reports bias and repeatability in measurement units. [Attribute agreement analysis](learn:attribute-agreement-analysis) compares people's judgments with each other and with a standard, and reports agreement rates and kappa.

### Can I use more than eight parts?

Yes. More parts in the transition region make the fitted line more stable. The requirement is at least six with between 1 and 19 acceptances.
