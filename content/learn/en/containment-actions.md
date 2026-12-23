---
title: Containment actions: protect the customer while you find the cause
description: What containment actions are, how to find and sort every suspect part, how to check that the sort works and when to end containment, with a worked example of cracked brackets.
slug: containment-actions
category: improvement
tools: project.improve.containment
related: 8d-problem-solving, five-whys, control-plan, fmea-explained, pilot-plan, lessons-learned
updated: 2026-12-23
---

**Containment actions are the immediate steps that keep a known problem from reaching, or harming, the customer while the root cause is still being found.** They stop suspect product from shipping, find every place where it might be (in the plant, in transit, at the customer), sort or replace it, and add a temporary check so that new bad parts are caught. Containment is step D3 of [8D problem solving](learn:8d-problem-solving) and an early step in any response to a complaint. It is temporary by design: it costs money every day and ends when a verified permanent fix is in place.

## In plain words

When a customer finds bad parts, the first job is not to find out why; it is to make sure no more bad parts reach anyone while the team works that out. That means stopping shipments, tracking down every box that might hold bad parts, wherever it is, checking each part, and adding an extra check on the line. It is like a food recall: the shop pulls the batch from the shelves first, and the factory investigates afterwards. These steps cost time and money, so they stay only until a proven fix is in place.

## When to use it

- **A customer complaint** or a field failure that more parts may share.
- **An internal escape**: a defect found late, after parts have moved on.
- **A process found out of control or out of specification**, with product made since the last good check.
- **Before root cause analysis**, never instead of it.

## How it works

1. **Stop the flow.** Hold shipments of the affected part numbers.
2. **Define the suspect population**: which dates, lots, shifts, machines or material batches could be affected, from the last known good point onward. When in doubt, include more.
3. **Find every location**: finished goods, work in process, rework, in transit, at the customer's receiving and on the customer's line, service stock.
4. **Quarantine** what is found: tagged, separated, counted.
5. **Sort or replace**: inspect 100% with a method that finds the defect, or replace the parts with known good ones.
6. **Check the sort works**: re-inspect a sample of sorted good parts by a second person or method; known bad parts planted in the batch should be caught.
7. **Add a temporary check** on the line (an extra inspection, a firewall before shipping) so new defects are caught while the cause is found.
8. **Mark the clean point**: the first lot shipped after containment, labelled so the customer can tell old stock from new.
9. **End containment** only when the permanent corrective action is verified, and record what it cost.

## How to do it in StatLab

Open the project workspace and choose **Project › Improve and Hand Off › Containment actions**. Describe the suspect product (which parts, lots or dates may be affected, and why those) and tick whether the customer has been informed. Then add one row per action: what was done, where (at the customer, in transit, in stock, on the line), the quantity checked, the quantity found bad, the owner, the date and a tick once the action is verified. StatLab works out each row's **share bad** and, under the table, the parts checked and found bad in all, the overall share bad and how many actions are verified, so the team can see where the bad parts concentrate. Put it in the first phase of an 8D roadmap, or in Define or Measure of a DMAIC project that starts from a complaint.

## Example: cracked mounting brackets

A customer finds cracks in 3 of 200 mounting brackets at its receiving inspection. The supplier stops shipments the same day. The cracks trace to a forming die, and every lot formed since the die's last inspection, 11 days earlier, is suspect. The team finds the brackets in four places and sorts them all with a dye penetrant check:

| Location | Suspect parts | Cracked | Reject rate |
| --- | --- | --- | --- |
| Finished goods in the warehouse | 3,000 | 18 | 0.60% |
| Work in process | 1,200 | 7 | 0.58% |
| In transit | 600 | 3 | 0.50% |
| At the customer | 2,000 | 6 | 0.30% |
| **Total** | **6,800** | **34** | **0.50%** |

```formula
overall reject rate = 34 / 6,800 = 0.50%
```

To check the sort, a second inspector re-checks 500 brackets that passed, chosen across all four locations, and finds no cracks. Ten brackets with known cracks are mixed into a batch, and the sorters find all ten. A temporary dye penetrant check of every bracket is added after forming. The first shipment after the sort carries a green dot on each box, the clean point.

## How to read the results

### In plain words

About one bracket in every 200 that might have been affected was cracked, 34 out of 6,800, and all of them were found and kept away from the customer's line. A second check of 500 sorted brackets found no cracks that had been missed, and the sorters caught all ten cracked test pieces, so the sorting can be trusted. Until the forming die is repaired and the repair is proven, every bracket is checked after forming and every box shipped carries a green dot, so the customer can tell new stock from old.

### The details

- **Spread.** The reject rates by location (0.30% to 0.60%) are similar; the defect is spread through the whole suspect period rather than concentrated in one lot, which fits a die that cracks a part now and then.
- **Sort effectiveness.** Finding all ten planted defects shows the method can find cracks; zero cracks in 500 re-checked parts shows the sorters were not missing them often. Both checks are needed: the first tests the method, the second the people using it.
- **Cost.** Sorting 6,800 parts, the temporary check and the freight for replacements are recorded, since they are part of the cost of the problem and of the project's case.
- **Exit.** Containment ends when the die repair is verified (for example, a [pilot](learn:pilot-plan) run with no cracks in a large sample) and the [control plan](learn:control-plan) is updated.

## Common mistakes

- **A suspect population that is too small.** Start from the last known good point, not from the first complaint.
- **Forgetting locations.** Parts in transit, at a warehouse, in service stock or at a second customer are often missed.
- **Sorting with a method that does not find the defect.** Visual inspection does not find a hairline crack.
- **Containment that becomes permanent.** A 100% inspection "for now" can last for years if no one owns the permanent fix.
- **No clean point.** Without a mark, the customer cannot tell sorted stock from new production.

## Check yourself

1. What is the difference between containment and corrective action? *Containment protects the customer now; corrective action removes the cause so the problem does not return.*
2. Why plant known defects in a sorted batch? *To prove the sorting method and people can find the defect.*
3. When should containment end? *When the permanent fix is verified to work, not when complaints stop.*

## Frequently asked questions

### How fast should containment start?

Within hours of the complaint. Many customers expect containment to be in place within 24 hours.

### Is 100% inspection a containment action?

It is the most common one, as a temporary step. It is not a permanent fix: inspection finds defects but does not stop them being made.

### What is a clean point?

The first lot or shipment known to be free of the defect, marked so everyone can tell it from suspect stock.

### Should containment appear in the FMEA?

The temporary checks do not, but the escape should prompt a review of the [FMEA](learn:fmea-explained): why was this failure mode missed or rated low, and which control will prevent it in future?
