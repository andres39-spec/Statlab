---
title: Measurement agreement plot: check a gage with 2 readings per part
description: How to check a measurement system by plotting two readings of each part against each other and comparing the band's width with the spread of the parts.
slug: measurement-agreement-plot
category: dominant-cause
tools: stat.dominant-cause.measurement-agreement
related: measurement-system-analysis-explained, gage-rr-crossed, type-1-gage-study, scatterplot, dominant-cause-search-explained
updated: 2026-12-24
---

A **measurement agreement plot** checks whether a measurement system can tell parts apart. You measure each of a set of parts twice, plot the second reading against the first, and look at the cloud of points around the 45° line. The length of the cloud along the line shows how much the parts differ; its width across the line shows how much the measurement disagrees with itself. If the length is several times the width (a ratio of 6 or more is a common guide), the gage is good enough to study the process. The method appears in Keki and Adi Bhote's *World Class Quality* (2nd ed., 2000) as the first check of a [dominant-cause search](learn:dominant-cause-search-explained).

## In plain words

Before studying how parts vary, check that the gauge can tell them apart. Measure each part twice and plot the second reading against the first. If the gauge is good, the points form a long, thin band along the diagonal: long because the parts really differ, thin because the two readings of each part agree. The ratio of the band's length to its width says whether the gauge is good enough; a ratio of 6 or more is a common guide.

## When to use it

- Before any study that depends on measurements, such as a [multi-vari chart](learn:multi-vari-chart), paired comparisons or an experiment. If the gage cannot see the differences, every later tool fails.
- You want a quick check that needs only one person, one gage and a few minutes per part.
- You want to compare two gages, two operators or two labs on the same parts: plot one against the other.
- You want a picture of measurement error that a whole team understands at a glance.

## How it works

1. **Pick the parts.** Choose 15 to 30 parts that cover the range of production, not just typical ones.
2. **Measure each part twice**, in random order, without the operator seeing the first reading. For a comparison of two gages or two operators, measure each part once with each.
3. **Plot reading 2 against reading 1**, with equal scales on both axes, and draw the 45° line where the two readings would agree exactly.
4. **Draw the band.** Enclose the points in a narrow band along the 45° line. Its length along the line, L, reflects the spread of the parts; its width across the line, W, reflects measurement error.
5. **Compare.** A common guide asks for L/W ≥ 6. A band that sits off the 45° line, parallel to it, shows a bias between the two readings.

To calculate the band instead of drawing it, use the average and the difference of each pair. A point's position along the 45° line is proportional to the average of its two readings, and its distance across the line is proportional to their difference. So:

```formula
L = √2 × (largest average − smallest average)
W = (largest difference − smallest difference) / √2
L / W = 2 × range of averages / range of differences
```

The same data give standard deviations, if you prefer them. The measurement standard deviation is the standard deviation of the differences divided by √2, and the part-to-part standard deviation follows from the variance of the averages minus half the measurement variance.

## Example

An extrusion line makes plastic tubes with a nominal wall thickness of 3.0 mm. Before studying wall-thickness variation, the engineer checks the ultrasonic gage. An operator measures 15 tubes at a marked spot, then measures them all again in a different order:

| Tube | Reading 1 | Reading 2 | Tube | Reading 1 | Reading 2 |
| --- | --- | --- | --- | --- | --- |
| 1 | 3.03 | 3.01 | 9 | 3.06 | 3.03 |
| 2 | 2.89 | 2.92 | 10 | 3.10 | 3.12 |
| 3 | 3.15 | 3.17 | 11 | 2.96 | 2.97 |
| 4 | 2.86 | 2.83 | 12 | 3.18 | 3.17 |
| 5 | 3.07 | 3.09 | 13 | 2.85 | 2.87 |
| 6 | 2.98 | 2.97 | 14 | 3.02 | 3.00 |
| 7 | 3.20 | 3.23 | 15 | 3.09 | 3.11 |
| 8 | 2.88 | 2.86 | | | |

Wall thickness in mm.

```chart
{"type": "scatter", "title": "Measurement agreement plot of tube wall thickness", "x": [3.03, 2.89, 3.15, 2.86, 3.07, 2.98, 3.20, 2.88, 3.06, 3.10, 2.96, 3.18, 2.85, 3.02, 3.09], "y": [3.01, 2.92, 3.17, 2.83, 3.09, 2.97, 3.23, 2.86, 3.03, 3.12, 2.97, 3.17, 2.87, 3.00, 3.11], "xLabel": "Reading 1 (mm)", "yLabel": "Reading 2 (mm)"}
```

The averages of the pairs run from 2.845 mm (tube 4) to 3.215 mm (tube 7), a range of 0.37 mm. The differences (reading 2 − reading 1) run from −0.03 to +0.03 mm, a range of 0.06 mm, and average +0.002 mm.

- L = √2 × 0.37 = 0.523 mm
- W = 0.06 / √2 = 0.042 mm
- L / W = 2 × 0.37 / 0.06 = 12.3

In standard deviations: measurement 0.0159 mm, part to part 0.118 mm. Measurement error is about 13% of the total standard deviation of a single reading.

## How to read the results

### In plain words

The gauge passes: the band is about 12 times longer than it is wide, twice the guide of 6. The tubes' walls really differ, by about 0.37 mm from thinnest to thickest, while the two readings of a tube differ by at most 0.03 mm. The second readings are not higher or lower than the first on average, so the band sits right on the diagonal. A study of wall thickness will therefore be studying the extruder, not the gauge. If one point had sat far off the band, it would point to a misread or a moved tube, worth checking before trusting the rest.

### The details

- **The gage passes.** A length-to-width ratio of 12.3 is twice the guide of 6. The gage can separate these tubes, so a study of wall-thickness variation will be studying the process, not the gage.
- **No bias between readings.** The average difference of 0.002 mm is tiny compared with the differences themselves, so the band sits on the 45° line.
- **What a failing plot looks like.** If the readings disagreed by up to ±0.10 mm, the band would be about three times wider and the ratio would drop to about 4. The points would look like a fat cloud rather than a thin line, and the measurement would need work before any process study.
- **Look for odd points.** A single point far from the line points to a misread, a moved part or a setup problem on that reading. Find out which before you trust the rest.
- **What StatLab prints.** Stat › Dominant-Cause Tools › Measurement agreement plot with Reading 1 and Reading 2 gives Δp = 0.52326 mm, Δm = 0.04243 mm and Δp/Δm = 12.33 for the band enclosing every point (10.59 for six standard deviations), the measurement's standard deviation 0.01586 mm against the tubes' 0.11821 mm, 13.29% of a single reading's, and the mean difference 0.00200 mm with a paired t of 0.35 on 14 degrees of freedom, p = 0.735: no sign that the second readings run higher or lower than the first.

## Common mistakes

- **Choosing parts that are too similar.** If all 15 tubes are nearly the same, L is small and a perfectly good gage fails the ratio. Pick parts across the range.
- **Letting the operator see the first reading.** Knowing the first answer pulls the second toward it and makes the band look narrower than it is.
- **Unequal axis scales.** On a stretched axis, the band tilts away from 45° and its width is hard to judge. Use the same scale on both axes.
- **Confusing it with a full gage study.** One operator measuring twice shows repeatability only. Differences between operators, or over days, need a [gage R&R study](learn:gage-rr-crossed) or a comparison plot of one operator against another.

## Frequently asked questions

### Why is a ratio of 6 the guide?

It is a rule of thumb: when the spread of parts is at least six times the spread of measurement error, the measurement adds little to the variation you see. The ratio of ranges is a rough measure, so treat values near 6 as borderline and confirm with a [measurement system analysis](learn:measurement-system-analysis-explained).

### How does it compare with a gage R&R study?

Both separate measurement variation from part variation. A gage R&R study uses several operators and repeats and reports standard deviations and percentages. The measurement agreement plot is quicker and more visual, and is usually enough to decide whether a gage can support a clue-finding study.

### Can I compare two different gages with it?

Yes. Measure each part once on each gage and plot one against the other. A band parallel to the 45° line but shifted shows a bias between the gages; a wider band shows that at least one of them repeats poorly.

### How many parts do I need?

Fifteen to thirty parts is typical. More parts give a better picture of both the band width and the part range.
