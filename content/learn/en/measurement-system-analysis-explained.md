---
title: Measurement system analysis (MSA) explained: a practical guide
description: What measurement system analysis is, why measurement error matters, which study answers which question, and how to read gage R&R, bias and agreement results.
slug: measurement-system-analysis-explained
category: msa
tools:
related: gage-rr-crossed, type-1-gage-study, gage-linearity-and-bias, attribute-agreement-analysis, emp-crossed, process-capability-explained
updated: 2026-12-02
---

**Measurement system analysis (MSA)** is the set of studies that tell you how much of the variation in your data comes from the measurement rather than from the product, and whether the measurement is good enough for the job you give it. Every number on a control chart or in a capability study is a product value plus a measurement error. MSA estimates the size and the sources of that error (the gauge, the operators, the method, the environment), so that you know which decisions the data can support before you make them.

## In plain words

Every number you record is the true value of the part plus some error from measuring it. Measurement system analysis is the set of studies that tells you how big that error is and where it comes from: the gauge, the people using it, the method or the surroundings. Then you know which decisions your data can support, like checking that a ruler is fine enough before using it to sort parts that differ by a hair.

## Why measurement error matters

Measurement error adds to the variation you see. If the product varies with standard deviation σ_p and the measurement adds independent error σ_m, the readings vary with

```formula
σ_observed = √(σ_p² + σ_m²)
```

That has three practical consequences:

- **Capability looks worse than it is.** A process with a true Cp of 1.00 can show a lower Cp in the data, because the data also carry the gauge's scatter. See [process capability explained](learn:process-capability-explained).
- **Control charts react more slowly.** Process signals are diluted by noise, so shifts take longer to show.
- **Parts near the limits are misjudged.** A good part close to a limit can read outside it, and a bad part can read inside. Both errors cost money; one of them reaches the customer.

### A worked example

A turning process makes pins with a mean of 10.000 mm, a product standard deviation σ_p = 0.010 mm and limits of 9.970 to 10.030 mm. The true Cp is 0.060/(6 × 0.010) = 1.00, and 0.27% of pins (about 2,700 per million) are truly out of specification. The gauge has a measurement standard deviation σ_m = 0.004 mm.

- Observed σ = √(0.010² + 0.004²) = 0.01077 mm, so the observed Cp is 0.060/(6 × 0.01077) = 0.93.
- Measurement takes 13.8% of the observed variance, 37.1% of the observed standard deviation and 40% of the tolerance (6 × 0.004/0.060).
- Integrating over the product distribution, about 760 bad pins per million are accepted and about 3,400 good pins per million are rejected.
- A gauge twice as good (σ_m = 0.002 mm, 20% of the tolerance) cuts that to about 500 accepted bad pins and 1,070 rejected good pins per million.

The same gauge gives very different verdicts depending on the question. For sorting pins at the limits, 40% of the tolerance is a lot. For watching the process on a control chart, it is good: the product accounts for 86% of the variance, which in Wheeler's terms (see [EMP crossed](learn:emp-crossed)) makes it a first class monitor.

## What a measurement system can get wrong

Measurement error has two families: **accuracy** (does the gauge read the true value on average?) and **precision** (how much do repeat readings scatter?).

**Accuracy:**

- **Bias:** the average reading minus the true value at one point.
- **Linearity:** how bias changes across the measuring range.
- **Stability:** how bias and scatter drift over time.

**Precision:**

- **Repeatability:** variation when one operator measures the same part repeatedly with the same gauge. Often called equipment variation.
- **Reproducibility:** variation between operators, fixtures, labs or setups measuring the same parts. Often called appraiser variation.
- **Resolution:** the smallest step the gauge can show. Coarse steps hide variation; see the [chunky-data check](learn:chunky-data-check).

For attribute data, such as pass/fail judgments, the same ideas appear as agreement: within one appraiser (repeatability), between appraisers (reproducibility) and with a standard (accuracy).

## Which study answers which question

| Question | Study |
| --- | --- |
| Is the resolution fine enough, and does the gauge repeat and read true on a reference part? | [Type 1 gage study](learn:type-1-gage-study) |
| Does the gauge read true across its whole range? | [Gage linearity and bias](learn:gage-linearity-and-bias) |
| How much variation comes from repeats and operators, compared with the parts and the tolerance? | [Crossed gage R&R](learn:gage-rr-crossed) |
| The same, when the test destroys the part | [Nested gage R&R](learn:gage-rr-nested) |
| The same, with extra factors such as several gauges or labs, or missing data | [Expanded gage R&R](learn:gage-rr-expanded) |
| Is the gauge good enough to track the process on a control chart? | [EMP crossed](learn:emp-crossed) |
| What is the uncertainty of a measured value, from all sources? | [VDA 5 study](learn:vda-5-study) |
| How wide is the gray zone of a pass/fail gauge, and where does it switch? | [Attribute gage study](learn:attribute-gage-study) |
| Do inspectors agree with themselves, each other and the standard? | [Attribute agreement analysis](learn:attribute-agreement-analysis) |
| Does the gauge stay the same over weeks and months? | A control chart of a reference part, such as an [I-MR chart](learn:i-mr-chart) |

Two tools support the studies: a [gage R&R study worksheet](learn:gage-study-worksheet) plans the run order and keeps the study blind, and a [gage run chart](learn:gage-run-chart) shows every reading by part and operator before you look at any summary number.

## A sensible order of work

1. **Check resolution and the gauge alone.** A type 1 study on a reference part, under the best conditions, shows whether the gauge is fit to be studied further. If it fails here, operators will not save it.
2. **Check bias across the range** if the gauge measures more than one size. A linearity study at five or more reference values shows whether a span adjustment is needed.
3. **Study the measurement in real use.** A crossed gage R&R with about 10 parts spanning the process, 2 or 3 operators and 2 or 3 trials, in random order. Use nested or expanded designs when the situation requires.
4. **Decide what "good enough" means for this use.** Sorting parts at a limit, monitoring a process and running an experiment need different things (see below).
5. **Keep it stable.** Measure a reference part at fixed intervals and chart the readings. A shift on that chart means the earlier study no longer describes the gauge.

## Reading the verdicts

Different studies summarize the same error in different ways, and the denominators matter.

- **%Study Var** compares the measurement standard deviation with the total observed standard deviation in the study. It depends heavily on which parts you chose: parts that are too similar make any gauge look bad.
- **%Tolerance** compares 6σ_m with the width of the specification. Use it when the gauge is used to accept or reject parts.
- **%Contribution** compares variances. Unlike %Study Var, its parts add up to 100%.
- **Number of distinct categories (ndc)**, floor(1.41 × σ_p/σ_m), estimates how many groups of parts the gauge can tell apart. Five or more is the common target.
- **The intraclass correlation** ρ = σ_p²/(σ_p² + σ_m²), used in EMP, is the share of observed variance that comes from the product.
- **Q_MS and Q_MP** in a VDA 5 study compare twice the expanded uncertainty with the tolerance.

The common guidelines from the automotive MSA reference manual say that a gage R&R below 10% (of study variation or tolerance) is acceptable, 10% to 30% may be acceptable depending on the application and cost, and above 30% is not acceptable. They are guidelines, not laws. In the worked example above, the same gauge is "unacceptable" at 37% of study variation and a first class monitor by EMP. Both statements are true; they answer different questions.

## Common mistakes

- **Skipping MSA because the gauge is calibrated.** Calibration checks bias against a standard under lab conditions. It says nothing about operators, fixtures or the parts themselves.
- **Choosing parts from one batch.** If all parts are nearly alike, %Study Var and ndc look poor even with an excellent gauge. Choose parts that span the process, or judge by %Tolerance.
- **Treating one study as permanent.** Gauges wear, operators change and methods drift. Repeat studies after changes, and watch a reference part in between.
- **Averaging away an operator bias.** If one operator reads high, fix the method; do not just report a reproducibility number.
- **Using percentages without context.** A gauge that is marginal for sorting can be fine for SPC, and the reverse.

## Frequently asked questions

### What is the difference between MSA and calibration?

Calibration compares a gauge with a traceable standard and corrects or documents its bias, usually in a lab. MSA studies the whole measurement process in use: gauge, people, method, parts and environment.

### How often should I repeat a measurement system study?

After any change to the gauge, fixture, method, software or operators, and at a regular interval set by risk. Between studies, a control chart of a reference part shows whether anything has changed.

### Is a gage R&R below 10% always required?

No. The 10% and 30% values are guidelines. What matters is whether the measurement supports the decision: sorting at the limits, monitoring a process, or detecting an effect in an experiment.

### Can I do MSA with an automated gauge and no operators?

Yes. Without operators, reproducibility comes from other sources, such as fixtures, loading or stations, and a type 1 study plus a parts-by-repeats study often covers it.

### Does MSA apply to pass/fail inspection?

Yes. Use an [attribute gage study](learn:attribute-gage-study) for a mechanical pass/fail gauge with measurable reference parts, and [attribute agreement analysis](learn:attribute-agreement-analysis) for decisions made by people.
