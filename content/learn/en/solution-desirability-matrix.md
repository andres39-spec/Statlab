---
title: Solution desirability matrix: score and rank improvement ideas
description: How a solution desirability matrix scores candidate solutions on weighted criteria such as impact, cost, time and risk and ranks them by one desirability from 0 to 100, with a worked example checked.
slug: solution-desirability-matrix
category: improvement
tools: project.decisions.desirability
related: pugh-matrix, impact-effort-matrix, dmaic-explained, pilot-plan, fmea-explained
updated: 2026-12-23
---

**A solution desirability matrix ranks candidate solutions by scoring each one on a few weighted criteria and combining the scores into one desirability.** Typical criteria are how much the solution reduces the problem, its cost, the time to put it in place and its risk. Teams use it in the Improve phase of [DMAIC](learn:dmaic-explained), once root causes are confirmed and several solutions have been proposed, to choose which to pilot first and to show the sponsor why.

## In plain words

After a team has found why a problem happens, there are usually several ways to fix it, and they cannot all be done at once. The matrix gives each idea a score from 1 to 5 on a few questions, such as how much it would help, how much it would cost, how long it would take and how risky it is to try, and some questions count more than others. Putting the scores together, each counted as much as its question matters, puts the ideas in order. It is like choosing a holiday by rating each place on price, weather and travel time, with price counting most because money is tight.

## When to use it

- **Several solutions for confirmed causes**, more than the team can carry out at once.
- **When the criteria can be scored**, at least roughly, on a scale.
- **To explain a choice** to a sponsor or a tollgate review: the matrix shows what was weighed and how.
- **After a [Pugh matrix](learn:pugh-matrix)** has narrowed rough concepts to a few real options, or instead of it when the options are already well understood.

## How it works

1. **List the solutions**, each tied to the root cause it addresses.
2. **Choose the criteria.** Four to six is enough: impact on the problem, cost, time to implement, risk, the effort to keep the solution going, and anything the business cares about, such as safety or customer approval.
3. **Weight the criteria**, for example from 1 to 5, before anyone scores a solution, so that the weights are not tuned to favor one.
4. **Score each solution on each criterion** from 1 to 5, and say which way each criterion points. For impact, a higher score is better. For cost, time, risk and the effort to sustain, the score says how much of it the solution brings (5 is the most expensive, the slowest, the riskiest), so a lower score is better.
5. **Turn each score into a desirability** from 0 at the worst end of the scale to 1 at the best end, and average these with the criteria's weights. Times 100, that gives each solution one desirability from 0 to 100, and the solutions rank by it.
6. **Choose and plan.** The top solutions go to a [pilot plan](learn:pilot-plan); a solution with a very poor score on one criterion, such as safety, may be ruled out whatever its desirability.

```formula
d = (score − 1) / 4    when higher is better
d = (5 − score) / 4    when lower is better
desirability = 100 × Σ weight × d / Σ weight
```

## How to do it in StatLab

Open the project workspace and choose **Project › Decisions › Solution desirability matrix**. At the top, each criterion has a weight (blank counts as 1, and 0 leaves it out) and a direction: impact starts as **Higher is better**, and cost, time to implement, risk and effort to sustain as **Lower is better**, so a high score there means a costly, slow or risky solution. Up to three criteria of your own count once they are named, higher is better unless you change it. Then add one row for each solution with its scores from 1 to 5; a score left blank, or outside 1 to 5, leaves that criterion out of that solution's average. StatLab works out each solution's **weighted desirability**, 0 to 100, by the formula above, and its **rank**, 1 for the most desirable, ties sharing the better rank. The matrix is a table, with no drawing. When the project already has a [Pugh matrix](learn:pugh-matrix), a new desirability matrix starts with its concepts as the solutions. The matrix belongs to the Improve phase, next to the analyses that confirmed the causes.

## Example: paint runs on steel cabinets

A paint line has runs (drips) on 4.2% of cabinets. The analysis confirmed two causes: paint too thin on hot afternoons, and parts hung so that paint collects on the lower edges. The team proposes four solutions and agrees on four criteria with their weights, keeping StatLab's directions: impact higher is better, and cost, time and risk lower is better, each scored as how much of it the solution brings. Effort to sustain is left blank, so it does not count.

| Solution | Impact (weight 5) | Cost (weight 3) | Time to implement (weight 2) | Risk (weight 4) | Weighted desirability | Rank |
| --- | --- | --- | --- | --- | --- | --- |
| S1: control paint viscosity with a temperature-compensated mixer setting | 4 | 1 | 1 | 2 | 83.9 | 1 |
| S2: buy new spray guns | 5 | 4 | 3 | 3 | 62.5 | 4 |
| S3: train painters to spray lighter coats | 2 | 2 | 2 | 1 | 64.3 | 3 |
| S4: hang fixture that tilts cabinets | 4 | 3 | 3 | 2 | 66.1 | 2 |

```formula
S1 = 100 × (5 × 3/4 + 3 × 4/4 + 2 × 4/4 + 4 × 3/4) / 14 = 100 × 11.75 / 14 = 83.9
S2 = 100 × (5 × 4/4 + 3 × 1/4 + 2 × 2/4 + 4 × 2/4) / 14 = 100 × 8.75 / 14 = 62.5
S3 = 100 × (5 × 1/4 + 3 × 3/4 + 2 × 3/4 + 4 × 4/4) / 14 = 100 × 9 / 14 = 64.3
S4 = 100 × (5 × 3/4 + 3 × 2/4 + 2 × 2/4 + 4 × 3/4) / 14 = 100 × 9.25 / 14 = 66.1
```

```chart
{"type": "bar", "title": "Weighted desirability of the four solutions, out of 100", "categories": ["S1: viscosity control", "S4: tilting fixture", "S3: training", "S2: new spray guns"], "values": [83.9, 66.1, 64.3, 62.5], "yLabel": "Weighted desirability"}
```

## How to read the results

### In plain words

Controlling how thick the paint is comes out well ahead, at about 84 out of 100: it should help a lot, costs little, can be done quickly and carries little risk. The other three ideas are close to each other, between about 62 and 66, so the order among them is not worth arguing about. The team should try the paint control first, and then the tilting fixture, which deals with the second cause.

### The details

- **Gaps between solutions.** One step of the scale on impact moves a desirability by 100 × 5 × 0.25 / 14 = 8.9, and on time, the lightest criterion, by 3.6. S1 leads S4 by 17.9, two steps on impact. S4, S3 and S2 lie within 3.6 of each other, no more than one step on the lightest criterion, so treat them as tied.
- **Causes covered.** S1 addresses the thin paint; S4 the hanging. Choosing by rank alone could leave one cause untouched, so the team plans S1 and S4 together.
- **Sensitivity.** With equal weights the desirabilities become 87.5, 56.3, 68.8 and 62.5: S1 still leads, so the choice does not depend on the weights.
- **Next step.** A [pilot plan](learn:pilot-plan) tests S1 and S4 for two weeks against the 4.2% baseline.

## Common mistakes

- **Wrong directions.** If cost is scored as how much a solution costs but marked higher is better, the expensive solutions win. Check each criterion's direction before scoring.
- **Weights chosen after scoring.** That turns the matrix into a justification for a choice already made.
- **False precision.** Desirabilities a few points apart are a tie; decide those on other grounds.
- **Solutions without causes.** A solution that does not address a confirmed cause should not be on the list.
- **Ignoring a knockout.** A solution that fails on safety or a customer requirement is out, whatever its desirability.

## Quick check

1. Cost is lower is better, and a solution is the cheapest on the list. What should it score on cost? *1: the score says how much it costs, and StatLab turns 1 into the best desirability.*
2. S3 and S4 differ by 1.8. Which should go first? *They are tied; choose on other grounds, such as which cause each addresses.*
3. A solution scores the best end of the scale on every criterion. What is its weighted desirability? *100, whatever the weights; one at the worst end on every criterion scores 0.*

## Frequently asked questions

### How is this different from a Pugh matrix?

A [Pugh matrix](learn:pugh-matrix) compares concepts with a reference as better, same or worse. A desirability matrix scores each solution on a numeric scale and combines the scores with their weights. The Pugh matrix suits rough concepts; the desirability matrix suits solutions that are already well defined.

### What scale should I use?

1 to 5 is easy to agree on, and it is the scale StatLab's matrix takes: a score outside it is left out. Some teams on paper use 1, 3 and 9 to spread the strong options apart. Whatever you choose, use one scale for every criterion.

### Can I combine it with an impact and effort chart?

Yes. An [impact vs. effort matrix](learn:impact-effort-matrix) is a quick visual sort of many ideas; the desirability matrix then ranks the few that survive.

### Who sets the weights?

The sponsor and the team together, before scoring. Record them with the matrix so the tollgate review can see them.
