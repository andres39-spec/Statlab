---
title: Standard work combination chart: manual, machine and walk time
description: How a standard work combination chart lays manual, machine and walking time against takt to find operator waiting and the true cycle, with a worked example of one operator and two machines.
slug: standard-work-combination-chart
category: improvement
tools: project.lean.work-combination
related: standard-work, line-balancing, smed-quick-changeover, oee-calculator, five-s-audit
updated: 2026-12-23
---

**A standard work combination chart shows, element by element on a time scale, when the operator works by hand, when each machine runs on its own, and when the operator walks, all against a line at the takt time.** It is used where one operator runs several machines, to see whether the operator waits for machines or machines wait for the operator, and so to find the cell's real cycle time. It complements the [standard work](learn:standard-work) sheet, which shows the sequence and layout but not how manual and machine time overlap.

## In plain words

When one person looks after two or three machines, the machines run on their own while the person loads another one. Whether the work flows smoothly depends on timing: if a machine is still running when the person comes back, the person stands and waits; if the person is late, the machine stands idle. The combination chart draws the person's work, the walking and each machine's running time as bars on one timeline, with a line for the pace customers need. Looking at it shows at once who waits for whom, and how much room is left. It is like timing a breakfast so the toast, the eggs and the coffee are all ready at the same moment.

## When to use it

- **One operator, several machines**, or machines with long automatic cycles.
- **Designing a cell** or changing its staffing.
- **When the cell misses takt** although the operator's work, added up, fits.
- **After [line balancing](learn:line-balancing)**, to check each operator's loop in detail.

## How it works

1. **Takt time**, from available time and demand.
2. **List the elements** in the operator's sequence. For each: the manual time, the walking time to the next element, and, if a machine is started, its automatic time (from the moment it starts until it can be unloaded).
3. **Draw them on a time scale**: manual work as a solid bar, walking as a wavy line, machine time as a dashed bar starting when the operator starts the machine. Draw a vertical line at takt.
4. **Follow the operator around the loop twice.** When the operator reaches a machine that is still running, mark the waiting time.
5. **Read the cycle.** The cycle time is the longest of the operator's loop (manual plus walking) and each machine's own cycle (its manual load and unload plus its automatic time):

```formula
operator loop = Σ manual + Σ walking
machine cycle = manual time at the machine + automatic time
cycle time = max(operator loop, each machine cycle)
waiting per cycle = cycle time − operator loop
```

If the cycle time is above takt, the cell cannot meet demand. If the operator waits, the waiting is room for other work.

## How to do it in StatLab

Open the project workspace and choose **Project › Lean › Standard work combination chart**. Enter the job, the time unit and the takt time, then one row per step with its manual time, the machine's automatic time if the step starts one, and the walk to the next step (the last step's walk is back to the first). StatLab adds up the **manual time** and the **walking time** into the **operator's loop**, and gives the **cycle time**, the longest of the operator's loop and each step's manual plus automatic time, with the cycle time less the takt time and as a percent of it. Each machine's own cycle and the waiting per cycle are not listed: the waiting is the cycle time less the operator's loop, and the machine that sets the pace is the one whose manual plus automatic time equals the cycle time. The chart has a row for each step on one time scale, manual work as a solid bar, the machine's time as a dashed line after it and walking as a wavy line, with the takt time and the cycle time as lines down the chart. When the project has a [standard work](learn:standard-work) sheet, a new chart starts with its steps' times as manual work, its takt time and its unit.

## Example: one operator, two machines

An operator runs a turning machine (M1) and a milling machine (M2), then deburrs and checks each part. The cell has 27,000 s of available time a shift and a demand of 450 parts:

```formula
takt time = 27,000 / 450 = 60 s
```

| Element | Manual (s) | Walk (s) | Machine automatic (s) |
| --- | --- | --- | --- |
| 1. Unload and load M1, start it | 6 | | 35 (M1) |
| 2. Walk to M2 | | 3 | |
| 3. Unload and load M2, start it | 8 | | 40 (M2) |
| 4. Walk to the bench | | 3 | |
| 5. Deburr and check the part | 15 | | |
| 6. Walk back to M1 | | 4 | |

```formula
operator loop = 6 + 8 + 15 + 3 + 3 + 4 = 39 s
M1 cycle = 6 + 35 = 41 s
M2 cycle = 8 + 40 = 48 s
cycle time = max(39, 41, 48) = 48 s
waiting per cycle = 48 − 39 = 9 s
```

StatLab shows the manual time, 29 s, the walking time, 10 s, the operator's loop, 39 s, and the cycle time, 48 s, 12 s below the takt time and 80% of it.

Following the operator once the cell is running: M2 is started and runs for 40 s. Before coming back to it, the operator walks to the bench (3 s), deburrs and checks (15 s), walks to M1 (4 s), reloads it (6 s) and walks to M2 (3 s), 31 s in all. The operator arrives 9 s before M2 finishes, and waits. M1, meanwhile, has 42 s between loads (3 + 8 + 9 + 3 + 15 + 4), more than its 35 s run, so it is always ready. In every cycle the operator waits about **9 s at M2**.

```chart
{"type": "bar", "title": "Cycle of each part of the cell against the takt time of 60 s", "categories": ["Operator loop", "M1 cycle", "M2 cycle", "Takt time"], "values": [39, 41, 48, 60], "yLabel": "Seconds"}
```

## How to read the results

### In plain words

The customer needs a part every 60 seconds, and the cell makes one every 48 seconds, so it keeps up easily. What sets that pace is the milling machine, not the person: each time round, the operator reaches the milling machine and stands for about 9 seconds while it finishes. Those 9 seconds can be used for useful work, such as packing the finished parts, without slowing the cell down. If demand rises above what a 48-second pace allows, the place to start is a shorter milling program, not a faster operator.

### The details

- **Constraint.** M2's cycle (48 s) is the longest, so it is the cell's cycle time; the operator's loop (39 s) and M1 (41 s) have slack.
- **Output.** At 48 s the cell can make 27,000 / 48 = 562 parts a shift, against 450 demanded, 25% more than needed.
- **Use of the waiting.** Up to 9 s of work can be added to the loop without changing the cycle time; more than 9 s would make the operator the constraint again.
- **If takt falls.** With takt below 48 s (demand above 562), shortening M2's automatic time, or a second milling machine, is required; working faster by hand would not help.

## Common mistakes

- **Adding machine time to the operator's time.** The machines run while the operator works elsewhere; only the overlap matters.
- **Following the loop once.** Waiting often shows only in the second time round; follow the operator twice.
- **Forgetting walking.** Walking is often a quarter or more of the operator's loop.
- **Using the machine's ideal time.** Use the measured time from start to "ready to unload", including any ramp or cooling.
- **Assuming the operator is the bottleneck.** The chart often shows that a machine is.

## Check yourself

1. The operator's loop is 39 s and the slowest machine's cycle is 48 s. What is the cycle time? *48 s, set by the machine.*
2. Can 5 s of extra work be added without slowing the cell? *Yes: the operator waits 9 s per cycle, so 5 s fits.*
3. Why draw the takt line? *To see at once whether the cycle meets the pace demand requires.*

## Frequently asked questions

### What is the difference between this chart and a standard work sheet?

The [standard work](learn:standard-work) sheet shows the sequence, layout and standard work in process. The combination chart adds the time scale with machine time, so it shows waiting and the real cycle.

### Can the chart handle two operators?

Draw one chart per operator, each with the machines that operator runs. Shared machines must appear on both, with the same timing.

### What if a machine's automatic time varies?

Use its typical time and check the longest cycles too. A machine whose time varies a lot near the cycle time will sometimes set the pace.

### Is this the same as a yamazumi chart?

No. A yamazumi chart stacks each station's work as one bar against takt, to balance stations. The combination chart shows the timing within one operator's loop.
