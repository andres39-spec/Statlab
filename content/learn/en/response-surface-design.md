---
title: Response surface design: central composite and Box-Behnken
description: How response surface designs find an optimum: central composite and Box-Behnken designs, the quadratic model and its stationary point, with a worked example.
slug: response-surface-design
category: doe
tools: stat.doe.response-surface.create, stat.doe.response-surface.analyze
related: factorial-design, response-optimizer, contour-plot, 3d-surface-plot, doe-explained, optimal-design
updated: 2026-12-02
---

A **response surface design** is an experiment built to fit a curved (quadratic) model of the response, so you can find the factor settings that maximize, minimize or hit a target. Each factor runs at three or more levels. The two classic designs are the **central composite design** (CCD), a factorial plus axial and center points, and the **Box-Behnken design**, which uses the midpoints of the edges of the factor space plus center points.

## In plain words

When a result rises to a peak and then falls as a setting increases, like bread that improves with baking time until it burns, a simple two-level experiment cannot find the peak. A response surface design tries each setting at three or more levels, arranged cleverly, so it can fit a curved surface and locate the top of the hill, the bottom of the valley or the settings that hit a target.

## When to use it

- You already know the two to four factors that matter, usually from a [screening](learn:screening-design) or [factorial](learn:factorial-design) experiment.
- Center points in that earlier experiment showed curvature, or you expect a peak, such as yield versus temperature.
- You want an operating window, not just a ranking of factors, and you plan to use a [contour plot](learn:contour-plot) or the [response optimizer](learn:response-optimizer).

## How it works

The design supports a full quadratic model. For two coded factors x₁ and x₂:

```formula
ŷ = b₀ + b₁x₁ + b₂x₂ + b₁₁x₁² + b₂₂x₂² + b₁₂x₁x₂
```

**Central composite design.** Three kinds of points: the 2ᵏ factorial corners at ±1, 2k axial (star) points at distance ±α along each axis, and several center points. The choice of α matters:

- **Rotatable:** α = (number of factorial points)^(1/4), which is 1.414 for two factors and 1.682 for three. The prediction variance then depends only on the distance from the center.
- **Face-centered:** α = 1, so every factor has only three levels and stays inside the original range. Use it when the axial settings beyond ±1 are impossible or unsafe.

A CCD can be run in stages: if a factorial with center points shows curvature, you add the axial points and a few more center points as a second block.

**Box-Behnken design.** Each run sets two factors at ±1 and the rest at 0, plus center points. For three factors that is 12 edge midpoints plus usually 3 center points, 15 runs, against 20 for a typical CCD (8 + 6 + 6). Box-Behnken designs never run all factors at their extremes together, which helps when corner combinations are risky. They cannot be built in stages from a factorial.

**Finding the optimum.** Write the quadratic part as a matrix B (b₁₁ and b₂₂ on the diagonal, b₁₂/2 off it) and the linear part as a vector b. The stationary point is where the slope is zero:

```formula
xₛ = −½ B⁻¹ b
```

If all eigenvalues of B are negative, xₛ is a maximum; all positive, a minimum; mixed signs, a saddle.

## Example

A batch reactor makes an intermediate whose yield depends on temperature (80 to 100 °C) and reaction time (30 to 60 min). The team runs a rotatable CCD: 4 factorial runs, 4 axial runs at α = 1.414 and 5 center runs, 13 in random order. Coded units are x₁ = (T − 90)/10 and x₂ = (t − 45)/15.

| Run | T (°C) | t (min) | Yield (%) |
| --- | --- | --- | --- |
| 1 | 80.0 | 30.0 | 70.6 |
| 2 | 100.0 | 30.0 | 77.5 |
| 3 | 80.0 | 60.0 | 76.7 |
| 4 | 100.0 | 60.0 | 79.8 |
| 5 | 75.9 | 45.0 | 72.6 |
| 6 | 104.1 | 45.0 | 79.2 |
| 7 | 90.0 | 23.8 | 74.4 |
| 8 | 90.0 | 66.2 | 79.4 |
| 9–13 | 90.0 | 45.0 | 80.4, 80.8, 80.1, 79.4, 79.5 |

The least-squares fit in coded units is:

```formula
ŷ = 80.04 + 2.42x₁ + 1.93x₂ − 2.13x₁² − 1.63x₂² − 0.95x₁x₂
```

R² is 0.986 and the residual standard deviation is 0.51%. Every term is significant: the smallest |t| is 3.73 (the interaction), against t₀.₉₇₅,₇ = 2.365. The five center points give a pure-error estimate, and the lack-of-fit test is far from significant (F = 0.38 with 3 and 4 degrees of freedom, p = 0.77), so the quadratic model is adequate.

The stationary point is x₁ = 0.465, x₂ = 0.457, which is 94.6 °C and 51.9 min, with a predicted yield of 81.0%. Both eigenvalues of B (−2.42 and −1.35) are negative, so it is a maximum.

```chart
{"type": "lines", "title": "Predicted yield versus temperature at three reaction times", "x": ["76", "80", "84", "88", "92", "96", "100", "104"], "series": [{"name": "30 min", "y": [67.58, 70.97, 73.69, 75.71, 77.06, 77.73, 77.71, 77.01]}, {"name": "45 min", "y": [72.48, 75.49, 77.82, 79.47, 80.44, 80.72, 80.32, 79.24]}, {"name": "60 min", "y": [74.11, 76.74, 78.69, 79.96, 80.55, 80.45, 79.68, 78.22]}], "xLabel": "Temperature (°C)", "yLabel": "Predicted yield (%)"}
```

## How to read the results

### In plain words

The curved model fits the 13 batches closely, and the repeated center runs show nothing left that it misses, so it can be trusted inside the tested region. Its peak is at about 94.6 degrees and 52 minutes, with a predicted yield of about 81%. The top of the hill is flat: from 90 to 98 degrees and 45 to 60 minutes, the yield stays within about one point of the best, a comfortable operating window. The best temperature falls slightly as the time gets longer. Run three or four batches at the peak to confirm the yield before changing the process.

### The details

- **Check the model before the optimum.** A good R², a non-significant lack of fit and clean residuals come first; an optimum from a poor model is a guess.
- **The surface is flat near the top.** Between 90 and 98 °C and 45 to 60 min, the predicted yield stays within about one percentage point of the maximum. That flat region is often a better operating window than the exact stationary point, because it tolerates normal drift.
- **The interaction tilts the ridge.** With b₁₂ = −0.95, the best temperature drops slightly as time increases, as the curves show.
- **Confirm.** Run three or four batches at 94.6 °C and 52 min. The average should fall within the prediction interval around 81%.

## Common mistakes

- **Starting with a response surface design.** With more than four or five factors it costs too many runs; screen first.
- **Trusting a stationary point outside the design region.** If xₛ falls far beyond ±α, the model is extrapolating. Move the region (for example, by steepest ascent) and run a new design.
- **Choosing a rotatable α the process cannot run.** Check that the axial settings are feasible before you commit; if not, use a face-centered CCD or Box-Behnken.
- **Too few center points.** They carry the pure-error estimate and the lack-of-fit test. Three to six is typical.

## Frequently asked questions

### Central composite or Box-Behnken?

Use a CCD if you already ran a factorial (you can add the axial points) or want five levels per factor. Use a Box-Behnken if corner combinations are unsafe or you want only three levels. For three factors, Box-Behnken usually needs fewer runs.

### What does rotatable mean?

The precision of a prediction depends only on how far the point is from the center, not on its direction. It is a convenience, not a requirement; a face-centered design is not rotatable but is often more practical.

### What if the stationary point is a saddle?

Then there is no single best point inside the region: the response rises in one direction and falls in another. Follow the rising direction with new runs, or optimize along a ridge that also meets your other constraints.

### What if the region has constraints?

If some combinations cannot be run, a standard design does not fit the region. Use an [optimal design](learn:optimal-design) that picks runs from the feasible region only.
