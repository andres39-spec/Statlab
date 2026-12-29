---
title: Acceptance control chart: limits from the specification
description: How an acceptance control chart sets limits from the specification and an acceptable process level, so a capable process can drift safely, with a rivet example.
slug: acceptance-control-chart
category: control-charts
tools: stat.control-charts.acceptance
related: xbar-chart, s-chart, pre-control, capability-analysis-normal, acceptance-sampling
updated: 2026-12-02
---

An **acceptance control chart** plots subgroup means, like an [Xbar chart](learn:xbar-chart), but its limits come from the specification and from how much nonconforming output you are willing to accept, not from the process spread alone. It suits processes that are much more capable than the specification requires and whose mean is expected to move, such as a tool that wears steadily. The chart lets the mean wander inside a safe zone and signals only when it gets close enough to a specification limit that the fraction out of spec could become unacceptable.

## In plain words

Some processes are so precise that their parts fit inside the specification with plenty of room to spare, yet their average drifts on purpose, such as a tool that wears a little every hour. An ordinary chart would call for an adjustment every time the average moves. An acceptance control chart, which plots values in time order, draws its warning lines from the specification instead: it lets the average wander inside a safe zone and calls for action only when the average gets close enough to a limit that too many parts could fall outside. You choose how many bad parts you can live with, and the chart is built around that choice.

## When to use it

- The process is highly capable: the within-subgroup spread is small compared with the tolerance (Cp of about 1.67 or more).
- The mean drifts for known reasons that are not worth chasing on every subgroup: tool or die wear, slow buildup, batch-to-batch raw material differences.
- The question you need answered is "is the product still acceptable?", not "has anything changed?".

If you want to detect any change in the process, including small drifts, use an ordinary [Xbar chart](learn:xbar-chart): it is the tool for improving the process. For a quick, chart-free check on the shop floor, [Pre-Control](learn:pre-control) also sets its zones from the specification.

## How it works

You need the specification limits LSL and USL, the within-subgroup standard deviation σ (from a stable [S chart](learn:s-chart) or a capability study), the subgroup size n, and three choices:

- p₁, the fraction nonconforming beyond one limit that is still acceptable;
- α, the risk of signaling when the mean is at that acceptable level;
- optionally p₂ and β, a rejectable fraction and the risk of missing it.

Write z(q) for the standard normal value with upper tail area q, so z(0.001) = 3.090. The acceptable process levels (APL) are the furthest the mean may go while the fraction beyond each limit stays at p₁:

```formula
UAPL = USL − z(p₁) · σ
LAPL = LSL + z(p₁) · σ
```

The acceptance control limits sit beyond them by a margin for sampling error:

```formula
UACL = UAPL + z(α) · σ/√n
LACL = LAPL − z(α) · σ/√n
```

If you also name a rejectable process level, URPL = USL − z(p₂) · σ, the subgroup size that gives both risks is

```formula
n = [ (z(α) + z(β)) / (z(p₁) − z(p₂)) ]²
```

rounded up. Because the limits depend on σ, run an [S chart](learn:s-chart) or R chart alongside: if the spread grows, the acceptance limits are no longer valid.

Use only Test 1, a mean beyond an acceptance control limit. The mean is allowed to move, so runs and trends inside the limits are expected and the other [tests for special causes](learn:special-cause-tests) do not apply.

## Example

A cold-heading machine forms the heads of steel rivets. The head diameter specification is 9.50 ± 0.20 mm, and the within-subgroup standard deviation is 0.030 mm, so Cp = 0.40 / 0.18 = 2.22. As the heading die wears, the head diameter grows by roughly 0.01 mm per hour, so after each die change the setter runs the process near the low side.

The team decided that up to 0.1% beyond either limit is acceptable (p₁ = 0.001, α = 0.05) and 2% is not (p₂ = 0.02, β = 0.10):

- n = [(1.645 + 1.282) / (3.090 − 2.054)]² ≈ 7.97, so 8 rivets per hourly subgroup.
- UAPL = 9.70 − 3.090 × 0.030 = 9.6073 mm; LAPL = 9.30 + 0.0927 = 9.3927 mm.
- σ/√8 = 0.01061 mm, so UACL = 9.6073 + 1.645 × 0.01061 = 9.6247 mm and LACL = 9.3753 mm.
- Check: URPL = 9.70 − 2.054 × 0.030 = 9.6384 mm, and 9.6384 − 1.282 × 0.01061 = 9.6248 mm, the same limit.

Stat › Control Charts › Acceptance control chart works these out without rounding the z values: subgroups of 8 (from 7.97158), APLs 9.60729 and 9.39271 mm and ACLs 9.62474 and 9.37526 mm.

Subgroup means after a die change (mm):

| Hours 1–6 | 7–12 | 13–18 | 19–23 |
| --- | --- | --- | --- |
| 9.426, 9.430, 9.425, 9.446, 9.476, 9.476 | 9.455, 9.461, 9.495, 9.500, 9.503, 9.516 | 9.512, 9.538, 9.566, 9.560, 9.575, 9.566 | 9.583, 9.582, 9.609, 9.615, 9.632 |

```chart
{"type": "control", "title": "Acceptance control chart of rivet head diameter", "y": [9.426, 9.43, 9.425, 9.446, 9.476, 9.476, 9.455, 9.461, 9.495, 9.5, 9.503, 9.516, 9.512, 9.538, 9.566, 9.56, 9.575, 9.566, 9.583, 9.582, 9.609, 9.615, 9.632], "center": 9.5, "ucl": 9.625, "lcl": 9.375, "limitNames": ["UACL", "LACL"], "xLabel": "Subgroup (hour)", "yLabel": "Mean head diameter (mm)"}
```

The mean at hour 23, 9.632 mm, is above the UACL, so the die was changed. Up to that point, the 23 subgroups had a steady spread (average s = 0.030 mm), and the product was well inside the specification: even at hour 23 a mean of 9.632 mm puts about 1.2% of heads above 9.70 mm. An ordinary Xbar chart centered on 9.50 mm, with limits 9.50 ± 3 × 0.01061 = 9.468 to 9.532 mm, would have flagged 16 of the 23 subgroups. Each of those signals is real, because the die is wearing, but acting on all of them would mean adjusting the machine almost every hour for no gain in quality.

## How to read the results

### In plain words

The rivet heads grew as the die wore, from about 9.43 mm after the die change to 9.632 mm at hour 23. That last average crossed the chart's upper line, so the die was changed just as about 1.2% of heads would have come out above the largest size allowed. Until then the heads were well inside the specification and the chart stayed quiet. An ordinary chart would have called for an adjustment at 16 of the 23 hours, each time for a drift that was real but harmless.

### The details

- **A mean beyond an acceptance control limit** says the process may be at or past the acceptable level: adjust, change the tool, or reset.
- **Points inside the limits** say the product is acceptable, not that the process is stable. A steady climb, as in the example, is normal on this chart.
- **The spread chart comes first.** If the S or R chart signals, σ has changed and the acceptance limits must be recomputed before you trust them.
- **The distance from the mean to the limit** tells you roughly how long you can run before the next adjustment.

## Common mistakes

- **Using it on a process that is not capable.** When Cp is near 1, the APLs collapse toward the center and the chart gives little room, or none.
- **Treating it as evidence of stability.** It is a tool for accepting product from a process that moves, not for finding causes of variation.
- **Estimating σ from the overall data.** A drifting mean inflates the overall standard deviation. Use the within-subgroup σ.
- **Choosing α and p₁ without the customer's tolerance for risk.** The limits are only as meaningful as the acceptable and rejectable levels behind them; agree on those first.

## Frequently asked questions

### How is it different from an Xbar chart?

An [Xbar chart](learn:xbar-chart) asks whether the mean has changed from its own history, so its limits come from the process spread. An acceptance control chart asks whether the mean is still in a region where the product is acceptable, so its limits come from the specification as well.

### What are the APL and RPL?

The acceptable process level is the furthest the mean can sit from a specification limit while the fraction nonconforming is still acceptable. The rejectable process level is where that fraction becomes unacceptable. The chart is designed to rarely signal at the APL and usually signal at the RPL.

### Can I use it with one-sided specifications?

Yes. Use only the limit on the side that has a specification. Many wear processes need only one limit, since the mean moves in one direction.

### How is it related to Pre-Control?

Both take their zones from the specification. [Pre-Control](learn:pre-control) works on individual parts with simple color rules and no σ; the acceptance control chart uses subgroup means, a known σ and stated risks.
