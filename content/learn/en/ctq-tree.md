---
title: CTQ tree: turn customer needs into measurable requirements
description: How to build a CTQ tree from a customer need through its drivers to measurable requirements with targets and limits, with a worked bracket example.
slug: ctq-tree
category: improvement
tools: project.define.ctq-tree
related: voice-of-the-customer, qfd-explained, ct-tree, project-charter, dmaic-explained, dmadv
updated: 2026-12-23
---

**A CTQ tree (critical-to-quality tree) breaks a broad customer need into the few drivers behind it, and each driver into a measurable requirement with a target and limits.** The need sits on the left in the customer's words, the drivers in the middle, and the CTQs on the right: characteristics the process or the design can be measured against. It is the bridge between the [voice of the customer](learn:voice-of-the-customer) and the project's metric, and is usually built in the Define phase of [DMAIC](learn:dmaic-explained) or the Measure phase of [DMADV](learn:dmadv).

## In plain words

A customer says "the bracket must fit". That is true but too vague to work on. A CTQ tree asks, step by step, what "fit" depends on: the holes must be in the right place, the bracket must be flat, the coating must not be too thick. Then, for each of those, it writes a number the plant can check, such as how far a hole may sit from where the drawing puts it. It is like breaking "I want to be healthy" into sleep, food and exercise, and then into hours of sleep a night: only the last level tells you what to do on Monday.

## When to use it

- After the voice of the customer, to turn the top needs into requirements.
- When a project's goal is vague ("improve quality") and needs a metric.
- In a design project, to set the targets the concepts will be judged against.
- When different people mean different things by the same need.

## How it works

1. **Start with one need,** in the customer's words, from the VOC: "fits the first time".
2. **Ask what drives it.** What must be true for the customer to say the need is met? Each answer is a driver: hole position, flatness, coating thickness at the holes.
3. **Ask how each driver is measured.** The answer is the CTQ: a characteristic, a unit, a target and limits. "Hole position: true position within 0.2 mm."
4. **Stop when every branch ends in something measurable.** Two or three levels are usually enough.
5. **Check the limits with the customer,** or with their drawing, not with what the process happens to achieve today.

## How to fill it in StatLab

Choose **Project › Define and Plan › CTQ tree…**. Write the product or service, then add one row per requirement: its need (repeated on each of its rows), its driver, the requirement (CTQ) with its measure and unit, and its target and lower and upper limits where they apply; StatLab works out the **tolerance** between the limits. It draws the tree from left to right, need to drivers to CTQs, so the team and the sponsor can read it at a glance. When the project already has a [voice of the customer](learn:voice-of-the-customer), a new CTQ tree starts with each of its voices' need and CTQ. The CTQ the project will work on usually becomes the charter's primary metric, and its limits become the specification for the capability analyses in Measure.

## Example: brackets that must fit the first time

The [voice of the customer](learn:voice-of-the-customer) at a bracket plant ranks "fits the first time" as the top need. The team builds the tree with an assembly supervisor from the customer:

| Need | Driver | CTQ | Target and limits |
| --- | --- | --- | --- |
| Fits the first time | Holes where the drawing puts them | Hole true position | 0 mm, at most 0.20 mm |
| | Holes the right size | Hole diameter | 6.50 mm, 6.45 to 6.60 mm |
| | Bracket lies flat | Flatness of the mounting face | at most 0.30 mm |
| | Coating doesn't block the holes | Film thickness at the hole edge | 60 to 90 µm |

The supervisor points out that the coating driver was missing from the team's first draft: thick coating at the hole edge makes a correct hole too small for the screw. That is the kind of driver a tree built without the customer misses.

The team's data show hole true position is the weakest: 6% of brackets are above 0.20 mm. The charter takes **percent of brackets with hole true position above 0.20 mm** as its primary metric.

## Common mistakes

- **CTQs without limits.** "Hole position" is a characteristic; "at most 0.20 mm" makes it a requirement.
- **Limits from the process instead of the customer.** If the limit is what the process already does, the tree adds nothing.
- **Too many levels.** If a branch needs five levels, it probably mixes needs; split it.
- **Solutions as drivers.** "Use a new die" is not a driver of fit; "hole position" is.
- **Building it without the customer.** A short review with the people who use the product finds the missing driver.

## Quick check

1. *Is "the bracket is flat" a need, a driver or a CTQ?* A driver. The CTQ is "flatness of the mounting face, at most 0.30 mm".
2. *Where do a CTQ's limits come from?* From the customer: their drawing, specification or agreement.
3. *What does the project usually take from the tree?* Its primary metric: the CTQ that most needs improving.

## Frequently asked questions

### What is the difference between a CTQ tree and a CT tree?

A CTQ tree works from the customer's need down to quality requirements. A [CT tree](learn:ct-tree) (critical-to tree) works from a project or business output down to everything that drives it, including cost and delivery, and is often used to find which process inputs to study.

### How many CTQs should a project have?

One primary CTQ as the project's metric, and perhaps one or two others as guard metrics. A tree may hold more; the project picks from it.

### Can a CTQ be a yes-or-no characteristic?

Yes, such as "passes the cross-cut adhesion test". Measured characteristics are better where possible, because they show how close a part is to failing.
