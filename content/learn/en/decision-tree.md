---
title: Decision tree: how splits, impurity and pruning work
description: How a decision tree chooses its splits with Gini impurity, why it needs pruning, and how to read one, with a worked heat-seal example you can follow by hand.
slug: decision-tree
category: predictive
tools: stat.predictive.decision-tree
related: random-forest, gradient-boosting, automated-model-comparison, binary-logistic-regression, regression-analysis
updated: 2026-12-28
---

A **decision tree** predicts an outcome by asking a sequence of yes/no questions about the inputs, such as "is the seal temperature at or below 167 °C?". Each answer leads either to another question or to a leaf, which gives the prediction: the most common class for a pass/fail outcome, or the average for a measured one. Trees are easy to read and find interactions and thresholds without being told where to look. A single tree is also unstable, which is why a [random forest](learn:random-forest) and [gradient boosting](learn:gradient-boosting) combine many of them.

## In plain words

A decision tree works like a game of twenty questions. To predict whether a pouch will leak, it asks one yes-or-no question about the settings, such as "is the seal temperature 167 °C or lower?", then another question depending on the answer, until it reaches an end with its prediction. The computer picks each question so that the groups it makes are as pure as possible, all leaks on one side and all passes on the other. The result reads as a short list of plain rules.

## When to use it

- You have process records with many candidate inputs and want readable rules, such as "leaks happen when the temperature is low or the dwell is short".
- The outcome is a class (pass/fail, defect type) or a measurement, and the inputs mix numbers and categories.
- You suspect thresholds and interactions that a straight-line model would miss.
- You want a first look at which inputs matter before planning a designed experiment.

It is a poor choice when you need smooth predictions, precise effect sizes or results from a few dozen rows that must hold up exactly.

## How it works

**Choosing a split.** For every input and every threshold between two consecutive observed values, the tree divides the rows into two groups and measures how mixed each group still is. For a class outcome the usual measure is the Gini impurity; for a measured outcome it is the sum of squared errors around each group's mean.

```formula
Gini of a node = 1 − Σ pₖ²        (two classes: 2p(1 − p))
Impurity after a split = (n_L · G_L + n_R · G_R) / n
```

The split with the lowest impurity after splitting wins. A pure node (all one class) has Gini 0; a 50/50 node has Gini 0.5.

**Growing.** The same search repeats inside each new group until a stopping rule applies: a maximum depth, a minimum number of rows per leaf, or no split that improves the impurity enough.

**Pruning.** A tree grown until every leaf is pure fits the training data perfectly and new data badly. Cost-complexity pruning trades error against size:

```formula
Cost(T) = R(T) + α · (number of leaves)
```

R(T) is the training error. For each α, the best tree is the one with the lowest cost; α = 0 keeps the full tree and a large α leaves only the root. α is chosen by cross-validation, as in [automated model comparison](learn:automated-model-comparison).

**Choosing the size.** The rows are dealt into ten parts. Each part in turn is set aside, a tree is grown and pruned on the other nine, and it predicts the part it never saw. Added up, those errors say how a tree of each size does on rows it has not met. The size with the smallest error wins only narrowly, as a rule, so the usual advice (Breiman, Friedman, Olshen and Stone, *Classification and Regression Trees*, 1984) is the **one-standard-error rule**: take the smallest tree whose error is within one standard error of the smallest.

**Judging the tree.** The rows that chose the size cannot also judge the tree fairly: the smallest of several errors is partly luck. So StatLab does the whole job again for each part. With that part aside, it grows the tree and chooses its size on the others, by the same ten turns among them, and only then lets the part judge. The accuracy it reports comes from there, and so does the comparison that matters: the same rows with one answer for all of them. The tree counts as better than that simple guess only when its gain, averaged over the rows, is more than twice its standard error. On columns that say nothing that happened in at most 4 of 100 simulated sets of each kind; short of it, StatLab says that luck could explain the rules.

**Missing values.** A row that lacks the value a question asks about still has to go one way. StatLab learns which: at each question it tries sending the rows with a gap to either side and keeps the better one, and "is the value there at all?" is a question of its own.

## How to do it in StatLab

Put one row per part, batch or test, with the outcome in one column and everything known about it in others. Choose **Stat › Predictive Analytics › Decision tree**, then:

- the **Response**: a column of text is a class, a column of numbers a measurement, unless you tick **These numbers name classes** (for 0 and 1, or defect codes);
- the **Continuous predictors** and the **Categorical predictors**, up to 50 in all. With 10 parts, the rows times the predictors can come to about 350,000, such as 35,000 rows of 10 predictors (1,250,000 with 5 parts, and never more than 100,000 rows);
- for classes, **How common each class is**: as in these rows, all alike (which makes a miss of a rare class count as much as one of a common class), or chances of your own. Then a leaf can answer with a class that only a few of its rows were, so read the counts beside each rule: how many of the rows like that were what;
- **How to judge the tree**: in turns, with 10 parts unless you change it, or by a share of the rows held back, while turns among the others choose the size. If several rows come from the same batch, name its column under **Rows that belong together**, or rows of one batch will vouch for one another;
- the **Size of the tree**: the smallest within one standard error of the best, the one with the smallest error, or at most a number of leaves you give.

A row with its predictors but no response is predicted, with a warning where a predictor lies outside what the tree has seen.

StatLab prints the tree itself, the rule of each leaf with its rows, the accuracy on rows it had not seen beside that of always giving the commonest answer and that on the tree's own rows, how far the gain stands above luck, the table of true against predicted classes and the ROC curve (or R², the typical error and a plot of the fit against the actual values), the error of each size, and each predictor's importance.

Three things to know when comparing with other software. Missing values: common quality software often uses *surrogate splits*, where a second input stands in for the missing one, so trees can part from StatLab's when there are gaps. Size: a tree chosen by the smallest error rather than by the one-standard-error rule is usually larger. Chance: the parts are dealt at random, so two programs, or two seeds, can disagree on the error by about its standard error, and sometimes on the size.

## Example

A packaging line makes heat-sealed pouches. Records for 20 pouches give the seal temperature, the dwell time and the result of a leak test.

| Temp (°C) | Dwell (s) | Result | Temp (°C) | Dwell (s) | Result |
| --- | --- | --- | --- | --- | --- |
| 158 | 0.8 | Leak | 175 | 0.5 | Leak |
| 161 | 0.6 | Leak | 176 | 0.9 | Pass |
| 163 | 0.9 | Leak | 178 | 0.6 | Pass |
| 164 | 0.7 | Leak | 179 | 0.4 | Leak |
| 166 | 0.8 | Leak | 181 | 0.5 | Pass |
| 168 | 0.9 | Pass | 182 | 0.7 | Pass |
| 169 | 0.6 | Leak | 184 | 0.5 | Leak |
| 171 | 0.8 | Pass | 185 | 0.9 | Pass |
| 172 | 0.4 | Leak | 187 | 0.6 | Pass |
| 174 | 0.7 | Pass | 189 | 0.8 | Pass |

**Root.** 10 leaks in 20 pouches: Gini = 2 × 0.5 × 0.5 = 0.5.

**First split.** Scanning all 19 temperature thresholds, the best is 167 °C: the 5 pouches below it all leak (Gini 0), and the 15 above it have 5 leaks (Gini 2 × ⅓ × ⅔ = 0.444). The impurity after the split is 15/20 × 0.444 = 0.333. The best dwell split at this stage, 0.55 s, only reaches 0.44, so temperature goes first.

```chart
{"type": "lines", "title": "Gini impurity after splitting on seal temperature", "x": ["159.5", "162", "163.5", "165", "167", "168.5", "170", "171.5", "173", "174.5", "175.5", "177", "178.5", "180", "181.5", "183", "184.5", "186", "188"], "series": [{"name": "Impurity after split", "y": [0.4737, 0.4444, 0.4118, 0.375, 0.3333, 0.4048, 0.3626, 0.4167, 0.3737, 0.42, 0.3737, 0.4167, 0.4505, 0.4048, 0.44, 0.4688, 0.4118, 0.4444, 0.4737]}], "xLabel": "Temperature threshold (°C)", "yLabel": "Weighted Gini"}
```

**Second split.** Inside the 15 pouches above 167 °C, the best split is dwell at 0.55 s: 5 pouches with 4 leaks and 10 with 1 leak, an impurity of 0.227 against 0.444 before. The best temperature split in this branch only reaches 0.389.

The tree reads:

- Temperature ≤ 167 °C → leak (5 of 5 leaked)
- Temperature > 167 °C and dwell ≤ 0.55 s → leak (4 of 5)
- Temperature > 167 °C and dwell > 0.55 s → pass (9 of 10 passed)

It misclassifies 2 of the 20 pouches: one that passed at 181 °C and 0.5 s, and one that leaked at 169 °C and 0.6 s.

**Pruning.** The training error is 10/20 = 0.50 for the root alone, 5/20 = 0.25 for the one-split tree and 2/20 = 0.10 for the three-leaf tree. The three-leaf tree has the lowest cost while α < (0.25 − 0.10)/1 = 0.15; above that the one-split tree wins, and above 0.25 the root alone. With real data, choose α by cross-validation rather than by eye.

**What StatLab prints.** Asked for at most 3 leaves, StatLab draws this very tree, with 2 of the 20 pouches wrong, 10%. Judged in ten turns on the pouches each tree had not seen (seed 1), it gets 7 of 20 wrong, 35%, against 50% for always guessing the same answer: that is the figure to believe. Even so, the gain of 15.0 points has a standard error of 10.9, so StatLab says that luck could explain it. Left to choose the size itself, StatLab stops at the first question, whose error in the table of sizes, 40%, is within one standard error (10.7 points) of the 35%. But when the size, too, is chosen without the pouches that judge it, the trees get 11 of 20 wrong, no better than guessing, and StatLab says so before anything else. The rules may well be right; twenty pouches cannot show it.

## How to read the results

### In plain words

Follow the tree from the top. Pouches sealed at 167 °C or lower all leaked, 5 of 5. Above that, the time the sealing jaws stay closed decides: at 0.55 seconds or less, 4 of 5 leaked; longer than that, 9 of 10 passed. So the rule is to keep the temperature above 167 °C and the closing time above 0.55 seconds. Notice that the closing time only matters once the temperature is high enough: the effect of one setting depends on the other, and the tree found that by itself. Each end holds only a handful of pouches, and on pouches it had not seen the tree did better than a plain guess by no more than luck allows. So take the rule as an idea to test with a planned trial, not as a reason to change the line.

### The details

- **Follow a path from the top.** Each leaf is a rule: here, keep the temperature above 167 °C and the dwell above 0.55 s.
- **The tree found an interaction.** Dwell matters only once the temperature is high enough. A tree shows this without anyone adding an interaction term.
- **Look at the counts in each leaf.** "4 of 5" is much weaker evidence than "9 of 10", and both are small.
- **Believe the error on rows held out.** 10% on its own pouches, 35% on pouches it had not seen, and a gain of 15.0 ± 10.9 points on guessing: under twice its standard error.
- **Thresholds are midpoints.** 167 °C means "somewhere between 166 and 168 °C, where we have no data".

## Common mistakes

- **Believing rules found in noise.** A tree finds rules in any table, even one of random numbers. Look first at whether it beats the simple guess on rows it had not seen by more than luck.
- **Growing a deep tree with no pruning.** With 20 rows a tree can classify every pouch correctly and still predict new pouches poorly.
- **Reading the tree as cause and effect.** With process records, an input that tracks the real cause (such as line speed changing with temperature) can take its place in the tree. Confirm with a designed experiment.
- **Judging the tree by training accuracy.** Use cross-validation or a holdout set.
- **Using accuracy with rare defects.** At a 1% defect rate, a tree that predicts "pass" for everything is 99% accurate and useless. Look at how many defects it catches, which StatLab says beside what always answering "pass" would get right.

## Frequently asked questions

### Gini or entropy?

They usually give the same or very similar trees. Entropy is −Σ pₖ log pₖ. Both reward splits that make nodes purer even when the majority class does not change, which plain misclassification rate does not.

### How is a regression tree different?

Only in the impurity and the leaf value: it splits to reduce the sum of squared errors, and each leaf predicts the mean of its rows.

### Why did my tree change when I added a few rows?

Trees are unstable: if two splits are almost tied, a few rows decide which one wins, and everything below it changes. Averaging many trees fixes this, at the cost of readability.

### What happens to rows with missing values?

They are used. Each question sends the rows that lack its value to the side that proves better for them, and a new row with the same gap follows the same way. Only a row with no response, or with no predictor at all, stays out of the growing.

### Is the most important input the cause?

Not by itself. Importance adds up how much an input's questions sorted out these rows. It favors inputs with many different values, and two inputs that move together share it by luck. Take it as a list of what to test first.

### Can a tree use categorical inputs?

Yes. A split sends some categories left and the rest right, such as "supplier A or C" against "supplier B".
