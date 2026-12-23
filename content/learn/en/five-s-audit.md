---
title: 5S audit: score sort, set in order, shine, standardize, sustain
description: How a 5S audit scores a work area on sort, set in order, shine, standardize and sustain, with StatLab's own fixed audit questions, a worked example and how to turn the score into actions.
slug: five-s-audit
category: improvement
tools: project.lean.five-s
related: standard-work, smed-quick-changeover, pdca-cycle, kanban-sizing, control-plan
updated: 2026-12-23
---

**A 5S audit scores how well a work area keeps the five practices of workplace organization: Sort, Set in order, Shine, Standardize and Sustain.** An auditor walks the area with a short list of questions for each S, scores each question, and adds the scores into a total and a score for each S. Repeated every few weeks, the audit shows whether the area is improving or slipping, and the low-scoring questions become the next actions. The audit is not a goal in itself: an organized area makes problems visible and saves the time spent searching.

## In plain words

A tidy, organized workplace is safer and faster: tools are where they belong, nothing unneeded is in the way, and anything wrong, such as a leak or a missing part, is easy to spot. The five practices are to keep only what is needed, give everything a marked place, keep it clean, write down how it should look, and keep doing all this every day. An audit is a regular walk around the area with a short list of questions, giving each a score, so that the team can see whether things are getting better or slipping back. It is like a monthly check of a kitchen: a score now and then keeps the habits alive.

## When to use it

- **After a 5S event**, to keep the gains from fading.
- **Regularly in every area**, such as monthly, with a rotating auditor.
- **Before SMED or standard work**, since a quick changeover needs tools in fixed places.
- **As a Control phase check** that a new layout or visual standard is still followed.

## How it works

1. **Use a fixed set of questions.** Four for each S, each observable on a walk, so that one audit can be compared with the next. StatLab's twenty questions (below) are its own, written for this tool.
2. **Score each question** on one scale: 0 not at all, 1 a little, 2 partly, 3 mostly, 4 fully and every time.
3. **Add the scores** for each S and for the whole audit, and give each as a share of the largest possible.
4. **Record the findings** with photos, and turn each low score into an action with an owner.
5. **Repeat** on a fixed schedule, and chart the scores over time.

StatLab's questions, scored 0 to 4:

| S | Questions |
| --- | --- |
| Sort | Only what the current work needs is in the area. Items nobody needs are tagged and taken to a holding place with a date to decide. Aisles, benches and floors hold nothing that does not belong there. Nothing broken or out of date is kept in drawers, cabinets or racks. |
| Set in order | Every tool and material has a marked place, and it is in it. Labels tell anyone what goes where and how many. What is used most is kept closest to where it is used. Anything missing shows at a glance, as an empty outline or a gap. |
| Shine | Floors, machines and benches are clean. Where dirt, leaks and chips come from is known and being dealt with. Cleaning doubles as inspection: loose, worn or damaged parts get reported. Cleaning supplies are at hand and in their place. |
| Standardize | The first three S are written as simple routines: who does what, and when. Colors, labels and floor markings follow the same rules across the area. A photo or checklist shows how the area looks when it is right. Anything out of place is easy to spot because the normal state is defined. |
| Sustain | Audits like this one are held on schedule and their results posted. The actions from the last audit are done or under way. People keep the routines without being reminded. Leaders walk the area and talk about what they see. |

## How to do it in StatLab

Open the project workspace and choose **Project › Lean › 5S audit**. Enter the area, the auditor and the date, then score each of the twenty questions above from 0 to 4. The questions are fixed, four for each S, so every audit asks the same and the scores compare; write what a question means for this area, and the evidence, in the phase's notes or the action plan. StatLab gives each S's score as its points over the largest possible for the questions answered, and the **overall** score as the total points over the largest possible, both in percent; a question left blank is left out. Earlier audits go in the **Earlier audits** table with their date, auditor and each S's percent, and the drawing shows a bar for each S for this audit and the earlier ones (the last five), so the weakest practice and the trend stand out. For the next audit, add another 5S audit to the workspace: it starts with this audit's area and its scores as one more earlier audit, ready to be scored again.

## Example: a maintenance workshop

A maintenance workshop is audited with the twenty questions above, scored 0 to 4, so each S can score up to 16 and the total up to 80. The first audit, and the audit three months later:

| S | First audit | Three months later |
| --- | --- | --- |
| Sort | 12 | 15 |
| Set in order | 9 | 14 |
| Shine | 13 | 14 |
| Standardize | 6 | 12 |
| Sustain | 5 | 11 |
| **Total (of 80)** | **45 (56.3%)** | **66 (82.5%)** |

StatLab gives each S as a percent of its 16 points: 75%, 56.3%, 81.3%, 37.5% and 31.3% at the first audit, 93.8%, 87.5%, 87.5%, 75% and 68.8% three months later, with an overall score of 56.3% and then 82.5%.

```formula
first: 12 + 9 + 13 + 6 + 5 = 45, 45 / 80 = 56.3%
later: 15 + 14 + 14 + 12 + 11 = 66, 66 / 80 = 82.5%
```

```chart
{"type": "lines", "title": "5S scores of the workshop, first audit and three months later", "x": ["Sort", "Set in order", "Shine", "Standardize", "Sustain"], "series": [{"name": "First audit", "y": [12, 9, 13, 6, 5]}, {"name": "Three months later", "y": [15, 14, 14, 12, 11]}], "yLabel": "Score (of 16)"}
```

## How to read the results

### In plain words

At the first visit the workshop was fairly clean and had cleared out most unneeded items, but little was written down and the habits were not yet kept up. Three months later the score has risen from 45 to 66 out of 80. The biggest gains are in giving every tool a marked place and in writing down how the area should look. Keeping it up is still the weakest of the five, so the next step is to post the score on the workshop board and close every action from this audit before the next one.

### The details

- **Profile.** The first audit is typical of an area after a cleanup: Sort and Shine high, Standardize and Sustain low. Without the last two, the first three usually fade within months.
- **Gains.** Set in order rose by 5 and Standardize by 6, the largest gains; Shine by 1, since it was already good.
- **Comparing audits.** Scores move with the auditor as well as the area. Rotate auditors, but calibrate them on the same area now and then, and keep photos as evidence for each score.
- **From score to action.** Each question scored 0 or 1 becomes an action in the project's action plan, with an owner and a date.

## Common mistakes

- **Auditing to blame.** If the audit becomes a grade for the team, people tidy for the audit and nowhere else.
- **Scoring from opinion.** "The area looks clean" invites argument. "Where dirt, leaks and chips come from is known and being dealt with" can be checked.
- **Treating 5S as cleaning.** Cleaning is one S; the value is in standards and habits.
- **Score without actions.** An audit that changes nothing is a ritual.
- **Scoring without looking.** Each question is scored on what the auditor sees on the walk that day, with a photo or a note as evidence, not on what people say is usually done.

## Check yourself

1. Which two S's usually lag after a 5S event? *Standardize and Sustain.*
2. A 20-question audit scored 0 to 4 totals 52. What share is that? *52 / 80 = 65%.*
3. What should happen to a question scored 0? *It becomes an action with an owner and a date.*

## Frequently asked questions

### What do the five S's stand for in Japanese?

Seiri (sort), seiton (set in order), seiso (shine), seiketsu (standardize) and shitsuke (sustain).

### Is 6S different?

Many plants add Safety as a sixth S. Safety can also be spread through the other five, as clear aisles are under Sort here and cleaning that reports damaged parts under Shine.

### How often should an area be audited?

Monthly is common, weekly during the first weeks after an event. Short, frequent audits work better than long, rare ones.

### Who should do the audit?

Someone from outside the area, with a person from the area alongside, so the auditor sees with fresh eyes and the team learns what was seen.
