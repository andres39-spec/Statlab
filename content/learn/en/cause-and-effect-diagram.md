---
title: Fishbone diagram: how to make a cause-and-effect diagram
description: How to build a fishbone (Ishikawa) diagram with the 6M categories, write a useful effect statement, and turn the brainstorm into causes you can check with data.
slug: cause-and-effect-diagram
category: quality-tools
tools: stat.quality.cause-effect, project.ideas.fishbone
related: five-whys, root-cause-analysis-tools, pareto-chart, fmea-explained, dominant-cause-search-explained, 8d-problem-solving
updated: 2026-12-23
---

A **cause-and-effect diagram**, also called a fishbone or Ishikawa diagram, lays out the possible causes of a problem in an orderly way. The problem (the effect) sits at the head of the fish. The main categories of causes form the bones, and specific causes branch off them. Kaoru Ishikawa made the diagram popular in Japanese industry. It organizes what a team knows and suspects; it does not prove anything, so the causes it lists must still be checked with data.

## In plain words

When a problem has many possible causes, a team can easily talk in circles. A cause-and-effect diagram, also called a fishbone, writes the problem at the head of a fish and sorts every suspected cause onto its bones: people, machines, methods, materials, measurement and environment. It puts what the team knows and suspects into one picture, so nothing is forgotten. It proves nothing on its own: each suspected cause still has to be checked with data.

## When to use it

- A [Pareto chart](learn:pareto-chart) has picked the problem and you need to list what could cause it.
- You are starting the Analyze phase of a DMAIC project, or step D4 of an [8D report](learn:8d-problem-solving).
- A team keeps jumping to one favorite explanation, and you want everyone to see the full range of possibilities.
- You need to plan what data to collect: each cause on the diagram suggests a check.

## How it works

1. **Write the effect as a specific, measurable statement.** "Bad castings" invites vague answers. "Gas porosity found by X-ray in 6.2% of pump housings in May" tells everyone what, where, how much and when.
2. **Choose the main categories.** The classic set for manufacturing is the **6M**: Man (people), Machine, Method, Material, Measurement and Mother Nature (environment). You can use the steps of the process instead, or categories that suit an office process. StatLab's diagram starts with the 6M in plain words (Personnel, Machines, Materials, Methods, Measurements and Environment), and you can rename them, add branches or remove them.
3. **Brainstorm causes under each category.** For each cause, ask "why would this happen?" and add the answer as a smaller branch. Two or three levels are usually enough.
4. **Mark the suspects.** Circle the causes that have evidence behind them or that the team agrees are likely. Write next to each one how you could check it.
5. **Verify with data.** Check the circled causes one by one, with a stratified count, a [concentration chart](learn:concentration-chart), a [multi-vari chart](learn:multi-vari-chart) or a test. Cross off causes the data rule out.

## Example

A die-casting cell makes aluminum pump housings. X-ray inspection rejected 6.2% of the housings in May for gas porosity, against 1.5% the year before. The team builds a fishbone diagram for the effect **"Gas porosity found by X-ray in 6.2% of pump housings, May"**:

- **People**
  - Dross is skimmed from the ladle inconsistently
  - Night-shift operators were not trained on the degassing procedure
- **Machine**
  - Vacuum valve on the die partly blocked
  - Shot sleeve filled too little, trapping air
  - Water leaking from a die cooling channel
- **Method**
  - Degassing time cut short when the furnace is busy
  - Amount of die spray set by eye
  - Holding time of the melt in the furnace not controlled
- **Material**
  - Share of returned scrap in the melt above 40%
  - Die-release agent mixed with too much water
- **Measurement**
  - Inspectors read the X-ray acceptance level differently
  - Melt density test done only once per shift
- **Mother Nature**
  - Humid summer air raises hydrogen pick-up in the melt
  - Die still cold in the first hour after start-up

The team circles three suspects that the existing records can check quickly: the cold die at start-up, the humidity, and the degassing time. The X-ray log already records the time of each shot, so the first check takes an afternoon:

| Period | X-rayed | Rejected | Reject rate |
| --- | --- | --- | --- |
| First hour after start-up | 310 | 41 | 13.2% |
| Rest of the shift | 2,740 | 148 | 5.4% |
| Total | 3,050 | 189 | 6.2% |

The reject rate in the first hour is more than twice the rate in the rest of the shift, and a [2-proportions test](learn:two-proportions-test) says a gap this large is very unlikely by chance (p < 0.001). The cold-die branch stays on the list. But 148 rejects come from the rest of the shift, so it cannot be the whole story; the team keeps checking the other circled causes.

## How to read the results

### In plain words

The diagram is a list of suspects, not a verdict. The team picked three suspects it could check quickly, and the records backed one of them: housings cast in the first hour after start-up, while the die is still cold, were rejected at 13.2%, more than twice the 5.4% of the rest of the shift, a gap far too large to be luck. But most rejects still came later in the shift, so the cold die is only part of the story, and the team keeps checking the other suspects.

### The details

- **The diagram is a list of hypotheses.** Every branch is a claim that still needs evidence. A cause is confirmed only when data show the effect changes with it.
- **Look at where the causes pile up.** A crowded bone shows where the team's knowledge or worry is concentrated. An empty bone may mean nobody on the team knows that area; invite someone who does.
- **Prefer causes you can measure.** "Operator care" is hard to test. "Degassing time" can be logged and compared between good and bad periods.
- **Keep the diagram alive.** Cross off causes the data rule out and add new ones as you learn. The final diagram, with its verified causes, is a useful record for the next team.

## In the project workspace

Besides the diagram under **Stat › Quality Tools**, a project workspace has its own fishbone: **Project › Ideas and Causes › Fishbone…**. Write the **effect**, then one row per **cause** with its **category** (one of the six categories above or one of your own; each becomes a branch) and, if you like, notes on how to check it. StatLab counts the causes and the categories and draws the fishbone, a branch for each category. The project's fishbone feeds the next tools: a new [cause-and-effect matrix](learn:cause-and-effect-matrix) starts with every cause on the project's fishbones as an input, its category as the step, so the team can score and rank them; the matrix's top-scoring inputs then start the process FMEA, and the FMEA's causes start the control plan. The fishbone sits in the Analyze phase of DMAIC, D4 of an 8D, the root cause phase of an A3 and the Plan step of PDCA.

## Common mistakes

- **A vague effect.** If the head of the fish says "quality problems", the bones fill up with everything the team has ever complained about.
- **Treating votes as proof.** Ranking causes by vote helps decide what to check first, but the most popular cause is often not the real one.
- **Blaming people.** "Operator error" usually hides a method, a fixture or a training gap. Ask why the error is possible.
- **Stopping at the diagram.** A finished fishbone with no data collection plan rarely changes anything. Each circled cause needs a check, an owner and a date.
- **Using it for every problem.** For a chronic problem with many possible causes and lots of production data, it can be faster to let the parts point to the cause with a [dominant-cause search](learn:dominant-cause-search-explained).

## Frequently asked questions

### What are the 6Ms of a fishbone diagram?

Man (people), Machine, Method, Material, Measurement and Mother Nature (environment). Some teams use fewer (4M) or add Management or Money. The categories are only prompts; use the ones that help your team think of causes.

### What is the difference between a fishbone diagram and the 5 Whys?

A fishbone diagram spreads out wide: it lists many possible causes across categories. The [5 Whys](learn:five-whys) digs deep along one chain of cause and effect. They work well together: pick a confirmed cause from the fishbone and ask why it happens until you reach something you can fix.

### How many causes should a fishbone diagram have?

There is no set number. Fifteen to thirty is typical for a team session. What matters is that the causes are specific enough to check.

### What comes after the fishbone diagram?

Prioritize and verify. A cause-and-effect matrix can score the causes against the outputs that matter, and an [FMEA](learn:fmea-explained) can rate the risks. Then collect data on the top suspects and test them.
