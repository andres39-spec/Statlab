---
title: Project charter: how to write one your sponsor will sign
description: What goes in a project charter, how to write the problem and the goal with a baseline, a worked example for a crimping line, and the common mistakes.
slug: project-charter
category: improvement
tools: project.define.charter
related: dmaic-explained, sipoc-diagram, financial-benefits, stakeholder-analysis, project-plan-gantt, raci-chart
updated: 2026-12-23
---

**A project charter is a one-page agreement between a team and its sponsor: what problem the project will solve, how it will measure success, what is in and out of scope, who is on the team and when it should finish.** It is the first deliverable of the Define phase of [DMAIC](learn:dmaic-explained), and the tollgate at the end of Define is, in practice, the sponsor signing it. A good charter states the problem in numbers, sets a goal on the same metric, and says nothing yet about causes or solutions.

## In plain words

Before a team spends weeks on a problem, it should agree with the manager who pays for the work on what it is trying to do. A project charter is that agreement on one page: what is wrong, how big it is today, where the team wants it to be, what is included and what is not, who is on the team and when it should be done. It works like a written order at a repair shop: everyone knows what was asked for, so nobody is surprised at the end.

## When to use it

- At the very start of any improvement project, before data collection.
- When a project has drifted and the team needs to agree again on what it is doing.
- When two departments disagree about who owns a problem: writing the scope settles it.
- In an 8D, an A3 or a kaizen event the charter is shorter, but the same questions apply.

## What goes in a charter

| Part | Question it answers | Good example |
| --- | --- | --- |
| Problem statement | What is wrong, where, since when, how much? | "Leak-test rejects on line 4 rose from 2% to 4.8% of hoses between March and August." |
| Business case | Why does it matter now? | "Scrap costs about $36,000 a year and the customer has opened a quality alert." |
| Goal statement | What will be true when we finish? | "Reduce leak-test rejects on line 4 to 1.5% or less by 30 April." |
| Primary metric | How do we measure the problem and the goal? | Percent of hoses rejected at the leak test, per week |
| Baseline and goal | Where are we and where are we going, on that metric? | 4.8% today, 1.5% at the end |
| Secondary (guard) metrics | What must not get worse while we improve? | Cycle time, crimp pull-off force |
| Scope | What is in, what is out? | In: crimping and leak testing on line 4. Out: hose extrusion, the other lines. |
| Team, sponsor, leader, dates | Who does the work, who decides, by when? | Five people, the plant manager as sponsor, January to April |

Three rules keep a charter honest:

1. **The problem statement has no cause and no solution.** "Leaks because the crimp die is worn" assumes the answer; "install a new die" skips the project.
2. **The goal is on the same metric as the problem.** A problem in percent rejected and a goal in "better training" cannot be compared.
3. **The scope has an inside and an outside.** Writing what is out of scope is what stops the project from growing.

## How to fill it in StatLab

Choose **Project › Define and Plan › Project charter…** in a project workspace (see [DMAIC explained](learn:dmaic-explained) for starting one). The charter has four parts:

- **The case:** the problem statement, the business case and the goal statement, in your own words.
- **The metric:** the primary metric and its unit, the baseline and the goal. StatLab works out the **change to reach the goal** (goal less baseline) and the **change as a percent of the baseline**, so you can see at once whether the goal is a small step or a big leap. Add the secondary (guard) metrics below.
- **Scope and dates:** what is in scope and out of scope, the start and target finish dates, the sponsor and the project leader.
- **Team:** one row per member with their name, role and area. StatLab counts the team members for you.

The charter belongs to the Define phase. When the sponsor approves it at the Define tollgate (**Project › Tollgate review…**), the phase is marked passed with their name and the date, and the charter goes into the storyboard report with the rest of the project.

## Example: leak-test rejects on a crimping line

A plant makes brake hoses: a rubber hose with steel fittings crimped on each end. Every hose is pressure-tested. Over the summer, rejects at the leak test on line 4 rose, and the customer opened a quality alert. The plant manager asks a Green Belt to lead a project. The team writes:

- **Problem statement:** "Since March, leak-test rejects on line 4 have averaged 4.8% of hoses, against 2.0% in the previous twelve months. About 880 hoses a month are scrapped."
- **Business case:** "Scrap on line 4 costs about $36,000 a year at current volumes, and the customer's quality alert puts the line's next contract at risk."
- **Goal statement:** "Reduce leak-test rejects on line 4 to 1.5% or less, sustained for four weeks, by 30 April."
- **Primary metric:** percent of hoses rejected at the leak test, by week. **Unit:** percent.
- **Baseline:** 4.8. **Goal:** 1.5.
- **Secondary metrics:** crimp cycle time (no more than 14 s) and crimp pull-off force (no lower than today).
- **In scope:** crimping and leak testing on line 4, both shifts. **Out of scope:** hose extrusion, fitting supply, lines 1 to 3.
- **Team:** the leader, a process engineer, a crimping operator from each shift and a quality technician (five members).

StatLab shows the change to reach the goal as **−3.3** (1.5 less 4.8, in percentage points) and the change as a percent of the baseline as **−68.75%**: the team is promising to remove more than two thirds of the rejects. That is ambitious but in line with the 2.0% the line achieved last year, which shows the process can do better.

The [financial benefits](learn:financial-benefits) worksheet puts a number on the business case, and the [project plan](learn:project-plan-gantt) turns the target finish date into tasks.

## Common mistakes

- **A cause in the problem statement.** It biases the team before any data are collected.
- **A goal without a baseline.** "Reduce rejects by 50%" means nothing if nobody measured today's rate the same way.
- **A metric nobody can measure yet.** If the data do not exist, the first task of Measure is to collect them; say so in the charter.
- **A scope that is too big.** "All leaks on all lines" is a program, not a project. Narrow it until a team can finish in three to six months.
- **No guard metric.** Rejects can fall because the test pressure was lowered. Guard metrics catch that.
- **A charter nobody signed.** Without the sponsor's approval, the team has no mandate when it needs time, money or other departments' help.

## Quick check

1. *"Reduce scrap by installing a new crimp die." What is wrong with this goal?* It names a solution, not a target on the metric. Write the target ("rejects at 1.5% or less") and let the project find the solution.
2. *The baseline is 4.8% and the goal 1.5%. What does StatLab show as the change?* −3.3, which is −68.75% of the baseline.
3. *Why write what is out of scope?* So the project does not grow, and so other teams know what it will not fix.

## Frequently asked questions

### How long should a charter be?

One page. If it needs more, the problem is probably not clear yet or the scope is too wide.

### Can the charter change during the project?

Yes, but on purpose. If the Measure phase shows the baseline was wrong, or the sponsor narrows the scope, update the charter and have the sponsor approve the change at the next tollgate.

### What is the difference between the problem statement and the goal statement?

The problem statement describes the present: what is wrong and how big it is. The goal statement describes the future: the value of the same metric when the project is done, and by when.

### Who signs the charter?

The sponsor, the manager who owns the process and its budget, approves it. The process owner who will keep the gain after the project should agree with it too.
