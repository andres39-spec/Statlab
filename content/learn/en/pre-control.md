---
title: Pre-Control: green, yellow and red zones and the rules
description: How Pre-Control splits the tolerance into green, yellow and red zones, the qualification and two-piece sampling rules, and when it beats a control chart.
slug: pre-control
category: dominant-cause
tools: stat.dominant-cause.pre-control
related: control-charts-explained, i-mr-chart, process-capability-explained, control-plan, realistic-tolerance-parallelogram, dominant-cause-search-explained
updated: 2026-12-02
---

**Pre-Control** is a simple way for an operator to run a process against its specification. The tolerance is split into zones: a **green** zone in the middle half, **yellow** zones in the outer quarters, and **red** outside the specification. The operator qualifies the process with five green pieces in a row, then checks two consecutive pieces at regular intervals and follows a short set of rules to continue, adjust or stop. It needs no calculations on the floor, which is its main appeal. Keki and Adi Bhote's *World Class Quality* (2nd ed., 2000) presents it as the control step after a dominant cause has been found and its tolerance set.

## In plain words

Pre-Control lets an operator run a process straight from its tolerance, with no math on the floor. The tolerance is painted like a traffic light: green in the middle half, yellow in the outer quarters, red outside. The operator starts once five pieces in a row are green, then checks two pieces at regular times and follows a few simple rules: keep going, adjust or stop.

## When to use it

- The process is already capable: its spread uses well under the tolerance (a Cp of about 1.33 or more).
- You want a control method an operator can apply with a gage and a colored card, without plotting.
- The dominant cause has a realistic tolerance, for example from a [realistic tolerance parallelogram](learn:realistic-tolerance-parallelogram), and you want to keep it there.
- Runs are short, so there is not enough data to compute control limits before the job ends.

## How it works

**Zones.** Take the specification limits, LSL and USL, and the tolerance T = USL − LSL.

```formula
Pre-Control lines: LSL + T/4 and USL − T/4
Green: between the two Pre-Control lines (the middle half of the tolerance)
Yellow: between a Pre-Control line and the nearest specification limit (the outer quarters)
Red: outside the specification limits
```

**Qualification**, at start-up, after an adjustment and after any stop:

- Measure consecutive pieces. Production may start after **5 greens in a row**.
- A yellow restarts the count. **Two yellows in a row**, or **one red**, mean the setup needs adjusting; adjust and start qualifying again.

**Running.** At each sampling time, measure **two consecutive pieces**, A and B:

| A and B | Action |
| --- | --- |
| Both green | Continue |
| One green, one yellow | Continue |
| Both yellow, same side | Adjust the process toward the center, then requalify |
| Both yellow, opposite sides | Stop: the variation has grown. Find and remove the cause, then requalify |
| Either one red | Stop. Correct the cause, then requalify |

Some plants measure B only when A is yellow; the decisions are the same.

**Frequency.** Aim for about **six pairs between adjustments**. If the process typically needs adjusting every 3 hours, check a pair every 30 minutes.

**Why it works.** For a centered normal process, the zones translate into probabilities. With T = 6σ × Cp, the green zone spans ±1.5σ × Cp:

| Cp | Green | Yellow | Chance a pair calls for a stop or adjustment | Chance the first 5 pieces are green |
| --- | --- | --- | --- | --- |
| 1.00 | 86.6% | 13.1% | 2.25% | 48.8% |
| 1.33 | 95.4% | 4.6% | 0.22% | 79.0% |
| 1.67 | 98.8% | 1.2% | 0.015% | 94.0% |
| 2.00 | 99.7% | 0.27% | 0.0007% | 98.7% |

A capable process rarely triggers a false stop. A process with Cp near 1 triggers one in about every 44 pairs and often fails to qualify, which is the method telling you the process is not capable enough for it.

## How to do it in StatLab

Type the readings into one column in the order the pieces were made: the single pieces of each qualification, then the two pieces of each sample, one after the other. Choose **Stat › Dominant-Cause Tools › Pre-Control**, pick the column and give the lower and upper specification limits. For a one-sided specification give one limit and the target: with an upper limit alone, the green zone runs from the target (0 if you leave it empty, as for flatness or runout) to halfway to the limit; with a lower limit alone, from halfway up to the target. StatLab walks the rules through the readings in order and shows each reading's zone and each step's decision (count, qualified, restart, adjust, continue, stop to reduce variation, stop), the counts, a chart of the readings over the green, yellow and red bands, and a table of chances for a centered normal process at Cpk 1.00, 1.33, 1.67 and 2.00 and at the readings' own mean and standard deviation. Once a signal has ended a run, it counts the pairs from qualifying to each signal and compares their average with six, to say whether to sample more or less often. On the log below it finds the article's decisions, 4 pairs between qualifying and adjusting, so it advises checking a pair a little more often, and puts the process at a Cpk of 0.99, where a pair calls for action 2.236% of the time.

## Example

A turning cell makes shafts with a diameter of 12.00 ± 0.06 mm. The tolerance is 0.12 mm, so the Pre-Control lines are at 11.97 and 12.03 mm. Green is 11.97 to 12.03 mm, yellow is 11.94 to 11.97 and 12.03 to 12.06 mm, and red is anything outside 11.94 to 12.06 mm. The operator's log for a morning:

| Step | Readings (mm) | Zones | Decision |
| --- | --- | --- | --- |
| Qualification | 12.036 | Yellow | Restart the count |
| | 12.021, 12.008, 11.992, 12.017, 12.004 | 5 greens | Qualified, start production |
| 8:00 pair | 12.011, 11.994 | Green, green | Continue |
| 8:30 pair | 12.019, 12.034 | Green, yellow | Continue |
| 9:00 pair | 12.025, 12.016 | Green, green | Continue |
| 9:30 pair | 12.038, 12.044 | Yellow, yellow (high side) | Adjust the tool offset, requalify |
| Requalification | 12.002, 11.996, 12.009, 11.989, 12.005 | 5 greens | Resume production |
| 10:00 pair | 11.998, 12.007 | Green, green | Continue |

```chart
{"type": "lines", "title": "Pre-Control log of shaft diameter", "x": ["Q1", "Q2", "Q3", "Q4", "Q5", "Q6", "8:00 A", "8:00 B", "8:30 A", "8:30 B", "9:00 A", "9:00 B", "9:30 A", "9:30 B", "R1", "R2", "R3", "R4", "R5", "10:00 A", "10:00 B"], "series": [{"name": "Diameter", "y": [12.036, 12.021, 12.008, 11.992, 12.017, 12.004, 12.011, 11.994, 12.019, 12.034, 12.025, 12.016, 12.038, 12.044, 12.002, 11.996, 12.009, 11.989, 12.005, 11.998, 12.007]}, {"name": "USL", "y": [12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06, 12.06]}, {"name": "Upper Pre-Control line", "y": [12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03, 12.03]}, {"name": "Lower Pre-Control line", "y": [11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97, 11.97]}, {"name": "LSL", "y": [11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94, 11.94]}], "xLabel": "Qualification (Q), pairs, requalification (R)", "yLabel": "Diameter (mm)"}
```

## How to read the results

### In plain words

The rules caught the tool wear before any bad shaft. The diameter crept upward all morning, and at 9:30 two pieces in a row were yellow on the high side, so the operator adjusted while every shaft was still within the tolerance. A single yellow, as at 8:30, is not an alarm: in a well-centered process whose spread fills three quarters of the tolerance, about one piece in 22 lands there. Two yellows on opposite sides would mean something else, the spread itself had grown, and no adjustment would fix it. After each adjustment, five greens in a row show that it worked.

### The details

- **The rules caught the drift before a bad part.** The diameter crept upward through the morning as the tool wore. Two yellows on the same side at 9:30 triggered an adjustment while every part was still within specification.
- **A single yellow is not an alarm.** At 8:30 one piece was yellow and its partner green. For a centered process with Cp = 1.33, about one piece in 22 is yellow, so a single yellow is expected now and then, and production continued.
- **Opposite yellows mean something different.** Had the 9:30 pair been 11.95 and 12.05 mm, no offset would fix it. The spread itself had grown, and the cause (a loose insert, a worn bearing) would need finding.
- **Requalification resets the clock.** After every adjustment, five greens in a row show that the adjustment worked.

## Common mistakes

- **Using Pre-Control on an incapable process.** With Cp below about 1.1, yellows are frequent, the process stops often for no real cause, and operators learn to ignore the rules. Improve capability first.
- **Skipping requalification.** Adjusting and carrying on without five greens means you do not know whether the adjustment was right.
- **Treating it as statistical control.** Pre-Control judges parts against the specification. It does not tell you whether the process is stable, and it can miss a shift that stays within the green zone. Where you need to understand process behavior, use a control chart such as an [I-MR chart](learn:i-mr-chart).
- **Sampling too rarely.** With fewer than about six pairs between adjustments, a drift can reach the red zone between checks.

## Frequently asked questions

### What is the difference between Pre-Control and a control chart?

A [control chart](learn:control-charts-explained) compares the process with its own past behavior, using limits calculated from data, and signals any change. Pre-Control compares individual pieces with zones set from the specification, and signals only when the process threatens to make out-of-spec parts. Pre-Control is simpler; a control chart tells you more about the process.

### Why are the zones a quarter of the tolerance?

The green zone covers the middle half of the tolerance. For a capable, centered process, nearly all pieces fall there, so a yellow is uncommon and two in a row are rare enough to act on.

### What if my specification is one-sided?

A common adaptation places one Pre-Control line halfway between the specification limit and the target (or the best achievable value), with green on the safe side, yellow between the line and the limit, and red beyond the limit. State the rule you use in the control plan.

### How often should I sample?

About six pairs between adjustments, on average. Start with a guess based on experience, then lengthen or shorten the interval as you learn how often the process needs adjusting.
