---
title: Stakeholder analysis: who can make or break your project
description: How to list a project's stakeholders, rate their influence and support, and plan how to bring each one along, with a worked example from a plant.
slug: stakeholder-analysis
category: improvement
tools: project.define.stakeholders
related: project-charter, raci-chart, dmaic-explained, kaizen-event
updated: 2026-12-23
---

**A stakeholder analysis lists the people and groups a project affects or depends on, rates how much influence each has and how much they support the project today, and plans what to do so that each one supports it as much as the project needs.** It is built in the Define phase, next to the [charter](learn:project-charter), and revisited at each tollgate. Many technically sound projects fail because someone with influence was surprised, not because the analysis was wrong; this tool is how teams avoid that.

## In plain words

Every change has people who gain, people who lose and people who simply have to do things differently. Some of them can stop a project with one word. A stakeholder analysis writes them all down, notes how much say each one has, whether they are for or against the change today, and where the team needs them to be. Then it plans a conversation or a step for each person who is not there yet. It is like planning a family move: you think ahead about who needs to be asked, who needs to be told and who will worry, before the boxes are packed.

## When to use it

- At the start of every project that changes how people work.
- When a project needs another department's time, budget or approval.
- Before a pilot or a handoff, when people outside the team must start doing something new.
- When a project has stalled and nobody is sure why.

## How it works

1. **List the stakeholders.** Start from the [SIPOC](learn:sipoc-diagram): suppliers, customers, and everyone who works in the process. Add managers, support functions (maintenance, IT, finance), unions or works councils, and outside parties.
2. **Rate influence.** How much can this person or group help or block the project? High, medium or low is enough.
3. **Rate current support.** A common scale runs from strongly against, through against and neutral, to supportive and leading.
4. **Set the support needed.** Not everyone needs to lead. Some only need to stop resisting; a few must actively help.
5. **Plan the gap.** For each stakeholder whose current support is below what is needed, write what they care about, their likely concern, the action that addresses it, who does it and by when.
6. **Revisit it at each tollgate.** Support changes as the project shows results.

## How to fill it in StatLab

Choose **Project › Define and Plan › Stakeholder analysis…**. Add one row per stakeholder with their name or group, role, the project's impact on them and their influence, each from 1 to 5, where they stand now and where the project needs them (opposed, doubtful, neutral, supportive or champion), and how the team will bring them along. StatLab works out each row's **priority**, impact times influence, and the **steps to move** from where they stand to where they are needed; rows with steps to move are the ones to act on. It draws the stakeholders on a grid of impact against influence, split into four corners: manage closely, keep satisfied, keep informed and monitor. In the example below, "high" influence is 5 and "medium" 3, "Leading" is champion and "Against" opposed. The analysis belongs to the Define phase; keep it in the workspace and update it before each tollgate review. Some teams keep it out of the storyboard report shown to a wide audience, since it records frank judgments about people.

## Example: changing how hoses are leak-tested

The crimping project from the [charter](learn:project-charter) example will move the leak test from the end of the line to right after crimping, and change the test pressure method. The team lists:

| Stakeholder | Influence | Support today | Needed | Concern | Plan |
| --- | --- | --- | --- | --- | --- |
| Plant manager (sponsor) | High | Leading | Leading | Results by April | Monthly update at the tollgate |
| Quality manager | High | Neutral | Supportive | The customer must approve a test change | Prepare the change request with her; she presents it to the customer |
| Line 4 supervisor | Medium | Against | Supportive | Losing output during the trial | Run the trial on the slow shift; show output every day |
| Crimping operators | Medium | Neutral | Supportive | More work at their station | Involve two operators in designing the new station |
| Maintenance | Medium | Neutral | Neutral | Another machine to look after | Include the tester in the existing maintenance plan |
| Customer's quality engineer | High | Neutral | Supportive | Any change to an approved process | Share the data and the validation plan early |

The analysis shows the real risk: two high-influence stakeholders (the quality manager and the customer's engineer) are neutral today, and the change needs both. The team moves the customer change request to the start of the plan rather than the end.

## Common mistakes

- **Listing only managers.** Operators who are against a change can make it fail quietly.
- **Treating "neutral" as fine.** A neutral stakeholder with high influence needs a plan if the project needs their support.
- **Doing it once.** Support moves; revisit it at each tollgate.
- **No owner for each action.** A plan to "talk to maintenance" with no name next to it does not happen.
- **Sharing it carelessly.** Write judgments you would be comfortable having the person read, or keep the analysis within the core team.

## Quick check

1. *Which stakeholders need a plan?* Those whose current support is below the support the project needs, starting with the most influential.
2. *Does everyone need to support the project actively?* No. Some only need to be informed or to stop resisting.
3. *Where can you start the list?* From the SIPOC: suppliers, customers and the people in the process.

## Frequently asked questions

### What is the difference between a stakeholder analysis and a RACI chart?

The stakeholder analysis is about support: who can help or block, and how to bring them along. The [RACI chart](learn:raci-chart) is about roles: who does each task, who approves it and who is consulted or informed.

### Should the stakeholder analysis be shared with the sponsor?

Usually yes, since the sponsor can often reach the stakeholders the team cannot. Keep the wording factual.

### What if a key stakeholder stays against the project?

Ask why, with data and in person. If the concern is valid, change the plan. If the project still needs them, raise it with the sponsor before the next tollgate.
