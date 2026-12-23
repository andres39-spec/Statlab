---
title: Value stream map: takt time, lead time and value-added time
description: How to draw a value stream map and calculate takt time, lead time and value-added time, find the bottleneck and the inventories. Worked example.
slug: value-stream-map
category: improvement
tools: project.maps.vsm
related: process-map, kaizen-event, oee-calculator, sipoc-diagram, dmaic-explained
updated: 2026-12-23
---

**A value stream map (VSM) is a one-page drawing of how one product family flows through a plant, from raw material to the customer: each process with its cycle time, the inventory waiting between processes, and the information that tells each process what to make.** Under the map runs a timeline that adds up the **lead time** (how long a part takes to get through, mostly spent waiting in inventory) and the **value-added time** (the time spent actually working on it). Comparing each cycle time with the **takt time**, the pace the customer's demand sets, shows which process cannot keep up. Teams draw the current state, then a future state, in a [kaizen event](learn:kaizen-event) or the Measure phase of [DMAIC](learn:dmaic-explained).

## In plain words

A value stream map follows a product through the whole plant and asks two questions: how long does a part take to get from the raw steel to the truck, and how much of that time is anyone actually working on it? The answer is almost always days against minutes, because parts spend most of their life waiting in piles between machines. The map also works out the pace the customer sets, how many seconds the plant has for each part, and shows which step is slower than that pace. It is like following one letter through the post: it is sorted and carried for minutes, and sits in bags for days.

## When to use it

- To understand the flow of a product family before improving it.
- When lead time, inventory or late deliveries are the problem.
- At the start of a kaizen event, to choose where to work.
- To design a future state and plan the projects that get there.

## How it works

1. **Choose a product family:** products that go through mostly the same steps.
2. **Find the customer's demand** and the available working time, and work out the takt time.
3. **Walk the flow backward,** from shipping to receiving, and for each process note the cycle time, the number of operators, the changeover time and the uptime.
4. **Count the inventory** between processes and turn it into days of demand.
5. **Draw the information flow:** how orders reach the plant and how each process learns what to make.
6. **Draw the timeline:** days of inventory on the upper line, cycle times on the lower line, and add up both.

```formula
takt time = available working time per day ÷ customer demand per day
days of inventory = pieces in inventory ÷ customer demand per day
lead time = sum of days of inventory (plus the processes' own time)
value-added time = sum of the cycle times
```

## How to fill it in StatLab

Choose **Project › Maps › Value stream map…**. Enter the customer's daily demand and the available working time per day; StatLab works out the **takt time**. Then add one row per process with its cycle time, operators, changeover and uptime, and the inventory waiting before it in pieces. StatLab turns each inventory into days of demand, adds up the **lead time** and the **value-added time**, and marks every process whose cycle time is above takt. It draws the map with the timeline underneath. Keep the current state and the future state as two maps in the same phase so the storyboard report shows both.

## Example: a bracket line

A plant makes a family of welded steel brackets. The customer takes **460 brackets a day**. The plant works two shifts of 8 hours with 30 minutes of breaks each: 2 × 450 = 900 minutes, or 54,000 seconds, a day.

**Takt time:** 54,000 ÷ 460 = **117.4 seconds** per bracket.

| Process | Cycle time (s) | Inventory before it (pieces) | Days of demand |
| --- | --- | --- | --- |
| Raw steel | | | 5.0 (held as coil) |
| Cut | 40 | 1,380 | 3.0 |
| Weld | 105 | 920 | 2.0 |
| Paint | 60 | 1,150 | 2.5 |
| Assemble | 125 | 460 | 1.0 |
| Pack | 30 | 1,840 (finished goods) | 4.0 |

```chart
{"type": "bar", "title": "Cycle time of each process against takt time (117.4 s)", "categories": ["Cut", "Weld", "Paint", "Assemble", "Pack"], "values": [40, 105, 60, 125, 30], "yLabel": "Cycle time (s)"}
```

- **Lead time:** 5.0 + 3.0 + 2.0 + 2.5 + 1.0 + 4.0 = **17.5 days**.
- **Value-added time:** 40 + 105 + 60 + 125 + 30 = 360 seconds, **6 minutes**.
- **Value-added share:** 6 minutes in 17.5 calendar days (25,200 minutes) is about **0.024%**.
- **Assemble** takes 125 s against a takt of 117.4 s: it cannot keep up with demand in the time available, so it runs overtime or the plant ships late.

## How to read the results

### In plain words

A bracket spends about seventeen and a half days in the plant, and somebody works on it for only six minutes of that time. Nearly all of its life is spent waiting in piles between machines, and the biggest piles are the raw steel and the finished brackets. The customer's demand gives the plant just under two minutes for each bracket, and assembly needs a little more than two, so assembly is the step that holds the whole line back. The first things to work on are assembly's time, so it fits within the customer's pace, and the size of the piles, which mostly hide problems rather than solve them.

### The details

- **Takt time** is 117.4 s; assembly's cycle time of 125 s exceeds it by 7.6 s (6.5%), so at one operator it produces at most 54,000 ÷ 125 = 432 brackets a day against a demand of 460.
- **Lead time** of 17.5 days is dominated by raw material (5.0 days) and finished goods (4.0 days); the work-in-process between cut and assemble holds another 8.5 days.
- **Value-added ratio** of 0.024% (on calendar time) is typical of a batch-and-queue flow; the future-state map should aim to cut the lead time, not the cycle times, which are already small.
- A future state might rebalance the assembly work below takt, as the [kaizen event](learn:kaizen-event) example does, replace the piles between weld, paint and assemble with a small supermarket, and pull from shipping.

## Common mistakes

- **Mapping every product.** Choose one family; a map of everything shows nothing.
- **Using standard times from the system.** Time the processes on the floor.
- **Forgetting the information flow.** How each process knows what to make often explains the piles.
- **Comparing cycle time with demand per day.** Compare it with takt time, in the same unit.
- **Drawing the future state without a plan.** Each change on the future map needs an action with an owner.

## Quick check

1. *Demand is 300 parts a day and the plant works 450 minutes a day. What is the takt time?* 27,000 seconds ÷ 300 = 90 seconds.
2. *1,200 pieces wait before a process and demand is 400 a day. How many days of demand is that?* 3 days.
3. *A process takes 95 seconds against a takt of 90. What does that mean?* It cannot keep up with demand in the time available.

## Frequently asked questions

### What is the difference between cycle time and takt time?

Cycle time is how long a process takes for one part. Takt time is how much time the plant has per part to meet demand. A process with a cycle time above takt is a bottleneck.

### Should lead time be counted in calendar days or working days?

Either, as long as it is stated and used the same way in the current and future states. Days of demand (pieces ÷ daily demand) is the usual measure for inventory.

### How is a VSM different from a process map?

A VSM covers a product family across a plant at a high level, with inventories and information flow. A [process map](learn:process-map) follows every step and decision of one process in detail.
