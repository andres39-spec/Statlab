---
title: The PDCA cycle explained: Plan, Do, Check, Act
description: What the PDCA cycle is, what happens in each of its four steps, how it compares with DMAIC and 8D, and a worked example that tests a changeover improvement with data.
slug: pdca-cycle
category: improvement
tools:
related: dmaic-explained, six-sigma-explained, root-cause-analysis-tools, two-sample-t-test, run-chart
updated: 2026-12-23
---

**The PDCA cycle is a four-step loop for improving a process: Plan a change and predict its effect, Do it on a small scale, Check the results against the prediction, and Act by adopting the change, adjusting it or dropping it.** Then the loop starts again from the new baseline. PDCA is the simplest structured improvement method and the base of most others. It works best for changes you can test quickly, where the main risk is not knowing whether an idea really helps.

## In plain words

Most improvements are guesses until they are tried. The plan-do-check-act loop turns a guess into a small, safe trial: plan a change and predict what it will do, try it on a small scale, check the results against the prediction, and then keep the change, adjust it or drop it. Then start again from the new level, much as a cook tastes, adjusts and tastes again. It suits quick, low-risk changes where the main question is simply whether an idea helps.

## Where it comes from

The cycle grew out of Walter Shewhart's view of quality control as a loop of specification, production and inspection. W. Edwards Deming presented his version to Japanese managers in 1950, and they turned it into Plan, Do, Check, Act. Deming himself later preferred **PDSA**, with Study in place of Check, to stress learning from the results rather than just inspecting them. The two names describe the same cycle.

## The four steps

### Plan

- **State the problem and the goal** in measurable terms: "changeover on press 4 averages about 47 minutes; we want it under 35".
- **Understand the current situation** with data: a baseline measurement, a [run chart](learn:run-chart), a [Pareto chart](learn:pareto-chart) of where the time goes.
- **Find the cause or the opportunity**, using tools such as a [cause-and-effect diagram](learn:cause-and-effect-diagram) or [5 Whys](learn:five-whys).
- **Choose a change and predict its effect.** Writing down the prediction before the test is what turns a trial into learning. "We expect 30 to 35 minutes" can be checked; "it should be better" cannot.
- **Plan the test**: where, how many times, who measures what, and what result would make you adopt, adjust or abandon the change.

### Do

- Run the change on a small scale: one line, one shift, ten changeovers.
- Collect the data exactly as planned, and record anything unexpected.

### Check

- Compare the results with the baseline and with the prediction.
- Use the right tool for the comparison: a [run chart](learn:run-chart) or [control chart](learn:control-charts-explained) to see the change over time, and a test such as a [2-sample t-test](learn:two-sample-t-test) when you need to know whether a difference is larger than normal variation.
- Ask what you learned, including what surprised you.

### Act

- **If it worked:** standardize it. Update the work instructions, train people, and add the new method to the [control plan](learn:control-plan) if it affects a controlled characteristic.
- **If it partly worked:** adjust and run another cycle.
- **If it did not work:** abandon it, keep what you learned, and go back to Plan.

## Example: shortening a press changeover

A stamping plant changes dies on press 4 several times a day. The team times ten changeovers: 42, 39, 46, 50, 54, 48, 44, 42, 51 and 57 minutes, with a mean of **47.3 minutes**.

**Plan.** Watching a changeover shows that much of the time is spent fetching the next die, finding clamps and looking for the right shims while the press is stopped. The team decides to prepare everything before the press stops: the next die on a cart next to the press, a standard set of clamps, shims kitted in advance. Prediction: 30 to 35 minutes per changeover.

**Do.** The next ten changeovers use the new method: 33, 27, 28, 38, 33, 25, 32, 27, 29 and 30 minutes.

```chart
{"type": "run", "title": "Changeover time on press 4, before and after the change", "y": [42, 39, 46, 50, 54, 48, 44, 42, 51, 57, 33, 27, 28, 38, 33, 25, 32, 27, 29, 30], "xLabel": "Changeover (1 to 10 before, 11 to 20 after)", "yLabel": "Minutes"}
```

**Check.** The mean after the change is **30.2 minutes**, against 47.3 before: 17.1 minutes less, a reduction of 36%. All ten changeovers after the change are faster than the median of all twenty (38.5 minutes), and all ten before are slower. A [2-sample t-test](learn:two-sample-t-test) (Welch version, standard deviations 5.76 and 3.85 minutes) gives t = 7.81 with 15.7 degrees of freedom and p < 0.001. The 95% confidence interval for the reduction is **12.4 to 21.8 minutes**. The result matches the prediction: the improvement is real and about the size expected.

The team also noticed that the longest new changeover, 38 minutes, happened when the die cart was blocked by a forklift. That is a lesson for the next cycle.

**Act.** The pre-stop preparation becomes the standard method, with a checklist at the press and a marked parking spot for the die cart. The next PDCA cycle will target the die alignment, now the largest remaining step.

## PDCA, DMAIC, 8D and A3

PDCA is the basic learning loop; the other methods put more structure around it for bigger or riskier problems.

| Method | Best for | Structure |
| --- | --- | --- |
| PDCA | Quick, low-risk changes; daily improvement | Four steps, often on one page |
| A3 | Problems that need a shared understanding across a team | PDCA written on one large sheet: background, current state, analysis, countermeasures, follow-up |
| [DMAIC](learn:dmaic-explained) | Chronic problems with an unknown cause; variation and defects | Five phases with tollgates and statistical tools |
| [8D](learn:8d-problem-solving) | A specific problem, often a customer complaint, that needs containment | Eight disciplines, from team and containment to prevention |

All four follow the same logic: understand, try, check, standardize. If you are not sure which to use, start with PDCA; if the cause turns out to be unclear, escalate to DMAIC.

## Writing a cycle on one page

A PDCA does not need a long report. One page, filled in as the cycle runs, keeps the team honest about each step:

| Section | What to write |
| --- | --- |
| Problem and goal | One or two sentences with numbers: the current value, the target, the date |
| Baseline | How it was measured, how many observations, the result |
| Cause or opportunity | What the analysis showed, with the chart or data that support it |
| Change and prediction | What will change, where, for how long, and the expected result |
| Results | The new data, measured the same way, next to the baseline and the prediction |
| Decision | Adopt, adjust or abandon, and why |
| Standardization | Which documents, checklists or training were updated, and who owns them |

For the press example, the whole cycle fits on this page: the baseline of 47.3 minutes, the observation that the die and clamps were fetched while the press stood still, the prediction of 30 to 35 minutes, the result of 30.2 minutes with its confidence interval, and the new checklist. Posting the page at the press also tells the operators why the method changed, which helps it stick.

## Tips for a good cycle

- **Keep it small and fast.** A cycle that takes a week teaches more than one that takes a quarter.
- **Measure the baseline first,** the same way you will measure the result.
- **Write the prediction down** before the Do step.
- **Change one thing at a time,** or use a [designed experiment](learn:doe-explained) when several factors must be tested together.
- **Make the Act step real:** a change that is not written into the standard will fade.

## In the project workspace

Choose **Project › New workspace…** and the **PDCA** roadmap to keep a cycle in StatLab with its data. Plan suggests the [charter](learn:project-charter), a [fishbone](learn:cause-and-effect-diagram) and the [action plan](learn:action-plan), and its tollgate asks for a plan with a prediction to test. Do suggests a pilot plan and a [data collection plan](learn:data-collection-plan). Check lists the analyses that compare the result with the prediction, a 2-sample t and a time series plot, which you can attach to the phase. Act suggests standard work and lessons learned, and its checklist records whether the change was adopted, adapted or abandoned. **Project › Tollgate review…** closes each step, and **Project › Storyboard report…** prints the cycle on a few pages. For a fix whose cause is already known, the lighter [just-do-it](learn:just-do-it) roadmap is enough; for a one-sheet story, use the [A3](learn:a3-report).

## Common mistakes

- **Plan-Do-Do-Do.** Making change after change without checking results. Nobody knows which change helped.
- **Checking against memory.** "It feels faster" is not a check. Use the numbers.
- **Declaring success on one good result.** Processes vary; ten changeovers say much more than one.
- **Skipping Act.** The trial worked, everyone moved on, and six months later the old method is back.
- **Using PDCA on a problem with an unknown cause.** If you cannot say why a change should work, you need more analysis first, such as the [root cause analysis tools](learn:root-cause-analysis-tools).

## Frequently asked questions

### What is the difference between PDCA and PDSA?

Only the third step's name. Deming preferred "Study" to "Check" to emphasize learning from the results and comparing them with the prediction, not just verifying. Most people use the two terms interchangeably.

### How long should a PDCA cycle take?

As short as the test allows: days or a few weeks for most shop-floor changes. Longer cycles are fine when the data take longer to collect, but break big changes into several smaller cycles when you can.

### Is PDCA part of ISO 9001?

The ISO 9001 quality management standard says that its process approach can be applied with the PDCA cycle, and its structure follows the plan, support and operation, performance evaluation and improvement sequence. You do not need a formal PDCA form to meet it.

### What is the difference between PDCA and DMAIC?

PDCA is a short learning loop for testing a change. DMAIC is a longer, more structured project for problems whose cause is unknown, with a measurement system check, statistical analysis and formal tollgates. A DMAIC project often contains several PDCA cycles in its Improve phase.
