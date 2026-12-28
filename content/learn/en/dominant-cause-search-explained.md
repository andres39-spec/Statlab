---
title: Dominant-cause search: finding the one variable behind a problem
description: What dominant-cause search is, why one cause usually dominates, the tools in order from clue-finding to control, and a worked example on a noisy pump.
slug: dominant-cause-search-explained
category: dominant-cause
tools:
related: components-search, multi-vari-chart, variables-search, b-vs-c-test, root-cause-analysis-tools, dmaic-explained
updated: 2026-12-23
---

**Dominant-cause search** is a strategy for solving chronic quality problems by finding the one variable, or the few, that cause most of the variation in an output. Instead of brainstorming a long list of possible causes and testing them one by one, you let the parts point the way: compare the best units with the worst, split the variation into families, and eliminate whole groups of suspects at each step until only the dominant cause is left. Then you confirm it, set a realistic tolerance for it and lock it in. The approach is laid out in Keki and Adi Bhote's *World Class Quality* (2nd ed., 2000), and Stefan Steiner and Jock MacKay develop a closely related method in *Statistical Engineering* (2005).

## In plain words

When a problem has gone on for years, it is usually driven by one cause much bigger than the rest. Dominant-cause search finds it like a detective narrowing down suspects: instead of brainstorming every possible cause, it compares the best parts with the worst and lets them point the way. Each step rules out whole groups of suspects at once, such as everything that changes from part to part or everything that changes from hour to hour, until only the main cause is left. Then you confirm it, set how tightly it must be held, and keep it there.

## Why one cause usually dominates

Independent causes of variation add up through their variances, not their standard deviations. That simple fact makes the largest cause far more important than it looks.

Suppose a bore diameter has a standard deviation of 9.5 µm, made up of four independent causes:

| Cause | Its standard deviation | Share of the variance | Total SD if this cause is removed | Reduction |
| --- | --- | --- | --- | --- |
| Largest cause | 8.0 µm | 71% | 5.1 µm | 46% |
| Second cause | 4.0 µm | 18% | 8.6 µm | 9% |
| Third cause | 2.5 µm | 7% | 9.2 µm | 3.5% |
| Everything else | 2.0 µm | 4% | 9.3 µm | 2% |

The total is √(8² + 4² + 2.5² + 2²) = 9.5 µm. Removing the largest cause nearly halves the variation. Removing the second cause, which is half as large, cuts it by only 9%. Working on the third cause or on "everything else" barely shows. This is the Pareto principle applied to causes of variation: in most processes one cause dominates, a second matters a little, and the rest are noise. Finding the dominant one is worth almost all the effort.

## The principles behind the search

- **Talk to the parts.** The parts already contain the answer. Measuring and comparing them is faster and more reliable than guessing at causes in a meeting.
- **Compare extremes.** The best and worst units differ by the largest amount the dominant cause can produce. Comparing them gives the strongest signal from the fewest units.
- **Eliminate by families.** Variation within a unit, between consecutive units and over time come from different kinds of causes. Showing that one family is small clears every cause in it at once.
- **Check the measurement first.** If the gage cannot tell good from bad, every later comparison is noise.
- **Confirm before acting.** A clue is an association. The cause is proven only when switching it on and off switches the problem on and off.

## The roadmap, step by step

1. **Define the output.** Pick a measurable output with a scale, not a pass/fail count, and state the problem in numbers: how big, how often, since when, what it costs.
2. **Check the measurement.** A [measurement agreement plot](learn:measurement-agreement-plot) shows in a few minutes whether the gage can separate the parts. For a fuller study, use a [gage R&R study](learn:gage-rr-crossed).
3. **Find clues.** These tools observe the process without changing it:
   - A [multi-vari chart](learn:multi-vari-chart) splits variation into families: within a unit, unit to unit, and time to time.
   - A [concentration chart](learn:concentration-chart) maps where defects occur on the part.
   - [Components search](learn:components-search) swaps parts between a good and a bad assembly until the problem moves.
   - [Paired comparisons](learn:paired-comparisons) measure many characteristics on matched good and bad units.
   - [Product/process search](learn:product-process-search) compares the process records of good and bad units.
   - The [Tukey end-count test](learn:tukey-end-count-test) scores each comparison quickly and without assumptions.
4. **Converge with experiments.** When the clues leave several suspects, test them on purpose. [Variables search](learn:variables-search) handles 5 to 20 suspects in a few runs; with 2 to 4, a full [factorial design](learn:factorial-design) also shows how they interact.
5. **Confirm the cause and the fix.** A [B vs C test](learn:b-vs-c-test) compares the better process with the current one, with as few as 3 units of each.
6. **Set realistic tolerances.** The [realistic tolerance parallelogram](learn:realistic-tolerance-parallelogram) turns the output specification into a working tolerance for the cause.
7. **Lock it in.** Fix who sets the key variable, how, where and when (a "positive control" plan), certify that the process meets those conditions before production starts, and monitor the cause with [Pre-Control](learn:pre-control) or a control chart such as an [I-MR chart](learn:i-mr-chart).

Not every project needs every step. A clear clue at step 3 can lead straight to confirmation.

## A worked example: a noisy pump

A plant makes small circulating pumps. About 4% fail the end-of-line noise test, and years of changes to motors and housings have not helped.

**Define and measure.** The team uses the sound level in dB(A) on the test stand, not the pass/fail result. Twenty pumps are tested twice; the measurement agreement plot gives a length-to-width ratio of 9, so the stand is good enough.

**Families.** A multi-vari study takes 5 consecutive pumps every two hours for three days. The spread between consecutive pumps is about 8 dB, while hour-to-hour and day-to-day averages move by about 1 dB. The cause is in the units, not in the time of day or the shift. Temperature, operators and material lots, all time-related, are cleared at once.

**Components search.** The quietest pump of a day reads 38 dB(A) and the noisiest 49 dB(A). After two disassemblies and reassemblies the gap holds. Swapping the motor, the housing and the shaft seal changes nothing. Swapping the impeller reverses the two pumps completely: the noisy one becomes quiet and the quiet one noisy.

**Paired comparisons.** The team measures six impellers from quiet pumps and six from noisy ones. Bore runout gives an end count of 10, which has an exact probability of 0.004 for 6 and 6 units. Balance gives 6 (probability 0.069), and blade thickness gives 0. The lead suspect is the runout of the impeller bore.

**Root cause and confirmation.** The bore is reamed in a fixture whose locating pin turns out to be worn. After the pin is replaced, the team builds 3 pumps with new impellers (B) and 3 with current ones (C), in random order. All three B pumps are quieter than all three C pumps, a result with a 1-in-20 chance of happening by luck.

**Tolerance and control.** A scatter plot of noise against runout on 25 impellers, with a realistic tolerance parallelogram, shows that runout must stay below 0.03 mm to keep noise inside the limit. The reaming station gets Pre-Control on runout, and the fixture pin goes on a weekly inspection.

In this story no one brainstormed a list of fifty causes. Each step removed most of the remaining suspects, and the whole search took a few dozen measurements.

## Where it fits, and its limits

Dominant-cause search fits inside a DMAIC project as the core of the Analyze phase (see [DMAIC explained](learn:dmaic-explained)), and it complements the broader [root cause analysis tools](learn:root-cause-analysis-tools). Compared with starting from a [cause-and-effect diagram](learn:cause-and-effect-diagram) and a large [designed experiment](learn:doe-explained), it usually needs fewer units and less time, and it engages the people who know the parts.

It also has limits:

- **It assumes a dominant cause exists.** When many small causes add up, the comparisons show partial effects everywhere. Classical experiments and regression handle that case better.
- **It needs good and bad units.** For a new design with no production yet, use designed experiments instead.
- **Small samples cut both ways.** Comparing extremes gives strong signals, but rules of thumb such as decision ratios are approximate. Use exact probabilities where you can, and always confirm.
- **The clue tools find associations.** Only an experiment or a B vs C test proves cause and effect.

## In the project workspace

Choose **Project › New workspace…** and the **dominant-cause search** roadmap to run the search in StatLab. Its six phases follow the roadmap above: define the problem output (the [charter](learn:project-charter), the [project plan](learn:project-plan-gantt) and a histogram of the output); check the measurement (a [data collection plan](learn:data-collection-plan), the measurement agreement plot or a gage study); converge on the cause (a multi-vari chart and the search tools, components search, paired comparisons, product/process search and variables search, with a [fishbone](learn:cause-and-effect-diagram) and [5 Whys](learn:five-whys) for the clues); confirm (a pilot plan with B vs C or the end-count test); set realistic tolerances (the tolerance parallelogram and a fitted line plot); and lock it in (the control plan, standard work, Pre-Control, the handoff and lessons learned). The search tools arrive in StatLab in a later phase of its plan; each phase's checklist and tollgate already record the decisions. **Project › Storyboard report…** keeps the whole search, clue by clue, for the next team.

## Frequently asked questions

### What is a dominant cause?

A cause that by itself accounts for a large share of the variation in an output, often more than half of the variance. Removing or controlling it makes a visible difference, unlike the many small causes that make up the rest.

### Is dominant-cause search the same as Six Sigma?

No, but they work together. [Six Sigma](learn:six-sigma-explained) is a program and a project structure (DMAIC) that uses many tools. Dominant-cause search is a specific strategy for the Analyze phase, built around comparing extremes and eliminating families of variation.

### What if there is no single dominant cause?

Then the clue tools show several partial effects and no complete reversal. Use the clues to choose a handful of suspects and study them together in a [factorial design](learn:factorial-design), or model the output with regression.

### Why compare the best and worst units instead of random ones?

Because the difference between the extremes is the largest effect the dominant cause produces. Random units differ mostly by small amounts, so finding the cause among them needs much larger samples.

### Do I need statistical software for this?

Most steps can be done by hand: the end count, the B vs C ranking and the decision limits are simple arithmetic. Software helps with the plots, the exact probabilities and keeping every study together with its data.
