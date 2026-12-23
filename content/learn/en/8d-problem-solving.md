---
title: 8D problem solving explained: the disciplines D0 to D8
description: What the 8D method is, what happens in each discipline from D0 to D8, how containment differs from corrective action, and a worked complaint example.
slug: 8d-problem-solving
category: improvement
tools:
related: root-cause-analysis-tools, five-whys, fmea-explained, control-plan, dmaic-explained, pdca-cycle
updated: 2026-12-23
---

**8D (eight disciplines) is a team method for solving a specific problem, usually a customer complaint, in a fixed order: protect the customer first, then find and prove the root cause, fix it permanently, and stop it from happening again anywhere else.** The steps run from D0, planning, to D8, closing and recognizing the team. Its strength is that it separates quick containment, which stops the bleeding, from permanent corrective action, which removes the cause, and that it asks two questions about the cause: why the problem happened, and why it was not caught. The result is documented in an 8D report, which many customers require from their suppliers.

## In plain words

When a customer finds a bad part, two things must happen: stop more bad parts from reaching them now, and find out why it happened so it never happens again. 8D is a list of eight steps that a small team works through in order to do both. First the team protects the customer, for example by sorting the stock. Then it finds the real cause and proves it, by making the problem come and go on purpose. Then it fixes the cause for good, checks that the fix worked, and closes the same weakness on other machines and products. It also asks a question many teams forget: why did our own checks not catch the problem?

## The disciplines at a glance

| Discipline | Purpose | Typical output |
| --- | --- | --- |
| D0: Plan | Decide whether an 8D is needed and take emergency action | Emergency response, decision to start |
| D1: Team | Form a small cross-functional team with a leader and a sponsor | Team list with roles |
| D2: Describe the problem | State the problem precisely, with data | Problem statement, is/is not table |
| D3: Interim containment | Protect the customer while the cause is found | Containment actions, verified |
| D4: Root cause | Find and verify the root cause and the escape point | Verified occurrence and escape causes |
| D5: Permanent corrective actions | Choose and prove the corrections | Actions verified to work |
| D6: Implement and validate | Put the corrections in place and confirm the results | Data showing the problem is gone; containment removed |
| D7: Prevent recurrence | Change the systems that allowed the problem | Updated FMEA, control plan, standards; read-across |
| D8: Close and recognize | Close the 8D and recognize the team | Final report, lessons learned |

The method was popularized by the automotive industry in the late 1980s, and the D0 step was added later. It is now used in many industries for supplier and customer complaints.

## The disciplines one by one

### D0: Plan and react

Before forming a team, decide whether the problem calls for an 8D: is it serious, recurring or requested by the customer, and is the cause unknown? If the customer is at risk right now, take emergency action at once, such as stopping shipments. Emergency actions are not a solution; they buy time.

### D1: Form the team

Choose four to eight people with the knowledge the problem needs: process, product, quality, and often the operators and the supplier. Name a leader who runs the 8D and a sponsor (often called the champion) who removes obstacles and approves the actions.

### D2: Describe the problem

Write the problem in terms of the customer's experience and the data: what, where, when, how many, and how it was found. The **is/is not** method sharpens the description by stating what is affected and what could be but is not: which part numbers, lines, cavities, shifts, dates and failure locations. The "is not" side is what narrows the search, because the cause must explain both sides.

### D3: Interim containment

Containment protects the customer while the cause is still unknown. Typical actions are sorting stock at the customer, in transit and in the warehouse, adding 100% inspection, or switching to a different tool or supplier. **Verify that containment works**: record how many parts were checked and how many were bad, and check that no further defects reach the customer.

### D4: Root cause and escape point

This is the core of the 8D, and it has two parts:

- **Occurrence cause.** Why did the defect happen? Use [root cause analysis tools](learn:root-cause-analysis-tools) such as a [cause-and-effect diagram](learn:cause-and-effect-diagram), [5 Whys](learn:five-whys), a [Pareto chart](learn:pareto-chart) and comparisons of good and bad parts.
- **Escape point.** Why did the controls not detect it? Find the earliest point in the process where the defect should have been caught, and why it was not.

A cause is only a root cause when it is **verified**: the team can turn the problem on and off by changing the cause, or the data leave no reasonable alternative. A cause agreed on in a meeting is a hypothesis.

### D5: Choose and verify permanent corrective actions

For each verified cause, choose the action that removes it, for both the occurrence and the escape. Verify the action before full implementation, with a trial and data, and check that it does not create a new problem.

### D6: Implement and validate

Put the actions in place in production, then validate them with production data over enough time and volume. Once the data show the problem is gone, remove the interim containment. Removing containment without data is a common way for a problem to come back.

### D7: Prevent recurrence

Ask what allowed the problem to exist and fix the system: update the [FMEA](learn:fmea-explained) with the cause and the controls, update the [control plan](learn:control-plan) and work instructions, change the maintenance or design standards, and apply the lessons to similar products, processes and plants (often called read-across or horizontal deployment).

### D8: Close and recognize

Review the 8D with the sponsor, confirm every action is complete and effective, file the lessons learned, and recognize the team's work.

## Example: cracked housings from a four-cavity mold

A molder supplies plastic housings to an appliance maker. The customer reports housings cracking at the screw boss when they are assembled.

**D0 and D1.** The molder stops shipments from finished stock and forms a team: a process engineer (leader), the mold maintenance technician, a quality engineer, a molding supervisor and the plant manager as sponsor.

**D2.** The is/is not analysis shows that the cracks appear at one screw boss, only after screw insertion, on parts molded in the last three weeks, and not on other part numbers made on the same press. The cavity number molded into each part makes it possible to trace every crack to its cavity.

**D3.** The team sorts all stock at the customer and in the warehouse with a screw insertion test. Of **6,400** housings, **52** crack, a rate of 52 / 6,400 = **0.81%**. Sorted parts are marked, and every shipment carries a sort certificate until the 8D is closed.

**D4.** The cracks by cavity tell most of the story:

```chart
{"type": "bar", "title": "Cracked housings by mold cavity, 6,400 parts sorted", "categories": ["Cavity 1", "Cavity 2", "Cavity 3", "Cavity 4"], "values": [2, 3, 44, 3], "xLabel": "Cavity", "yLabel": "Cracked housings"}
```

Each cavity made about 1,600 of the parts, so with no cavity effect each would show about 13 cracks. Cavity 3 has 44, a rate of 2.75%, against 0.17% for the other three combined. A [chi-square goodness-of-fit test](learn:chi-square-goodness-of-fit-test) against equal shares gives χ² = 98.6 with 3 degrees of freedom, p < 0.001: the difference is not chance.

The team asks [why](learn:five-whys) cavity 3 differs. Its cooling circuit has a lower water flow than the others; the line is partly blocked by scale, so the part is hotter at ejection, and the ejector pin under the screw boss deforms the boss and leaves residual stress that cracks under the screw. All four circuits have some scale, and cavity 3's is the worst. The team verifies the cause by turning it on and off: after the circuit is cleaned, cavity 3 parts pass the screw test; parts molded with the flow restricted again on purpose crack.

The escape point: final inspection was visual, and the crack only appears when a screw is driven, so the plant had no check that could find it.

**D5 and D6.** For the occurrence: clean all cooling circuits, add a flow meter with an alarm on each circuit, and treat the cooling water. For the escape: a screw insertion test on one part per cavity every two hours. In the next **12,000** housings, **none** crack. Zero failures do not prove a zero rate, but they put an upper bound on it:

```formula
Upper 95% bound = 1 − 0.05^(1/12,000) = 0.025%
```

That is about 3 / 12,000, the "rule of three" for zero failures, and far below the 0.81% found in the sort. If the rate were still 0.81%, the chance of seeing no cracks in 12,000 parts would be practically zero. The team removes the sorting.

**D7.** The PFMEA gains a cause line for blocked cooling, with the flow alarm as prevention and the screw test as detection; the control plan adds both checks; the maintenance standard adds descaling of cooling lines; and the flow meters are fitted to the plant's other multi-cavity molds.

**D8.** The sponsor reviews the report with the customer, the team presents the results to the plant, and the 8D is closed.

## 8D compared with DMAIC and PDCA

| | 8D | [DMAIC](learn:dmaic-explained) | [PDCA](learn:pdca-cycle) |
| --- | --- | --- | --- |
| Starts from | A specific problem or complaint | A chronic performance gap | An idea or opportunity |
| Containment | Built in (D3) | Not a formal step | Not a formal step |
| Escape analysis | Built in (D4) | Not a formal step | No |
| Typical length | Days to weeks | Months | Days to weeks |
| Output | 8D report to the customer | Project with tollgates | One-page cycle |

When the 8D team cannot find the root cause with the usual tools, because the problem is driven by variation rather than a single event, a [DMAIC](learn:dmaic-explained) project or a [dominant-cause search](learn:dominant-cause-search-explained) is the next step.

## In the project workspace

Choose **Project › New workspace…** and the **8D problem solving** roadmap to run an 8D in StatLab. The workspace holds one phase per discipline, from D0 to D8, each with its checklist and the tools it usually needs: containment actions in D0 and D3; the [charter](learn:project-charter) and a [RACI chart](learn:raci-chart) in D1; a [5 Whys](learn:five-whys) and a Pareto chart to describe the problem in D2; the [fishbone](learn:cause-and-effect-diagram) and 5 Whys, with a 2-sample t or a cross tabulation to check the causes, in D4; the process FMEA and a Pugh matrix to choose the corrective actions in D5; the pilot plan, the control plan and a P chart in D6; standard work and lessons learned in D7; and the handoff in D8. **Project › Tollgate review…** closes each discipline with who approved it and when, and **Project › Storyboard report…** gives the customer a report in the order an 8D is read.

## Common mistakes

- **Containment counted as the fix.** Sorting protects the customer; it does not remove the cause.
- **"Operator error" as the root cause.** Ask why the process allowed the error, and look for an error-proofing action.
- **Skipping the escape point.** Without it, the next defect of the same kind will also reach the customer.
- **Unverified causes.** A plausible cause that the team cannot turn on and off may be the wrong one.
- **No read-across.** The same weakness often exists on the next mold, line or plant.

## Frequently asked questions

### What does 8D stand for?

Eight disciplines: the eight steps D1 to D8. D0, planning and emergency response, was added later, so many 8D forms have nine sections.

### How long should an 8D take?

Containment usually starts within a day or two. Root cause and corrective actions usually take a few weeks, and validation takes as long as the data need. Many customers set their own deadlines for each step.

### What is the difference between containment and corrective action?

Containment (D3) protects the customer from defects that already exist or might be made before the fix, for example by sorting. Corrective action (D5 and D6) removes the cause so that the defect stops being made. Containment is removed only after the corrective action is validated.

### Is 8D the same as root cause analysis?

Root cause analysis is one discipline inside 8D (D4). The 8D method wraps it with the team, the problem description, containment, corrective action, validation and prevention.
