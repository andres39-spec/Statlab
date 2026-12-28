---
title: Run a kaizen event: improve a work area in a focused week
description: How to prepare, run and follow up a kaizen event, from the current state to a future state tried on the floor, with an assembly cell rebalanced to takt.
slug: kaizen-event
category: improvement
tools:
related: value-stream-map, process-map, action-plan, pdca-cycle, oee-calculator, a3-report
updated: 2026-12-23
---

**A kaizen event is a short, intensive improvement effort, usually three to five days, in which a cross-functional team studies one work area, designs a better way of working, tries it on the floor during the event, and leaves with the change in place and a short list of open actions.** It is also called a kaizen blitz or rapid improvement event; "kaizen" is Japanese for "change for the better", used here as a plain description. The event itself is only the middle of the work: the preparation in the weeks before and the follow-up in the 30 days after decide whether the gains last.

## In plain words

A kaizen event gathers a small team in one work area for a few days, with no other duties, to make the work there better. They watch how it is done today and time it, decide how it should be done, move tables and change the method right there, and try the new way before the week is over. What cannot be finished goes on a list with names and dates. It is like a weekend spent reorganizing a kitchen with the whole family: you see the problems together, you fix most of them on the spot, and you write down what still needs a new shelf.

## When to use it

- The problem is local to one area and its causes are mostly visible: walking, waiting, layout, imbalance, long changeovers.
- The team can change things physically during the event.
- A value stream map has pointed to this area as the place to work.
- Not for problems whose cause is unknown and hidden in variation: those need a [DMAIC](learn:dmaic-explained) project.

## The four phases

| Phase | What happens | Usual tools |
| --- | --- | --- |
| Prepare (2 to 4 weeks before) | Choose the area, set the scope and targets, pick the team, collect data | Charter, project plan |
| Current state (days 1 and 2) | Observe and time the work, count waste | [Value stream map](learn:value-stream-map), [process map](learn:process-map), line balancing, 5S audit |
| Future state and trial (days 3 and 4) | Design the new way, try it, measure it | Quick changeover, kanban sizing, standard work, impact vs. effort |
| Follow-up (30 days after) | Close the open actions, check the gains hold | [Action plan](learn:action-plan), lessons learned |

On day 5 the team usually presents the results to the managers on the floor.

## Example: rebalancing an assembly cell

A cell assembles electric actuators. **Prepare:** the customer needs **360 actuators per shift**, and the shift has 450 minutes of working time (27,000 seconds), so the **takt time** is 27,000 ÷ 360 = **75 seconds**. The cell has five stations; the charter's target is to meet demand without overtime.

**Current state:** the team times each station ten times and takes the typical time:

| Station | Before (s) | After (s) |
| --- | --- | --- |
| 1. Housing and gears | 48 | 72 |
| 2. Motor | 70 | 74 |
| 3. Wiring and board | 82 | 73 |
| 4. Cover and screws | 55 | 71 |
| 5. Test and label | 35 | (merged into 1 to 4) |
| **Total work** | **290** | **290** |

Station 3 takes 82 s, above takt: the cell can make at most 27,000 ÷ 82 = 329 actuators a shift, 31 short of demand, so it works overtime every day. The other stations wait for it. The work content is 290 s, so the cell needs at least 290 ÷ 75 = 3.87, that is **4 operators**, not 5.

**Future state and trial:** the team moves the board test from station 5 into station 3's fixture, splits the wiring between stations 2 and 3, and spreads the labeling and test steps across the line. With four stations of 71 to 74 s, all below takt, the cell can make 27,000 ÷ 74 = 364 a shift. Balance efficiency rises from 290 ÷ (5 × 75) = 77% to 290 ÷ (4 × 75) = 97%. The fifth operator moves to a kitting role that feeds the cell. The trial on day 4 makes 362 actuators in the shift.

**Follow-up:** six open actions (a new fixture, the standard work sheets, a shelf for kits) go into the action plan with owners; all are closed in 26 days, and output holds at demand without overtime.

## How to run it in StatLab

Start a workspace with **Project › New workspace…** and choose the **kaizen event** roadmap. The four phases appear with their tollgates: scope, team and data ready before the event; the current state seen and measured at the workplace; the future state tried and its results measured; and open actions closed within 30 days. Each suggests its tools: the charter and plan; the value stream map, process map, line balancing and 5S audit; quick changeover, kanban sizing, standard work and impact vs. effort; and the action plan and lessons learned. **Project › Tollgate review…** closes each phase, and **Project › Storyboard report…** gives the presentation for day 5 and the record for the follow-up.

## Common mistakes

- **No preparation.** A team that spends day 1 collecting basic data loses a fifth of the event.
- **Too big a scope.** One cell or one process, not a whole department.
- **Changes on paper only.** The point of the event is to try the new way on the floor.
- **No follow-up.** Without the 30-day review, open actions stay open and the area drifts back.
- **Operators as spectators.** The people who work in the area must be on the team.

## Quick check

1. *450 minutes of working time and a demand of 360 per shift: what is the takt time?* 75 seconds.
2. *290 seconds of work at a takt of 75 seconds: how many operators at least?* 3.87, so 4.
3. *Why does the follow-up phase matter?* It closes the open actions and checks that the gains hold.

## Frequently asked questions

### How long is a kaizen event?

Usually three to five days on the floor, with two to four weeks of preparation and 30 days of follow-up.

### Who should be on the team?

Six to ten people: operators from the area, a supervisor, someone from maintenance and engineering, and one or two people from outside the area who ask fresh questions.

### What is the difference between a kaizen event and continuous improvement?

A kaizen event is a burst of focused effort on one area. Continuous improvement is the everyday habit of small changes. Events work best in a plant that also improves every day, so the gains are kept.
