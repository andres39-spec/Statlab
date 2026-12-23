---
title: DMADV: designing a new product or process for Six Sigma
description: The five phases of DMADV (Define, Measure, Analyze, Design, Verify), the tools and tollgate of each, how it differs from DMAIC, and a worked lid example.
slug: dmadv
category: improvement
tools:
related: dmaic-explained, cdov, qfd-explained, voice-of-the-customer, ctq-tree, fmea-explained
updated: 2026-12-23
---

**DMADV is the five-phase method for designing a new product, service or process so that it meets customers' requirements from the start: Define the project, Measure what customers need, Analyze design concepts, Design the details, and Verify the design in a pilot before handing it to production.** It is the design counterpart of [DMAIC](learn:dmaic-explained): DMAIC improves a process that exists; DMADV is used when there is nothing to improve yet, or when the existing process is beyond repair. It is sometimes called design for Six Sigma.

## In plain words

When you fix something that already exists, you can measure what is wrong and dig for the cause. When you design something new, there is nothing to measure yet, so the work starts from what customers need. DMADV goes in five steps: agree on what is being designed and why, find out what customers need and turn it into numbers, compare a few ideas and pick one, work out the details so the numbers will be met, and try it out on a small scale before making it for real. It is like planning a house with the family before building: first what they need, then sketches, then the plans, then a walk through the finished rooms before moving in.

## The five phases

| Phase | Purpose | Main tools | Tollgate |
| --- | --- | --- | --- |
| Define | Agree the opportunity, scope, team and plan | [Project charter](learn:project-charter), [stakeholder analysis](learn:stakeholder-analysis), [project plan](learn:project-plan-gantt) | An approved charter for the design |
| Measure | Turn customers' needs into measurable requirements | [Voice of the customer](learn:voice-of-the-customer), [CTQ tree](learn:ctq-tree), Kano analysis, [house of quality](learn:qfd-explained) | Needs turned into requirements with targets |
| Analyze | Generate concepts and choose one on the requirements | Pugh matrix, design [FMEA](learn:fmea-explained), SWOT | A concept chosen on the requirements |
| Design | Set the details, settings and tolerances | Design FMEA, Monte Carlo simulation, [process map](learn:process-map), designed experiments, the response optimizer | A detailed design predicted to meet the requirements |
| Verify | Prove it in a pilot and hand over | Pilot plan, [control plan](learn:control-plan), capability analysis, handoff, lessons learned | A pilot that meets the requirements and a handoff to production |

## When to use DMADV rather than DMAIC

- There is no existing product or process to measure.
- The existing process has been improved as far as it can go and still falls short; it needs a redesign.
- A new customer requirement cannot be met by the current design.

If the process exists and the cause of its problem is unknown, use DMAIC. If the cause and the fix are known, use a [just-do-it](learn:just-do-it) or a [PDCA](learn:pdca-cycle) cycle.

## Example: an insulated lid for a food container

A housewares plant designs a lid for its insulated food jar. **Define:** the charter sets the goal as a lid that keeps food warm and never leaks, ready for the autumn catalog. **Measure:** interviews with 24 users and the retailer's returns data give three top needs: keeps food warm, does not leak in a bag, opens easily. The [CTQ tree](learn:ctq-tree) turns them into requirements: food at 60 °C or more six hours after filling at 90 °C; no leak after a 30-second tip test; opening torque from 1.0 to 2.0 N·m. A [house of quality](learn:qfd-explained) ranks the design features: the seal's compression and the thread's torque matter most.

**Analyze:** the team compares four concepts (screw lid, clip lid, screw lid with a vacuum button, push-fit) against the requirements; the screw lid with a double seal wins. A design FMEA flags the seal's compression set as the main risk. **Design:** a designed experiment on the seal's hardness and its groove depth sets both, and a Monte Carlo simulation of the stack-up predicts that 99.6% of lids will close with compression in its target range. **Verify:** a pilot run of 500 lids meets all three requirements, and the control plan, the handoff to production and the lessons learned close the project.

## How to run it in StatLab

Start a workspace with **Project › New workspace…** and choose **DMADV**. The workspace shows the five phases with their tollgates and checklists. Each phase suggests its usual tools (the charter, stakeholders and plan in Define; the voice of the customer, CTQ tree, Kano analysis and house of quality in Measure; and so on), which you add from the Project menu; each tool is filed under the phase where you add it. The Design and Verify phases also list their usual analyses, such as **Stat › DOE › Factorial design** and capability analysis; analyses you run go into the Output pane and can be attached to the phase. At the end of each phase, **Project › Tollgate review…** goes through its checklist and records who approved it and when, and **Project › Storyboard report…** exports the whole project, phase by phase, with every tool and attached analysis.

## Common mistakes

- **Choosing the concept before measuring the needs.** The requirements are what concepts are judged against.
- **Needs without targets.** "Keeps food warm" must become a temperature after a time.
- **Skipping the pilot.** A design predicted to work is not a design shown to work.
- **No production owner in the team.** The handoff goes smoothly only if production helped design what it will run.

## Quick check

1. *When is DMADV the right roadmap instead of DMAIC?* When there is no existing process to improve, or it must be redesigned.
2. *Which phase turns needs into measurable requirements?* Measure.
3. *What must the Verify phase show?* A pilot that meets the requirements, and a handoff to production.

## Frequently asked questions

### What is the difference between DMADV and CDOV?

Both design new things. DMADV is often used for processes and services as well as products. [CDOV](learn:cdov) (Concept, Design, Optimize, Verify) is aimed at product and technology development and puts more weight on making the design robust to noise.

### How long does a DMADV project take?

Longer than a DMAIC project: often six to eighteen months, depending on the product's complexity and the time a pilot needs.

### Can a DMAIC project turn into a DMADV project?

Yes. If Analyze shows the process cannot meet the requirement however it is run, the sponsor may decide at the tollgate to redesign it with DMADV.
