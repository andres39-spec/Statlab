---
title: Response optimizer: desirability functions for several responses
description: How the response optimizer uses Derringer–Suich desirability functions to find settings that balance several responses, with a coating example worked through.
slug: response-optimizer
category: regression
tools: stat.regression.optimizer
related: regression-analysis, response-surface-design, factorial-design, contour-plot, doe-explained
updated: 2026-12-02
---

The **response optimizer** finds the factor settings that best satisfy several goals at once, using models you have already fitted. It turns each response into a desirability between 0 (unacceptable) and 1 (ideal), combines them into one composite desirability, and searches the factor space for the settings that make it largest. The method is the desirability approach of Derringer and Suich (Journal of Quality Technology, 1980).

## In plain words

Real processes rarely have one goal. A coating should be thick enough but not too thick, and stick as hard as possible, and the settings that help one goal can hurt another. The response optimizer scores how well each result meets its goal, from 0 for unacceptable to 1 for ideal, combines the scores into one, and searches for the settings that make it highest, much like choosing a house by weighing price, size and commute together.

## When to use it

- You ran a designed experiment, such as a [response surface design](learn:response-surface-design) or a [factorial design](learn:factorial-design), and fitted a model for each response.
- The responses pull in different directions: higher temperature improves adhesion but makes the coating too thick.
- You need one recommended setting, with predicted values for every response, to confirm with a few runs.
- You want to see how much you give up on one response to gain on another.

The optimizer is only as good as the models behind it. Fit and check each one first with [regression analysis](learn:regression-analysis).

## How it works

**1. A desirability for each response.** You give each response a goal and limits:

- **Maximize**: a lower limit L (below it, d = 0) and a target T (at or above it, d = 1).
- **Minimize**: a target T (at or below it, d = 1) and an upper limit U (above it, d = 0).
- **Target**: L, T and U; d rises from 0 at L to 1 at T and falls back to 0 at U.

Between the limits, d moves along a straight line or a curve. For a response to maximize:

```formula
d = ((ŷ − L) / (T − L))ʳ    for L ≤ ŷ ≤ T
```

For a target, the left side uses ((ŷ − L)/(T − L))ʳ¹ and the right side ((U − ŷ)/(U − T))ʳ². The shape exponent r sets how strict the goal is: r = 1 is linear, r > 1 demands being close to the target before d gets high, and r < 1 is satisfied by being merely near it.

**2. A composite desirability.** The individual desirabilities combine as a weighted geometric mean, where the importance wᵢ says how much each response counts:

```formula
D = (d₁^w₁ · d₂^w₂ · … · dₖ^wₖ)^(1 / Σwᵢ)
```

Because it is a product, D is 0 whenever any one response is unacceptable. A setting cannot make up for a failed response by doing very well on another.

**3. A search.** The optimizer evaluates D over the region of the experiment (usually by a fine grid plus a local search) and reports the settings with the highest D.

## Example

A finishing line applies a powder coating to steel brackets. An experiment varied cure temperature (160 to 200 °C) and cure time (10 to 20 min), and gave these models, in coded units where A and B run from −1 to +1 (A = (temperature − 180)/20, B = (time − 15)/5):

```formula
Thickness = 24.0 + 3.0A + 2.0B + 0.8AB − 0.5A²
Adhesion  = 10.5 + 1.2A + 0.6B + 0.3AB − 0.9A² − 0.4B²
```

The goals, with r = 1 and equal importance:

| Response | Goal | Lower | Target | Upper |
| --- | --- | --- | --- | --- |
| Film thickness (µm) | Target | 20 | 25 | 30 |
| Pull-off adhesion (MPa) | Maximize | 8 | 12 | |

A search over the experimental region (a grid, then a local search, then the exact optimum) finds the best compromise at A ≈ 0.265 and B ≈ 0.109, that is about 185.3 °C for 15.5 min:

| Response | Predicted | Desirability |
| --- | --- | --- |
| Thickness | 25.00 µm | 1.000 |
| Adhesion | 10.82 MPa | 0.706 |
| Composite D | | 0.840 |

The trade-off is plain if you hold the time at 15.5 min and move the temperature:

| Temperature (°C) | 160 | 170 | 180 | 185 | 190 | 195 | 200 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Thickness (µm) | 20.62 | 22.54 | 24.20 | 24.94 | 25.61 | 26.23 | 26.78 |
| Adhesion (MPa) | 8.43 | 9.72 | 10.56 | 10.81 | 10.95 | 10.97 | 10.89 |
| D | 0.115 | 0.466 | 0.733 | 0.833 | 0.804 | 0.749 | 0.682 |

```chart
{"type": "lines", "title": "Desirability versus cure temperature at 15.5 min", "x": ["160", "170", "180", "185", "190", "195", "200"], "series": [{"name": "d thickness", "y": [0.124, 0.507, 0.84, 0.988, 0.877, 0.754, 0.644]}, {"name": "d adhesion", "y": [0.107, 0.429, 0.639, 0.702, 0.737, 0.743, 0.721]}, {"name": "Composite D", "y": [0.115, 0.466, 0.733, 0.833, 0.804, 0.749, 0.682]}], "xLabel": "Cure temperature (°C)", "yLabel": "Desirability"}
```

The highest adhesion the model allows anywhere in the region, 11.32 MPa, comes at about 196.7 °C and 20 min, where the film is 28.8 µm thick, almost out of range. The optimizer gives up half a megapascal of adhesion to hold the thickness on target.

## How to read the results

### In plain words

The best compromise is about 185 degrees for 15.5 minutes. There the film is right on its 25 micrometer target, a perfect score, while adhesion reaches 10.8 MPa, a score of about 0.71: adhesion is where the compromise gives ground. Higher adhesion is possible, about 11.3 MPa near 197 degrees and 20 minutes, but there the film is almost too thick. The overall score stays fairly high from 180 to 190 degrees, so ordinary temperature drift is tolerable. The predictions are averages, and single brackets will scatter around them: run a few parts at the chosen setting before you change the process.

### The details

- **Read the individual desirabilities, not only D.** D = 0.840 says the compromise is good overall; d = 0.706 for adhesion says that response is where you are giving ground.
- **Check how sharp the peak is.** In the table, D stays above 0.73 from 180 to 190 °C, against 0.833 near the optimum. A broad peak means the process tolerates normal drift in temperature; a sharp one means you need tight control.
- **Predictions are means.** At the optimum, individual brackets still scatter around 25 µm by the model's S. If the spread matters, add the standard deviation as a response to minimize, or check that the prediction interval fits inside the limits.
- **Confirm with real runs.** Run a few parts at the recommended setting and compare them with the predicted values before you change the control plan.

## Common mistakes

- **Optimizing outside the experimental region.** The models were fitted from 160 to 200 °C; a recommendation at 215 °C is a guess.
- **Setting limits that reward the impossible.** If no setting can reach the target, every d stays low and D shows little difference between settings. Base L, T and U on the specification and on what the process can do.
- **Treating D as a probability.** It is a score for comparing settings, not the chance that parts meet the specification.
- **Forgetting other responses.** A setting that is ideal for thickness and adhesion may double the energy cost. Put every response that matters into the optimization.
- **Using models that do not fit.** A model with curvature it cannot capture will steer the optimizer to the wrong corner. Check each model's residuals first.

## Frequently asked questions

### What is a good composite desirability?

There is no fixed threshold. A D close to 1 means every response meets its target; a D around 0.5 to 0.8 is a reasonable compromise when goals conflict. Compare D between candidate settings rather than against a fixed number.

### What is the difference between weight and importance?

The shape exponent r, sometimes called the weight, changes how fast one response's desirability rises toward its target. The importance changes how much that response counts in the composite. Here, giving adhesion twice the importance of thickness does not move the optimum at all, because the best setting already holds the thickness exactly on target, where its desirability is 1 whatever its importance; only D changes, to 0.793.

### Can the optimizer handle categorical factors?

Yes: it evaluates D at each level of the categorical factor and keeps the best. The recommendation then names a level, such as a supplier or a nozzle type.

### Why not just overlay contour plots?

You can, and for two factors a [contour plot](learn:contour-plot) of each response is a good check. The optimizer adds a single number to rank settings and scales to more factors than you can plot.
