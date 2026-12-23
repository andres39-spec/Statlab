---
title: Project handoff: close an improvement project with a checklist
description: How to hand an improvement project over to the process owner: the checklist of controls, documents, training, results and sign-off that keeps the gains, with a worked example.
slug: project-handoff
category: improvement
tools: project.improve.handoff
related: control-plan, dmaic-explained, pilot-plan, lessons-learned, standard-work, spc-implementation-guide
updated: 2026-12-23
---

**A project handoff transfers an improved process from the project team to the person who runs it every day, the process owner, with everything needed to keep the gain: the controls, the updated documents, the trained people, the proof that the results hold, and a signed acceptance.** It closes the Control phase of a [DMAIC](learn:dmaic-explained) project. A handoff checklist lists each item with its owner, status and evidence, so nothing is forgotten when the team disbands.

## In plain words

When an improvement project ends, the team moves on, and the people who run the process every day must keep the gains going. Many improvements slowly fade because nobody wrote down the new way, trained the night shift or kept watching the numbers. The handoff checklist makes sure everything is in place before the team leaves: the new instructions, the training, the checks, the proof that the results have held, and the owner's signature saying they accept the process as it is now. It is like handing over the keys of a house with the manuals, the warranty papers and a walk through how everything works.

## When to use it

- **At the end of the Control phase** of a DMAIC project or the last step of any improvement roadmap.
- **When a process moves to a new owner**, such as from a launch team to production.
- **Before the project's financial benefits are booked**: finance usually wants the handoff signed.

## How it works

A handoff checklist usually covers six groups of items. StatLab's starting list is its own; adapt it to your organization.

| Group | Typical items |
| --- | --- |
| Controls | The [control plan](learn:control-plan) is updated; control charts or other checks run on the floor; reaction plans are written and understood |
| Documents | Work instructions, [standard work](learn:standard-work) and drawings are updated and released; the FMEA reflects the new process |
| People | Everyone who runs the process, on every shift, is trained, with records |
| Results | The measure has held at its new level for an agreed period; the gain is confirmed against the baseline |
| Money | The financial benefits are validated by finance |
| Closure | Open actions have owners and dates; [lessons learned](learn:lessons-learned) are recorded; the process owner and the sponsor sign |

For each item, record the owner, the status (open, in progress, done), the evidence (a document number, a chart, a training record) and the date. The handoff is complete when every item is done, or the owner has accepted a short list of open items with dates.

## How to do it in StatLab

Open the project workspace and choose **Project › Improve and Hand Off › Handoff checklist**. Add the items in order, such as the ones above, each with its owner, a tick when it is done, its date and notes. When the project has an [action plan](learn:action-plan), a new checklist starts with its actions not yet done, each with its owner and due date; otherwise it starts with five empty rows. StatLab counts the **items done** and gives the **share done**. Below the list, the process owner signs: their name, a tick that they accept the process as handed over, the date and comments. The sponsor closes the project at the last phase's tollgate review (**Project › Tollgate review…**), and the storyboard report includes the checklist with the project's final results, so the closing review has everything in one place.

## Example: closing a leak reduction project

The pump line project of the [pilot plan](learn:pilot-plan) rolled out its new torque sequence to all three lines. Six weeks later the team prepares the handoff to the production manager. The checklist has 14 items:

| Item | Status | Evidence |
| --- | --- | --- |
| Control plan updated with the torque audit | Done | CP-114 rev. D |
| Torque audit running twice a shift | Done | Audit sheets, weeks 1 to 6 |
| P chart of leaks set up at the test stand | Done | Chart posted at each line |
| Reaction plan for a leak signal written | Done | RP-114-3 |
| Work instructions released | Done | WI-221 rev. F |
| PFMEA updated | Done | PFMEA-114 rev. 7 |
| Operators trained | Open | 22 of 24 trained; 2 on leave, due back next week |
| Torque tool calibration in the schedule | Done | Calibration system entries |
| Leak rate held for 30 days | Done | 0.62% over 19,400 pumps |
| Gain confirmed against the baseline | Done | 2 proportions test in the project |
| Financial benefits validated | Done | Finance memo, 148,000 a year |
| Open actions transferred | Open | Torque tool upgrade on line 3, owner and date set |
| Lessons learned recorded | Done | In the project file |
| Sponsor's closing tollgate review | Pending | After the two open items and the process owner's sign-off |

```formula
items done = 11 of 14, 78.6%; open = 2; closing review pending = 1
```

## How to read the results

### In plain words

The new way of tightening the covers has kept the leak rate down for a month, at about 6 pumps in every thousand against 24 before, and finance has confirmed the yearly savings. Nearly everything the production manager needs is in place: the new instructions, the checks, the reaction plan and the updated risk analysis. Two things are still open: two operators who were away must be trained next week, and an upgrade of one torque tool has a named owner and a date. Once those two are done, the production manager and the sponsor sign and the project closes.

### The details

- **Results held.** 0.62% over 19,400 pumps in 30 days is close to the pilot's 0.59% and far below the 2.4% baseline; the P chart shows no signal since the rollout.
- **Open items.** The checklist allows closure with open items only if the owner accepts them with dates; training of every operator is usually a condition, so sign-off waits.
- **Evidence.** Each item points to a document or record, so an auditor or a later team can check it.
- **After closure.** The process owner reviews the P chart weekly; a signal triggers the reaction plan, not a new project.

## Common mistakes

- **Handing off a pilot.** The process must run in its final form, on all shifts, before handoff.
- **No proof that the gain holds.** A week of good data after rollout is not enough; agree a period in advance.
- **Training only the day shift.** Every person who runs the process must be trained.
- **Controls only on paper.** Walk the floor and see the charts and audits in use.
- **The owner not involved until the end.** The process owner should take part in the Improve and Control phases, not just sign.

## Check yourself

1. Who signs the handoff? *The process owner, who accepts the process, and the sponsor, who closes the project.*
2. Can a project close with open items? *Only if the owner accepts each with an owner and a date, and none is a condition for keeping the gain.*
3. Why confirm the gain over a period after rollout? *To show the improvement holds in normal running, not just during the attention of the pilot.*

## Frequently asked questions

### How long should the gain be monitored before handoff?

Long enough to cover normal variation: commonly 30 days or a few thousand units, agreed with the sponsor in the project charter.

### What if the process owner refuses to sign?

Ask which items are not met. A refusal usually points to a gap in training, documents or controls that would have undone the gain later.

### Who keeps the control chart after handoff?

The process owner's team, as part of daily work. The [SPC implementation guide](learn:spc-implementation-guide) covers how to make that routine.

### Is the handoff the same as the Control tollgate?

The handoff is the main evidence for the Control tollgate. The tollgate review also checks the project's goal was met and that lessons learned are recorded.
