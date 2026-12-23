---
title: Lessons learned: capture what a project taught and reuse it
description: How to run a lessons learned review at the end of a project, write lessons others can use, and turn them into actions and standards, with a worked example from a leak reduction project.
slug: lessons-learned
category: improvement
tools: project.improve.lessons
related: project-handoff, pdca-cycle, 8d-problem-solving, fmea-explained, dmaic-explained, containment-actions
updated: 2026-12-23
---

**A lessons learned review records what a project taught the team, what worked, what did not, and what to do differently, in a form other teams can find and use.** It is held at the end of a project or a major phase, and its output is a short list of lessons, each with the situation that taught it, the recommendation, who should know, and an action that builds it into a standard, a checklist or an FMEA. Without that last step, lessons are written down and forgotten.

## In plain words

Every project teaches something: a shortcut that worked, a delay nobody saw coming, a check that should have been there from the start. If nobody writes these down, the next team makes the same mistakes. A lessons learned review is a short meeting at the end of a project where the team asks what went well, what went badly and what it would do differently, and then makes sure each lesson changes something, such as a checklist, a standard or the risk list of similar products. It is like a sports team watching the replay after a match and changing its training for the next one.

## When to use it

- **At the end of every improvement project**, as part of the [handoff](learn:project-handoff).
- **After a major phase or tollgate** in a long project, while memories are fresh.
- **After an incident or a customer complaint**, at the end of an [8D](learn:8d-problem-solving).
- **Before starting a similar project**: read the lessons of earlier ones.

## How it works

1. **Gather the team** and, if possible, the sponsor and the process owner, for an hour. Keep it blameless: the subject is the process and the decisions, not people.
2. **Review the facts**: the goal, the timeline, the results against the plan.
3. **Ask four questions**: What did we set out to do? What happened? Why was there a difference? What would we do the same or differently next time?
4. **Write each lesson** in a form a stranger could use: the situation, what happened, the effect, and the recommendation. "Measure lead time before sizing kanbans; our estimate was half the real one" is useful; "communication could be better" is not.
5. **Classify each lesson**: what worked (keep doing), what to improve, and its topic (planning, data, technical, people).
6. **Assign an action** that makes the lesson stick: update a template, a standard, a checklist, an FMEA or a training course, with an owner and a date.
7. **Share it** where the next team will look: the project file, a lessons database, the FMEA of similar products.

## How to do it in StatLab

Open the project workspace and choose **Project › Improve and Hand Off › Lessons learned**. The tool holds three plain tables: **What went well**, each lesson with why it worked; **What to change next time**, each with what to do instead; and **What to reuse elsewhere**, each with where else it applies and who shares it. StatLab adds no counts or categories of its own: the three tables are the categories. Write each lesson's action, with its owner and date, in the project's [action plan](learn:action-plan), so it is followed up with the rest; the storyboard report includes the lessons with the phase they are filed in, usually the last.

## Example: the leak reduction project

At the end of the pump line project (see the [pilot plan](learn:pilot-plan) and [handoff](learn:project-handoff)), the team holds a one-hour review and records six lessons. In StatLab the two that worked go in **What went well** and the four to improve in **What to change next time**, each recommendation as what to do instead; the PFMEA lesson also goes in **What to reuse elsewhere**, for the two similar pump families, and the actions go in the action plan:

| Category | Topic | Lesson and recommendation | Action |
| --- | --- | --- | --- |
| Worked | Data | The leak test stand's log already held every result by shift, so the baseline took a day. Check existing logs before planning new data collection. | Add "check existing records" to the data collection plan template |
| Worked | Technical | A two-week pilot on one line found the 2-second cycle increase before rollout. Pilot changes to the tightening process on one line first. | None: already the practice |
| Improve | Planning | Training of the night shift was planned late and delayed the handoff by two weeks. Plan training for every shift when the pilot is planned. | Add training of all shifts to the pilot plan template |
| Improve | Technical | The PFMEA rated uneven clamping as occurrence 3, but it caused most leaks. Review occurrence ratings against defect data at each FMEA update. | PFMEA review of the two similar pump families, due in 2 months |
| Improve | People | The process owner joined only at handoff and questioned choices made months earlier. Include the process owner from the Measure phase. | Add the process owner to the charter's team list |
| Improve | Data | The leak test did not record which cover supplier was used, so the team could not rule suppliers out quickly. Record material lot at the test stand. | Change request for the test stand's log, owner and date set |

```formula
lessons = 6: worked 2, to improve 4; actions = 5, all open
```

## How to read the results

### In plain words

The team learned six things, two worth repeating and four worth fixing. The most useful lessons are about planning: train every shift early, bring the person who will run the process into the project from the start, and look at the records you already have before collecting new ones. One lesson reaches beyond this project: the risk list for two similar pump families may also underrate uneven clamping, so those lists will be checked within two months. Five of the six have an action that changes a template or a document, so the next team benefits without having to read this one.

### The details

- **Actionable.** Five of six lessons lead to a change in a template, a document or a process, the form in which lessons survive staff changes.
- **Across products.** The FMEA lesson is the most valuable: it moves knowledge from one product family to others, where a similar failure has not yet happened.
- **Blameless.** The lessons describe decisions and processes ("the process owner joined only at handoff"), not people's faults, which keeps the next review honest.
- **Follow-up.** The open actions belong to the project's action plan; the sponsor checks them at the next review of the improvement program.

## Common mistakes

- **Only negatives.** What worked is worth repeating, and saying so keeps the meeting constructive.
- **Vague lessons.** "Better planning" cannot be acted on; say what to plan, when and why.
- **No action.** A lesson that changes nothing is a note in a file no one opens.
- **Blame.** If people fear being named, the real lessons stay unspoken.
- **Waiting until the very end** of a long project, when details are forgotten. Hold short reviews at each tollgate.

## Check yourself

1. What makes a lesson useful to another team? *It states the situation, what happened, the effect and a specific recommendation.*
2. Why attach an action to each lesson? *So the lesson changes a standard, a template or an FMEA, rather than being forgotten.*
3. Who should take part? *The team, and ideally the sponsor and the process owner; the review should be blameless.*

## Frequently asked questions

### When should lessons learned be captured?

At the end of the project and, for long projects, at each tollgate. Some teams also keep a running list during the project.

### Where should lessons be stored?

Where the next team will look: in the project file, a shared lessons list, and, most effectively, in the templates, standards and FMEAs themselves.

### How is this different from a retrospective?

It is the same idea. A retrospective is the name used in agile software teams, often after every short cycle.

### What if the project failed?

Its lessons are often the most valuable. Record why the goal was missed and what would have shown it earlier.
