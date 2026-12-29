---
title: The 8 tests for special causes on a control chart
description: The eight standard tests for special causes on a control chart, each with a small example chart, what it usually means, and the false-alarm cost of using more tests.
slug: special-cause-tests
category: spc
tools:
related: control-charts-explained, common-vs-special-cause-variation, xbar-r-chart, i-mr-chart, choosing-a-control-chart
updated: 2026-12-02
---

**The tests for special causes are eight patterns that signal a change in a process even when no point has crossed a control limit.** Test 1 is the familiar point beyond three sigma. The other seven look for runs, trends, alternation and clustering that are very unlikely in a stable process: nine points in a row on one side of the center line, six rises or six falls in a row, and so on. Each extra test makes the chart more sensitive to real changes, and each one also adds false alarms, so you choose them on purpose.

## In plain words

A chart of a process draws lines that mark how far it ordinarily wanders. A point outside them is the obvious alarm, but a change can also show up as a pattern inside them: nine points in a row on one side of the center, seven points in a row each higher than the last, points that zigzag up and down. Each pattern is very unlikely in a steady process, like a coin landing heads nine times running. These eight tests catch such patterns; each one adds sensitivity to real changes, and also a few more false alarms.

## Zones on a control chart

Most tests refer to bands measured in standard deviations (σ) from the center line. The σ here is the one behind the limits, so the control limits are at ±3σ:

- within ±1σ of the center line (often called zone C),
- between 1σ and 2σ (zone B),
- between 2σ and 3σ (zone A),
- beyond 3σ, outside the control limits.

All the examples below use the same process: a filler that puts 250 mL into bottles. From earlier production, the center line is 250.0 mL and σ̂ = 0.5 mL, so the bands are at 249.5 and 250.5 mL (±1σ), 249.0 and 251.0 mL (±2σ), and the control limits are 248.5 and 251.5 mL. Each chart shows one test triggering and none of the others. The point where the test fires is the last point of the pattern.

## Test 1: one point more than 3σ from the center line

The basic Shewhart rule. A point beyond a control limit happens by chance only about 0.27% of the time in a stable process with normal data.

```chart
{"type": "control", "title": "Test 1: one point beyond the upper limit", "y": [250.2, 249.7, 250.4, 249.9, 250.1, 249.4, 250.3, 250.0, 249.8, 251.8, 250.2, 249.6, 250.1, 250.4, 249.9], "flags": [null, null, null, null, null, null, null, null, null, "1", null, null, null, null, null], "center": 250.0, "ucl": 251.5, "lcl": 248.5, "xLabel": "Sample", "yLabel": "Fill volume (mL)"}
```

Bottle 10, at 251.8 mL, is above the upper limit of 251.5 mL. Typical causes: a sudden, large event such as a nozzle that stuck, a wrong setting after a changeover, a different material, or a measurement or recording error.

## Test 2: nine points in a row on one side of the center line

```chart
{"type": "control", "title": "Test 2: nine points in a row above the center line", "y": [249.6, 250.3, 249.8, 249.4, 250.2, 249.7, 250.3, 250.1, 250.4, 250.2, 250.4, 250.6, 250.3, 250.2, 250.4], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, "2"], "center": 250.0, "ucl": 251.5, "lcl": 248.5, "xLabel": "Sample", "yLabel": "Fill volume (mL)"}
```

Points 7 to 15 are all above 250.0 mL, and the test fires at point 15. None is far from the center, but in a stable process each point has a 50% chance of falling on either side, so nine in a row on a given side has a probability of 0.5⁹ ≈ 0.2%, or about 0.4% counting both sides. Typical causes: a sustained shift in the mean from a new material lot, a changed setting, a different operator or a new gage.

## Test 3: six points in a row, each increasing or each decreasing

```chart
{"type": "control", "title": "Test 3: six rises in a row", "y": [250.3, 249.7, 250.1, 249.8, 250.4, 249.9, 249.4, 249.6, 249.9, 250.2, 250.6, 250.9, 251.1, 250.4, 250.1], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, "3", null, null], "center": 250.0, "ucl": 251.5, "lcl": 248.5, "xLabel": "Sample", "yLabel": "Fill volume (mL)"}
```

Points 7 to 13 rise steadily from 249.4 to 251.1 mL. Each of points 8 to 13 is higher than the one before, six rises in a row, so the test fires at point 13: the run spans seven points. Typical causes: a trend from tool wear, warming up, a filter clogging or a bath losing concentration. The pattern is about direction, not position, so it can fire while every point is near the center.

## Test 4: fourteen points in a row alternating up and down

```chart
{"type": "control", "title": "Test 4: fourteen points in a row alternating", "y": [250.2, 249.6, 250.3, 249.8, 250.4, 249.4, 250.1, 249.7, 250.6, 249.9, 250.3, 249.4, 250.2, 249.8, 250.4, 250.1, 249.7], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, "4", "4", null], "center": 250.0, "ucl": 251.5, "lcl": 248.5, "xLabel": "Sample", "yLabel": "Fill volume (mL)"}
```

From point 1 to point 16, every point goes the opposite way from the one before: down, up, down, up. The test fires at point 15, whose step is the fourteenth alternating one in a row, and stays on through point 16; point 17 breaks the alternation. Typical causes: two alternating sources, such as two filling heads or two operators sampled in turn, or an operator who adjusts after every sample (over-adjustment).

## Test 5: two out of three points more than 2σ from the center line, same side

```chart
{"type": "control", "title": "Test 5: two of three points beyond 2 sigma", "y": [250.1, 249.7, 250.3, 249.9, 249.6, 250.2, 250.0, 251.1, 250.4, 251.2, 250.3, 249.8, 250.1, 249.9, 250.2], "flags": [null, null, null, null, null, null, null, null, null, "5", null, null, null, null, null], "center": 250.0, "ucl": 251.5, "lcl": 248.5, "xLabel": "Sample", "yLabel": "Fill volume (mL)"}
```

Points 8 (251.1 mL) and 10 (251.2 mL) are both above 251.0 mL, the 2σ line, within a window of three points. The test fires at point 10. Neither point is outside the control limits. Typical causes: a moderate shift in the mean, caught before it produces a point beyond 3σ.

## Test 6: four out of five points more than 1σ from the center line, same side

```chart
{"type": "control", "title": "Test 6: four of five points beyond 1 sigma", "y": [249.8, 250.2, 249.6, 250.1, 249.9, 250.3, 250.6, 250.8, 250.3, 250.7, 250.9, 250.2, 249.9, 250.1, 249.7], "flags": [null, null, null, null, null, null, null, null, null, null, "6", null, null, null, null], "center": 250.0, "ucl": 251.5, "lcl": 248.5, "xLabel": "Sample", "yLabel": "Fill volume (mL)"}
```

Points 7, 8, 10 and 11 are above 250.5 mL, the 1σ line, within the five points 7 to 11. The test fires at point 11. Typical causes: a small shift in the mean, of about one standard deviation, that Test 1 would need many more points to catch.

## Test 7: fifteen points in a row within 1σ of the center line

```chart
{"type": "control", "title": "Test 7: fifteen points in a row within 1 sigma", "y": [250.6, 249.3, 250.8, 249.4, 250.3, 249.9, 250.1, 250.2, 249.8, 250.0, 250.3, 249.7, 250.1, 249.9, 250.2, 250.0, 249.8, 250.3, 250.1, 249.9], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, "7", "7"], "center": 250.0, "ucl": 251.5, "lcl": 248.5, "xLabel": "Sample", "yLabel": "Fill volume (mL)"}
```

From point 5 to point 19, every value stays between 249.5 and 250.5 mL, and the test fires at point 19. Variation this small looks like good news, but in a stable process about one point in three falls outside ±1σ, so fifteen in a row inside is unusual. Typical causes: **stratification**, where each subgroup mixes several streams (heads, cavities, spindles), which inflates the ranges and makes the limits too wide; limits computed from old data before an improvement; or data that were rounded, edited or not actually measured. If the process really did improve, recompute the limits.

## Test 8: eight points in a row more than 1σ from the center line, either side

```chart
{"type": "control", "title": "Test 8: eight points in a row beyond 1 sigma", "y": [250.1, 249.8, 250.7, 250.8, 249.2, 249.3, 250.6, 250.9, 249.4, 249.1, 250.2, 249.9, 250.3, 249.7], "flags": [null, null, null, null, null, null, null, null, null, "8", null, null, null, null], "center": 250.0, "ucl": 251.5, "lcl": 248.5, "xLabel": "Sample", "yLabel": "Fill volume (mL)"}
```

Points 3 to 10 avoid the middle band completely: each is either above 250.5 mL or below 249.5 mL. The test fires at point 10. Typical causes: a **mixture** of two distributions, such as two filling heads with different means sampled in turns, two gages, or a process that is pushed back and forth by over-adjustment.

## The cost of more tests: false alarms

Every test is a chance for a false alarm, so using all eight makes a stable process signal more often. The table shows the **average run length (ARL)**: the average number of points until the first signal. It comes from a simulation of 20,000 sequences of normal data with the limits known exactly. With no shift, every signal is a false alarm, and you want the number high. With a shift of one standard deviation in the mean, you want it low.

| Tests used | ARL, stable process | ARL, mean shifted by 1σ |
| --- | --- | --- |
| Test 1 only | about 370 | about 44 |
| Tests 1 and 2 | about 220 | about 17 |
| Tests 1, 2, 5 and 6 | about 110 | about 10 |
| All eight tests | about 75 | about 10 |

The first row matches the theory: the chance of a point beyond ±3σ is 0.0027, and 1 / 0.0027 ≈ 370. Adding Tests 2, 5 and 6 cuts the time to detect a one-sigma shift from about 44 points to about 10, at the cost of roughly three times as many false alarms. Adding Tests 3, 4, 7 and 8 brings no further gain for a shift in the mean, and false alarms rise again; those tests are there to catch specific patterns (trends, alternation, stratification, mixtures) when you have reason to expect them.

Real charts with estimated limits give somewhat more false alarms than the table, because the limits themselves carry some error.

## Which tests should you use?

- **Always use Test 1.**
- **Add Tests 2, 5 and 6** when you want earlier warning of shifts in the mean and can afford to investigate a false alarm every hundred points or so. This is a common choice for [Xbar](learn:xbar-r-chart) and [individuals](learn:i-mr-chart) charts.
- **Add Test 3** when drift from wear or heating is a known risk.
- **Use Tests 4, 7 and 8** as diagnostics, especially when you set up a chart, since they reveal problems with how subgroups were formed.
- **Charts of spread and attribute charts.** The zone tests (5 to 8) assume a roughly symmetric distribution around the center line, which ranges, standard deviations and counts do not have. On R, S, MR, [P](learn:p-chart) and [C](learn:c-chart) charts, people usually apply Test 1, sometimes with Tests 2 to 4.

Decide the set of tests before you look at the data, write it in the [control plan](learn:control-plan), and keep it. Changing tests until something signals, or until nothing does, defeats the purpose.

## Frequently asked questions

### Why is Test 2 nine points in a row and not seven or eight?

Different rule sets use different run lengths. Some older rules use 7 or 8 points in a row; the set used here uses 9, which gives fewer false alarms (0.5⁹ ≈ 0.2% per side for any given run of nine, against 0.8% for a run of seven). Whatever you choose, use it consistently.

### Do these tests require normally distributed data?

The false-alarm rates in the table assume normal data. Charts of subgroup averages are close to normal for most processes. For skewed individual values, the zone tests can fire more often on one side; consider a transformation or a different chart.

### A test fired but I cannot find a cause. What now?

Record the signal and what you checked. A false alarm is possible, especially with many tests turned on. If the same test keeps firing with no cause found, look at how the data are collected and how the subgroups are formed, and check the [measurement system](learn:measurement-system-analysis-explained).

### Are these tests the same as the Western Electric rules?

They come from the same tradition. The Western Electric handbook of the 1950s introduced zone-based rules for detecting nonrandom patterns, and later authors extended them. Rule sets differ in details such as the run length for Test 2, so check which set a report used before comparing results.
