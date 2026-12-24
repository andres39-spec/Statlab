---
title: Realistic tolerance parallelogram: set a tolerance for a cause
description: How to set a working tolerance for a process variable from its scatter plot against the output, by projecting the output spec through a band around the fit.
slug: realistic-tolerance-parallelogram
category: dominant-cause
tools: stat.dominant-cause.tolerance-parallelogram
related: fitted-line-plot, regression-analysis, scatterplot, variables-search, pre-control, dominant-cause-search-explained
updated: 2026-12-24
---

The **realistic tolerance parallelogram** sets a tolerance for an input variable (a cause) from data, so that the output stays within its specification. You plot the output against the cause, draw a band around the trend line, and project the output's specification limits through the band onto the cause's axis. The band is a parallelogram, and the stretch of the cause's axis it allows is the realistic tolerance. The method comes from Keki and Adi Bhote's *World Class Quality* (2nd ed., 2000), where it follows the discovery of a dominant cause; this article explains it in its own words.

## In plain words

Once you know which input drives an output, such as the current that sets a coating's thickness, you still have to decide how tightly to hold that input. This method answers from data: plot the output against the input, draw a band around the trend wide enough to hold the ordinary scatter, and see which stretch of the input keeps the whole band inside the output's limits. Like reading a ruler through a slanted window, the band's shape, a parallelogram, turns the output's limits into limits for the input.

## When to use it

- You have found the variable that drives the output, for example with a [variables search](learn:variables-search), and now need to decide how tightly to control it.
- An input tolerance was set by habit or by a supplier's catalog, and you suspect it is too loose or needlessly tight.
- The relationship between the cause and the output is close to a straight line, at least over the range of interest.
- The cause explains most of the variation in the output, so a scatter plot shows a tight band rather than a cloud.

## How it works

1. **Collect pairs.** Measure the cause (x) and the output (y) on 20 to 30 units, spread over the range the cause can take in production, or wider.
2. **Fit a line.** The least-squares line y = b₀ + b₁x gives the trend, and the residual standard deviation s measures how far the points scatter around it.
3. **Draw the band.** Draw two lines parallel to the fitted line, one above and one below. In the graphical version of the method, you draw them by eye to enclose all the points. This article uses lines at ±3s, which gives the same answer each time and covers nearly all units if the scatter is roughly normal.
4. **Project the specification.** With a rising line, the lower limit of the cause is where the lower band line meets the output's lower specification limit; the upper limit of the cause is where the upper band line meets the output's upper specification limit:

```formula
x_low = (LSL_y + 3s − b₀) / b₁
x_high = (USL_y − 3s − b₀) / b₁
```

With a falling line (negative slope), swap the roles: the upper specification limit sets the lower end of the cause's tolerance, and the lower specification limit sets the upper end.

5. **Use the result.** The range from x_low to x_high is the realistic tolerance for the cause. Keeping the cause inside it keeps nearly every unit inside the output specification.

## Example

A plating shop deposits nickel on brackets. The customer specifies a thickness of 8 to 12 µm, and a previous study showed that current density is the dominant cause of thickness variation. The procedure allows 1.8 to 3.6 A/dm². The engineer runs 15 brackets across the range and measures each one:

| Current density (A/dm²) | Thickness (µm) | Current density (A/dm²) | Thickness (µm) |
| --- | --- | --- | --- |
| 1.9 | 7.8 | 2.7 | 9.9 |
| 2.0 | 7.7 | 2.8 | 10.5 |
| 2.1 | 8.3 | 2.9 | 10.5 |
| 2.2 | 8.8 | 3.0 | 11.0 |
| 2.3 | 8.7 | 3.1 | 10.9 |
| 2.4 | 8.8 | 3.3 | 12.0 |
| 2.5 | 9.6 | 3.5 | 12.3 |
| 2.6 | 9.7 | | |

```chart
{"type": "scatter", "title": "Plating thickness against current density", "x": [1.9, 2.0, 2.1, 2.2, 2.3, 2.4, 2.5, 2.6, 2.7, 2.8, 2.9, 3.0, 3.1, 3.3, 3.5], "y": [7.8, 7.7, 8.3, 8.8, 8.7, 8.8, 9.6, 9.7, 9.9, 10.5, 10.5, 11.0, 10.9, 12.0, 12.3], "fit": true, "xLabel": "Current density (A/dm²)", "yLabel": "Thickness (µm)"}
```

The least-squares line is thickness = 2.054 + 2.944 × current density, with a residual standard deviation s = 0.200 µm and R² = 0.982. The band lines sit 3s = 0.60 µm above and below the fitted line.

- Lower end: (8 + 0.60 − 2.054) / 2.944 = 2.22 A/dm²
- Upper end: (12 − 0.60 − 2.054) / 2.944 = 3.17 A/dm²

The realistic tolerance for current density is **2.22 to 3.17 A/dm²**. Drawing the band by eye around all 15 points (the largest residual is 0.32 µm) would give a slightly wider 2.13 to 3.27 A/dm².

## How to read the results

### In plain words

To keep every bracket between 8 and 12 micrometers, the current density must stay between 2.22 and 3.17 amperes per square decimeter. The written procedure allows 1.8 to 3.6, which is too loose: at either end it plates brackets outside the limits, which matches the rejects in the data. The new window is narrower but workable for a rectifier with automatic control. The scatter not caused by the current uses about 1.2 of the 4 micrometers allowed; the rest is what the current may use. Hold the current inside the new window, for example with simple traffic-light rules, rather than catching thin and thick parts at inspection.

### The details

- **The current procedure is too loose.** At 1.8 A/dm² the line predicts 7.35 µm, and at 3.6 A/dm² it predicts 12.65 µm. Both ends of the allowed range produce out-of-spec brackets, which matches the rejects at 1.9, 2.0 and 3.5 A/dm² in the data.
- **The new tolerance is narrower but workable.** A window of about 0.95 A/dm² is a realistic target for a plating rectifier with closed-loop control.
- **See how the tolerance is shared.** The band takes 6s = 1.2 µm of the 4 µm thickness tolerance; that is the part caused by everything except current density. The remaining 2.8 µm is what the slope allows current density to use (0.95 × 2.944).
- **Control the cause, not just the output.** Monitoring current density within 2.22 to 3.17 A/dm², for example with [Pre-Control](learn:pre-control), prevents thickness problems instead of finding them at inspection.
- **What StatLab prints.** Stat › Dominant-Cause Tools › Realistic tolerance parallelogram with Current density as the cause, Thickness as the output and the limits 8 and 12 gives the line 2.05366 + 2.9439 × current density, S = 0.199831 µm and R² = 98.19%, and, with the band at ±3 S (0.599494 µm), a realistic tolerance of 2.22353 to 3.17499 A/dm²; with the band enclosing every point (0.319009 µm), 2.12825 to 3.27027 A/dm².

## Common mistakes

- **Using a cause that is not dominant.** If the scatter is a wide cloud, the band uses most of the output tolerance and the realistic tolerance shrinks to almost nothing, or vanishes. Find the dominant cause first.
- **A narrow range of x.** If all the data sit in the middle of the range, the slope is poorly estimated and the projection to the specification limits is a long extrapolation. Spread the units across the range, and slightly beyond.
- **Ignoring curvature.** If the relationship bends, a straight line misplaces the limits. Look at the residuals in a [fitted line plot](learn:fitted-line-plot) before projecting.
- **Mixing up the slope direction.** With a negative slope, the output's upper limit sets the cause's lower limit. Sketch it before calculating.
- **Forgetting measurement error in x.** If the cause is measured poorly, the scatter looks wider than it is and the tolerance comes out too tight. Check the gage first.

## Frequently asked questions

### Why is it called a parallelogram?

The two band lines are parallel to the fitted line, and the two specification limits of the output are horizontal lines. Together they enclose a parallelogram, and the projection of its corners onto the x-axis gives the tolerance.

### How many points do I need?

Twenty to thirty is common. Fewer points make both the slope and the scatter uncertain. Spreading the points across the whole range matters more than adding many points in the middle.

### Should I use ±3s or a prediction interval?

Both are reasonable. ±3s is simple and matches the idea of covering almost all units. A 95% prediction interval from [regression analysis](learn:regression-analysis) accounts for the uncertainty in the fitted line as well, and grows wider toward the ends of the data. Whichever you use, state it with the result.

### Can the method handle two causes?

Not directly. With two important causes, fit a model with both, for example with [regression analysis](learn:regression-analysis), and set the tolerances together, or hold one cause fixed while you set the other.
