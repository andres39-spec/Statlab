---
title: FMEA explained: DFMEA, PFMEA and AIAG-VDA action priority
description: What FMEA is, how design and process FMEAs differ, the seven AIAG-VDA steps, rating severity, occurrence and detection, and why action priority replaced RPN.
slug: fmea-explained
category: improvement
tools: project.risk.dfmea, project.risk.pfmea
related: control-plan, root-cause-analysis-tools, 8d-problem-solving, dmaic-explained, cause-and-effect-diagram
updated: 2026-12-23
---

**FMEA (failure mode and effects analysis) is a structured, team-based method for finding the ways a design or a process can fail, judging how serious and how likely each failure is, and acting before it reaches the customer.** A design FMEA (DFMEA) analyzes a product; a process FMEA (PFMEA) analyzes the steps that make it. Each failure is rated for severity, occurrence and detection on 1-to-10 scales. In the AIAG-VDA FMEA handbook of 2019, used across much of the automotive industry, those three ratings lead to an **action priority** of High, Medium or Low, which replaced the older risk priority number (RPN).

## In plain words

An FMEA is a team's organized list of everything that could go wrong with a product or a process step, written before it goes wrong. For each way it could fail, the team asks how bad the result would be for the customer, how often the cause might happen, and how likely the problem is to be caught before the part leaves. Then it acts first where the harm would be greatest, like a household checking the gas and the smoke alarms before worrying about a squeaky door.

## Where FMEA comes from

FMEA started in US military procedures around 1950, spread to aerospace in the 1960s and to the automotive industry in the 1970s. For decades North American and German carmakers used different manuals. In 2019 the Automotive Industry Action Group (AIAG) and the German Association of the Automotive Industry (VDA) published a joint handbook with a common seven-step method, which is the approach described here. The ideas apply in any industry.

## DFMEA and PFMEA

| | Design FMEA (DFMEA) | Process FMEA (PFMEA) |
| --- | --- | --- |
| What it analyzes | A system, subsystem or component | The manufacturing or assembly process |
| Structure | System, then subsystems, then components | Process, then process steps, then work elements (people, machine, material, environment) |
| Typical causes | Wrong material, tolerance or geometry; a design that does not cover the real loads | Wrong setting, worn tool, missing part, operator error, contamination |
| Prevention controls | Design rules, proven designs, simulations, standards | Error-proofing, maintenance, set-up procedures, training |
| Detection controls | Design verification: calculations, tests, prototypes | Inspection, gages, sensors, [control charts](learn:control-charts-explained) |
| When | During design, before the design is released | During process planning, before tooling and launch |

The two are linked. Characteristics that the DFMEA marks as critical become special characteristics in the PFMEA, and the PFMEA's controls flow into the [control plan](learn:control-plan). The handbook also describes a third type, the supplemental FMEA for monitoring and system response (FMEA-MSR), for failures that a system detects and reacts to while in use.

## The seven steps

The AIAG-VDA method splits the work into seven steps, grouped in three stages.

**System analysis**

1. **Planning and preparation.** Define the scope and the project plan, often summarized as the five Ts: intent, timing, team, tasks and tools. Decide what is in and out, and gather inputs such as earlier FMEAs, field data and lessons learned.
2. **Structure analysis.** Break the item down into a structure. For a DFMEA: the system, the element in focus and its components. For a PFMEA: the process item, each process step, and the work elements of each step.
3. **Function analysis.** Assign functions and requirements to each element. "Hold the bearing on the shaft with an axial force of at least 8 kN" is a function with a requirement; "hold the bearing" is not.

**Failure analysis and risk mitigation**

4. **Failure analysis.** Build failure chains: a **failure mode** (the function not met) at the element in focus, its **failure effect** at the next higher level or at the customer, and its **failure cause** at the next lower level.
5. **Risk analysis.** Record the current **prevention controls** (which stop the cause from happening) and **detection controls** (which find the cause or the failure mode before the product leaves), then rate severity, occurrence and detection and determine the action priority.
6. **Optimization.** Choose actions that reduce the risk, with a responsible person and a date, then re-rate once the actions are done and proven.

**Risk communication**

7. **Results documentation.** Report the scope, the main risks, the actions taken and their results, and communicate them to management, customers and suppliers as needed.

## Severity, occurrence and detection

All three are rated from 1 to 10, with 10 the worst.

- **Severity (S)** rates the most serious failure effect. The top ratings are kept for effects on safety and regulatory compliance; the middle ratings cover loss or degradation of function; the low ratings cover annoyance and appearance. Severity only goes down through a design change, because it describes the consequence, not the likelihood.
- **Occurrence (O)** rates how likely the cause is to happen, given the prevention controls in place. Better prevention lowers occurrence.
- **Detection (D)** rates how well the detection controls find the cause or the failure mode before the product reaches the customer. A low number means reliable detection, such as an automatic 100% check; a high number means detection is weak or absent.

Use the rating tables your organization or customer has adopted, and write down why each rating was chosen. Ratings without reasons are hard to review later.

## Why action priority replaced RPN

The **risk priority number** is the product of the three ratings:

```formula
RPN = S × O × D
```

It is simple, but it has well-known flaws:

- **Different risks get the same number.** RPN 108 comes from 15 different combinations, including S = 9, O = 4, D = 3 (a serious failure that happens now and then) and S = 3, O = 6, D = 6 (a minor nuisance). The product hides which one you are looking at.
- **The scale is uneven.** Of the 1,000 possible combinations of ratings, only 120 distinct RPN values exist, and the gaps between them are irregular. An RPN of 200 is not "twice as risky" as 100.
- **Thresholds miss severe failures.** A rule such as "act on RPN above 100" splits the combinations almost exactly in half, yet 27% of the combinations with severity 9 or 10 fall at or below 100.
- **It rewards changing the number instead of the risk.** Lowering the detection rating by adding inspection reduces the RPN as much as removing the cause does.

**Action priority (AP)** replaces the multiplication with a lookup table. The table gives the most weight to severity, then occurrence, then detection, and assigns each combination to one of three levels:

| Priority | What it asks the team to do |
| --- | --- |
| High | Act to improve prevention or detection, or document why the current controls are adequate |
| Medium | Should act, or document why the current controls are adequate |
| Low | Could act |

Use the action priority table in the handbook or in your customer's requirements to rate each row. The key idea is that severity is never traded away by good detection, and that improving prevention, which lowers occurrence, is preferred over adding inspection.

## Example: pressing a bearing onto a shaft

A team builds the PFMEA for operation 40, which presses a bearing onto the shaft from the [control plan](learn:control-plan) example. Four of its failure chains:

| Row | Failure mode | Effect | Cause | S | O | D | RPN |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A | Bearing not fully seated | Bearing moves, shaft assembly loses its main function in use | Press stop out of adjustment | 8 | 4 | 3 | 96 |
| B | Scratch on the visible shaft surface | Customer sees a cosmetic mark | Parts touch in the tote | 4 | 6 | 6 | 144 |
| C | Wrong bearing type pressed | Assembly rejected at the customer's line | Two similar bearings stored at the station | 6 | 3 | 7 | 126 |
| D | No grease on the bearing seat | Noise and early wear | Grease dispenser empty | 7 | 3 | 5 | 105 |

```chart
{"type": "bar", "title": "RPN of the four failure chains for operation 40", "categories": ["A: not seated (S 8)", "B: scratch (S 4)", "C: wrong bearing (S 6)", "D: no grease (S 7)"], "values": [96, 144, 126, 105], "yLabel": "RPN"}
```

Sorted by RPN, the cosmetic scratch comes first and the loss of function comes last. A team using the rule "act on RPN above 100" would work on B, C and D and leave A alone. Severity-first reasoning, the logic behind action priority, puts row A first: it has the highest severity and a cause that happens now and then. The scratch, with severity 4, comes last. The team still rates each row with the action priority table it is required to use, and records the level next to the ratings.

**Optimization for row A.** The team adds a hard stop with a sensor that confirms the press reached it, and puts the stop on the preventive maintenance schedule. This prevention action lowers occurrence from 4 to 2. Force and position monitoring on every press cycle, with automatic rejection, lowers detection from 3 to 2. Severity stays at 8, because the design and its consequence have not changed. The RPN would drop from 96 to 8 × 2 × 2 = 32, but the more useful record is the action itself, its owner, its date and the evidence that it works.

## How to do it in StatLab

StatLab's project workspace has both kinds: **Project › Risk and Control › Design FMEA** and **Project › Risk and Control › Process FMEA**. Each is a table with one row per failure chain: the step (or, for a design FMEA, the item and its function), the failure mode, its effect and severity, its cause and occurrence, the prevention and detection controls and the detection rating, and the actions with their owners and due dates. Each rating's box says, in StatLab's own words, what each level of the 1-to-10 scale means. StatLab works out two columns itself:

- **RPN**, the product S × O × D, for teams and customers that still ask for it.
- **Action priority**, High, Medium or Low, from StatLab's own criteria. They follow the idea described above (severity weighs most, then occurrence, then detection, and good detection never makes up for a severe, frequent cause), but they are written for StatLab and are **not** the AIAG-VDA handbook's table, which StatLab does not reproduce. A row is High when severity is 9 or 10 and occurrence is 4 or more or detection 7 or more; when severity is 7 or 8 and occurrence is 6 or more, or 4 or more with detection 7 or more; or when severity is 5 or more, occurrence 8 or more and detection 7 or more. It is Medium when severity is 9 or 10 whatever the rest; when severity is 7 or 8 and occurrence is 3 or more or detection 5 or more; when severity is 4 or more and occurrence is 6 or more, or 4 or more with detection 6 or more; or when severity is 2 or more with occurrence and detection both 7 or more. Every other row is Low. In the example above, rows A, B and D come out Medium and C Low, and the team takes A first, the most severe. If your customer requires the handbook's table or another one, rate each row with it and record its level in the action column; use StatLab's priority as a first sort, not as a substitute.

Once an action is in place, enter the revised ratings; a revised rating left blank keeps the first one, and StatLab gives the **RPN after** and the **priority after** (row A's becomes Low, at S 8, O 2 and D 2). Under the table it gives the highest RPN, the rows of high priority and the rows still high after the actions, and it draws each rated row's RPN as a bar colored by its priority, highest first, with a mark at its RPN after the action.

The tools feed each other, so the analysis builds on work already done:

1. The causes on the project's [cause-and-effect diagram](learn:cause-and-effect-diagram) become the inputs of the cause-and-effect matrix, where the team scores how strongly each input affects each output that matters to the customer.
2. A new **Process FMEA** fills itself from that matrix: the inputs with the highest totals (the scored inputs at or above the matrix's mean total, highest first, at most 15) arrive as causes, each with its process step, ready for the team to add the failure mode, the effect and the ratings.
3. A new **control plan** fills itself from the PFMEA: every row with a cause becomes a characteristic to control at its step, with the prevention and detection controls already written as its control method (see the [control plan](learn:control-plan)).

Each FMEA sits in the phase of the project where it is done, usually Analyze or Improve for a PFMEA, and the storyboard report carries it with the rest of the project.

## How FMEA connects to other tools

- **Root cause work.** FMEA anticipates failures; [root cause analysis](learn:root-cause-analysis-tools) and [8D](learn:8d-problem-solving) explain failures that already happened. After an 8D, update the FMEA with the cause that was missed and the controls that were added.
- **Cause-and-effect diagram.** A [cause-and-effect diagram](learn:cause-and-effect-diagram) is a good way to brainstorm the causes in step 4.
- **Control plan.** The prevention and detection controls the PFMEA relies on must appear in the [control plan](learn:control-plan), with their methods, frequencies and reaction plans.
- **DMAIC.** In the Improve phase of [DMAIC](learn:dmaic-explained), a PFMEA checks what could go wrong with the new process before it goes live.

## Common mistakes

- **Doing it alone, after the fact.** An FMEA filled in by one engineer to satisfy an audit finds nothing. It needs a cross-functional team, early.
- **Confusing mode, effect and cause.** "Operator error" is not a failure mode, and "customer complaint" is not an effect. Keep the chain: cause, then mode, then effect.
- **Rating occurrence without prevention controls in mind.** The occurrence rating should reflect the controls that actually exist.
- **Relying on inspection.** Lowering detection ratings with more checks leaves the cause in place.
- **Never updating it.** An FMEA should change with every design change, process change, complaint and lesson learned.

## Frequently asked questions

### What is the difference between a DFMEA and a PFMEA?

A DFMEA looks at how a product's design can fail to meet its functions, with causes in the design itself. A PFMEA looks at how the manufacturing or assembly process can fail to produce the design as intended, with causes in the process steps. They are linked through special characteristics.

### Can I still use RPN?

Some customers and industries still ask for it. The AIAG-VDA handbook uses action priority instead, and many companies have changed their procedures to follow it. Check your customer's specific requirements; if you must report RPN, do not let it override severity.

### What severity rating requires action?

That depends on the rating tables you use. The highest severity ratings are reserved for effects on safety and regulatory compliance, and action priority gives severity the most weight, so those failures reach High priority at lower occurrence and detection ratings than others. Severity on its own can only be reduced through a design change.

### How often should an FMEA be updated?

Whenever the design or process changes, when a new failure appears in production or in the field, and when lessons learned from similar products become available. It is a living document, not a launch deliverable.
