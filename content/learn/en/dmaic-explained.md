---
title: DMAIC explained: the five phases, tools and tollgates
description: What happens in each DMAIC phase (Define, Measure, Analyze, Improve, Control), the tools each uses, what each tollgate must deliver, and a worked project example.
slug: dmaic-explained
category: improvement
tools: project.new, project.workspace, project.tollgate, project.storyboard
related: six-sigma-explained, root-cause-analysis-tools, control-plan, sipoc-diagram, process-capability-explained, pdca-cycle
updated: 2026-12-23
---

**DMAIC is the five-phase problem-solving method of Six Sigma: Define the problem, Measure the current performance, Analyze the data to find the root cause, Improve the process and prove it, and Control it so the gain lasts.** Each phase ends with a tollgate, a review where the sponsor checks that the phase delivered what it should before the team moves on. DMAIC is meant for problems in an existing process whose cause is not yet known. It takes longer than a quick fix, and in exchange it confirms the cause with data before money is spent on a solution.

## In plain words

DMAIC is a recipe in five steps for fixing a recurring problem in a process whose cause nobody knows yet. First you pin down the problem and the goal, then you measure how things stand today, then you dig through the data for the real cause, then you change the process and prove the change works, and finally you put checks in place so the gain does not fade. A sponsor reviews each step before the team moves on, so nobody jumps to a solution before the cause is found.

## The five phases at a glance

| Phase | Purpose | Main tools | Tollgate output |
| --- | --- | --- | --- |
| Define | Agree on the problem, the customer, the scope and the goal | Project charter, [SIPOC](learn:sipoc-diagram), voice of the customer (VOC), CTQ tree | Approved charter with a baseline metric and goal |
| Measure | Quantify the problem with data you can trust | Process map, data collection plan, [measurement system analysis](learn:measurement-system-analysis-explained), baseline [control chart](learn:control-charts-explained) and [capability](learn:process-capability-explained) | Accepted measurement system and baseline capability |
| Analyze | Find and confirm the root cause | [Cause-and-effect diagram](learn:cause-and-effect-diagram), [5 Whys](learn:five-whys), C&E matrix, [multi-vari chart](learn:multi-vari-chart), [hypothesis tests](learn:hypothesis-testing-explained), [regression](learn:regression-analysis) | Root cause confirmed with data |
| Improve | Develop, test and prove a solution | [Design of experiments](learn:doe-explained), Pugh matrix, [FMEA](learn:fmea-explained), pilot | Improvement proven against the baseline |
| Control | Hold the gain and hand over | [Control plan](learn:control-plan), [control charts](learn:choosing-a-control-chart), standard work, handoff | Stable process and owner sign-off |

The sections below go through each phase with one running example: a machining cell with too many oversize bores.

## Define

The Define phase turns a complaint ("too much scrap on the housings") into a project with clear boundaries.

- **Project charter.** A one-page agreement: problem statement (what, where, since when, how much), business case, goal, scope (what is in and out), team, sponsor and timeline. The goal should be specific, such as "reduce oversize scrap from about 2% to below 0.1% within four months".
- **[SIPOC](learn:sipoc-diagram).** A high-level map of suppliers, inputs, process steps, outputs and customers that fixes where the process starts and ends.
- **Voice of the customer (VOC).** What the customer actually needs, gathered from complaints, interviews, specifications and returns.
- **CTQ tree.** Breaks each broad need ("bearings must press in reliably") down into measurable requirements ("bore diameter 25.000 ± 0.030 mm").

*Example.* A cell machines bearing housings with a bore of 25.000 ± 0.030 mm. Oversize bores cause loose bearings at the customer's assembly line. The charter sets the baseline metric as the fraction of bores outside the specification, the goal as a Ppk of at least 1.33 on the bore, and the scope as one machine and its two-position fixture. **Tollgate:** the sponsor approves the charter with its baseline metric and goal.

## Measure

The Measure phase establishes how big the problem really is, with data you can trust.

- **Process map.** A detailed map of the steps, often with swimlanes for who does what, showing where data can be collected.
- **Data collection plan.** What to measure, how, how often, by whom, and with which stratification factors (machine, position, shift, material lot) recorded alongside, so the Analyze phase can use them.
- **Measurement system analysis.** A [gage R&R study](learn:gage-rr-crossed) or similar to confirm the gage can distinguish parts. If not, fix the gage first.
- **Baseline control chart and capability.** A control chart shows whether the process is stable; capability shows how it compares with the specification.

*Example.* A gage R&R on the air gage shows that it uses a small share of the tolerance, so the team accepts it. Thirty consecutive bores, measured across two shifts with the fixture position recorded, give a mean of **25.0113 mm** and a standard deviation of **0.0093 mm**. That means:

```formula
Ppk = (25.030 − 25.0113) / (3 × 0.0093) = 0.67
```

The expected fraction above the USL is about 2.2% (22,290 PPM). One of the 30 bores, at 25.031 mm, was actually out. Thirty parts give a rough baseline; a real study would add more data over more time. **Tollgate:** accepted measurement system and baseline capability.

## Analyze

The Analyze phase moves from "how much" to "why". It has two halves: generating possible causes, then confirming the real ones with data.

- **Generate:** a [cause-and-effect diagram](learn:cause-and-effect-diagram) organizes possible causes by category; [5 Whys](learn:five-whys) follows one chain of causes down; a **C&E matrix** scores each input by its likely effect on each CTQ to decide what to investigate first.
- **Narrow down:** a [multi-vari chart](learn:multi-vari-chart) splits variation into families (within part, part to part, over time) and points to where the biggest source lives. [Dominant-cause search](learn:dominant-cause-search-explained) offers a further set of tools for this.
- **Confirm:** [hypothesis tests](learn:hypothesis-testing-explained) (such as a [2-sample t-test](learn:two-sample-t-test)) and [regression](learn:regression-analysis) check whether a suspected cause really changes the output, and by how much.

*Example.* The multi-vari chart shows little variation within a part and between consecutive parts, but a clear difference between the two fixture positions and a drift during the first hour after start-up. A test on the position confirms the difference; a regression of bore size against coolant temperature shows the warm-up effect. **Tollgate:** root cause confirmed with data, here two causes: fixture position offset and thermal growth during warm-up.

## Improve

The Improve phase develops solutions for the confirmed causes and proves that they work.

- **[Design of experiments](learn:doe-explained).** When several settings interact, a [factorial design](learn:factorial-design) finds the best combination with few runs.
- **Pugh matrix.** Compares solution options against criteria (cost, risk, effect, ease) relative to a baseline option.
- **[FMEA](learn:fmea-explained).** Checks what could go wrong with the new process before it goes live.
- **Pilot.** Runs the solution on a small scale and measures the result the same way as the baseline.

*Example.* The team adds a per-position tool offset, a coolant chiller and a 15-minute warm-up cycle. A pilot of 30 bores gives a mean of **25.0024 mm** and a standard deviation of **0.0059 mm**:

```formula
Ppk = (25.030 − 25.0024) / (3 × 0.0059) = 1.56
```

```chart
{"type": "boxplot", "title": "Bore diameter before and after the improvement", "groups": [{"name": "Before", "values": [25.014, 25.007, 25.008, 24.99, 25.028, 25.022, 25.009, 25.019, 25.015, 25.007, 25.021, 25.009, 25.009, 25.005, 25.016, 25.011, 25.017, 25.007, 25.013, 25.004, 25.02, 25.014, 25.015, 25.016, 25.003, 25.019, 25.031, 24.997, 24.996, 24.998]}, {"name": "After", "values": [25.006, 25.002, 25.007, 25.005, 25.002, 25.003, 25.0, 25.006, 24.994, 24.998, 25.002, 25.012, 24.996, 24.995, 24.998, 25.007, 25.0, 25.009, 24.99, 25.008, 25.007, 24.992, 25.002, 25.008, 25.002, 25.007, 25.015, 25.003, 24.999, 24.996]}], "yLabel": "Bore diameter (mm)"}
```

The improvement is proven, not assumed. The mean moved 0.009 mm closer to nominal (a Welch t-test gives t = 4.46, p < 0.001), and the variance ratio of the two samples, (0.0093 / 0.0059)² = 2.49, is significant at p = 0.017 with an [F-test for two variances](learn:two-variances-test). The expected fraction out of specification drops from about 2.2% to about 1.4 PPM. **Tollgate:** improvement proven against the baseline.

## Control

The Control phase makes the new way of working the normal way, and hands the process back to its owner.

- **[Control plan](learn:control-plan).** Lists each controlled characteristic, its method, sample size, frequency and reaction plan.
- **Control charts.** Monitor the improved process against new limits; see [which chart to use](learn:choosing-a-control-chart). Some processes use [Pre-Control](learn:pre-control) instead.
- **Standard work.** Updated work instructions, set-up sheets and training.
- **Handoff.** The process owner takes over, with the documents, the open actions and a date to review the results.

*Example.* An [Xbar-R chart](learn:xbar-r-chart) of five bores per hour per fixture position, the warm-up cycle in the start-up checklist, and the per-position offsets in the set-up sheet. After a month of stable data, the production manager signs off. **Tollgate:** stable process and owner sign-off.

## DMADV for new designs

DMAIC improves a process that exists. When you design a new product or process, or when the existing one is beyond repair, **DMADV** takes its place: Define, Measure (customer needs and CTQs), Analyze (design concepts), Design (details, tolerances, process) and Verify (pilot and capability). The two share many tools; DMADV adds design tools such as quality function deployment.

## In the project workspace

StatLab runs a DMAIC project in the same file as its data and analyses. Choose **Project › New workspace…** and the **DMAIC** roadmap: the workspace shows the five phases, each with its tollgate output and a short checklist (for Define: the problem and goal are stated in numbers; the scope, team and sponsor are agreed).

- **Tools by phase.** Each phase suggests its usual tools, which you add from the **Project** menu: the [project charter](learn:project-charter), [SIPOC](learn:sipoc-diagram), [voice of the customer](learn:voice-of-the-customer), [CTQ tree](learn:ctq-tree), [stakeholder analysis](learn:stakeholder-analysis), [RACI chart](learn:raci-chart), [financial benefits](learn:financial-benefits) and [project plan](learn:project-plan-gantt) in Define; the [process map](learn:process-map), [value stream map](learn:value-stream-map) and [data collection plan](learn:data-collection-plan) in Measure; the [fishbone](learn:cause-and-effect-diagram), [5 Whys](learn:five-whys), [cause-and-effect matrix](learn:cause-and-effect-matrix), [mind map](learn:mind-map) and [CT tree](learn:ct-tree) in Analyze; the Pugh matrix, solution desirability matrix, impact vs. effort, process FMEA and pilot plan in Improve; and the control plan, standard work, handoff and lessons learned in Control.
- **Tools feed each other.** The causes on the fishbone start the cause-and-effect matrix; the matrix's top inputs start the process FMEA; the FMEA's causes start the control plan.
- **Analyses in their phase.** Each phase also lists its usual analyses (a gage study and a capability analysis in Measure, a designed experiment in Improve, a control chart in Control). The analyses you run can be attached to a phase, so the tollgate review sees the evidence where it belongs.
- **Tollgates.** **Project › Tollgate review…** goes through the phase's checklist and records who approved it and when.
- **Storyboard.** **Project › Storyboard report…** exports the whole project, phase by phase, with every tool and attached analysis, as HTML or PDF.

## Common mistakes

- **Solution in the charter.** "Install a chiller" is not a problem statement. Start with the gap between what is and what should be.
- **Skipping the measurement check.** An unreliable gage can create or hide the whole problem.
- **Confirming causes by vote.** A fishbone generates ideas; only data confirm them.
- **Comparing the pilot with memory.** Measure the pilot exactly as you measured the baseline, and test the difference.
- **Ending at Improve.** Without a control plan and an owner, processes drift back to their old behavior.

## Frequently asked questions

### How long does each DMAIC phase take?

A typical project of three to six months spends a few weeks in Define, and most of its time in Measure and Analyze, where data collection sets the pace. Improve and Control often take a month each, including the time to show the gain holds.

### Can I skip phases if I already know the cause?

If the cause is truly known and confirmed, you do not need DMAIC: implement the fix with a [PDCA cycle](learn:pdca-cycle) and verify it. DMAIC is for problems where the cause is not known, and skipping Measure or Analyze there usually means fixing the wrong thing.

### What is a tollgate review?

A short meeting at the end of each phase where the team presents what the phase delivered and the sponsor decides whether to continue, redirect or stop the project. It keeps projects from drifting and keeps management involved.

### What is the difference between DMAIC and 8D?

[8D](learn:8d-problem-solving) is built for responding to a specific problem, often a customer complaint, with containment first and a team report. DMAIC is built for improving a process's performance over time. They share root-cause tools, and many plants use both.
