---
title: Pugh matrix: compare concepts against a datum
description: How a Pugh matrix compares design or solution concepts against a reference, scored better, same or worse on each criterion, with a worked example and the mistakes to avoid.
slug: pugh-matrix
category: improvement
tools: project.decisions.pugh
related: solution-desirability-matrix, impact-effort-matrix, house-of-quality, dmaic-explained, pilot-plan
updated: 2026-12-23
---

**A Pugh matrix compares several concepts with one reference concept, the datum, criterion by criterion.** Each concept is marked better (+), the same (S) or worse (−) than the datum on each criterion, and the marks are counted. It was developed by Stuart Pugh for concept selection in design, and improvement teams use it in the Improve phase to choose among possible solutions. Its strength is that it asks a simple question many times ("better or worse than what we have?") and makes the weak points of each concept visible, so that the best parts of several concepts can be combined.

## In plain words

When a team has several ideas for fixing a problem, it is hard to compare them all at once. A Pugh matrix compares each idea with one reference, usually the way things are done today, on a short list of things that matter: does it work better, the same or worse on cost, on safety, on how long it takes to put in place. Counting the betters and the worses shows which ideas are worth a closer look, and where even the best idea is weak. It is like choosing a new car by comparing each one with the car you drive now, one feature at a time.

## When to use it

- **Choosing among three to eight concepts or solutions**, early, before detailed costing.
- **When the criteria are hard to put in numbers**, so a simple better, same or worse judgment is more honest than a score from 1 to 10.
- **To build a better concept**: the matrix shows which concept is strong where the others are weak, which suggests hybrids.
- **Before a [solution desirability matrix](learn:solution-desirability-matrix)** or a detailed cost study, to narrow the field.

## How it works

1. **List the criteria.** Take them from the customer's requirements (the CTQs of the project), cost, time to implement, risk, safety and maintenance. Six to twelve criteria are usual.
2. **Choose the datum.** The current method, the best-known competitor or the concept the team likes best. The datum scores S on every criterion by definition.
3. **Compare each concept with the datum** on each criterion: + if clearly better, − if clearly worse, S if about the same or if the team cannot tell.
4. **Count** the pluses, minuses and sames for each concept, and the net score (pluses less minuses). With weights, add the weight of each plus and subtract the weight of each minus.
5. **Discuss, do not just add.** Look at the minuses of the strongest concepts: can another concept's strength remove them? Build a hybrid and run the matrix again, often with the winner as the new datum.

## How to do it in StatLab

Open the project workspace and choose **Project › Decisions › Pugh matrix**. Name the datum, usually the current design or the favorite, and up to six concepts to compare with it. Then add one row per criterion with its weight (blank counts as 1) and each concept's mark against the datum: + better, S the same or − worse. The datum is a name, not a column: every mark is already relative to it. Under the table StatLab gives each concept's **number of +**, **number of −**, **sum** (pluses less minuses, the net above) and **weighted sum**, and draws each concept's pluses, its minuses below zero and its weighted sum as bars, so the strongest concept and the weaknesses to fix stand out. A new [solution desirability matrix](learn:solution-desirability-matrix) starts with the concepts as its solutions. Keep it in the Improve phase, where the tollgate asks how the solution was chosen.

## Example: crooked labels on a bottling line

A bottling line puts labels on by hand-fed applicator, and 1.8% of bottles have crooked labels. The team has three concepts and compares them with the current applicator (the datum) on six criteria, with weights from 1 to 5 agreed with the sponsor:

| Criterion | Weight | Datum: current applicator | A: new automatic labeler | B: guide rails and a fixed bottle stop | C: camera check and reject |
| --- | --- | --- | --- | --- | --- |
| Label placement | 5 | S | + | + | S |
| Cost | 3 | S | − | + | − |
| Time to install | 2 | S | − | + | S |
| Changeover between bottle sizes | 3 | S | + | S | S |
| Maintenance | 2 | S | − | S | − |
| Operator safety | 4 | S | S | S | S |
| **Pluses** | | | 2 | 3 | 0 |
| **Minuses** | | | 3 | 0 | 2 |
| **Sames** | | | 1 | 3 | 4 |
| **Net** | | 0 | −1 | +3 | −2 |
| **Weighted net** | | 0 | +1 | +10 | −5 |

The weighted net is the sum of the weights of the pluses less the sum of the weights of the minuses:

```formula
A: (5 + 3) − (3 + 2 + 2) = +1
B: (5 + 3 + 2) − 0 = +10
C: 0 − (3 + 2) = −5
```

## How to read the results

### In plain words

The guide rails with a fixed stop come out clearly ahead: they place labels better than today, cost less, go in quickly, and are no worse on anything. The new automatic labeler would also place labels better and change sizes faster, but it costs more, takes longer to install and needs more upkeep. The camera check only throws away crooked bottles; it does not stop them from being made, so it scores worse. The team should run a short trial of the guide rails and keep the labeler's quick size change in mind if size changes become a problem.

### The details

- **Counts before weights.** Concept B has no minus at all, so it wins with or without weights. When the ranking changes with the weights, the decision depends on the weights, and the team should say so.
- **Hybrids.** A's strength in changeover (a + where B has S) suggests asking whether B's rails can be made adjustable. If so, a hybrid B′ goes into a second round with B as the new datum.
- **Detection versus prevention.** C finds defects; it does not prevent them. A Pugh matrix shows this as no gain on placement, the criterion that matters most.
- **Next step.** Prove the choice with a [pilot plan](learn:pilot-plan) and a before and after comparison of the crooked-label rate.

## Common mistakes

- **Treating the net score as the answer.** The matrix is a conversation tool; the minuses of the best concept matter as much as its total.
- **A datum that is not a real option.** Compare with the current method or a well-understood concept, so that "same" means something.
- **Criteria that overlap.** "Cost" and "price" counted twice give cost twice the weight.
- **Marking + for small differences.** Use S unless the difference is clear; otherwise the matrix rewards optimism.
- **Stopping after one round.** Pugh's method expects the team to combine concepts and run the matrix again.

## Check yourself

1. Why does the datum score S everywhere? *Because every concept is compared with it; it is the zero of the scale.*
2. Concept A has two pluses and three minuses. Should it be dropped? *Not automatically: ask whether its strengths can be added to a better concept.*
3. When do weights matter? *When the ranking with weights differs from the ranking by counts; then the decision rests on the weights, which should be agreed and recorded.*

## Frequently asked questions

### What is the difference between a Pugh matrix and a decision matrix with scores?

A Pugh matrix asks only better, same or worse than a reference. A scored matrix, such as a [solution desirability matrix](learn:solution-desirability-matrix), rates each option on a numeric scale. The Pugh matrix is quicker and works well early, when the concepts are still rough.

### Should I use weights?

Weights help when the criteria clearly differ in importance. Agree them before scoring, and check whether the winner changes without them.

### How many concepts can a Pugh matrix hold?

Usually three to eight. With more, screen the weakest out first; with only one, there is nothing to compare.

### Who should fill in the matrix?

The team, together, with people who know the process, the cost and the customer. One person's matrix records one person's opinion.
