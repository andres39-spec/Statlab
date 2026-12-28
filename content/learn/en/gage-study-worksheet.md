---
title: Gage R&R study worksheet: how to plan and randomize the runs
description: How to plan a gage R&R data collection worksheet: choosing parts, operators and trials, randomizing the run order and keeping the study blind.
slug: gage-study-worksheet
category: msa
tools: stat.quality.gage.worksheet
related: gage-rr-crossed, gage-rr-nested, measurement-system-analysis-explained, gage-run-chart, attribute-agreement-analysis
updated: 2026-12-20
---

A **gage R&R study worksheet** is the run sheet for a measurement system study: one row per measurement, listing which operator measures which part in which trial, in a randomized order, with an empty column for the result. Planning it before anyone picks up the gage is what makes the later analysis valid. A badly planned study, with parts measured in a fixed order or parts that are all alike, cannot be rescued by any calculation.

## In plain words

A gauge study worksheet is the run sheet you fill in before anyone picks up the gauge: one row per measurement, saying which operator measures which part in which trial, in a shuffled order, with an empty box for the reading. Planning it first is what makes the later analysis trustworthy. A study with parts measured in a fixed order, or with parts that are all alike, cannot be rescued by any calculation afterward.

## When to use it

- Before every [crossed gage R&R](learn:gage-rr-crossed), [nested gage R&R](learn:gage-rr-nested) or [attribute agreement](learn:attribute-agreement-analysis) study.
- When you want the order of measurements to be random but still practical, so that operators are not running back and forth between stations.
- When several people will collect the data and you need one sheet that says exactly what to do and where to write each result.

## How it works

**1. Choose the parts.** Pick parts that cover the range of the process, from the low end to the high end of normal production, not consecutive parts from one hour. If the gage is used to accept or reject parts, include a few near each specification limit. Ten parts is the usual number; part-to-part variation and the number of distinct categories are estimated far better with more parts than with more trials.

**2. Choose the operators.** Use the people who normally make the measurement, usually three. If only one person ever measures, a single operator is fine, and the study then estimates repeatability only.

**3. Choose the number of trials.** Two or three. Each extra trial adds degrees of freedom for repeatability, but beyond three the gain is small.

**4. Randomize the order.** Within each trial, every operator measures all the parts in a new random order. Fully random orders across operators are better in theory but rarely practical; randomizing within each operator and trial removes the main risk, which is operators remembering their previous reading.

**5. Keep it blind.** Operators should not know which part they are measuring. Mark parts discreetly (on the underside, or with a code), and have a second person hand them over and write down the results.

**6. Record extra information.** Date, time, gage serial number, temperature, and a comment column for anything unusual (a dropped part, a re-zeroed gage).

The design fixes the degrees of freedom available for each estimate. For a crossed study with p parts, o operators and r trials:

| Design (parts × operators × trials) | Runs | DF parts | DF operators | DF interaction | DF repeatability |
| --- | --- | --- | --- | --- | --- |
| 10 × 3 × 2 | 60 | 9 | 2 | 18 | 30 |
| 10 × 3 × 3 | 90 | 9 | 2 | 18 | 60 |
| 10 × 2 × 3 | 60 | 9 | 1 | 9 | 40 |
| 5 × 3 × 2 | 30 | 4 | 2 | 8 | 15 |

Repeatability has DF = p·o·(r − 1); operators have only o − 1. Reproducibility is always estimated from very few degrees of freedom, which is one reason the operator component varies so much from one study to the next.

**In StatLab**, **Stat › Quality Tools › Gage study › Create gage R&R study worksheet…** writes this sheet for a crossed study: the run order, the standard order, the part (numbered 1, 2, 3…), the operator (by name, or A, B, C), the trial and an empty column for the readings. By default it shuffles the parts within each operator and trial, as step 4 recommends; it can also shuffle every run, or keep the standard order. A seed gives the same sheet again. Blind codes are not written: add a column of them yourself if you use them.

## Example

A plant checks the bore gage used on a 40 mm cylinder bore. The team plans 10 parts × 3 operators × 2 trials = 60 measurements.

They pull parts from three days of production, choosing two small bores, two large ones and six in between, and number them 1 to 10. A technician also gives each part a blind code, written on the underside: part 1 is 104, part 2 is 108, part 3 is 105, part 4 is 110, part 5 is 102, part 6 is 109, part 7 is 107, part 8 is 103, part 9 is 101, part 10 is 106.

The run order: in trial 1, operator A measures all ten parts in one random order, then B in another, then C in another; trial 2 repeats the pattern with new random orders, after a break so the readings are not fresh in memory. The first 12 rows of the worksheet:

| Run | Operator | Trial | Part | Code | Bore (mm) |
| --- | --- | --- | --- | --- | --- |
| 1 | A | 1 | 6 | 109 | |
| 2 | A | 1 | 7 | 107 | |
| 3 | A | 1 | 1 | 104 | |
| 4 | A | 1 | 8 | 103 | |
| 5 | A | 1 | 4 | 110 | |
| 6 | A | 1 | 3 | 105 | |
| 7 | A | 1 | 5 | 102 | |
| 8 | A | 1 | 10 | 106 | |
| 9 | A | 1 | 2 | 108 | |
| 10 | A | 1 | 9 | 101 | |
| 11 | B | 1 | 5 | 102 | |
| 12 | B | 1 | 9 | 101 | |

The person handing over parts reads the Code column; the operator sees only the part. The analysis uses the Part and Operator columns, so the codes never reach the calculation.

## How to read the results

### In plain words

The worksheet gives no results of its own; it decides how good the later results can be. Before starting, check four things. Every combination of part, operator and trial appears exactly once. The parts span the full range the process makes. The order is shuffled and kept, so you can later plot readings in the order they were taken and spot drift. And the gauge is used as it normally is: calibrated, at its usual temperature, with its usual fixture and method. Hidden codes on the parts keep operators from remembering earlier readings.

### The details

The worksheet has no results of its own; it decides how good the later results can be. Before you start, check four things:

- **Every part-operator-trial combination appears exactly once.** A crossed analysis needs a balanced table; a missing cell forces a more complex analysis.
- **The parts span the process.** If the measured values later turn out to cluster tightly, %Study Var will be inflated and ndc understated.
- **The order is random and recorded.** Keep the run order column, so you can plot results in time order with a [gage run chart](learn:gage-run-chart) and spot drift during the study.
- **The gage is in its normal state.** Calibrated, at its normal temperature, with its normal fixture, used by the normal method. Otherwise the study describes a gage nobody uses.

## Common mistakes

- **Measuring parts in numerical order.** Operators then know which part comes next and what it read last time.
- **Using the best operator only.** The study should reflect everyone who uses the gage in production.
- **Cleaning or re-mastering between trials** if that is not done in normal use. It hides real sources of variation.
- **Writing results on loose paper and typing them later.** Each copy step adds errors. Enter results directly into the worksheet.

## Frequently asked questions

### Why randomize within operators instead of across all runs?

Full randomization would make operators take turns on almost every run, which is slow and adds handling. Randomizing the part order within each operator and trial gives most of the benefit: no operator can predict which part is next.

### Can operators measure on different days?

Yes, and spreading the trials over time can be realistic. Record the date, because a day effect will show up as part of reproducibility or repeatability depending on how the runs were arranged.

### What if a part breaks during the study?

Replace it with a similar part for all operators and trials, or drop it from the analysis entirely. A part measured by only some operators unbalances the crossed design.
