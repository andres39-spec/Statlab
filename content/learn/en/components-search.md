---
title: Components search: swap parts to find the dominant cause
description: How components search finds the part behind a good-versus-bad difference by disassembly, reassembly and swaps, with decision limits and a worked pump example.
slug: components-search
category: dominant-cause
tools: stat.dominant-cause.components-search
related: dominant-cause-search-explained, paired-comparisons, variables-search, b-vs-c-test, multi-vari-chart
updated: 2026-12-24
---

**Components search** finds which part of an assembled product causes the difference between a good unit and a bad one. You take one of the best units and one of the worst, confirm that the difference survives taking them apart and putting them back together, and then swap components between them until the problem moves with one part. It needs only two units and a few dozen measurements, and it often leads straight to the dominant cause. The method is one of the tools described in Keki and Adi Bhote's *World Class Quality* (2nd ed., 2000).

## In plain words

A good unit and a bad unit look the same from outside, yet one works better. Components search finds which part inside makes the difference. Take the best unit and the worst unit, check that the difference stays after taking each apart and putting it back together, then swap parts between them one at a time until the problem moves to the other unit. Two units and a few dozen measurements are often enough to find the main cause.

## When to use it

- The product is an assembly that can be taken apart and reassembled without damage: pumps, valves, motors, switches, gearboxes, printed circuit assemblies with socketed parts.
- Good and bad units come off the same line, from the same kind of components, and you do not know why they differ.
- A [multi-vari chart](learn:multi-vari-chart) shows that the variation is unit to unit, not over time or within a unit.
- You have a measurable output, such as flow, noise, torque, leak rate or switching force. A pass/fail result is much weaker.

## How it works

**Stage 1: check that the difference is in the parts.** Measure the best unit and the worst unit. Take each one apart and reassemble it, then measure again; do this twice, giving three readings per unit. Two conditions must hold:

- All three readings of the best unit are better than all three readings of the worst unit.
- The gap between the two medians, D, is large compared with the reassembly noise, d, the average of the two ranges of three readings. Bhote asks for D/d of at least 1.25; a much larger ratio, as in the example below, leaves no doubt.

If the difference shrinks or flips after reassembly, the problem is in how the unit is assembled, not in its parts, and swapping parts will not find it.

**Decision limits.** From stage 1, set a band around each unit's median. With d₂* = 1.81 for the average of two ranges of three readings, the reassembly noise is σ̂ = d / 1.81, and a 95% band uses Student's t with 2(3 − 1) = 4 degrees of freedom (2.776):

```formula
Decision limits = median ± 2.776 × d / 1.81
```

StatLab works d₂* out exactly, √(d₂² + d₃²/2) for two ranges of m readings (1.8054 for three), and t on 2(m − 1) degrees of freedom, so the limits follow any number of readings.

**Stage 2: swap components.** List the components in order of suspicion or ease of swapping. Swap one component (or a group) between the two units, measure both, then swap it back. Read each swap against the decision limits:

- **Both units stay inside their own limits:** the component is not important.
- **Both units move outside their limits toward each other, but not all the way:** the component matters, together with something else.
- **The units trade places** (the best becomes as bad as the worst, and the reverse): you have found the dominant cause.

**Stage 3: capping run.** Swap all the important components together. The units should trade places completely, which confirms that nothing else matters.

**Stage 4: quantify.** The runs already made form a small factorial experiment, from which you can estimate each component's effect and any interaction.

## How to do it in StatLab

1. Put the runs in four columns, one row each: the **stage** (1 for the best and worst units as built and rebuilt, 2 for a swap, 3 for the capping run), the **part swapped** (blank in stage 1; several parts separated by commas or + for a group), and the two results: the **best unit's** (with the worst unit's part, in a swap) and the **worst unit's** (with the best unit's part).
2. Choose **Stat › Dominant-Cause Tools › Components search…** and pick the four columns.
3. Press **OK**. StatLab reads whether higher or lower is better from stage 1, checks D/d and the separation, sets each unit's decision limits, gives each swap and each part its verdict (unimportant, important, dominant cause, or cleared with a group that stayed inside), and charts every result against both bands. With up to four important parts it also reads every run as a factorial of them, with each part's effect and their interaction.

## Example

A plant makes small gear pumps. Flow at 1,000 rpm and fixed pressure varies from pump to pump, and some pumps fail the minimum flow. The engineer picks the best pump (B) and the worst pump (W) from a day's production.

**Stage 1.** Flow in L/min, at the start and after two disassemblies and reassemblies:

| Reading | Best pump | Worst pump |
| --- | --- | --- |
| Start | 4.82 | 4.31 |
| Reassembly 1 | 4.79 | 4.35 |
| Reassembly 2 | 4.83 | 4.33 |
| Median | 4.82 | 4.33 |
| Range | 0.04 | 0.04 |

All best readings beat all worst readings. D = 4.82 − 4.33 = 0.49, d = 0.04, and D/d = 12.25, far above 1.25. The difference lives in the components. The decision limits are ± 2.776 × 0.04 / 1.805 = ± 0.0615: 4.758 to 4.882 L/min for the best pump and 4.268 to 4.392 L/min for the worst.

**Stage 2 and 3.** Swaps, in order of how easy each part is to exchange:

| Component swapped | Best pump | Worst pump | Verdict |
| --- | --- | --- | --- |
| Relief valve | 4.81 | 4.34 | Not important |
| Shaft seal | 4.80 | 4.32 | Not important |
| Idler gear | 4.63 | 4.51 | Important, partial |
| End cover | 4.53 | 4.62 | Important, partial |
| Housing | 4.84 | 4.30 | Not important |
| Drive gear and shaft | 4.79 | 4.36 | Not important |
| Capping run: idler gear and end cover | 4.34 | 4.80 | Complete reversal |

```chart
{"type": "lines", "title": "Components search on two gear pumps", "x": ["Start", "Reassembly 1", "Reassembly 2", "Relief valve", "Shaft seal", "Idler gear", "End cover", "Housing", "Drive gear", "Capping run"], "series": [{"name": "Best pump", "y": [4.82, 4.79, 4.83, 4.81, 4.80, 4.63, 4.53, 4.84, 4.79, 4.34]}, {"name": "Worst pump", "y": [4.31, 4.35, 4.33, 4.34, 4.32, 4.51, 4.62, 4.30, 4.36, 4.80]}], "xLabel": "Step", "yLabel": "Flow (L/min)"}
```

**Stage 4.** Each combination of idler gear (from B or W) and end cover (from B or W) appears in the runs. The runs with both from B (stage 1's best readings, the best pump in the swaps of the cleared parts and the worst pump in the capping run) average 4.81, both from W 4.331, the W gear with the B cover 4.625 and the B gear with the W cover 4.52. The end cover's effect is 0.292 L/min, the idler gear's 0.187 L/min, and the interaction is close to zero (−0.002, p = 0.887).

## How to read the results

### In plain words

Swapping four of the six parts changed nothing, so they can be set aside. The idler gear and the end cover each moved the pumps partway, and swapping both together turned the best pump into the worst and the worst into the best. Their effects simply add: the cover accounts for about 0.29 L/min and the gear for about 0.19, nearly the whole gap of 0.49 L/min. Together the two set the gap at the gear faces, through which oil leaks back, so the next step is to measure that gap on more good and bad pumps.

### The details

- **Four of six components are cleared.** Their swaps stayed inside the decision limits, so they can be ignored for this problem.
- **Two components share the difference.** Neither the idler gear nor the end cover reverses the pumps alone, but together they do. Their effects add up (0.292 + 0.187 = 0.479, nearly the whole gap of 0.49), with no interaction.
- **Add the physics.** In a gear pump, the end cover recess and the gear width together set the axial clearance at the gear faces, which controls internal leakage. A deeper recess or a thinner gear lets more oil slip back. The suspect is now a single dimension: the axial clearance.
- **Go down a level.** Measure gear width and cover recess depth on more good and bad pumps with [paired comparisons](learn:paired-comparisons), then set a tolerance on the clearance with a [realistic tolerance parallelogram](learn:realistic-tolerance-parallelogram).

## Common mistakes

- **Skipping stage 1.** Without the reassembly check, a difference caused by how the unit was assembled looks like a component effect.
- **Not swapping back.** Each component must return to its own unit before the next swap; otherwise the results mix.
- **Stopping at the first important component.** A partial change means something else matters too. Continue until a capping run gives a complete reversal.
- **Using it on parts that change when handled.** Press fits, adhesives and crush gaskets do not survive disassembly unchanged. Replace them with new parts of known dimension, or use a different tool.

## Frequently asked questions

### What if the difference disappears after reassembly?

Then the cause is in the assembly process (torque, alignment, seating, contamination) rather than in a component. Study the assembly steps instead, for example by comparing how good and bad units were built with a [product/process search](learn:product-process-search).

### What if no single swap changes anything?

The cause may be an interaction between two components that only shows when both are swapped. Swap components in groups (half the list at a time), as in [variables search](learn:variables-search), and split the group that moves the result.

### Is a complete reversal proof?

It is strong evidence for these two units. Confirm it on more units, and confirm the fix with a [B vs C test](learn:b-vs-c-test) before changing the design or the process.
