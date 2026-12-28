---
title: Variables search: isolate the dominant cause among many
description: How variables search narrows 5 to 20 suspect variables to the few that matter by swapping best and worst levels in halves, with decision limits and capping.
slug: variables-search
category: dominant-cause
tools: stat.dominant-cause.variables-search
related: components-search, b-vs-c-test, factorial-design, screening-design, dominant-cause-search-explained, realistic-tolerance-parallelogram
updated: 2026-12-24
---

**Variables search** is a compact experiment that finds which of a list of suspect variables (typically 5 to 20) cause most of the variation in an output. Each suspect gets a "best" and a "worst" level. You first show that running everything at best and everything at worst gives clearly different results, then swap groups of suspects between the two settings, splitting the list in halves, until the few variables that move the output are isolated. A final capping run confirms that they explain the whole difference. The method is described in Keki and Adi Bhote's *World Class Quality* (2nd ed., 2000).

## In plain words

When a list of 5 to 20 suspects might be causing a problem, testing them one at a time is slow. Variables search gives each suspect a best and a worst setting, first shows that all-best and all-worst give clearly different results, then swaps the suspects in groups, halving the list each time, like finding a blown bulb in a string of lights by testing half the string, then half of that half. A final check confirms that the few found explain the whole difference.

## When to use it

- Earlier clue-finding tools, such as a [multi-vari chart](learn:multi-vari-chart) or [paired comparisons](learn:paired-comparisons), have left a list of suspects that are too many to test one by one.
- Each suspect can be set at two levels on purpose, and you can say which level is likely better.
- The output can be measured on a continuous scale.
- You expect one or two variables to dominate. If many variables each contribute a little, a [screening design](learn:screening-design) or a [factorial design](learn:factorial-design) is a better fit.

## How it works

**Stage 1: all best against all worst.** Run the process three times with every suspect at its best level and three times with every suspect at its worst level, in random order. Two conditions must hold: all three all-best results are better than all three all-worst results, and the gap D between the two medians is large compared with d, the average of the two ranges. Bhote asks for D/d of at least 1.25. If stage 1 fails, the list is missing the cause or the levels are wrong; revise them before going on.

**Decision limits.** As in [components search](learn:components-search), estimate the run-to-run noise as d / 1.81 (the d₂* constant for the average of two ranges of three) and set a 95% band around each median, with t = 2.776 on 2(3 − 1) = 4 degrees of freedom:

```formula
Decision limits = median ± 2.776 × d / 1.81
```

**Stage 2: swap in halves.** Split the suspects into two groups. For one group, make two runs: that group at worst with all others at best, and that group at best with all others at worst. Read the pair against the decision limits:

- **Both runs stay inside the limits** of their starting medians: nothing in the group matters. Clear the whole group at once.
- **Both runs move outside the limits, partly toward each other:** the group holds something important. Split it again.
- **The two runs trade places completely:** the group holds the whole cause. Split it to find which member.

Keep splitting until each important variable stands alone.

**Stage 3: capping run.** Set the important variables at best and all the others at worst, then the reverse. The results should match the all-best and all-worst medians, which confirms that nothing else matters.

**Stage 4: factorial analysis.** The runs already made contain every combination of the important variables' levels, so you can estimate their main effects and interaction as in a 2² [factorial design](learn:factorial-design).

## How to do it in StatLab

1. Put the runs in four columns, one row each: the **stage** (1 for all best and all marginal, 2 for a swap, 3 for the capping run), the **settings swapped** (blank in stage 1; a group's names separated by commas or +), and the two results: the **best settings'** (in a swap, the swapped settings at their marginal level and the rest at best) and the **marginal settings'** (the swapped settings at their best level and the rest marginal). StatLab calls the worst level *marginal*.
2. Choose **Stat › Dominant-Cause Tools › Variables search…** and pick the four columns.
3. Press **OK**. StatLab checks stage 1, sets the decision limits, gives each swap its verdict and each setting its own (important, dominant cause, cleared with a group that stayed inside, or unresolved when it was only swapped in groups that moved), and charts every result against both bands. With two to four important settings it reads every run as a factorial of them, with each one's effect, their interactions and their tests; with more than four, or a combination no run covers, it says which runs are missing.

## Example

A medical device plant seals sterile pouches. Seal strength (N per 15 mm, higher is better) varies, and some lots fail the minimum. The team lists eight suspects, each with a best and a worst level: A jaw temperature, B dwell time, C seal pressure, D film lot, E jaw parallelism (shimmed or as found), F cooling bar (on or off), G line speed, H seal-bar rubber (new or worn).

**Stage 1.** All best: 18.2, 17.8, 18.4 (median 18.2, range 0.6). All worst: 9.6, 10.3, 10.0 (median 10.0, range 0.7). D = 8.2, d = 0.65, D/d = 12.6. The decision limits are ± 2.776 × 0.65 / 1.81 = ± 1.0: 17.2 to 19.2 around the all-best median and 9.0 to 11.0 around the all-worst median.

**Stages 2 and 3.**

| Group swapped | Group at worst, others at best | Group at best, others at worst | Verdict |
| --- | --- | --- | --- |
| A B C D | 15.6 | 12.0 | Something important |
| E F G H | 12.1 | 15.5 | Something important |
| A B | 18.0 | 10.2 | Not important |
| C D | 15.5 | 12.1 | Something important |
| C | 15.7 | 11.9 | Important; D cleared |
| E F | 12.0 | 15.4 | Something important |
| E | 11.9 | 15.7 | Important; F cleared |
| Capping: all but C and E | 18.0 | 10.1 | C and E explain everything |

```chart
{"type": "lines", "title": "Variables search on pouch seal strength", "x": ["None (stage 1)", "A B C D", "E F G H", "A B", "C D", "C", "E F", "E", "All but C, E"], "series": [{"name": "Group at worst, others at best", "y": [18.2, 15.6, 12.1, 18.0, 15.5, 15.7, 12.0, 11.9, 18.0]}, {"name": "Group at best, others at worst", "y": [10.0, 12.0, 15.5, 10.2, 12.1, 11.9, 15.4, 15.7, 10.1]}], "xLabel": "Group swapped", "yLabel": "Seal strength (N/15 mm)"}
```

The whole search took 20 runs. A full factorial in eight variables at two levels would take 256. In StatLab the capping run is one row of stage 3 naming the settings it swaps, `C + E`, with 10.1 on the best side (C and E marginal, the rest best) and 18.0 on the marginal side.

**Stage 4.** The runs give four combinations of C and E: both best 18.08 (five runs: stage 1 and the swaps of the cleared groups), both worst 10.04 (five runs), C worst with E best 15.57 (six runs) and C best with E worst 12.0 (six runs). Jaw parallelism (E) has an effect of 5.80 N/15 mm, seal pressure (C) 2.24, and their interaction 0.28 (p = 0.147), which is within the noise.

## How to read the results

### In plain words

All-best gave strong seals around 18.2 and all-worst weak ones around 10.0, far more apart than the scatter between repeats, so the search could start. Swapping groups cleared six suspects and left two: jaw parallelism, which alone accounts for about 70% of the gap, and seal pressure, a smaller second cause; they do not depend on each other. The final check confirmed that these two explain everything. It took 20 runs where a full experiment in eight suspects would take 256. Shim and check the jaws as routine maintenance, set a working tolerance for the jaw gap, and confirm on production lots.

### The details

- **Jaw parallelism is the dominant cause.** Its effect (5.80) is about 70% of the gap between all best and all worst. Uneven jaws leave a weak zone across the seal.
- **Seal pressure is a second, smaller cause.** Its effect (2.24) is real but secondary: more pressure partly makes up for uneven jaws.
- **Six suspects are cleared.** Temperature, dwell time, film lot, cooling bar, line speed and rubber condition can be left at their most convenient levels, within reason.
- **Next steps.** Shim and check the jaws as a maintenance task, then set a working tolerance for jaw gap with a [realistic tolerance parallelogram](learn:realistic-tolerance-parallelogram). Confirm the improvement on production lots with a [B vs C test](learn:b-vs-c-test).

## Common mistakes

- **Guessing the best and worst levels wrongly.** If a suspect's "best" level is actually worse, its swap moves the output the wrong way. That is still informative, but check the levels with process experts first.
- **Levels too close together.** If the two levels barely differ, an important variable can look unimportant. Use the extremes of the normal operating range, or a bit beyond.
- **Skipping the capping run.** Halving clears groups by inference. The capping run is what proves the remaining variables carry the whole effect.
- **Not randomizing stage 1.** Running three all-best results first and three all-worst results later lets a time trend fake the difference.

## Frequently asked questions

### How is variables search different from a fractional factorial design?

Both test many variables in few runs. A fractional factorial runs a fixed plan and estimates all main effects, with some confounding of interactions. Variables search is sequential: each result decides the next run, so it spends runs only where the effect is. It works best when one or two variables dominate.

### How many suspects can variables search handle?

Typically 5 to 20. With halving, each doubling of the list adds only about one more pair of runs per important variable, so long lists are practical.

### What if stage 1 fails?

Either the real cause is not on the list, or the best and worst levels are not far enough apart. Go back to the clue-generating tools, add suspects, or widen the levels.
