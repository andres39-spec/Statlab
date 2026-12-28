---
title: Wafer plot: map measurements across a semiconductor wafer
description: What a wafer plot shows, how sites or dies are mapped onto the wafer, a 13-site film thickness example, and how to read radial and side-to-side patterns.
slug: wafer-plot
category: graphs
tools: graph.advanced.wafer
related: concentration-chart, heatmap, contour-plot, multi-vari-chart, variability-chart
updated: 2026-12-02
---

A **wafer plot**, or wafer map, draws measurements at their physical positions on a semiconductor wafer. Each measurement site, or each die, appears at its x-y location inside the wafer outline, colored or labeled by its value or by pass and fail. Because many process problems leave a spatial fingerprint, such as a thick center, a thin edge, one side hotter than the other or a scratch across the surface, the map often points straight at the cause that a table of numbers hides.

## In plain words

A wafer plot draws each measurement at its real position on a silicon wafer, inside the wafer's outline, like a weather map that colors each town by its temperature. Many process problems leave a pattern on the surface, such as a thick center, a thin edge, one side hotter than the other or a scratch, and the map shows it at once where a table of numbers hides it.

## When to use it

- You measure a film thickness, sheet resistance, line width or etch depth at several sites per wafer and want to see the pattern.
- You have die-level test results (pass/fail or bin codes) and want to see where failures cluster.
- You compare a process before and after a change to the tool, such as a new gas distribution plate or a heater adjustment.
- You stack many wafers to find a pattern common to all of them, which points to the tool rather than to one wafer.

## How it works

1. Record each value with its site coordinates (x, y) relative to the wafer center, usually in mm, and with the wafer notch or flat as the orientation reference.
2. Draw the wafer outline and place each site at its position.
3. Color each site on a sequential scale (light to dark) or a diverging scale around the target, and print the value if there is room. For die maps, color each die by pass/fail or bin.
4. Optionally interpolate between sites to draw a smooth contour map. With few sites, keep the original points visible: the colors between them are invented by the interpolation.

Two summary numbers usually go with the map. Definitions vary between companies, so state which one you use:

```formula
Non-uniformity (range) = (max − min) / (2 × mean) × 100%
Non-uniformity (σ)     = s / mean × 100%
```

Many sites also exclude a ring a few millimeters wide at the wafer edge.

## Example

A deposition tool grows a silicon oxide film with a target of 100 nm on 200 mm wafers. An ellipsometer measures 13 sites: the center, an inner ring of 4 sites at 45 mm radius and an outer ring of 8 sites at 90 mm. Coordinates are in mm with the notch at the bottom (negative y).

| Site | Ring | x (mm) | y (mm) | Thickness (nm) |
| --- | --- | --- | --- | --- |
| 1 | Center | 0 | 0 | 101.1 |
| 2 | Inner | 0 | 45 | 100.6 |
| 3 | Inner | 45 | 0 | 101.3 |
| 4 | Inner | 0 | −45 | 100.7 |
| 5 | Inner | −45 | 0 | 100.0 |
| 6 | Outer | 0 | 90 | 98.9 |
| 7 | Outer | 64 | 64 | 99.5 |
| 8 | Outer | 90 | 0 | 99.8 |
| 9 | Outer | 64 | −64 | 99.4 |
| 10 | Outer | 0 | −90 | 99.0 |
| 11 | Outer | −64 | −64 | 98.3 |
| 12 | Outer | −90 | 0 | 98.2 |
| 13 | Outer | −64 | 64 | 98.3 |

Summary: mean 99.62 nm, standard deviation 1.07 nm, range 98.2 to 101.3 nm. Non-uniformity is (101.3 − 98.2) / (2 × 99.62) = 1.56% by the range definition, or 1.07 / 99.62 = 1.08% by the σ definition.

On the map, two patterns overlap:

- **Radial.** The film is thickest in the middle and thins toward the edge: 101.1 nm at the center, an average of 100.65 nm on the inner ring and 98.93 nm on the outer ring. That dome shape is typical when gas flow or temperature is stronger at the center.
- **Side to side.** The left half is thinner than the right. On the outer ring, the three sites with negative x average 98.27 nm, against 99.57 nm for the three with positive x; on the inner ring, site 5 on the left reads 100.0 against 101.3 for site 3 on the right.

The two patterns call for different fixes. The dome relates to the center-to-edge balance of the tool; the left-right tilt suggests an uneven heater zone or a partly blocked gas inlet on one side. Neither shows in the mean of 99.62 nm or in the single non-uniformity number, which only say "how uneven", not "where".

## How to read the results

### In plain words

The film averages 99.62 nm, close to its 100 nm target, but the map shows two patterns. It is thickest in the center and thins toward the edge, a dome typical of gas flow or heat that is stronger in the middle. And the left side is thinner than the right, by about 1.3 nm on the outer ring, which suggests an uneven heater zone or a partly blocked gas inlet on one side. The two need different fixes, and neither shows in the average or in a single unevenness number. Check whether the same patterns repeat on other wafers, which would point to the tool.

### The details

- **Center versus edge:** a dome (thick center) or a dish (thin center) points to radial gas flow, temperature or rotation effects.
- **One side versus the other:** a gradient across the wafer suggests an uneven heater, gas inlet or chamber tilt. Note its direction relative to the notch.
- **Rings:** concentric bands often come from rotation or from the edge ring hardware.
- **Lines or arcs of failing dies:** often a scratch from handling.
- **Clusters:** a particle or a local defect source.
- **Patterns repeated across wafers** point to the tool; patterns that move from wafer to wafer point to the incoming material or handling.

## Drawing it in StatLab

Choose **Graph › Advanced plots › Wafer plot** and give the x and y columns, in mm from the wafer's center, and either a column of measured values or a column of pass and fail or bin codes. The wafer's diameter is the one you give, or the smallest of 100, 125, 150, 200 and 300 mm that holds every site. With a wafer column, StatLab draws one map per wafer, up to 25 on one color scale, or stacks them, each site showing its mean over the wafers.

For the 13 sites above it gives both non-uniformities, 1.56% and 1.08%, the mean of each ring, and two patterns fitted together by least squares, a bowl and a tilt: the edge lies 2.77 nm below the center, and the film rises 1.91 nm from one side to the other, toward the right. Each is named only when the sites' scatter could hardly give it by chance (here both p-values are below 0.001). The smooth shading, if you turn it on, is an inverse-distance mean of the sites, which stay drawn on top.

```formula
value = b₀ + b₁(x/R) + b₂(y/R) + b₃(r/R)²
```

For dies it gives the yield, by ring and by quadrant, and says whether the lowest ring and the lowest quadrant fall further below the rest than luck would easily give.

## Common mistakes

- **Losing the orientation.** Always plot with the notch or flat in a fixed position; otherwise patterns rotate from map to map and cannot be compared.
- **Over-trusting interpolation.** With 13 sites, a smooth color map between them is mostly invention. Show the sites.
- **Comparing non-uniformity numbers with different definitions** or different edge exclusions.
- **Relying on one wafer.** A single map can show a wafer-specific accident. Look at several wafers, or at the average map of a lot.
- **Changing the color scale between maps.** Use one scale when you compare maps.

## Frequently asked questions

### What is a wafer map used for?

To show where on the wafer a measured value is high or low, or where dies fail, so that spatial patterns can be traced to their cause in the process tool or handling.

### How is wafer non-uniformity calculated?

Common definitions are (max − min) / (2 × mean) and the standard deviation divided by the mean, both as percentages. Companies differ, and some exclude an edge ring, so always state the definition.

### Can I use a wafer plot for parts that are not wafers?

The same idea applies to any part: plot defect or measurement locations on a drawing of the part. For defect locations on general parts, see the [concentration chart](learn:concentration-chart).

### How many measurement sites do I need?

Enough to resolve the pattern you care about. Five sites can show center versus edge; 9 to 13 can also show a side-to-side tilt; dozens or more are needed to see rings or local spots.
