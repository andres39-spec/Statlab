---
title: Definitive screening design: what it is, with an example
description: How a definitive screening design tests many factors at three levels in few runs, what stays clear of what, fake factors, and a worked laser-weld example.
slug: definitive-screening-design
category: doe
tools: stat.doe.screening.definitive, stat.doe.screening.analyze
related: screening-design, factorial-design, response-surface-design, regression-analysis, optimal-design, doe-explained
updated: 2026-12-27
---

A **definitive screening design** (DSD) is a small experiment that tests many numeric factors at three levels each, low, middle and high, in about twice as many runs as factors. No main effect is mixed with another or with any two-factor interaction or square, so it finds the few factors that matter and also shows which of them have a best setting inside the range. Bradley Jones and Christopher Nachtsheim introduced it in 2011.

## In plain words

Picture a cook with six things to adjust in a recipe and time for only seventeen trials. Changing one thing at a time would never show that two of them work together, or that one is best somewhere in the middle. This design changes many settings at once, in pairs of opposite trials: whatever one trial sets high, its partner sets low. Opposite trials let each setting's own push be read cleanly, and the trials with a setting in the middle show whether there can be too much of a good thing. At the end the cook knows which few settings to care about and roughly where to put them.

## When to use it

- You have six or more factors, most of them numbers you can set to a middle value.
- You suspect that some factor has a peak or a valley inside its range, which a two-level [screening design](learn:screening-design) can only hint at.
- You expect only a few factors to matter. With many active effects, the interactions and squares are too mixed with each other to sort out.
- For four factors or fewer, a [factorial](learn:factorial-design) with center points or a [response surface design](learn:response-surface-design) usually does more for a similar number of runs.

## How it works

The design starts from a **conference matrix** C: a square table of order m with 0 on its diagonal, −1 and +1 everywhere else, and columns that are orthogonal to each other.

```formula
C′C = (m − 1)·I
Design = C, then −C, then a row of zeros: 2m + 1 runs for m factors
```

Each row of C and its mirror image in −C are a **fold-over pair**: the same settings with every sign reversed. In each pair one factor sits at its middle. This gives the design its properties:

- **Main effects are orthogonal**, so each is estimated as if the others were not there.
- **Main effects are clear of every two-factor interaction and every square.** Reversing all the signs changes a main effect's column and leaves a product of two columns as it was, so the two never overlap.
- **Squares can be estimated**, since every factor is run at three levels.
- **Interactions and squares are partly correlated with each other**, never completely. That is the price of so few runs.

With six or more factors, the runs hold a full quadratic model in any three of them.

**Fake factors.** There is a conference matrix only for even orders, so an odd number of factors takes the next one up and leaves a column out. The columns left out, called fake factors, cost runs but give degrees of freedom for the error that no effect can disturb. Building a design for two factors more than you have, four more runs, is usually worth it: with 2m + 1 runs for exactly m factors, few degrees of freedom are left once several effects are in the model.

**Factors of two levels.** A supplier has no middle. As Jones and Nachtsheim showed in 2013, its zeros become low and high, opposite in each pair, and the center runs come in pairs too. Main effects stay clear of interactions and squares, and become slightly correlated with each other.

**The analysis.** There are more candidate terms than runs (with six factors, 6 main effects, 6 squares and 15 interactions for 17 runs), so the terms are chosen step by step, as in stepwise [regression](learn:regression-analysis). Starting from the constant alone, the term that explains most enters, and among the models along the way the one with the lowest AICc is kept. AICc rewards a close fit and charges for each term. Under **heredity**, an interaction or a square may enter only after its main effects.

## Example

A shop laser-welds copper tabs to battery cells. Six settings might affect the peel force of the weld: A, laser power (320 to 400 W); B, welding speed (80 to 120 mm/s); C, focus offset (−0.4 to 0.4 mm); D, gas flow (10 to 20 L/min); E, clamp force (40 to 80 N); and F, wobble width (0.2 to 0.6 mm). The team builds the design for eight factors and leaves two out, which gives 17 runs, done in random order. Here they are in the design's own order, with the peel force in newtons.

| Run | A | B | C | D | E | F | Force |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 360 | 120 | 0.4 | 20 | 80 | 0.6 | 39.1 |
| 2 | 360 | 80 | −0.4 | 10 | 40 | 0.2 | 43.5 |
| 3 | 320 | 100 | −0.4 | 10 | 80 | 0.2 | 33.4 |
| 4 | 400 | 100 | 0.4 | 20 | 40 | 0.6 | 48.2 |
| 5 | 320 | 120 | 0 | 10 | 40 | 0.6 | 35.7 |
| 6 | 400 | 80 | 0 | 20 | 80 | 0.2 | 52.7 |
| 7 | 320 | 120 | 0.4 | 15 | 40 | 0.2 | 32.6 |
| 8 | 400 | 80 | −0.4 | 15 | 80 | 0.6 | 45.2 |
| 9 | 320 | 80 | 0.4 | 20 | 60 | 0.2 | 43.3 |
| 10 | 400 | 120 | −0.4 | 10 | 60 | 0.6 | 44.0 |
| 11 | 320 | 120 | −0.4 | 20 | 80 | 0.4 | 28.9 |
| 12 | 400 | 80 | 0.4 | 10 | 40 | 0.4 | 48.3 |
| 13 | 320 | 80 | 0.4 | 10 | 80 | 0.6 | 43.7 |
| 14 | 400 | 120 | −0.4 | 20 | 40 | 0.2 | 42.8 |
| 15 | 320 | 80 | −0.4 | 20 | 40 | 0.6 | 39.8 |
| 16 | 400 | 120 | 0.4 | 10 | 80 | 0.2 | 46.4 |
| 17 | 360 | 100 | 0 | 15 | 60 | 0.4 | 46.1 |

Choosing by AICc among the 27 terms, with heredity, goes like this:

| Step | Enters | p-value on entering | AICc |
| --- | --- | --- | --- |
| Start | The constant alone | | 114.71 |
| 1 | A | 0.0006 | 104.04 |
| 2 | B | 0.0010 | 93.84 |
| 3 | C | 0.027 | 91.34 |
| 4 | C² | 0.028 | 89.16 |
| 5 | AB | < 0.001 | 47.91 |
| 6 | AC | 0.305 | 53.58 |

The lowest AICc is at step 5, so the model has A, B, C, C² and AB:

| Term | Effect | Coefficient | Standard error | t |
| --- | --- | --- | --- | --- |
| Constant | | 46.34 | 0.35 | 133.6 |
| A: power | 10.03 | 5.01 | 0.15 | 33.2 |
| B: speed | −6.71 | −3.36 | 0.15 | −22.2 |
| C: focus | 3.43 | 1.71 | 0.15 | 11.3 |
| C² | | −5.30 | 0.39 | −13.7 |
| AB | 4.53 | 2.27 | 0.18 | 12.9 |

The error's standard deviation is S = 0.565 N on 11 degrees of freedom, and R² is 99.45%.

```chart
{"type": "lines", "title": "Peel force the model expects against speed, at two laser powers with the focus at 0", "x": ["80", "90", "100", "110", "120"], "series": [{"name": "320 W", "y": [46.95, 44.14, 41.33, 38.52, 35.71]}, {"name": "400 W", "y": [52.45, 51.90, 51.36, 50.81, 50.27]}], "xLabel": "Speed (mm/s)", "yLabel": "Peel force (N)"}
```

## How to read the results

### In plain words

Three of the six settings move the strength of the weld: the laser's watts, the welding speed and the focus. Going from 320 to 400 watts adds about 10 newtons, and going from 80 to 120 millimeters a second takes away about 6.7. Those two work together, though: with the laser at 320 watts the faster speed costs about 11.2 newtons, and at 400 watts only about 2.2. The focus is best inside its range rather than at an end, near 0.06 millimeters: its middle gives about 5.3 newtons more than its two ends do on average.

Gas flow, clamp force and wobble width made no difference this experiment could see, so set them where they are cheapest. With so few trials, some effects look alike: the way watts and speed work together would look much the same as focus and clamp force working together. Since the watts and the speed matter by themselves, and the clamp force does not, the first story is the likelier one. The next step is a few new welds at 400 watts, 120 millimeters a second and a focus near 0.06 millimeters, where the model expects about 50.4 newtons. If they come out close to that, the shop can weld fast and strong.

### The details

- **The main effects stand on their own.** Each is orthogonal to the others and clear of every second-order term, so A, B and C would keep these estimates whatever else were in the model.
- **AB softens the cost of speed.** The speed's effect is −6.71 − 4.53 = −11.25 N at 320 W and −6.71 + 4.53 = −2.18 N at 400 W.
- **C² is a maximum.** Its coefficient is negative, and the best focus is −1.714 / (2 × −5.296) = 0.162 in coded units, 0.065 mm.
- **Look at the look-alikes.** Of the terms left out, AD is the most like C² (r = −0.37) and CE the most like AB (r = 0.67). CE would have to act with E inactive, which heredity makes unlikely, not impossible.
- **The p-values flatter the terms chosen**, since they were picked for looking large. The confirmation runs are the test.
- **Chosen by BIC, or with terms allowed at a generous p-value, more terms would stay.** In designs this small BIC charges too little per term, so AICc is the default here.

## Common mistakes

- **Reading the interactions as if this were a factorial.** They are partly mixed with each other and with the squares. Two or three clear ones can be sorted out, not ten.
- **Using it for factors that are mostly categories.** With several factors of two levels, a [Plackett-Burman](learn:screening-design) or factorial design is simpler and just as good.
- **Setting the levels close together "to be safe".** An effect shows more the farther apart the levels are, and the middle level still catches a bend in a wide range.
- **Running only 2m + 1 runs for m factors.** With no fake factors, the error is judged by whatever effects are left out.
- **Stopping at the screen.** Run the best settings again before changing the process.

## Frequently asked questions

### How many runs does a definitive screening design need?

Twice the order of its conference matrix plus the center run: 13 for 5 or 6 factors, 17 for 7 or 8, 21 for 9 or 10 and 25 for 11 or 12. Two fake factors add four runs. There is no conference matrix of order 22, so 21 and 22 factors take the one of order 24.

### Is it better than a Plackett-Burman design?

For numeric factors, usually: its main effects are clear of the interactions, and it sees curvature. A Plackett-Burman design takes fewer runs, 12 for up to 11 factors, and suits factors of two levels.

### Can I use it instead of a response surface design?

Sometimes. If three factors or fewer turn out active, the same runs fit a full quadratic model in them, as in the example. If more are active, add runs, for example with an [optimal design](learn:optimal-design), or run a response surface design on them.

### Can the runs be done in blocks?

Yes. Each block holds whole fold-over pairs and a center run of its own, so the blocks' differences stay out of the main effects.
