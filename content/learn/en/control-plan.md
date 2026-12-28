---
title: Control plan: what it contains and how to build one
description: What a control plan is, what each column means, how it links to the process FMEA, and a worked example with control limits and a reaction plan for a turned shaft.
slug: control-plan
category: improvement
tools: project.risk.control-plan
related: fmea-explained, dmaic-explained, spc-implementation-guide, xbar-r-chart, pre-control, process-capability-explained
updated: 2026-12-23
---

**A control plan is a table that lists, for each step of a process, which product and process characteristics are controlled, how they are measured, how often, by what method, and what to do when something goes wrong.** It is the written answer to "how do we make sure this process keeps making good parts?". It comes from the process [FMEA](learn:fmea-explained), which identifies what can fail, and it ends in the reaction plan, which tells the operator exactly what to do with the process and the product when a check fails. In the automotive industry a control plan is required for every part number; elsewhere it is the standard way to close the Control phase of a [DMAIC](learn:dmaic-explained) project.

## In plain words

A control plan is the written answer to one question: how do we make sure this process keeps making good parts? It is a table that lists, for each step, what is checked, how it is measured, how often, and, most importantly, exactly what the operator does when a check goes wrong. It turns what the team learned about what can fail into a daily routine on the shop floor.

## What a control plan is for

A control plan does three jobs:

- **It makes control explicit.** Every characteristic that matters has an owner, a method and a frequency on paper, not in someone's memory.
- **It connects risk to action.** Characteristics with high severity in the FMEA get stronger controls; low-risk characteristics get lighter ones.
- **It tells people what to do when a check fails.** The reaction plan is often the most useful column on the shop floor, because it removes the guesswork at the moment a decision is needed.

A control plan does not replace work instructions: it summarizes what is controlled and how, and refers to the instructions for the detailed steps.

## The columns

Layouts vary between companies and industries, but most control plans have the same groups of columns.

**Header.** Control plan number, part number and revision, part name, plant, key contact, core team, approval dates, and the phase of the plan.

**Process.**

- **Process or operation number**, matching the process flow diagram and the PFMEA so that the three documents can be read side by side.
- **Process name or operation description**: "finish turn OD", "press bearing", "final inspection".
- **Machine, device, jig or tools** used at that step.

**Characteristics.**

- **Number**, a reference that links to the drawing or the FMEA.
- **Product characteristic**: a feature of the part, such as a diameter, a torque, a color or the absence of burrs.
- **Process characteristic**: a setting or condition that drives a product characteristic, such as spindle speed, coolant concentration, oven temperature or tool life.
- **Special characteristic classification**: a symbol for characteristics that affect safety, regulatory compliance, fit or function, usually defined by the customer or the company.

**Methods.**

- **Specification or tolerance**: 15.000 ± 0.010 mm, 6 to 8%, at most 400 parts per edge.
- **Evaluation or measurement technique**: the gage, fixture or test, which should have passed a [measurement system analysis](learn:measurement-system-analysis-explained).
- **Sample size and frequency**: 5 consecutive parts every hour, 1 part per shift, 100%.
- **Control method**: how the data are used, such as an [Xbar-R chart](learn:xbar-r-chart), [Pre-Control](learn:pre-control), a check sheet, first-piece approval, an error-proofing device or 100% automatic inspection.

**Reaction plan.** What happens when the control signals a problem: who stops what, how suspect product is contained and sorted, how the process is corrected and verified, and where the event is recorded.

## The three phases of a control plan

Control plans grow with the product.

| Phase | When | Typical content |
| --- | --- | --- |
| Prototype | Building prototypes | Dimensional checks, material and performance tests on the parts that are built |
| Pre-launch | Pilot builds, before full production | Extra checks and higher frequencies while the process is still unproven |
| Production | Series production | The long-term controls, with frequencies based on demonstrated stability and capability |

As data show the process is stable and capable, the production plan can reduce frequencies, each reduction justified with data.

## How the control plan links to the PFMEA

The process FMEA and the control plan are two views of the same thinking, and they should be built together.

1. **The process flow diagram** lists the operations. The PFMEA and the control plan use the same operation numbers.
2. **The PFMEA** analyzes each step: its functions, the ways it can fail, the effects and their severity, the causes, and the **prevention and detection controls** for each cause.
3. **The control plan** takes the characteristics and controls that the PFMEA relies on and turns them into a concrete method: gage, sample size, frequency and reaction.

The link runs both ways. If the PFMEA rates detection as good because "an Xbar-R chart is used hourly", that chart must appear in the control plan, with that frequency, and must actually run on the floor. If the control plan later drops a check, the PFMEA's detection rating has to be revisited. When a defect escapes, both documents are reviewed: the PFMEA to ask why the risk was missed, the control plan to ask why the control did not catch it. This is what people mean by keeping the two documents "linked" or "aligned".

## Example: an OD on a turned shaft

A CNC lathe finish turns the bearing seat of a shaft to **15.000 ± 0.010 mm**. The PFMEA rates an oversize diameter as severe, because a loose bearing can fail in the field, and lists insert wear and thermal drift as causes. The control plan for operation 30:

| Op | Characteristic | Type | Specification | Measurement | Sample | Frequency | Control method | Reaction plan |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 30 | Bearing seat OD | Product, special | 15.000 ± 0.010 mm | Air gage | 5 consecutive parts | Every hour | Xbar-R chart | Reaction plan RP-30 (below) |
| 30 | Surface roughness Ra | Product | ≤ 0.8 µm | Profilometer | 1 part | Start of shift and after each insert change | Check sheet | Stop, change insert, check last 5 parts |
| 30 | Insert life | Process | ≤ 400 parts per edge | Machine part counter | Every insert | Each change | Tool life counter and log | Change insert at count |
| 30 | Coolant concentration | Process | 6 to 8% | Refractometer | 1 reading | Once per shift | Check sheet | Adjust, record, recheck |

### Setting the control limits

The limits for the OD come from 25 historical subgroups of 5 shafts, taken while the process was known to be stable. The grand mean is x̄̄ = 15.0010 mm and the average range is R̄ = 0.0052 mm. For subgroups of 5, A₂ = 0.577, D₄ = 2.114 and d₂ = 2.326:

```formula
UCL = 15.0010 + 0.577 × 0.0052 = 15.0040 mm
LCL = 15.0010 − 0.577 × 0.0052 = 14.9980 mm
UCL(R) = 2.114 × 0.0052 = 0.0110 mm
σ(within) = R̄ / d₂ = 0.0052 / 2.326 = 0.00224 mm
```

With that sigma the process has Cp = 0.020 / (6 × 0.00224) = 1.49 and Cpk = (15.010 − 15.0010) / (3 × 0.00224) = **1.34**, which meets a common target of 1.33 (see [Cp, Cpk, Pp and Ppk](learn:cp-cpk-pp-ppk)). The expected fraction above the upper limit is about 28 PPM. The limits are tighter than the tolerance because they apply to averages of 5 parts.

### The reaction plan

Reaction plan RP-30, written for the operator:

1. **Out-of-control point on the Xbar or R chart:** stop the machine and inform the team leader.
2. **Check the subgroup against the tolerance.** If any part is out of specification, scrap it and go to step 3 in any case.
3. **Contain:** quarantine all shafts made since the last in-control subgroup and sort them 100% with the air gage.
4. **Correct:** look for the cause, starting with the insert and the tool offset; change or adjust as needed.
5. **Verify:** measure the next 5 parts; restart only if their mean and range are within the limits.
6. **Record** the event, the cause and the action on the chart and in the log.

### The plan at work

Here are the hourly subgroup means for one day:

```chart
{"type": "control", "title": "Bearing seat OD, Xbar chart, hourly subgroups of 5", "y": [15.0012, 15.0005, 15.0006, 14.9986, 15.0028, 15.0021, 15.0007, 15.0018, 15.0013, 15.0004, 15.0024, 15.0047, 15.0007, 15.0002, 15.0015, 15.0009, 15.0015, 15.0004, 15.0011, 15.0001], "center": 15.001, "ucl": 15.004, "lcl": 14.998, "xLabel": "Subgroup (hour)", "yLabel": "Mean OD (mm)"}
```

Subgroup 12 has a mean of **15.0047 mm**, above the UCL of 15.0040: a [Test 1](learn:special-cause-tests) signal. Its five shafts measure 15.0041, 15.0052, 15.0038, 15.0060 and 15.0044 mm. All five are inside the tolerance, so a plan that only checked the specification would have let the process run.

The reaction plan applies anyway, for a good reason. If the process mean really is near 15.0047, the fraction of single shafts above 15.010 is about 0.9%:

```formula
z = (15.010 − 15.0047) / 0.00224 = 2.37, P(z > 2.37) ≈ 0.9%
```

The operator stops the lathe and quarantines the hour's production for sorting. The cause turns out to be a chipped insert, which is replaced. The next subgroup averages 15.0007 mm, inside the limits, and production resumes. The cause goes into the log; if chipped inserts keep showing up, that is an input for the next PFMEA review.

## How to do it in StatLab

Choose **Project › Risk and Control › Control plan** in the project workspace. The plan is a table with one row per controlled characteristic: the process step, the characteristic, its specification, the measurement method, the sample size and frequency, the control method, the reaction plan and the owner.

When the project already has a [process FMEA](learn:fmea-explained), a new control plan fills itself from it: every PFMEA row with a cause arrives as a characteristic at its step, and its prevention and detection controls, joined together, arrive as the control method. The team then completes the specification, the measurement, the sample and frequency, the reaction plan and the owner, and removes rows that need no control of their own. Because both documents live in the same project, a reviewer can read the PFMEA and the control plan side by side, with the same steps and the same causes.

The analyses the plan relies on can sit in the same phase: the control chart that sets the limits, the capability study, and the gage study that confirms the measurement. The storyboard report then shows the plan together with its evidence, and the handoff checklist points to it.

## How to build a control plan

1. **Start from the process flow diagram and the PFMEA,** with the same operation numbers.
2. **List the characteristics** for each operation: the product characteristics from the drawing and the process characteristics that the PFMEA identifies as causes.
3. **Mark the special characteristics** with your customer's or your company's symbols.
4. **Choose the measurement method** for each characteristic and confirm it with a [gage R&R](learn:gage-rr-crossed) or a [Type 1 study](learn:type-1-gage-study).
5. **Choose the control method.** Prefer prevention and error-proofing for severe characteristics; use [control charts](learn:choosing-a-control-chart) where you have measurements and want to detect shifts before they produce defects.
6. **Set sample size and frequency** from stability and capability: a process with a low Cpk or a fast drift needs frequent checks; a stable, highly capable one can be checked less often.
7. **Write a reaction plan** for each control that says who does what with the process and the product.
8. **Review it on the floor** with the operators and inspectors who will use it, and update it whenever the process, the PFMEA or the customer changes.

The [SPC implementation guide](learn:spc-implementation-guide) covers the details of putting the charts themselves into production.

## Common mistakes

- **Reaction plan says "notify supervisor".** That is a start, not a plan. Say what happens to the machine and to the suspect parts.
- **Frequencies with no basis.** "Once per shift" should come from how fast the process changes and how capable it is.
- **Controls the PFMEA claims but the floor does not run.** An audit that compares the two documents with the shop floor finds these quickly.
- **Only product characteristics.** Controlling the process settings that cause a defect is earlier and cheaper than inspecting for the defect.
- **Gages that were never studied.** A control is only as good as its measurement.

## Frequently asked questions

### What is the difference between a control plan and an inspection plan?

An inspection plan lists what to check on the product. A control plan also covers the process characteristics that cause defects, the control method (such as SPC or error-proofing) and the reaction plan for both the process and the product. Inspection is one possible control method inside a control plan.

### Is a control plan required?

In the automotive industry, the IATF 16949 quality management standard requires control plans, and customers often add their own requirements. In other industries it is good practice rather than a rule, and it is the usual deliverable of the Control phase of a DMAIC project.

### How do I choose between a control chart and Pre-Control?

A [control chart](learn:control-charts-explained) compares the process with its own natural variation and detects shifts early, which supports improvement. [Pre-Control](learn:pre-control) compares parts with zones of the specification and is simpler for operators, which suits capable processes and short runs. Both can appear in a control plan; choose per characteristic.

### Who owns the control plan?

Usually the process or manufacturing engineer, with a cross-functional team from quality, production and maintenance. The operators who carry out the checks should take part in its reviews.
