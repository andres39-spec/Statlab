---
title: A3 report: solving a problem on one sheet of paper
description: How to write an A3 report: background, current state, goal, causes, countermeasures and follow-up on one page, with a worked late-shipment example.
slug: a3-report
category: improvement
tools:
related: pdca-cycle, five-whys, cause-and-effect-diagram, action-plan, process-map, kaizen-event
updated: 2026-12-23
---

**An A3 report tells the whole story of solving one problem on a single sheet of A3 paper (about 30 × 42 cm): the background, the current state, the goal, the analysis of causes, the countermeasures, the plan and the follow-up.** It comes from lean practice, where the sheet is both a thinking tool and a way to get agreement: the author writes it with the people involved and shows it to the manager, who coaches by asking questions. It follows the logic of the [PDCA](learn:pdca-cycle) cycle, with the left half for Plan and the right half for Do, Check and Act.

## In plain words

An A3 report is a whole problem-solving story on one large sheet of paper. The left side says why the problem matters, what is happening today in numbers, what the goal is, and what is causing the gap. The right side says what will be done about each cause, who does it and when, and how the team will know it worked. Because it must fit on one page, the author has to keep only what matters, and anyone can read the story in five minutes. It is like a recipe card that also says why the dish failed last time and how this version fixes it.

## The parts of the sheet

| Part | What it holds |
| --- | --- |
| Title | The problem, in a few words |
| 1. Background | Why it matters to the business and the customer |
| 2. Current state | What happens now, drawn and measured: a simple map, a chart, the numbers |
| 3. Goal | The target, on the same measure, with a date |
| 4. Root cause analysis | The causes of the gap, checked against facts: a fishbone, 5 Whys, a Pareto chart |
| 5. Countermeasures | One or more for each cause |
| 6. Plan | Who does what by when |
| 7. Follow-up | How results will be checked, and what was learned |

## When to use it

- For problems that take days or weeks, not months: an A3 is lighter than a DMAIC project.
- To propose a change and get agreement across departments.
- As a coaching tool: the manager's questions on each part are how people learn problem solving.
- To report a completed improvement in a form anyone can read.

## Example: late shipments of spare parts

**Background.** A plant ships spare parts to distributors. Late shipments bring penalty fees and lost orders. **Current state.** In the last quarter, 11.5% of spare-part orders (138 of 1,200) shipped after the promised date. A [process map](learn:process-map) of order picking shows three handoffs and a daily batch release at 2 p.m. A Pareto chart of the 138 late orders by reason:

```chart
{"type": "pareto", "title": "Late spare-part orders by reason, last quarter", "categories": ["Part not on the shelf", "Released after the 2 p.m. batch", "Wrong part picked", "Carrier missed pickup", "Other"], "counts": [62, 41, 17, 11, 7], "yLabel": "Late orders"}
```

**Goal.** 3% or fewer orders late by the end of next quarter. **Root cause analysis.** "Part not on the shelf" (62 of 138, 45%) traces with [5 Whys](learn:five-whys) to reorder points last set three years ago, before demand doubled for two pump models. "Released after the batch" (41, 30%) traces to the single daily release. **Countermeasures.** Recalculate reorder points from last year's demand for the top 200 parts; release orders to picking every two hours. **Plan.** Owners and dates in an [action plan](learn:action-plan). **Follow-up.** Weekly late-order rate on a run chart; after eight weeks it is 2.6%, and the reorder points go into the yearly planning calendar.

## How to run it in StatLab

Start a workspace with **Project › New workspace…** and choose **A3 report**. Its four phases follow the sheet: background, current state and goal (with the charter and a process map); root cause analysis (fishbone and 5 Whys); countermeasures and plan (impact vs. effort and the action plan); and results and follow-up (standard work and lessons learned). The first phase suggests a Pareto chart and the last a time series plot; analyses you run can be attached to their phase. **Project › Tollgate review…** closes each part with its checklist, and **Project › Storyboard report…** prints the story in order, ready to share.

## Common mistakes

- **Starting at the countermeasures.** The left half must justify the right half.
- **A current state without numbers.** "Shipments are often late" is an opinion; 138 of 1,200 is a fact.
- **Causes nobody checked.** Each cause on the sheet should point to evidence.
- **Too much text.** If it does not fit, it is not clear yet. Use drawings and charts.
- **Writing it alone at a desk.** The A3 is written with the people who do the work, at the place where it happens.

## Quick check

1. *Which half of the sheet carries the Plan step of PDCA?* The left half: background, current state, goal and causes.
2. *In the example, what share of late orders was "part not on the shelf"?* 62 of 138, about 45%.
3. *Why must it fit on one page?* To force the author to keep only what matters, and so anyone can read it quickly.

## Frequently asked questions

### Does an A3 have to be on A3 paper?

No. The name comes from the paper size, but the discipline is what matters: the whole story, short enough to fit on one large page.

### What is the difference between an A3 and an 8D report?

Both tell a problem-solving story. An [8D](learn:8d-problem-solving) is built for customer complaints, with containment and team steps a customer expects. An A3 is a general-purpose format, often used inside the plant.

### Who should write the A3?

The person who owns the problem, with the team that works on it. A manager or coach reviews it and asks questions, rather than writing it for them.
