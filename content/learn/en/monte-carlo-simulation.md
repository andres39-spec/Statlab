---
title: Monte Carlo simulation: predict an output from uncertain inputs
description: What a Monte Carlo simulation does, when to use it for tolerance stack-ups and cost estimates, and a worked example that predicts how many assemblies fall outside their gap limits.
slug: monte-carlo-simulation
category: improvement
tools: project.risk.monte-carlo
related: fmea-explained, process-capability-explained, normal-distribution-explained, probability-distributions, cp-cpk-pp-ppk, random-data
updated: 2026-12-23
---

**A Monte Carlo simulation predicts how an output varies when it is built from inputs that vary.** You describe each input by a distribution (a mean and a spread, or a range), write how the output is calculated from them, and let the computer draw thousands of random sets of inputs. Each set gives one value of the output; together they show its whole range, its average, and the share that falls outside a limit. Engineers use it for tolerance stack-ups, cycle times, costs and any formula whose inputs are uncertain.

## In plain words

Some results depend on several things that each vary a little: a gap between parts depends on the length of each part, a project's cost on the price of each item. Adding up the worst cases makes the result look far riskier than it is, and adding up the typical values hides the risk. A Monte Carlo simulation does what you would do with a huge pile of real parts: it picks one of each at random, puts them together, writes down the result, and repeats that ten thousand times. The pile of results shows how often the gap is too small or too large, much like learning how a dice game turns out by playing it many times instead of guessing.

## When to use it

- **Tolerance stack-ups.** A gap, a length or a clearance made of several parts, each with its own tolerance.
- **Before an experiment or a capital request**, to see whether a proposed change can meet a goal at all.
- **Cycle times and lead times** built from several steps that vary.
- **Cost and benefit estimates** with uncertain prices, volumes or savings, such as the financial benefits of a project.
- **When a formula is not a simple sum.** For sums of independent normal inputs a closed formula gives the answer; for products, ratios, limits and mixed distributions the simulation is the practical way.

## How it works

1. **Write the transfer function**: how the output Y is calculated from the inputs, such as gap = housing − (part A + part B + part C).
2. **Describe each input** by a distribution: normal with a mean and standard deviation, uniform between two limits, triangular with a most likely value, or another shape that fits your data. Use data from the process where you have them, such as a [capability study](learn:process-capability-explained).
3. **Draw the inputs at random**, one value of each, and calculate Y. Repeat many times: 10,000 trials is a common start, and 100,000 or more when you care about rare results.
4. **Summarize Y**: its mean, standard deviation, a histogram, and the share of trials outside the specification limits, often written as parts per million (PPM).
5. **Ask what if**: change one input's spread or mean and run again to see which input matters most.

The answer is an estimate: a different random seed gives a slightly different count. The more trials, the smaller that wobble. A count of k trials out of N outside the limits is uncertain by about √k, so to estimate a rate of 100 PPM to within about 10% you need around 100 failures, or a million trials.

## How to do it in StatLab

Open the project workspace and choose **Project › Risk and Control › Monte Carlo simulation**. The tool sits in the project's current phase, usually Analyze or Improve, so the tollgate review and the storyboard report pick it up.

- **Inputs:** one row for each input, with its name (letters, digits and _, starting with a letter), its distribution (normal, uniform, triangular or lognormal) and the numbers that describe it.
- **Output:** its name and unit, the formula that combines the inputs, written as in the calculator, and the lower and upper specification limits if there are any. For the example below, with inputs named Housing, A, B and C, the formula is `Housing - (A + B + C)`; functions such as SQRT, EXP and IF work run by run.
- **Runs and seed:** how many random sets to draw, from 10 to 1,000,000 (10,000 when blank), and the seed that makes the run repeatable (1 when blank). The same seed always gives the same numbers, so a report can be checked later.

The result gives the output's mean, standard deviation, 0.135th percentile, median and 99.865th percentile, the parts per million below, above and outside the limits, Pp and Ppk, and the runs where the formula gave no number; each input's **share of the variation** is its squared correlation with the output over the sum for all inputs, exact for a sum of independent inputs and a guide otherwise. The drawing is the output's histogram against the limits, with each input's share beneath it. To compare the current process with a proposal, add a second simulation to the same phase and change the inputs there.

## Example: a gap in a gearbox cover

A plant assembles a gearbox cover in which three parts sit in a housing. The gap left at the end must be between **0.10 and 0.50 mm**, so that a seal fits. Data from the plant's capability studies give each dimension as normal:

| Input | Mean (mm) | Standard deviation (mm) |
| --- | --- | --- |
| Housing length | 50.00 | 0.04 |
| Part A | 20.00 | 0.03 |
| Part B | 15.00 | 0.03 |
| Part C | 14.70 | 0.02 |

```formula
gap = Housing - (A + B + C)
mean of the gap = 50.00 − (20.00 + 15.00 + 14.70) = 0.30 mm
```

**Worst case.** If every part sits at its mean ± 3 standard deviations, the gap could range from 0.30 − 0.36 = −0.06 mm to 0.30 + 0.36 = 0.66 mm, outside the limits at both ends. The worst case says the design does not work.

**Simulation.** A run of 100,000 trials with seed 1 draws each dimension at random and works out each gap. The gaps average 0.2999 mm with a standard deviation of 0.0614 mm. 110 of the 100,000 trials fall outside the limits, 1,100 PPM (520 below and 580 above), close to the **1,177 PPM** the normal formula gives, since for independent normal inputs the standard deviations add as squares:

```formula
s(gap) = √(0.04² + 0.03² + 0.03² + 0.02²) = √0.0038 = 0.0616 mm
z = (0.50 − 0.30) / 0.0616 = 3.24, P(outside) = 2 × 0.000588 = 0.00118
```

**What if.** The housing has the largest spread. The team asks the supplier what a standard deviation of 0.02 mm would cost and runs the simulation again: the gap's standard deviation falls to 0.0508 mm and the share outside to **80 PPM** in the simulation (the normal formula gives about 88 PPM for 0.0510 mm), more than ten times fewer.

```chart
{"type": "curve", "title": "Gap between the parts, current housing", "mean": 0.30, "sd": 0.0616, "from": 0.10, "to": 0.50, "xLabel": "Gap (mm)"}
```

## How to read the results

### In plain words

The gap between the parts will almost always fit: about 11 or 12 covers in every 10,000 will have a gap that is too small or too large, not the disaster the worst case suggested. The housing is the part whose length varies most, so it is the one to work on. If the supplier can hold the housing twice as tightly, fewer than 1 cover in 10,000 will fail. The next step is to ask what that costs and compare it with the cost of the covers that fail today.

### The details

- **Mean and spread.** The simulated mean (0.2999 mm) and standard deviation (0.0614 mm) match the root-sum-of-squares calculation (0.300 and 0.0616 mm) within the run's own randomness, as they should for a linear sum of independent normal inputs. For a non-linear function, or inputs that are not normal, only the simulation gives the answer.
- **Share outside.** 1,177 PPM corresponds to a z of 3.24 at each limit, a Ppk of about 1.08 for the gap; the simulation gives 1,100 PPM and a Ppk of 1.085. A run of 100,000 trials estimates the share to within about ±20 failures, roughly ±18%.
- **Sensitivity.** Each input contributes its variance to the gap's: the housing gives 0.0016 of 0.0038 mm², 42%; parts A and B 24% each; part C 11%. StatLab's shares from the simulation are 42.4%, 24.0%, 23.5% and 10.2%. Halving the largest contributor's standard deviation gives the biggest gain.
- **Assumptions.** The inputs are assumed independent. If two parts come from the same tool and drift together, model that link, or the simulation will be optimistic.

## Common mistakes

- **Making up the input distributions.** The output is only as good as its inputs. Use process data, not drawing tolerances, where you have them.
- **Assuming independence that is not there.** Parts machined on one fixture, or costs that rise together, need a model of the link.
- **Too few trials for a rare result.** 1,000 trials cannot tell 50 PPM from 500 PPM.
- **Reporting a single run as exact.** Say how many trials and which seed, and expect another seed to differ a little.
- **Confusing the tolerance with the spread.** A drawing tolerance of ±0.12 mm is not a standard deviation of 0.12 mm.

## Check yourself

1. Why does the worst case overstate the risk of the gap? *Because it assumes every part is at its extreme at the same time, which almost never happens with independent parts.*
2. The simulation finds 3 failures in 1,000 trials. Is the failure rate 3,000 PPM? *That is the estimate, but it is rough: with only 3 failures the true rate could easily be half or double. Run more trials.*
3. Which input should the team work on first? *The one that contributes most to the output's spread: here the housing, with 42%.*

## Frequently asked questions

### How many trials do I need?

Enough to see the results you care about many times. For the average and the standard deviation, 10,000 trials are plenty. For a share outside the limits, aim for at least 50 to 100 failures, which for 100 PPM means about a million trials.

### Why does the answer change a little each time?

Because the inputs are drawn at random. Fix the seed to repeat a run exactly, and raise the number of trials to make the difference between seeds small.

### Is Monte Carlo the same as root sum of squares?

For a sum of independent normal inputs they give the same answer, and root sum of squares is quicker. Monte Carlo also handles products, ratios, non-normal inputs and limits, where no simple formula exists.

### Can I use it for costs and benefits?

Yes. Describe each uncertain price or volume by a range, write the cost or saving as the output, and read the chance that the project falls short of its target.
