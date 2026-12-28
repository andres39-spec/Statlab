---
title: Process certification: is the process ready for production?
description: What process certification is, the seven areas it checks, how readiness is worked out, and a worked example from a molding press after a dominant-cause search.
slug: process-certification
category: improvement
tools: project.risk.process-certification
related: key-settings-lock-plan, dominant-cause-search-explained, pre-control, control-plan, project-handoff, measurement-system-analysis-explained
updated: 2026-12-24
---

**Process certification is a checklist, worked through before production starts or restarts, that confirms everything a process depends on is in place: the management support, the equipment, the materials, the measurement, the method, the environment and the people.** Each item is marked ready, not ready or not applicable, and production may start only when every item that applies is ready. It closes a dominant-cause search, after the key settings are locked, and it suits any new or changed process. Keki and Adi Bhote describe it in *World Class Quality* (2nd ed., 2000) as the step that removes the many small causes of trouble, the "peripheral" ones, that a search for the dominant cause leaves behind.

## In plain words

Before a plane takes off, the pilots go down a checklist: fuel, flaps, doors, instruments. Each item is either done or not, and the plane does not leave until every item is done. Process certification is the same idea for a production line. The team lists what must be true before parts are made for customers: the machine maintained, the key settings locked, the material approved, the measuring tools checked, the instructions posted, the room in order, and the people trained. Each item gets a mark: ready, not ready, or does not apply here. The share of items that are ready shows how close the line is, area by area, and the answer to "may we start?" is yes only when nothing that applies is still missing.

## When to use it

- **At the end of a dominant-cause search**, after the cause is locked, before the process returns to full production.
- **Before a new process or product starts**, or a moved or rebuilt line restarts.
- **After a long stop**, a major repair or a change of supplier.
- **At a project's last tollgate**, as evidence that the process is ready to hand over.

## The areas

| Area | Typical items |
| --- | --- |
| Management | An owner named and signed off; time and budget for maintenance and training |
| Equipment | Preventive maintenance done; key settings locked; spare parts on hand; error-proofing working |
| Materials | Material and supplier approved; storage and handling (drying, shelf life) right |
| Measurement | Gauges calibrated; the measurement system studied and accepted |
| Method | Work instructions and the control plan posted; Pre-Control or a control chart at the station |
| Environment | Temperature, humidity, dust, light and lighting as the process needs them |
| People | Operators trained in the method and the reaction plans; every shift covered |

An item that does not apply to this process (a clean room for a press in an open shop) is marked not applicable and left out of the count; an item no one has marked yet counts as not ready, since no one has confirmed it.

```formula
readiness = items ready / items that apply × 100%
production may start = yes only when readiness = 100%
```

## How to do it in StatLab

Open the project workspace and choose **Project › Risk and Control › Process certification**; in a dominant-cause roadmap it sits in the phase Lock it in, after the key-settings lock plan. Write the process, who certifies it and the date. A new checklist starts with one row for each of the seven areas; add rows as needed, write each item, choose its area, mark it **Ready**, **Not ready** or **Not applicable**, and add a note (who will fix it, by when). StatLab works out the **readiness** overall and for each area, counts the **items not ready** and says whether **production may start**: yes only when every applicable item is ready. The checklist prints in the project's storyboard report.

## Example: a molding press after the fix

After a dominant-cause search on short shots and a key-settings lock plan for the barrel temperature, the hold pressure and the dryer, the team certifies the press before it goes back to three shifts:

| Area | Item | Status |
| --- | --- | --- |
| Management | Process owner named and signed off | Ready |
| Management | Time set aside for weekly maintenance | Ready |
| Equipment | Preventive maintenance done | Ready |
| Equipment | Key settings locked as the lock plan says | Ready |
| Equipment | Backup press qualified | Not applicable |
| Materials | Resin lot approved | Ready |
| Materials | Dryer checked and its alarm tested | Ready |
| Measurement | Cap weight scale calibrated | Ready |
| Measurement | Gauge study on the wall-thickness gauge | Not ready |
| Method | Work instruction posted at the press | Ready |
| Method | Pre-Control chart at the press | Ready |
| Environment | Cooling water temperature logged | Ready |
| Environment | Clean room | Not applicable |
| People | Day shift trained in Pre-Control | Ready |
| People | Night shift trained in Pre-Control | Not ready |

## How to read the results

### In plain words

Of the 15 items, two do not apply to this press, which leaves 13 that matter. Eleven of them are ready, so the press is 84.6% of the way there. Five of the seven areas are complete. Two things stand in the way: no one has yet checked whether the wall-thickness gauge gives the same reading twice on the same cap, and the night shift has not learned the green, yellow and red rules it will run the press by. The answer to "may we start?" is not yet. The team should run the gauge study and train the night shift, then mark both items and look again; if the night shift must run before then, a trained person from the day shift should stay with it.

### The details

- **Items:** 15; **not applicable:** 2; **applicable:** 13; **ready:** 11; **not ready:** 2.
- **Readiness:** 11 / 13 = 84.6%.
- **By area:** management, equipment, materials, method and environment 100%; measurement 50% (1 of 2); people 50% (1 of 2).
- **Production may start:** not yet; every applicable item must be ready.
- **What the gaps mean.** Without a gauge study, a Pre-Control signal on wall thickness could be the gauge rather than the press; without training, the night shift cannot apply the reaction plans the lock plan and Pre-Control rely on.

## Common mistakes

- **Marking items ready without evidence.** Each "ready" should point to a record: a calibration certificate, a training sign-off, a maintenance order.
- **Marking hard items not applicable.** Not applicable means the item does not exist for this process, not that it is inconvenient.
- **Certifying once and never again.** Certify again after a long stop, a move, a new supplier or a major repair.
- **Starting with "nearly ready".** The rule is all applicable items ready; a known gap is a known risk to the customer.
- **A checklist copied from elsewhere.** Start from the areas, but write the items for this process.

## Quick check

1. A checklist has 20 items: 16 ready, 2 not ready and 2 not applicable. What is the readiness? *16 / 18 = 88.9%.*
2. May production start at 95% readiness? *No: production starts only when every applicable item is ready, 100%.*
3. An item no one has marked yet: does it count? *Yes, as not ready, since no one has confirmed it.*

## Frequently asked questions

### How is process certification different from a key-settings lock plan?

The [key-settings lock plan](learn:key-settings-lock-plan) holds the few settings that drive the output. Certification checks the whole process, including that those settings are locked, before production starts.

### Who certifies the process?

The project team with the process owner, who signs off; a quality engineer often leads the walk through the line.

### How is it different from a project handoff?

A [handoff](learn:project-handoff) passes the project's open actions and documents to the process owner. Certification is about the process itself being ready to make good parts.

### Does it replace a production part approval?

No. Customer approval processes have their own requirements; certification is the team's own check that nothing the process needs is missing.
