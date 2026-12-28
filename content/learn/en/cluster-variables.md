---
title: Cluster variables: group correlated process variables
description: How variable clustering groups measurements that carry the same information, using correlation distance and linkage, with an extruder sensor example.
slug: cluster-variables
category: multivariate
tools: stat.multivariate.cluster-variables
related: cluster-observations, principal-components, factor-analysis, correlation
updated: 2026-12-02
---

**Variable clustering** groups variables, not observations, so that variables in the same group are strongly correlated with each other and weakly correlated with variables in other groups. It works like [clustering observations](learn:cluster-observations), but the distance between two variables comes from their correlation. The result shows which measurements carry the same information, so you can pick one representative from each group for monitoring, modeling or a reduced test plan.

## In plain words

When a line records many signals, several of them often say the same thing: when one goes up, the others go up too. Variable clustering groups the signals so that those in the same group rise and fall together and those in different groups do not. You can then watch one signal from each group instead of all of them, without losing much information.

## When to use it

- A machine logs dozens of signals and you want to know which are redundant.
- You plan a regression or a designed experiment and want to avoid predictors that duplicate each other.
- You want to cut a long list of incoming tests to a few that cover the same ground.
- You want a quick, readable alternative to [principal components](learn:principal-components) that keeps the original variables.

## How it works

**1. Compute the correlation matrix** of all variables, from rows where all of them were recorded together.

**2. Turn correlation into distance.** Two choices are common:

```formula
d = 1 − |r|    (sign ignored)
d = 1 − r      (sign kept)
```

With 1 − |r|, two variables that move in opposite directions (r = −0.9) count as close, because one predicts the other. That suits redundancy questions. With 1 − r, they count as far apart, which suits questions about variables that rise together. This example uses 1 − |r|.

**3. Join step by step.** Start with each variable alone. At each step, join the two closest clusters using a linkage rule (single, complete, average, or the centroid, median, McQuitty and Ward rules of [clustering observations](learn:cluster-observations)) and record the distance. This example uses average linkage. A similarity level, 100 × (1 − d/d_max), is often reported alongside the distance, where d_max is the largest distance possible: 1 for 1 − |r|, so the similarity is 100 × (1 − d), and 2 for 1 − r.

**4. Choose the clusters.** Look for a large jump in the joining distance, and check that each group makes physical sense.

## How to do it in StatLab

1. Put each variable in its own numeric column, one row per observation (an hour, a part, a batch), with the variables recorded together on each row.
2. Choose **Stat › Multivariate › Cluster variables…** and pick 2 to 50 **Variables**.
3. Pick the **Distance**, **Correlation (1 − r)** or **Absolute correlation (1 − |r|)**, and the **Linkage** (single, complete, average, centroid, median, McQuitty or Ward).
4. Under **Final partition**, give the **Number of clusters** to keep, or a **Similarity level**: StatLab then carries out the joins in order while their similarity is at least that level.
5. Press **OK**. StatLab gives the correlations between the variables (Pearson's r, over the rows where every chosen variable has a value; a row with a missing value is left out, and the result says how many), every join with its similarity and distance levels, the dendrogram with the final clusters in color, and the variables in each final cluster.

StatLab starts from single linkage and 1 − r, and its similarity divides by the largest distance possible (2 for 1 − r, 1 for 1 − |r|), as common quality software does. When two joins are tied, StatLab joins the pair of variables with the lowest column order first; common quality software does not say how it breaks ties, so with tied correlations its joins can come in another order. StatLab works from the data's columns, not from a correlation matrix: the example below gives the correlations the team's 60 hourly rows produced.

## Example

An extrusion line records eight signals every hour. Over 60 hours, their correlations are:

| | Zone 1 | Zone 2 | Melt T | Speed | Load | Output | Die P | Screen age |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Zone 1 temp | 1 | 0.81 | 0.65 | −0.03 | −0.23 | 0.01 | 0.12 | −0.02 |
| Zone 2 temp | 0.81 | 1 | 0.65 | −0.05 | −0.24 | 0.08 | 0.16 | −0.14 |
| Melt temp | 0.65 | 0.65 | 1 | 0.15 | 0.02 | 0.21 | 0.05 | −0.11 |
| Screw speed | −0.03 | −0.05 | 0.15 | 1 | 0.84 | 0.86 | 0.35 | −0.17 |
| Motor load | −0.23 | −0.24 | 0.02 | 0.84 | 1 | 0.79 | 0.26 | −0.07 |
| Output rate | 0.01 | 0.08 | 0.21 | 0.86 | 0.79 | 1 | 0.38 | −0.19 |
| Die pressure | 0.12 | 0.16 | 0.05 | 0.35 | 0.26 | 0.38 | 1 | −0.69 |
| Screen age | −0.02 | −0.14 | −0.11 | −0.17 | −0.07 | −0.19 | −0.69 | 1 |

"Screen age" is the hours since the melt filter screen was changed; as the screen clogs, pressure at the die falls, hence r = −0.69.

With d = 1 − |r| and average linkage:

| Step | Joined | Distance | Similarity |
| --- | --- | --- | --- |
| 1 | Screw speed + Output rate | 0.140 | 86.0 |
| 2 | + Motor load | 0.185 | 81.5 |
| 3 | Zone 1 temp + Zone 2 temp | 0.190 | 81.0 |
| 4 | Die pressure + Screen age | 0.310 | 69.0 |
| 5 | (Zone 1, Zone 2) + Melt temp | 0.350 | 65.0 |
| 6 | (Speed, Load, Output) + (Die pressure, Screen age) | 0.763 | 23.7 |
| 7 | all | 0.892 | 10.8 |

For example, at step 2 the distance from motor load to the (speed, output) cluster is the average of 1 − 0.84 and 1 − 0.79, which is 0.185.

```chart
{"type": "lines", "title": "Joining distance at each step of variable clustering", "x": ["1", "2", "3", "4", "5", "6", "7"], "series": [{"name": "Distance 1 − |r|", "y": [0.14, 0.185, 0.19, 0.31, 0.35, 0.763, 0.892]}], "xLabel": "Step", "yLabel": "Distance"}
```

The distance jumps from 0.35 to 0.763 after step 5, so the natural answer is three clusters:

- **Temperatures:** zone 1, zone 2 and melt temperature.
- **Drive:** screw speed, motor load and output rate.
- **Filter:** die pressure and screen age.

For a daily dashboard, the team keeps one signal per cluster: melt temperature (closest to the product), output rate and die pressure. The other five are still logged for troubleshooting.

Had the team used d = 1 − r, die pressure and screen age would have been 1.69 apart, the farthest pair in the table, and screen age would have joined last on its own: the strong opposite relationship would have been hidden.

## How to read the results

### In plain words

The eight signals fall into three groups: the three temperatures; the drive signals, screw speed, motor load and output rate; and the filter signals, die pressure and screen age. Die pressure falls as the screen gets older, so those two go in opposite directions, yet they belong together because each tells you about the other. For a daily dashboard the team watches one signal per group, melt temperature, output rate and die pressure, and keeps the rest for troubleshooting.

### The details

- **Read the groups, then the order.** Variables that join early are near duplicates; groups that join late carry different information.
- **Pick representatives with a reason.** Choose the variable that is easiest to measure, closest to the customer requirement or most reliable.
- **Check the sign within each group.** A cluster built on 1 − |r| can contain variables with opposite signs, as the filter cluster does.
- **Confirm with process knowledge.** A cluster that makes no physical sense often reflects a shared data problem, such as two sensors logged by the same faulty channel.
- **Watch for a variable forced into a group.** The cut puts every variable in some cluster, so one that moves with no other still lands in one, and clustering finds groups even in data that have none. StatLab names any variable whose average correlation with the rest of its cluster (absolute, with 1 − |r|) is below 0.3, and does not offer to drop one when no cluster moves together.

## Common mistakes

- **Mixing data from different operating modes.** A start-up and steady running in the same data can create correlations that exist only between modes.
- **Using too few rows.** Correlations from 10 or 15 observations are noisy and the tree can change with a few more points.
- **Dropping variables only by correlation.** Two correlated sensors may both be needed if one serves as a check on the other.
- **Forgetting nonlinear relationships.** Correlation measures straight-line association; two variables linked by a curve can look unrelated.

## Frequently asked questions

### How is variable clustering different from PCA?

PCA builds new variables as weighted combinations of all the originals. Variable clustering keeps the original variables and only groups them, which is easier to explain and act on, but it does not compress the data as efficiently.

### Should I use 1 − |r| or 1 − r?

Use 1 − |r| when the question is redundancy: does one variable predict another? Use 1 − r when you care about direction, for example to find variables that rise together.

### What linkage should I use for variables?

Average linkage is a good default. Single linkage can chain variables that are only indirectly related; complete linkage demands that every pair in a group be well correlated.

### How many variables can I cluster?

Dozens to a few hundred work well. With very many variables, the correlations need many rows to be stable, and the tree is best read cluster by cluster.
