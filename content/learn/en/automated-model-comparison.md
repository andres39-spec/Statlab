---
title: Automated model comparison: choosing a model by cross-validation
description: How to compare regression models, trees, forests and boosting fairly with k-fold cross-validation and test R², and how to pick the model you will actually use.
slug: automated-model-comparison
category: predictive
tools: stat.predictive.model-comparison
related: gradient-boosting, random-forest, decision-tree, regression-analysis, best-subsets
updated: 2026-12-28
---

**Automated model comparison** fits several candidate models to the same data and ranks them by how well they predict rows they were not fitted on, usually with k-fold cross-validation. It guards against choosing the model that only memorizes the data, and it shows whether a complex model really beats a simple one by enough to be worth it. The final choice is still yours: accuracy is one criterion, and how the model will be used is another.

## In plain words

When several kinds of model could predict the same thing, which one should you trust? A model can look excellent simply because it memorized the data it was built from, like a student who memorized last year's exam and fails a new one. Automated model comparison tests each model on data it has not seen: it hides part of the data, builds the model on the rest, checks its predictions on the hidden part, and repeats until every part has been hidden once. The model that predicts the hidden data best wins, and you still decide whether its lead is worth its complexity.

## When to use it

- You want to predict a response from process data and do not know which kind of model suits it.
- You need evidence that a machine learning model earns its complexity over a [regression](learn:regression-analysis) equation.
- You have to report how accurate a prediction model will be on new parts.

## How it works

**k-fold cross-validation.** Split the rows at random into k folds, usually 5 or 10. For each fold, fit the model on the other k − 1 folds and predict the held-out fold. Every row ends up with exactly one out-of-fold prediction, made by a model that never saw it.

```formula
ŷ₍₋ₖ₎ᵢ = prediction for row i from the model fitted without its fold k
Test R² = 1 − Σ (yᵢ − ŷ₍₋ₖ₎ᵢ)² / Σ (yᵢ − ȳ)²
RMSE = √( Σ (yᵢ − ŷ₍₋ₖ₎ᵢ)² / n )
```

Three rules make the comparison fair:

- **Same folds for every model.** Differences then come from the models, not from the luck of the split, and you can compare models fold by fold.
- **Everything that learns from data happens inside the folds.** That includes choosing terms, the number of trees or the tree depth. Tuning done on all the data and then cross-validated leaks information and flatters the model. Tuning inside each training fold is called nested cross-validation.
- **Rows that belong together stay together.** Repeated measurements of one part, or consecutive parts from one run, go into the same fold; if the process drifts, validate on later data.

For a pass/fail outcome, use the log loss or the share of defects caught at an acceptable false-alarm rate rather than plain accuracy.

**Is the difference real?** Every row held out compares the models in pairs: dᵢ is what one model loses on row i less what the other loses. With d̄ their mean, s² their variance and n rows, a paired t test asks whether d̄ is more than luck:

```formula
t = d̄ / √( (1 + K/(K − 1)) · s²/n )        on n − 1 degrees of freedom
```

The factor 1 + K/(K − 1) is Nadeau and Bengio's (2003) allowance for models that learned from nearly the same rows. An ordinary paired t test leaves it out and declares a winner too often: in our simulations of equally good regressions it found a difference in up to 11.6% of data sets at the 5% level, against at most 1% with the correction. When rows come in groups, such as the parts of one melt, they share their luck, so StatLab adds up the differences within each group and counts groups instead of rows.

The same test is often made on the K folds' means alone. That leaves it only K − 1 degrees of freedom: with 150 rows in 3 folds it told a model twice as good as another in 33% of our simulated data sets, where the test on the rows did in 99%.

## How to do it in StatLab

**Stat › Predictive Analytics › Automated model comparison…** asks for the column to predict (a measurement, or 2 to 10 classes) and up to 50 predictors, in numbers or in categories. Unless you untick some, it compares regression on each predictor's own effect, with every pair's interaction, and with the squares too (logistic regression for classes); a [decision tree](learn:decision-tree); a [random forest](learn:random-forest); and [gradient boosting](learn:gradient-boosting). Guessing, the mean or each class's share, always takes part.

- **The folds** are 10, the same for every model. If several rows come from one part, batch or day, name that column under **Rows that belong together**.
- **Tuning stays inside.** The tree's size and the number of boosted trees are chosen anew within each fold's learning rows. The rest are each command's usual settings, so a model you tune by hand may do better than its figure here.
- **The suggestion** is the simplest model that beats guessing and that the test above, adjusted for asking about several models (Holm's method), does not tell from the best. The best by the numbers is always shown beside it. If nothing beats guessing, StatLab says so first and suggests none.
- **The log loss has a bound,** since a model that gives a chance of 0 to what happened would lose without limit. A chance below 1/(2n) counts as 1/(2n), for every model alike. When that bound acts, StatLab says on how many rows and what the loss is without it, and a model that is ahead of guessing only thanks to the bound does not beat it.
- **A category that only one fold holds,** such as a supplier with a single batch, leaves a regression learned without that fold with no answer for it. Its few rows then judge no model, StatLab names them, and all the models are compared on the same other rows. If they are more than a tenth of the rows, the regressions are listed with the reason instead.
- **Rows that repeat every predictor exactly** often come from one batch. StatLab asks whether they do, since a model that has seen one of them has nearly seen the others.

It prints each model's accuracy on its own rows and on rows held out, a dot for each fold, the tests, the suggested model's predictions against what happened (for classes, a table of hits and misses and the ROC curve), the predictions for rows whose response is empty, and which command to open next with which settings.

## Example

A die-casting cell makes aluminum pump housings. The records give the porosity (%) of 400 of them, 40 melts of 10, and seven inputs: squeezing pressure, metal temperature, die temperature, plunger speed, dwell, humidity and the cavity of the die. They are in **Help › Examples › Which castings will leak?**, the same data as in the [random forest](learn:random-forest) article, so you can follow along. The die's thermocouple failed for two melts, and a regression needs every input, so all the models are compared on the other 380 housings, with whole melts kept together in 10 folds (seed 1):

| Model | R² on its own rows | CV R² | CV RMSE (points) | RMSE by fold |
| --- | --- | --- | --- | --- |
| Guessing the average | 0.000 | −0.007 | 0.760 | 0.67 to 0.82 |
| Regression | 0.393 | 0.359 | 0.606 | 0.45 to 0.71 |
| Regression with pairs | 0.505 | 0.354 | 0.609 | 0.50 to 0.76 |
| Regression with pairs and curves | 0.680 | 0.558 | 0.503 | 0.35 to 0.58 |
| Decision tree, 5 leaves | 0.893 | 0.887 | 0.255 | 0.19 to 0.29 |
| Random forest, 300 trees | 0.918 | 0.812 | 0.329 | 0.21 to 0.41 |
| Gradient boosting, 49 trees | 0.942 | 0.898 | 0.242 | 0.15 to 0.28 |

```chart
{"type": "boxplot", "title": "RMSE in each of the 10 folds, model by model", "groups": [{"name": "Guessing", "values": [0.767, 0.675, 0.819, 0.801, 0.791, 0.734, 0.758, 0.742, 0.666, 0.82]}, {"name": "Regression", "values": [0.644, 0.529, 0.707, 0.692, 0.647, 0.612, 0.505, 0.632, 0.454, 0.539]}, {"name": "With pairs", "values": [0.572, 0.6, 0.761, 0.626, 0.621, 0.649, 0.495, 0.657, 0.499, 0.505]}, {"name": "And curves", "values": [0.482, 0.521, 0.576, 0.557, 0.56, 0.528, 0.371, 0.576, 0.346, 0.383]}, {"name": "Tree", "values": [0.285, 0.239, 0.269, 0.286, 0.252, 0.263, 0.227, 0.246, 0.188, 0.265]}, {"name": "Forest", "values": [0.325, 0.318, 0.414, 0.352, 0.326, 0.356, 0.252, 0.358, 0.206, 0.3]}, {"name": "Boosting", "values": [0.26, 0.227, 0.282, 0.255, 0.228, 0.268, 0.222, 0.247, 0.152, 0.232]}], "yLabel": "RMSE of the porosity (points)"}
```

**Its own rows would have misled.** Adding every pair to the regression lifts the R² on its own rows from 0.393 to 0.505, yet it predicts new melts no better: 0.354 against 0.359. The forest looks better than the tree on its own rows (0.918 against 0.893) and does worse on new ones (0.812 against 0.887).

**Boosting comes out ahead, but not by enough to be sure.** Its RMSE is 0.242 points against the tree's 0.255, and it does better in 7 of the 10 folds. The corrected test, over the 38 melts, gives t = 1.19 and p = 0.241: a lead like that could be the luck of these melts. The forest and the three regressions are worse in all 10 folds, with adjusted p-values below 0.001.

**So StatLab suggests the tree.** Its 5 leaves can be read, posted at the machine and checked. The data are simulated, so the truth is known: the porosity jumps by 1.7 points below a certain pressure and by 1.3 above a certain plunger speed, in two of the four cavities. Those are cliffs, which a tree finds and a regression can only smear into slopes. What is left, the scatter from housing to housing (0.2) and from melt to melt (0.12), is about 0.23 points in all, so neither model leaves much to gain.

**A forest at its usual settings is not every forest.** It tries 2 inputs at each split; the [random forest](learn:random-forest) article shows that trying 5 does much better on these records. If a model is to be used for its accuracy alone, tune the finalists in their own commands.

## How to read the results

### In plain words

Six kinds of model learned to predict how porous a housing will be, and each was examined on melts it had never seen. Always guessing the average misses by about 0.76 points. The plain formulas miss by 0.5 to 0.6, a chart of a few yes-or-no questions by about 0.25, and the most elaborate model by about 0.24. That last step is so small that dealing the melts differently could undo it. So take the chart of questions: anyone on the floor can follow it, and it gives up almost nothing. Before relying on it, check it on the next melts, and remember that it predicts pores; it does not prove what causes them.

### The details

- **Rank by the cross-validated score, never by the score on the model's own rows.** The gap between them shows how much a model overfits.
- **Compare with guessing.** A CV R² of 0 or less means no better than the average for every part.
- **"Not told apart" is not "as good".** With few rows or few groups the test misses real differences. Here p = 0.241 leaves open that boosting is a little better; it says that these records do not settle it.
- **The test speaks of the models learned from these rows.** Two kinds of model as good as each other on average, trees above all, can still be told apart when one of them learned better here. That says which to use now, not which kind is better in general.
- **The winner's score flatters it.** It was picked for being the best, and part of being the best is luck. StatLab also gives the score of its own suggestion, made anew without each fold by the same rule. Here that rule picked the tree every time, so the score is the tree's own, 0.255.
- **The best score is not the whole decision.** Whether people can explain the model, how it behaves outside the data and what it costs to keep it up count too.

## Common mistakes

- **Choosing inputs or settings on all the data, then cross-validating.** Do every data-driven step inside the folds.
- **Using different random splits for different models.** Part of the difference is then just the split.
- **Splitting repeated measurements of the same part across folds.** The model "predicts" parts it has already seen.
- **Declaring a winner from a small difference.** In the example the best model leads by 0.013 points of RMSE, and 38 melts do not settle whether that is more than luck.

## Frequently asked questions

### How many folds should I use?

5 or 10 is the usual choice: each model then learns from 80% or 90% of the rows, close to what the final one will have. With small data sets, run the comparison again with other seeds: if the suggestion changes with the split, the rows do not settle the question.

### Can test R² be negative?

Yes. It is negative when the model predicts new rows worse than their mean would, which is a sign of severe overfitting or a broken model.

### Do I still need a separate test set?

If you compared many models and settings, the best cross-validated score is slightly optimistic. Nested cross-validation or a final untouched test set gives the honest number; StatLab’s score for the choice itself is of the first kind.

### Which model is used for predictions after the comparison?

The chosen model type, refitted on all the data with the chosen settings. The fold models exist only to measure accuracy. StatLab predicts the rows with an empty response this way, by the model it suggests and by the best.
