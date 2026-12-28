---
title: Product/process search: compare process records of good and bad
description: How to find the process parameter behind a defect by comparing the recorded settings of good and bad units with Tukey's end count, with a molding example.
slug: product-process-search
category: dominant-cause
tools: stat.dominant-cause.product-process-search
related: paired-comparisons, tukey-end-count-test, variables-search, dominant-cause-search-explained, b-vs-c-test
updated: 2026-12-24
---

**Product/process search** looks for the process parameter that separates good units from bad ones. Instead of measuring the units, as [paired comparisons](learn:paired-comparisons) do, it compares the conditions under which each unit was made: temperatures, pressures, times, speeds, which tool or lot was used. Each parameter is ranked across good and bad units with Tukey's end count, and the parameters with high counts become the suspects. The method is one of the tools in Keki and Adi Bhote's *World Class Quality* (2nd ed., 2000); this article describes it in its own words.

## In plain words

When some units come out good and others bad from the same line, the difference may lie in how each was made rather than in the unit itself. Product and process search compares the machine records of good and bad units, such as temperatures, pressures and times, and looks for the setting where the good and the bad hardly overlap. It is like checking the oven log of a bakery to see what was different on the days the bread failed.

## When to use it

- The defect depends on how a unit was processed, and the process has many parameters that drift within their windows.
- The process records parameters for each unit or each cycle (molding, welding, heat treating, curing, dispensing), or you can add a log.
- Units can be traced from their final test result back to the moment they were made.
- A [multi-vari chart](learn:multi-vari-chart) shows unit-to-unit variation, and the units cannot be taken apart for a [components search](learn:components-search).

## How it works

1. **Define good and bad by the output.** Use a clear measure or test result, so every unit falls on one side.
2. **List the process parameters** that could plausibly affect the output. Include the ones nobody controls closely, such as cushion, ambient humidity or time since start-up.
3. **Record the parameters for every unit as it is made.** Many machines already log them per cycle. If not, set up a log tied to serial numbers.
4. **Pick good and bad units once the results are known.** Eight of each is a common choice. Take them from the same period so that slow changes affect both groups.
5. **Compute the end count for each parameter.** Rank the parameter's values for all units. If the top value comes from one group and the bottom value from the other, count from the top the values of the high group above every value of the other group, and from the bottom the values of the low group below every value of the other group. Ties across the groups at the boundary count as one half.
6. **Judge each count.** With 8 good and 8 bad units, the exact chance of an end count of at least 7 is 0.039, at least 8 is 0.020, at least 10 is 0.005 and at least 12 is 0.001, if the parameter is unrelated to the result. Tukey's approximate critical values are 7 for 5%, 10 for 1% and 13 for 0.1% (see the [Tukey end-count test](learn:tukey-end-count-test)).
7. **Confirm.** A high end count is an association. Change the parameter on purpose and check that the output follows.

## How to do it in StatLab

1. Put one row per unit: a column for each process parameter logged while it was made and a column saying whether the unit came out good or bad.
2. Choose **Stat › Dominant-Cause Tools › Product/process search…**, choose the parameters, the good/bad column and type the value that means good.
3. StatLab works out each parameter's end count between good and bad units with its exact chance, ranks the parameters, largest count first, and gives each one's medians for the good and the bad units, which group runs higher and Bhote's confidence (6 for 90%, 7 for 95%, 10 for 99%, 13 for 99.9%).
4. Rank-order plots of the leading parameters show where good and bad units part.

## Example

An injection molder makes a thick-walled housing that sometimes shows sink marks. The machine logs every shot. The team picks 8 shots that made good housings and 8 that made housings with sink marks, all from the same two shifts, and pulls five logged parameters for each. Two of them:

| Good: hold pressure peak (bar) | Sink: hold pressure peak (bar) | Good: cushion (mm) | Sink: cushion (mm) |
| --- | --- | --- | --- |
| 612 | 588 | 4.1 | 3.2 |
| 605 | 596 | 3.8 | 3.5 |
| 618 | 579 | 4.4 | 2.9 |
| 609 | 601 | 3.9 | 3.95 |
| 615 | 592 | 4.2 | 3.4 |
| 603 | 585 | 3.6 | 3.0 |
| 611 | 606 | 4.0 | 3.85 |
| 607 | 604 | 4.3 | 4.15 |

The end counts for all five parameters:

| Parameter | Median, good | Median, sink | End count | Probability by chance |
| --- | --- | --- | --- | --- |
| Hold pressure peak (bar) | 610 | 594 | 12 | 0.001 |
| Cushion (mm) | 4.05 | 3.45 | 8 | 0.020 |
| Mold temperature (°C) | 59.5 | 60.5 | 3.5 | not significant |
| Melt temperature (°C) | 240.5 | 240.5 | 0 | not significant |
| Cooling time (s) | 18.0 | 18.05 | 0 | not significant |

Hold pressure, worked out: the good shots hold the highest value (618), the sink shots the lowest (579). Six good shots are above the highest sink shot (606): 607, 609, 611, 612, 615 and 618. Six sink shots are below the lowest good shot (603): 579, 585, 588, 592, 596 and 601. The end count is 6 + 6 = 12.

Mold temperature shows the tie rule: one sink shot (62 °C) equals the highest good shot, so it counts as one half, and the end count is 2.5 from the top plus 1 from the bottom.

```chart
{"type": "boxplot", "title": "Hold pressure peak of shots with and without sink marks", "groups": [{"name": "Good", "values": [612, 605, 618, 609, 615, 603, 611, 607]}, {"name": "Sink marks", "values": [588, 596, 579, 601, 592, 585, 606, 604]}], "yLabel": "Hold pressure peak (bar)"}
```

## How to read the results

### In plain words

Peak hold pressure splits the shots cleanly: every good shot but two reached a higher peak than every shot with sink marks but two, a split that luck gives only about once in 1,000. The cushion, the material left in front of the screw, points the same way, less of it on the bad shots. Temperatures and cooling time are cleared. Since nobody changed the pressure setting, one cause fits both clues: melt leaking back past a worn check ring on the screw, and the maintenance team found exactly that. Confirm the repair with new parts against current ones, then watch the peak pressure as an early warning.

### The details

- **Hold pressure is the strongest signal.** An end count of 12 with 8 and 8 units happens by chance about once in 1,000. Shots with sink marks reached a lower peak hold pressure.
- **Cushion points the same way.** Sink shots also ended with less material in front of the screw (end count 8, probability 0.020).
- **Look for one cause behind both.** The set point for hold pressure did not change. A lower peak pressure together with a smaller cushion is what happens when melt leaks back past the screw's check ring during the hold phase, so the cavity gets less packing. The maintenance team pulls the screw and finds a worn check ring.
- **Temperatures and cooling time are cleared.** Their end counts are low, so changing them is unlikely to help.
- **Confirm the fix.** After replacing the check ring, compare new housings with current ones in a [B vs C test](learn:b-vs-c-test). Then monitor the peak hold pressure or the cushion, which are now known to warn of the problem.

## Common mistakes

- **Comparing groups from different periods.** If the good units come from a different week, every slow drift looks like a cause. Draw both groups from the same time window.
- **Relying on set points.** Set points rarely differ between good and bad units. Record actual values: measured pressures, temperatures and times.
- **Treating correlated parameters as separate causes.** Here, pressure and cushion both reflect the check ring. Ask what physical mechanism could move several parameters together.
- **Too few units.** With 4 good and 4 bad, even complete separation has a probability of about 0.03. Use at least 6 to 8 of each.
- **Stopping at the association.** The data show what differs, not why. Confirm by changing the parameter or fixing the suspected mechanism.

## Frequently asked questions

### What is the difference between product/process search and paired comparisons?

[Paired comparisons](learn:paired-comparisons) measure characteristics of the units themselves, such as dimensions or hardness. Product/process search compares the process conditions recorded while the units were made. Both rank each variable with the same end count.

### Why use the end count instead of a t-test?

The end count needs no assumption about the distribution, is quick to compute by hand, and looks directly for separation at the extremes, which is what a dominant cause produces. A [Mann-Whitney test](learn:mann-whitney-test) is a good alternative when you want a p-value from a standard test.

### What if no parameter has a high end count?

The cause may be a parameter you did not record, or something about the material or the units themselves. Add parameters to the log, or switch to [paired comparisons](learn:paired-comparisons) on the units.

### Can I use more than 8 units per group?

Yes. More units make the test more sensitive. Use the exact probabilities for your sample sizes, or Tukey's critical values when the two groups are close in size.
