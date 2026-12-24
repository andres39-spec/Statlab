---
title: Concentration chart: map where defects occur on a part
description: How to build a concentration chart (defect location map), test whether defects cluster with a chi-square test, and use the pattern to find the cause.
slug: concentration-chart
category: dominant-cause
tools: stat.dominant-cause.concentration
related: multi-vari-chart, pareto-chart, dominant-cause-search-explained, chi-square-goodness-of-fit-test, wafer-plot, components-search
updated: 2026-12-24
---

A **concentration chart** records where each defect is found on a drawing or photo of the part. After a few dozen parts, the marks either spread evenly or pile up in one area. A cluster points to whatever touches, heats, holds or stresses the part at that spot, which is often enough to name the cause. It is also called a defect location check sheet or defect map, and it is one of the clue-generating tools of a [dominant-cause search](learn:dominant-cause-search-explained).

## In plain words

Mark every defect on a drawing of the part, one part after another. After a few dozen parts, the marks either spread evenly or pile up in one spot. A pile-up points to whatever touches, heats, holds or presses on the part right there, which is often enough to name the cause. That drawing with its marks is a concentration chart.

## When to use it

- The defect is visible and has a location: scratches, dents, paint inclusions, porosity, voids, solder bridges, leaks.
- A [Pareto chart](learn:pareto-chart) has picked the defect type, and now you need to know where on the part it happens.
- You suspect the cause is a fixture, a tool, a conveyor or a handling step, each of which touches the part in a specific place.
- You want a quick, cheap study that inspectors can run on the line with a printed drawing and a pen.

## How it works

1. **Draw the part.** Use a simple outline, with every view where defects can appear. Divide it into zones of equal area if you plan to count; a grid works for flat parts.
2. **Mark each defect** where it is found, with a symbol for each defect type if there are several. Note the part number, time, cavity or fixture, so you can split the chart later.
3. **Collect enough parts** to see a pattern: often 20 to 50 parts, or about 100 defects.
4. **Count by zone and compare with an even spread.** If the zones have equal area and defects land at random, each zone should get about the same count. A chi-square goodness-of-fit test checks whether the differences are larger than chance:

```formula
χ² = Σ (observed − expected)² / expected,  with (number of zones − 1) degrees of freedom
```

If zones differ in area, make each expected count proportional to its area.

5. **Read the pattern against the process.** Ask what touches or acts on the part at the hot spot, and when.

## How to do it in StatLab

StatLab does not take a picture of the part to mark on: draw and mark the part on paper or on screen as usual, then type what the marks say, either each defect's zone or its position.

1. **By zone:** a column naming each defect's zone, one row per defect, or each zone once with a column of its count; and, if the zones differ in size, a column of each zone's area. **By position:** a column of each defect's x and one of its y, measured from a corner of the part, with an optional column of counts.
2. Choose **Stat › Dominant-Cause Tools › Concentration chart…**, pick **By zone** or **By position on a grid**, and the columns. For a grid, give its columns and rows (counted from the left and from the bottom) and, if the positions do not reach the part's edges, the part's extent; defects outside it are counted apart.
3. Press **OK**. StatLab counts the defects in each zone or cell, gives each one's share of the area, its expected count, its density (observed over expected) and its standardized deviation, draws the counts as bars by zone or as a heat map on the grid, names the densest places, and tests an even spread by area with the chi-square test. When some places expect fewer than 5 defects it also gives the exact p-value, counting every way the defects can fall, or, when there are too many ways, a simulated one from the **Seed** and **Simulations** given.

## Example

A metal furniture plant powder-coats cabinet doors. Final inspection finds too many dirt inclusions, small specks trapped in the coating. The team prints a front view of the door divided into a grid of 3 rows and 4 columns of equal size, and an inspector marks every inclusion on 40 consecutive doors. The counts by zone:

| | Column 1 | Column 2 | Column 3 | Column 4 | Row total |
| --- | --- | --- | --- | --- | --- |
| Top row | 8 | 29 | 33 | 7 | 77 |
| Middle row | 5 | 9 | 11 | 4 | 29 |
| Bottom row | 3 | 4 | 5 | 2 | 14 |

```chart
{"type": "bar", "title": "Dirt inclusions by zone on 40 cabinet doors", "categories": ["Top 1", "Top 2", "Top 3", "Top 4", "Middle 1", "Middle 2", "Middle 3", "Middle 4", "Bottom 1", "Bottom 2", "Bottom 3", "Bottom 4"], "values": [8, 29, 33, 7, 5, 9, 11, 4, 3, 4, 5, 2], "yLabel": "Inclusions"}
```

There are 120 inclusions in 12 zones of equal area, so an even spread would put 10 in each zone. The chi-square statistic is 114.0 with 11 degrees of freedom. The 5% critical value is 19.68, and the p-value is far below 0.001. In StatLab, the zones in one column and their counts in another give the same 114.0 on 11 degrees of freedom; every expected count is 10, so no exact count is needed, and the densest zones, Top 3 and Top 2, hold 51.67% of the inclusions on 16.67% of the door.

## How to read the results

### In plain words

The specks are far from even: the two top-center zones hold 62 of the 120, about half, in one sixth of the door. Specks falling at random would almost never pile up like that. The doors hang from two hooks right above those zones, and coating flakes off the hooks onto the door below. Cleaning the hooks and charting the next 40 doors will show whether the pile-up goes away.

### The details

- **The defects are not random.** A chi-square of 114 against a critical value of about 20 leaves no doubt.
- **The cluster has a shape.** The two top-center zones hold 62 of the 120 inclusions (52%) in one sixth of the area. Counts fall off toward the bottom of the door and toward the sides.
- **Match the shape to the process.** The doors hang on a conveyor from two hooks that sit above columns 2 and 3. Coating builds up on the hooks over many passes through the oven, then flakes off and falls onto the door just below. The cluster sits right under the hooks.
- **Confirm with a before-and-after check.** The team strips the hooks and adds a cleaning schedule. A new concentration chart on the next 40 doors should show fewer inclusions and no cluster under the hooks. If the cluster stays, the hooks were not the cause.
- **The chart does not stop at "top center".** It turned a vague complaint, "dirt in the paint", into a specific suspect that can be checked in a day.

## Common mistakes

- **Recording only a count per part.** A tally without locations throws away the clue. The point of the chart is the position.
- **Unequal zones.** Comparing counts across zones of different areas makes larger zones look worse. Use equal zones or weight the expected counts by area.
- **Mixing defect types.** Scratches and inclusions can have different causes and different patterns. Use a separate symbol for each, or a separate chart.
- **Too few parts.** With 10 defects, a cluster can appear by chance. Collect enough to make the test meaningful; a common guide for the chi-square test is an expected count of at least 5 per zone.
- **Ignoring time and position in the process.** Note the fixture, cavity, carrier or time for each part. A cluster that appears only on one carrier or one cavity is an even stronger clue.

## Frequently asked questions

### What is the difference between a concentration chart and a Pareto chart?

A [Pareto chart](learn:pareto-chart) ranks defect types by count. A concentration chart shows where one type of defect appears on the part. Use the Pareto chart to choose the defect, then the concentration chart to locate it.

### Is a concentration chart the same as a measles chart?

Yes, the names are used for the same idea: marking defect locations on a picture of the part. Some plants call it a defect location check sheet or a defect map. The [wafer plot](learn:wafer-plot) is a specialized version for semiconductor wafers.

### How many parts do I need?

Enough to see a pattern and to make the test meaningful: often 20 to 50 parts, or enough for an expected count of at least 5 defects per zone. If you need more zones to see the detail, you need more parts.

### What if the defects are spread evenly?

That is also a clue. An even spread points away from anything that touches the part in one place, toward causes that act on the whole surface, such as the coating material, the environment or the overall process settings. Look at time and other families next, for example with a [multi-vari chart](learn:multi-vari-chart).
