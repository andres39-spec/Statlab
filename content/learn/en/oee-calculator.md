---
title: OEE calculation: availability × performance × quality
description: How to calculate overall equipment effectiveness from shift data, break the losses down in minutes, and read OEE without being misled by benchmarks.
slug: oee-calculator
category: quality-tools
tools: stat.quality.oee
related: pareto-chart, run-chart, dmaic-explained, how-spc-improves-manufacturing, pdca-cycle
updated: 2026-12-02
---

**OEE (overall equipment effectiveness)** measures how much of the planned production time of a machine or line turns into good parts at the ideal speed. It is the product of three ratios: **availability** (was it running?), **performance** (was it running at full speed?) and **quality** (were the parts good?). An OEE of 75% means that a quarter of the planned time was lost, and the breakdown of that loss tells you where to work.

## In plain words

OEE measures how much of a machine's planned time turns into good parts made at full speed. It multiplies three shares: how much of the time the machine was running, how close to full speed it ran, and how many of its parts were good. An OEE of 75% means a quarter of the planned time was lost, and splitting that loss by cause tells you where to work first.

## When to use it

- You want one number to track the productivity of a bottleneck machine or line over time.
- You need to decide whether to attack breakdowns, changeovers, speed losses or scrap first.
- You are about to buy capacity and want to know how much the current equipment could still give.
- You are running a TPM or lean program and need a common measure across lines.

## How it works

Start from the time the equipment was scheduled to run, then subtract losses in three steps:

```formula
Planned production time = shift time − planned stops (breaks, meetings, no orders)
Availability = run time / planned production time
Performance = (ideal cycle time × total count) / run time
Quality = good count / total count
OEE = availability × performance × quality = (ideal cycle time × good count) / planned production time
```

- **Run time** is planned production time minus unplanned stops: breakdowns, changeovers, waiting for material.
- **Ideal cycle time** is the fastest cycle the equipment is designed or proven to run for this part. Using a "standard" time that already includes slack hides speed losses.
- **Total count** includes every part made, good or bad. **Good count** is parts that pass the first time, without rework.

The last line shows why OEE is easy to check: it is the time it would take to make the good parts at ideal speed, divided by the time you had.

Converting each loss to minutes gives the **loss breakdown**, which is often more useful than the three percentages. The losses are commonly grouped into six types: breakdowns and changeovers (availability), small stops and reduced speed (performance), and start-up and production rejects (quality).

## How to do it in StatLab

Put one row per shift, day or line in the worksheet: the planned production time, the downtime (or its breakdowns and setups in two columns), the small stops if you log them, the ideal cycle time (a column, or one number for every row), the total count, the good count and, if you log them, the startup rejects. Choose **Stat › Quality Tools › OEE calculator**, pick the columns, and say whether the times are in minutes, hours or seconds and the cycle time in seconds, minutes or hours. For one period alone, choose **Numbers for one period** and type them in. StatLab gives availability, performance, quality and OEE for the rows together, worked from the summed times and counts so that a long shift weighs more than a short one, and for each row; the losses in time units and as shares of the planned time, the six big losses where you give their parts; and a bar chart from the planned time down to the fully productive time. A row faster than its ideal cycle time is marked, since a performance above 100% means the cycle time given is too slow. On the shift below it gives availability 89.6%, performance 86.8%, quality 96.0% and OEE 74.7%, with 35 minutes of reduced speed, the largest of the losses.

## Example

A packaging machine runs an 8-hour shift (480 minutes) with 30 minutes of planned breaks. Its ideal cycle time for this carton is 0.5 minutes (120 cartons per hour). The shift log shows:

| Item | Value |
| --- | --- |
| Planned production time | 480 − 30 = 450 min |
| Breakdown (film jam) | 25 min |
| Changeover to a new carton size | 22 min |
| Run time | 450 − 47 = 403 min |
| Total cartons | 700 |
| Rejected cartons | 28 |
| Good cartons | 672 |

The three ratios:

- Availability = 403 / 450 = 89.6%
- Performance = 0.5 × 700 / 403 = 350 / 403 = 86.8%
- Quality = 672 / 700 = 96.0%
- OEE = 0.896 × 0.868 × 0.960 = 74.7%, the same as 0.5 × 672 / 450 = 336 / 450

The loss breakdown, in minutes of the 450 planned:

| Category | Minutes | Share of planned time |
| --- | --- | --- |
| Fully productive time (good cartons at ideal speed) | 336 | 74.7% |
| Speed losses (403 − 350) | 53 | 11.8% |
| Availability losses (breakdown + changeover) | 47 | 10.4% |
| Quality losses (28 rejects × 0.5 min) | 14 | 3.1% |

The machine counter logged 18 minutes of short stops of less than 2 minutes each, so the speed loss splits into 18 minutes of small stops and 35 minutes of running below ideal speed.

```chart
{"type": "pareto", "title": "Pareto chart of lost minutes in one shift", "categories": ["Reduced speed", "Breakdown", "Changeover", "Small stops", "Rejects"], "counts": [35, 25, 22, 18, 14], "yLabel": "Lost minutes"}
```

## How to read the results

### In plain words

The machine reached 74.7%: of 450 planned minutes, 336 turned into good cartons at full speed and 114 were lost. The jam and the changeover, the losses everyone notices, cost 47 minutes, and rejects 14. But the biggest single loss is quieter: running below full speed cost 35 minutes, and 18 more went to short stops that no downtime report shows. Find out why the machine runs slow; a speed setting lowered after past jams is a common reason. Recovering that alone would add almost 8 points of OEE. Track OEE shift by shift to see whether improvements stick.

### The details

- **74.7% means 114 lost minutes.** Of 450 planned minutes, 336 produced good cartons at ideal speed. The other 114 minutes are the opportunity.
- **The largest loss is hidden.** The operator's log mentions the jam and the changeover, but the biggest single loss is running slow: 35 minutes. Recovering it would add 35 / 450 = 7.8 points of OEE. Find out why the machine runs below its ideal rate: a speed setting lowered after past jams is a common reason.
- **Small losses add up.** Eighteen minutes of short stops do not appear in any downtime report, yet they cost more than the rejects.
- **Track it over time.** One shift is a sample. Plot daily OEE and each component on a [run chart](learn:run-chart) to see whether changes stick.
- **Benchmarks are context, not targets.** A figure of 85% is commonly quoted as "world class" for discrete manufacturing, often built from about 90% availability, 95% performance and 99.9% quality. It is a rule of thumb from TPM literature, not a measured standard. Comparisons only make sense between lines that define ideal cycle time and planned stops the same way.

## Common mistakes

- **Using a slow "standard" cycle time.** If the ideal cycle time already includes a cushion, performance looks close to 100% and speed losses vanish from the breakdown.
- **Counting rework as good.** A carton that was repaired took extra time and material. Count only first-pass good parts.
- **Calling unplanned stops planned.** Moving changeovers or waiting time into "planned stops" raises OEE without changing anything on the floor.
- **Comparing OEE between different machines.** A bottleneck filler and a manual workstation have different loss structures. Compare a machine with its own history.
- **Chasing the number instead of the losses.** OEE is a summary. The action is in the loss breakdown and its [Pareto chart](learn:pareto-chart).

## Frequently asked questions

### What is a good OEE?

It depends on the industry, the product mix and how strictly the losses are defined. 85% is often cited as world class, but many well-run plants with frequent changeovers operate below that. A steady improvement against your own baseline means more than any benchmark.

### What is the difference between OEE and TEEP?

OEE divides by planned production time. TEEP (total effective equipment performance) divides by all calendar time, so it also counts the time the equipment was not scheduled. TEEP shows how much capacity exists in total; OEE shows how well the scheduled time is used.

### Can OEE be above 100%?

Not if the ideal cycle time is truly the fastest possible. A performance figure above 100% means the ideal cycle time was set too slow and should be corrected.

### Should planned maintenance count against availability?

Practices differ. Many plants treat scheduled preventive maintenance as a planned stop, so it does not reduce OEE, and count everything else as a loss. Pick one rule, write it down and apply it the same way on every line.
