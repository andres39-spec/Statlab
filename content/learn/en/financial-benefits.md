---
title: Financial benefits of an improvement project: how to count them
description: How to count an improvement project's savings: hard and soft savings, one-time costs and payback, with a worked scrap example and its arithmetic.
slug: financial-benefits
category: improvement
tools: project.define.benefits
related: project-charter, dmaic-explained, oee-calculator, stakeholder-analysis, six-sigma-explained
updated: 2026-12-23
---

**The financial benefits of an improvement project are the money it saves or earns each year, less what it costs to make the change, counted the same way before and after so the finance department can check them.** Teams estimate them in the Define phase to justify the project, and confirm them in the Control phase with real data. The usual split is between **hard savings**, which show up in the accounts (less scrap, less overtime, less material), and **soft savings**, which are real but harder to trace (less inspection effort that is reassigned, faster deliveries, happier customers).

## In plain words

Managers fund projects that pay back. This worksheet puts a number on what fixing the problem is worth: how much money the plant loses today because of it, how much it would lose once the goal is met, the difference over a year, and what the fix itself costs. It is like checking whether new windows pay for themselves in lower heating bills: you compare the yearly saving with the price of the windows and see how many months it takes to get your money back.

## When to use it

- In Define, to state the business case of the [charter](learn:project-charter) in money.
- At each tollgate, to update the estimate as the team learns more.
- In Control, to confirm the savings with the data collected after the change, usually over three to twelve months.

## How it works

1. **Find the cost of the problem per unit.** For scrap: the material, labor and overhead already spent on a part when it is thrown away. For rework: the labor and material of the repair. For downtime: the margin of the parts not made, if they could have been sold.
2. **Multiply by the volume affected, before and after.** Use the baseline and the goal on the charter's metric, and the planned yearly volume.
3. **Subtract the one-time costs** of the change: tooling, equipment, outside services, training.
4. **Work out the payback,** the months of savings it takes to cover the one-time costs.
5. **Separate hard from soft savings,** and have finance agree on the method before the project starts.

```formula
yearly saving = (baseline rate − goal rate) × yearly volume × cost per unit
payback (months) = one-time costs ÷ (yearly saving ÷ 12)
```

## How to fill it in StatLab

Choose **Project › Define and Plan › Financial benefits…**. Write the currency; every cost and saving is a year's. Then list each source of savings on its own row: whether it is hard (it shows in the accounts) or soft (real but not booked), a description, its cost a year now and after the project, and any one-time cost. StatLab works out each row's **saving a year** and adds up the hard savings, the soft savings and the one-time costs; below, it gives the **payback** in months, the one-time costs over the hard savings a month (soft savings left out), and the **first year's net**, with who in finance checked the figures, when, and the assumptions, such as where each cost per unit comes from. The worksheet belongs to the Define phase and is updated at later tollgates; the storyboard report carries the latest figures. For the example below, one hard row with a cost of $35,904 a year now (4.8% of 220,000 hoses at $3.40), $11,220 after (1.5%) and a one-time cost of $7,700 gives a saving of $24,684 a year, a payback of 3.74 months and a first year's net of $16,984.

## Example: scrap on a crimping line

The [charter](learn:project-charter) for line 4 sets the baseline at 4.8% of hoses rejected at the leak test and the goal at 1.5%. The line makes 220,000 hoses a year. Finance agrees that a scrapped hose costs **$3.40** (its two steel fittings, the hose, the crimping labor and the test time).

- **Hoses saved each year:** (4.8% − 1.5%) of 220,000 is 3.3% of 220,000, or **7,260 hoses**.
- **Hard saving:** 7,260 × $3.40 = **$24,684 a year**.
- **One-time costs:** a new crimp die holder, $6,500, and training for both shifts, $1,200: **$7,700**.
- **Payback:** $24,684 a year is $2,057 a month, so $7,700 is paid back in 7,700 ÷ 2,057 = **3.7 months**.

The team also lists two soft savings, without putting them in the total: the quality technician spends about four hours a week less on reject analysis, and the customer's quality alert, if closed, protects next year's contract. Finance accepts the hard saving as the project's figure.

In Control, the team reports the actual reject rate over the twelve weeks after the change, multiplies it by the same cost per unit, and replaces the estimate with the confirmed saving.

## Common mistakes

- **Counting the selling price.** A scrapped part costs what was spent on it, not what it would sell for, unless the plant is losing sales because of it.
- **Counting the same saving twice.** Less scrap also means less material bought; count it once.
- **Annualizing a lucky month.** Confirm savings over enough time to see the process settle.
- **Forgetting the one-time costs.** A $25,000 saving that needs a $200,000 machine is a different project.
- **Soft savings in the total.** Report them, but keep them apart from the hard savings unless finance agrees.

## Quick check

1. *A plant makes 100,000 parts a year; scrap falls from 3% to 1%; each scrapped part costs $5. What is the yearly saving?* 2% of 100,000 is 2,000 parts, times $5: $10,000.
2. *The change costs $4,000. What is the payback?* $10,000 a year is about $833 a month, so about 4.8 months.
3. *Is "fewer customer complaints" a hard or a soft saving?* Soft, unless it can be traced to money, such as penalties the customer no longer charges.

## Frequently asked questions

### Who should approve the savings figure?

Someone in finance or controlling, using a method agreed before the project starts. Their approval is what makes the figure credible in a tollgate review.

### What if the project improves quality but saves no money?

Say so. Some projects are worth doing for safety, compliance or a customer requirement. State the benefit in those terms rather than inventing a saving.

### Should cost avoidance count?

Cost avoidance (a cost that would have come but now will not, such as a planned extra shift) is usually reported separately from savings, because it does not lower today's spending.
