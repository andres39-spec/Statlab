---
title: QFD explained: from customer wishes to design targets
description: How quality function deployment works: the voice of the customer, the house of quality and its priorities, deploying targets, and a worked lid example.
slug: qfd-explained
category: improvement
tools:
related: voice-of-the-customer, ctq-tree, dmadv, cdov, action-plan
updated: 2026-12-23
---

**Quality function deployment (QFD) is a method for carrying what customers want, in their words, through to the design requirements, the part characteristics and the process settings that deliver it.** Its best-known tool is the **house of quality**: a matrix that relates each customer need (the rows, with their importance) to each design requirement (the columns), scores how strongly each requirement delivers each need, and adds the scores up to show which requirements matter most. QFD sits at the start of design roadmaps such as [DMADV](learn:dmadv) and [CDOV](learn:cdov), and can also run as a roadmap of its own.

## In plain words

Customers say what they want in everyday words: "easy to open", "doesn't leak". Engineers work with things they can set and measure: how tight the lid closes, how much the seal is squeezed. QFD connects the two. The team lists what customers want and how much each wish matters, lists what the design can control, and marks how strongly each design feature helps each wish. Adding it up shows which features deserve the most attention and the tightest targets. It is like planning a trip with a family: everyone's wishes, weighed by how much they care, decide which hotel features matter most.

## The three phases in StatLab's QFD roadmap

| Phase | Purpose | Tools | Tollgate |
| --- | --- | --- | --- |
| Voice of the customer | Gather needs in the customers' words and rank them | [Voice of the customer](learn:voice-of-the-customer), Kano analysis | The customers' needs, ranked |
| House of quality | Relate needs to design requirements and rank the requirements | House of quality | Design requirements ranked by what they deliver |
| Deploy | Set targets and owners for the requirements that matter most | [CTQ tree](learn:ctq-tree), [action plan](learn:action-plan) | Targets for the requirements that matter most |

Larger programs continue the deployment through further houses: design requirements to part characteristics, part characteristics to process settings, and process settings to production controls.

## How the house of quality works

1. **The rows are the needs,** each with an importance from 1 to 5 (from the VOC or a survey).
2. **The columns are design requirements:** measurable characteristics the design can set.
3. **Each cell scores the relationship:** 9 strong, 3 moderate, 1 weak, blank for none.
4. **Each column's priority** is the sum of the importance times the score down the column.
5. **The roof** (an optional triangle on top) marks requirements that help or hurt each other.
6. **The basement** holds the targets, and often a comparison with competitors' products.

```formula
priority(requirement) = Σ over the needs of importance(need) × score(need, requirement)
```

## Example: an insulated jar lid

The team designing a lid for an insulated food jar ([DMADV](learn:dmadv) example) builds a small house of quality:

| Need (importance) | Opening torque | Seal compression | Lid mass |
| --- | --- | --- | --- |
| Easy to open (5) | 9 | 3 | |
| Doesn't leak (4) | 3 | 9 | |
| Light to carry (2) | | | 9 |
| Keeps food hot (3) | | 3 | 1 |
| **Priority** | **57** | **60** | **21** |
| **Share** | 41.3% | 43.5% | 15.2% |

Seal compression: 5 × 3 + 4 × 9 + 3 × 3 = 15 + 36 + 9 = 60. Opening torque: 5 × 9 + 4 × 3 = 57. Lid mass: 2 × 9 + 3 × 1 = 21. The three add up to 138.

Seal compression and opening torque carry 85% of the priority between them, and the roof shows they pull against each other: squeezing the seal harder stops leaks but makes the lid harder to open. The deploy phase sets targets for both (compression 20 to 30%, torque 1.0 to 2.0 N·m), gives each an owner in the action plan, and asks for a designed experiment to find a seal and thread that meet both at once.

## How to run it in StatLab

Start a workspace with **Project › New workspace…** and choose **QFD**. The three phases appear with their tollgates. Add the voice of the customer and a Kano analysis in the first, the house of quality (**Project › Decisions › House of quality…**) in the second, and the CTQ tree and action plan in the third. The house of quality works out each requirement's priority from the importances and scores. Close each phase with **Project › Tollgate review…**, and export the deployment with **Project › Storyboard report…**.

## Common mistakes

- **Needs in the team's words.** The rows should be what customers said, not what engineers assume.
- **Requirements that are solutions.** "Use a silicone seal" is a design choice; "seal compression" is a requirement.
- **Too big a house.** Thirty needs by forty requirements takes weeks and hides the message. Keep the important few.
- **Scoring everything.** A house full of 3s ranks nothing. Most cells should be blank.
- **Stopping at the house.** The point is to deploy targets and actions for the top requirements.

## Quick check

1. *Importances 5 and 4, scores 9 and 3 in a column. What is its priority?* 45 + 12 = 57.
2. *What does the roof of the house show?* Requirements that help or work against each other.
3. *Which phase sets the targets and owners?* Deploy.

## Frequently asked questions

### Is QFD only for products?

No. Services use it too: the needs of a patient or a customer can be deployed to the features of a service and the steps of the process that delivers it.

### How does Kano analysis fit in?

Kano analysis sorts needs into basic ones (expected, noticed only when missing), performance ones (more is better) and delighters (unexpected). It helps set the importances and decide which needs to exceed.

### What is the difference between QFD and a CTQ tree?

A [CTQ tree](learn:ctq-tree) breaks one need into its measurable requirements. QFD relates many needs to many requirements at once and ranks the requirements by how much they deliver.
