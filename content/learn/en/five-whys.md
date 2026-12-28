---
title: 5 Whys: how to use it without fooling yourself
description: How to use the 5 Whys well: a precise problem, answers checked against facts, branches for escape and system causes, and a worked seized bearing example.
slug: five-whys
category: improvement
tools: project.ideas.five-whys
related: root-cause-analysis-tools, cause-and-effect-diagram, 8d-problem-solving, pdca-cycle, fmea-explained
updated: 2026-12-23
---

**The 5 Whys is a root cause method in which you ask "why did this happen?" about a problem, then ask why again about the answer, and keep going until you reach a cause you can act on that prevents the problem from coming back.** Five is a rule of thumb, not a requirement: some chains need three whys, some need seven. The method is fast and needs no software, which is also its weakness: it is easy to answer each why with a plausible guess and arrive at a confident, wrong conclusion. Used well, every answer is checked against facts, the chain branches where there is more than one cause, and it ends at a process or system cause, not at a person.

## In plain words

The 5 Whys finds the root of a problem by asking "why did this happen?", then asking why again about the answer, and repeating until you reach a cause you can fix so the problem does not come back. It is like a curious child who keeps asking why until the real reason comes out. Five is a rule of thumb, not a rule. The danger is answering each why with a plausible guess, so back every answer with evidence: a part, a photo, a measurement, a record.

## Where it comes from

The 5 Whys is associated with the Toyota Production System, where it was used on the shop floor to get past the symptom of a problem to its cause. It spread with lean manufacturing and is now part of most problem-solving methods, including [8D](learn:8d-problem-solving), [PDCA](learn:pdca-cycle) and the Analyze phase of DMAIC.

## How to do it

1. **Write a precise problem statement.** Describe one event or one well-defined problem, with facts: what, where, when, how much. "Conveyor 3 stopped for 3 hours on Tuesday because the drive motor's bearing seized" is a good start; "maintenance is poor" is not.
2. **Go and see.** Look at the failed part, the machine and the records before asking the first why. Answers made up in a meeting room are the most common source of error.
3. **Ask why, and answer with a fact.** Each answer must be something you can check: a measurement, an observation, a record, a test. Write down the evidence next to the answer.
4. **Repeat with the answer as the new problem.** Keep each step small; if an answer jumps from a bearing to company culture, steps are missing.
5. **Branch when needed.** If an answer has two contributing causes, follow both. The result is a tree, not a single line.
6. **Ask the two extra questions.** Why was the problem not detected earlier (the escape), and why did our system allow it (the system cause)?
7. **Stop at a cause you can act on** that, if removed, would stop the problem from recurring. That is usually a process, a standard or a design, not a person.
8. **Check the chain backward.** Read it from the bottom up with "therefore": each step must follow from the one below it. If a "therefore" sounds weak, the chain is not proven.

## Example: a seized motor bearing

**Problem statement.** On Tuesday, conveyor 3 in the packing area stopped for 3 hours when the bearing on the drive end of its motor seized. The motor was replaced.

**Why did the bearing seize?** The teardown shows a discolored, dry bearing with almost no grease in the housing. *Evidence: the failed bearing and housing, photographed.*

**Why was there almost no grease?** The automatic lubricator on that motor was delivering too little. The team measures 10 doses from it and 10 from the same model of lubricator on the neighboring conveyor, both set to the specified 0.80 g per cycle:

```chart
{"type": "boxplot", "title": "Grease delivered per cycle by two lubricators, and after the fix", "groups": [{"name": "Neighboring conveyor", "values": [0.8, 0.807, 0.793, 0.778, 0.789, 0.775, 0.802, 0.834, 0.788, 0.784]}, {"name": "Conveyor 3, before", "values": [0.497, 0.49, 0.476, 0.419, 0.468, 0.508, 0.396, 0.445, 0.365, 0.399]}, {"name": "Conveyor 3, after", "values": [0.754, 0.794, 0.768, 0.807, 0.804, 0.795, 0.737, 0.787, 0.799, 0.803]}], "yLabel": "Grease per cycle (g)"}
```

The neighboring lubricator averages **0.795 g** (standard deviation 0.017 g); the one on conveyor 3 averages **0.446 g** (standard deviation 0.049 g), only 56% of the specified dose. The two samples do not even overlap: the largest dose from conveyor 3 (0.508 g) is far below the smallest from its neighbor (0.775 g), so no formal test is needed to see that the difference is real. *Evidence: 20 weighed doses.*

**Why was the lubricator delivering too little?** Its outlet line was partly blocked with hardened grease. *Evidence: the line was cut open.*

**Why was the line blocked?** The line was 3.5 m long, more than twice the length the lubricator's instructions allow for this grease, so the grease separated and hardened in the line. The other lubricators in the area have short lines. *Evidence: measured line length, lubricator instructions.*

**Why was the line so long?** Conveyor 3's motor was moved to the other side of the frame eight months ago, and the lubricator stayed where it was, with a longer line. *Evidence: the change record.*

**Why did nobody catch that during the change?** The change procedure for equipment moves has a checklist for guarding, wiring and alignment, but nothing about lubrication. **System cause:** equipment changes are not reviewed for their effect on lubrication.

### The escape branch

The occurrence chain explains why the bearing failed. A second chain asks why the problem was not found during the eight months before the failure.

- **Why did the preventive maintenance not find it?** The monthly check confirms that the lubricator's cartridge is emptying on schedule, and it was: the grease was going into the line, not into the bearing.
- **Why does the check look only at the cartridge?** The maintenance plan assumes that a cartridge that empties means a bearing that is greased. Nobody checks the delivery at the bearing end.
- **Why was there no early warning from the bearing itself?** The motor is not on the vibration monitoring route, which covers only motors above a power threshold.

### Actions

| Cause | Action | Type |
| --- | --- | --- |
| Long line blocked | Move the lubricator next to the motor; clean the bearing housing; replace the line | Correction |
| Change procedure has no lubrication check | Add lubrication to the equipment change checklist | Prevention (system) |
| Maintenance check only at the cartridge | Add a yearly dose check at the bearing end of each line | Detection (escape) |
| Similar risk elsewhere | Check line lengths on all automatic lubricators in the plant | Read-across |

### Verifying the chain

Each link was backed by evidence, and the fix was verified with data. After the lubricator was moved, 10 doses measured at the bearing averaged **0.785 g** (standard deviation 0.024 g), back in line with the neighbor. The plant-wide check found two more lubricators with lines over the allowed length, both on motors moved in the same project. That finding also supports the chain: the cause was in how changes were made, not in one unlucky motor.

Read backward, the chain holds: the change procedure did not cover lubrication, *therefore* the lubricator stayed behind when the motor moved, *therefore* the line was too long, *therefore* the grease hardened in it, *therefore* the bearing received about half its grease, *therefore* it ran dry and seized.

## How to avoid fooling yourself

- **Answer with facts, not with the most likely story.** Mark each answer as verified or not. An unverified answer is a hypothesis to check, not a step to build on.
- **Watch for the jump.** If a single why leaps from a physical fact to a broad statement ("because of poor training"), steps are missing.
- **Do not stop at a person.** "The technician forgot" leads to "retrain the technician", which rarely prevents recurrence. Ask why the process relied on memory.
- **Do not go past what you can change.** "Because grease degrades over time" is true but not actionable. Stop at the deepest cause within your control.
- **Branch instead of choosing.** When two causes contribute, a single line forces you to pick one and lose the other.
- **Always ask the escape why.** Most problems have a cause and a missed chance to catch them, and both need an action.
- **Do it with the people who know the process,** and at the place where it happened.

## When 5 Whys is not enough

The 5 Whys works best for a single event with a traceable chain of physical causes. It is weak for problems driven by variation, such as a dimension that drifts or a defect rate that rises and falls, where several causes act together and none is visible on one failed part. For those, start with data: a [Pareto chart](learn:pareto-chart) to focus, a [cause-and-effect diagram](learn:cause-and-effect-diagram) to list candidates, a [multi-vari chart](learn:multi-vari-chart) or the [dominant-cause search](learn:dominant-cause-search-explained) tools to narrow them, and a [hypothesis test](learn:hypothesis-testing-explained) to confirm. Once the cause is confirmed with data, the 5 Whys is a good way to trace it back to the system that allowed it. The [root cause analysis tools](learn:root-cause-analysis-tools) guide shows how they fit together.

## In the project workspace

In StatLab, choose **Project › Ideas and Causes › 5 Whys…** inside a project workspace to keep the chain with the project. Write the problem, then one row per answer in order, each with its chain's name (such as A for the occurrence and B for the escape; blank when there is one chain), the answer ("Because…") and the evidence behind it. StatLab numbers the whys within each chain and counts the chains and the most whys in one. The **Root causes and countermeasures** table closes each chain with its root cause, the countermeasure, its owner and due date. The 5 Whys appears in the Analyze phase of DMAIC, in D2 and D4 of an [8D](learn:8d-problem-solving), in the root cause phase of an [A3](learn:a3-report) and in the converge phase of a dominant-cause search. The countermeasures can then go into an [action plan](learn:action-plan) to be followed up with the rest, and the whole chain prints in the storyboard report.

## Frequently asked questions

### Do I always need exactly five whys?

No. Five is a guideline to push past the first answer. Stop when you reach a cause you can act on that would prevent recurrence, whether that takes three whys or seven.

### What is the difference between the 5 Whys and a fishbone diagram?

A [cause-and-effect diagram](learn:cause-and-effect-diagram) lists many possible causes across categories; it goes wide. The 5 Whys follows one chain of causes for a specific event; it goes deep. They work well together: the fishbone to list candidates, the 5 Whys to trace a confirmed one to its system cause.

### Can the 5 Whys be used for safety incidents and office problems?

Yes. The method is the same for an injury, a late shipment or an invoicing error: a precise problem statement, facts at each step, branches where needed, and actions at the system level. For serious incidents, it is usually one part of a broader investigation.

### What should a 5 Whys record contain?

The problem statement, each why with its answer and evidence, the branches, the escape and system causes, the actions with owners and dates, and how the actions were verified.
