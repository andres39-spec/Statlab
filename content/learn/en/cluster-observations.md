---
title: Hierarchical cluster analysis of observations, with an example
description: How hierarchical clustering groups similar parts, lots or machines step by step, how linkage and distance choices work, and how to pick the number of clusters.
slug: cluster-observations
category: multivariate
tools: stat.multivariate.cluster-observations
related: cluster-variables, discriminant-analysis, principal-components, scatterplot
updated: 2026-12-02
---

**Cluster analysis of observations** groups items, such as machines, lots, suppliers or parts, so that items in the same group are similar on several measurements and items in different groups are not. **Hierarchical agglomerative clustering** starts with every item as its own cluster and joins the two closest clusters at each step until one cluster remains. The record of those joins, drawn as a dendrogram, lets you choose how many groups to keep.

## In plain words

Suppose you have eight machines, each described by several measurements, and you want to know which ones behave alike. Cluster analysis groups items so that items in the same group are similar on all the measurements together, and items in different groups are not. It starts with every item alone, joins the two most alike, then the next two, and so on, and a tree drawing shows the order of the joins so you can choose how many groups to keep.

## When to use it

- You have several measurements on each of a set of machines, tools, lots or sites and want to see which behave alike.
- You want to group items for a decision: maintenance plans, supplier tiers, product families, test coverage.
- You do not know the groups in advance. If you do, and want a rule to assign new items, use [discriminant analysis](learn:discriminant-analysis).
- The number of items is modest (up to a few hundred), so a tree of joins is readable.

## How it works

**1. Standardize.** If the variables are in different units, convert each to z = (x − x̄)/s so that no variable dominates just because of its unit.

**2. Measure distance.** The usual choice is Euclidean distance between standardized items. Others include squared Euclidean, Manhattan (the sum of the absolute differences) and Pearson distance, which divides each squared difference by its variable's variance, a way of standardizing inside the distance.

**3. Choose a linkage**, the rule for the distance between two clusters:

- **Single linkage:** the closest pair of members. Tends to form long chains.
- **Complete linkage:** the farthest pair. Gives compact clusters of similar size.
- **Average linkage:** the average of all pairwise distances. A common compromise, used in this example.
- **Ward's method:** joins the pair that least increases the total within-cluster sum of squares. Gives compact, even clusters.
- **Centroid and median linkage:** the distance between the clusters' centers, the median method weighing both clusters alike whatever their sizes. A later join can come at a smaller distance than an earlier one, which makes the tree harder to read.
- **McQuitty's linkage:** the new cluster's distance to another is the plain average of the two joined clusters' distances to it.

All of these follow one recursion, Lance and Williams's (1967), which updates the distances after each join from the distances before it. Ward's, centroid and median linkage have their textbook meaning on squared Euclidean distances.

**4. Join step by step.** At each step, join the two closest clusters and record the distance at which they joined. Some programs also report a similarity level, 100 × (1 − d / d_max), where d_max is the largest distance between any two items.

**5. Cut the tree.** Look for a large jump in the joining distance. Stopping just before the jump gives clusters that are tight inside and far apart.

## How to do it in StatLab

1. Put each measurement in its own numeric column, one row per item, and, if you like, a column naming each item (a die, a lot, a supplier).
2. Choose **Stat › Multivariate › Cluster observations…**, pick 2 to 50 **Variables** and, optionally, the **Observation labels**. Tick **Standardize the variables** when they are in different units.
3. Pick the **Distance** (Euclidean, squared Euclidean, Manhattan, Pearson or squared Pearson) and the **Linkage** (single, complete, average, centroid, median, McQuitty or Ward).
4. Under **Final partition**, give the **Number of clusters** to keep, or a **Similarity level**: StatLab then carries out the joins in order while their similarity is at least that level.
5. Press **OK**. StatLab lists every join with its similarity and distance levels, the clusters joined, the new cluster's number and its size, and draws the dendrogram with the final clusters in color and the cut as a dashed line. For the final partition it gives each cluster's size, its within-cluster sum of squares and the average and largest distance of its members from its centroid, the centroids (and, when standardized, each cluster's means in the data's units), the distances between the centroids and each item's cluster. A row with a missing value in a chosen column is left out, and the result says how many.

StatLab starts from single linkage, Euclidean distance, no standardizing and one cluster, as common quality software does. Two things to know when comparing the two. When two joins are tied (their distances within 10⁻¹² of the largest distance apart), StatLab joins the pair with the lowest row numbers first, and the new cluster keeps the smaller number; common quality software does not say how it breaks ties, so with tied distances its joins can come in another order. And Ward's, centroid and median linkage are worked by the Lance-Williams recursion on whichever distance is chosen, as common quality software does too; on a distance other than squared Euclidean they lose their textbook meaning, and a join can pass the largest distance between two items, which gives a similarity below 0.

## Example

An extrusion plant runs eight dies for the same profile. To plan maintenance, the engineer summarizes each die over the last month by its average wall-thickness deviation, surface roughness and output rate:

| Die | Wall deviation (mm) | Roughness Ra (µm) | Output (kg/h) |
| --- | --- | --- | --- |
| D1 | 0.046 | 0.92 | 413 |
| D2 | 0.079 | 1.18 | 448 |
| D3 | 0.021 | 1.07 | 424 |
| D4 | 0.113 | 1.75 | 376 |
| D5 | 0.052 | 0.72 | 405 |
| D6 | 0.082 | 0.97 | 465 |
| D7 | 0.082 | 1.15 | 460 |
| D8 | 0.116 | 1.48 | 385 |

Each variable is standardized (means 0.0739 mm, 1.155 µm and 422.0 kg/h; standard deviations 0.0328 mm, 0.326 µm and 33.4 kg/h). With Euclidean distance and average linkage, the joins are:

| Step | Joined | Distance | Clusters left |
| --- | --- | --- | --- |
| 1 | D2 + D7 | 0.382 | 7 |
| 2 | D1 + D5 | 0.683 | 6 |
| 3 | (D2, D7) + D6 | 0.698 | 5 |
| 4 | D4 + D8 | 0.874 | 4 |
| 5 | (D1, D5) + D3 | 1.244 | 3 |
| 6 | (D1, D3, D5) + (D2, D6, D7) | 2.041 | 2 |
| 7 | all | 3.193 | 1 |

```chart
{"type": "lines", "title": "Joining distance at each step (average linkage)", "x": ["7", "6", "5", "4", "3", "2", "1"], "series": [{"name": "Joining distance", "y": [0.382, 0.683, 0.698, 0.874, 1.244, 2.041, 3.193]}], "xLabel": "Clusters after the join", "yLabel": "Distance"}
```

The distance climbs slowly to 1.244 and then jumps to 2.041. Stopping at three clusters:

| Cluster | Dies | Wall deviation | Roughness | Output |
| --- | --- | --- | --- | --- |
| 1 | D1, D3, D5 | 0.040 mm | 0.90 µm | 414 kg/h |
| 2 | D2, D6, D7 | 0.081 mm | 1.10 µm | 458 kg/h |
| 3 | D4, D8 | 0.115 mm | 1.62 µm | 381 kg/h |

Cluster 1 holds accurate, smooth dies at normal output. Cluster 2 runs faster but with more wall deviation, likely a speed setting worth reviewing. Cluster 3 is worse on all three measures: the worn dies, first in line for refurbishment. Complete and single linkage give the same three clusters on these data, which adds confidence. In StatLab, these choices (standardized, Euclidean, average linkage, 3 clusters) give the same joins, with similarity levels from 89.9034 for D2 and D7 down to 15.4993 for the last join.

## How to read the results

### In plain words

The dies fall into three groups. Three dies are accurate and smooth at normal output. Three run faster but with walls that vary more, which points to a speed setting worth reviewing. The last two, D4 and D8, are worse on all three measures: they are the worn dies and first in line for refurbishment. The groups stayed the same when the joining rule changed, which makes them more believable.

### The details

- **Look for the big jump in joining distance.** It marks the natural number of clusters.
- **Profile each cluster in original units.** Means of each variable per cluster turn the grouping into an engineering story.
- **Check stability.** Rerun with another linkage or distance. Clusters that survive the change are real; those that do not are fragile.
- **Remember that clustering always finds clusters.** Even random data produce a tree. Ask whether the groups make physical sense.

## Common mistakes

- **Clustering unstandardized data.** Output in kg/h, with values in the hundreds, would decide the clusters alone.
- **Choosing the number of clusters before looking.** Let the joining distances and the meaning of the groups guide you.
- **Including redundant variables.** Three nearly identical roughness measures count roughness three times. Use [variable clustering](learn:cluster-variables) or [principal components](learn:principal-components) first.
- **Trusting single linkage blindly.** It can chain dissimilar items together through a series of close neighbors.

## Frequently asked questions

### What is a dendrogram?

A tree diagram of the joins: items along one axis, joining distance (or similarity) along the other. Each join is a bar at the height where two clusters merged. Cutting the tree at a height gives the clusters.

### Which linkage should I use?

Average linkage and Ward's method are good defaults. Use complete linkage for compact, similarly sized groups. Avoid single linkage unless you are looking for chains or outliers.

### How is this different from k-means?

K-means needs the number of clusters in advance and moves items between clusters to minimize within-cluster spread. Hierarchical clustering builds the whole tree, so you can choose the number afterwards, but an item cannot change cluster once joined.

### Can I cluster observations with categorical variables?

Not with Euclidean distance. Use a distance designed for mixed data, such as Gower's distance, or recode the categories carefully.
