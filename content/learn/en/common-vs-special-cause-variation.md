---
title: Common cause vs special cause variation, with examples
description: The difference between common cause and special cause variation, how a control chart separates them, and why each needs a different response. With a worked example.
slug: common-vs-special-cause-variation
category: spc
tools:
related: what-is-spc, special-cause-tests, control-charts-explained, how-spc-improves-manufacturing, i-mr-chart
updated: 2026-12-02
---

**Common cause variation is the natural, everyday variation built into a process: many small sources that together produce a stable, predictable spread. Special cause variation comes from a specific source that is not normally part of the process, such as a broken tool or a bad batch of material, and it makes results unpredictable.** A control chart tells them apart. The distinction matters because the two need opposite responses: a special cause should be found and removed by the people closest to the process, while common cause variation can only be reduced by changing the process itself.

## In plain words

Every process varies a little: no two parts come out exactly alike. Most of that variation is common cause variation, many small everyday sources that together give a steady, predictable spread, like the small differences in your drive to work from one day to the next. Special cause variation comes from something specific and unusual, like a flat tire: a broken tool or a bad batch of material. A control chart, which plots values in time order, tells the two apart, and they need opposite responses: chase down a special cause, but leave the process alone when you only see common cause variation, because adjusting for it only makes things worse.

## Common cause variation

Every process has it. Think of the dozens of small influences on a machined diameter: slight differences in bar stock hardness, spindle bearing play, coolant temperature, chip load, the way the part sits in the collet, the repeatability of the gage. None of them alone matters much, they act all the time, and their combined effect is a spread that looks the same from day to day.

Signs of common cause variation:

- Points stay within the control limits and show no pattern.
- The spread is about the same from hour to hour and shift to shift.
- You cannot point to an individual result and say what made it different, because nothing did.

Shewhart called these **chance causes**; Deming's term **common causes** stresses that they are common to every result the process produces.

## Special cause variation

A special cause, which Shewhart called an **assignable cause**, is something specific that happens at a particular time and changes the results. Examples:

- A cutting insert chips and the surface finish changes suddenly.
- A new lot of resin with a different melt flow arrives on Tuesday.
- A technician enters the wrong offset after a changeover.
- A gage is dropped and reads 0.02 mm high from then on.
- The air conditioning fails on a hot afternoon.

Signs of special cause variation:

- A point beyond the control limits, or one of the [patterns](learn:special-cause-tests) such as a long run on one side of the center line or a steady trend.
- A sudden jump, a drift, or a cycle that matches something in the plant (shifts, lots, maintenance).
- Results you can link to an event when you ask "what was different at that time?"

## Side by side

| | Common cause | Special cause |
| --- | --- | --- |
| Source | Many small, ever-present influences | One specific, identifiable event or condition |
| On a control chart | Points within the limits, no pattern | Points beyond the limits or a nonrandom pattern |
| Predictability | Stable and predictable | Unpredictable while present |
| Who usually acts | Management, by changing the system (equipment, material, method, design) | Operators, technicians and engineers close to the process |
| Right response | Study the whole process; reduce variation with improvement projects | Find the cause, remove it, and prevent it from returning |
| Wrong response | Reacting to individual points | Ignoring the signal or treating it as noise |

## Why the distinction matters: two opposite mistakes

**Mistake 1: treating common cause variation as special.** A reading is a little high, so someone adjusts the machine, calls a meeting or blames the operator. Nothing specific caused that reading, so the action fixes nothing. Worse, adjusting a stable process in response to noise increases its variation. Deming called this tampering; the article on [how SPC improves manufacturing](learn:how-spc-improves-manufacturing) shows with simulated data how adjusting after every part makes the spread about 40% larger.

**Mistake 2: treating special cause variation as common.** A real change goes unnoticed because "the process always varies a bit". The cause stays, bad parts accumulate, and by the time the problem is obvious, the trail has gone cold.

You cannot avoid both mistakes completely; reducing one increases the other. Shewhart's three-sigma limits are a deliberate balance: rare enough false alarms that people trust the chart, and fast enough detection of real changes to be useful.

## How a control chart tells them apart

A [control chart](learn:control-charts-explained) computes its limits from short-term variation: within small subgroups, or between consecutive individual values. That short-term variation is, by design, common cause variation only. The limits therefore show how far the process wanders on its own. A point beyond them, or a pattern that would be very unlikely under common causes alone, is evidence that something else is acting.

## Example: paint film thickness

A painting line applies a coating with a specification of 50 to 70 µm. Once an hour, an inspector measures the film thickness on one test panel. Here are 20 hours, in µm:

| Hours | Film thickness (µm) |
| --- | --- |
| 1 to 10 | 59, 58, 57, 52, 58, 60, 61, 57, 64, 63 |
| 11 to 20 | 57, 58, 60, 57, 59, 61, 47, 57, 57, 57 |

At hour 9 the panel reads 64 µm, the highest so far. The supervisor wants the painter to turn the flow down. Before anyone touches the gun, the team plots an [I-MR chart](learn:i-mr-chart).

- Mean of the 20 values: x̄ = 1,159 / 20 = **57.95 µm**.
- The 19 moving ranges add up to 68, so MR̄ = 68 / 19 = **3.579 µm**.
- Short-term standard deviation: σ̂ = MR̄ / 1.128 = **3.173 µm**.
- Limits: 57.95 ± 3 × 3.173, which gives **48.43 and 67.47 µm**. The moving range chart's upper limit is 3.267 × 3.579 = 11.69 µm.

```chart
{"type": "control", "title": "Individuals chart of paint film thickness", "y": [59, 58, 57, 52, 58, 60, 61, 57, 64, 63, 57, 58, 60, 57, 59, 61, 47, 57, 57, 57], "center": 57.95, "ucl": 67.47, "lcl": 48.43, "xLabel": "Hour", "yLabel": "Film thickness (µm)"}
```

**Hour 9 is common cause variation.** At 64 µm it is well inside the limits and part of no pattern. Turning the flow down would have been tampering: the next panels would have come out thinner for no reason, and someone might then have turned it back up.

**Hour 17 is a special cause.** At 47 µm it is below the lower limit, and its moving ranges (14 and 10 µm) include one above the moving range limit of 11.69 µm. It is also below the 50 µm specification. The painter found a partly clogged spray nozzle, cleaned it, and hour 18 was back at 57 µm.

With hour 17 removed as an explained special cause, the remaining 19 values give a mean of 58.53 µm, MR̄ = 2.667 µm and limits of 51.43 and 65.62 µm. Hour 9 is still inside them. Notice how one special cause had widened the original limits: that is why limits should be recomputed after an assignable cause is found and removed.

## What to do about each

For a **special cause**:

1. React quickly, while the trail is fresh.
2. Find the cause: check what changed in material, machine, method, people, measurement and environment.
3. Fix it, and contain any suspect product.
4. Prevent recurrence: an error-proofing device, a maintenance check, a better procedure.
5. Record the signal, the cause and the fix next to the chart.

For **common cause variation** that is too large for the specification:

1. Stop chasing individual points.
2. Study the process as a whole: which sources contribute most? A [multi-vari chart](learn:multi-vari-chart) splits variation into within-part, part-to-part and time-to-time families, and [dominant-cause search](learn:dominant-cause-search-explained) narrows the sources down.
3. Change the system: equipment, materials, settings or design, usually through a project such as [DMAIC](learn:dmaic-explained), and confirm the change with data.

## Common misconceptions

- **"Special" does not mean "bad".** A point below the lower limit on a chart of defects, or a sudden drop in variation, is a special cause too. Find out what happened and try to keep it.
- **"Common" does not mean "acceptable".** A stable process can still make 5% scrap. Stability only means the scrap is predictable.
- **Out of specification is not the same as out of control.** A part can fail the specification because of common cause variation, and a special cause can show up while every part is still within specification.
- **A cause is not special because someone can name it.** Operators change every shift, and that is part of the system unless the chart shows a difference between them.

## Frequently asked questions

### Can common cause variation ever be eliminated?

No, only reduced. Every process has some variation from many small sources. Better equipment, materials and methods shrink it, but some always remains.

### Is operator error a common cause or a special cause?

It depends. A one-time mistake, such as entering the wrong offset, is a special cause. Frequent small errors that come from unclear instructions, poor lighting or a design that is easy to assemble wrong are part of the system, and so are common causes that management must address.

### How do I know if my process has only common cause variation?

Plot it on a control chart with limits based on short-term variation, using 20 to 25 subgroups or 20 to 30 individual values. If no point is beyond the limits and the [tests for special causes](learn:special-cause-tests) find no patterns, the process is behaving as if only common causes are present.

### Who should act on special causes?

Usually the people who run the process, because they are closest to it and can act fast. The [reaction plan](learn:control-plan) for each chart should say who does what when it signals, and when to escalate.
