---
title: The Assistant and its report cards
description: How StatLab's Assistant chooses an analysis from everyday questions, and what its report card checks: every check, its threshold and the reason for it.
slug: assistant-report-cards
category: quality-tools
tools: assistant.msa, assistant.capability, assistant.graphs, assistant.tests, assistant.regression, assistant.doe, assistant.control-charts
related: choosing-a-hypothesis-test, choosing-a-control-chart, how-many-samples, hypothesis-testing-explained
updated: 2026-12-25
---

The **Assistant** menu finds the analysis for you. It asks a few questions about what you want to know and how your data were taken, suggests one of StatLab's analyses with the reason it fits, helps you pick the columns, and runs it. Beside the result it puts a **report card**: a list of checks on the data behind the result, each marked Good, Caution or Stop, with what was found, why it matters and what to do.

## In plain words

Think of buying a used car. The price tag gives you one number, but a careful friend walks around the car first: are the tires worn, does the engine start cold, is anything hidden under the mats? A result from your data is the price tag. The report card is the careful friend.

You start from the Assistant menu and choose what you want to do: check a measuring tool, see whether a process meets its limits, choose a graph, compare things, relate one thing to another, run an experiment, or watch a process over time. Each question comes in everyday words, and each answer says what it means. Where people often hesitate there is an answer that says you are not sure, with a safe way to go on. You can go back at any time and change an answer.

The card then says which of its checks passed and which did not. Good means nothing stands in the way. Caution means you can use the result, but read the note first. Stop means don't act on the result until you have dealt with the note. A check marked as not checked could not be made with these data, and the card says why.

A caution is not proof that something is wrong. Luck alone sets one off now and then, even with perfect data, so look at your data where the card points before you change anything.

## When to use it

- You know what you want to find out, but not which analysis answers it.
- You have a result and want to know whether the data behind it can carry the decision.
- Someone will review your study and will ask how many parts you measured, in what order, and whether the process was stable.

If you already know the command you need, run it from the Stat or Graph menu; nothing in the Assistant is computed differently. The guides on [choosing a hypothesis test](learn:choosing-a-hypothesis-test) and [choosing a control chart](learn:choosing-a-control-chart) cover the same ground as a page you can read.

## How it works

**Choosing.** Each entry of the menu asks two to four questions. The dialog says which question you are on and how many there may be. The answers lead to an ordinary StatLab command with a few of its settings already chosen, and the last step offers the columns that fit it: columns of numbers where numbers belong, columns that name groups where groups belong. What is wrong with a choice, such as text where a measurement is needed, the same column twice or too few values, is said before you can run it.

**Running.** The analysis runs exactly as it does from its own dialog, so its result, its Show code, its report and its reruns when the data change are the usual ones. The card is a result of its own and runs again with the data too.

**The checks.** A card works nothing out in a new way. Each check runs one of StatLab's own analyses (a normality test, a control chart, a power calculation) on the same data and compares what it gives with a threshold. The thresholds are StatLab's own choices, taken from the usual rules of thumb where there is one. Two ideas run through them:

- A check that is a hypothesis test cautions at p < 0.01, not 0.05, and shares that among the tests it makes (Bonferroni). A card makes about half a dozen checks at once, and one that cautions good data every other time would soon be ignored.
- Points past control limits are allowed for: one, and one more for each 50 points. A stable process puts about 1 point in 370 outside 3-sigma limits, and somewhat more when the limits come from the same few points.

### Comparisons

| Check | Good | Caution | Stop | Why there |
| --- | --- | --- | --- | --- |
| Enough data, when you give the difference that matters | Power of 80% or more, or a difference was found | Power from 50% to 80% | Power below 50% | 80% is the usual aim; below even odds, finding nothing says next to nothing |
| Enough data, when you give no difference | 10 values a group | 3 to 9 | 2 | Ten values know a spread within about a quarter to a half |
| Enough data, for a standard deviation | 30 values | 10 to 29 | Below 10 | The 95% margin is about 1.96/√(2(n − 1)): 26% at 30, 46% at 10 |
| Enough data, for a share of items, when you give no difference | 30 items a sample | Fewer | | A share is then known within about 18 points either way at worst |
| Enough data, for a rate | 10 events | 3 to 9 | Below 3 | With 10 events the 95% interval runs from about half to nearly twice the rate |
| Unusual values | Grubbs' p of 0.01 or more | Below 0.01 | | Shared among the samples |
| Shape of the data | 30 values or more, or Anderson-Darling p of 0.01 or more | p below 0.01 with fewer than 30 values | | Means of 30 values are close to normal unless the data are very skewed; for F, chi-square and Bartlett's tests the shape counts at any size |
| Equal spreads | Always, with Welch's method | Levene's p below 0.01 with the pooled method | | Welch's method does not need equal spreads |
| Steady over time, if the rows are in order | Points outside as allowed and runs p of 0.01 or more | Otherwise | | Drift makes the comparison one of times, not groups |
| One side or both | Two-sided, or one-sided and clear | The data lie on the other side, or only the one-sided test is significant | | The side must be chosen before seeing the data |
| Enough of each outcome | 5 events and 5 non-events a sample, or an exact test | Fewer | | Below that the normal approximation is poor |
| Expected counts in a table | At most a fifth of the cells below 5 and none below 1, or a 2 × 2 table | Otherwise | | Cochran's (1954) rule; a 2 × 2 table has Fisher's exact test |

### Capability

| Check | Good | Caution | Stop | Why there |
| --- | --- | --- | --- | --- |
| Enough data | 100 values in 20 subgroups | 25 to 99, or fewer subgroups | Below 25 | The index is known within about 15% from 100 values and about 30% from 25 |
| Stable process | Points outside as allowed (for other shapes than the normal, runs p of 0.01 or more) | More, or p below 0.01 | 4 or more, and over a tenth of the points | An index describes a process only if there is one process |
| Shape of the data, against the distribution used | Anderson-Darling p of 0.01 or more | Below 0.01 | | The parts per million depend on the tail |
| Recorded finely enough | Adequate by the [chunky-data check](learn:chunky-data-check) | Borderline or chunky | Severe | Rounded values hide the spread |
| Aim and limits | Average within a quarter of the way to the nearer limit, or Ppk of 1.33 or more | Further off | | A quarter of the way costs a quarter of the capability |

### Control charts

| Check | Good | Caution | Stop | Why there |
| --- | --- | --- | --- | --- |
| Enough data | 20 points | 10 to 19 | Below 10 | The usual advice is 20 to 25; below 10 the limits move a great deal from one set of data to the next |
| Points outside the limits | As allowed | More | 4 or more, and over a tenth | Limits worked out from a disturbed process are too wide |
| Shape of the data (single values) | Anderson-Darling p of 0.01 or more | Below 0.01 | | Skewed data put more points past one limit |
| Each point on its own | First autocorrelation r₁ of 2.58/√n or less | Above it | | Points that follow the one before draw the limits too tight |
| How the groups were taken | About the spread between subgroups that the spread within explains | Over 1.5 times it, or under 0.6 times it, and past chance | | Either the process moves between subgroups, or each subgroup mixes several streams |
| Enough of each outcome (P, NP, C and U) | 5 events a sample on average | Fewer | | The lower limit falls to 0 |
| Scatter beyond chance (P and U) | Laney's σ_z up to 1.5, or within chance | More | | Then a Laney chart fits better |

### Measurement systems

| Check | Good | Caution | Stop | Why there |
| --- | --- | --- | --- | --- |
| Enough parts | 10 | 5 to 9 | Below 5 | The usual study is 10 parts by 3 operators by 2 or 3 readings |
| Enough people | 3 (2 in an agreement study) | Fewer | | One or two people say little about the rest |
| Repeats, the same for all | Every person reads every part the same number of times, twice or more | | Otherwise | Without repeats there is no repeatability |
| Parts that cover the range | Part averages spread over a fifth of the tolerance, or the process's known spread given | | | Less is not judged: a very capable process gives parts as alike as parts picked alike, which make any gauge look poor |
| Even repeat readings | Ranges above the limit as allowed | More | | One careless reading inflates the gauge's error |
| Recorded finely enough | A step of at most a tenth of the tolerance and of the readings' spread (a twentieth of the tolerance in a type 1 study) | Up to twice that | More | The rule of ten |
| Type 1 study: readings | 50 | 25 to 49 | Below 25 | The usual number is 50 |
| Linearity: masters, and readings of each | 5 masters, 10 readings | 3 or 4, 3 to 9 | 2, below 3 | The usual layout is 5 masters by 12 readings |
| Attribute agreement: items | 20, with the rarest answer in a tenth of them | 10 to 19, or rarer | Below 10 | With 20 items all agreed on, the 95% interval still starts at 86% |

### Regression

| Check | Good | Caution | Stop | Why there |
| --- | --- | --- | --- | --- |
| Enough data | 10 rows for each slope and 10 to spare | Fewer | Fewer than 3 to spare | The usual rule of thumb; for a chance or a count, 10 events for each slope |
| A bend left out | The squares' p of 0.01 or more | Below 0.01 | | A straight line through a curve misleads at both ends and the middle |
| Unusual values | No row far off or pulling the line | Studentized residual's p below 0.01, or Cook's distance above 1 | | Leaving that row out could change the answer |
| The model fits (a chance or a count) | Deviance or Hosmer-Lemeshow p of 0.01 or more | Below 0.01 | | Extra scatter makes the p-values look surer than they are |
| Even scatter | Residual sizes unrelated to the fit | Spearman's p below 0.01 | | The intervals are then too wide in one place and too narrow in another |
| Steady over time, if the rows are in order | Residuals' r₁ within ±2.58/√n | Past it | | Something that changed with time is missing from the model |
| Predictors that move together | VIF below 5 | 5 to 10 | 10 or more | At 5, a coefficient's standard error is 2.2 times what separate predictors would give |
| Predictions inside the data | All | Any beyond | | The data say nothing about what happens there |

### Designed experiments

| Check | Good | Caution | Stop | Why there |
| --- | --- | --- | --- | --- |
| Runs to judge luck by | Repeated runs and 3 runs to spare | No repeats, or fewer to spare | | Only repeated runs measure luck honestly |
| Enough data, when you give the effect that matters | Power of 80% or more | 50% to 80% | Below 50% | As for comparisons |
| Repeats, the same for all | As many runs low as high for each factor | Not | | Effects then mix |
| Runs at their settings | All as planned | Any missed | | The analysis uses each run as it was run |
| Effects told apart | No main effect shares its column with a pair | Any does | | What one seems to do may be the other's |
| A bend left out | p of 0.01 or more for the center points, or for a response surface's lack of fit | Below 0.01 | | Two levels cannot show where the bend is |

### Graphs

| Check | Good | Caution | Stop | Why there |
| --- | --- | --- | --- | --- |
| Enough data | 30 values for a histogram, 10 for a boxplot or a time series plot, 20 points for a scatterplot, 2 for an individual value plot | Fewer | Below 10, 5, 3, 5 and 1 | A histogram's shape is noise with few values |
| Missing values | Fewer than a tenth | A tenth or more | | What is missing is seldom missing by luck |
| Points on top of each other | At most half repeated, and at most 5,000 points | More | | Hidden points make a cloud look thinner than it is |

## Example

A bottling line fills jars from two heads. The fill weights project of Help › Examples weighed 30 jars from each, in the order they were filled, and a difference of 1 g would be worth an adjustment. From Assistant › Compare with a target, two groups or more, the answers are: an average, another group, different items, one column for each group. StatLab suggests the [2-sample t](learn:two-sample-t-test), and the person types 1 as the smallest difference that would matter and ticks that the rows are in order.

The test puts Head 1 at 1.04 g above Head 2, with a 95% interval from 0.357 to 1.723 g and p = 0.003. The card beside it reads:

| Check | Verdict | What was found |
| --- | --- | --- |
| Enough data | Good | 30 values a sample; a true gap of 1 g would be noticed about 82.2% of the time |
| Unusual values | Good | The value furthest out is 498.8 g, p = 0.029 |
| Shape of the data | Good | At least 30 values in each sample |
| Equal spreads | Good | The widest spread is 1.09 times the narrowest, p = 0.422 |
| Steady over time | Good | 1 of 60 points outside, runs p = 0.690 |
| One side or both | Good | The test looks for a gap either way |

## How to read the results

### In plain words

Head 1 fills about 1 g more than Head 2, and the card found no reason to doubt it. There were enough jars to notice a gap of the size that matters, no single jar is behind the result, and nothing moved while the jars were being filled. So the adjustment can go ahead.

One jar did fall outside the ordinary limits. With 60 jars, luck alone does that now and then, which is why the card let it pass and still mentions it. Had there been three or four such jars, the card would have asked for care, and the next step would have been to ask what happened on the line at those moments, before touching a head.

### The details

- **Enough data.** The power of the 2-sample t test for 30 values a group, a difference of 1 and the standard deviation of the data is 0.822, above the 0.80 the card asks. Power worked out after the study describes a study of this size; it is not evidence for or against the null hypothesis, and with p = 0.003 the check would have passed anyway.
- **Unusual values.** Grubbs' test on each head, its p-value doubled for two tests, gives 0.029 for the 498.8 g jar: not below the card's 0.01, so it stays.
- **Shape of the data.** With 30 values a sample the central limit theorem is trusted, and no normality test is run.
- **Equal spreads.** Levene's p is 0.422, and Welch's method would not need equal spreads anyway.
- **Steady over time.** Each head's individuals chart and its runs about the mean: 1 of 60 points past 3 sigma, where up to 2 are allowed, and the smaller runs p-value, doubled, is 0.690.
- **One side or both.** The alternative is two-sided, so nothing hangs on a side chosen late.

## How often good data are cautioned

A check that never cautions is useless, and one that cautions everything is worse. StatLab's own tests simulate data with nothing wrong, a thousand sets of each kind, and count the cards with any Caution or Stop:

| Study with nothing wrong | Cards with a Caution or a Stop |
| --- | --- |
| Two samples of 25 values, 2-sample t | 2.9% |
| Three groups of 25 values, one-way ANOVA | 3.7% |
| 125 values in subgroups of 5, normal capability | 2.3% |
| 40 single values, I-MR chart | 7.0% |
| 125 values in subgroups of 5, Xbar-R chart | 2.3% |
| 10 parts by 3 people by 2 readings, gage R&R | 2.3% |
| 40 rows, regression on two predictors | 4.0% |
| 16 runs and 3 center points, three factors | 2.3% |

The chart of single values is the highest because its limits come from the same 40 points, so two of them fall outside a little more often than the plain rule for 3-sigma limits suggests.

So a single Caution on its own is a reason to look, not a verdict. Two or more on the same card, or a Stop, are seldom luck.

## Common mistakes

- **Choosing one side after seeing the data.** The card can say that a result hangs on the one-sided choice, but only you know when you made it.
- **Deleting the unusual value to turn the card green.** Find out what happened to it first. If it was a typing error, correct it; if it was a real part, it is the most interesting one you have.
- **Making up the difference that matters.** The power check is only as good as that number. Take it from the drawing, the customer or the cost, not from the data.
- **Reading a card with every check Good as proof that the result is right.** It says the data can carry the analysis. It cannot see a sample that was not random, a gauge that reads wrong or a question that was not the right one.

## Frequently asked questions

### Can I get a report card without the Assistant's questions?

Yes, in a recipe: a step whose command is `assistant.tests` (or another area) and whose settings hold the analysis as a step of its own. The guide's section on recipes and the file for AI assistants show how.

### Why does the card use 0.01 when my analysis uses 0.05?

They answer different questions. Your analysis asks one thing once. A card asks half a dozen things at once about data that are usually fine, so at 0.05 about one good card in four would carry a false caution.

### Do other packages give the same verdicts?

No. The thresholds are StatLab's own. Guided assistants in common quality software check similar things, with their own rules, so a borderline study may pass in one and not in the other. The numbers behind the checks, such as the power or a normality test's p-value, can be compared.

### Why does my chart's card say the points follow one another?

Measurements taken close together in time are often alike: a tank's temperature a minute later is almost the same. The limits of a chart for single values are worked out from the changes between neighbors, so they come out too tight. Take readings further apart, or chart averages.
