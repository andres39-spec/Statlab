---
title: Taguchi design: orthogonal arrays and signal-to-noise ratios
description: How Taguchi designs work: orthogonal arrays, inner and outer arrays, signal-to-noise ratios, a worked L9 example and the main criticisms of the method.
slug: taguchi-design
category: doe
tools: stat.doe.taguchi.create, stat.doe.taguchi.analyze
related: doe-explained, factorial-design, response-surface-design, main-effects-plot, screening-design
updated: 2026-12-02
---

A **Taguchi design** is an experiment for **robust design**: choosing control factor settings so that the product or process performs well even when noise factors you cannot control, such as material lots, ambient temperature or wear, vary. It uses **orthogonal arrays** (L4, L8, L9, L12, L18 and others) for the control factors, repeats each run under several noise conditions, and summarizes each run with a **signal-to-noise (S/N) ratio**. The approach comes from Genichi Taguchi's work in Japanese industry from the 1950s onward.

## In plain words

Some things you cannot control: material lots, room temperature, wear. A robust design chooses the settings you can control so the product works well whatever those uncontrolled things do, like a recipe that comes out right in any oven. This type of experiment tries the controllable settings in a compact pattern, repeats each run under several uncontrolled conditions, and scores each run on both how good and how consistent the result is.

## When to use it

- Your goal is to reduce sensitivity to noise, not just to move the mean.
- You can identify noise factors and deliberately vary them in the experiment, for example by testing each setting on material from three lots.
- Your team or customer already works with orthogonal arrays and S/N ratios and you need results in that form.
- You are comfortable assuming that interactions between control factors are small, or you have checked that assumption.

## How it works

**Orthogonal arrays.** An array such as L9 has 9 runs and up to four columns at three levels; every pair of columns contains each combination of levels equally often. The L9 used below is a 3⁴⁻² fraction: the four main effects are balanced, but interactions between factors are mixed into the other columns.

**Inner and outer arrays.** The control factors go in the inner array. Each inner run is repeated under the conditions of an outer array of noise factors, here three wire lots. That gives several responses per run, and the spread among them measures sensitivity to noise.

**Signal-to-noise ratios.** Each run's responses y₁ to yₙ become one number in decibels, chosen by the type of goal:

```formula
Smaller is better:  S/N = −10 log₁₀( Σ yᵢ² / n )
Larger is better:   S/N = −10 log₁₀( Σ (1/yᵢ²) / n )
Nominal is best:    S/N = 10 log₁₀( ȳ² / s² )
```

In every case a larger S/N is better. The analysis averages the S/N ratio at each level of each factor, picks the best level, and predicts the S/N at the chosen settings by adding the level gains to the overall mean. For nominal-is-best problems, a two-step approach follows: maximize S/N, then use a factor that shifts the mean without affecting S/N to bring the mean to target.

## Example

A harness plant crimps terminals onto wire, and pull-out force must be high whatever wire lot arrives. Four control factors at three levels go in an L9: A, crimp height (1.30, 1.25, 1.20 mm); B, strip length (4.0, 4.5, 5.0 mm); C, press speed (100, 150, 200 strokes/min); D, anvil type (I, II, III). Each run is crimped on wire from three lots (N1 to N3). The response is pull-out force in newtons, larger is better.

| Run | A | B | C | D | N1 | N2 | N3 | Mean | S/N (dB) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | 1 | 1 | 1 | 101 | 112 | 119 | 110.7 | 40.82 |
| 2 | 1 | 2 | 2 | 2 | 110 | 113 | 118 | 113.7 | 41.10 |
| 3 | 1 | 3 | 3 | 3 | 103 | 111 | 120 | 111.3 | 40.88 |
| 4 | 2 | 1 | 2 | 3 | 112 | 122 | 131 | 121.7 | 41.65 |
| 5 | 2 | 2 | 3 | 1 | 119 | 124 | 132 | 125.0 | 41.91 |
| 6 | 2 | 3 | 1 | 2 | 119 | 128 | 134 | 127.0 | 42.04 |
| 7 | 3 | 1 | 3 | 2 | 111 | 123 | 132 | 122.0 | 41.66 |
| 8 | 3 | 2 | 1 | 3 | 124 | 128 | 134 | 128.7 | 42.18 |
| 9 | 3 | 3 | 2 | 1 | 120 | 129 | 135 | 128.0 | 42.11 |

Average S/N by level (dB):

| Factor | Level 1 | Level 2 | Level 3 | Range |
| --- | --- | --- | --- | --- |
| A: Crimp height | 40.93 | 41.87 | 41.98 | 1.05 |
| B: Strip length | 41.38 | 41.73 | 41.68 | 0.35 |
| C: Press speed | 41.68 | 41.62 | 41.49 | 0.19 |
| D: Anvil type | 41.62 | 41.60 | 41.57 | 0.05 |

```chart
{"type": "lines", "title": "Mean S/N ratio by factor level, pull-out force", "x": ["Level 1", "Level 2", "Level 3"], "series": [{"name": "A: Crimp height", "y": [40.93, 41.87, 41.98]}, {"name": "B: Strip length", "y": [41.38, 41.73, 41.68]}, {"name": "C: Press speed", "y": [41.68, 41.62, 41.49]}, {"name": "D: Anvil type", "y": [41.62, 41.6, 41.57]}], "xLabel": "Level", "yLabel": "S/N ratio (dB)"}
```

The overall mean S/N is 41.60 dB. Choosing A at level 3 and B at level 2 predicts 41.60 + (41.98 − 41.60) + (41.73 − 41.60) = 42.12 dB. Run 8, which has A3 and B2, gave 42.18 dB, consistent with the prediction. C and D have little effect, so you can set them for speed or tool cost.

StatLab's **Stat › DOE › Taguchi design › Analyze Taguchi design** prints these tables for the ratio, the means and the standard deviations, with each factor's delta and rank. Its prediction adds every factor's gain at its best level, C and D too: 42.22 dB and a mean of 129.3 N. With four factors in the L9's four columns no error is left, so it gives no p-values; leave a column empty to test the factors.

## How to read the results

### In plain words

Crimp height matters most: lowering it from 1.30 to 1.25 mm raises the score by almost a full point, and going on to 1.20 adds little. Strip length matters less for the score but more for consistency: at 4.5 mm the pull-out force varies least from one wire lot to the next, about 5 N against 8 to 10 N at the other lengths. Press speed and anvil type barely matter, so set them for speed or tool cost. The best combination predicts a score of about 42.1; confirm it with real crimps, since a big miss would mean the settings affect each other.

### The details

- **Crimp height dominates.** Moving from 1.30 to 1.25 mm raises S/N by almost 1 dB; going on to 1.20 mm adds little.
- **Look at the mean and the spread separately as well.** Across these nine runs the S/N ratio and the mean force correlate at r = 0.999: the larger-is-better ratio here is mostly a measure of the mean. The robustness information is clearer in the standard deviation across wire lots. Averaged by level of B, it is 9.7 N at 4.0 mm, 5.2 N at 4.5 mm and 7.9 N at 5.0 mm. The 4.5 mm strip length makes the crimp less sensitive to the wire lot, a result the S/N table understates.
- **Run a confirmation test.** The prediction assumes no interactions between control factors. If the confirmation result differs from 42.1 dB by much more than run-to-run variation, interactions are likely, and a design that can estimate them is needed.

## Common mistakes

- **Treating S/N as the only response.** Analyze the mean and the standard deviation (or its logarithm) too; they can point to different factors.
- **Loading a saturated array and ignoring interactions.** In an L9 with four factors, any two-factor interaction is mixed into the remaining columns and can bias the prediction.
- **Noise conditions that do not really vary.** If the outer array does not span the noise seen in production, the design cannot find robust settings.
- **Skipping the confirmation run.** It is the only check on the additivity assumption.

## Frequently asked questions

### What are the main criticisms of the Taguchi method?

Statisticians broadly accept Taguchi's goals (robustness, noise factors in experiments, the quality loss idea) but question parts of the analysis. S/N ratios combine location and dispersion into one number, and the nominal-is-best ratio is only a sound dispersion measure when the standard deviation grows in proportion to the mean. Saturated arrays assume interactions are negligible. Crossed inner and outer arrays can need many runs. G. E. P. Box (1988) and a panel discussion edited by V. N. Nair (1992), both in Technometrics, summarize the debate.

### What do statisticians suggest instead?

Model the mean and the log standard deviation as separate responses, or use a combined array that puts control and noise factors in one design and estimates control-by-noise interactions directly. A factor that interacts with a noise factor is the one that can make the process robust.

### Is an L8 the same as a 2⁷⁻⁴ fractional factorial?

Yes. The L8 array is a resolution III fraction of a 2⁷ design with its columns ordered differently. Likewise, the L4 is a 2³⁻¹ fraction and the L12 is the 12-run Plackett-Burman design.

### Can I use the results without the outer array?

Without repeated runs under noise, you can still compare means by level, but you lose the robustness information that is the reason for the method.
