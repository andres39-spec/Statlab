---
title: Kanban sizing: how many cards and how big a supermarket
description: How to size a kanban loop and its supermarket from demand, replenishment lead time, safety stock and container size, with a worked example and what shorter lead time saves.
slug: kanban-sizing
category: improvement
tools: project.lean.kanban
related: smed-quick-changeover, line-balancing, standard-work, oee-calculator, pdca-cycle
updated: 2026-12-23
---

**Kanban sizing sets how many kanban cards (or containers) circulate in a pull loop, and so how much stock the supermarket between two processes can hold.** Each card authorizes one container of parts to be made or moved; when the customer process uses a container, its card goes back as the signal to replace it. Too few cards and the customer process runs out; too many and stock, space and hidden problems pile up. The usual formula sizes the loop from demand, the replenishment lead time, a safety margin and the container size.

## In plain words

In a pull system, a process makes parts only when the next process has used some, and a card travels back to say so. The number of cards decides how much stock sits between the two processes. Enough cards must be in the loop to cover the parts used while a new batch is being made and brought back, plus a little extra for bad days. It is like a household that keeps two bags of coffee and buys a new one each time a bag is opened: if the shop is far away, it needs more bags at home.

## When to use it

- **Setting up a pull loop** between a supplying process and a using one, or with an outside supplier.
- **When demand or lead time changes**: the number of cards should follow.
- **After a changeover improvement**, since shorter changeovers allow smaller batches and shorter lead times, and so fewer cards.
- **When the supermarket runs out or overflows** regularly.

## How it works

1. **Demand (D):** the average use per day of the customer process.
2. **Replenishment lead time (L):** the time from the moment a card is released until its full container is back in the supermarket: waiting for collection, waiting in the queue, changeover, production and transport. Measure it; it is usually longer than people think.
3. **Safety factor (S):** a margin, such as 10 to 30%, for variation in demand and lead time.
4. **Container quantity (C):** the parts in one container.
5. **Number of kanbans**, rounded up:

```formula
N = ⌈ D × L × (1 + S) / C ⌉
maximum stock = N × C
```

The maximum stock divided by the demand gives the days of stock the loop can hold. Start with the formula, then adjust: if the supermarket never drops below half full, remove a card and watch.

## How to do it in StatLab

Open the project workspace and choose **Project › Lean › Kanban and supermarket sizing**. Enter one row per part number with its daily demand, its replenishment lead time in days, the safety factor in percent and the container quantity. StatLab works out each part's **number of kanbans**, rounded up, and its **largest stock in the loop**, the kanbans times the container; under the table it adds up the kanbans in all the loops and the most parts the supermarket can hold. The tool is a table, with no drawing; to see the days of stock, divide the largest stock by the demand. To show the effect of a shorter lead time, add a second kanban sizing to the same phase with the new lead time, or a second row for the same part.

## Example: brackets between stamping and welding

A welding cell uses 1,200 stamped brackets a day. The brackets travel in totes of 50. The team measures the replenishment lead time over two weeks: the card waits for the stamping press to collect it, the brackets wait for a changeover and a production slot, and the full totes wait for the next delivery run. On average this takes 1.5 days. The team uses a 20% safety margin:

```formula
N = ⌈ 1,200 × 1.5 × 1.2 / 50 ⌉ = ⌈ 2,160 / 50 ⌉ = ⌈ 43.2 ⌉ = 44 cards
maximum stock = 44 × 50 = 2,200 brackets = 2,200 / 1,200 = 1.83 days
```

After a quick changeover project on the press, the stamping cell can run brackets every shift, and the lead time falls to 1 day:

```formula
N = ⌈ 1,200 × 1.0 × 1.2 / 50 ⌉ = ⌈ 28.8 ⌉ = 29 cards
maximum stock = 29 × 50 = 1,450 brackets = 1.21 days
```

```chart
{"type": "bar", "title": "Largest stock of brackets in the loop", "categories": ["Lead time 1.5 days (44 cards)", "Lead time 1 day (29 cards)"], "values": [2200, 1450], "yLabel": "Brackets"}
```

## How to read the results

### In plain words

The welding cell needs 44 cards, each for a tote of 50 brackets, to be sure it never waits for parts while new ones are being stamped and delivered. That loop can hold up to 2,200 brackets, almost two days of welding. Once faster changeovers bring the time to replace a tote down to one day, 29 cards are enough, and the most the loop holds falls by 750 brackets, a third less, with the same protection against running out. The team should take the 15 extra cards out of the loop on the day the shorter time is proven, not before.

### The details

- **Rounding.** 43.2 rounds up to 44; rounding down would leave the loop short at peak demand.
- **Safety margin.** The 20% covers ordinary swings. If demand is very uneven, or lead time has long tails, size the margin from data, for example from the spread of daily demand over the lead time.
- **Lead time dominates.** The number of cards rises in proportion to the lead time; cutting it from 1.5 to 1 day removed 15 cards. Smaller containers do not reduce stock; they only make the signal finer.
- **Check in use.** Count the full totes in the supermarket each day for a few weeks. If the count never falls below about a quarter of the cards, the loop has more than it needs.

## Common mistakes

- **Using the production time as the lead time.** The waiting before and after production is usually most of it.
- **Rounding down.** The loop runs out at the first busy day.
- **Never removing cards.** Kanban loops are sized once and then grow; review them when demand or lead time changes.
- **Cards lost or held back.** A missing card is a missing container; audit the loop regularly.
- **Using kanban for erratic, low-volume parts.** Those are often better made to order.

## Check yourself

1. Demand is 800 a day, lead time 2 days, safety 25% and containers hold 40. How many cards? *⌈800 × 2 × 1.25 / 40⌉ = ⌈50⌉ = 50.*
2. Why round up rather than to the nearest whole number? *Because a loop with too few cards runs out; one card too many only adds a little stock.*
3. What change reduces stock most: smaller containers or shorter lead time? *Shorter lead time; the stock in the loop follows demand times lead time.*

## Frequently asked questions

### What is a supermarket in lean?

A controlled store between two processes, with a fixed place and a fixed maximum for each part. The customer process takes what it needs, and the cards tell the supplier what to replace.

### What is the difference between a withdrawal kanban and a production kanban?

A withdrawal kanban authorizes moving a container from the supermarket to the user; a production kanban authorizes making a container to refill the supermarket. Both are sized the same way, each with its own lead time.

### Is a two-bin system a kanban?

Yes, the simplest kind: two containers, and an empty one is the signal to refill. It suits small, cheap parts.

### How often should the number of cards be reviewed?

Whenever demand changes noticeably, and at least every few months. Many plants recalculate monthly from the latest demand forecast.
