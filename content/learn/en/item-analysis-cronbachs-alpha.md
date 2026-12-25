---
title: Cronbach's alpha: how to calculate and interpret it
description: What Cronbach's alpha measures, how to calculate it by hand, how to read item-total correlations and alpha if item deleted, with a worked survey example.
slug: item-analysis-cronbachs-alpha
category: multivariate
tools: stat.multivariate.item
related: factor-analysis, correlation, attribute-agreement-analysis, principal-components
updated: 2026-12-02
---

**Item analysis** checks whether several questions (items) that are meant to measure the same thing, such as satisfaction with work instructions, hang together well enough to be added into one score. Its main statistic is **Cronbach's alpha**, a measure of internal consistency between 0 and 1 (it can even be negative when something is wrong). Alongside alpha, item analysis reports how each item correlates with the rest and what alpha would be without it, which points to items that do not belong or were scored the wrong way.

## In plain words

A survey often asks several questions meant to measure one thing, such as how good the work instructions are, and then adds the answers into one score. Item analysis checks whether those questions really pull together: if people who rate one question high also tend to rate the others high, the score is consistent. It gives one number between 0 and 1 for the whole set, and shows for each question whether it fits with the rest, which points to questions that are worded backward or measure something else.

## When to use it

- You built a questionnaire, audit checklist or rating form and want to sum several items into one score.
- You want to check that a set of items identified by [factor analysis](learn:factor-analysis) forms a consistent scale.
- You want to find weak, confusing or reverse-scored items before a survey goes plant-wide.
- You compare the reliability of a scale across groups, versions or translations.

## How it works

For k items, with item variances s²ᵢ and the variance s²_T of the total score (the sum of the items for each respondent):

```formula
α = k / (k − 1) · ( 1 − Σ s²ᵢ / s²_T )
```

If the items measure the same thing, they rise and fall together, the total varies much more than the items separately, and alpha approaches 1. If the items are unrelated, the total variance is close to the sum of the item variances and alpha is near 0.

Two item statistics help diagnose problems:

- **Corrected item-total correlation:** the correlation of each item with the sum of the other items. Low or negative values flag items that do not fit.
- **Alpha if item deleted:** alpha recomputed without that item. If it is clearly higher than the overall alpha, the item weakens the scale.

Alpha depends on the number of items and on their average correlation. **Standardized alpha** uses the average inter-item correlation r̄: α_std = k·r̄ / (1 + (k − 1)·r̄). It is useful when items have very different variances.

## How to do it in StatLab

Put one row per person (or part, or audit) and one column per item, with every item scored in the same direction: recode a reverse-worded item first with **Calc › Calculator** (6 − the answer, on a 1 to 5 scale). Choose **Stat › Multivariate › Item analysis**, pick 2 to 50 item columns, and tick **Standardize each item first** if the items are on different scales. Rows with a missing answer are left out, and StatLab says how many. StatLab gives Cronbach's alpha and the standardized alpha with the average correlation between items, each item's mean and standard deviation, the total's, the correlation and covariance matrices, and for each item left out in turn the total's mean and standard deviation without it, its correlation with the total of the others, its squared multiple correlation with the others, and alpha without it; an item whose removal would raise alpha is marked. With the items standardized, every result is worked from the correlation matrix, so alpha equals the standardized alpha. On the recoded data below it gives alpha 0.889, the same standardized alpha, and alpha without Q2 of 0.893, marked as the one item whose removal would raise it.

## Example

An assembly plant pilots new visual work instructions in one cell. Eight operators rate five statements from 1 (strongly disagree) to 5 (strongly agree):

- Q1: The instructions are easy to follow.
- Q2: The pictures show the right level of detail.
- Q3: I can find the step I need quickly.
- Q4: I trust that the instructions are current.
- Q5: I often have to ask someone what a step means.

| Operator | Q1 | Q2 | Q3 | Q4 | Q5 |
| --- | --- | --- | --- | --- | --- |
| 1 | 4 | 3 | 5 | 4 | 3 |
| 2 | 3 | 3 | 2 | 2 | 3 |
| 3 | 5 | 4 | 4 | 5 | 2 |
| 4 | 2 | 3 | 3 | 2 | 4 |
| 5 | 4 | 5 | 4 | 3 | 3 |
| 6 | 5 | 4 | 5 | 4 | 1 |
| 7 | 2 | 2 | 3 | 3 | 4 |
| 8 | 3 | 4 | 4 | 5 | 2 |

**First pass, as entered:** alpha = 0.335. The corrected item-total correlations show why:

```chart
{"type": "bar", "title": "Corrected item-total correlation before recoding Q5", "categories": ["Q1", "Q2", "Q3", "Q4", "Q5"], "values": [0.62, 0.476, 0.731, 0.538, -0.821], "yLabel": "Correlation with the other items"}
```

Q5 correlates −0.82 with the rest, and alpha without it would be 0.845. Q5 is not a bad item: it is **reverse-worded**. Agreeing with it is a bad sign, so it must be recoded before summing: new score = 6 − old score (1 becomes 5, 2 becomes 4, and so on).

**Second pass, with Q5 recoded** (Q5 becomes 3, 3, 4, 2, 3, 5, 2, 4):

- Item variances: 1.429, 0.857, 1.071, 1.429 and 1.071, which sum to 5.857.
- Total scores per operator: 19, 13, 22, 12, 19, 23, 12, 20, with variance 20.286.

```formula
α = 5/4 · (1 − 5.857 / 20.286) = 1.25 × 0.7113 = 0.889
```

| Item | Mean | SD | Corrected item-total r | Alpha if deleted |
| --- | --- | --- | --- | --- |
| Q1 | 3.50 | 1.195 | 0.828 | 0.841 |
| Q2 | 3.50 | 0.926 | 0.595 | 0.893 |
| Q3 | 3.75 | 1.035 | 0.729 | 0.866 |
| Q4 | 3.50 | 1.195 | 0.700 | 0.874 |
| Q5 (recoded) | 3.25 | 1.035 | 0.821 | 0.845 |

The scale is now consistent (α = 0.889). Q2 is the weakest item: dropping it would raise alpha only to 0.893, a negligible gain, and it covers a different aspect (picture detail), so the team keeps it. With only eight respondents, these numbers are rough; the plant will repeat the analysis when the survey covers all cells.

## How to read the results

### In plain words

At first the questions did not pull together, with a consistency of only 0.34. The culprit was question 5, which is worded the other way round: agreeing with it is a bad sign. Once its answers were flipped, so that a 1 counts as a 5 and so on, consistency rose to 0.89, comfortably above the usual 0.7 threshold for comparing groups. Question 2 fits least well, but dropping it would barely help and it covers its own topic, so it stays. With only eight operators, treat these numbers as rough, and repeat the check when the survey covers more people.

### The details

- **Common rules of thumb:** alpha of 0.7 or more is usually acceptable for comparing groups, 0.8 or more for decisions about individuals. Treat them as conventions, not laws.
- **Very high alpha (above about 0.95)** often means the items are near duplicates: you could ask fewer questions.
- **Read negative item-total correlations as a scoring problem first.** Reverse-worded items are the usual cause. A correlation only a little below 0 is another matter: items that have nothing to do with the rest land there by chance, so StatLab reads an item as scored the other way round only when its correlation is −0.2 or lower and at least 2/√n below 0, and otherwise says it does not follow the others.
- **Alpha is not evidence of one dimension.** A long scale can reach a high alpha while measuring two related things; check with factor analysis.

## Common mistakes

- **Forgetting to reverse-score.** As the example shows, a single unreversed item can drag alpha from 0.89 to 0.34.
- **Dropping items just to raise alpha.** Each deletion narrows what the scale covers; drop an item only if its content is also off.
- **Trusting alpha from tiny samples.** With fewer than about 30 respondents, alpha can move a lot from one sample to the next.
- **Using alpha for rater agreement.** To see whether inspectors agree on the same parts, use [attribute agreement analysis](learn:attribute-agreement-analysis) or a gage study instead.

## Frequently asked questions

### Can Cronbach's alpha be negative?

Yes. A negative alpha means the items, on average, correlate negatively, which almost always means some items need reverse scoring or the items do not measure one thing.

### Does more items mean a higher alpha?

For the same average correlation, yes. A 20-item scale with weak correlations can show a higher alpha than a 4-item scale with strong ones, so compare scales of similar length.

### What is the difference between alpha and standardized alpha?

Alpha uses the raw item variances; standardized alpha uses the correlation matrix, as if every item had a variance of 1. They are close when items have similar spreads. Here the average inter-item correlation after recoding is 0.616, which gives a standardized alpha of 0.889, the same as the raw value to three decimals.

### Is alpha the same as reliability?

Alpha is a lower bound on reliability under certain assumptions and is the most common estimate of internal consistency. Other measures, such as test-retest correlation, address stability over time.
