---
title: SIPOC diagram: what it is and how to make one
description: What a SIPOC diagram shows, how to build one step by step, a complete example for a powder coating line, and how it sets the scope of a DMAIC project.
slug: sipoc-diagram
category: improvement
tools: project.define.sipoc
related: dmaic-explained, six-sigma-explained, control-plan, pareto-chart, fmea-explained
updated: 2026-12-23
---

**A SIPOC diagram is a one-page, high-level description of a process in five columns: Suppliers, Inputs, Process, Outputs and Customers.** It shows where the process starts and ends, what goes in, what comes out, and who depends on it, in four to seven main steps. Teams make one at the start of an improvement project, usually in the Define phase of [DMAIC](learn:dmaic-explained), to agree on scope before anyone collects data. It takes an hour and prevents weeks of working on the wrong part of the process.

## In plain words

Before a team improves a process, everyone should agree on what the process is: where it starts, where it ends, what goes in, what comes out and who depends on it. A SIPOC diagram answers that on one page, in five columns, Suppliers, Inputs, Process, Outputs and Customers, with the process itself in four to seven big steps. It is like agreeing on the map before a road trip; an hour spent on it can save weeks spent fixing the wrong part of the process.

## What each column means

| Column | Question | Examples |
| --- | --- | --- |
| **S**uppliers | Who provides the inputs? | Other departments, outside suppliers, maintenance, IT |
| **I**nputs | What goes into the process? | Materials, parts, information, settings, equipment, instructions |
| **P**rocess | What are the main steps? | Four to seven steps, each a verb and a noun: "cure parts", "inspect coating" |
| **O**utputs | What does the process produce? | Products, services, documents, data, and also scrap and waste |
| **C**ustomers | Who receives the outputs? | The next department, the end customer, shipping, regulators |

Many teams add a sixth column, **Requirements**, next to the outputs: what each customer needs from each output, in measurable terms. These become the critical-to-quality (CTQ) characteristics of the project.

The order of the letters is not the order in which you fill the columns. Most teams start in the middle with the process, then work outward to outputs and customers, and finish with inputs and suppliers. Some call this order COPIS, to stress starting from the customer.

## How to make one

1. **Name the process** with a verb and an object: "powder coat brackets", not "paint line".
2. **Set the start and end points.** "Starts when stamped brackets arrive at the hanging station; ends when packed pallets go to the warehouse." This is the most important decision on the page, because it sets the project's scope.
3. **List four to seven main steps** between start and end. Stay at a high level: the detailed process map comes later, in the Measure phase.
4. **List the outputs** of the process, including the unwanted ones such as scrap, rework and waste.
5. **List the customers** of each output, internal and external.
6. **Write the requirements** each customer has for each output, in measurable terms where possible.
7. **List the inputs** each step needs.
8. **List the suppliers** of each input.
9. **Check it with people who work in the process.** A SIPOC drawn in a meeting room often misses an input that operators deal with every day.

## Example: a powder coating line

A plant powder coats steel brackets that go to an internal assembly line and to an appliance maker. Complaints have been rising, and a Green Belt is asked to lead a project. The team's SIPOC:

| Suppliers | Inputs | Process | Outputs | Customers |
| --- | --- | --- | --- | --- |
| Stamping department | Stamped brackets | 1. Hang brackets on racks | Coated brackets | Internal assembly line |
| Powder supplier | Polyester powder, black | 2. Pretreat (wash, convert, rinse, dry) | Packed pallets | Appliance maker |
| Chemical supplier | Pretreatment chemicals | 3. Apply powder in the spray booth | Inspection records | Shipping |
| Maintenance | Racks, spray guns, oven | 4. Cure in the oven | Scrap and rework | Quality department |
| Engineering | Oven profile, gun settings, work instructions | 5. Cool, unload and inspect | Rinse water | Wastewater treatment |
| Utilities | Gas, compressed air, water | 6. Pack | | |

The requirements the team writes for the main outputs:

- **Coated brackets:** film thickness 60 to 90 µm, color matches the master sample, adhesion passes the cross-cut test, no scratches on visible faces.
- **Packed pallets:** delivered within two working days of stamping, packed so that parts do not touch.
- **Rinse water:** within the discharge permit.

The start point (brackets arrive at hanging) and end point (pallets leave for the warehouse) make it clear that stamping defects and transport damage after the warehouse are out of scope.

## Use data to choose the focus

A SIPOC lists everything; a project cannot fix everything at once. The team sorts the last six months of customer complaints by type:

```chart
{"type": "pareto", "title": "Customer complaints by type, last six months", "categories": ["Thin coating or poor coverage", "Scratches from packing", "Late delivery", "Color mismatch", "Poor adhesion"], "counts": [46, 33, 28, 21, 12], "yLabel": "Complaints"}
```

Of 140 complaints, thin coating accounts for 46 (32.9%), and with packing scratches (33, 23.6%) the two make up 56.4%. On the SIPOC, thin coating belongs to step 3 (apply powder) and its requirement of 60 to 90 µm; scratches belong to step 6 (pack). The sponsor decides to scope the project on step 3 and film thickness, and to give the packing problem to a separate, quicker [PDCA](learn:pdca-cycle) effort. The charter now has a clear CTQ (film thickness), a clear process boundary, and a baseline to measure.

A [Pareto chart](learn:pareto-chart) like this one is a common companion to the SIPOC: the SIPOC shows where things happen, the Pareto shows where the pain is.

## A second example: a transactional process

SIPOC works the same way outside the shop floor. Suppose the problem is that purchase orders for spare parts take too long, and machines wait for parts. A quick SIPOC for "issue a purchase order":

- **Suppliers:** maintenance planners, the inventory system, approved vendors, the finance department.
- **Inputs:** purchase requests, stock levels, vendor price lists, budget approvals.
- **Process:** 1. Receive the request. 2. Check stock and specification. 3. Get quotes or select a contract vendor. 4. Approve. 5. Issue the order to the vendor. 6. Confirm the delivery date to the requester.
- **Outputs:** purchase orders, delivery date confirmations, rejected or returned requests.
- **Customers:** maintenance planners, vendors, accounts payable.
- **Requirements:** order issued within one working day for urgent requests; correct part number and quantity; delivery date confirmed to the requester.

The start point (request received in purchasing) and end point (delivery date confirmed) leave the vendor's delivery time out of scope, which is a choice the team should make on purpose. The natural metric is the time from step 1 to step 6, which can be measured from the time stamps already in the purchasing system.

## How the SIPOC feeds the rest of the project

- **Process map.** Each SIPOC step expands into a detailed map in the Measure phase.
- **Data collection plan.** Inputs on the SIPOC suggest the stratification factors to record: powder lot, gun, rack position, oven zone.
- **Cause-and-effect diagram.** Inputs and suppliers become candidate causes on the [cause-and-effect diagram](learn:cause-and-effect-diagram).
- **FMEA.** The process steps become the rows of a process [FMEA](learn:fmea-explained).
- **Control plan.** Requirements on the outputs and key inputs become the characteristics of the [control plan](learn:control-plan).

## In the project workspace

In StatLab, choose **Project › Define and Plan › SIPOC…** inside a project workspace. Write the process's name and where it **starts** and **ends**, then fill one row per line of the diagram with its supplier, input, process step, output and customer. The table's five columns are the diagram; StatLab draws no separate picture, and the storyboard report prints the table as it is. The SIPOC belongs to the Define phase of DMAIC, next to the [project charter](learn:project-charter) and the [voice of the customer](learn:voice-of-the-customer), and its steps are the starting point for the detailed [process map](learn:process-map) in Measure.

## Common mistakes

- **Too much detail.** Twenty process steps is a process map, not a SIPOC. Keep it to four to seven.
- **Vague start and end points.** "The coating process" does not tell anyone whether pretreatment or packing is included.
- **Forgetting unwanted outputs.** Scrap, rework, waste and rejected data are outputs too, and often where the project's money is.
- **Only external customers.** The next department is a customer with requirements.
- **Requirements without numbers.** "Good coating" cannot be measured. "60 to 90 µm" can.
- **Drawing it alone.** The value comes from the team agreeing on one picture.

## Frequently asked questions

### When should I make a SIPOC?

At the start of a project, before detailed mapping or data collection, typically in the Define phase of DMAIC. It is also useful when a new person takes over a process, or when two departments disagree about where a problem belongs.

### What is the difference between a SIPOC and a process map?

A SIPOC is a high-level overview of four to seven steps with the inputs, outputs and people around them. A process map shows every step, decision and handoff in detail. Make the SIPOC first to set the scope, then map the part of the process you will work on.

### Should I fill the SIPOC from left to right?

Usually not. Start with the process steps, then outputs and customers, then requirements, and finish with inputs and suppliers. Starting from the customer keeps the focus on what matters to them.

### Can a SIPOC be used outside manufacturing?

Yes. It works for any process with inputs and outputs: order entry, invoicing, hiring, patient admission, software releases. The columns stay the same; only the content changes.
