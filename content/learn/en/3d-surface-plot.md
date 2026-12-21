---
title: 3D surface plot: picture a response over two factors
description: What a 3D surface plot shows, how it is built from a model or grid, a heat-sealing example with a long ridge, and why perspective can hide what matters.
slug: 3d-surface-plot
category: graphs
tools: graph.3d.surface
related: contour-plot, 3d-wireframe-plot, response-surface-design, response-optimizer, doe-explained
updated: 2026-12-02
---

A **3D surface plot** draws a response as a landscape over two variables: the two factors span the floor, the response is the height, and a shaded surface joins the heights over a grid. It gives an immediate feel for the shape of a relationship: a hill, a valley, a ridge or a saddle. It is most often used to picture a model fitted to a [response surface design](learn:response-surface-design), alongside a [contour plot](learn:contour-plot) that shows the same surface from above.

## In plain words

Picture a map of hills and valleys. A 3D surface plot draws one for your process: two settings you can change, such as temperature and time, run along the floor, and the height of the landscape is the result you get, such as how strong a seal is. One look shows where the result is highest, where the ground is flat and safe, and where a small change in a setting makes a big change in the result. The landscape comes from a formula fitted to an experiment, so it shows what the formula predicts, not every part you measured.

## When to use it

- You want a first, intuitive look at how a response depends on two factors at once.
- You need to show non-specialists why the best setting is a region, a ridge or a corner, rather than a single point.
- You want to see curvature and interaction together: a twisted or tilted surface means the factors interact.
- You have measured values on a regular grid, such as heights across a part, and want to see their overall shape.

## How it works

1. Lay a grid over the two factors, for example 30 × 30 points across the tested range.
2. Compute the response at each grid point, from the fitted equation or by interpolating measured data.
3. Join neighboring points into small patches and shade them, usually with a color scale tied to height, so the eye can judge height from color as well as position.
4. Project the result in perspective from a chosen viewing angle. A good tool lets you rotate the view.

A [3D wireframe plot](learn:3d-wireframe-plot) is the same construction drawn as a mesh of lines without shading. With more than two factors, the plot holds the others at fixed values.

## Example

A packaging engineer studies the seal strength of a pouch (N/15 mm) against jaw temperature (130 to 170 °C) and dwell time (0.4 to 1.2 s). With coded units x₁ = (temperature − 150) / 20 and x₂ = (dwell − 0.8) / 0.4, the model fitted to a central composite design is:

```formula
Strength = 18 + 3.0x₁ + 2.0x₂ − 2.5x₁² − 0.8x₂² − 1.6x₁x₂
```

The heights the surface is drawn through, on a coarse grid (N/15 mm):

| Dwell \ Temperature | 130 °C | 140 °C | 150 °C | 160 °C | 170 °C |
| --- | --- | --- | --- | --- | --- |
| 1.2 s | 15.3 | 17.9 | 19.2 | 19.3 | 18.1 |
| 1.0 s | 14.1 | 17.1 | 18.8 | 19.3 | 18.5 |
| 0.8 s | 12.5 | 15.9 | 18.0 | 18.9 | 18.5 |
| 0.6 s | 10.5 | 14.3 | 16.8 | 18.1 | 18.1 |
| 0.4 s | 8.1 | 12.3 | 15.2 | 16.9 | 17.3 |

Seen in 3D, the surface climbs steeply from the cold, short corner (130 °C and 0.4 s, 8.1 N/15 mm) and levels off into a long, almost flat ridge across the back. The model's highest point is 19.4 N/15 mm at 155.9 °C and 1.18 s, but the ridge matters more than the peak:

- Along the ridge, strength barely changes: 19.2 at 150 °C and 1.2 s, 19.3 at 160 °C and 1.0 s, 19.0 at 165 °C and 0.95 s.
- Across the ridge, it drops quickly. At 160 °C, cutting dwell from 1.0 to 0.4 s loses 2.4 N/15 mm; at 130 °C, the same cut loses 6.0.

The curvatures confirm the picture: in the direction along the ridge the surface bends only about one sixth as sharply as across it. Predicted strength is at least 19 N/15 mm over about 14% of the tested region, a band running from about 148 °C at 1.2 s to 165 °C at 0.85 s.

The practical message is a trade-off: the line can run hotter with a shorter dwell, and gain speed, with almost no loss in strength, as long as it stays on the ridge. The peak sits close to the 1.2 s edge of the region, so the engineer should not assume strength keeps rising with longer dwell beyond what was tested.

## How to read the results

### In plain words

The seal is weakest in the cold, short corner, at about 8.1, and climbs to a long, nearly flat ridge near 19. Along that ridge you can trade heat for time: running hotter with a shorter dwell keeps the seal almost as strong and makes the line faster. Across the ridge the strength falls quickly, so stay on it. The very top sits at the edge of what was tested, so do not assume a longer dwell would keep helping.

### The details

- **Overall shape first.** Is it a dome, a bowl, a ridge, a saddle, or a tilted plane?
- **Where the surface is flat.** Flat areas near the top are robust settings: small drifts in the factors barely move the response.
- **Where it is steep.** Steep areas are sensitive; avoid running there.
- **Twist.** If the slope along one factor changes with the other, the factors interact.
- **Exact numbers.** Read them from a contour plot or the model, not from the 3D view.

## Common mistakes

- **Trusting one viewing angle.** A peak can hide a valley behind it. Rotate the plot, or check the contour plot.
- **Reading heights off the picture.** Perspective makes the front look taller than the back. A 3D view is for shape, not for values.
- **Adding 3D to data that do not need it.** Bar charts and pie charts drawn in 3D distort values and add nothing. Use 3D only when two continuous factors really define a surface.
- **Extrapolating the surface.** The model is a local approximation; outside the tested region, the surface is a guess.
- **Forgetting the other factors.** With more factors, the plot is one slice at fixed settings; say which.

## Frequently asked questions

### When should I use a 3D surface plot instead of a contour plot?

Use the surface plot to see and explain the overall shape; use the [contour plot](learn:contour-plot) to read settings and values. They work best together.

### What is the difference between a surface plot and a wireframe plot?

A surface plot shades the patches between grid lines; a [wireframe plot](learn:3d-wireframe-plot) shows only the grid lines. Wireframes let you see through the surface, but fine meshes get busy.

### What does a ridge on a response surface mean?

That many combinations of the two factors give nearly the same response. You can choose among them on other grounds, such as cost or speed, which makes a ridge useful in practice.

### Can I make a 3D surface plot from experimental data without a model?

Yes, by interpolating measured points onto a grid, but the surface between points is invented by the interpolation. A fitted model, checked for lack of fit, is a sounder basis.

### What does StatLab draw from this table?

Graph › 3D plots › 3D surface plot takes the 25 strengths as rows of Temperature, Dwell and Strength. They cover every pairing of the five temperatures and five dwell times, so StatLab draws them as they are, with no model, seen from above at an angle and shaded by round bands of strength. It names the highest strength in the table, 19.3 N/15 mm, first reached at 160 °C and 1.0 s, and the lowest, 8.1 N/15 mm at 130 °C and 0.4 s.
