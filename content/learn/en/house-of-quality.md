---
title: House of quality: turn customer needs into design targets
description: How the house of quality links weighted customer needs to measurable design characteristics, with its relationship matrix, roof and targets, and a worked example with its importances checked.
slug: house-of-quality
category: improvement
tools: project.decisions.house-of-quality
related: kano-model, pugh-matrix, sipoc-diagram, fmea-explained, doe-explained
updated: 2026-12-23
---

**The house of quality is the first and best-known matrix of quality function deployment (QFD): it links what customers want to what engineers can measure and control.** Customer needs, each with an importance, form the rows; design characteristics form the columns; the cells say how strongly each characteristic affects each need, usually as 9 (strong), 3 (medium) or 1 (weak). Multiplying and adding gives each characteristic a technical importance, so the team knows which numbers to get right first. A triangular roof shows which characteristics help or hinder each other, and the base holds the target value for each.

## In plain words

Customers say what they want in their own words, "it doesn't leak", "it's easy to squeeze", while engineers work with things they can measure, such as a force in newtons or a size in millimetres. The house of quality is a large table that connects the two. Each customer wish gets a weight for how much it matters, and the team marks how strongly each measurable property affects each wish. Adding it all up shows which properties matter most to the customer, so the design effort goes there first. It is like a translator between the customer's language and the engineer's.

## When to use it

- **Designing a new product or service**, or a major redesign, in the Design phase of DMADV or CDOV.
- **When customer needs conflict**, to see the trade-offs in one place.
- **To set measurable targets** for the characteristics that matter most, before detailed design.
- **To keep the voice of the customer alive** through a long project: later QFD matrices carry the top characteristics down to parts and process settings.

## How it works

1. **Customer needs (the "whats")**, from interviews, complaints and surveys, in the customer's words. Group them, and give each an importance from 1 to 5. A [Kano analysis](learn:kano-model) helps here.
2. **Design characteristics (the "hows")**: measurable properties, each with a unit and a direction (more is better, less is better, or a target).
3. **The relationship matrix**: for each need and characteristic, 9 for a strong effect, 3 medium, 1 weak, blank for none. A row with no strong relationship means a need no characteristic covers; a column that is empty means a characteristic no customer cares about.
4. **Technical importance** of each characteristic: the sum over the needs of the need's importance times the relationship. Its share of the total gives the relative importance.
5. **The roof**: for each pair of characteristics, whether improving one helps (positive) or hurts (negative) the other. Negative pairs are the design trade-offs to solve.
6. **Targets and benchmarks**: a target value for each characteristic, and how your product and competitors' compare on each need and characteristic.

```formula
technical importance of column j = Σ over rows i of importance(i) × relationship(i, j)
relative importance(j) = technical importance(j) / Σ technical importances
```

## How to do it in StatLab

Open the project workspace and choose **Project › Decisions › House of quality**. Name up to eight design requirements, each with its direction (more is better, less is better or hit the target) and its target and unit, and, if you like, two competitors. Then add one row per customer need with its importance from 1 to 5, its relationship to each requirement (0 none, 1 weak, 3 medium or 9 strong), and how customers rate you and each competitor on it. Under the table StatLab works out each requirement's **absolute importance**, Σ importance × relationship over the needs (what the formula above calls technical importance), and its **relative importance**, its share of all the requirements' in percent, and draws the relative importances as bars, so the requirements that carry the most weight stand out. The tool has no roof: write the trade-offs between requirements in the phase's tollgate notes or carry them into the design FMEA.

## Example: a trigger spray bottle

A maker of cleaning chemicals is designing a refillable trigger spray bottle for industrial customers. The team gathered four needs and rated their importance, then chose four measurable characteristics:

| Customer need (importance) | Seal compression force (N) | Trigger pull force (N) | Nozzle orifice diameter (mm) | Drop test height (m) |
| --- | --- | --- | --- | --- |
| Does not leak (5) | 9 | | 1 | 3 |
| Easy to squeeze all day (4) | 3 | 9 | 3 | |
| Even spray pattern (3) | | 3 | 9 | |
| Survives being dropped (4) | 1 | 1 | | 9 |
| **Technical importance** | 61 | 49 | 44 | 51 |
| **Relative importance** | 29.8% | 23.9% | 21.5% | 24.9% |

```formula
seal force = 5 × 9 + 4 × 3 + 3 × 0 + 4 × 1 = 45 + 12 + 0 + 4 = 61
trigger force = 5 × 0 + 4 × 9 + 3 × 3 + 4 × 1 = 0 + 36 + 9 + 4 = 49
orifice = 5 × 1 + 4 × 3 + 3 × 9 + 4 × 0 = 5 + 12 + 27 + 0 = 44
drop height = 5 × 3 + 4 × 0 + 3 × 0 + 4 × 9 = 15 + 0 + 0 + 36 = 51
total = 61 + 49 + 44 + 51 = 205
```

The relative importances add to 100.1% because each is rounded to one decimal.

**The roof.** A tighter seal makes the trigger harder to pull (seal force against trigger force: negative). A smaller orifice gives a finer spray but needs more force (orifice against trigger force: negative). A stronger body for the drop test helps the seal stay tight (drop height with seal force: positive).

**Targets.** Seal force at least 40 N; trigger pull at most 25 N; orifice 0.6 mm; survives a 1.5 m drop onto concrete when full.

```chart
{"type": "bar", "title": "Technical importance of the four design characteristics", "categories": ["Seal force", "Drop height", "Trigger force", "Orifice"], "values": [61, 51, 49, 44], "yLabel": "Technical importance"}
```

## How to read the results

### In plain words

The force that presses the seal matters most, about 30 out of every 100 points, because it is what keeps the bottle from leaking, the customers' top wish. The other three properties matter about equally, each a little over 20 points. The table also shows the hard part of the design: a tighter seal makes the trigger harder to squeeze, and customers want both. The team should work on that trade first, for example with a seal that grips hard but slides easily, and then test bottles against each target.

### The details

- **Ranking.** Seal force leads with 61 of 205 (29.8%); drop height, trigger force and orifice lie between 44 and 51. With so few needs the ranking depends on the importances; check how it changes if "easy to squeeze" is rated 5 instead of 4 (trigger force rises to 58, still second to seal force at 64).
- **Coverage.** Every need has at least one strong (9) relationship, and every characteristic has one, so the matrix has no gap.
- **Trade-offs.** The two negative pairs in the roof both involve trigger force. Solving them by design (a low-friction seal, a trigger with more leverage) beats a compromise in which both targets are missed.
- **Next steps.** The targets for seal and trigger force go into a design FMEA and a [designed experiment](learn:doe-explained) on the seal's geometry and material.

## Common mistakes

- **Needs written as solutions.** "Use a silicone seal" is a how, not a what. Write the need: "does not leak".
- **Too many rows and columns.** A house with thirty needs and forty characteristics is never finished. Start with the ten most important needs.
- **Every cell filled.** If most cells have a relationship, the 9s stop standing out. Mark only real effects.
- **Characteristics that cannot be measured.** "Good quality" has no target; "trigger pull force at most 25 N" does.
- **Building the house alone.** It needs marketing, design, manufacturing and quality in the room.

## Check yourself

1. Why is "use a stainless spring" not a customer need? *Because it is a solution; the need behind it might be "does not rust" or "trigger springs back every time".*
2. A column has no relationship with any need. What does that tell you? *The characteristic matters to no customer need on the list, or a need is missing.*
3. What does a negative mark in the roof mean? *Improving one characteristic makes the other worse, a trade-off the design must solve.*

## Frequently asked questions

### Why 9, 3 and 1 instead of 3, 2 and 1?

The wider gaps let strong relationships dominate the totals, so the top characteristics stand out. Some teams use 5, 3 and 1; use one scale throughout.

### What comes after the house of quality?

In full QFD, the top characteristics become the rows of a second matrix that links them to part characteristics, then to process settings, and then to production controls. Many teams stop after the first house.

### How do I set the importance of each need?

From customers: surveys, interviews or a [Kano analysis](learn:kano-model). Avoid letting the team rate importance from its own view.

### Is this the same as QFD?

The house of quality is the first matrix of QFD and the part most teams use. QFD is the whole method of carrying customer needs through design and production.
