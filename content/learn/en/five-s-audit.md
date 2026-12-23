---
title: 5S audit: score sort, set in order, shine, standardize, sustain
description: How a 5S audit scores a work area on sort, set in order, shine, standardize and sustain, with original audit questions, a worked example and how to turn the score into actions.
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

1. **Choose the questions.** Four to six for each S, written for the area, each observable on a walk. StatLab's starting list (below) is its own, written for this tool; adapt it to the area.
2. **Score each question** on one scale, such as 0 (not done) to 4 (done and kept up, with evidence).
3. **Add the scores** for each S and for the whole audit, and give each as a share of the largest possible.
4. **Record the findings** with photos, and turn each low score into an action with an owner.
5. **Repeat** on a fixed schedule, and chart the totals over time.

StatLab's starting questions, scored 0 to 4:

| S | Questions |
| --- | --- |
| Sort | Only the items needed for today's work are in the area. Unneeded items carry a red tag with a date. Nothing is stored on top of cabinets or under benches without a marked place. The tagged items from the last audit have been dealt with. |
| Set in order | Every tool and material has a marked place with its name or outline. Items are within reach of where they are used. Anyone can tell at a glance if something is missing. Walkways and emergency equipment are marked and clear. |
| Shine | Floors, machines and benches are clean. Leaks, loose guards and damage are tagged and reported. Cleaning tasks have owners and a schedule. Cleaning materials are stored in their own place. |
| Standardize | A photo or drawing shows how the area should look. Labels, colors and marks follow the plant's standard. The cleaning and checking routines are written at the workplace. The last changes to the area are reflected in its standard. |
| Sustain | The previous audit's actions are closed. People in the area can explain the standard. Audits are done on schedule. The area's score is posted where people see it. |

## How to do it in StatLab

Open the project workspace and choose **Project › Lean › 5S audit**. Enter the area, the date and the auditor, then score each question; the tool starts with the list above, and you can edit or add questions. StatLab adds the score of each S and the total, gives each as a share of the largest possible, and draws a bar for each S, so the weakest practice stands out. Keep each audit as its own copy of the tool to compare them over time.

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
- **Vague questions.** "Is the area clean?" invites opinion. "Are leaks tagged and reported?" can be checked.
- **Treating 5S as cleaning.** Cleaning is one S; the value is in standards and habits.
- **Score without actions.** An audit that changes nothing is a ritual.
- **Copying another plant's checklist.** Write questions for this area's work.

## Check yourself

1. Which two S's usually lag after a 5S event? *Standardize and Sustain.*
2. A 20-question audit scored 0 to 4 totals 52. What share is that? *52 / 80 = 65%.*
3. What should happen to a question scored 0? *It becomes an action with an owner and a date.*

## Frequently asked questions

### What do the five S's stand for in Japanese?

Seiri (sort), seiton (set in order), seiso (shine), seiketsu (standardize) and shitsuke (sustain).

### Is 6S different?

Many plants add Safety as a sixth S. Safety questions can also be spread through the other five, as walkways and emergency equipment are here.

### How often should an area be audited?

Monthly is common, weekly during the first weeks after an event. Short, frequent audits work better than long, rare ones.

### Who should do the audit?

Someone from outside the area, with a person from the area alongside, so the auditor sees with fresh eyes and the team learns what was seen.
