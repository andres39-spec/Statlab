---
title: Control charts explained: types, limits and how to read them
description: What a control chart is, how its limits are calculated, the main chart types for measurements and counts, and how to read one, with a worked Xbar-R example.
slug: control-charts-explained
category: spc
tools:
related: choosing-a-control-chart, special-cause-tests, xbar-r-chart, i-mr-chart, p-chart, what-is-spc
updated: 2026-12-02
---

A **control chart** is a plot of process data in time order with a center line and two control limits calculated from the process itself. As long as the points stay between the limits without unusual patterns, the process is stable and its variation comes from common causes. A point beyond a limit, or a pattern such as a long run on one side of the center, signals a special cause worth investigating. There are charts for measurements, for counts of defects and defectives, for small shifts and for several characteristics at once, but they all work the same way.

## In plain words

A control chart plots measurements in the order they were made, with a center line at the average and two lines above and below it that mark how far ordinary, everyday variation reaches. Those lines come from the process's own data, not from the specification. While the points stay between the lines without odd patterns, the process is steady and predictable. A point outside the lines, or a strange pattern such as a long streak on one side, means something specific has changed and is worth finding.

## What every control chart has

- **The plotted statistic**: a single measurement, a subgroup average, a subgroup range, a proportion defective, a count of defects, or a weighted average of recent values.
- **A center line**: the average of that statistic, either from the data or from a known standard.
- **An upper and a lower control limit (UCL and LCL)**: usually three standard errors of the plotted statistic above and below the center line.

Charts for measurements usually come in pairs: one chart follows the **location** (the average or individual values) and the other follows the **spread** (ranges, standard deviations or moving ranges). Both must be stable before you can call the process stable.

Control charts are used in two phases. In **Phase I** you collect historical data, compute trial limits, look for special causes and remove the points they explain. In **Phase II** you freeze those limits and plot new data against them as production continues. The [implementation guide](learn:spc-implementation-guide) covers both.

## How the limits are calculated

All Shewhart charts follow one pattern:

```formula
limits = center line ± 3 × (standard error of the plotted statistic)
```

The standard error is estimated from **short-term** variation: the ranges or standard deviations within subgroups, or the moving ranges between consecutive individual values. This is deliberate. Variation within a subgroup reflects only the common causes acting over a short time; if you used the standard deviation of all the data instead, any shift during the data collection would widen the limits and hide itself.

For charts of counts, the standard error comes from a probability model: the binomial distribution for defectives (P and NP charts) and the Poisson distribution for defects (C and U charts).

Each chart's article gives its exact formulas and constants. The constants (A₂, D₃, D₄, d₂ and others) depend only on the subgroup size and turn an average range or standard deviation into three-sigma limits.

## Example: an Xbar-R chart of wall thickness

A molding cell makes housings with a nominal wall thickness of 2.50 mm. Every hour, a technician measures 5 consecutive housings. After 20 hours there are 20 subgroups of 5. The first subgroup was 2.499, 2.475, 2.551, 2.510 and 2.513 mm, with a mean of 2.5096 mm and a range of 2.551 − 2.475 = 0.076 mm. The same is done for every hour.

For the 20 subgroups, the grand average of the means is x̄̄ = **2.5000 mm** and the average range is R̄ = **0.04315 mm**. With subgroups of 5, the constants are A₂ = 0.577, D₃ = 0 and D₄ = 2.114.

```formula
Xbar chart:  UCL = x̄̄ + A₂R̄ = 2.5000 + 0.577 × 0.04315 = 2.5249
             LCL = x̄̄ − A₂R̄ = 2.5000 − 0.577 × 0.04315 = 2.4751
R chart:     UCL = D₄R̄ = 2.114 × 0.04315 = 0.0912
             LCL = D₃R̄ = 0
```

```chart
{"type": "control", "title": "R chart of wall thickness (subgroups of 5)", "y": [0.076, 0.019, 0.03, 0.037, 0.032, 0.032, 0.032, 0.048, 0.031, 0.05, 0.03, 0.063, 0.05, 0.076, 0.045, 0.041, 0.039, 0.051, 0.056, 0.025], "center": 0.04315, "ucl": 0.0912, "lcl": 0, "xLabel": "Subgroup (hour)", "yLabel": "Range (mm)"}
```

```chart
{"type": "control", "title": "Xbar chart of wall thickness (subgroups of 5)", "y": [2.5096, 2.4992, 2.4976, 2.4956, 2.5058, 2.5084, 2.501, 2.486, 2.4974, 2.5114, 2.4956, 2.4958, 2.4986, 2.528, 2.4926, 2.4906, 2.496, 2.5088, 2.495, 2.487], "center": 2.5, "ucl": 2.5249, "lcl": 2.4751, "xLabel": "Subgroup (hour)", "yLabel": "Mean thickness (mm)"}
```

Read the R chart first. All 20 ranges are below 0.0912 mm, so the spread within each hour is stable, and R̄ is a sound basis for the Xbar limits. The short-term standard deviation it implies is σ̂ = R̄ / d₂ = 0.04315 / 2.326 = 0.0186 mm.

Then read the Xbar chart. Subgroup 14 has a mean of 2.5280 mm, above the upper limit of 2.5249 mm. The housings that hour were thicker than the process normally makes. The team traced it to a resin drying problem that hour, fixed the dryer alarm, and removed subgroup 14 before freezing the limits for daily use. The other 19 points show no pattern; the [tests for special causes](learn:special-cause-tests) find nothing else.

The step-by-step method, with all the constants, is in the [Xbar-R chart](learn:xbar-r-chart) article.

## The types of control charts

Charts are grouped by the kind of data they plot. The table lists every type covered in these articles.

| Family | Chart | Plots | Use it when |
| --- | --- | --- | --- |
| Measurements in subgroups | [Xbar-R](learn:xbar-r-chart) | Subgroup means and ranges | Subgroups of about 2 to 9 parts |
| | [Xbar-S](learn:xbar-s-chart) | Subgroup means and standard deviations | Subgroups of 10 or more, or sizes that vary |
| | [Xbar](learn:xbar-chart), [R](learn:r-chart), [S](learn:s-chart) | One of the pair on its own | You need only location or only spread |
| | [I-MR-R/S](learn:i-mr-r-s-chart) | Subgroup means as individuals, plus within-subgroup spread | Natural variation between subgroups, such as batches |
| | [Zone chart](learn:zone-chart) | Cumulative zone scores | You want the run tests built into one simple rule |
| Individual measurements | [I-MR](learn:i-mr-chart) | Individual values and moving ranges | One value per time period |
| | [Individuals](learn:individuals-chart), [moving range](learn:moving-range-chart) | One of the pair on its own | |
| | [Z-MR](learn:z-mr-chart) | Standardized values | Short runs of several part numbers on one chart |
| Defectives (pass/fail units) | [P](learn:p-chart) | Proportion defective | Subgroup sizes that vary |
| | [NP](learn:np-chart) | Number defective | Constant subgroup size |
| | [Laney P′](learn:laney-p-chart) | Proportion, with limits adjusted for extra variation | Very large subgroups where P chart limits are too tight |
| Defects (counts) | [C](learn:c-chart) | Defects per unit | Constant inspection area or quantity |
| | [U](learn:u-chart) | Defects per unit of opportunity | Inspection quantity that varies |
| | [Laney U′](learn:laney-u-chart) | Rate, with limits adjusted for extra variation | Very large subgroups |
| Time-weighted | [Moving average](learn:moving-average-chart) | Average of the last w points | Small shifts, one value at a time |
| | [EWMA](learn:ewma-chart) | Exponentially weighted average | Small, sustained shifts |
| | [CUSUM](learn:cusum-chart) | Cumulative sums of deviations from target | Small shifts and the time they started |
| Multivariate | [T²](learn:t-squared-chart) | Distance of the mean vector from the center | Several correlated characteristics |
| | [Generalized variance](learn:generalized-variance-chart) | Determinant of the covariance matrix | Spread of several characteristics |
| | [MEWMA](learn:mewma-chart) | Multivariate EWMA | Small shifts in several characteristics |
| Rare events | [G](learn:g-chart) | Units or days between events | Infrequent events, such as injuries or rare defects |
| | [T](learn:t-chart-rare-events) | Time between events | Same, with a continuous time scale |
| Specification-based | [Acceptance control chart](learn:acceptance-control-chart) | Subgroup means with limits from the specification | Very capable processes where some drift is acceptable |

Two related tools are not control charts in the strict sense. A [run chart](learn:run-chart) plots data in time order around the median, without control limits; it is useful before you have enough data for limits. [Pre-Control](learn:pre-control) uses zones based on the specification rather than on process variation. The [decision guide](learn:choosing-a-control-chart) helps you pick among all of these.

## How to read a control chart

1. **Check the spread chart first.** If ranges, standard deviations or moving ranges are out of control, the limits on the location chart are not trustworthy.
2. **Look for points beyond the limits.** Each one is a signal. Find out what was different at that time.
3. **Look for patterns.** Runs on one side, trends, cycles and hugging of the center line also signal special causes; the eight standard [tests for special causes](learn:special-cause-tests) define them.
4. **Rule out the data and the gage.** A typing error, a mixed-up sample or a [measurement system](learn:measurement-system-analysis-explained) problem can look exactly like a process signal.
5. **Act on what you find,** record it next to the chart, and only then decide whether the limits need to be recalculated.

Try it: move the sliders to shift the process mean, widen its spread or add a slow drift, and watch which points the chart flags.

```demo
{"type": "control-shift", "title": "A 1.5σ shift on an individuals chart", "mean": 500, "sigma": 1.2, "shift": 1.5, "unit": "g", "xLabel": "Bottle", "yLabel": "Fill weight (g)"}
```

## Common mistakes

- **Using specification limits as control limits.** Specification limits come from the drawing, not from the process. A chart with spec limits cannot tell you whether the process changed.
- **Computing limits from the overall standard deviation.** It includes any drift and makes the limits too wide. Use ranges, standard deviations within subgroups or moving ranges, as each chart specifies.
- **Recomputing the limits after every new point.** Limits that move with the data absorb the very changes they should detect. Freeze them after Phase I and recompute only after a deliberate process change.
- **Mixing streams in one chart.** Parts from two cavities, spindles or suppliers in the same subgroup inflate the ranges and hide differences. Chart each stream or subgroup so that each subgroup comes from one stream.
- **Charting without a reaction plan.** A signal that nobody acts on is wasted. Write down who does what when the chart signals.

## Frequently asked questions

### What is the difference between a control chart and a run chart?

A run chart shows the data in time order around the median and uses simple rules about runs to spot nonrandom patterns. A control chart adds limits based on the process's own short-term variation, which lets a single point signal on its own and makes the chart more sensitive.

### How many subgroups do I need to set up a control chart?

Usually 20 to 25 subgroups, or 20 to 30 individual values, covering normal changes such as shifts and material lots. Fewer points give trial limits that should be updated once more data are available.

### Can a process be in control and still make bad parts?

Yes. A control chart compares the process with itself, not with the specification. A stable process whose spread is too wide for the tolerance makes a predictable fraction of bad parts. [Capability analysis](learn:process-capability-explained) measures that fraction.

### Why do control limits use three sigma?

Three-sigma limits give few false alarms (about 0.27% of points for a stable process with normal data) while still catching real changes. The run tests add sensitivity to smaller shifts at the cost of some extra false alarms.

### Which control chart should I use?

It depends on whether you measure or count, on the subgroup size, and on what you need to detect. The [decision guide](learn:choosing-a-control-chart) walks through the choice with a table.
