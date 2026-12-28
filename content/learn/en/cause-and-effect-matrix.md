---
title: Cause-and-effect matrix: rank inputs by their effect on outputs
description: How to build a C&E matrix: weight the outputs, score each input 0, 1, 3 or 9, total the scores and pick the inputs to study, with a coating example.
slug: cause-and-effect-matrix
category: improvement
tools: project.ideas.ce-matrix
related: cause-and-effect-diagram, fmea-explained, control-plan, ct-tree, dmaic-explained, pareto-chart
updated: 2026-12-23
---

**A cause-and-effect matrix (C&E matrix) ranks a process's inputs by how strongly the team believes each one affects the outputs the customer cares about.** The outputs go across the top, each with an importance weight; the inputs go down the side, each scored against each output; and each input's total is the sum of its scores times the outputs' weights. The inputs with the highest totals are the ones to study first, and the ones that become the rows of a process [FMEA](learn:fmea-explained). It sits in the Analyze phase of [DMAIC](learn:dmaic-explained), right after the [cause-and-effect diagram](learn:cause-and-effect-diagram).

## In plain words

A brainstorm often ends with thirty possible causes and no time to check them all. A cause-and-effect matrix helps the team choose. First the team says how much each result matters to the customer. Then, for every possible cause, it says how strongly that cause affects each result: not at all, a little, somewhat or a lot. Multiplying and adding gives each cause a score, and the causes with the highest scores are the ones to check with data first. It is like choosing which repairs to make on a house by asking how much each problem affects safety, comfort and the bills, and how much each of those matters to you.

## When to use it

- After a fishbone or a CT tree has produced many candidate inputs.
- When the team must choose which inputs to measure or to put in an FMEA.
- When several outputs matter and an input that hurts all of them should rank higher than one that hurts only one.

## How it works

1. **List the outputs** (from the SIPOC or the CTQ tree) across the top, at most six.
2. **Weight each output** from 1 to 10 by its importance to the customer.
3. **List the inputs** down the side, each with the process step it belongs to.
4. **Score each input against each output.** The usual scale is 0 (no effect), 1 (weak), 3 (moderate) and 9 (strong); the gaps between the numbers push the strong effects apart from the rest.
5. **Total each input:** multiply each score by its output's weight and add across.
6. **Sort by total** and choose the inputs to study.

```formula
total(input) = Σ over the outputs of weight(output) × score(input, output)
```

## How to fill it in StatLab

Choose **Project › Ideas and Causes › Cause-and-effect matrix…**. In the **outputs** table, write each output and its **weight** (1 to 10), at most six. In the **inputs** table, each row has its **step**, its **input** and a score against each output in order (output 1 to output 6), 0, 1, 3 or 9; StatLab works out each input's **total** as the outputs' weights times the scores, added up, and leaves it blank for an input with no score yet. Under the table it adds up **all inputs** and gives the **mean total**, the average over the inputs that have at least one score, and it draws the inputs ranked by their totals. When the project already has a fishbone, a new matrix starts with every cause on it as an input, its category as the step, so nothing from the brainstorm is lost. Later, a new process FMEA starts from the last matrix's scored inputs whose totals are at or above that mean total, highest first and at most fifteen, each as a cause with its step.

## Example: thin coating on powder-coated brackets

The coating line from the [SIPOC](learn:sipoc-diagram) example has a project on thin coating. The team's fishbone produced nine causes. It weights three outputs: **film thickness** 10, **adhesion** 8 and **gloss** 4, and scores each input:

| Step | Input | Thickness (10) | Adhesion (8) | Gloss (4) | Total |
| --- | --- | --- | --- | --- | --- |
| Machines | Gun voltage | 9 | 3 | 1 | 118 |
| Methods | Gun-to-part distance | 9 | 1 | 3 | 110 |
| Methods | Line speed | 9 | 1 | 1 | 102 |
| Machines | Cure temperature | 1 | 9 | 3 | 94 |
| Materials | Powder lot | 3 | 3 | 9 | 90 |
| Materials | Conversion coating weight | 1 | 9 | 0 | 82 |
| Personnel | Operator training | 3 | 3 | 1 | 58 |
| Environment | Booth humidity | 3 | 1 | 0 | 38 |
| Measurements | Thickness gauge calibration | 3 | 0 | 0 | 30 |

For gun voltage: 10 × 9 + 8 × 3 + 4 × 1 = 90 + 24 + 4 = 118. The nine totals add up to 722; every input has a score, so the mean total StatLab shows is 722 ÷ 9 = 80.2.

```chart
{"type": "pareto", "title": "C&E matrix totals by input", "categories": ["Gun voltage", "Gun distance", "Line speed", "Cure temperature", "Powder lot", "Conversion coating", "Operator training", "Booth humidity", "Gauge calibration"], "counts": [118, 110, 102, 94, 90, 82, 58, 38, 30], "yLabel": "Total score"}
```

## How to read the results

### In plain words

Three settings of the spray booth come out on top: the gun's voltage, how far the gun is from the part and how fast the line moves. All three affect the thickness of the coating strongly, and thickness is what the customer cares about most. The oven's temperature and the powder lot come next, mostly because of adhesion and shine. Training, humidity and the gauge score lowest, but a low score here means only that the team thinks they matter less; it does not rule them out. The next step is to collect data on the top settings and see whether thickness really follows them.

### The details

- **Ranking:** gun voltage (118), gun distance (110) and line speed (102) lead; all three score 9 on the output weighted 10, which is what drives their totals.
- **Cut-off for the FMEA:** six inputs are at or above the mean total of 80.2 (from gun voltage at 118 to conversion coating weight at 82); those six seed the process FMEA's causes, with their steps.
- **Sensitivity:** the ranking depends on the weights. With gloss weighted 8 instead of 4, powder lot would rise to 3 × 10 + 3 × 8 + 9 × 8 = 126 and lead the table, so the weights deserve as much discussion as the scores.
- **Gauge calibration** scores low on effect, but a doubtful gauge undermines every other measurement; check the measurement system before the study regardless of its rank.
- The matrix is the team's judgment. Confirm the top inputs with data, such as a [multi-vari chart](learn:multi-vari-chart), a designed experiment or a regression.

## Common mistakes

- **Scoring everything 3.** The 0, 1, 3, 9 scale works only when the team uses its ends.
- **Too many outputs.** More than six outputs blur the ranking.
- **Weights set after the scores.** Agree the weights first, or the team will tune them to its favorite input.
- **Treating the total as proof.** It ranks opinions; data decide.
- **Scoring alone.** The value comes from operators, engineers and quality people scoring together.

## Quick check

1. *Weights 10, 8 and 4; scores 3, 3 and 1. What is the total?* 30 + 24 + 4 = 58.
2. *Why 0, 1, 3 and 9 rather than 0 to 3?* The wider gap at the top separates strong effects from the rest.
3. *In the example, which inputs seed the process FMEA?* The six at or above the mean total of 80.2.

## Frequently asked questions

### Where do the inputs come from?

From the [cause-and-effect diagram](learn:cause-and-effect-diagram), the [CT tree](learn:ct-tree) or the process map. In StatLab, a new matrix starts with the project's fishbone causes.

### What is the difference between a C&E matrix and an FMEA?

The C&E matrix ranks inputs by their effect on outputs. A process [FMEA](learn:fmea-explained) takes the top inputs and asks how each can go wrong, how severe, how often and how well it would be caught, and plans actions.

### Can the C&E matrix replace data collection?

No. It focuses data collection on the inputs most likely to matter, which saves time, but only data confirm a cause.
