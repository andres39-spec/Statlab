---
title: SMED quick changeover: cut setup time step by step
description: How SMED cuts changeover time by separating internal and external work, converting internal steps and streamlining the rest, with a worked example from 96 to 31 minutes.
slug: smed-quick-changeover
category: improvement
tools: project.lean.smed
related: pdca-cycle, standard-work, line-balancing, oee-calculator, kanban-sizing
updated: 2026-12-23
---

**SMED (single-minute exchange of die) is a method for cutting changeover time: the time from the last good part of one product to the first good part of the next.** Shigeo Shingo developed it in Japanese stamping and molding plants in the 1950s and 1960s; the name sets the goal of changeovers under ten minutes, a single-digit number. The method sorts every step of a changeover into internal work (done only while the machine is stopped) and external work (which can be done while it runs), moves as much as possible outside, and then shortens what is left.

## In plain words

When a machine switches from one product to another, it stands still, and nothing is made. A lot of that stopped time is spent on jobs that did not need the machine to be stopped at all: fetching the next tool, finding clamps, warming things up. The quick changeover method lists every step, moves the jobs that can be done while the machine still runs to before or after the stop, and then makes the remaining steps faster. It is like a racing pit crew, who lay out every tyre and tool before the car arrives, so the car is stopped only for the work that truly needs it.

## When to use it

- **Changeovers take long** enough that the plant runs large batches to avoid them.
- **Smaller batches or more product variety** are needed, which means more changeovers.
- **A machine is a bottleneck**: every minute saved on its changeovers is a minute of output gained.
- **Availability is low** in an [OEE](learn:oee-calculator) breakdown, and setups are a large share of the losses.

## How it works

1. **Film or observe a whole changeover** and list every step with its time, from the last good part to the first good part.
2. **Separate internal and external work.** Mark each step: does the machine really have to be stopped for it?
3. **Move external work outside the stop**: prepare tools, materials, the next die, and checklists before the stop; put away the old ones after it.
4. **Convert internal work to external** where possible: preheat a mold off the machine, preset tools in a holder, standardize heights so no shimming is needed.
5. **Streamline what remains**: quick connectors, one-turn clamps, locating pins, recorded settings instead of adjusting by trial, two people working in parallel.
6. **Standardize** the new method in a checklist and [standard work](learn:standard-work), and time it again.

```formula
reduction = (time before − time after) / time before
```

## How to do it in StatLab

Open the project workspace and choose **Project › Lean › Quick changeover (SMED)**. Write the machine, what it changes from and to, and the time unit, then list each activity of the changeover with its time and whether it is internal (machine stopped) or external (machine running). For each one, say how it changes, its new type (internal, external or removed) and its new time; a blank new type or time keeps the old one. StatLab adds up the internal and external time before and after and works out the **changeover time cut**, the share of the stopped time removed, and draws the changeover before and after as two bars, each stacked by internal and external time. Use [PDCA](learn:pdca-cycle) to test the new method before it becomes the standard.

## Example: a mold change on an injection press

An injection press changes molds four times a day. The team films one changeover; it takes 96 minutes, all with the press stopped:

| Step | Before (min) | Type now | After (min) | Type after | How |
| --- | --- | --- | --- | --- | --- |
| 1. Fetch the next mold from storage | 12 | Internal | 12 | External | Done while the press runs |
| 2. Fetch tools and clamps | 6 | Internal | 6 | External | Kit on a cart beforehand |
| 3. Disconnect water lines | 5 | Internal | 2 | Internal | Quick couplings |
| 4. Unclamp and lift out the old mold | 10 | Internal | 10 | Internal | |
| 5. Set in and clamp the new mold | 14 | Internal | 8 | Internal | Standard clamp height, locating ring |
| 6. Connect water lines | 6 | Internal | 2 | Internal | Quick couplings |
| 7. Preheat the mold | 20 | Internal | 20 | External | Preheat station next to the press |
| 8. Enter settings from memory | 8 | Internal | 3 | Internal | Settings stored for each mold |
| 9. Trial shots and adjustments | 12 | Internal | 6 | Internal | Fewer adjustments with stored settings |
| 10. Return the old mold to storage | 3 | Internal | 3 | External | After the press restarts |

```formula
internal before = 96 min
external after = 12 + 6 + 20 + 3 = 41 min
internal after = 2 + 10 + 8 + 2 + 3 + 6 = 31 min
reduction of the stopped time = (96 − 31) / 96 = 67.7%
```

```chart
{"type": "bar", "title": "Press stopped per changeover, before and after", "categories": ["Before", "After moving external work", "After streamlining"], "values": [96, 55, 31], "yLabel": "Minutes"}
```

## How to read the results

### In plain words

The press used to stand still for 96 minutes at every mold change; now it stands still for 31, about a third. Most of the gain came from simply doing four jobs, fetching the mold and tools, warming the mold and putting the old one away, while the press is still running. The rest came from quicker water couplings, a standard clamp height and stored settings. With four changes a day, the press gains more than four hours of running time every day. The longest step left is lifting out the old mold, so that is where the next round of work should start.

### The details

- **The two stages.** Moving external work outside the stop saved 41 minutes (96 to 55) at almost no cost; converting and streamlining saved 24 more (55 to 31).
- **Daily gain.** Four changeovers a day save 4 × 65 = 260 minutes, 4 hours 20 minutes of press time, which can go to production or to smaller batches.
- **The work is not gone.** 41 minutes of external work remain; someone must do them before and after each stop, so plan who does it.
- **Next round.** Step 4 (10 min) and step 5 (8 min) are now 58% of the stopped time; a mold cart that slides molds in and out would attack both.
- **Measure the first good part.** Count the changeover until a part passes inspection, not until the press starts cycling; otherwise trial shots hide in production time.

## Common mistakes

- **Starting with expensive hardware.** Separating internal from external work costs almost nothing and often halves the time.
- **Stopping the clock at restart.** The changeover ends with the first good part.
- **No standard afterwards.** Without a checklist and training, the old habits return within weeks.
- **Improving one shift's method only.** Every crew must use the new method, or the average barely moves.
- **Spending the saved time on nothing.** Plan whether the gain goes to output or to smaller batches.

## Check yourself

1. Is preheating the mold internal or external work? *It can be external, if the mold is preheated beside the press while the press still runs.*
2. A changeover falls from 80 to 30 minutes. What is the reduction? *(80 − 30) / 80 = 62.5%.*
3. When does a changeover end? *When the first good part of the new product is made, not when the machine restarts.*

## Frequently asked questions

### Does SMED mean every changeover must take under ten minutes?

No. The name sets an ambitious goal; any large cut in changeover time is a success. Some heavy changeovers stay longer than ten minutes even after the method.

### Is SMED only for presses and molding machines?

No. It works for any changeover: a filling line changing bottle size, a lab instrument changing methods, an operating room between patients.

### How do I measure the changeover time?

From the last good part of the old product to the first good part of the new one, at normal speed. Film it, so every step can be timed and discussed.

### What should be done with the time saved?

Either run more (if the machine is a bottleneck) or change over more often and run smaller batches, which cuts inventory and lead time.
