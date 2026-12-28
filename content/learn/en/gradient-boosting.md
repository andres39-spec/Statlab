---
title: Gradient boosting: learning rate, trees and early stopping
description: How gradient boosting adds small trees one at a time to correct earlier errors, and how the learning rate and number of trees interact, with an example.
slug: gradient-boosting
category: predictive
tools: stat.predictive.gradient-boosting
related: decision-tree, random-forest, automated-model-comparison, regression-analysis, binary-logistic-regression
updated: 2026-12-28
---

**Gradient boosting** builds a prediction as a sum of many small [decision trees](learn:decision-tree), each one fitted to the errors left by all the trees before it. A learning rate shrinks each tree's contribution so the model improves in small steps, and the number of trees is chosen where the error on held-out data stops falling. Tuned well, it is often among the most accurate methods for tabular process data; tuned badly, it memorizes the training data.

## In plain words

Gradient boosting makes a prediction by adding up many small decision trees, which are charts of yes-or-no questions, each one built to fix the mistakes the earlier ones left behind. It is like a team of editors, each correcting what the previous ones missed, with each correction kept small so nobody overdoes it. Stop too early and mistakes remain; keep going too long and it starts memorizing the quirks of the data it learned from instead of the real pattern. So the number of trees is chosen on rows held back from the learning, and other rows held back tell how good the predictions really are.

## When to use it

- You need the best prediction you can get from process data, for example to predict a lab result from in-line measurements before the lab reports it.
- The effects are nonlinear and include interactions.
- You have at least some hundreds of rows, or enough to cross-validate.
- You have already tried a simpler model and want to know how much accuracy is left on the table. See [automated model comparison](learn:automated-model-comparison).

It is not the tool for finding causes. For that, change the settings on purpose in a [designed experiment](learn:doe-explained).

## How it works

```formula
F₀(x) = ȳ
For m = 1, 2, …, M:
    rᵢ = yᵢ − Fₘ₋₁(xᵢ)                (current residuals)
    fit a small tree hₘ to the residuals rᵢ
    Fₘ(x) = Fₘ₋₁(x) + η · hₘ(x)
```

For squared-error loss, the residuals are the negative gradient of the loss with respect to the predictions, which gives the method its name. For a pass/fail outcome the same idea uses the log loss: each tree fits its gradient, and the model's output is a log-odds. With three or more classes there is one tree for each class in every round.

These settings control the fit:

- **Learning rate η** (shrinkage), usually 0.01 to 0.3. Small steps need more trees but usually generalize a little better.
- **Number of trees M.** Too few and the model underfits; too many and it starts fitting noise. It is chosen by early stopping: track the error on held-out rows and keep the number of trees where it is lowest.
- **Tree depth.** A tree of depth d can represent interactions among up to d inputs. Depths of 2 to 4 are typical.
- **Minimum leaf size,** and a random share of the rows for each tree (Friedman's stochastic gradient boosting, 2002), both of which damp overfitting.

## How to do it in StatLab

**Stat › Predictive Analytics › Gradient boosting…** asks for the column to predict (a measurement, or 2 to 10 classes) and up to 50 predictors, in numbers or in categories. The rest has usual values: at most 300 trees, a learning rate of 0.1, trees 3 questions deep, at least 5 rows in a leaf, and half the rows, drawn at random, for each tree.

- **How to judge the model.** Up to 2,000 rows StatLab cross-validates in 5 parts; above that it holds back 30% of the rows. If several rows come from the same part, batch or day, name that column under **Rows that belong together**, so that they stay on the same side.
- **How many trees.** The number with the least error on rows held back is kept. The accuracy StatLab reports does not use the rows that chose the number: in cross-validation each part's number of trees is chosen on the other parts alone.
- **Rows to predict.** Type the predictors of a new row below the data and leave its response empty.

It prints the accuracy on rows held back beside that of the simple guess (the mean, or each class's share), the error by the number of trees, how much each predictor matters in two ways, the average prediction along the most important ones, whether the strongest pair of them works together, the rows it misses most and the predictions.

## Example

A line seals pouches by heat, and the peel strength of the seal (N) is measured on 60 pouches at different seal temperatures (°C), dwell times (s) and pressures (bar). The data are simulated, with noise of standard deviation 0.8 N. Each group of four numbers is one pouch: temperature, dwell, pressure and strength, read along the lines.

```
187 1.2 2.0 13.0    155 1.4 3.0 20.3    173 0.8 2.5 19.0    154 1.0 4.0 10.3    160 1.4 3.5 20.9
157 0.8 3.0 6.7     146 0.8 3.0 3.4     158 1.4 3.0 18.6    133 1.0 4.0 5.4     136 1.0 2.0 4.0
145 1.2 3.0 7.3     162 1.0 3.5 17.7    153 1.4 3.0 19.2    182 1.2 4.0 16.7    164 0.6 4.0 6.5
144 0.6 4.0 4.0     159 1.0 3.0 14.7    174 1.4 4.0 20.4    139 0.6 2.0 3.2     169 1.2 3.5 20.5
181 1.2 2.5 17.7    150 1.2 2.5 11.9    130 1.4 3.5 2.5     185 0.6 3.5 14.8    137 1.0 4.0 6.1
152 1.4 2.5 18.3    186 0.8 4.0 13.0    168 0.6 4.0 10.2    147 1.0 2.5 4.5     149 0.6 2.0 3.6
184 0.8 3.5 14.7    166 1.4 4.0 20.4    134 1.2 3.0 3.9     151 1.4 2.0 19.1    159 1.4 2.0 19.7
131 1.4 2.5 4.0     141 0.8 3.5 3.8     176 1.0 2.5 18.2    172 1.2 2.0 20.0    179 0.8 3.5 16.4
177 1.4 3.5 17.6    188 0.6 2.0 14.1    156 1.4 3.0 19.7    178 1.2 2.5 18.0    163 0.8 3.0 12.4
132 1.2 2.0 3.8     171 1.0 3.5 19.6    142 1.4 2.5 12.3    140 1.4 3.0 10.0    165 0.8 3.0 13.3
135 1.0 3.5 4.7     138 0.8 2.0 3.5     161 1.2 2.5 18.7    170 1.2 3.5 19.2    175 1.4 3.5 19.2
148 1.4 2.5 18.9    183 1.4 2.0 14.6    143 1.4 3.5 13.3    167 1.4 3.0 18.3    180 0.6 3.5 16.1
```

Two rows with no strength are added below them, to be predicted: 165 °C, 1.0 s and 3.0 bar; and 195 °C, 1.4 s and 2.0 bar.

**One step by hand.** The starting prediction is the mean, F₀ = 13.03 N. Fit a tree of one question to the residuals of all 60 pouches: it splits temperature between 147 and 148 °C. The 18 pouches at 147 °C or less have an average residual of −7.49 N and the other 42 have +3.21 N. With η = 0.1, their predictions move to 13.03 − 0.75 = 12.28 N and 13.03 + 0.32 = 13.35 N. The next tree fits what is still left.

**Learning rate and number of trees.** The cross-validated RMSE (N) with StatLab's usual settings and four learning rates:

| Learning rate | 10 trees | 50 trees | 100 trees | 200 trees | 300 trees | Best (trees) |
| --- | --- | --- | --- | --- | --- | --- |
| 0.05 | 4.86 | 3.18 | 2.96 | 2.91 | 2.79 | 2.79 (300) |
| 0.1 | 4.00 | 2.87 | 2.76 | 2.74 | 2.67 | 2.66 (240) |
| 0.5 | 3.13 | 3.12 | 2.98 | 3.02 | 2.98 | 2.93 (123) |
| 1.0 | 4.13 | 4.26 | 4.06 | 3.97 | 3.92 | 3.57 (25) |

```chart
{"type": "lines", "title": "Cross-validated error by the number of trees, for four learning rates", "x": ["0", "5", "10", "25", "50", "75", "100", "150", "200", "250", "300"], "series": [{"name": "η = 0.05", "y": [6.363, 5.456, 4.862, 3.855, 3.185, 2.996, 2.955, 2.921, 2.909, 2.841, 2.792]}, {"name": "η = 0.1", "y": [6.363, 4.797, 3.995, 3.156, 2.866, 2.831, 2.764, 2.733, 2.736, 2.678, 2.669]}, {"name": "η = 0.5", "y": [6.363, 3.247, 3.126, 3.097, 3.118, 3.052, 2.982, 2.977, 3.023, 2.978, 2.977]}, {"name": "η = 1.0", "y": [6.363, 4.076, 4.134, 3.569, 4.256, 4.115, 4.063, 4.003, 3.966, 3.887, 3.92]}], "xLabel": "Number of trees", "yLabel": "RMSE (N)"}
```

With η = 0.1 the error falls fast to 2.87 N at 50 trees and then slowly to its least, 2.66 N, at 240 trees. Meanwhile the error on the rows learned from goes on falling, to 1.81 N at 50 trees, 0.88 N at 240 and 0.75 N at 300: the growing gap is the model learning these pouches by heart. η = 0.05 had not finished at 300 trees, and full steps (η = 1) never get near.

**Accuracy.** Judged on rows that chose neither the trees nor their number, the RMSE is 2.72 N (R² 80.97%, MAE 1.97 N), against 6.36 N for always predicting the mean. On its own rows it is 0.70 N, which says nothing about new pouches.

**What matters.** Temperature is the most important (100%), then dwell (28.8%) and pressure (6.6%). Shuffling temperature raises the held-out RMSE from 2.72 to 7.73 N and shuffling dwell to 5.29 N. Shuffling pressure leaves it at 2.65 N, no worse than before: the pressure's 6.6% is noise the trees fitted. Temperature and dwell work together: 7.6% of their joint effect is neither’s own (H²), and trees of a single question, which can only add effects up, do worse on held-out pouches (RMSE 3.22 N even when allowed 900 of them, p = 0.003). In the chart a long dwell reaches full strength at a lower temperature.

**Predictions.** The pouch at 165 °C is expected at 16.4 N. The one at 195 °C gets 14.4 N, with a warning: no pouch was sealed above 188 °C, and the model repeats what it learned at the edge.

## How to read the results

### In plain words

Tested on pouches it had not learned from, the forecast is off by about 2.7 N on a typical pouch, against about 6.4 N if every pouch were simply predicted at the average, so it helps a good deal. After about 240 rounds of small corrections, more of them stopped helping. Temperature matters most and dwell next, and what one does depends on the other; pressure makes no difference these data can show. The jumps in the chart of temperature are where these 60 pouches happened to divide best, not exact limits of the process, and none of this says what would happen if the temperature were changed: that takes a trial.

### The details

- **Read the held-out curve, not the training curve.** Training error always falls; the held-out error has a minimum.
- **A flat minimum is a good sign.** It means the result does not hinge on the exact number of trees.
- **Compare with the simple guess and with simpler models.** Here the RMSE fell from 6.36 to 2.72 N. The noise is 0.8 N, so much remains: with 60 pouches, steps are a rough picture of a smooth, steep curve.
- **Trust the shuffled error over the relative importance.** The splits' own importance is counted on the rows learned from, so even a useless predictor gets some; shuffling is judged on rows held out. StatLab calls the rise more than noise when a one-sided t test, adjusted for asking about every predictor (Holm's method), gives p below 0.025; when only the unadjusted p does, it says perhaps.
- **A share of H² alone does not show that two inputs work together.** Trees make some of it out of effects that only add up: in our simulations of such data H² passed 5% in as many as 77% of the data sets. That is why StatLab puts the strongest pair to the test against trees that can only add up, which said so wrongly in at most 1%.
- **Small data move the answer.** With seed 2 in place of 1, the same settings give an RMSE of 3.18 N.

## What StatLab does and how it compares

StatLab follows Friedman's (2001) algorithms: least squares for a number, and for classes the log loss with one Newton step in each leaf. Where it differs from common quality software and other programs:

- The loss for a number is squared error. Absolute and Huber losses, which resist outliers, are not offered.
- Half the rows, drawn without replacement, for each tree is the default, which Friedman (2002) found best or close to it in most cases and most useful in small samples. Setting the share to 1 uses them all.
- In a leaf of a single class the log loss has no finite best step, so StatLab keeps each step within ±4 before the learning rate.
- A chance of almost 0 for what then happened would make the log loss huge, so in judging a chance below 1/(2n) counts as 1/(2n). StatLab says on how many rows that bound acts and gives the loss without it, and a model ahead of the simple guess only thanks to the bound is not said to beat it.
- Rows that share a batch share their luck, so with a group column every test counts batches, not rows.
- A missing value is sent, at each question, to the side that fits better, so rows with gaps are used.
- The accuracy is nested, as described above. Programs that report the least cross-validated error itself give a lower, rosier number: here 2.66 N rather than 2.72 N.

Settings and random draws differ from one program to another, so expect similar, not equal, numbers on the same data.

The sources are Friedman, "Greedy function approximation: a gradient boosting machine", Annals of Statistics 29 (2001), and "Stochastic gradient boosting", Computational Statistics & Data Analysis 38 (2002); Friedman and Popescu, "Predictive learning via rule ensembles", Annals of Applied Statistics 2 (2008), for how much pairs work together; and Hastie, Tibshirani and Friedman, The Elements of Statistical Learning, 2nd ed. (2009), chapter 10, for a full account.

## Common mistakes

- **No early stopping.** More trees always fit the rows learned from better, and at some point new rows worse.
- **Reporting the error from the data used to choose the number of trees.** The minimum of a curve is slightly optimistic. Keep a separate test set, or nest the choice inside cross-validation, as StatLab does.
- **Random splits of time-ordered or repeated data.** If the process drifts, validate on later data; if parts were measured several times, keep all measurements of a part on the same side.
- **Trusting predictions outside the data.** Like any tree model, boosting predicts flat values beyond the range it saw.
- **Reading importance as cause.** A predictor can stand in for another that moves with it.

## Frequently asked questions

### How is boosting different from a random forest?

A [random forest](learn:random-forest) grows deep trees independently and averages them, which mainly reduces variance and needs little tuning. Boosting grows shallow trees in sequence, each correcting the last, which mainly reduces bias. Which predicts better depends on the data, so compare them on the same held-out rows.

### What learning rate should I start with?

0.05 to 0.1 is a common start. Lower it if you can afford more trees, and let early stopping choose their number.

### How deep should the trees be?

Start with depth 2 or 3. In the example, depth 1, where predictors can only add up, gives an RMSE of 3.39 N, depth 2 gives 2.97 N and depth 3 gives 2.72 N. Increase it only if the held-out error improves; deeper trees overfit faster.

### Can gradient boosting handle pass/fail outcomes?

Yes. With log loss, the model predicts the log-odds of failing, which converts to a probability. Judge it by log loss or by how many failures it catches, not by plain accuracy. When failures are rare, StatLab can count every class the same.
