---
title: Project plan and Gantt chart for an improvement project
description: How to plan an improvement project as tasks with owners, dates and progress, read it as a Gantt chart and keep it honest, with a worked DMAIC plan.
slug: project-plan-gantt
category: improvement
tools: project.define.plan
related: project-charter, action-plan, raci-chart, dmaic-explained, kaizen-event
updated: 2026-12-23
---

**A project plan lists the tasks needed to deliver a project, each with its phase, owner, start and end dates and how much of it is done; drawn as a Gantt chart, each task is a bar along a calendar, so overlaps, gaps and late tasks are visible at once.** In an improvement project the plan follows the roadmap's phases, and its last date matches the target finish in the [charter](learn:project-charter). It is built in Define and updated every week or two.

## In plain words

A project plan answers "who does what, and when?". Each task gets an owner, a start date, an end date and how far along it is. Drawn as a Gantt chart, every task is a bar on a calendar, and a quick look shows which tasks run at the same time, which wait for others and which are behind. It is like a wall calendar for a house renovation: you can see that the painter cannot start before the plasterer finishes, and that the kitchen is running a week late.

## When to use it

- In Define, to show the sponsor that the target finish date is realistic.
- During the project, to track progress and spot slipping tasks early.
- At each tollgate, to show what the next phase will take.
- In a kaizen event, to plan the preparation weeks and the event days.

## How it works

1. **List the deliverables of each phase,** from the roadmap's tollgates: an approved charter, an accepted gage study, a baseline, a confirmed cause, a proven pilot, a control plan.
2. **Break each into tasks** small enough to have one owner and to take one to three weeks.
3. **Give each task its dates.** Put tasks that depend on others after them; let independent tasks overlap.
4. **Name one owner per task.** The [RACI chart](learn:raci-chart) helps decide who.
5. **Update the percent done** at each review, and move dates when reality moves them, rather than letting the chart go stale.

## How to fill it in StatLab

Choose **Project › Define and Plan › Project plan (Gantt)…**. Add one row per task with the **task**, its **phase**, its **owner**, its **start** and **end** dates and the **percent done**; a blank percent counts as 0% done. StatLab counts each task's days and gives the **done overall**, each task weighed by its days, and the calendar days from the first start to the last end. It draws the Gantt chart from the rows: one bar per task along a calendar, under its phase's name, with the part done shaded. The plan belongs to Define; update it before each tollgate review, and the storyboard report shows it as it stands.

## Example: the crimping project's plan

| Task | Phase | Owner | Start | End | Done |
| --- | --- | --- | --- | --- | --- |
| Approve the charter | Define | Leader | 11 Jan 2027 | 15 Jan 2027 | 100% |
| Gage study of the leak tester | Measure | Quality technician | 18 Jan 2027 | 29 Jan 2027 | 100% |
| Baseline data, two shifts | Measure | Process engineer | 25 Jan 2027 | 5 Feb 2027 | 60% |
| Multi-vari study | Analyze | Leader | 8 Feb 2027 | 26 Feb 2027 | 0% |
| Trial of the new station | Improve | Process engineer | 1 Mar 2027 | 19 Mar 2027 | 0% |
| Control plan and handoff | Control | Leader | 22 Mar 2027 | 2 Apr 2027 | 0% |

Counting both ends, the tasks last 5, 12, 12, 19, 19 and 12 calendar days, 79 in all. The baseline data overlap the gage study by one week on purpose: data collection can start once the tester has passed its first checks. If each task counts by its length, the plan is (5 + 12 + 0.6 × 12) ÷ 79 = 24.2 ÷ 79, or about **31% done**. The last task ends on 2 April, four weeks before the charter's target of 30 April, which leaves room for a second trial if the first one fails.

## Common mistakes

- **Tasks that are too big.** "Analyze" is a phase, not a task; nobody can report progress on it honestly.
- **No owner, or a committee as owner.** One name per task.
- **A plan made once.** A Gantt chart that is not updated becomes decoration.
- **No slack.** Projects that plan to finish exactly on the target date finish late.
- **Percent done by feeling.** Base it on deliverables: 60% of the planned samples collected, not "mostly there".

## Quick check

1. *How many calendar days does a task from Monday 18 January to Friday 29 January last, counting both ends?* 12.
2. *Why may the baseline data overlap the gage study?* Because data collection can start once the gage passes its first checks; the tasks do not fully depend on each other.
3. *What should the plan's last date be compared with?* The target finish date in the charter.

## Frequently asked questions

### What is the difference between a project plan and an action plan?

The project plan covers the whole project, phase by phase, and is drawn as a Gantt chart. An [action plan](learn:action-plan) is a list of specific actions (often from a review or a root cause analysis) with an owner, a due date and a status each, tracked to done.

### How detailed should the plan be?

Detailed enough that each task has one owner and takes no more than a few weeks. A typical three-to-six-month project has fifteen to thirty tasks.

### What if the plan slips?

Update the dates, find out why, and tell the sponsor at the next review, or sooner if the finish date is at risk. A plan that shows the truth is more useful than one that shows the original wish.
