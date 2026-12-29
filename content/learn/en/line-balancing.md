---
title: Line balancing: takt time, stations and balance efficiency
description: How to balance an assembly line to takt time: the minimum number of stations, assigning tasks, balance efficiency and balance delay, with a worked example from five stations to four.
slug: line-balancing
category: improvement
tools: project.lean.line-balancing
related: standard-work, standard-work-combination-chart, oee-calculator, smed-quick-changeover, kanban-sizing
updated: 2026-12-23
---

**Line balancing divides the work of a line among its stations so that each station's work fits within the takt time and the stations carry about the same load.** Takt time is the available working time divided by customer demand: the pace at which one unit must be finished. A balanced line has no station far slower than the others (the bottleneck sets the line's output) and little idle time at the faster stations. Balancing is done whenever demand, the product mix or the work content changes.

## In plain words

On an assembly line each person or machine does part of the job, and the line can only go as fast as its slowest station. If one station has too much work, everyone downstream waits; if another has too little, its operator stands idle. Balancing means sharing out the tasks so that every station has about the same amount of work, and so that the slowest one still keeps up with what customers order. It is like sharing chores among housemates so that nobody holds everyone else up and nobody sits around.

## When to use it

- **Setting up a new line** or a new product on an existing line.
- **When demand changes**: a new takt time may need more stations or allow fewer.
- **When the work content changes** after an improvement removes or adds tasks.
- **When one station keeps building up work in front of it** or operators wait at others.

## How it works

1. **Takt time**: available time per day divided by units demanded per day. Available time excludes breaks and planned meetings.
2. **List the tasks** with their standard times, measured by timing the work several times, and the order in which they must be done (which task must come before which).
3. **Total work content**: the sum of the task times.
4. **Theoretical minimum number of stations**: the work content divided by the takt time, rounded up.
5. **Assign tasks to stations** in an order the sequence allows, filling each station as close to the takt time as possible without going over it. Leave a margin (often 5 to 10% under takt) for normal variation.
6. **Measure the balance**:

```formula
takt time = available time / demand
minimum stations = ⌈ work content / takt time ⌉
cycle time = the longest station time (the bottleneck)
balance efficiency = work content / (stations × cycle time)
balance delay = 1 − balance efficiency
```

A line whose cycle time is above the takt time cannot meet demand; one far below it has more stations or people than it needs.

## How to do it in StatLab

Open the project workspace and choose **Project › Lean › Line balancing**. Enter the time unit, the available time per shift and the demand per shift; StatLab works out the **takt time**. Then add one row per work element with its station and its time, and list the stations with their operators. StatLab adds up each station's time from its elements and gives its share of takt time, and works out the **work content**, the **fewest stations for takt time**, the **stations used**, the **bottleneck's time** (the line's cycle time) with its share of takt time, and the **balance efficiency**; the balance delay is 100% less the efficiency. It draws a bar for each station's time against a line at the takt time (a yamazumi chart), so overloaded stations stand out. To compare the current balance with a proposed one, add a second line balancing to the same phase.

## Example: assembling a pump housing

A pump housing line runs two shifts of 7.5 hours of available time and must deliver 900 housings a day:

```formula
available time = 2 × 7.5 × 3600 = 54,000 s
takt time = 54,000 / 900 = 60 s
```

In StatLab, per shift, that is 27,000 s and 450 housings: the same 60 s. The ten tasks, in the order they must be done, with their times in seconds:

| Task | A | B | C | D | E | F | G | H | I | J |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Time (s) | 20 | 25 | 12 | 24 | 30 | 22 | 28 | 15 | 20 | 14 |

The work content is 210 s, so the minimum is ⌈210 / 60⌉ = ⌈3.5⌉ = **4 stations**. The line has grown to five:

| Station | Tasks | Load (s) |
| --- | --- | --- |
| 1 | A, B | 45 |
| 2 | C, D | 36 |
| 3 | E | 30 |
| 4 | F, G | 50 |
| 5 | H, I, J | 49 |

```formula
cycle time = 50 s, balance efficiency = 210 / (5 × 50) = 84.0%, balance delay = 16.0%
```

The team regroups the same tasks into four stations, keeping their order:

| Station | Tasks | Load (s) |
| --- | --- | --- |
| 1 | A, B, C | 57 |
| 2 | D, E | 54 |
| 3 | F, G | 50 |
| 4 | H, I, J | 49 |

```formula
cycle time = 57 s, balance efficiency = 210 / (4 × 57) = 92.1%, balance delay = 7.9%
```

```chart
{"type": "bar", "title": "Station loads after rebalancing, takt time 60 s", "categories": ["Station 1", "Station 2", "Station 3", "Station 4"], "values": [57, 54, 50, 49], "lines": [{"value": 60, "label": "Takt 60 s"}], "yLabel": "Seconds per housing"}
```

## How to read the results

### In plain words

The customers need a housing every 60 seconds. Today five people share the work, and the busiest one needs 50 seconds, so the others spend a good part of each minute waiting. The same tasks fit among four people, the busiest needing 57 seconds, still under the 60 the customers need. That frees one person for other work, and the four stations now carry much more even loads. The busiest station has only 3 seconds to spare, so the team should watch it closely and move a small task away if it starts to fall behind.

### The details

- **Takt and output.** At a 57 s cycle the line can make 54,000 / 57 = 947 housings a day, above the 900 demanded; at 50 s it could make 1,080, more than needed with one more person.
- **Efficiency.** Balance efficiency rises from 84.0% to 92.1%; idle time per cycle falls from 5 × 50 − 210 = 40 s to 4 × 57 − 210 = 18 s.
- **Margin.** Station 1 runs at 95% of takt. Normal variation in the task times could make it miss takt now and then; confirm with timed cycles, and if needed move task C (12 s) once a way to do it at station 2 is found.
- **Sequence.** The regrouping kept the task order; with a precedence diagram that allows other orders, better balances may exist.

## Common mistakes

- **Balancing to average task times with no margin.** A station loaded to 100% of takt misses it half the time.
- **Using machine cycle time as takt.** Takt comes from demand, not from what the equipment can do.
- **Ignoring the task order.** A balance that puts a task before the one it depends on cannot be run.
- **Not updating the times.** After an improvement, the old times overstate the work.
- **Forgetting the people.** A rebalanced line needs new [standard work](learn:standard-work) and training at each station.

## Quick check

1. Available time is 27,000 s and demand 450 units. What is the takt time? *60 s.*
2. The work content is 210 s and the takt time 60 s. What is the fewest number of stations? *Four, since 210 / 60 = 3.5 rounds up to 4.*
3. Four stations with a 57 s bottleneck carry 210 s of work. What is the balance efficiency? *210 / 228 = 92.1%.*

## Frequently asked questions

### What is the difference between takt time and cycle time?

Takt time is the pace demand requires. Cycle time is the pace the line actually achieves, set by its slowest station. A healthy line has its cycle time a little below takt.

### What is a yamazumi chart?

A stacked bar chart of each station's load, often stacked by task and split into value-added and other work, with a line at the takt time. It shows the balance at a glance.

### What if one task is longer than the takt time?

Split it if possible, run it on two parallel stations, or shorten it. A single task over takt sets the cycle time above takt whatever the balance.

### Should every station be loaded to exactly takt?

No. Leave a small margin for normal variation, and remember that a line paced exactly at takt has no time to recover from a problem.
