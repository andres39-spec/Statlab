---
title: Kano model: must-be, performance and delighter features
description: How the Kano model sorts customer needs into must-be, performance, attractive and indifferent features from a paired survey, with a worked example of 50 customers and four features.
slug: kano-model
category: improvement
tools: project.decisions.kano
related: house-of-quality, sipoc-diagram, dmaic-explained, pugh-matrix, tally
updated: 2026-12-23
---

**The Kano model sorts product or service features by how customer satisfaction responds to them.** Noriaki Kano and his colleagues described it in 1984. **Must-be** features cause dissatisfaction when missing but no delight when present; **one-dimensional** (performance) features satisfy more the better they are; **attractive** features (delighters) please when present and are not missed when absent; **indifferent** features make no difference. A short paired survey asks customers how they would feel with and without each feature, and their answers place each feature in a category.

## In plain words

Not every feature of a product matters in the same way. Brakes that work are taken for granted: nobody praises them, but everyone is angry if they fail. Fuel economy pleases more the better it gets. A heated steering wheel surprises and delights, but nobody misses it if it is not there. The Kano model asks customers two short questions about each feature, how would you feel if it were there and how would you feel if it were not, and the pattern of answers tells you which kind of feature it is. That tells a team what must never be missing, where to compete, and where a small touch can stand out.

## When to use it

- **Planning a new product or service**, or the next version of one, in DMADV or the Define phase of a project.
- **Before a [house of quality](learn:house-of-quality)**, to decide which customer needs carry the most weight.
- **When a team argues about which features matter**, to replace opinion with customers' answers.
- **Repeat it every few years**: delighters become performance features and then must-be features as customers get used to them.

## How it works

1. **List the features** to study, each described in the customer's words.
2. **Ask a pair of questions for each feature.** The functional question: "If the product has this feature, how do you feel?" The dysfunctional question: "If the product does not have it, how do you feel?" Each is answered on the same five-point scale: I would like it, I expect it, I don't mind, I can live with it, I would dislike it.
3. **Classify each customer's pair of answers.** The logic, in short:
   - Likes it present and dislikes it absent: **one-dimensional**.
   - Likes it present and is neutral or tolerant when absent: **attractive**.
   - Is neutral or expects it when present and dislikes it absent: **must-be**.
   - Neutral both ways, or nearly so: **indifferent**.
   - Dislikes it present and likes it absent: **reverse** (the customer would rather not have it).
   - Likes it both present and absent, or dislikes both: **questionable** (the question was misread).
4. **Count the categories** for each feature over all respondents. The most frequent one is the feature's category.
5. **Work out the satisfaction coefficients** (Berger and colleagues, 1993) to see how strongly each feature pushes satisfaction up or down:

```formula
better = (A + O) / (A + O + M + I)
worse = −(O + M) / (A + O + M + I)
```

where A, O, M and I are the counts of attractive, one-dimensional, must-be and indifferent answers. Better runs from 0 to 1 (how much having it raises satisfaction); worse from 0 to −1 (how much lacking it lowers satisfaction).

## How to do it in StatLab

Open the project workspace and choose **Project › Decisions › Kano analysis**. List the features in the first table. Then add the survey in the second table, one row for each respondent and feature, with the answer to the functional question (**If it has the feature**) and to the dysfunctional one (**If it lacks the feature**), each on the tool's five answers: I would like it, I expect it, I don't mind, I can live with it, I would dislike it. StatLab classifies each answer by the logic above, counts each feature's answers in each category, matching the feature's name in any case, and gives the feature's **category**, the most frequent one (a tie goes to must-be, then one-dimensional, attractive, indifferent, reverse and questionable), with its **better** and **worse** coefficients. When a feature has no survey yet, choosing its own pair of answers in the features table gives its category from that pair alone. The drawing shows, for each feature, a bar for the number of answers in each category, so the main category stands out. The tool belongs to the Define phase of a design roadmap, next to the voice of the customer.

## Example: features of a bench grinder

A maker of bench grinders surveys 50 workshop customers about four features, 200 rows of answers in the tool. The counts StatLab gives, after classifying each customer's pair of answers:

| Feature | Attractive | One-dimensional | Must-be | Indifferent | Reverse | Category | Better | Worse |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Eye shield that meets the safety rules | 2 | 6 | 38 | 4 | 0 | Must-be | 0.16 | −0.88 |
| Low vibration | 8 | 30 | 7 | 5 | 0 | One-dimensional | 0.76 | −0.74 |
| LED work light | 27 | 6 | 2 | 15 | 0 | Attractive | 0.66 | −0.16 |
| Wireless usage log | 6 | 2 | 1 | 38 | 3 | Indifferent | 0.17 | −0.06 |

```formula
eye shield: better = (2 + 6) / 50 = 0.16, worse = −(6 + 38) / 50 = −0.88
low vibration: better = (8 + 30) / 50 = 0.76, worse = −(30 + 7) / 50 = −0.74
work light: better = (27 + 6) / 50 = 0.66, worse = −(6 + 2) / 50 = −0.16
usage log: better = (6 + 2) / 47 = 0.17, worse = −(2 + 1) / 47 = −0.06
```

The usage log's coefficients use 47, not 50, because the three reverse answers are left out.

## How to read the results

### In plain words

The eye shield is a must: almost no one is pleased by it, but nearly nine in ten customers would be unhappy without it, so it must never be missing or weak. Low vibration is where the grinder competes: the smoother it runs, the happier customers are. The work light is a pleasant surprise that two in three customers would welcome, for little cost. The usage log leaves most customers cold, and a few would rather not have it, so it is not worth the money for now.

### The details

- **Categories.** Each feature's most frequent category is clear here (38, 30, 27 and 38 of 50). When two categories are close, report both; the feature may be moving from one to the other, or two customer groups may want different things.
- **Coefficients.** The eye shield's worse of −0.88 is the largest in size: failing on it costs the most satisfaction. Low vibration is strong both ways (0.76 and −0.74), the mark of a performance feature.
- **Reverse answers.** Three customers dislike the usage log; if they form a group, such as shops that do not want tracking, offer it as an option rather than as standard.
- **Use in design.** Must-be features set minimum requirements; one-dimensional features get targets and weights in a [house of quality](learn:house-of-quality); attractive features are chosen by cost.

## Common mistakes

- **Asking only one question.** "Do you want this feature?" cannot tell a must-be from a delighter. Both questions are needed.
- **Features described in engineering terms.** Customers answer about what they understand: "low vibration", not "dynamic balance grade".
- **Averaging different customer groups.** A feature can be a delighter for hobbyists and indifferent for factories; split the counts by group.
- **Treating the result as permanent.** Delighters fade into expectations over a few years.

## Check yourself

1. A feature that no one praises but everyone misses is which kind? *Must-be.*
2. Why are reverse answers left out of the coefficients? *Because those customers would rather not have the feature; they belong to neither side of the satisfaction scale.*
3. Which feature should get a performance target in the design? *Low vibration, the one-dimensional feature.*

## Frequently asked questions

### How many customers should I survey?

Twenty to thirty per customer group usually shows the main category clearly; more when categories are close or when you want to compare groups.

### What is a questionable answer?

A pair of answers that contradict each other, such as liking the feature both with and without it. A high share of questionable answers means the question was unclear.

### Is the Kano model only for products?

No. It works for services and internal processes: what a customer expects from delivery, an invoice or a help desk.

### How does Kano feed the house of quality?

The categories and coefficients help set the importance of each customer need. Must-be needs get a firm requirement; one-dimensional needs get the highest weights; attractive needs a lighter weight.
