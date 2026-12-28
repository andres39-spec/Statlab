---
title: Root cause analysis tools for engineers: which to use and when
description: Root cause analysis tools explained: Pareto, fishbone, 5 Whys, is/is not, multi-vari, dominant-cause search and hypothesis tests, with a worked example.
slug: root-cause-analysis-tools
category: improvement
tools:
related: five-whys, cause-and-effect-diagram, pareto-chart, multi-vari-chart, dominant-cause-search-explained, hypothesis-testing-explained
updated: 2026-12-02
---

**Root cause analysis tools help you move from a problem to the cause that, if removed, makes the problem go away, and to prove it with data.** No single tool does the whole job. A [Pareto chart](learn:pareto-chart) picks the problem worth solving; a [cause-and-effect diagram](learn:cause-and-effect-diagram) and [5 Whys](learn:five-whys) generate possible causes; a [multi-vari chart](learn:multi-vari-chart) and the [dominant-cause search](learn:dominant-cause-search-explained) tools narrow the search with data; and [hypothesis tests](learn:hypothesis-testing-explained) and on-off trials confirm the cause. Used in that order, they form a funnel from many possibilities to one verified cause.

## In plain words

Fixing a symptom makes a problem come back; removing its root cause makes it go away. Finding that cause takes several tools used in turn, like a detective who first picks the case, then lists the suspects, then narrows them down and finally proves who did it. This article shows which tool does which of those jobs: sorting problems by size, listing possible causes, narrowing them with data and confirming the culprit by switching it on and off.

## What counts as a root cause

A root cause is a cause that you can act on and that, when removed, stops the problem from recurring. Two tests help:

- **Can you turn the problem on and off with it?** If restoring the cause brings the defect back and removing it makes the defect disappear, you have strong evidence.
- **Does it explain the whole pattern?** A good cause explains where and when the problem appears, and also where and when it does not.

Many problems have more than one contributing cause, and some are dominated by one. In variation problems, the largest single cause is called the dominant cause; finding it first gives the largest gain.

## The tools at a glance

| Tool | Question it answers | Data needed | Stage |
| --- | --- | --- | --- |
| [Pareto chart](learn:pareto-chart) | Which defect or location matters most? | Counts by category | Focus |
| Is/is not analysis | What is different between where it happens and where it does not? | Facts about what, where, when, how many | Focus |
| [Cause-and-effect diagram](learn:cause-and-effect-diagram) | What could cause it? | Team knowledge | Generate |
| [5 Whys](learn:five-whys) | What chain of causes led to this event? | Facts at each step | Generate |
| [Multi-vari chart](learn:multi-vari-chart) | Which family of variation is largest: within part, part to part, or over time? | Structured samples | Narrow |
| [Components search](learn:components-search) | Is the cause in a component or in the assembly? | A good and a bad unit that can be taken apart | Narrow |
| [Paired comparisons](learn:paired-comparisons) | Which feature differs between good and bad units? | Several matched good and bad units | Narrow |
| [Product/process search](learn:product-process-search) | Which process parameter differed when good and bad units were made? | Process records per unit | Narrow |
| [Variables search](learn:variables-search) | Which of 5 to 20 suspect variables is the dominant one? | Ability to set each variable high and low | Confirm |
| [Hypothesis tests](learn:hypothesis-testing-explained) | Is a difference real or chance? | Samples from each group | Confirm |
| [Scatterplot](learn:scatterplot) and [regression](learn:regression-analysis) | How does the output change with an input? | Paired measurements | Confirm |
| [Design of experiments](learn:doe-explained) | How do several inputs and their interactions drive the output? | Planned runs | Confirm |

## How the tools fit together

### 1. Focus: choose the problem

Most problems are a mix of several defect types. A **Pareto chart** of defects by type, location or product shows which few categories account for most of the count or cost. Then an **is/is not** table describes the chosen problem precisely: which part numbers, machines, shifts, positions and dates are affected, and which comparable ones are not. The "is not" column is what makes the search efficient, because a candidate cause must explain both columns.

### 2. Generate: list possible causes

A **cause-and-effect diagram** (fishbone) organizes ideas by category, such as people, machine, material, method, measurement and environment. It is a brainstorming tool: everything on it is a hypothesis. **5 Whys** follows one chain of cause and effect for a specific event, and works best when each answer is checked against facts before asking the next why.

### 3. Narrow: let the parts talk

Generating ideas is easy; deciding which one is real is the hard part. Instead of testing every idea on the fishbone, the dominant-cause tools compare good and bad output directly:

- A **multi-vari chart** splits the variation into families (within a part, between consecutive parts, over time) and shows which family holds most of it. Causes that do not act within the largest family can be set aside.
- **Paired comparisons** measure several matched pairs of good and bad units on many features and look for a feature that separates them consistently.
- **Components search** swaps parts between a good and a bad assembly until the problem follows one component.
- **Product/process search** compares the process records of good and bad units to find the parameter that differed.

### 4. Confirm: prove the cause

A suspected cause becomes a root cause when data confirm it. A [2-sample t-test](learn:two-sample-t-test) or a [Tukey end-count test](learn:tukey-end-count-test) checks whether a difference between groups is larger than chance; a [regression](learn:regression-analysis) quantifies a relationship; a [B vs C test](learn:b-vs-c-test) or a designed experiment confirms by changing the cause on purpose. The strongest proof is an on-off trial: turn the cause on, see the problem; turn it off, see it disappear.

## Example: leaking pump housings

A plant machines aluminum pump housings and tests every unit for leaks at the end of the line. Over one month, 124 housings fail. The team sorts the failures by leak location:

```chart
{"type": "pareto", "title": "Leak test failures by location, one month", "categories": ["Seal face", "Port threads", "Casting porosity", "Missing O-ring", "Other"], "counts": [58, 31, 19, 9, 7], "yLabel": "Failed housings"}
```

The seal face accounts for 58 of 124 failures (46.8%); with the port threads (25.0%) the two make 71.8%. The team chooses the seal face.

**Is/is not.** Seal face leaks occur on both machining centers and on all shifts, and appear at random positions around the face. They are not linked to one casting supplier lot. That points away from a single machine or lot and toward something in the facing operation common to both machines.

**Fishbone and 5 Whys.** The team's fishbone lists about 20 possible causes, including flatness, surface roughness, O-ring groove depth, clamping distortion, coolant residue and the leak tester itself. A check of the leak tester with master parts rules out the measurement.

**Paired comparisons.** Instead of testing all 20 ideas, the team takes 8 leaking and 8 good housings from the same days and measures each on flatness, face roughness (Ra), groove depth and groove width. Only roughness separates the groups:

```chart
{"type": "boxplot", "title": "Seal face roughness Ra, leaking and good housings", "groups": [{"name": "Leaking", "values": [0.77, 0.66, 0.49, 0.6, 0.58, 0.59, 0.69, 0.48]}, {"name": "Good", "values": [0.48, 0.33, 0.4, 0.47, 0.46, 0.36, 0.53, 0.44]}], "yLabel": "Ra (µm)"}
```

**Hypothesis test.** The leaking housings average Ra = 0.61 µm (standard deviation 0.098), the good ones 0.43 µm (standard deviation 0.066). A Welch [2-sample t-test](learn:two-sample-t-test) gives:

```formula
t = (0.6075 − 0.4338) / √(0.0979²/8 + 0.0663²/8) = 4.15, df = 12.3, p = 0.0013
```

The 95% confidence interval for the difference is **0.083 to 0.265 µm**. Roughness is real and large enough to matter.

**Why is the roughness high?** The [5 Whys](learn:five-whys), now with a confirmed starting point: the face is rough because the facing insert is worn; the insert is worn because it is changed every 8 hours; the 8-hour interval was set when output was lower, and since a cycle time reduction each insert cuts about 30% more faces per change. The insert life was never converted into a part count.

**On-off confirmation.** Faces cut with a new insert and with an insert at the end of its 8-hour run show the difference again, and the leaks follow the worn inserts. The team changes inserts by part count, adds a roughness check to the [control plan](learn:control-plan) and updates the [FMEA](learn:fmea-explained).

## Choosing the right tool

- **A single event with a clear chain of facts** (a machine crash, a mislabeled pallet): 5 Whys, backed by evidence at each step.
- **A recurring defect with several types**: start with a Pareto chart, then focus.
- **A variation problem with an unknown cause**: multi-vari and the dominant-cause search tools before brainstorming long lists.
- **A suspected cause to confirm**: a hypothesis test, an on-off trial or a designed experiment.
- **A customer complaint**: run the tools inside an [8D](learn:8d-problem-solving), which adds containment and escape analysis.
- **A chronic performance gap**: run them inside a [DMAIC](learn:dmaic-explained) project.

## Common mistakes

- **Voting on the cause.** A fishbone with the most popular cause circled is a list of opinions. Confirm with data.
- **Stopping at a symptom.** "The seal face leaks" is the problem, not the cause.
- **Blaming people.** "Operator error" usually means the process made the error easy. Keep asking why.
- **Skipping the measurement check.** A gage problem can create a defect that does not exist.
- **Testing ideas one at a time.** With 20 possible causes, comparing good and bad parts directly is faster than 20 separate trials.

## Frequently asked questions

### What is the best root cause analysis tool?

There is no single best tool; each answers a different question. A practical sequence is Pareto to focus, fishbone and 5 Whys to generate ideas, multi-vari and paired comparisons to narrow them down, and a hypothesis test or on-off trial to confirm.

### What is the difference between a fishbone and 5 Whys?

A fishbone spreads wide: it lists many possible causes across categories. 5 Whys goes deep: it follows one chain of causes for a specific event. Teams often use the fishbone to list candidates and 5 Whys to trace a confirmed one back to its system cause.

### Do I need statistics for root cause analysis?

For simple events, facts and logic are often enough. For variation and recurring defects, data are needed to tell real differences from chance, and a hypothesis test or a well-designed comparison is the fastest way to stop debating.

### How do I know I found the real root cause?

When you can turn the problem on and off by changing the cause, when the cause explains where the problem does and does not occur, and when the problem stays away after the fix.
