---
title: Screening designs: Plackett-Burman and definitive screening
description: How screening designs find the few factors that matter among many: Plackett-Burman and definitive screening designs, run counts, aliasing and a worked example.
slug: screening-design
category: doe
tools: stat.doe.screening.plackett-burman, stat.doe.screening.analyze
related: definitive-screening-design, factorial-design, effects-plots, doe-explained, sample-size-plackett-burman-design, response-surface-design
updated: 2026-12-27
---

A **screening design** is a small experiment that tests many factors at once to find the few that really move the response. The two common families are **Plackett-Burman designs**, two-level designs that study up to N − 1 factors in N runs (N a multiple of 4), and **definitive screening designs**, three-level designs that study m factors in about 2m + 1 runs and can also detect curvature.

## In plain words

When a dozen settings might affect a result, testing each one separately takes far too long. A screening design changes many settings at once, in a clever pattern of a few runs, so the effect of each can still be worked out, like a quick round of auditions that picks the few singers worth hearing again. Its job is to sort the many suspects into the few that matter and the many that do not.

## When to use it

- You have six or more candidate factors and no clear idea which matter.
- Runs are expensive, so a full or even a half [factorial](learn:factorial-design) is out of reach.
- You expect effect sparsity: a handful of factors will explain most of the variation.
- You plan to follow up. A screening design narrows the list; it is not meant to model interactions in detail.

## How it works

**Plackett-Burman (PB).** Published by R. L. Plackett and J. P. Burman in 1946, these designs come in run counts that are multiples of 4: 12, 20, 24, 28 and so on. The 12-run design starts from the row + + − + + + − − − + − and builds the next ten rows by shifting it cyclically one place at a time; the twelfth row is all minus. Its 11 columns are mutually orthogonal, so each main effect is estimated independently:

```formula
Effect = ȳ(+) − ȳ(−) = Σ (sign × y) / (N/2)
```

PB designs are resolution III: main effects are free of each other but not of two-factor interactions. Unlike a regular fraction, each interaction is spread over many main effects with smaller weights. In the 12-run design, an interaction such as AB loads ±1/3 onto every main effect except A and B. A large interaction therefore biases several main effects a little instead of one completely. A useful bonus: any three columns of the 12-run design contain a full 2³ factorial, so if only three factors turn out active, you can study their interactions from the same runs.

If you assign fewer factors than columns, the unused columns estimate noise. Their effects should be zero apart from error, so their root mean square gives a standard error for the real effects.

**Definitive screening designs (DSD).** Introduced by B. Jones and C. J. Nachtsheim in 2011, they put each factor at three levels (−1, 0, +1). For an even number of factors m they need 2m + 1 runs: 13 for 6 factors, 17 for 8. For an odd m, build the design for m + 1 and drop a column (17 runs for 7 factors). Main effects are orthogonal to each other and completely unaliased with two-factor interactions and quadratic effects. Quadratic effects can be estimated, which PB designs cannot do. The price is that two-factor interactions are partially correlated with each other, so a DSD identifies strong interactions only when few factors are active.

| Factors | Regular fraction (res III or IV) | Plackett-Burman | Definitive screening |
| --- | --- | --- | --- |
| 6 | 8 (2⁶⁻³, res III) or 16 (2⁶⁻², res IV) | 12 | 13 |
| 7 | 8 (2⁷⁻⁴, res III) or 16 (2⁷⁻³, res IV) | 12 | 17 |
| 11 | 16 (2¹¹⁻⁷, res III) | 12 | 25 |

## Example

A packaging line has weak heat seals on pouches. The team lists seven factors and runs the 12-run PB design, leaving four columns unused. Factors: A, film supplier (X, Y); B, seal temperature (150, 170 °C); C, dwell time (0.5, 1.0 s); D, jaw pressure (2, 4 bar); E, cooling time (1, 2 s); F, jaw surface (flat, ribbed); G, line speed (30, 40 packs/min). The response is seal strength in N per 15 mm.

| Run | A | B | C | D | E | F | G | Strength |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | + | + | − | + | + | + | − | 25.0 |
| 2 | − | + | + | − | + | + | + | 26.0 |
| 3 | + | − | + | + | − | + | + | 24.8 |
| 4 | − | + | − | + | + | − | + | 25.8 |
| 5 | − | − | + | − | + | + | − | 23.3 |
| 6 | − | − | − | + | − | + | + | 21.7 |
| 7 | + | − | − | − | + | − | + | 20.9 |
| 8 | + | + | − | − | − | + | − | 23.5 |
| 9 | + | + | + | − | − | − | + | 25.5 |
| 10 | − | + | + | + | − | − | − | 27.2 |
| 11 | + | − | + | + | + | − | − | 24.6 |
| 12 | − | − | − | − | − | − | − | 20.1 |

The effects, in N/15 mm: B 2.93, C 2.40, D 1.63, E 0.47, G 0.17, A 0.03, F 0.03. The four unused columns give 0.43, 0.07, −0.20 and −0.10. Their root mean square, √((0.433² + 0.067² + 0.200² + 0.100²)/4) = 0.246, is the standard error of an effect with 4 degrees of freedom. With t₀.₉₇₅,₄ = 2.776, any effect beyond 2.776 × 0.246 = 0.68 is significant at the 5% level.

```chart
{"type": "bar", "title": "Absolute effects on seal strength, 12-run screening design", "categories": ["B: Temperature", "C: Dwell time", "D: Pressure", "E: Cooling time", "G: Line speed", "A: Supplier", "F: Jaw surface"], "values": [2.933, 2.4, 1.633, 0.467, 0.167, 0.033, 0.033], "yLabel": "Absolute effect (N/15 mm)"}
```

## How to read the results

### In plain words

Three settings stand out: seal temperature, dwell time and jaw pressure, and all three make the seal stronger. Each moves the strength by more than the 0.68 N per 15 mm that ordinary scatter could produce; the other four stay below that line. Film supplier and jaw surface make no detectable difference here, so choose them on cost. Cooling time may still matter over a wider range, so say "not detected", not "unimportant". Next, study the three active settings together in a full experiment with center runs to confirm them and find their best levels.

### The details

- **Three factors stand out: temperature, dwell time and jaw pressure.** All three raise strength. The other four sit below the 0.68 limit.
- **Inactive does not mean unimportant forever.** Cooling time (0.47) may matter in a wider range. "Not detected here" is the honest wording.
- **Look at the three active factors together.** Because any three columns of this design form a full 2³ factorial, you can fit B, C, D and their interactions from these 12 runs, then confirm with a dedicated factorial with center points.
- **Settle the inactive factors.** Supplier and jaw surface can be chosen for cost. That alone is a useful result.

## Common mistakes

- **Screening with narrow ranges.** A factor tested over a range too small to matter will look inactive.
- **Treating PB main effects as clean when interactions are likely.** A strong interaction spreads ±1/3 of its size across other effects and can create a false positive. Confirm the winners.
- **Filling every column.** With 11 factors in 12 runs, nothing is left to estimate error, and you must rely on a [half-normal plot](learn:effects-plots).
- **Skipping the follow-up.** Screening ranks factors; settings for production come from a [factorial](learn:factorial-design) or [response surface](learn:response-surface-design) experiment.

## Frequently asked questions

### Plackett-Burman or definitive screening?

Use a PB design when factors are categorical or curvature is unlikely and you want the fewest runs. Use a DSD when most factors are continuous and you suspect a peak or valley inside the range, since it estimates quadratic effects and keeps main effects free of all two-factor interactions.

### How many factors can a 12-run design handle?

Up to 11. Leaving three or four columns empty buys an error estimate and makes the analysis much safer.

### Can I add center points to a Plackett-Burman design?

Yes, if all factors are numeric. A few center points test for overall curvature, though they cannot say which factor causes it.

### How many runs do I need to detect an effect?

That depends on the noise and the effect size you care about. See [power and sample size for a Plackett-Burman design](learn:sample-size-plackett-burman-design).
