---
title: What is Six Sigma? Belts, DMAIC and the statistics behind it
description: What Six Sigma is, where the name comes from, how DMAIC projects run, what Yellow, Green and Black Belts do, and a worked example of measuring improvement in DPMO.
slug: six-sigma-explained
category: improvement
tools:
related: dmaic-explained, sigma-level-ppm-dpmo, process-capability-explained, pdca-cycle, root-cause-analysis-tools, what-is-spc
updated: 2026-12-02
---

**Six Sigma is a method for improving processes by reducing variation and defects, using data and statistics to find causes and prove that solutions work.** The work is organized in projects, each led by a trained person (a Green Belt or Black Belt) and following five phases: Define, Measure, Analyze, Improve and Control, known as **DMAIC**. The name comes from its statistical goal: a process so consistent that six standard deviations fit between its mean and the nearest specification limit, which by convention means no more than 3.4 defects per million opportunities.

## In plain words

This is a way of running improvement projects that relies on data rather than opinion: measure how a process really behaves, find the causes of its defects with evidence, change what matters and prove the change worked. Each project follows five phases, Define, Measure, Analyze, Improve and Control, like a doctor who describes the complaint, runs tests, diagnoses, treats and then checks up. Its long-term aim is a process so consistent that defects become very rare, a few in every million chances.

## Where it comes from

Six Sigma was developed at Motorola in the mid-1980s, building on statistical quality control, Deming's teaching and Japanese quality practice. It spread widely in the 1990s, when several large manufacturers adopted it company-wide and tied it to financial results. Since then it has been combined with lean manufacturing as **Lean Six Sigma**, and used well beyond manufacturing, in hospitals, banks and logistics. The international standard ISO 13053 describes the DMAIC method and its tools.

## The core ideas

- **Start from the customer.** Each project begins with what the customer needs, translated into measurable characteristics called **critical to quality (CTQ)** requirements.
- **Y = f(X).** Every output (Y) is the result of inputs and process conditions (the X's). To change the output reliably, find the few X's that drive it and control them, rather than inspecting the output.
- **Variation is the enemy.** Customers feel the spread, not the average. A process that is right on average but inconsistent still delivers bad parts.
- **Decide with data.** Measure before you change anything, check that the measurement is trustworthy, confirm causes with data, and prove the improvement with a before-and-after comparison.
- **Projects with a business case.** Each project has a scope, a goal, a sponsor and an expected benefit, and is reviewed at fixed points called tollgates.

## The statistics behind the name

The "sigma" is the standard deviation, σ. The **sigma level** is the number of standard deviations between the process mean and the nearest specification limit. At six sigma, that distance is 6σ. By a convention of the method, the process mean is assumed to drift by 1.5σ over the long run, which leaves 4.5σ to the limit and a long-term defect rate of 3.4 per million opportunities.

A 3σ process, by the same convention, produces about 66,800 defects per million opportunities; a 4σ process about 6,200. The [sigma level, PPM and DPMO](learn:sigma-level-ppm-dpmo) article gives the full conversion table and explains the shift. In practice, few processes need or reach six sigma on every characteristic; the number is a goal and a common yardstick, not a pass mark.

## DMAIC in brief

| Phase | Main question | Typical tools | Tollgate output |
| --- | --- | --- | --- |
| Define | What is the problem, for whom, and what is the goal? | Project charter, [SIPOC](learn:sipoc-diagram), voice of the customer, CTQ tree | Approved charter with a baseline metric and goal |
| Measure | How big is the problem, and can we measure it? | Process map, data collection plan, [MSA](learn:measurement-system-analysis-explained), baseline [control chart](learn:control-charts-explained) and [capability](learn:process-capability-explained) | Accepted measurement system and baseline capability |
| Analyze | What causes it? | [Cause-and-effect diagram](learn:cause-and-effect-diagram), [5 Whys](learn:five-whys), [multi-vari chart](learn:multi-vari-chart), [hypothesis tests](learn:hypothesis-testing-explained), [regression](learn:regression-analysis) | Root cause confirmed with data |
| Improve | What fixes it, and does it work? | [Design of experiments](learn:doe-explained), Pugh matrix, [FMEA](learn:fmea-explained), pilot | Improvement proven against the baseline |
| Control | How do we keep the gain? | [Control plan](learn:control-plan), control charts, standard work, handoff | Stable process and owner sign-off |

Each phase is explained in detail in [DMAIC explained](learn:dmaic-explained).

For new products or processes, where there is nothing to improve yet, many organizations use **DMADV**: Define, Measure, Analyze, Design and Verify. It uses many of the same tools, plus design tools such as quality function deployment and tolerance analysis.

## Belts and roles

Six Sigma borrows martial-arts belt names for levels of training. There is no single certifying body; requirements vary between companies and training providers, so ask what a given certificate involved.

| Role | Typical training | What they do |
| --- | --- | --- |
| Champion or sponsor | Short executive briefing | Senior manager who selects projects, provides resources, removes barriers and approves each tollgate |
| Master Black Belt | Black Belt plus extensive experience | Trains and coaches Black and Green Belts, advises on difficult analyses, helps choose projects |
| Black Belt | Several weeks of training, usually spread over a few months with a live project | Leads larger, cross-functional projects, often full time; strong in statistics such as DOE, regression and MSA |
| Green Belt | Shorter training, often one to two weeks | Leads smaller projects in their own area, part time, and supports Black Belt projects |
| Yellow Belt | A day or two | Team member who collects data, brings process knowledge and applies basic tools |
| Process owner | None required | Manager responsible for the process, who takes over the improved process and keeps the controls in place |

## Worked example: wire harness defects

A plant assembles wire harnesses. Each harness has 25 opportunities for a defect checked at the electrical test table: 25 terminals that must be fully seated in the right cavity, with intact insulation and correct taping. A Green Belt project starts with a baseline of 2,000 harnesses, in which the test table recorded 410 defects.

```formula
DPMO = 410 / (2,000 × 25) × 1,000,000 = 8,200
```

Converted with the usual 1.5σ convention, 8,200 DPMO is a sigma level of **3.90**. The team then breaks the 410 defects down by type:

```chart
{"type": "pareto", "title": "Harness defects by type, baseline", "categories": ["Terminal not fully seated", "Wrong cavity", "Damaged insulation", "Missing tape", "Other"], "counts": [168, 97, 61, 44, 40], "yLabel": "Defects"}
```

The first two types are 168 + 97 = 265 defects, 64.6% of the total. The project focuses on them. In the Analyze phase, a [multi-vari study](learn:multi-vari-chart) and a test of seating force show that unseated terminals come mostly from two connector types with a stiff latch, and wrong-cavity errors from connectors whose cavities are numbered only on the back. The Improve phase adds a pull test on the two stiff connectors and color-coded assembly fixtures, piloted on one line.

After the change, 3,000 harnesses go through the test table with 96 defects:

```formula
DPMO = 96 / (3,000 × 25) × 1,000,000 = 1,280
```

That is a sigma level of **4.52**, and a reduction in DPMO by a factor of about 6.4. A [two-sample Poisson rate test](learn:two-sample-poisson-rate-test) on the defects per harness (0.205 before, 0.032 after) confirms that the difference is far too large to be chance. In the Control phase, the pull test and fixtures go into the [control plan](learn:control-plan), a [U chart](learn:u-chart) of defects per harness tracks the test table, and the line supervisor takes ownership.

## Lean and Six Sigma

Lean focuses on flow and waste: waiting, inventory, motion, overproduction. Six Sigma focuses on variation and defects. Many problems involve both, and Lean Six Sigma programs use tools from both sides, such as value stream maps alongside control charts and designed experiments. For quick, low-risk improvements, a simple [PDCA cycle](learn:pdca-cycle) is often enough; DMAIC earns its structure on problems whose cause is not known.

## Common pitfalls

- **Projects without a clear metric.** If the baseline is not measured, the improvement cannot be proven.
- **Skipping the measurement system check.** A gage that cannot tell good from bad makes every later analysis unreliable.
- **Jumping to solutions in Define.** The method exists to confirm causes before spending money on fixes.
- **Treating belts as the goal.** Certificates do not improve processes; completed projects with sustained results do.
- **Weak Control phase.** Gains fade within months if nobody owns the new process and nothing alerts when it slips.

## Frequently asked questions

### What is the difference between Six Sigma and Lean Six Sigma?

Six Sigma concentrates on reducing variation and defects with statistical tools. Lean Six Sigma adds lean tools for removing waste and improving flow. In practice most programs today combine them.

### Do I need to be a statistician to use Six Sigma?

No. Green Belts use a manageable set of tools: process maps, Pareto charts, control charts, capability, basic hypothesis tests. Black Belts go further, into designed experiments and regression, and statistics software does the calculations. What matters is knowing which tool answers which question.

### How long does a Six Sigma project take?

Typically three to six months for a Black Belt project and somewhat less for a Green Belt project, depending on scope and how fast data can be collected. Projects that drag past six months are usually scoped too broadly.

### What is the difference between Six Sigma and SPC?

[SPC](learn:what-is-spc) is a set of tools for monitoring and controlling a process day to day. Six Sigma is a project method for improving a process; it uses SPC to establish the baseline in Measure and to hold the gains in Control.

### Is Six Sigma only for manufacturing?

No. The same approach works wherever a process has a measurable output and a customer: invoice accuracy, hospital waiting times, call resolution, shipping errors. Defining opportunities and measurements takes more thought in services, but the method is the same.
