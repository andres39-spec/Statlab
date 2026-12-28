---
title: Orthogonal (Deming) regression for comparing two instruments
description: How orthogonal or Deming regression compares two measurement methods when both have error, how to set the error variance ratio and read the slope.
slug: orthogonal-regression
category: regression
tools: stat.regression.orthogonal
related: fitted-line-plot, measurement-agreement-plot, gage-linearity-and-bias, measurement-system-analysis-explained, paired-t-test
updated: 2026-12-27
---

**Orthogonal regression**, also called **Deming regression**, fits a straight line when both variables are measured with error. Its usual job in a plant or lab is a method comparison: you measure the same parts with two instruments and ask whether the new one agrees with the reference, has a constant offset, or reads proportionally high or low. Ordinary least squares is the wrong tool for that, because it assumes the x values are exact.

## In plain words

When you compare two instruments by measuring the same parts with both, neither reading is exact. Orthogonal regression fits the straight line that best links the two readings while allowing for the measuring error in each, instead of pretending one of them is perfect. Its line tells you whether the new instrument agrees with the reference, reads a fixed amount off, or reads high or low in proportion to the size of the part, like a bathroom scale that adds 2% to everyone.

## When to use it

- You want to replace a reference instrument with a faster or cheaper one and need to show they agree.
- Two labs, two gages or two methods measure the same samples and you want to describe the relation between them.
- Both readings have measurement error of a size you can estimate, for example from repeatability studies.

If the x variable is set without error (a dial setting, a known standard), use an ordinary [fitted line plot](learn:fitted-line-plot). To judge agreement part by part, pair this analysis with a [measurement agreement plot](learn:measurement-agreement-plot). To check one gage against reference standards, see [gage linearity and bias](learn:gage-linearity-and-bias).

## How it works

Ordinary least squares minimizes the vertical distances from the points to the line. When x also has error, that pulls the slope toward zero, an effect called attenuation or regression dilution. Deming regression instead minimizes distances measured at an angle set by the **error variance ratio**:

```formula
δ = σ²(error of Y) / σ²(error of X)
```

Some programs define the ratio the other way round, so check which variable goes on top. With δ = 1 the distances are perpendicular to the line, which is orthogonal regression in the strict sense. As δ grows, the fit approaches ordinary least squares of Y on X.

With Sxx = Σ(xᵢ − x̄)², Syy = Σ(yᵢ − ȳ)² and Sxy = Σ(xᵢ − x̄)(yᵢ − ȳ):

```formula
b₁ = [Syy − δSxx + √((Syy − δSxx)² + 4δSxy²)] / (2Sxy)        b₀ = ȳ − b₁x̄
```

Get δ from data, not from a guess: run a repeatability study on each instrument (several readings of the same parts) and take the ratio of their variances.

The confidence intervals come two ways. The usual ones take the standard errors of the model with a known δ (Fuller's formulas) and Student's t with n − 2 degrees of freedom. The **jackknife** asks less of the errors: refit the line n times, each time leaving out one part, compute the standard error from the spread of those n estimates, and use the same t. With enough parts and well-behaved errors the two agree.

Two questions settle agreement:

- Does the **intercept** interval contain 0? If not, there is a constant bias.
- Does the **slope** interval contain 1? If not, there is a proportional bias: the difference between methods grows with the size of the reading.

Look at the line in the middle of your parts too. The two estimates are tied to each other (tilt the line and its start moves), so a constant bias too small for the intercept's wide interval can still show clearly at the mean of the parts, where the line is known best.

## How to do it in StatLab

Choose **Stat › Regression › Orthogonal regression**. Give the readings of the instrument to judge (Y) and those of the one to compare it with (X), the same parts in the same rows. Then say how much each one errs: type the **error variance ratio** δ, or, when each instrument read every part at least twice, give it a column for each repeat and let StatLab estimate δ from the spread within the parts. The line is then fitted to each part's average.

Keep **Both measure the same thing in the same units** ticked to compare the line with equal readings; clear it when Y and X are different quantities, such as a thickness and a voltage. You can also ask for the line at values of X that matter, such as a specification limit.

StatLab prints the line with its intervals and tests, the same by the jackknife, the test against two instruments that read alike, the two error variances, the least-squares line beside it, and the gap between the instruments at the smallest part, the mean and the largest one, with a plot of the parts, both lines and the line of equal readings.

## Example

A paint shop wants to release panels with a handheld magnetic-induction gauge instead of cutting cross-sections for the microscope. The lab picks 20 panels chosen to span the whole working range and measures each with both methods. Repeatability studies gave standard deviations of 1.0 µm for the microscope and 2.0 µm for the handheld gauge, so δ = 2.0² / 1.0² = 4.

| Panel | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Microscope (µm) | 67.6 | 69.0 | 50.9 | 36.6 | 23.6 | 43.8 | 42.9 | 22.5 | 21.9 | 79.8 |
| Handheld (µm) | 73.1 | 72.3 | 48.5 | 38.5 | 21.2 | 44.2 | 45.8 | 18.9 | 22.6 | 82.4 |
| **Panel** | **11** | **12** | **13** | **14** | **15** | **16** | **17** | **18** | **19** | **20** |
| Microscope (µm) | 57.9 | 34.1 | 46.1 | 78.1 | 72.8 | 70.3 | 42.5 | 48.2 | 60.8 | 22.5 |
| Handheld (µm) | 63.0 | 32.4 | 48.9 | 79.2 | 75.9 | 71.5 | 47.6 | 52.2 | 67.5 | 25.1 |

```chart
{"type": "scatter", "title": "Coating thickness, handheld gauge versus microscope", "x": [67.6, 69.0, 50.9, 36.6, 23.6, 43.8, 42.9, 22.5, 21.9, 79.8, 57.9, 34.1, 46.1, 78.1, 72.8, 70.3, 42.5, 48.2, 60.8, 22.5], "y": [73.1, 72.3, 48.5, 38.5, 21.2, 44.2, 45.8, 18.9, 22.6, 82.4, 63.0, 32.4, 48.9, 79.2, 75.9, 71.5, 47.6, 52.2, 67.5, 25.1], "xLabel": "Microscope (µm)", "yLabel": "Handheld gauge (µm)"}
```

The Deming fit with δ = 4:

| Term | Estimate | SE | 95% CI | Jackknife SE | Jackknife 95% CI |
| --- | --- | --- | --- | --- | --- |
| Intercept | −1.623 | 1.629 | −5.045 to 1.799 | 1.713 | −5.222 to 1.977 |
| Slope | 1.0719 | 0.0307 | 1.0074 to 1.1365 | 0.0312 | 1.0064 to 1.1375 |

Both ways, the intercept interval contains 0, so there is no evidence of a constant offset, and the slope interval lies above 1 (p = 0.031 against a slope of 1): the handheld gauge reads about 7% high, proportionally. From the fitted line, the expected difference (handheld minus microscope) is 0.54 µm at 30 µm, 1.97 µm at 50 µm and 3.41 µm at 70 µm.

The scatter about the line also gives back each instrument's error: standard deviations of 1.10 µm for the microscope and 2.21 µm for the handheld gauge, close to the 1.0 and 2.0 of the repeatability studies. Had they come out much larger, the two methods would be differing from panel to panel for some reason besides their repeatability.

For comparison, ordinary least squares of handheld on microscope gives a slope of 1.0684, and the strict orthogonal fit (δ = 1) gives 1.0769. The differences are small here because the panels cover a range (standard deviation 19 µm) far wider than the measurement error. With panels from a narrow production range, the least-squares slope would fall further below the truth.

## How to read the results

### In plain words

The line's starting point is close to zero, and the range of likely values includes zero, so the handheld gauge has no fixed offset. Its slope is 1.072, and the range of likely values for it, 1.007 to 1.136, stays above 1, so the gauge reads about 7% high, more on thick coatings than on thin ones. At the 60 micrometer upper limit that is about 2.7 micrometers too high, enough to reject panels the microscope would pass. Recalibrate the gauge, or divide its readings by 1.072, then check how closely single readings agree, not just the line.

### The details

- **Intercept near 0 and slope near 1** means the methods agree over the range tested.
- **Slope different from 1** means a proportional bias. Here, at the 60 µm upper specification limit, the gauge reads about 2.7 µm high, so panels near that limit would be rejected that the microscope would pass. A correction (divide by 1.072, after removing the intercept) or a new calibration fixes it.
- **Intercept different from 0** means a constant offset, often a zeroing or a substrate effect.
- **Wide intervals** mean too few parts or too narrow a range. Extend the range before concluding that the methods agree.
- **Check the scatter of the points too.** The line describes average agreement. Whether single readings agree well enough depends on the spread around the line, which a measurement agreement plot shows directly.

## Common mistakes

- **Using ordinary least squares.** It assumes the reference is exact and biases the slope toward zero.
- **Guessing δ.** The slope depends on it. Measure both repeatabilities on the same kind of parts.
- **Reading a high correlation as agreement.** Two methods can correlate at 0.99 (here 0.993) and still differ by 7%. Correlation measures association, not agreement.
- **Choosing parts from normal production only.** A narrow range makes the slope uncertain. Select parts across the full range on purpose.
- **Testing the slope against 0.** The question is whether it equals 1, not whether it differs from 0.

## Frequently asked questions

### What is the difference between Deming regression and orthogonal regression?

Orthogonal regression is the special case δ = 1, where both variables have the same error variance and distances are measured perpendicular to the line. Deming regression allows any ratio. Many programs use the two names for the same tool.

### What if I do not know the error variance ratio?

Run a short repeatability study on each method. If that is impossible, δ = 1 is a common default when the two methods are of similar quality, but report the assumption and check how much the slope changes for other plausible values.

### Can I use a paired t-test instead?

A [paired t-test](learn:paired-t-test) on the differences tests only a constant offset. It cannot detect a proportional bias, where the differences grow with the reading, as in this example.

### How many parts do I need?

At least 20 to 40, spread evenly over the whole range in which the instruments will be used. More parts narrow the intervals; a wider range narrows them faster.

### Where does StatLab differ from common quality software?

The line and its standard errors are the same. Common quality software then takes the normal distribution for the intervals and p-values, and StatLab Student's t with n − 2 degrees of freedom: with few parts the normal ranges are too narrow, and two identical instruments come out different in 13% of studies of 20 parts and 21% of studies of 6, by our simulations, counting a slope unlike 1 or a gap in the middle as a difference. In plain words also weighs those two questions together, so that two identical instruments are called different in about 5% of studies. StatLab adds the jackknife, the test of the slope against 1 and of the intercept against 0, the gap between the instruments with its interval, and δ estimated from repeated readings. Common quality software predicts Y from the least-squares line, which is the better one for guessing a single reading of Y from a reading of X; StatLab reads the orthogonal line itself, which tells how the true sizes relate, and prints the least-squares line beside it.
