---
title: Automated capability analysis: let the data pick the model
description: How an automated capability analysis screens normal, nonnormal and transformed models, picks one by fit, and where your judgment still matters, with an example.
slug: capability-automated
category: capability
tools: stat.quality.capability.automated
related: individual-distribution-identification, capability-analysis-nonnormal, box-cox-transformation, johnson-transformation, capability-analysis-normal
updated: 2026-12-27
---

An **automated capability analysis** runs the model selection step of a capability study for you. It fits the normal distribution, ten other distributions and the Box-Cox and Johnson transformations to your data, uses the first one that fits in a stated order, and reports Ppk and the expected PPM out of specification with it. When nothing fits, it falls back on the data's own percentiles. It saves time, but it does not replace a look at the data and at what the other candidates say about the tail.

## In plain words

Before a capability analysis can say how well parts fit inside the specification, it needs a curve that matches the shape of the data, and choosing that curve by hand takes time. The automated version tries the curves one after another in a fixed order, first the familiar bell-shaped one, with most values near the middle and fewer far out, and stops at the first that matches the data well enough. It then reports the result with that curve, and shows what every other curve would have said. It saves time, but you should still look at the data and at how much the curves disagree about rare large values.

## When to use it

- You run many capability studies on characteristics whose shape you do not know in advance, for example during a production part approval with dozens of dimensions.
- The data may or may not be normal, and you want a consistent, documented rule for choosing the model instead of a choice made case by case.
- You want to see in one table how much the capability estimate depends on the model.
- For a single important characteristic, it is a good first pass; follow it with [individual distribution identification](learn:individual-distribution-identification) and the probability plots.

## How it works

1. **Check stability.** The values go on a control chart in time order: an [I-MR chart](learn:i-mr-chart) for single values, an Xbar-R or Xbar-S chart for subgroups. Points beyond the limits, or nine in a row on one side of the center, are reported before anything else, since no model fits a process that keeps moving. When a skewed model is chosen, single values are charted as its normal scores, so that a long tail alone does not raise alarms. A chart also raises false alarms of its own: about two in three steady processes of 100 values set off at least one. So StatLab lists every signal, but calls the process unsteady only when there are more than a steady one would give, or a point lies more than 4.5 standard deviations from the center.
2. **Fit the candidates.** The distributions by maximum likelihood, Box-Cox with λ rounded to the nearest 0.5, and Johnson with its family chosen from the data.
3. **Test each fit.** The Anderson-Darling statistic measures how far the data are from the model, and its p-value says how often data that truly follow the model would be this far from it. For a transformation, the transformed values are tested for normality.
4. **Choose.** StatLab goes down this list and uses the first model whose p-value is above α, 0.05 by default: normal, Weibull, lognormal, smallest extreme value, largest extreme value, gamma, logistic, loglogistic, exponential, 3-parameter Weibull, 2-parameter exponential, Box-Cox, Johnson. If none passes, it uses the [nonparametric method](learn:capability-analysis-nonparametric).
   One exception keeps coarse gauges from ruling out a good model. Values recorded in steps, such as 0.01 mm, repeat, and with many parts those ties alone make every smooth curve fail. So when the normal distribution fails, StatLab finds the step the values are recorded in and tests a normal rounded to the same steps, against 999 samples drawn from it. If that passes, the normal is used, and the result says so.
5. **Report capability** with the chosen model: Ppk from its percentiles, the expected PPM beyond each limit, and beside it the same two numbers for every other candidate.

The order goes from the simplest and most familiar to the most flexible. The distributions come before the transformations because their results stay in the units you measured, and Johnson comes last because its four constants can follow almost any shape, the accidents of your sample included.

## How to do it in StatLab

1. Put the values in one column, in the order the parts were made.
2. Choose **Stat › Quality Tools › Capability analysis › Automated…** and the column. If the parts were measured in subgroups, give the subgroup size or the column that marks them; otherwise leave the size at 1.
3. Type the lower specification limit, the upper one or both. Leave a limit empty when there is none; do not type 0 for a natural bound that no part can cross.
4. Leave **α for choosing the method** at 0.05 unless your procedure says otherwise.
5. StatLab gives the table of methods with the reason each was used or passed over, the control chart, the chosen method's full capability result and a probability plot of it.

## Example

A stamping press punches mounting holes in brackets. The burr height must not exceed 60 µm (USL = 60, natural lower bound 0). These are 30 brackets, in µm:

39.5, 11.0, 35.9, 5.7, 17.4, 15.7, 13.5, 23.0, 14.6, 22.7, 17.2, 17.3, 2.9, 22.8, 44.5, 16.8, 19.8, 7.7, 10.6, 32.5, 39.8, 14.5, 4.8, 23.0, 30.8, 10.6, 14.6, 3.9, 7.1, 11.1

```chart
{"type": "histogram", "title": "Burr height of punched holes", "values": [39.5, 11.0, 35.9, 5.7, 17.4, 15.7, 13.5, 23.0, 14.6, 22.7, 17.2, 17.3, 2.9, 22.8, 44.5, 16.8, 19.8, 7.7, 10.6, 32.5, 39.8, 14.5, 4.8, 23.0, 30.8, 10.6, 14.6, 3.9, 7.1, 11.1], "usl": 60, "xLabel": "Burr height (µm)"}
```

The mean is 18.38 µm and the standard deviation 11.26 µm. StatLab's table of methods, in the order it tries them:

| Method | A² | P | Ppk | Expected PPM above 60 µm |
| --- | --- | --- | --- | --- |
| Normal | 0.803 | 0.033 | 1.23 | 109 |
| **Weibull (shape 1.74, scale 20.69)** | 0.283 | > 0.25 | **0.97** | **1,699** |
| Lognormal | 0.378 | 0.386 | 0.44 | 21,096 |
| Smallest extreme value | 1.598 | < 0.01 | 1.47 | 0 |
| Largest extreme value | 0.289 | > 0.25 | 0.82 | 4,122 |
| Gamma (shape 2.59, scale 7.09) | 0.238 | > 0.25 | 0.79 | 5,343 |
| Logistic | 0.648 | 0.054 | 1.04 | 1,061 |
| Loglogistic | 0.310 | > 0.25 | 0.24 | 30,306 |
| Exponential | 2.147 | 0.006 | 0.43 | 38,197 |
| 3-parameter Weibull | 0.266 | > 0.5 | 0.83 | 4,746 |
| 2-parameter exponential | 1.093 | 0.059 | 0.49 | 27,330 |
| Box-Cox, λ = 0.5 | 0.275 | 0.637 | 0.93 | 2,714 |
| Johnson SB | 0.228 | 0.794 | 0.85 | 5,383 |

**Choose:** the normal distribution fails (p = 0.033). The next in the order, the Weibull, passes, so it is the one used, and the search stops there. Its result: Ppk = (60 − 16.76)/(61.23 − 16.76) = 0.97, with about 1,700 PPM of brackets above 60 µm.

## How to read the results

### In plain words

The bell-shaped curve (most values near the middle, fewer far out) would have said that about 109 brackets per million go over the limit, but it does not match the burr heights, which have a long right tail. The first curve that does match says about 1,700 per million, some 16 times as many. The other curves that match say anything from about 1,100 to 30,000. The exact figure is uncertain because the curves disagree beyond the largest burr measured, but they all agree the press does not keep its brackets inside the specification well enough. Check how burr height grows with punch wear.

### The details

- **The normal model flattered the process.** With Ppk 1.23 and 109 PPM it looks nearly capable. It fails the fit test, and every model that passes it gives a lower Ppk.
- **The conclusion is robust, the decimals are not.** The ten models that pass give Ppk from 0.24 to 1.04 and PPM from about 1,100 to 30,300. All of them say the process is not capable at 1.33. That is the finding; 0.97 is one estimate among several, and not the most cautious.
- **The tail is where models disagree.** They follow the 30 values about equally well and differ beyond the largest observation (44.5 µm), where the limit is. More data, or a physical argument for one family, narrows the choice.
- **The largest p-value did not decide.** Johnson's curve and the 3-parameter Weibull follow these 30 values a little more closely. With 30 values such differences are mostly luck, so the rule does not rank by them.
- **Next step.** Burr height grows with punch wear and die clearance. Plot it against strokes since the last sharpening before changing the model or the limit.

## Common mistakes

- **Treating the selected model as proven.** "The first that fits" means that the data do not speak against it, not that it is right. Look at the probability plot of the chosen model.
- **Letting the transformations win too easily.** Box-Cox and Johnson are tuned to make the data look normal, so their normality p-values are optimistic compared with those of a fixed distribution.
- **Running it on unstable data.** No model fits a process that shifted halfway through. Check a [control chart](learn:i-mr-chart) first.
- **Hiding the comparison table.** A report that shows only the chosen model hides how sensitive the answer is. Include the table, at least in an appendix.

## Frequently asked questions

### Why prefer the normal distribution when it fits?

Because the normal model is the most familiar, has the best-known estimators and matches how most customers expect capability to be reported. If it fits, there is little to gain from a more complex model.

### Why not just pick the model with the highest p-value?

A higher p-value only means less evidence against the model. Among several models that fit, small differences in p are noise, and the most flexible model wins most often simply because it is flexible. A fixed order, decided before seeing the data, gives the same answer to everyone. When physics points to one family, use it: choose it by name in [nonnormal capability analysis](learn:capability-analysis-nonnormal).

### Is the percentile method different from the Z method?

Yes, slightly. The Ppk shown here uses the median and the 99.865th percentile of the fitted distribution; the Z method converts the expected PPM into a Ppk instead. For the Weibull fit, the percentile method gives (60 − 16.76)/(61.23 − 16.76) = 0.97 and the Z method 0.98. For Box-Cox and Johnson the two agree, as long as both limits lie where the curve can reach; beyond the end of a bounded Johnson curve StatLab takes the percentile method, and the Z method has no value to give. See [nonnormal capability analysis](learn:capability-analysis-nonnormal).

### How many data do I need for the automated choice to be reliable?

Thirty values rule out the clearly wrong models, as here. Telling similar models apart in the tail takes 100 or more.

### Where does StatLab differ from common quality software?

It tries the same methods in the same order, so both usually choose alike. Four details differ. StatLab judges a normal recorded in coarse steps as rounded data, where the usual test rejects it for its ties. StatLab shows the capability that every method would give, not only the chosen one's. It charts single values as normal scores when a skewed model is chosen. And the 3-parameter lognormal, gamma and loglogistic are left out, since their fit has no published p-value for the rule to use; [individual distribution identification](learn:individual-distribution-identification) fits them.
