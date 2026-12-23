---
title: Acceptance sampling plans and OC curves, with an example
description: How a single sampling plan by attributes works, how to compute its OC curve from the binomial distribution, and how to choose n and c for a given AQL and RQL.
slug: acceptance-sampling
category: quality-tools
tools: stat.quality.acceptance-sampling
related: probability-distributions, p-chart, one-proportion-test, control-plan, acceptance-control-chart
updated: 2026-12-02
---

**Acceptance sampling** decides whether to accept or reject a lot by inspecting a sample from it. The simplest and most common design is a **single sampling plan by attributes**: take n items at random, count the defective ones, and accept the lot if there are c or fewer. The plan's **operating characteristic (OC) curve** shows how likely it is to accept a lot for every possible fraction defective, which is the only honest way to judge what a plan does.

## In plain words

When a delivery of thousands of parts arrives, checking every one costs too much, so you check a few and decide about the whole lot from them. A sampling plan says how many to check and how many bad ones you may find before you reject the lot: for example, check 50 and accept the lot if at most 1 is bad. No plan is perfect, because a small sample can be lucky or unlucky. The plan's curve shows, for each share of bad parts a lot might hold, how often the plan accepts it, so you can see what protection you are really buying.

## When to use it

- You receive lots from a supplier and have no process data from them, so you need a decision rule at receiving inspection.
- Inspection is destructive, slow or expensive, so checking every item is not practical.
- You want to know what an inherited plan ("take 50, accept on 1") actually protects against.

Sampling sorts lots; it does not make them better. Where you can, control the process that makes the parts, for example with a [P chart](learn:p-chart), and use sampling as a check.

## How it works

If a lot has a fraction defective p and the sample is a small part of the lot (as a rule of thumb, less than 10%), the number of defectives D in a sample of n follows a binomial distribution. The probability of accepting the lot is the chance of finding c or fewer:

```formula
Pa(p) = Σ (d = 0 to c) C(n, d) pᵈ (1 − p)ⁿ⁻ᵈ
```

Plotting Pa against p gives the OC curve. Two points on it describe the plan:

- **AQL (acceptable quality level):** a fraction defective the producer considers good. The plan should accept such lots most of the time. The **producer's risk** α = 1 − Pa(AQL) is the chance of rejecting a good lot; 5% is a common target.
- **RQL (rejectable quality level, also called LTPD):** a fraction defective the consumer considers bad. The plan should reject such lots most of the time. The **consumer's risk** β = Pa(RQL) is the chance of accepting a bad lot; 10% is a common target.

To design a plan, pick the AQL, RQL, α and β, then find the smallest n, for each c, that keeps Pa(RQL) ≤ β, and keep the first plan that also has Pa(AQL) ≥ 1 − α.

When rejected lots are sorted 100% and defectives replaced, the **average outgoing quality** is about p × Pa(p) × (N − n)/N for lot size N. Its maximum over p, the **AOQL**, is the worst long-run average quality that leaves inspection.

Published standards such as ISO 2859-1 index plans by AQL and lot size. Whatever the source of a plan, compute its OC curve to see what it really does.

## Example

A plant receives molded connectors in lots of 2,000. The receiving procedure, inherited from a previous product, says: inspect 50 connectors, accept the lot if at most 1 is defective (n = 50, c = 1). The quality engineer wants lots at 1% defective accepted at least 95% of the time and lots at 5% defective accepted no more than 10% of the time.

For p = 1%, the plan accepts with probability

```formula
Pa(0.01) = 0.99⁵⁰ + 50 × 0.01 × 0.99⁴⁹ = 0.6050 + 0.3056 = 0.9106
```

The same calculation over a range of p gives the OC curve. Searching for the smallest plan that meets both targets gives n = 132, c = 3. (With c = 0, 1 or 2, any sample large enough to protect against 5% lots rejects too many 1% lots.)

| Lot fraction defective | Pa, n = 50, c = 1 | Pa, n = 132, c = 3 |
| --- | --- | --- |
| 0.5% | 0.974 | 0.996 |
| 1% | 0.911 | 0.956 |
| 2% | 0.736 | 0.728 |
| 3% | 0.555 | 0.438 |
| 5% | 0.279 | 0.099 |
| 8% | 0.083 | 0.005 |
| 10% | 0.034 | 0.001 |

```chart
{"type": "lines", "title": "OC curves of two single sampling plans", "x": ["0%", "1%", "2%", "3%", "4%", "5%", "6%", "7%", "8%", "9%", "10%"], "series": [{"name": "n = 50, c = 1", "y": [1, 0.911, 0.736, 0.555, 0.4, 0.279, 0.19, 0.126, 0.083, 0.053, 0.034]}, {"name": "n = 132, c = 3", "y": [1, 0.956, 0.728, 0.438, 0.222, 0.099, 0.04, 0.015, 0.005, 0.002, 0.001]}], "xLabel": "Lot fraction defective", "yLabel": "Probability of acceptance"}
```

## How to read the results

### In plain words

The old plan, checking 50 and allowing 1 bad part, misses both goals: it turns away about 9 lots in 100 that are only 1% bad, and it lets through about 28 lots in 100 that are 5% bad. The new plan checks 132 parts and allows 3 bad ones. It accepts about 96 of every 100 lots that are 1% bad and only about 10 of every 100 that are 5% bad, so it meets both goals. The price is checking more than twice as many connectors in every lot.

### The details

- **The old plan misses both targets.** It rejects 8.9% of lots that are only 1% defective, which annoys the supplier, and it accepts 27.9% of lots that are 5% defective, which lets bad lots through.
- **The new plan meets both.** n = 132, c = 3 accepts 95.6% of 1% lots (α = 4.4%) and 9.9% of 5% lots (β = 9.9%).
- **A steeper curve discriminates better.** Both plans accept 2% lots about 73% of the time, but the new curve falls much faster beyond that. The point where Pa = 0.5 moves from 3.3% to 2.8% defective.
- **Average outgoing quality.** If rejected lots are sorted, the AOQL is about 1.63% for the old plan (at about 3.2% incoming) and about 1.37% for the new one (at about 2.2% incoming). On average, no more than that fraction of defectives leaves inspection.
- **The cost is inspection.** The new plan inspects 132 connectors per lot instead of 50. Whether that is worth it depends on what a bad lot costs downstream.

## Common mistakes

- **Choosing a plan by its sample size alone.** "We check 50" says nothing about protection. Always look at the OC curve.
- **Thinking AQL is a quality target.** An AQL of 1% means the plan usually accepts lots that are 1% defective. It is not permission to ship 1% defective, and it says nothing about lots that are better or worse.
- **Sampling non-randomly.** Taking the top layer of a box, or the first parts made, breaks the binomial model. Draw the sample from the whole lot.
- **Using the binomial when the sample is a large part of the lot.** When n is more than about 10% of N, use the hypergeometric distribution, which gives a slightly steeper curve.
- **Treating acceptance as proof of quality.** A lot that passes can still contain defectives. Even the new plan accepts about 44% of lots that are 3% defective.

## Frequently asked questions

### What is an OC curve?

The operating characteristic curve of a sampling plan: the probability of accepting a lot plotted against the lot's fraction defective. It shows how well the plan separates good lots from bad ones.

### What is the difference between AQL and RQL (LTPD)?

AQL is the quality level the plan should accept most of the time; the risk of rejecting it is the producer's risk. RQL, or LTPD, is the quality level the plan should reject most of the time; the risk of accepting it is the consumer's risk.

### How do I calculate the probability of acceptance?

Add the binomial probabilities of finding 0, 1, …, c defectives in a sample of n when the lot fraction defective is p. A calculator with a binomial CDF, such as the [probability distributions](learn:probability-distributions) tool, gives it directly: Pa = binomial CDF at c with n trials and probability p.

### Is a c = 0 plan always better?

No. A zero-acceptance plan rejects a lot at the first defective, which sounds strict, but its OC curve falls gradually. In the example, the c = 0 plan that protects against 5% lots (n = 45) accepts only 64% of lots at 1% defective.
