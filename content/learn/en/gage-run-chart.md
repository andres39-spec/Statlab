---
title: Gage run chart: see measurement error at a glance
description: How a gage run chart plots every reading by part and operator, so you can spot operator offsets, unstable repeats and outliers before running the numbers.
slug: gage-run-chart
category: msa
tools: stat.quality.gage.run-chart
related: gage-rr-crossed, gage-study-worksheet, run-chart, measurement-system-analysis-explained, gage-rr-nested
updated: 2026-12-02
---

A **gage run chart** plots every measurement from a gage study, grouped by part, with each operator's readings shown in the order they were taken. A horizontal line marks the overall mean. It has no test and no percentages. Its job is to let you see the measurement system before you summarize it: whether operators agree, whether repeat readings stay together, and whether one odd reading is about to distort the numbers of a [crossed gage R&R](learn:gage-rr-crossed).

## In plain words

Before boiling a gauge study down to percentages, look at the raw readings. A gage run chart plots every reading, grouped by part, with each operator's readings joined by a line, and a horizontal line at the overall average. At a glance you see whether operators agree, whether repeat readings stay together, and whether one odd reading is about to distort the numbers.

## When to use it

- As the first look at the data from any gage R&R study, before reading the ANOVA table.
- When the numerical results look surprising and you want to know why: a large reproducibility, a poor ndc, a significant interaction.
- To check the study itself: were the parts spread across the process, and did anything drift during the study?
- For a quick visual study when only a handful of readings exist, as a complement to, not a replacement for, the analysis.

## How it works

The chart arranges the data in three layers:

1. **Parts along the horizontal axis.** Each part gets its own block, so the spread between blocks shows part-to-part variation.
2. **Operators within each part.** Each operator's readings are marked with their own symbol or line, in trial order.
3. **A reference line at the overall mean** of all readings, to make high and low parts, and high and low operators, easy to see.

You then read four patterns:

- **Within one operator on one part:** how far apart the repeat readings are. That is repeatability.
- **Between operators on the same part:** whether one operator sits consistently above or below the others. That is reproducibility.
- **Between parts:** how far apart the blocks are. A good study has parts spread well beyond the measurement scatter.
- **Across trials:** whether second readings run higher or lower than first readings, a sign of drift, warm-up or a learning effect.

A useful numeric companion is the range chart from the Xbar-R method: the average range of repeat readings, R̄, gives an upper limit of D₄ × R̄ (3.267 × R̄ for two trials). A range above it is a repeat that disagrees more than the rest of the study explains.

## Example

A machine shop checks the depth gauge used on a 12 mm blind bore. Five parts spanning the process are each measured twice by three operators, in random order, following a [gage R&R study worksheet](learn:gage-study-worksheet).

| Part | A, trial 1 | A, trial 2 | B, trial 1 | B, trial 2 | C, trial 1 | C, trial 2 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 12.100 | 12.102 | 12.098 | 12.095 | 12.113 | 12.110 |
| 2 | 12.240 | 12.248 | 12.237 | 12.236 | 12.259 | 12.258 |
| 3 | 12.171 | 12.164 | 12.170 | 12.174 | 12.178 | 12.183 |
| 4 | 12.299 | 12.302 | 12.299 | 12.330 | 12.318 | 12.328 |
| 5 | 12.051 | 12.049 | 12.035 | 12.047 | 12.066 | 12.067 |

In the chart, each line joins one operator's readings, part by part and trial by trial (label "4-2" means part 4, trial 2). The fourth line is the overall mean, 12.178 mm.

```chart
{"type": "lines", "title": "Gage run chart of bore depth by part and operator", "x": ["1-1", "1-2", "2-1", "2-2", "3-1", "3-2", "4-1", "4-2", "5-1", "5-2"], "series": [{"name": "Operator A", "y": [12.100, 12.102, 12.240, 12.248, 12.171, 12.164, 12.299, 12.302, 12.051, 12.049]}, {"name": "Operator B", "y": [12.098, 12.095, 12.237, 12.236, 12.170, 12.174, 12.299, 12.330, 12.035, 12.047]}, {"name": "Operator C", "y": [12.113, 12.110, 12.259, 12.258, 12.178, 12.183, 12.318, 12.328, 12.066, 12.067]}, {"name": "Overall mean", "y": [12.178, 12.178, 12.178, 12.178, 12.178, 12.178, 12.178, 12.178, 12.178, 12.178]}], "xLabel": "Part-trial", "yLabel": "Bore depth (mm)"}
```

## How to read the results

### In plain words

The parts are clearly told apart: their averages spread over 0.26 mm while most repeat readings differ by less than 0.01 mm. Operator C reads high on every part, about 0.016 mm above A and B, which points to technique, such as how the gauge base is seated or how hard the probe is pressed. One pair of readings stands out: operator B read part 4 as 12.299 and then 12.330 mm, a difference three times wider than the others allow. Check that reading's record, a chip in the bore or a misread dial, before trusting the study's numbers, and coach C on the measuring method.

### The details

- **The parts are well separated.** Part averages run from 12.0525 mm (part 5) to 12.3127 mm (part 4), a spread of 0.26 mm. Most repeat readings differ by less than 0.01 mm. The gauge can clearly tell these parts apart.
- **Operator C reads high.** C's line sits above A and B on every one of the five parts. The operator averages are A 12.173, B 12.172 and C 12.188 mm, so C reads about 0.016 mm higher. A consistent offset like this usually comes from technique: how the gauge base is seated, or how hard the probe is pressed.
- **One repeat stands out.** Operator B read part 4 as 12.299 and then 12.330 mm, a range of 0.031 mm. The average range over all 15 operator-part pairs is R̄ = 0.0062 mm, so the range limit is 3.267 × 0.0062 = 0.020 mm, and this pair exceeds it. Without that pair, R̄ falls to 0.0044 mm. Check the record for that reading (a chip in the bore, a misread dial) before trusting the repeatability estimate.
- **No drift between trials.** Trial 1 averages 12.176 mm and trial 2 12.180 mm. Apart from B on part 4, second readings are not systematically higher or lower.

A crossed gage R&R on these data confirms the picture: the operator effect is significant (p = 0.002) and the part × operator interaction is not (p = 0.34). The run chart showed both before any calculation, and it also flagged the reading that inflates repeatability.

## Common mistakes

- **Skipping the chart and reading only percentages.** A single bad reading can push %Study Var past a guideline, and the table will not tell you which one.
- **Reading the trials as a time series of the process.** The horizontal axis is part and trial order within the study, not production time.
- **Studying parts that are too alike.** If the part blocks overlap, the measurement scatter dominates the picture and %Study Var will look poor even with a good gauge.
- **Deleting the odd reading without a reason.** Investigate it. If there is an assignable cause, such as a dirty part, remeasure; if not, it is part of how the gauge behaves.

## Frequently asked questions

### Is a gage run chart the same as a run chart?

No. A [run chart](learn:run-chart) plots one series in time order and tests for runs. A gage run chart groups readings by part and operator and has no run tests.

### What should a good gage run chart look like?

Tight clusters for each part, operators overlapping within each cluster, and clusters spread far apart compared with the scatter inside them.

### Can I use it with one operator?

Yes. It then shows repeatability and part spread only, which is what a single-operator study can estimate.

### Does it replace the gage R&R analysis?

No. It shows patterns; the analysis gives sizes and uncertainty. Use the chart first to find problems, then the [measurement system analysis](learn:measurement-system-analysis-explained) to quantify them.
