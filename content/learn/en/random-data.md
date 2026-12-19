---
title: Random data: generate random samples for simulation
description: How random data are generated from a distribution, what a seed does for reproducibility, and examples: the inverse transform and a control chart simulation.
slug: random-data
category: data
tools: calc.random
related: probability-distributions, distribution-plot, patterned-data, randomization-test, bootstrap-one-sample, control-charts-explained
updated: 2026-12-02
---

**Random data** are values drawn by the computer from a probability distribution you choose: 100 values from a normal distribution with mean 50 and standard deviation 2, say, or 30 counts from a Poisson distribution with mean 1.5. Because you know exactly what process produced them, they are the ideal test bed: you can see what pure chance looks like, check how often a method gives a false alarm, rehearse an analysis before the real data arrive, or teach a concept with as many samples as you like.

## In plain words

Random data are made-up values the computer draws from a pattern you choose, like dealing cards from a deck you built yourself. Because you know exactly what produced them, they show what pure chance looks like. You can use them to see how much a sample wanders from the truth, to rehearse an analysis before real data arrive, or to check how often a method raises an alarm when nothing has changed.

## When to use it

- **Teaching and intuition.** Show how much a histogram, a mean or a standard deviation varies from sample to sample even when the process does not change.
- **Checking a method.** Simulate a stable process to see how often a control chart, a test or a capability index gives a misleading answer.
- **Planning.** Try a sample size or a sampling plan on simulated data before committing to it; see also [how many samples you need](learn:how-many-samples).
- **Monte Carlo studies.** Combine random part dimensions to estimate how often an assembly will fall out of tolerance.
- **Random selection.** Pick which parts to inspect, or randomize the run order of an experiment.

For regular sequences such as 1, 2, 3 or repeated factor levels, use [patterned data](learn:patterned-data) instead.

## How it works

**Uniform numbers.** A pseudo-random number generator produces a long sequence of numbers between 0 and 1 that pass statistical tests of randomness. The sequence is completely determined by its starting value, the **seed**. Same seed, same generator, same software version: same numbers, every time. Without a seed, the generator starts from something like the clock, and each run differs.

**Any other distribution.** The most general method is the inverse transform: draw a uniform number u and return the value of the distribution that has probability u below it.

```formula
x = F⁻¹(u)
```

For the normal distribution, F⁻¹ is the inverse normal CDF, NORMINV(u, mean, sd). For a discrete distribution, such as the binomial or the Poisson, return the smallest k whose cumulative probability F(k) is at least u. Libraries often use faster special-purpose methods, but the result has the same distribution.

**Reproducibility.** Record the seed, the generator and the software version with any simulation you report. The same seed in a different program, or a different version of the same one, usually gives different numbers.

## Example

**The inverse transform by hand.** Six uniform numbers turn into six values from a normal distribution with mean 50 and standard deviation 2 through NORMINV(u, 50, 2), the same function that StatLab's [calculator](learn:calculator) and [super calculator](learn:super-calculator) provide:

| u | 0.512 | 0.087 | 0.934 | 0.271 | 0.655 | 0.990 |
| --- | --- | --- | --- | --- | --- | --- |
| x = NORMINV(u, 50, 2) | 50.06 | 47.28 | 53.01 | 48.78 | 50.80 | 54.65 |

A small u gives a value in the lower tail, u near 0.5 a value near the mean, and u = 0.990 a value 2.33 standard deviations above it. For a Poisson count with mean 1.5 and u = 0.40: POISSONCDF(0, 1.5) = 0.223 is below 0.40 and POISSONCDF(1, 1.5) = 0.558 is above it, so the count is 1.

**What a sample looks like.** One hundred values drawn from the same normal distribution (mean 50, standard deviation 2) with a fixed seed have a sample mean of 50.09, a standard deviation of 1.83, and run from 46.14 to 54.51:

```chart
{"type": "histogram", "title": "100 random values from a normal distribution, mean 50, sd 2", "values": [49.99, 52.09, 51.48, 51.45, 53.24, 47.59, 48.75, 47.36, 49.78, 52.0, 49.96, 50.99, 46.18, 50.29, 48.19, 53.55, 51.77, 51.9, 49.88, 51.23, 51.32, 49.31, 49.01, 49.77, 48.79, 48.81, 49.43, 48.54, 51.53, 46.81, 51.65, 48.75, 48.91, 47.3, 49.71, 49.5, 50.38, 48.93, 50.19, 53.64, 50.82, 48.85, 51.91, 49.74, 51.19, 51.23, 49.22, 46.14, 49.3, 51.1, 49.24, 50.88, 51.96, 48.91, 52.46, 53.24, 52.16, 52.33, 52.19, 54.51, 50.37, 50.0, 51.21, 48.18, 46.89, 48.24, 50.75, 50.95, 46.93, 46.23, 49.37, 49.62, 49.9, 51.34, 52.46, 50.46, 51.23, 47.81, 47.65, 50.47, 51.33, 51.45, 51.19, 51.57, 51.62, 46.5, 48.53, 50.91, 51.19, 46.98, 52.35, 49.12, 49.54, 50.55, 51.5, 47.13, 51.98, 50.15, 48.46, 49.45], "xLabel": "Value"}
```

Even from a perfectly normal process, the histogram is lumpy and the standard deviation came out 8% below the true 2. Keep that in mind before reading too much into the shape of 100 real measurements.

**A simulation: false alarms on a control chart.** Draw 25 subgroups of 5 from a stable normal process (mean 50, standard deviation 2), build an Xbar chart with limits from the same data (x̿ ± A₂R̄, with A₂ = 0.577), and check whether any subgroup mean falls outside the limits. Repeated 100,000 times with a fixed seed, 6,562 charts, or 6.6%, showed at least one point beyond a limit, although nothing ever changed. Theory agrees: with known limits, each point has a 0.0027 chance of falling outside, so 25 points give 1 − (1 − 0.0027)²⁵ = 6.5%. About one stable chart in 15 will show a Test 1 signal, which is why a single point outside the limits calls for investigation, not panic.

## How to read the results

### In plain words

A hundred values drawn from a process centered at 50, with a typical distance of 2 from the center, came out with an average of 50.09 and a typical distance of 1.83, 8% below the truth, and a lumpy histogram, its bars counting the values in each range uneven. That is what chance alone does to a sample of 100, so do not read too much into the shape of 100 real measurements. The simulation of a steady process found at least one point outside the chart's lines on 6.6% of charts with 25 groups, though nothing ever changed: expect an occasional false alarm. Draw several samples, not one, to see how much results wander.

### The details

- **Compare sample statistics with the true parameters.** The gap is sampling error, the same error your real data carry.
- **Look at many samples, not one.** Draw several and see how much histograms, means and standard deviations change.
- **Report simulation results with their precision.** A proportion p estimated from N runs has a standard error of √(p(1 − p)/N); for 6.6% from 100,000 runs, that is about 0.08 percentage points.

## Common mistakes

- **Not recording the seed.** Without it, nobody, including you, can reproduce the numbers.
- **Reusing one seed for runs meant to be independent.** They will be identical, not independent.
- **Too few simulation runs.** Ten runs of a rare event tell you almost nothing.
- **Simulating the wrong model.** Normal random data say nothing about a skewed or drifting real process.
- **Mixing simulated data with real data** in the same worksheet without labels.

## Frequently asked questions

### What is a random seed?

The starting value of a pseudo-random number generator. Setting it makes the sequence repeatable, so a simulation or a random sample can be reproduced exactly.

### Are computer-generated random numbers truly random?

No. They are pseudo-random: produced by a deterministic formula, but with statistical properties indistinguishable from true randomness for simulation work. They are not suitable for security purposes.

### How do I generate normally distributed random numbers?

Draw uniform numbers between 0 and 1 and transform each with the inverse normal CDF, NORMINV(u, mean, sd). See [probability distributions](learn:probability-distributions) for the other inverse functions.

### How many simulation runs do I need?

Enough that the standard error of your answer is small compared with the precision you need. For a probability near 5%, 10,000 runs give a standard error of about 0.2 percentage points; 100,000 runs, about 0.07.
