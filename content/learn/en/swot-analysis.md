---
title: SWOT analysis: strengths, weaknesses, opportunities, threats
description: How a SWOT analysis sorts internal strengths and weaknesses and external opportunities and threats, and how to turn it into strategies, with a worked example from a coating plant.
slug: swot-analysis
category: improvement
tools: project.decisions.swot
related: impact-effort-matrix, pugh-matrix, sipoc-diagram, dmaic-explained, pdca-cycle
updated: 2026-12-23
---

**A SWOT analysis lists an organization's or a project's Strengths and Weaknesses (inside, under its control) and the Opportunities and Threats around it (outside, beyond its control), in a two-by-two grid.** It is a planning tool for decisions bigger than a single process fix: whether to bring work in-house, enter a market, invest in a line or launch a project. Its value comes from the second step, which most teams skip: pairing the four lists to form strategies.

## In plain words

Before a big decision, it helps to take stock honestly. A SWOT puts four lists on one page: what we do well, what we do badly, what chances are opening up around us, and what dangers are coming. The first two are about ourselves and are ours to change; the last two are about the world outside, which we cannot change but can prepare for. The useful part comes next: pairing the lists, such as using a strength to grab a chance, or fixing a weakness before a danger arrives. It is like a sports team studying itself and its next opponent before choosing how to play.

## When to use it

- **Before a strategic or investment decision**, such as making a part in-house instead of buying it.
- **When choosing projects**, to tie improvement work to what the business faces.
- **At the start of a kaizen event or an A3**, to frame the situation.
- **Not for root causes.** SWOT describes a situation; it does not find why a defect happens. Use a [cause-and-effect diagram](learn:cause-and-effect-diagram) or [5 Whys](learn:five-whys) for that.

## How it works

1. **State the decision or objective** the analysis serves. A SWOT without a question collects everything and helps nothing.
2. **Strengths:** internal advantages that matter for the objective: skills, equipment, data, relationships, costs.
3. **Weaknesses:** internal gaps for the same objective.
4. **Opportunities:** external conditions you could use: customer demand, new technology, a competitor's exit, regulations that favor you.
5. **Threats:** external conditions that could hurt: new rules, rising prices, a customer moving production, a new competitor.
6. **Pair them into strategies** (sometimes called a TOWS matrix):

| | Opportunities | Threats |
| --- | --- | --- |
| **Strengths** | Use a strength to seize an opportunity | Use a strength to blunt a threat |
| **Weaknesses** | Fix a weakness to seize an opportunity | Shrink a weakness that a threat would exploit |

7. **Choose two or three strategies**, each with an owner and a next step.

## How to do it in StatLab

Open the project workspace and choose **Project › Decisions › SWOT**. Write what is assessed, then the items of each of the four lists, each with its evidence or notes. StatLab draws the four quadrants with your items, and the strategies table holds each pairing: whether it is SO, WO, ST or WT, the strategy, the items it builds on (as S1 and O2) and its owner. The SWOT can sit in the Define phase of a project or in the Plan step of an A3 or PDCA roadmap.

## Example: bringing powder coating in-house

A maker of steel shelving sends its parts to an outside coater. Delivery from the coater takes 6 working days, and 3% of parts come back damaged. The plant manager asks whether to install a coating line of its own. The team's SWOT:

| Strengths | Weaknesses |
| --- | --- |
| Floor space free since a press line moved | No one in the plant has run a coating line |
| Strong maintenance team | Capital budget for this year mostly committed |
| Good data on part volumes and colors | Wastewater permit would need to change |

| Opportunities | Threats |
| --- | --- |
| Customers ask for 5-day delivery, which outside coating makes hard | The coater may raise prices 8% next year |
| Low-cure powders cut oven energy | Gas prices are volatile |
| A nearby coater is closing and its staff are looking for work | Stricter rules on air emissions are expected |

Strategies the team draws from the pairs:

- **Strength and opportunity:** use the free floor space and the volume data to size a line that meets 5-day delivery.
- **Weakness and opportunity:** hire two experienced coaters from the closing shop to cover the lack of know-how.
- **Strength and threat:** have maintenance specify low-cure powders and an efficient oven to soften the gas price risk.
- **Weakness and threat:** start the permit change now, covering both wastewater and the expected air rules, so the line is not stopped by paperwork.

## How to read the results

### In plain words

The plant has room and skilled maintenance people, and customers want faster delivery than the outside coater can give, so a coating line of its own makes sense. Its weak points, no coating know-how and a tight budget this year, can be handled: hire experienced people from the shop that is closing, and plan the spending for next year. The dangers outside, energy prices and new emission rules, call for an efficient oven and an early start on the permits. The next step is a costed proposal that compares buying coating with making it.

### The details

- **Balance of the lists.** Each quadrant has three items, enough to be honest without turning into a wish list. Items were kept only if they bear on the decision.
- **Facts versus opinions.** "Customers ask for 5-day delivery" came from twelve customer requests last quarter; "gas prices are volatile" from the purchasing department's records. Tie each item to evidence where you can.
- **From strategies to numbers.** The SWOT says the idea is worth costing, not that it pays. The next tools are a cost and benefit estimate, perhaps with a [Monte Carlo simulation](learn:monte-carlo-simulation) of energy prices and volumes, and an [impact vs. effort matrix](learn:impact-effort-matrix) for the preparatory steps.

## Common mistakes

- **No objective.** A general SWOT of "the plant" lists everything and decides nothing.
- **Mixing inside and outside.** "The coater may raise prices" is a threat, not a weakness; you cannot change it, only prepare.
- **Vague items.** "Good people" says little; "maintenance team rebuilt two ovens last year" says something.
- **Stopping at the four lists.** The strategies are the point.
- **Wishful strengths.** Ask an outsider whether each strength is real.

## Check yourself

1. Is "our operators lack training on the new line" a weakness or a threat? *A weakness: it is inside the plant and within its control.*
2. What is a TOWS matrix? *The pairing of the four lists into strategies, such as using a strength to seize an opportunity.*
3. Does a SWOT tell you whether the investment pays? *No. It frames the decision; a cost and benefit estimate answers that.*

## Frequently asked questions

### How long should each list be?

Three to six items usually. Longer lists hide the few items that matter.

### Can a SWOT be used for a single improvement project?

Yes, for the project's context: what the team can count on, what it lacks, and what outside changes could help or hurt it.

### Who should take part?

People who know the inside (production, maintenance, finance) and people who know the outside (sales, purchasing, customers' feedback).

### How often should it be updated?

When the decision is revisited or the situation changes, such as a new competitor or a lost customer. A SWOT is a snapshot.
