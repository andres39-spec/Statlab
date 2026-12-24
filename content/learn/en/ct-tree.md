---
title: CT tree: from the project output down to the inputs that drive it
description: How to build a critical-to (CT) tree from a project's output down through its quality, delivery and cost drivers to the process inputs, with an example.
slug: ct-tree
category: improvement
tools: project.ideas.ct-tree
related: ctq-tree, cause-and-effect-matrix, cause-and-effect-diagram, mind-map, dmaic-explained, cdov
updated: 2026-12-23
---

**A CT tree (critical-to tree) breaks the output a project cares about into the characteristics that drive it, and each of those into the process steps and inputs that drive them, labelling each branch as critical to quality (CTQ), to delivery (CTD) or to cost (CTC).** It writes down the team's understanding of "the output is a function of these inputs" as a tree, so the team can see which inputs are worth studying. In [DMAIC](learn:dmaic-explained) it sits in Analyze, between the [CTQ tree](learn:ctq-tree), which works from the customer's needs, and the [cause-and-effect matrix](learn:cause-and-effect-matrix), which ranks the inputs. In [CDOV](learn:cdov) it maps a design's functions to the parameters that set them.

## In plain words

A project usually has one big result to improve, such as the share of orders delivered on time and complete. That result depends on a few things, and each of those depends on smaller things, down to settings and materials the plant can actually change. A CT tree draws that chain from the top to the bottom, and marks whether each branch is about quality, about time or about cost. The bottom of the tree is the list of things worth checking with data. It is like tracing why a car uses too much fuel: down to the tires, the driving and the engine, then to the tire pressure, the speed and the filter.

## When to use it

- When a project's output depends on many things and the team needs a structured list of inputs.
- Before a cause-and-effect matrix, to make sure no input is missing.
- In design work, to show which design parameters drive each function.
- To explain to a sponsor why the project will study some inputs and not others.

## How it works

1. **Put the project's output at the top,** stated as in the charter.
2. **Split it into the characteristics that drive it,** and label each: CTQ (quality), CTD (delivery) or CTC (cost).
3. **Split each characteristic into the process steps that affect it.**
4. **Under each step, list the inputs** (settings, materials, methods, conditions) that drive it.
5. **Stop at inputs the team can measure or change.**
6. **Mark the inputs that look most important,** and carry them to a cause-and-effect matrix or a data collection plan.

## How to fill it in StatLab

Choose **Project › Ideas and Causes › CT tree…**. Write the business need at the top, then add one row per requirement: what it is critical to (quality, delivery, cost, safety or other), its driver, the measurable requirement with its unit, and its target and limits where they apply. StatLab counts the requirements and those with a target or a limit, and draws the tree from left to right: the need, then each category with rows in it, then its drivers and their requirements. In the example below, each line under a branch is a row, with the step as its driver and the input as its requirement, such as Delivery, Plating, waiting time for the outside plater in days. Keep it in the Analyze phase (or Design in CDOV), next to the [cause-and-effect matrix](learn:cause-and-effect-matrix), where its inputs can be scored.

## Example: orders shipped on time and complete

A plant that makes hydraulic fittings ships 91% of orders on time and complete; the customer wants 98%. The team's CT tree:

- **Orders shipped on time and complete** (the output)
  - **Parts pass final inspection the first time** (CTQ)
    - Machining: tool wear, offsets after tool change, bar stock hardness
    - Plating: bath temperature, plating time, rack loading
  - **Parts are finished by the ship date** (CTD)
    - Scheduling: order release rules, priority changes
    - Machining: changeover time, unplanned stops
    - Plating: batch size, waiting time for the outside plater
  - **Shipment matches the order** (CTQ)
    - Packing: pick list accuracy, labeling
  - **Expediting stays affordable** (CTC)
    - Overtime hours, express freight

The team's records show that 70% of the late orders waited for the outside plater. The CTD branch through plating becomes the focus, and its inputs (batch size and waiting time) go into the data collection plan. The quality branches stay on the tree as guard metrics.

## Common mistakes

- **Mixing levels.** "Tool wear" and "machining" on the same level confuse the tree; inputs go under steps.
- **Stopping too high.** "Machining" cannot be measured or changed as such; "offset after tool change" can.
- **Treating the tree as proof.** It records what the team believes drives the output; data must confirm it.
- **Only quality branches.** Delivery and cost drivers often matter just as much.

## Quick check

1. *What do CTQ, CTD and CTC stand for?* Critical to quality, to delivery and to cost.
2. *Where should the tree stop?* At inputs the team can measure or change.
3. *What is the tree's bottom used for?* As the list of inputs to rank in a cause-and-effect matrix or to measure in a data collection plan.

## Frequently asked questions

### How is a CT tree different from a CTQ tree?

A [CTQ tree](learn:ctq-tree) starts from a customer need and ends in measurable quality requirements. A CT tree starts from the project's output and ends in process inputs, and covers delivery and cost as well as quality.

### How is it different from a fishbone?

A [fishbone](learn:cause-and-effect-diagram) lists possible causes of one problem by category. A CT tree lays out how an output is built up from its drivers, level by level, whether or not anything is wrong yet.

### How many levels should it have?

Usually three or four: the output, its characteristics, the process steps and the inputs.
