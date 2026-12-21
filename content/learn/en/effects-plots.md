---
title: Normal, half-normal and Pareto plots of effects in DOE
description: How to read normal, half-normal and Pareto plots of effects from a 2-level experiment, and how Lenth's method judges an unreplicated design.
slug: effects-plots
category: doe
tools: stat.doe.factorial.analyze
related: factorial-design, screening-design, interaction-plot, main-effects-plot, doe-explained, probability-plot
updated: 2026-12-02
---

**Effects plots** show which factors and interactions in a 2-level experiment matter. The **normal** and **half-normal plots** draw the estimated effects against the quantiles they would have if every effect were pure noise: inactive effects line up near zero, and real effects stand off the line. The **Pareto plot of effects** sorts the absolute effects as bars and adds a reference line for significance.

## In plain words

After an experiment that sets each factor at a low and a high level, effects plots show which factors really move the result. Most effects in a real process are tiny, just noise, and they line up neatly near zero; the few that matter stand apart from that line, like tall people in a crowd photo. The bar version sorts the effects from largest to smallest and draws a line that ordinary noise rarely crosses.

## When to use it

- You ran an unreplicated factorial or [screening design](learn:screening-design) with no degrees of freedom left for error, so the usual t-tests are not available.
- You want a quick picture of which of many effects deserve attention before you fit a reduced model.
- You want to explain the result of an experiment to people who will not read an ANOVA table.

## How it works

Start with the m effects of the design. In a 2ᵏ factorial each effect is the mean response at the high level of its column minus the mean at the low level, so an unreplicated 2³ gives m = 7 effects.

**Normal plot.** Sort the effects from smallest to largest and plot the i-th one against the normal quantile Φ⁻¹((i − 0.5)/m). Most effects in a real process are small (effect sparsity), so they fall on a straight line through zero. Effects far from that line are likely real; positive ones fall off to the upper right, negative ones to the lower left.

**Half-normal plot.** Use the absolute effects instead, sorted, against Φ⁻¹(0.5 + 0.5(i − 0.5)/m). Signs no longer matter, so large effects always appear at the upper right. This is the easier plot to read; Cuthbert Daniel introduced it in 1959. Some programs use slightly different plotting positions, which shifts the points a little but not the conclusion.

**Lenth's method** puts a number on "far from the line". It estimates the noise in an effect from the effects themselves:

```formula
s₀ = 1.5 × median|effect|
PSE = 1.5 × median{ |effect| : |effect| < 2.5 s₀ }
ME = t(0.975, m/3) × PSE
SME = t(γ, m/3) × PSE,  γ = (1 + 0.95^(1/m)) / 2
```

PSE is the pseudo standard error. The margin of error (ME) works like an individual 95% limit; the simultaneous margin of error (SME) protects all m effects together. Effects beyond SME are clearly active; effects between ME and SME are possible. The method comes from R. V. Lenth (1989), "Quick and easy analysis of unreplicated factorials", Technometrics.

**Pareto plot.** Bars of absolute effects, largest first, with lines at ME and SME. If the design has replicates or center points, programs usually plot standardized effects (t-values) instead, with a line at the t critical value.

## Example

A printed circuit board line studies copper removal in one etching pass. Three factors are set at two levels in an unreplicated 2³ design: A, etchant temperature (45 and 55 °C); B, etchant supplier (X and Y); and C, spray pressure (1.5 and 2.5 bar). The response is copper removed, in µm.

| Run | A (°C) | B | C (bar) | Removed (µm) |
| --- | --- | --- | --- | --- |
| 1 | 45 | X | 1.5 | 9.26 |
| 2 | 55 | X | 1.5 | 11.31 |
| 3 | 45 | Y | 1.5 | 9.15 |
| 4 | 55 | Y | 1.5 | 12.11 |
| 5 | 45 | X | 2.5 | 9.64 |
| 6 | 55 | X | 2.5 | 16.90 |
| 7 | 45 | Y | 2.5 | 9.55 |
| 8 | 55 | Y | 2.5 | 17.19 |

The seven effects are A = 4.9775, C = 2.8625, AC = 2.4725, AB = 0.3225, B = 0.2225, ABC = −0.1325 and BC = −0.1225 µm.

Lenth's method: the median absolute effect is 0.3225, so s₀ = 0.484. The four effects below 2.5 s₀ = 1.21 have a median of 0.1775, so PSE = 0.266. With m/3 = 2.33 degrees of freedom, t(0.975) = 3.764 and ME = 1.00 µm; γ = 0.99635, t(γ) = 9.008 and SME = 2.40 µm.

```chart
{"type": "bar", "title": "Pareto plot of absolute effects on copper removed", "categories": ["A", "C", "AC", "AB", "B", "ABC", "BC"], "values": [4.9775, 2.8625, 2.4725, 0.3225, 0.2225, 0.1325, 0.1225], "yLabel": "Absolute effect (µm)"}
```

The half-normal plot tells the same story: four points sit on a shallow line near the origin, and A, C and AC climb steeply away from it.

```chart
{"type": "scatter", "title": "Half-normal plot of effects on copper removed", "x": [0.0896, 0.2719, 0.4637, 0.6745, 0.9208, 1.2419, 1.8027], "y": [0.1225, 0.1325, 0.2225, 0.3225, 2.4725, 2.8625, 4.9775], "xLabel": "Half-normal quantile", "yLabel": "Absolute effect (µm)"}
```

## How to read the results

### In plain words

Three effects stand apart from the noise: etchant temperature, spray pressure, and the two together. Raising the temperature removes about 5 more micrometers of copper, and raising the pressure about 2.9 more. The effect of temperature depends on the pressure: at low pressure it adds about 2.5 micrometers, at high pressure about 7.5. The supplier makes no real difference, so either can be used. The temperature and pressure pair only just clears the stricter line, so run a few confirmation boards at the chosen settings before changing the process.

### The details

- **A, C and AC exceed both ME (1.00) and SME (2.40).** Temperature and pressure matter, and so does their interaction. AC only just clears SME, so a confirmation run is worth the time.
- **The supplier (B) and every interaction involving it are noise.** You can buy from either supplier as far as removal goes.
- **Read an active interaction before its main effects.** At 1.5 bar, raising the temperature adds 2.5 µm; at 2.5 bar it adds 7.45 µm. An [interaction plot](learn:interaction-plot) shows this better than the main effects alone.
- **Refit a reduced model.** Drop the inactive terms; the freed degrees of freedom give a real error estimate for t-tests and residual checks.

## Common mistakes

- **Trusting the plot when many effects are active.** Lenth's method and the straight-line reading both assume most effects are noise. With half the effects active, PSE is inflated and real effects can hide.
- **Reading a normal plot of raw data instead of effects.** The plot is of the effect estimates, not the responses.
- **Ignoring aliases.** In a fractional design each point is an alias chain; label AB + CD, not just AB.
- **Dropping a main effect that is part of an active interaction.** Keep the model hierarchical so the interaction keeps its meaning.

## Frequently asked questions

### What is the difference between the normal and the half-normal plot?

The normal plot uses signed effects, so it also shows direction; the half-normal plot uses absolute values, so all large effects collect at the upper right and are easier to spot. Both lead to the same conclusion.

### Why does Lenth's method use t with m/3 degrees of freedom?

Lenth found by simulation that the pseudo standard error behaves roughly like an estimate with m/3 degrees of freedom. For 7 effects that is 2.33, which makes the margins wide; for 15 effects it is 5.

### Should I use ME or SME?

ME controls the error rate for one effect at a time, so across seven effects some noise will cross it by chance. SME controls the whole set. Treat effects beyond SME as active and those between ME and SME as candidates to confirm.

### Can I use these plots with replicated designs?

Yes, but with replicates you have a real error estimate, so the Pareto plot of standardized effects with a t critical line is more direct. The normal plot is still a useful check of the residuals and of effect sparsity.
