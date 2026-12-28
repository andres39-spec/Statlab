---
title: RACI chart: who is Responsible, Accountable, Consulted, Informed
description: How to build a RACI chart, the one rule about the A, how to check the chart for gaps and overloads, and a worked example from an improvement project.
slug: raci-chart
category: improvement
tools: project.define.raci
related: stakeholder-analysis, project-charter, action-plan, project-plan-gantt, 8d-problem-solving
updated: 2026-12-23
---

**A RACI chart is a table of tasks against people that shows, for each task, who is Responsible for doing it, who is Accountable for it (approves it and answers for it), who must be Consulted before it is done, and who must be Informed after.** It removes the two commonest reasons tasks stall in a project: nobody thought it was their job, or everybody thought someone else had to approve it. The chart is built in Define and is useful again at the handoff, when the process owner takes over.

## In plain words

In a group project, tasks fall through the cracks when everyone assumes someone else is doing them. A RACI chart writes it down: for each task, who does the work, the one person who answers for it and signs it off, who should be asked for advice before, and who only needs to hear about it after. The rule that matters most is that each task has exactly one person who answers for it. It is like a kitchen during a dinner party: one person cooks each dish, one host decides when dinner is served, a guest with allergies is asked first, and the neighbors are only told about the noise.

## The four letters

| Letter | Meaning | How many per task |
| --- | --- | --- |
| **R**esponsible | Does the work | At least one |
| **A**ccountable | Approves the result and answers for it | Exactly one |
| **C**onsulted | Gives input before or during the work; two-way | As few as needed |
| **I**nformed | Is told the outcome; one-way | As many as needed |

One person can be both R and A for a task. Some teams add an **S** for Support (helps the R) or a **V** for Verify; keep to the four letters unless there is a reason.

## How it works

1. **List the tasks or decisions** down the side: the project's main deliverables, or the steps of a process.
2. **List the people or roles** across the top. Use roles where people may change.
3. **Fill each cell** with R, A, C, I or nothing.
4. **Check every row:** exactly one A, at least one R.
5. **Check every column:** a person with many A's may be a bottleneck; a person with no letters may not belong on the chart; a person with many C's slows everything down.
6. **Agree it with the people on it.** A RACI that people have not seen is only a wish.

## How to fill it in StatLab

Choose **Project › Define and Plan › RACI chart…**. Name up to eight people or roles, one for each column, then add the tasks or decisions as rows and choose R, A, C or I in each cell. StatLab counts each row's **problems**, 0 when the task has exactly one A and at least one R, and the tasks with a problem, so a row without an A, or with two, shows before the Define tollgate; a task with no A is one nobody will sign off. The chart belongs to Define, and a second chart for the process after the project is a good part of the [handoff](learn:project-handoff) in Control.

## Example: the crimping project's RACI

| Task | Leader | Process engineer | Quality technician | Line supervisor | Quality manager | Plant manager |
| --- | --- | --- | --- | --- | --- | --- |
| Approve the charter | R | C | C | I | C | A |
| Gage study of the leak tester | A | C | R | I | C | |
| Collect baseline data | A | R | R | C | I | |
| Run the trial of the new station | A | R | C | R | I | I |
| Request the customer's approval | C | C | R | I | A | I |
| Update the control plan | R | R | C | C | A | I |
| Sign off the handoff | R | C | I | C | C | A |

Each row has exactly one A. Reading the columns: the leader is accountable for three tasks and responsible for three more, which is expected; the plant manager is accountable for the charter and the handoff only, which keeps the sponsor's time for the decisions that need it. The first draft had two A's on "Request the customer's approval" (the leader and the quality manager); the team kept the quality manager, who owns the relationship with the customer.

## Common mistakes

- **Two A's on a task.** When two people answer for it, neither does.
- **No A.** The task is done but never approved, or never done at all.
- **Everyone consulted.** Each C is a conversation; too many slow every task.
- **Names nobody asked.** Agree the chart with the people on it.
- **Never updating it.** When people change roles, update the chart.

## Quick check

1. *How many A's should each task have?* Exactly one.
2. *What is the difference between C and I?* C is asked before or during the task (two-way); I is told after (one-way).
3. *A person has an A on twelve of fifteen tasks. What does that suggest?* A bottleneck: consider whether some approvals can be delegated.

## Frequently asked questions

### Can the same person be R and A?

Yes. For small tasks the person who does the work often also answers for it. Write "A/R" or just A, as your team prefers, but be consistent.

### Should the RACI list people or roles?

Roles for a process that outlives the project, people for a project with a fixed team. Names make the chart easier to act on; roles make it last.

### How is a RACI different from an action plan?

The RACI says who plays which part in each kind of task. An [action plan](learn:action-plan) lists specific actions with one owner and a due date each, and tracks them to done.
