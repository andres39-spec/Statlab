---
title: Data collection plan: what to measure, how, how often, by whom
description: How to write a data collection plan with operational definitions, sampling, stratification and owners, so the data answer the question. Worked example.
slug: data-collection-plan
category: improvement
tools: project.maps.data-collection
related: process-map, measurement-system-analysis-explained, dmaic-explained, pareto-chart, multi-vari-chart, control-plan
updated: 2026-12-23
---

**A data collection plan says, before anyone collects a number, what will be measured, why, exactly how (its operational definition), with what instrument, how many and how often, which other facts will be recorded with each value, who collects it and where it is stored.** It is written in the Measure phase of [DMAIC](learn:dmaic-explained), after the [process map](learn:process-map) and before the baseline, and it is the difference between data that answer the project's question and a spreadsheet nobody can use.

## In plain words

Collecting data is expensive, and data collected carelessly cannot be fixed later. A data collection plan decides everything beforehand: which measurement answers the question, exactly how to take it so that two people get the same number, how many to take and when, and what else to write down next to each value, such as the shift, the machine or the batch, so that later the team can see whether one of them makes the difference. It is like planning a weather diary: if you do not write down the time of each reading, you cannot tell later whether the afternoons are warmer.

## When to use it

- In Measure, before the baseline.
- Before any study that takes more than a day or more than one person.
- When existing data turned out to be incomplete or inconsistent.
- To plan the data of a pilot, so it can be compared with the baseline.

## How it works

For each measure, write down:

1. **What and why.** The measure, and the question it answers: "leak rate per crimp head, to see whether one head makes most of the leaks".
2. **Operational definition.** Exactly how it is measured, so anyone gets the same result: the instrument, the method, the units and what counts as a defect.
3. **Measurement system.** Has the instrument been checked? If not, plan a [measurement system analysis](learn:measurement-system-analysis-explained) first.
4. **Sampling.** How many, how often, and how the items are chosen (every part, five in a row every hour, a random sample of the day's output).
5. **Stratification.** The other facts recorded with each value: shift, machine, operator, material lot, time. These are what let later analyses find the cause.
6. **Who, where, until when.** The collector, the form or file, and the dates.

## How to fill it in StatLab

Choose **Project › Maps › Data collection plan…**. Write the question the data answer and when collection starts and ends. Then add one row per measure with what is measured, its operational definition, its data type (continuous, a count, or an attribute such as pass or fail), where, the gauge or method, the sample size, how often, who records it and how, and the state of its measurement system (not checked yet, study planned, accepted, marginal or not acceptable). StatLab counts the measures and those with an accepted measurement system, so the Measure tollgate sees at once which data can be trusted yet. Keep the plan in the Measure phase next to the process map, and name the worksheet's columns as the plan does, so the analyses attached to the phase (a gage study, a baseline chart) read as the plan said.

## Example: the crimping project's baseline

The team wants to know whether leaks come from one of the four crimp heads, one shift or one hose lot. Its plan:

| Measure | Why | Definition | Sample | Recorded with it | Who |
| --- | --- | --- | --- | --- | --- |
| Leak test result | Baseline reject rate | Pass or fail at 25 bar for 10 s on the line's tester; a pressure drop above 0.2 bar is a fail | Every hose for 10 days | Crimp head, shift, hose lot, time | Tester's log, automatic |
| Crimp diameter | Is the crimp the cause? | Measured across the flats with the bench gauge, two readings 90° apart, average in mm | 5 consecutive hoses every hour, both shifts, 10 days | Crimp head, shift, hose lot, operator | Crimping operators |
| Die wear | Does wear explain drift? | Die gap measured with gauge pins at the start of each shift | 2 a day | Die set number | Setter |

The crimp diameter plan gives 5 hoses × 16 hours × 10 days = **800 readings**, enough for a baseline chart and a comparison of the four heads. Before collection starts, the quality technician runs a gage study of the bench gauge: the plan says so in its "measurement system" line, because 800 readings from a gauge that cannot tell good from bad would be wasted.

## Common mistakes

- **No operational definition.** "Crimp diameter" measured at different angles by different people gives different numbers.
- **Not recording the factors.** Without the head and the shift on each value, the data cannot show which one matters.
- **Collecting what is easy instead of what answers the question.**
- **Skipping the gauge check.** Check the measurement system before trusting the baseline.
- **No end date.** Collection that never ends never gets analyzed.

## Quick check

1. *Five hoses an hour, 16 hours a day, for 10 days. How many readings?* 800.
2. *Why record the crimp head with each reading?* So the analysis can compare the heads and see whether one causes most of the leaks.
3. *What should happen before collection if the instrument has never been checked?* A measurement system analysis.

## Frequently asked questions

### How much data is enough?

Enough to answer the question with the precision the decision needs. For a baseline chart, 20 to 30 subgroups is a common start; for comparing groups, a power and sample size calculation gives a number.

### Can we use data that already exist?

Often, and it is faster. Check first that they were measured the same way throughout and that the factors you need were recorded.

### What is an operational definition?

A description precise enough that two people measuring the same item get the same result: the instrument, the method, the unit and the decision rule.
