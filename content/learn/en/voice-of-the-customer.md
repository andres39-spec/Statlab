---
title: Voice of the customer (VOC): from comments to requirements
description: How to gather the voice of the customer, sort comments into needs, rank them and turn each into a measurable requirement, with a worked example.
slug: voice-of-the-customer
category: improvement
tools: project.define.voc
related: ctq-tree, qfd-explained, sipoc-diagram, project-charter, dmaic-explained, pareto-chart
updated: 2026-12-23
---

**The voice of the customer (VOC) is what customers say they need, gathered in their own words and then translated into requirements a process or a design can be measured against.** It is collected from complaints, returns, interviews, surveys, site visits and the customer's own specifications. VOC is part of the Define phase of [DMAIC](learn:dmaic-explained), and the starting point of design methods such as [DMADV](learn:dmadv) and [QFD](learn:qfd-explained). Its output feeds the [CTQ tree](learn:ctq-tree), which breaks each need into a measurable requirement.

## In plain words

Customers rarely speak in numbers. They say "the brackets are hard to fit" or "the order came late again". The voice of the customer means collecting those comments, sorting them into a short list of needs, finding out which needs matter most, and then writing for each one something the plant can measure, such as a hole position within a set distance or a delivery within two days. It is like a waiter who listens to "something light, not too spicy" and turns it into a dish the kitchen can actually cook.

## When to use it

- In Define, to make sure the project's goal is what the customer cares about.
- When designing a new product or service, before any concept is chosen.
- When complaints are many and varied and nobody knows which matter most.
- When an internal customer (the next department) keeps rejecting what it receives.

## How it works

1. **Name the customers.** Use the [SIPOC](learn:sipoc-diagram): every output has customers, internal and external.
2. **Collect the voices.** Use more than one source: complaint records, returns, interviews, visits to where the product is used, the customer's drawings and purchase conditions. Write each comment down word for word.
3. **Sort comments into needs.** Group comments that say the same thing (an affinity diagram does this well). Give each group a short name in the customer's terms: "fits the first time", "arrives on the promised day".
4. **Rank the needs.** Count how often each comes up, and ask customers to rate importance, for example on a 1-to-5 scale.
5. **Translate each need into a requirement.** Ask "how would we measure that?" The answer is a characteristic and a target: hole position within ±0.2 mm of nominal; shipped within two working days.
6. **Check back with the customer** that the requirement captures what they meant.

## How to fill it in StatLab

Choose **Project › Define and Plan › Voice of the customer…**. Under **Sources**, write how the team listened: who was asked, how many and when (interviews, surveys, complaints, returns, visits, warranty claims). Then enter one row per voice: the customer segment, their words, word for word, the need behind them, the CTQ, a requirement you can measure with its target, and its priority (high, medium or low). StatLab counts the **voices of high priority**. A new [CTQ tree](learn:ctq-tree) starts with each voice's need and CTQ, and in a design project the needs feed the [house of quality](learn:qfd-explained). The tool belongs to Define in DMAIC and to Measure in DMADV.

## Example: a bracket supplier listens to its customers

A plant stamps and powder coats steel brackets for three appliance makers. Its quality manager collects 64 comments over a quarter: 31 from complaint records, 18 from interviews with the customers' assembly supervisors, and 15 from a short survey. The team groups them:

| Need (customer's words) | Comments | Share |
| --- | --- | --- |
| "Fits the first time" | 22 | 34.4% |
| "Coating doesn't chip" | 17 | 26.6% |
| "Arrives on the promised day" | 12 | 18.8% |
| "Packed so parts don't scratch" | 8 | 12.5% |
| "Paperwork matches the delivery" | 5 | 7.8% |
| Total | 64 | 100% |

```chart
{"type": "pareto", "title": "Customer comments by need, one quarter", "categories": ["Fits the first time", "Coating doesn't chip", "Arrives on the promised day", "Packed so parts don't scratch", "Paperwork matches"], "counts": [22, 17, 12, 8, 5], "yLabel": "Comments"}
```

The two largest needs hold 39 of the 64 comments (60.9%). When asked to rate importance from 1 to 5, the customers give "fits the first time" a 5 and "coating doesn't chip" a 4. The team translates both into requirements:

- **Fits the first time** → hole position within ±0.2 mm of nominal; flatness within 0.3 mm.
- **Coating doesn't chip** → film thickness 60 to 90 µm; adhesion passes the cross-cut test.

These go into the [CTQ tree](learn:ctq-tree), and the project's charter picks hole position as its primary metric.

## Common mistakes

- **Only one source.** Complaints show what went wrong, not what customers value; interviews and visits show more.
- **Paraphrasing too early.** Write the customer's words first; translate later, and check the translation.
- **Counting only external customers.** The assembly line next door is a customer with needs.
- **Stopping at the need.** "Good quality" cannot be measured. Every need must end in a characteristic and a target.
- **Asking leading questions.** "Would you like faster delivery?" always gets yes. Ask what problems they have instead.

## Quick check

1. *Which comes first: the customer's words or the requirement?* The words. The requirement is the team's translation, checked back with the customer.
2. *In the example, what share of the comments do the two largest needs hold?* 39 of 64, about 61%.
3. *"Arrives on the promised day" becomes what kind of requirement?* A delivery measure, such as the percent of orders shipped by the confirmed date.

## Frequently asked questions

### How many customers should we talk to?

Enough that new interviews stop adding new needs. For a business customer, that is often five to ten people across purchasing, quality and the line that uses the product.

### What is the difference between VOC and a CTQ?

VOC is what the customer says, in their words. A CTQ (critical to quality) is the measurable characteristic and target the team derives from it. The [CTQ tree](learn:ctq-tree) connects the two.

### Do we need a survey?

Not always. Complaint records, returns and a few interviews often say enough. Surveys help when customers are many and you need to rank needs across them.
