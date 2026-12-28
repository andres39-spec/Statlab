---
title: Split-plot design: hard-to-change factors, with an example
description: When a factor is hard to change, runs share its settings and the design is a split plot. How to plan one, its two errors, and a worked powder-coating example.
slug: split-plot-design
category: doe
tools: stat.doe.factorial.split-plot, stat.doe.factorial.analyze-split-plot
related: factorial-design, doe-explained, effects-plots, general-linear-model, definitive-screening-design, sample-size-2-level-factorial-design
updated: 2026-12-27
---

A **split-plot design** is an experiment in which some factors are set once for a whole group of runs, because changing them is slow or costly, while the others change from run to run. Each group is a **whole plot** and the runs within it are its **subplots**. The two kinds of factors are judged against two different errors, and treating the runs as if every one had been set up afresh gives wrong conclusions about both.

## In plain words

Say you want to compare two oven temperatures and two cookie recipes. Nobody heats the oven anew for each cookie: you heat it once and bake a tray with both recipes. The recipes are compared side by side on the same tray, so small differences show. The temperatures are compared between trays, and there may be only a few trays, however many cookies each holds. A split-plot design plans such an experiment on purpose, and its analysis asks two questions apart: did the oven matter, given how much one tray differs from the next, and did the recipe matter, given how much two cookies on one tray differ?

## When to use it

- One to three factors are hard to change: an oven's temperature, a mold, a batch of material, the position of a machine.
- The other factors are easy to change within each setting of those.
- Resetting everything for each run would make the experiment too long, or people would quietly skip the resets anyway.
- When every factor can be reset for every run, run a completely randomized [factorial](learn:factorial-design), which judges all of them equally well.

The names come from farm experiments: a whole field gets one irrigation, and its smaller plots get different seeds.

## How it works

Randomize twice: the order of the whole plots, then the order of the runs within each. Set the hard factors anew for every whole plot, even when the next one has the same setting; without that reset, two whole plots are really one.

A run's result then has two sources of scatter:

```formula
y = effects + (whole plot's own error) + (run's own error)
Variance between whole plots: σ²_WP     Variance within them: σ²
```

A hard-to-change factor is compared between whole plots, so its test uses the whole plots' error. An easy factor, and its interaction with a hard one, is compared within whole plots, where the whole plot's own error cancels. For a balanced design with m runs in each whole plot:

```formula
Hard factors, and their interactions:  F = MS(effect) / MS(whole-plot error)
Everything with an easy factor:        F = MS(effect) / MS(subplot error)
E[MS(whole-plot error)] = σ² + m·σ²_WP     E[MS(subplot error)] = σ²
σ̂²_WP = (MS(whole-plot error) − MS(subplot error)) / m
```

More runs in each whole plot sharpen the easy factors. Only more whole plots sharpen the hard ones.

If each repetition of the whole plots is done on its own day or with its own batch, make it a block, and its differences leave the whole plots' error.

## Example

A shop powder-coats steel panels. The cure oven's temperature (170 or 190 °C) takes an hour to settle, so it is hard to change. The gun voltage (60 or 90 kV) and the film build (50 or 80 µm) change from panel to panel. The team makes eight oven loads, four at each temperature with the oven set anew each time, and in every load cures four panels, one for each combination of voltage and film. The response is the coating's adhesion in megapascals.

| Load | Oven (°C) | 60 kV, 50 µm | 90 kV, 50 µm | 60 kV, 80 µm | 90 kV, 80 µm |
| --- | --- | --- | --- | --- | --- |
| 1 | 170 | 9.43 | 10.01 | 9.14 | 9.17 |
| 2 | 190 | 10.71 | 11.59 | 9.82 | 11.12 |
| 3 | 170 | 8.30 | 8.61 | 7.60 | 8.34 |
| 4 | 190 | 10.31 | 11.58 | 9.75 | 10.68 |
| 5 | 170 | 9.15 | 9.60 | 8.77 | 8.68 |
| 6 | 190 | 9.30 | 10.17 | 8.65 | 9.50 |
| 7 | 170 | 10.40 | 11.46 | 9.56 | 10.76 |
| 8 | 190 | 9.82 | 10.96 | 9.24 | 10.58 |

The analysis has two parts, each with its own error:

| Source | DF | SS | MS | F | p |
| --- | --- | --- | --- | --- | --- |
| **Between loads** | | | | | |
| Oven | 1 | 6.8450 | 6.8450 | 2.59 | 0.158 |
| Whole-plot error | 6 | 15.8374 | 2.6396 | | |
| **Within loads** | | | | | |
| Voltage | 1 | 5.1681 | 5.1681 | 101.41 | < 0.001 |
| Film | 1 | 3.1501 | 3.1501 | 61.81 | < 0.001 |
| Oven × voltage | 1 | 0.5778 | 0.5778 | 11.34 | 0.003 |
| Oven × film | 1 | 0.0008 | 0.0008 | 0.02 | 0.902 |
| Voltage × film | 1 | 0.0021 | 0.0021 | 0.04 | 0.841 |
| Subplot error | 19 | 0.9683 | 0.0510 | | |

The effects are 0.93 MPa for the oven, 0.80 for the voltage, −0.63 for the film and 0.27 for the oven and voltage together. The variance components are σ̂² = 0.0510 within a load and σ̂²_WP = (2.6396 − 0.0510)/4 = 0.6472 between loads: standard deviations of 0.23 and 0.80 MPa.

```chart
{"type": "scatter", "title": "Adhesion of the 32 panels by oven load", "x": [1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 6, 6, 6, 6, 7, 7, 7, 7, 8, 8, 8, 8], "y": [9.43, 10.01, 9.14, 9.17, 10.71, 11.59, 9.82, 11.12, 8.3, 8.61, 7.6, 8.34, 10.31, 11.58, 9.75, 10.68, 9.15, 9.6, 8.77, 8.68, 9.3, 10.17, 8.65, 9.5, 10.4, 11.46, 9.56, 10.76, 9.82, 10.96, 9.24, 10.58], "xLabel": "Oven load (odd: 170 °C, even: 190 °C)", "yLabel": "Adhesion (MPa)"}
```

## How to read the results

### In plain words

The gun voltage and the thickness of the film clearly matter. Going from 60 to 90 kilovolts adds about 0.80 megapascals of adhesion, and a film of 80 micrometers instead of 50 takes away about 0.63. The voltage helps more in the hotter oven: about 1.07 at 190 degrees and 0.54 at 170.

The oven's own effect looks like the largest of all, 0.93 megapascals, and yet the data cannot tell it from chance. Loads at the same temperature differ from each other by almost as much, and there were only four loads at each. If the temperature made no difference at all, a gap this large between the loads would still turn up about 16 times in 100. So spray at 90 kilovolts with the thinner film, and do not pay for a hotter oven yet. To settle the oven, run more loads: more panels in each load would not help. And find out why loads at the same setting differ so much, since that is most of the scatter here.

### The details

- **The oven is judged on 6 degrees of freedom, not 25.** Its F of 2.59 compares the temperatures with the scatter between loads: 32 panels are only 8 loads.
- **Voltage and film are judged within loads**, where the scatter is 0.23 MPa rather than 0.80, so effects of 0.63 and 0.80 stand far out.
- **Oven × voltage belongs to the subplots** though the oven does not: the voltage's effect is seen within every load, and the loads show whether it changes with the oven.
- **Analyzed as if every panel had its own oven setting, both answers change.** One pooled error of 0.6722 gives the oven p = 0.004, a false alarm, and hides the interaction at p = 0.36.
- **The next experiment needs loads.** The whole-plot error is σ² + 4σ²_WP, and 98% of it is the loads'.

## Common mistakes

- **Not noticing that the design is a split plot.** If the oven, the mold or the batch was not reset between runs, it is one, whatever the plan said.
- **Analyzing without the column of whole plots** when some were set up twice alike. Their runs then count as one whole plot, and every test uses the wrong error. The design StatLab writes has that column, **Whole plot**: choose it.
- **Skipping the reset** when two whole plots in a row have the same setting.
- **One whole plot for each setting of the hard factors.** Then nothing measures the scatter between whole plots, and the hard factors' effects cannot be tested.
- **Adding runs within the whole plots to learn about the hard factors.** Add whole plots.
- **Randomizing only once.** Shuffle the whole plots, then the runs within each.

## Frequently asked questions

### Is a split plot the same as blocking?

No. A block is a nuisance you are not studying, such as the day. A whole plot carries a factor you do want to study. The two combine: each repetition of the whole plots can be a block.

### What if a run is lost?

The exact tests need every whole plot to hold the same runs. StatLab asks you to leave out that whole plot; a mixed effects model, fitted by restricted maximum likelihood, can use every run.

### Can an unreplicated split plot be analyzed?

Yes, with care. With one whole plot for each setting there is no whole-plot error, so the hard factors' effects can only be compared with each other on a [normal plot of their own](learn:effects-plots). StatLab draws a plot for each part, since the two have different scatter.

### Which factors should be easy to change?

The ones you care most about, when you have the choice. They are compared within whole plots, where the scatter is usually smaller.
