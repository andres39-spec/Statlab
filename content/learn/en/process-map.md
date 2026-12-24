---
title: Process map with swimlanes: how to map a process step by step
description: How to draw a process map with swimlanes and decisions, measure work and wait times, and find the waste, with a worked customer return example.
slug: process-map
category: improvement
tools: project.maps.process-map
related: sipoc-diagram, value-stream-map, data-collection-plan, dmaic-explained, kaizen-event, a3-report
updated: 2026-12-23
---

**A process map is a step-by-step drawing of how work actually flows: each step as a box, each decision as a diamond, arrows for the order, and swimlanes (horizontal bands) for the people or departments that do each step.** Where the [SIPOC](learn:sipoc-diagram) shows a process in five to seven big steps, the process map shows every step, handoff, wait and loop of the part the project works on. It is a Measure-phase tool in [DMAIC](learn:dmaic-explained), and the current-state map of an [A3](learn:a3-report) or a [kaizen event](learn:kaizen-event).

## In plain words

Ask five people how a process works and you get five stories. A process map draws the real one: every step in order, who does it, where a decision sends the work one way or another, and where work waits for someone. Putting times on the steps usually shows something surprising: the work itself takes little time, and most of the time is spent waiting between people. It is like tracking a parcel: the trucks move it for a few hours, and it sits in depots for days.

## When to use it

- In Measure, to understand the process before measuring it.
- When a process involves several departments and nobody sees all of it.
- When lead time is the problem and you need to find where the time goes.
- Before writing a new procedure or standard work.
- As the starting point for a process FMEA: each step becomes a row.

## How it works

1. **Set the start and end,** from the SIPOC: "the customer asks for a return" to "the credit note is issued".
2. **Choose the swimlanes:** one per role or department that touches the work.
3. **Walk the process.** Follow a real item or a real document, and talk to the people who do each step. Map what happens, not what the procedure says.
4. **Draw each step** in its lane, each decision as a question with its branches (yes or no), and the arrows between them.
5. **Add the data:** the work time of each step, the wait before it, and how often each branch of a decision is taken.
6. **Mark each step** as value-adding (the customer would pay for it), necessary but not value-adding (required by law or the business), or waste.
7. **Look for the problems:** handoffs back and forth, loops of rework, long waits, steps nobody can explain.

## How to fill it in StatLab

Choose **Project › Maps › Process map…**. Write the process, where it starts and ends, and the time unit every step's time is in. Name the lanes, then add the steps in order, each with its number, its lane, its kind (start or end, task, decision, wait, inspection or transport), a description, the steps that follow when it is not simply the next one (as 3, 5 after a decision), a tick when it adds value, and its time. A wait is a step of its own, of kind wait, with its time. StatLab draws the map with its swimlanes, each kind in its own shape, and under the table counts the steps and adds up the **total time**, the **value-adding time** and the **value-adding share**, so how little of the time adds value is in front of the team. In DMAIC the map belongs to Measure; in a kaizen event, to the current state.

## Example: handling a customer return

A plant that makes control valves takes 6 days, on average, to issue a credit for a returned part, and customers complain. The team maps one return from start to end, with four lanes: customer service, warehouse, quality and finance.

| Lane | Step | Work (min) | Wait after (h) | Value-adding? |
| --- | --- | --- | --- | --- |
| Customer service | Enter the claim | 12 | 4 | No |
| Customer service | Issue a return number | 5 | 72 | Yes |
| Warehouse | Receive the part | 8 | 20 | No |
| Quality | Inspect the part; defect confirmed? | 25 | 30 | Yes |
| Quality | Write the report | 20 | 16 | No |
| Finance | Approve the credit | 6 | 8 | No |
| Finance | Issue the credit note | 4 | 0 | Yes |
| **Total** | | **80** | **150** | |

The work adds up to 80 minutes; the waits to 150 hours. The whole return takes 150 hours and 80 minutes, about 151.3 hours or 6.3 days, and people are working on it for **less than 1% of that time** (80 minutes out of 9,080). The longest wait, 72 hours, is the customer shipping the part back, which the plant cannot shorten much. But the 30 hours between inspection and the report, and the 20 hours a received part waits for quality, are internal queues. The map also shows a handoff the procedure did not mention: when a defect is not confirmed, the part goes back to customer service, who calls the customer, and the loop restarts.

In StatLab, with minutes as the time unit, the seven steps and the six waits (as wait steps of 240, 4,320, 1,200, 1,800, 960 and 480 minutes) make 13 steps and a total time of 9,080 minutes. The three value-adding steps take 34 minutes, a value-adding share of 0.374%: even the 80 minutes of work are mostly steps the customer would not pay for.

The team targets the two internal queues and the loop, and plans to measure the time stamps already in the claims system as its baseline (see the [data collection plan](learn:data-collection-plan)).

## Common mistakes

- **Mapping the procedure instead of the process.** Walk it; the real process has extra loops.
- **Mapping alone.** The people who do the work know the steps nobody wrote down.
- **Too much or too little detail.** Map the part of the process the project works on, at the level where its problems show.
- **No times.** A map without work and wait times shows the flow, not where time goes.
- **Fixing while mapping.** Draw the current state first, even when the fix seems obvious.

## Quick check

1. *In the example, how many minutes of work and how many hours of waiting are there?* 80 minutes of work and 150 hours of waiting.
2. *What does a swimlane show?* Who does each step: one band per role or department.
3. *Why walk the process rather than read the procedure?* Because the real process often has steps, loops and handoffs the procedure does not mention.

## Frequently asked questions

### What is the difference between a process map and a value stream map?

A process map follows one item or document through every step and decision, often in an office or a single area. A [value stream map](learn:value-stream-map) shows a product family's flow across a whole plant, with inventories, information flows and takt time, at a higher level.

### How many steps should a process map have?

As many as the part of the process in scope needs, often fifteen to forty. If it grows past that, map a narrower part or draw a summary map and detailed maps of its hard parts.

### Which symbols should I use?

Boxes for steps, diamonds for decisions, arrows for flow, and swimlanes for roles. That is enough for almost every improvement project.
