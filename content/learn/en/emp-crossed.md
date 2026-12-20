---
title: EMP crossed study: probable error and the four monitor classes
description: How Wheeler's EMP method rates a measurement system with the probable error, the intraclass correlation and four monitor classes, with a worked example.
slug: emp-crossed
category: msa
tools: stat.quality.gage.emp
related: gage-rr-crossed, measurement-system-analysis-explained, chunky-data-check, xbar-r-chart, analysis-of-means, gage-run-chart
updated: 2026-12-02
---

**EMP**, short for Evaluating the Measurement Process, is Donald Wheeler's approach to measurement system studies. It uses the same crossed data as a [crossed gage R&R](learn:gage-rr-crossed), with every operator measuring every part several times, but summarizes them differently. Instead of percentages of standard deviations, it reports the **probable error** of a single reading, checks whether readings are recorded in a sensible unit, and rates the system with the **intraclass correlation**: the share of the variance in the readings that comes from the parts. That share places the system in one of four monitor classes, which say how well the readings can track the process.

## In plain words

Before trusting a gauge, you want to know how much of what it shows is the parts and how much is the gauge itself. In this study each inspector measures the same few parts twice. The method then answers three plain questions: how far a single reading can stray, whether readings are recorded in a sensible unit, and what share of the variation in the readings comes from real differences between parts. That share rates the gauge from first class, where it sees changes in the process clearly, to fourth class, where it hardly sees them.

## When to use it

- You want to know whether a measurement system is good enough for process monitoring and improvement, not only for accepting parts against a tolerance.
- A gage R&R gives a high %Study Var, and you suspect the verdict is harsher than the gauge deserves.
- You need to check the recording unit: are readings too coarse, or full of meaningless digits?
- You have crossed data: several parts, two or more operators, and two or more readings per operator and part.

## How it works

**1. Repeatability from ranges.** For each combination of part and operator, take the range of the repeat readings. Check the ranges on a range chart (upper limit D₄ × R̄; 3.267 × R̄ for two readings). If they are in control, estimate the standard deviation of repeatability and the probable error:

```formula
σ_pe = R̄ / d₂
PE = 0.675 × σ_pe
```

Half of all readings fall within one probable error of the average that many repeat readings of the same part would give. It is the natural size for the uncertainty of a single reading.

**2. Check the measurement increment.** Wheeler's rule of thumb is that the recording unit should lie between 0.2 PE and 2 PE. Smaller units record noise; larger units throw information away (see [chunky-data check](learn:chunky-data-check)).

**3. Check operator differences.** Plot the averages of the repeat readings on an average chart with limits X̿ ± A₂R̄, grouped by operator, and compare the operator averages. Wheeler tests them with an analysis of main effects, a close relative of the [analysis of means](learn:analysis-of-means). Detectable operator biases are something to fix, not something to average away.

**4. Estimate product variation and the intraclass correlation.** With σ_p for the parts and σ_e for measurement error (repeatability plus any operator effect):

```formula
ρ = σ_p² / (σ_p² + σ_e²)
attenuation = 1 − √ρ
```

The **attenuation** is how much a process signal, such as a shift in the mean, shrinks when you see it through the measurements, on a control chart scale.

**5. Classify the system:**

| Class | Intraclass correlation ρ | Attenuation of process signals |
| --- | --- | --- |
| First class monitor | 0.8 to 1.0 | less than about 11% |
| Second class monitor | 0.5 to 0.8 | about 11% to 29% |
| Third class monitor | 0.2 to 0.5 | about 29% to 55% |
| Fourth class monitor | below 0.2 | more than 55% |

Wheeler's view is that first, second and third class monitors can all be used to track a process on a control chart, with weaker signals as the class drops; a fourth class monitor is of little use for that.

## Example

A seal plant checks a Shore A durometer used on molded O-rings. Five seals are each measured twice by three inspectors, in random order. The durometer reads in whole Shore A units.

| Seal | A, 1 | A, 2 | B, 1 | B, 2 | C, 1 | C, 2 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 70 | 66 | 69 | 68 | 67 | 68 |
| 2 | 70 | 71 | 71 | 75 | 71 | 71 |
| 3 | 69 | 69 | 69 | 70 | 70 | 69 |
| 4 | 72 | 71 | 71 | 73 | 71 | 70 |
| 5 | 72 | 73 | 74 | 72 | 72 | 73 |

**Repeatability.** The 15 ranges average R̄ = 1.4. The largest range, 4, is below the range chart limit 3.267 × 1.4 = 4.57, so repeatability is consistent. Then σ_pe = 1.4/1.128 = 1.241 and PE = 0.675 × 1.241 = 0.84 Shore A.

**Increment.** 0.2 PE = 0.17 and 2 PE = 1.68. The recording unit of 1 Shore A lies inside that range, so whole units are adequate.

**Operators.** The inspector averages are A 70.3, B 71.2 and C 70.2. Their range, 1.0, divided by 1.91 (the bias correction for a single range of three values) gives 0.523; removing the repeatability those averages carry leaves σ_o² = 0.523² − 1.241²/10 = 0.120. In a two-way ANOVA with the interaction pooled, the operator effect is not significant (p = 0.12).

**Parts and ρ.** The seal averages range from 68.0 to 72.67. That range, 4.67, divided by 2.48 (the factor for a single range of five values) gives 1.881; removing repeatability leaves σ_p² = 1.881² − 1.241²/6 = 3.281. With σ_e² = 1.540 + 0.120 = 1.660:

- ρ = 3.281/(3.281 + 1.660) = **0.66**, a **second class monitor**.
- Attenuation = 1 − √0.66 = 18.5%.
- Without the operator effect, ρ would be 3.281/(3.281 + 1.540) = 0.68.

```chart
{"type": "control", "title": "Average chart of seal hardness by inspector and seal", "y": [68.0, 70.5, 69.0, 71.5, 72.5, 68.5, 73.0, 69.5, 72.0, 73.0, 67.5, 71.0, 69.5, 70.5, 72.5], "x": ["A1", "A2", "A3", "A4", "A5", "B1", "B2", "B3", "B4", "B5", "C1", "C2", "C3", "C4", "C5"], "center": 70.57, "ucl": 73.2, "lcl": 67.93, "xLabel": "Inspector and seal", "yLabel": "Average hardness (Shore A)"}
```

In StatLab, **Stat › Quality Tools › Gage study › EMP crossed** takes the part, operator and reading columns. It estimates the variances from the two-way ANOVA (with the interaction, p = 0.916 here, pooled), as a crossed gage R&R does, rather than from the ranges of the averages, so its numbers differ a little from the hand calculation above: test-retest σ = 1.131 and PE = 0.763 Shore A, ρ = 0.693 with the operators' bias (0.719 without), a second class monitor with an attenuation of 16.8%. The **Xbar and R** method, from the ranges alone, gives PE = 0.821 and ρ = 0.687. Its effective increments run from 0.22 PE to 2.2 PE (0.168 to 1.68 here), so whole units are still right, and its analysis of main effects puts the inspectors' averages, 70.3, 71.2 and 70.2, inside the decision limits of 69.84 to 71.30. It prints the ANOVA, the components, the intraclass correlations with their classes, the effective resolution and the four charts: repeatability, signal to noise, main effects and mean ranges.

## How to read the results

### In plain words

A single durometer reading is good to about 0.8 Shore A units: half of all readings land within 0.84 of the value many repeats would average to. Recording whole units is fine for a gauge this good. The three inspectors read about the same. About two thirds of the variation in the readings comes from the seals themselves, which makes this a second class gauge: a real change in the process would show on a chart at about 81% of its true size. That is good enough to track the process, so keep the gauge, and repeat the study with seals that span production if you need a sharper answer.

### The details

- **A single reading is good to about ±0.8 Shore A.** That is what the probable error says: half of all readings fall within 0.84 of the average that many repeats would give.
- **The durometer is a second class monitor.** About two thirds of the variation in the readings comes from the seals. A shift in the process would show on a control chart at about 81% of its true size.
- **The average chart agrees.** Only one average (inspector C on seal 1) falls outside the limits: these seals differ by amounts close to what the durometer can resolve. The patterns are similar for all three inspectors, which fits the absence of an interaction.
- **Compare with the gage R&R verdict.** The same data give a measurement share of standard deviation of √(1.660/4.941) = 58%, which a 30% guideline would call unacceptable. EMP's point is that ratios of standard deviations overstate the problem, because standard deviations do not add; variances do.
- **Use parts that represent production.** Five seals give a rough estimate of σ_p. If production data give a better one, use it for ρ.

## Common mistakes

- **Using a range chart that is out of control.** An out-of-control range means the repeatability is not a single number yet. Find the cause first.
- **Averaging away operator bias.** If one operator reads high, train or fix the method; then repeatability alone decides the class.
- **Reading ρ from parts chosen to be extreme.** Hand-picked extreme parts inflate σ_p and ρ. Parts should reflect the production spread.
- **Recording more digits than the probable error supports.** Extra digits look precise but add nothing.

## Frequently asked questions

### How is EMP different from a gage R&R?

The data are the same. EMP uses ranges and charts to check consistency, reports the probable error, and rates the system by the share of variance from the parts. A gage R&R reports ratios of standard deviations to the study variation and the tolerance.

### What is the intraclass correlation in plain words?

It is the correlation you would expect between two readings of the same part. If ρ = 0.66, two readings of the same seal have a correlation of 0.66; with ρ = 1 they would always match.

### Why 0.675 in the probable error?

For a normal distribution, half of the values lie within 0.675 standard deviations of the mean. So the probable error is the median size of a measurement error.

### Can a fourth class monitor be used at all?

It can still sort parts that are far apart, but it is poor for tracking a process: most of what it shows is measurement noise.
