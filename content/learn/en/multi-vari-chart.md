---
title: Multi-vari chart: how to find the largest family of variation
description: How a multi-vari chart splits variation into within-piece, piece-to-piece and time-to-time families, with a worked lathe example and tips for planning a study.
slug: multi-vari-chart
category: quality-tools
tools: stat.quality.multi-vari
related: variability-chart, dominant-cause-search-explained, components-search, concentration-chart, main-effects-plot
updated: 2026-12-24
---

A **multi-vari chart** shows how a measurement varies at several levels at once: within one part, from part to part, and from one time period to another. By plotting all three on one chart, it shows which **family of variation** is largest, and that tells you where to look for the cause. It is one of the first tools of a [dominant-cause search](learn:dominant-cause-search-explained), because it cuts the list of suspects without changing the process.

## In plain words

A multi-vari chart shows how a measurement varies at three levels at once: within one part, from one part to the next, and from one hour or shift to another. Seeing all three on one chart shows which kind of variation is biggest, and that tells you where to look for the cause, like a detective narrowing the suspects to one room before searching it. It needs no changes to the process, just careful sampling.

## When to use it

- A process makes too many parts out of tolerance and you do not know where the variation comes from.
- Operators keep adjusting a setting, and you suspect the adjustments are not addressing the real problem.
- You want to narrow a long list of possible causes before running experiments.
- You need a picture of how a process varies over a shift or a day, without stopping production.

## How it works

The study samples the process in a structured way, without changing anything:

1. **Choose the families.** The usual three are **within-piece** (positional: two ends of a shaft, four corners of a panel, cavities of a mold), **piece-to-piece** (cyclical: consecutive parts made a few seconds apart) and **time-to-time** (temporal: hours, shifts, days, lots).
2. **Sample consecutive parts at intervals.** Take 3 to 5 consecutive parts, measure each at the same positions, wait, and repeat. Keep the clock running long enough to see the usual range of variation. A useful guide is to continue until the study shows most (around 80%) of the variation seen in production.
3. **Plot.** For each part, plot the readings at each position and join them with a vertical line or a line between positions. Group the parts by time period and connect the period averages.
4. **Compare the families.** Use the average span within a piece, the average span of piece averages within a time period, and the span of the period averages.

```formula
Within-piece = average of (largest − smallest reading on each piece)
Piece-to-piece = average, over periods, of (largest − smallest piece average)
Time-to-time = largest − smallest period average
```

The family with the largest span holds the dominant cause. For a formal split into variance components, a nested ANOVA does the same job with more arithmetic, but the chart is usually enough to decide where to look next.

## Example

A lathe turns steel shafts between centers. The drawing calls for a diameter of 20.000 to 20.020 mm, and final inspection is rejecting shafts for undersize. Operators adjust the tool offset after each reject, with no lasting effect. The engineer samples 3 consecutive shafts every two hours and measures each one near the headstock end and near the tailstock end.

| Time | Shaft | Headstock end | Tailstock end | Shaft average |
| --- | --- | --- | --- | --- |
| 7:00 | 1 | 20.012 | 19.998 | 20.0050 |
| 7:00 | 2 | 20.009 | 19.996 | 20.0025 |
| 7:00 | 3 | 20.014 | 20.001 | 20.0075 |
| 9:00 | 1 | 20.010 | 19.997 | 20.0035 |
| 9:00 | 2 | 20.013 | 20.000 | 20.0065 |
| 9:00 | 3 | 20.011 | 19.996 | 20.0035 |
| 11:00 | 1 | 20.015 | 20.002 | 20.0085 |
| 11:00 | 2 | 20.012 | 19.997 | 20.0045 |
| 11:00 | 3 | 20.010 | 19.998 | 20.0040 |
| 13:00 | 1 | 20.011 | 19.996 | 20.0035 |
| 13:00 | 2 | 20.014 | 20.001 | 20.0075 |
| 13:00 | 3 | 20.012 | 19.999 | 20.0055 |

```chart
{"type": "lines", "title": "Multi-vari chart of shaft diameter by position, shaft and time", "x": ["7:00 #1", "7:00 #2", "7:00 #3", "9:00 #1", "9:00 #2", "9:00 #3", "11:00 #1", "11:00 #2", "11:00 #3", "13:00 #1", "13:00 #2", "13:00 #3"], "series": [{"name": "Headstock end", "y": [20.012, 20.009, 20.014, 20.010, 20.013, 20.011, 20.015, 20.012, 20.010, 20.011, 20.014, 20.012]}, {"name": "Tailstock end", "y": [19.998, 19.996, 20.001, 19.997, 20.000, 19.996, 20.002, 19.997, 19.998, 19.996, 20.001, 19.999]}], "xLabel": "Time and shaft", "yLabel": "Diameter (mm)"}
```

The three families:

| Family | How it is measured | Size (mm) |
| --- | --- | --- |
| Within-piece | Average difference between the two ends (0.012 to 0.015 on every shaft) | 0.0135 |
| Piece-to-piece | Average range of the three shaft averages in each period (0.0050, 0.0030, 0.0045, 0.0040) | 0.0041 |
| Time-to-time | Range of the period averages (20.0045 to 20.0057) | 0.0012 |

## How to read the results

### In plain words

Most of the variation is within each shaft: every shaft is about 0.0135 mm larger at the headstock end than at the tailstock end, a taper built into each part. Shaft-to-shaft differences are much smaller, about 0.004 mm, and the hour-to-hour drift is tiny, about 0.001 mm. That explains why adjusting the tool offset after each reject never helped: an offset moves both ends together and cannot remove a taper. A steady taper on a lathe points to the tailstock being out of line with the spindle; it was, and once it was corrected the shafts fit the tolerance comfortably.

### The details

- **Within-piece variation dominates.** Every shaft is about 0.0135 mm larger at the headstock end than at the tailstock end. The two lines on the chart run parallel and never cross. That is a taper, built into each part.
- **Time-to-time is small.** The period averages differ by only 0.0012 mm. Tool wear and warm-up, the reasons behind all those offset adjustments, are not the problem. Moving the offset shifts both ends together and cannot remove a taper.
- **Piece-to-piece is second.** About 0.004 mm of variation between consecutive shafts is real but much smaller than the taper.
- **Where to look next.** A consistent taper on a lathe turning between centers points to the alignment of the tailstock with the spindle axis, or to the part deflecting more at one end. The engineer checks the tailstock alignment and finds it offset. After correcting it, the remaining spread (piece-to-piece plus time-to-time) is well inside the 0.020 mm tolerance.
- **What StatLab prints.** Stat › Quality Tools › Multi-vari chart with Diameter as the response and Time, Shaft and End as the factors draws each shaft's two ends, joins the shaft averages within each time and the time averages across, and gives these three families: time 0.001167 mm, shaft within time 0.004125 mm and end within shaft 0.013500 mm. Its variance components give the end within a shaft 100% of the variance: with one reading at each end, that family stands in for the error, and the time's and the shaft's components, estimated below 0, are shown as 0.

## Common mistakes

- **Too short a study.** If the study runs for an hour and the problem shows up weekly, the time-to-time family looks small only because the study missed it. Run until you see the usual range of the problem.
- **Changing the process during the study.** A multi-vari study observes; it should not include adjustments, unless you record them and treat them as a family.
- **Measuring different positions on different parts.** Within-piece variation only appears if every piece is measured at the same positions.
- **Ignoring the measurement system.** If the gage varies as much as the parts, every family looks large. Check the gage first, for example with a [measurement agreement plot](learn:measurement-agreement-plot).
- **Using only the overall standard deviation.** It mixes all families into one number and hides the structure the chart reveals.

## Frequently asked questions

### What is the difference between a multi-vari chart and a variability chart?

Both show data grouped by several factors. A multi-vari chart is built around families of variation and connects averages to show how each level shifts. A [variability chart](learn:variability-chart) plots every observation in a hierarchy of factors and often adds a chart of standard deviations, so it is common in gage studies and in comparing the spread of groups.

### How many parts do I need for a multi-vari study?

Often 3 to 5 consecutive parts per period and 4 to 6 periods are enough, if the periods cover the full range of the problem. What matters more than the count is that the sampling captures the variation that causes the rejects.

### What if two families are about the same size?

Then you have two causes to pursue, or one cause that acts on both. Split the larger family further (for example, by cavity or by spindle) and repeat the study.

### Can I use a multi-vari chart with more than three families?

Yes. Add families such as cavity, operator, material lot or machine. With more than three or four levels the chart gets crowded, so draw separate charts for different pairs of factors.
