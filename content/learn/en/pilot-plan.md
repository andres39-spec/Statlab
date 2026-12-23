---
title: Pilot plan: test a solution on a small scale before rollout
description: How to plan a pilot of an improvement: scope, success criteria set in advance, data, risks and a go or no-go decision, with a worked example that compares defect rates before and during the pilot.
slug: pilot-plan
category: improvement
tools: project.improve.pilot-plan
related: two-proportions-test, pdca-cycle, dmaic-explained, solution-desirability-matrix, project-handoff, containment-actions
updated: 2026-12-23
---

**A pilot plan sets out how a chosen solution will be tried on a small scale before it is rolled out: where and for how long, what will be measured, what result counts as success, what could go wrong, and who decides.** A pilot tests the solution in real conditions with limited risk, confirms that it gives the predicted gain, and reveals the problems no meeting room finds. It is the Do and Check of a [PDCA cycle](learn:pdca-cycle) inside the Improve phase of a DMAIC project, and its result is the evidence the Improve tollgate asks for.

## In plain words

A new idea can look good on paper and still fail on the shop floor. A pilot tries it first in a small, safe way: one line, one shift, two weeks. Before it starts, the team writes down what success will look like, how it will be measured, and what will happen if things go wrong. At the end, the results are compared with the old way, and the team decides to roll it out, adjust it or drop it. It is like a restaurant trying a new dish as a special for a week before putting it on the menu.

## When to use it

- **Before rolling out any change** that is costly, hard to undo, or affects many people or customers.
- **When the gain must be proven** at a tollgate.
- **When the solution has unknowns**: how operators will use it, whether it holds up over shifts, side effects.
- **Not needed** for a trivial, easily reversed change; a quick PDCA is enough.

## How it works

1. **Scope**: where (one line, one cell, one customer), for how long, how many units, and what stays the same.
2. **Baseline**: the measure before the change, taken the same way it will be taken during the pilot.
3. **Success criteria, written in advance**: the measure, the target, and the size of sample needed to tell a real gain from chance. Decide now what result means go, adjust or stop.
4. **Data collection**: who measures what, how often, on which form.
5. **Risks and safeguards**: what could go wrong (quality, safety, delivery) and the extra checks during the pilot, such as containment of the pilot's output.
6. **Training and communication**: who needs to know, and who is trained before the start.
7. **Review and decision**: compare the pilot's results with the baseline and the criteria, with a suitable test, and record the decision and the lessons.

For a defect rate, a [2 proportions test](learn:two-proportions-test) compares the pilot with the baseline; for a measured value, a 2-sample t-test or a control chart with the change marked.

## How to do it in StatLab

Open the project workspace and choose **Project › Improve and Hand Off › Pilot plan**. The tool holds the pilot's scope, what changes and its dates (StatLab counts the days); the metric with its unit, the success criteria, the baseline, the goal and, once the pilot has run, its result; a table of risks with how each is limited and its owner; and the decision (go, adjust and pilot again, or stop), who took it, when and why. When the project has a [charter](learn:project-charter), a new pilot plan starts with its metric, unit, baseline and goal. From the result StatLab works out the **change** from the baseline, the change as a **percent of the baseline**, and the **way to the goal**, the share of the gap between baseline and goal the pilot closed (100% when it reached the goal). These are plain arithmetic, not a test: run the comparison itself in the Stat menu (for example **Stat › Basic Statistics › 2 proportions**) and attach the result to the same Improve phase, so the tollgate review shows the plan and its evidence together.

## Example: a new torque sequence

Leaks at a pump assembly line run at **2.4%**: 300 leaks in 12,500 pumps over the last month. The team has traced most leaks to uneven clamping of the cover and proposes a new bolt tightening sequence with a two-stage torque. The pilot plan:

| Item | Plan |
| --- | --- |
| Scope | Line 2 only, both shifts, two weeks, about 3,000 pumps |
| Baseline | 2.4% leaks (300 of 12,500), from the leak test records |
| Success criterion | Leak rate at most 1.0% over at least 3,000 pumps, and no rise in other defects |
| Data | Leak test result of every pump, by shift, from the test stand's log |
| Risks and safeguards | Cracked covers from over-torque: torque audit twice a shift. Slower cycle: time 20 cycles a shift. |
| Training | All line 2 operators trained on the new sequence before the first shift |
| Decision | Production manager and project lead, on the day after the pilot ends |

**Results.** Over the two weeks line 2 builds 3,200 pumps, of which **19 leak (0.59%)**. No cracked covers appear in the torque audits, and the cycle time rises by 2 seconds, within the line's takt.

```formula
baseline = 300 / 12,500 = 2.40%
pilot = 19 / 3,200 = 0.59%
difference = 1.81 percentage points, 95% CI 1.43 to 2.18
```

In the pilot plan, with a baseline of 2.4, a goal of 1.0 and a result of 0.59, StatLab shows a change of −1.81 points, −75.4% of the baseline, and 129% of the way to the goal: the pilot went past it. The interval comes from **Stat › Basic Statistics › 2 proportions**, attached to the phase.

```chart
{"type": "bar", "title": "Leak rate before and during the pilot", "categories": ["Baseline (12,500 pumps)", "Pilot (3,200 pumps)"], "values": [2.4, 0.59], "yLabel": "Leaks (%)"}
```

## How to read the results

### In plain words

Before the change, about 1 pump in 40 leaked; during the pilot, about 1 in 170. That is a drop of three quarters, better than the goal of 1 in 100, and with more than 3,000 pumps in the pilot the drop is far too large to be luck. Nothing else got worse: no cracked covers, and the extra 2 seconds per pump still fit the line's pace. The pilot passes, and the new sequence can go to the other lines, each with its own check for the first two weeks.

### The details

- **Test.** A 2 proportions test of 300 of 12,500 against 19 of 3,200 gives a difference of 1.81 percentage points, with a 95% confidence interval of 1.43 to 2.18 (normal approximation), and Fisher's exact test gives p < 0.001.
- **Criterion.** The rate of 0.59% is below the 1.0% target; whether the true rate is below 1.0% could also be checked with a one-sided 1 proportion test against 1%.
- **Comparison with history.** The baseline is the previous month on all lines; a fairer comparison is line 2's own baseline, or a parallel line without the change over the same weeks, which rules out a change in parts or season.
- **Next.** The rollout plan, the updated work instructions and the [control plan](learn:control-plan) go to the Control phase, with the [handoff](learn:project-handoff) to the process owner.

## Common mistakes

- **Success criteria written after the results.** Then any result can be called a success.
- **A pilot too small to tell.** 200 units cannot show a drop from 2.4% to 1%; count the units needed before starting.
- **Special care during the pilot.** If engineers watch every unit, the pilot shows what attention can do, not what the method does.
- **Changing several things at once.** Then no one knows which change helped.
- **No decision at the end.** Pilots that drift into permanent use without a review never get standardized properly.

## Check yourself

1. Why write the success criteria before the pilot starts? *So that the result cannot be reinterpreted to fit the hopes of the team.*
2. A pilot of 200 units has 2 defects (1%) against a baseline of 2.4%. Is that proof? *No: with 200 units, 2 defects is well within what chance could give even at the old rate.*
3. Which test compares two defect rates? *A 2 proportions test.*

## Frequently asked questions

### How long should a pilot run?

Long enough to include the normal sources of variation (shifts, operators, material lots) and to collect the sample the success criterion needs. One to four weeks is common on the shop floor.

### What if the pilot partly succeeds?

Adjust the solution and run another short pilot, as in a [PDCA cycle](learn:pdca-cycle). Record what was learned either way.

### Do I need a control group?

It helps: a similar line without the change, over the same period, protects against changes that would have happened anyway. When that is not possible, compare with a recent baseline measured the same way.

### What goes into the tollgate review?

The pilot plan, the results with the comparison against the baseline, the decision and the plan for the rollout.
