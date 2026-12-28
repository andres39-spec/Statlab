---
title: Random forest: bagging, feature sampling and out-of-bag error
description: How a random forest averages decision trees grown on bootstrap samples with random subsets of inputs, how out-of-bag error works, and how to read importance.
slug: random-forest
category: predictive
tools: stat.predictive.random-forest
related: decision-tree, gradient-boosting, automated-model-comparison, regression-analysis, bootstrap-one-sample
updated: 2026-12-28
---

A **random forest** is a collection of [decision trees](learn:decision-tree), each grown on a bootstrap sample of the rows and allowed to choose each split from only a random subset of the inputs. The forest predicts by averaging the trees: their means for a measured outcome, their shares of each class for a class, whose largest wins. Averaging cancels most of the instability of a single tree, and the rows each tree did not see give a built-in estimate of the prediction error, called the out-of-bag error.

## In plain words

A single decision tree, a chain of yes-or-no questions that leads to a prediction, can change a lot if the data change a little. A random forest grows hundreds of trees, each on a slightly different draw of the rows and with a random few inputs to choose from at each question, and averages their answers, the way a crowd's average guess beats most single guesses. The rows each tree never saw give an honest check of how well it predicts.

## When to use it

- You have tabular process data with several to many inputs and want good predictions with little tuning.
- The relationships may be nonlinear, with thresholds and interactions you cannot specify in advance.
- You want to rank inputs by how much they help prediction, as a guide to which ones deserve a designed experiment.
- You have at least a few hundred rows. With a few dozen, a regression model or a single small tree is easier to trust.

## How it works

1. **Bootstrap.** Draw n rows with replacement from the n rows of data. Some rows appear twice or more; about 37% do not appear at all.
2. **Grow a tree with feature sampling.** At every split, choose the best split among only m randomly picked inputs, not all p. Trees are grown deep, stopping at a small minimum leaf size.
3. **Repeat and average.** Grow B trees this way. The forest's prediction is their average; for a class, it is the class with the largest average share. (Breiman's first description, in "Random forests", Machine Learning 45, 2001, lets each tree cast one vote instead, which says less about how sure the forest is.)

```formula
Prediction(x) = (1/B) Σ treeᵦ(x)
Share of rows left out of a bootstrap sample = (1 − 1/n)ⁿ ≈ e⁻¹ ≈ 0.368
Var(average of B trees) = ρσ² + (1 − ρ)σ² / B
```

The last line explains the design. σ² is the variance of one tree's prediction and ρ the correlation between trees. More trees shrink only the second term; the first stays. Feature sampling lowers ρ: when strong inputs are not always available, the trees take different shapes, and their errors cancel better. Common starting values are m ≈ p/3 for a measured outcome and m ≈ √p for a class.

**Out-of-bag (OOB) error.** For each row, average the predictions of only the trees whose bootstrap sample left that row out, and compare with the actual value. This behaves like cross-validation without refitting.

**Permutation importance.** For each tree, shuffle one input among its out-of-bag rows and predict them again. If the forest relies on the input, its out-of-bag error grows a lot; if it does not, the error stays where it was, give or take luck. The luck can be measured, so an input whose importance is within about two standard errors of 0 has not been told apart from noise. And with many inputs one of them passes that mark by luck: with a dozen that say nothing, up to a third of simulated forests had one that did. So StatLab weighs them all together (Holm's method on one-sided t tests, below 0.025), after which it was at most 9 in 100, and marks an input that passes only by itself with "perhaps".

**Impurity importance** adds up how much an input's questions sorted out the rows the trees were grown on. It comes free, but it is never 0, not even for pure noise, and it favors inputs with many distinct values.

**Partial dependence.** Set one input to the same value in every row, average the forest's predictions, and repeat along its range: the curve shows the shape of the effect the forest found.

## How to do it in StatLab

Put one row per part, batch or test, with the outcome in one column and everything known about it in others. Choose **Stat › Predictive Analytics › Random forest**, then:

- the **Response**: a column of text is a class, a column of numbers a measurement, unless you tick **These numbers name classes**;
- the **Continuous predictors** and the **Categorical predictors**, up to 200 in all. Rows, trees and predictors share one limit: with 10 predictors, 300 trees take about 36,000 rows, and 100 trees the most there can be, 100,000;
- **How to judge the forest**: by the out-of-bag rows (recommended), in turns, or by a share of the rows held back. If several rows come from the same batch, name its column under **Rows that belong together**: each tree then draws whole batches, and no row is judged by a tree that knows its batch;
- the number of trees, m and the smallest leaf, or leave them empty for the usual ones: 300 trees, m = p/3 and leaves of 5 rows for a measurement, m = √p and leaves of 1 for a class;
- for classes, **What counts the same**: every row, or every class, so that a rare one is not ignored. The second needs larger leaves to do its work, about a twentieth of the rows: in simulations of a rare defect with 400 rows it caught 4% of them with leaves of a single row, less than the 7% of a forest that counts every row the same, and 45% with leaves of 20, at the price of more false alarms. What the forest gives then is a score for ranking rows, not a chance, and StatLab calls it one.

A row with its predictors but no response is predicted, with the middle 90% of the trees' answers beside it. That range says how much the trees disagree. It is not a prediction interval: a new part also varies on its own, so many more than 10% of new parts fall outside.

StatLab prints the accuracy out of bag beside that on the forest's own rows, that of a tree alone and that of always giving the commonest answer or the average, the error as trees are added, each input's importance with whether it stands out from chance, the dependence on the leading ones, the fit against the actual values (or the table of true against predicted classes and the ROC curve), and the largest misses.

When comparing with other software, expect small differences from chance, since every program draws its own samples, and these from method. Common quality software tries √p inputs for a measured outcome too, and stops splitting small groups rather than setting a smallest leaf; it lets the trees vote for a class; and it works out permutation importance from the mean squared error, tree by tree, where StatLab shuffles in every tree, averages the whole forest again and gives the fall in its R². An input that other trees make up for loses less that way, so the order can differ too. In StatLab a part drawn twice into a sample counts as two toward the smallest leaf; some programs count it once, which makes their leaves larger.

## Example

A die-casting cell makes aluminum pump housings. The records of 400 of them, 40 melts of 10, give the porosity (%) and seven inputs: squeezing pressure, metal temperature, die temperature, plunger speed, dwell, humidity and the cavity of the die (A to D). They are in **Help › Examples › Which castings will leak?**, so you can follow along. Porosity averages 1.45% with a standard deviation of 0.75%. The data are simulated, so the truth is known: a pressure below 62 MPa adds 1.7 points of porosity; above it, a plunger faster than 3.4 m/s adds 1.3 points, but only in cavities B and D; the metal's temperature and the dwell add a little; the die's temperature and the humidity nothing.

A forest of 300 trees with the usual settings, 2 inputs tried at each split and at least 5 housings per leaf, whole melts drawn together (seed 1), gives an **OOB RMSE of 0.312 points and an OOB R² of 0.828**. Its trees, each judged alone on its own out-of-bag rows, reach only 0.521 points. On average 36.7% of the rows were out of bag for each tree, as theory says.

```chart
{"type": "lines", "title": "Out-of-bag error versus number of trees, porosity of 400 castings", "x": ["9", "15", "30", "51", "75", "99", "150", "201", "249", "300"], "series": [{"name": "2 inputs per split", "y": [0.3744, 0.3437, 0.3335, 0.3306, 0.3231, 0.3203, 0.3245, 0.3173, 0.3152, 0.3121]}, {"name": "All 7 inputs per split (bagging)", "y": [0.266, 0.2562, 0.2483, 0.2479, 0.2453, 0.2442, 0.2434, 0.2425, 0.2423, 0.2421]}], "xLabel": "Number of trees", "yLabel": "OOB RMSE (%)"}
```

The error falls fast and then flattens: from 99 trees to 300 it gains less than 0.01 points. The number of inputs per split matters more:

| Inputs per split (m) | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OOB RMSE (points) | 0.445 | 0.312 | 0.270 | 0.246 | 0.240 | 0.240 | 0.242 |

Here three inputs carry nearly all the signal, so with m = 1 or 2 many splits are forced onto weak ones. From m = 5 the error is as low as it gets, and plain bagging (m = 7) is close behind. With m = 5 the OOB R² is 0.898. A [decision tree](learn:decision-tree) of only 5 leaves, judged on whole melts it had not seen, reaches 0.878: when a few sharp rules explain the data, one tree comes close, and it can be read.

Permutation importance (how many points of R², out of 100, are lost when the input is shuffled, with m = 2):

```chart
{"type": "bar", "title": "Permutation importance of each input", "categories": ["Pressure", "Speed", "Cavity", "Metal", "Dwell", "Die", "Humidity"], "values": [60.0, 19.7, 14.1, 2.3, 1.3, -0.1, -0.5], "yLabel": "Fall in OOB R² (points)"}
```

The first five stand out from chance, even with all seven weighed together, and they are exactly the five that matter in the simulation. The die's temperature and the humidity come out a hair below 0: shuffling them made the forest no worse, so nothing says they matter.

## How to read the results

### In plain words

The forest predicts how porous a housing will be, and on housings its trees had never seen it is usually off by about 0.31 points. Always giving the average would be off by about 0.75, and one of its trees alone by 0.52, so the crowd does much better than its members. More trees than 300 would hardly help; letting each question choose among 5 of the 7 records does, and brings the miss down to 0.24. The records that help most are, in order, the pressure, the plunger's speed and the cavity. The humidity, which the floor blamed, helps no more than luck would. That ranking says what helps to predict, not what causes the pores: try the pressure and the speed on purpose, high and low, before changing the line.

### The details

- **OOB error is the honest number.** On its own rows this forest has an R² of 0.922, against 0.828 out of bag; the first says little.
- **A flat OOB curve means enough trees.** More trees cost time, never accuracy.
- **Importance is about prediction, not cause.** Two correlated inputs share importance, and an input can rank high because it tracks the real cause. Read it with its standard error: the metal's 2.3 points have one of 0.6, the humidity's −0.5 one of 0.3.
- **To see the shape of an effect,** look at the partial dependence: the pressure's is a cliff between 61 and 62 MPa, not a slope.

## Common mistakes

- **Treating repeated measurements as independent rows.** If each part was measured three times, copies of the same part land both in and out of the bootstrap sample, and the OOB error looks far better than it is. Average the repeats first, or name the part's column under **Rows that belong together**. The same goes for parts of one batch.
- **Extrapolating.** A forest predicts a flat value beyond the range of the data. StatLab marks such rows.
- **Tuning m and the leaf size on the OOB error and then reporting that same error.** It becomes slightly optimistic; confirm on held-out data.
- **Reading a wiggle as a peak.** Beyond a step, a forest's curve wavers with the few rows there. Look for a rise and a fall that are both large against the whole curve.
- **Trusting split-count or impurity importance with mixed inputs.** It favors inputs with many distinct values. Prefer permutation importance.

## Frequently asked questions

### How many trees do I need?

Enough for the OOB curve to flatten: here about 100. Use a few hundred if computing time is cheap, which makes importance values more stable.

### Can a random forest overfit?

Adding trees does not increase the error. The trees themselves can fit noise, so a very small leaf size with noisy data can hurt; a minimum leaf size of about 5 is a common starting point for a measured outcome.

### What is the difference between bagging and a random forest?

Bagging uses all p inputs at every split (m = p). A random forest uses m < p to make the trees less alike. When few inputs carry the signal, as in the example, bagging can do better than the usual m.

### Can I get rules out of a forest?

Not directly; it is hundreds of trees. Use importance and partial dependence plots, or grow a [decision tree](learn:decision-tree) on the same data and compare its error with the forest's: if it is close, take the tree.
