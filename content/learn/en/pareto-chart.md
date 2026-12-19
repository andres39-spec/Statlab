---
title: Pareto chart: how to make one and find the vital few
description: How to build a Pareto chart from defect counts, read the cumulative percentage line, weight categories by cost, and avoid the usual mistakes.
slug: pareto-chart
category: quality-tools
tools: stat.quality.pareto
related: cause-and-effect-diagram, bar-chart, root-cause-analysis-tools, concentration-chart, dmaic-explained
updated: 2026-12-02
---

A **Pareto chart** is a bar chart of problem categories sorted from the most frequent to the least, with a line that shows the cumulative percentage. It answers one question: which few categories make up most of the problem? The idea comes from the economist Vilfredo Pareto, and Joseph Juran brought it to quality work as the "vital few and the useful many".

## In plain words

Most problems have many causes, but a few of them usually account for most of the trouble, like the few rooms that collect most of the dust in a house. A Pareto chart sorts the categories of a problem from the biggest to the smallest as bars, and adds a line that keeps a running total, so you can see at a glance which few to tackle first.

## When to use it

- You have a list of defects, complaints, downtime reasons or scrap codes and need to decide where to start.
- You are choosing an improvement project and want data, not opinions, behind the choice.
- You want to show a team or a manager where the losses are, in one picture.
- You made a change and want to compare the distribution of problems before and after.

## How it works

1. **Define the period and the source.** For example, all rejects at final inspection in October. Every count must come from the same scope.
2. **Count by category.** Use categories that do not overlap, so each defect lands in exactly one bar.
3. **Sort from largest to smallest.** Put small categories together in "Other" and show it last.
4. **Add percentages.** Each bar's share is its count divided by the total. The cumulative percentage adds the shares from left to right.

```formula
Share = count / total × 100%
Cumulative % (bar j) = (count₁ + … + countⱼ) / total × 100%
```

5. **Weight the counts when they mislead.** A cheap, frequent defect can matter less than a rare, expensive one. Multiply each count by its cost (or a severity score) and sort again.

The "80/20 rule" (about 80% of the effect from about 20% of the causes) is a rule of thumb, not a law. What matters is whether a few bars stand out, whatever the exact split.

## Example

A molding plant inspects plastic housings for a small appliance before shipping. In one month, inspectors reject 313 housings.

| Defect | Count | Share | Cumulative |
| --- | --- | --- | --- |
| Short shot | 142 | 45.4% | 45.4% |
| Flash | 87 | 27.8% | 73.2% |
| Sink marks | 41 | 13.1% | 86.3% |
| Scratches | 23 | 7.3% | 93.6% |
| Wrong color | 11 | 3.5% | 97.1% |
| Other | 9 | 2.9% | 100.0% |

```chart
{"type": "pareto", "title": "Pareto chart of rejected housings by defect", "categories": ["Short shot", "Flash", "Sink marks", "Scratches", "Wrong color", "Other"], "counts": [142, 87, 41, 23, 11, 9], "yLabel": "Rejected housings"}
```

Short shots and flash together are 73.2% of the rejects. That points the team at the molding process.

The cost of a reject is not the same for every defect, though. Short shots, sink marks and wrong colors are caught at the press, and the material is reground (about $0.90 per part). Flash is trimmed and the part is kept ($0.40). Scratches happen after the housings are painted, so a scratched housing is scrapped with all its added value ($6.50). The mixed "Other" rejects average $1.00. Multiplying counts by cost gives a different order:

| Defect | Cost | Share | Cumulative |
| --- | --- | --- | --- |
| Scratches | $149.50 | 40.6% | 40.6% |
| Short shot | $127.80 | 34.7% | 75.4% |
| Sink marks | $36.90 | 10.0% | 85.4% |
| Flash | $34.80 | 9.5% | 94.9% |
| Wrong color | $9.90 | 2.7% | 97.6% |
| Other | $9.00 | 2.4% | 100.0% |

```chart
{"type": "pareto", "title": "Pareto chart of reject cost by defect", "categories": ["Scratches", "Short shot", "Sink marks", "Flash", "Wrong color", "Other"], "counts": [149.5, 127.8, 36.9, 34.8, 9.9, 9.0], "yLabel": "Cost (USD)"}
```

## How to read the results

### In plain words

Two of the six defects, short shots and flash, make up 73% of the rejected housings, and short shots alone are 45%. Counting cost instead of number changes the order: scratches are only 7% of the rejects but 41% of the money lost, because a scratched housing is scrapped after painting. Short shots rank high both ways, so they are a safe first project at the presses. Scratches deserve their own project in painting and packing. Next, break short shots down by press, mold or shift, and list their possible causes.

### The details

- **Look for the break.** In the count chart, the first two bars are tall and the rest are short. The cumulative line climbs steeply and then flattens. That break separates the vital few from the rest.
- **Read the cumulative line at the break.** Two defects out of six cause 73.2% of the rejects. Eliminating short shots alone would remove 45.4%.
- **Check whether the order holds by cost.** Scratches are only 7.3% of the count but 40.6% of the cost. Short shots stay near the top in both views, so they are a safe first project. Scratches deserve a second project, in the paint and packing area rather than at the press.
- **Go one level down.** A Pareto chart ranks categories; it does not explain them. Make a second chart of short shots by press, mold cavity or shift, then use a [cause-and-effect diagram](learn:cause-and-effect-diagram) to list the possible causes.

## Common mistakes

- **Overlapping categories.** If "cosmetic" and "scratch" are both categories, the same part can be counted twice and the shares stop meaning anything.
- **A large "Other" bar.** When "Other" is bigger than the leading bars, the categories are too fine or poorly defined. Split "Other" into real categories.
- **Mixing periods or volumes.** Comparing 313 rejects in October with 250 in November says nothing if November made half as many parts. Compare rates, such as rejects per thousand parts.
- **Counting symptoms as causes.** "Short shot" is a symptom. The Pareto chart tells you which symptom to study, not why it happens.
- **Stopping at the first chart.** A single Pareto chart rarely leads to a cause. Break the top bar down by machine, material lot or location, for example with a [concentration chart](learn:concentration-chart).

## Frequently asked questions

### What is the 80/20 rule?

It is the observation that a small share of causes often accounts for most of an effect, such as 20% of defect types causing 80% of the rejects. The numbers are approximate. In some data the split is 60/40, in others 90/10. The Pareto chart shows the real split for your data.

### How many categories should a Pareto chart have?

Usually 5 to 10. Fewer than 4 makes the chart pointless; more than about 10 makes it hard to read. Group the smallest categories into "Other".

### Why is "Other" always the last bar?

Because it is a collection of small categories, not a category of its own. Placing it last, even when it is larger than the bar before it, keeps the attention on the real categories at the left.

### Should I use counts or cost?

Start with counts, because they are easy to collect and check. Add a cost-weighted chart whenever defects differ a lot in cost or severity. If the two charts disagree, discuss both with the team before choosing a project.

### What is the difference between a Pareto chart and a histogram?

A histogram shows the distribution of a measurement, with bars in numeric order along the axis. A Pareto chart shows counts of categories, with bars sorted by size. For categories in their natural order, use a [bar chart](learn:bar-chart).
