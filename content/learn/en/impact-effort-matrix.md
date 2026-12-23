---
title: Impact vs. effort matrix: sort ideas into quick wins and projects
description: How an impact vs. effort matrix sorts improvement ideas into quick wins, major projects, fill-ins and ideas to drop, with a worked example of eight ideas from a machining cell.
slug: impact-effort-matrix
category: improvement
tools: project.decisions.impact-effort
related: solution-desirability-matrix, pugh-matrix, pdca-cycle, five-whys, dmaic-explained
updated: 2026-12-23
---

**An impact vs. effort matrix places each improvement idea on a grid by how much it would help (impact) and how much work it would take (effort).** The grid has four quadrants: quick wins (high impact, low effort), major projects (high impact, high effort), fill-ins (low impact, low effort) and ideas to drop (low impact, high effort). It is a fast way to sort a long list of ideas from a brainstorm, a [5 Whys](learn:five-whys) session or a kaizen event, and to decide what to do this week and what needs a plan.

## In plain words

A brainstorm leaves a team with many ideas and little time. This chart asks two questions of each idea: how much would it help, and how much work would it be? Ideas that help a lot for little work are quick wins, to do now. Ideas that help a lot but take real work become planned projects. Ideas that help a little for little work can fill spare moments, and ideas that take a lot of work for little help are dropped. It is like clearing a messy garage: you carry out the big easy things first and leave the small fiddly ones for later.

## When to use it

- **After a brainstorm**, to sort fifteen or fifty ideas in half an hour.
- **In a kaizen event or a PDCA cycle**, to choose what to try during the event.
- **To build a project backlog**: quick wins now, major projects into the project plan.
- **Not for the final choice among a few strong options**: use a [solution desirability matrix](learn:solution-desirability-matrix) or a [Pugh matrix](learn:pugh-matrix) for that.

## How it works

1. **Agree what impact means** for this project: fewer defects, less downtime, money saved. One measure keeps the ratings comparable.
2. **Agree what effort means**: time, money, people and approvals together.
3. **Rate each idea** from 1 to 10 on each, quickly and as a group. Relative ratings are enough; ideas are compared with each other, not with a standard.
4. **Place each idea** on the grid. The dividing lines are usually at the middle of the scale (5.5 on a 1 to 10 scale), or at the median of the ratings so that the ideas split evenly.
5. **Act by quadrant**: do the quick wins, plan the major projects, keep the fill-ins for slack time, drop the rest.

| | Low effort | High effort |
| --- | --- | --- |
| **High impact** | Quick wins: do now | Major projects: plan them |
| **Low impact** | Fill-ins: do when convenient | Drop: not worth the work |

## How to do it in StatLab

Open the project workspace and choose **Project › Decisions › Impact vs. effort**. Enter one row per idea with its impact and effort, each from 1 (little) to 10 (a lot), and, if you like, an owner. StatLab puts each idea in its quadrant, with a score above 5.5 counting as high: quick win, major project, fill-in, or thankless task (the "drop" corner above). It draws the grid with every idea labelled, so the picture goes straight into the storyboard report. Write the quick wins into the project's [action plan](learn:action-plan), each with its owner and date.

## Example: downtime in a machining cell

A team in a machining cell held a brainstorm on unplanned stops and rated eight ideas on a 1 to 10 scale, with the dividing lines at 5.5:

| Idea | Impact | Effort | Quadrant |
| --- | --- | --- | --- |
| 1. Shadow board for the setup tools | 7 | 2 | Quick win |
| 2. Spare inserts kept at the machine | 8 | 1 | Quick win |
| 3. Daily coolant check on the start-up sheet | 6 | 2 | Quick win |
| 4. Automatic chip conveyor | 9 | 8 | Major project |
| 5. Tool-life counters on both lathes | 8 | 6 | Major project |
| 6. Relabel the drawers | 3 | 2 | Fill-in |
| 7. Repaint the floor markings | 2 | 4 | Fill-in |
| 8. Move the cell next to the warehouse | 4 | 10 | Drop |

```chart
{"type": "scatter", "title": "Eight ideas for fewer unplanned stops", "x": [2, 1, 2, 8, 6, 2, 4, 10], "y": [7, 8, 6, 9, 8, 3, 2, 4], "xLabel": "Effort (1 to 10)", "yLabel": "Impact (1 to 10)"}
```

## How to read the results

### In plain words

Three ideas are quick wins: a board for the setup tools, spare inserts at the machine and a daily coolant check. They should be done this week. The chip conveyor and the tool-life counters would help a lot but need money and time, so they go into the project plan with an owner and a date. Relabelling the drawers and repainting the floor can wait for a quiet day. Moving the whole cell would cost far more than it would save, so it is dropped.

### The details

- **Ratings are relative.** The ratings came from the team's judgment, not from data. Check the impact of the two major projects with downtime records before committing money: the counters are worth it only if insert failures cause a real share of the stops.
- **Ideas near the lines.** Idea 3 (impact 6) sits close to the line; a different team could call it a fill-in. Ideas near a line deserve a second look rather than an automatic decision.
- **From grid to plan.** Quick wins still need an owner and a date. Major projects need a scope and a measure, often as their own PDCA cycle or a [solution desirability matrix](learn:solution-desirability-matrix) against other options.

## Common mistakes

- **Rating effort by money only.** Approvals, downtime for installation and training are effort too.
- **Everything is high impact.** If most ideas land at the top, the scale was not used; rate the ideas against each other.
- **Doing only the quick wins.** They are easy, but the major projects often hold most of the gain.
- **Never measuring the impact afterwards.** Check that the quick wins actually reduced the problem.

## Check yourself

1. An idea scores impact 8 and effort 9. What should the team do? *Plan it as a major project, with a scope, an owner and a check of its impact first.*
2. Why rate ideas against each other rather than on an absolute scale? *Because the aim is to sort this list; relative ratings are quicker and more consistent.*
3. Where do quick wins go next? *Into the action plan, each with an owner and a due date.*

## Frequently asked questions

### Is this the same as a PICK chart?

Very close. A PICK chart names the quadrants Possible, Implement, Challenge and Kill, but the idea is the same: impact against effort.

### Where should the dividing lines go?

At the middle of the scale is simplest. If nearly all ideas fall on one side, use the median of the ratings so that the ideas split.

### Can the ratings come from data?

Yes, and that is better when the data exist: impact from downtime logs or a Pareto chart, effort from cost estimates. The grid works the same way.

### How is this different from a solution desirability matrix?

This grid sorts many ideas quickly on two questions. A [solution desirability matrix](learn:solution-desirability-matrix) scores a few solutions on several weighted criteria for a final choice.
