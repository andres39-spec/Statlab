---
title: Standard work: takt time, work sequence and standard WIP
description: What standard work is, its three elements (takt time, work sequence and standard work in process), how to write a standard work sheet, and a worked example from a machining cell.
slug: standard-work
category: improvement
tools: project.lean.standard-work
related: standard-work-combination-chart, line-balancing, smed-quick-changeover, five-s-audit, control-plan
updated: 2026-12-23
---

**Standard work is the current best way to do a job, written down so that everyone does it the same way: the sequence of steps, the time each takes, and the parts that should be in the process.** Its three elements are the **takt time** (the pace demand requires), the **work sequence** (the order in which the operator does the steps) and the **standard work in process** (the fewest parts needed in the cell for the work to flow). A standard work sheet shows them on one page with the layout, the operator's path, the quality checks and the safety points. It is the base for improvement: without a standard, there is nothing to improve on.

## In plain words

If three people do the same job three ways, the results differ and nobody knows which way is best. Standard work writes down the best way known today: the steps in order, how long each takes, what to check, and how many parts should be waiting at each machine. It is posted where the work is done, so a new operator can learn it and a supervisor can see when something is off. When someone finds a better way, the standard is changed, and everyone moves to the new way. It is like a recipe in a restaurant kitchen: every cook follows it, and the head cook updates it when a better version is found.

## When to use it

- **After an improvement**, to lock in the new method in the Control phase.
- **When the same job is done differently** by different people or shifts.
- **When training new operators.**
- **When a cell is rebalanced** to a new takt time.

## How it works

1. **Takt time**: available time divided by demand, as in [line balancing](learn:line-balancing).
2. **Observe and time the work** several times, element by element, separating manual work, walking and waiting. Take the lowest repeatable time for each element, not an average that includes interruptions.
3. **Write the work sequence**: the order of the elements, with the time of each. The operator's cycle is the sum of manual and walking times.
4. **Set the standard work in process**: the parts needed in the cell for one operator to follow the sequence without waiting, typically one in each machine plus any needed for cooling, curing or checking.
5. **Draw the standard work sheet**: the cell layout with the operator's path, the work sequence, the standard WIP marked on the layout, quality checks and safety points.
6. **Post it and use it.** Supervisors check the work against it; deviations are problems to solve, and improvements change the standard.

```formula
operator cycle = Σ manual times + Σ walking times
```

The operator's cycle must be at or below the takt time. If it is well below, the cell may be able to run with fewer people or take on more work; if it is above, the cell cannot meet demand as staffed.

## How to do it in StatLab

Open the project workspace and choose **Project › Lean › Standard work**. Write the job, the area, the time unit and the takt time; work the takt time out from the available time and the demand, or let StatLab take it, with its unit, from the project's last [line balancing](learn:line-balancing) when you add the standard work. Add the standard work in process and who approved the sheet. Then add one row per step in order, walks included as steps of their own, with its key points, why they matter, a tick when it has a safety point, and its time. StatLab adds up the **total time**, gives it as a **percent of the takt time**, and counts the **steps with a safety point**. The sheet is a table, with no drawing: the layout and the operator's path stay on the posted sheet. For the timing of manual work against machine time, use the [standard work combination chart](learn:standard-work-combination-chart), which starts from this sheet's steps.

## Example: a valve body cell

A cell makes valve bodies on a lathe and a drill, with deburring, a gauge check and packing, all by one operator. The cell runs a 7.5-hour shift, 27,000 seconds, and must deliver 375 bodies a shift:

```formula
takt time = 27,000 / 375 = 72 s
```

| Element | Manual (s) | Walk (s) | Check or safety point |
| --- | --- | --- | --- |
| 1. Unload and load the lathe | 8 | | Blow chips off the chuck |
| 2. Walk to the drill | | 3 | |
| 3. Unload and load the drill | 7 | | Guard closed before start |
| 4. Walk to the deburring bench | | 2 | |
| 5. Deburr the ports | 12 | | Gloves |
| 6. Walk to the gauge | | 2 | |
| 7. Gauge the bore and thread | 10 | | Every part: go and no-go |
| 8. Walk to packing | | 3 | |
| 9. Pack | 6 | | |
| 10. Walk back to the lathe | | 4 | |
| **Total** | **43** | **14** | |

```formula
operator cycle = 43 + 14 = 57 s, below the takt time of 72 s
```

Standard work in process: one body in the lathe, one in the drill, and one waiting at the gauge, three in all. In StatLab the ten rows give a total time of 57 s, 79.2% of the takt time, with 3 steps that have a safety point (the chuck, the guard and the gloves).

## How to read the results

### In plain words

The customer needs a valve body every 72 seconds, and one operator working through the steps in order needs 57 seconds, so the cell keeps up with 15 seconds to spare each cycle. Of the 57 seconds, 14 are spent walking between stations, a quarter of the time; moving the gauge and the packing table closer to the lathe would shorten that. Three bodies should always be in the cell, one at each machine and one at the gauge. The sheet should be posted at the cell, and any operator who finds a quicker or safer way should bring it to the team so the sheet can be changed.

### The details

- **Spare time.** 72 − 57 = 15 s per cycle, 21% of takt. The cell could take on a small extra task, or run at a higher demand of up to 27,000 / 57 = 473 bodies a shift.
- **Walking.** 14 of 57 s (25%) is walking, which adds no value; a tighter U-shaped layout is the next improvement.
- **Machines.** The sheet assumes each machine finishes its cycle before the operator returns. If the drill's cycle were longer than the operator's loop, the operator would wait; the [standard work combination chart](learn:standard-work-combination-chart) checks that.
- **Times.** The element times are the lowest repeatable times from ten observed cycles; a cycle that runs much longer is a problem to investigate, not a new standard.

## Common mistakes

- **Writing it in an office.** Standard work is built from timing the real job with the people who do it.
- **Standards that never change.** A standard should improve; one that has not changed in years is probably ignored.
- **Too much text.** A sheet of photos, a layout and short steps is read; a ten-page procedure is not.
- **Averages that hide waiting.** Separate manual, walking and waiting time, or the waste is invisible.
- **Using it to judge people.** It is a tool to find problems in the process.

## Check yourself

1. What are the three elements of standard work? *Takt time, the work sequence and the standard work in process.*
2. The operator's cycle is 80 s and takt is 72 s. What does that mean? *The cell cannot meet demand as staffed; the work must be reduced or shared.*
3. Why time the lowest repeatable time rather than the average? *Because the average includes interruptions that are problems to remove, not part of the method.*

## Frequently asked questions

### What is the difference between standard work and a work instruction?

A work instruction tells how to do a task. Standard work adds the timing against takt, the sequence across the whole cell and the work in process, so it shows whether the cell can meet demand.

### Who writes standard work?

The supervisor or team leader with the operators who do the job, often with an engineer's help for timing.

### How often should it be updated?

Every time a better method is proven, and when takt time or the product changes.

### What is a standard work combination chart?

A chart that shows manual, machine and walking time against takt for each element, so you can see where the operator waits for a machine. See the [standard work combination chart](learn:standard-work-combination-chart).
