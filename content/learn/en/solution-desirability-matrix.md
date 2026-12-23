---
title: Solution desirability matrix: score and rank improvement ideas
description: How a solution desirability matrix scores candidate solutions on weighted criteria such as effect, cost, time and risk, with a worked example and its weighted totals checked.
slug: solution-desirability-matrix
category: improvement
tools: project.decisions.desirability
related: pugh-matrix, impact-effort-matrix, dmaic-explained, pilot-plan, fmea-explained
updated: 2026-12-23
---

**A solution desirability matrix ranks candidate solutions by scoring each one on a few weighted criteria and adding the weighted scores.** Typical criteria are how much the solution reduces the problem, its cost, the time to put it in place and its risk. Teams use it in the Improve phase of [DMAIC](learn:dmaic-explained), once root causes are confirmed and several solutions have been proposed, to choose which to pilot first and to show the sponsor why.

## In plain words

After a team has found why a problem happens, there are usually several ways to fix it, and they cannot all be done at once. The matrix gives each idea a score from 1 to 5 on a few questions, such as how much it would help, how cheap it is, how fast it can be done and how safe it is to try, and some questions count more than others. Adding up the scores puts the ideas in order. It is like choosing a holiday by rating each place on price, weather and travel time, with price counting most because money is tight.

## When to use it

- **Several solutions for confirmed causes**, more than the team can carry out at once.
- **When the criteria can be scored**, at least roughly, on a scale.
- **To explain a choice** to a sponsor or a tollgate review: the matrix shows what was weighed and how.
- **After a [Pugh matrix](learn:pugh-matrix)** has narrowed rough concepts to a few real options, or instead of it when the options are already well understood.

## How it works

1. **List the solutions**, each tied to the root cause it addresses.
2. **Choose the criteria.** Four to six is enough: effect on the problem, cost, time to implement, risk or ease, and anything the business cares about, such as safety or customer approval.
3. **Weight the criteria**, for example from 1 to 5, before anyone scores a solution, so that the weights are not tuned to favor one.
4. **Score each solution on each criterion** on one scale, such as 1 (poor) to 5 (excellent). Make every scale point the same way: a high score is always good, so a cheap solution scores 5 on cost and a risky one scores 1 on risk.
5. **Multiply and add**: each score by its criterion's weight, summed over the criteria. Divide by the largest possible total to get a percentage if you like.
6. **Choose and plan.** The top solutions go to a [pilot plan](learn:pilot-plan); a solution with a very low score on one criterion, such as safety, may be ruled out whatever its total.

```formula
total = Σ weight × score
largest possible = 5 × Σ weights
```

## How to do it in StatLab

Open the project workspace and choose **Project › Decisions › Solution desirability matrix**. Enter the criteria with their weights, then one row for each solution with its scores; StatLab works out each weighted total and its share of the largest possible, and draws the solutions as bars in order. The matrix belongs to the Improve phase, next to the analyses that confirmed the causes.

## Example: paint runs on steel cabinets

A paint line has runs (drips) on 4.2% of cabinets. The analysis confirmed two causes: paint too thin on hot afternoons, and parts hung so that paint collects on the lower edges. The team proposes four solutions and agrees on four criteria and their weights:

| Solution | Effect (weight 5) | Cost (weight 3) | Time (weight 2) | Risk (weight 4) | Total | Share of the largest |
| --- | --- | --- | --- | --- | --- | --- |
| S1: control paint viscosity with a temperature-compensated mixer setting | 4 | 5 | 5 | 4 | 61 | 87% |
| S2: buy new spray guns | 5 | 2 | 3 | 3 | 49 | 70% |
| S3: train painters to spray lighter coats | 2 | 4 | 4 | 5 | 50 | 71% |
| S4: hang fixture that tilts cabinets | 4 | 3 | 3 | 4 | 51 | 73% |

```formula
S1 = 5 × 4 + 3 × 5 + 2 × 5 + 4 × 4 = 20 + 15 + 10 + 16 = 61
S2 = 5 × 5 + 3 × 2 + 2 × 3 + 4 × 3 = 25 + 6 + 6 + 12 = 49
S3 = 5 × 2 + 3 × 4 + 2 × 4 + 4 × 5 = 10 + 12 + 8 + 20 = 50
S4 = 5 × 4 + 3 × 3 + 2 × 3 + 4 × 4 = 20 + 9 + 6 + 16 = 51
largest possible = 5 × (5 + 3 + 2 + 4) = 70
```

```chart
{"type": "bar", "title": "Weighted totals of the four solutions, out of 70", "categories": ["S1: viscosity control", "S4: tilting fixture", "S3: training", "S2: new spray guns"], "values": [61, 51, 50, 49], "yLabel": "Weighted total"}
```

## How to read the results

### In plain words

Controlling how thick the paint is comes out well ahead, with 61 points out of 70: it should help a lot, costs little, can be done quickly and carries little risk. The other three ideas are close to each other, around 50 points, so the order among them is not worth arguing about. The team should try the paint control first, and then the tilting fixture, which deals with the second cause.

### The details

- **Gaps between totals.** S1 leads the next solution by 10 points, more than the change one score would make (a change of 1 on effect moves a total by 5). S4, S3 and S2 lie within 2 points, less than one step on any criterion, so treat them as tied.
- **Causes covered.** S1 addresses the thin paint; S4 the hanging. Choosing by total alone could leave one cause untouched, so the team plans S1 and S4 together.
- **Sensitivity.** With equal weights the totals become 18, 13, 15 and 14 out of 20: S1 still leads, so the choice does not depend on the weights.
- **Next step.** A [pilot plan](learn:pilot-plan) tests S1 and S4 for two weeks against the 4.2% baseline.

## Common mistakes

- **Mixed directions.** If a high cost scores 5, expensive solutions win. Make every criterion point the same way.
- **Weights chosen after scoring.** That turns the matrix into a justification for a choice already made.
- **False precision.** Totals that differ by a point or two are a tie; decide those on other grounds.
- **Solutions without causes.** A solution that does not address a confirmed cause should not be on the list.
- **Ignoring a knockout.** A solution that fails on safety or a customer requirement is out, whatever its total.

## Check yourself

1. Why must a cheap solution score high on cost? *So that every criterion points the same way and a higher total always means a better solution.*
2. S3 and S4 differ by one point. Which should go first? *They are tied; choose on other grounds, such as which cause each addresses.*
3. What is the largest possible total with weights 5, 3, 2 and 4 on a 1 to 5 scale? *5 × 14 = 70.*

## Frequently asked questions

### How is this different from a Pugh matrix?

A [Pugh matrix](learn:pugh-matrix) compares concepts with a reference as better, same or worse. A desirability matrix scores each solution on a numeric scale and adds weighted scores. The Pugh matrix suits rough concepts; the desirability matrix suits solutions that are already well defined.

### What scale should I use?

1 to 5 is easy to agree on. Some teams use 1, 3 and 9 to spread the strong options apart. Whatever you choose, use one scale for every criterion.

### Can I combine it with an impact and effort chart?

Yes. An [impact vs. effort matrix](learn:impact-effort-matrix) is a quick visual sort of many ideas; the desirability matrix then ranks the few that survive.

### Who sets the weights?

The sponsor and the team together, before scoring. Record them with the matrix so the tollgate review can see them.
