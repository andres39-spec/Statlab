---
title: Reliability demonstration test plans: zero-failure sample size
description: How to size a reliability demonstration test with zero or one allowed failure, using binomial and Weibull relations, with worked sample sizes.
slug: reliability-test-plans
category: reliability
tools: stat.reliability.test-plans
related: reliability-distribution-analysis, accelerated-life-testing, how-many-samples, acceptance-sampling
updated: 2026-12-02
---

A **reliability test plan** tells you how many units to test, for how long, and how many failures you can allow, to show with a stated confidence that a product meets a reliability goal. The most common is the **zero-failure (success-run) demonstration test**: test n units for a set time and pass if none fail. If you can assume a Weibull shape, you can trade units for test time: fewer units tested longer.

## In plain words

Before a new part goes into production, a customer may ask you to show that it lasts: for example, that at least 95 parts in 100 survive 1,000 hours. A reliability test plan tells you how many parts to test, for how long, and how many failures you can allow to make that claim with a stated level of certainty. The simplest plan is to test a set number of parts and pass only if none fail; testing longer lets you test fewer.

## When to use it

- A customer or a design specification asks you to demonstrate "R = 95% at 1,000 hours with 90% confidence" or a B10 life.
- You must plan a validation test and need to know the number of units and rig time before you buy parts.
- You want to compare the cost of testing more units against testing fewer units for longer.
- You plan an MTBF demonstration for a product with a constant failure rate.

## How it works

**Binomial zero-failure test.** Suppose the true reliability at the mission time is exactly the goal R. The chance that all n units survive is Rⁿ. The test demonstrates R with confidence C when that chance is at most 1 − C:

```formula
Rⁿ ≤ 1 − C   →   n = ln(1 − C) / ln(R)
```

rounded up. This needs no assumption about the life distribution, but each unit must run for the full mission time.

**Weibull extension (test longer, use fewer units).** If life is Weibull with a known shape β, a unit tested for k times the mission time has a reliability of R^(k^β) at the end of its test. The sample size becomes:

```formula
n = ln(1 − C) / ( k^β · ln(R) )
```

The shape β is not estimated by the test; it must come from earlier tests or field data on similar parts, so the plan is only as good as that assumption.

**Allowing failures.** With up to r failures allowed, find the smallest n for which the binomial probability of r or fewer failures, at the per-unit failure probability p = 1 − R^(k^β), is at most 1 − C.

**Constant failure rate (MTBF).** For the exponential model, the total unit-hours needed to demonstrate an MTBF θ with r failures is T = θ · χ²(C; 2r + 2) / 2, where χ²(C; ν) is the C quantile of the chi-square distribution.

## Example

A pump maker must show that a new impeller bearing has **R = 0.95 at 1,000 hours with 90% confidence** (equivalently, B5 life of at least 1,000 hours).

**Zero failures, tested to 1,000 hours:**

```formula
n = ln(0.10) / ln(0.95) = −2.3026 / −0.05129 = 44.9  →  45 units
```

**Tested longer.** Earlier tests on similar bearings gave a Weibull shape of about 2. Testing to 1,500 hours (k = 1.5):

```formula
n = 44.9 / 1.5² = 19.95  →  20 units
```

Testing to 2,000 hours (k = 2) needs 44.9 / 4 = 11.2, so 12 units. With only 10 rig positions, the test must run k = (44.9 / 10)^(1/2) = 2.12 times the mission, about 2,120 hours.

Sample sizes for zero failures at different test lengths and assumed shapes:

| Test length k | β = 1.5 | β = 2 | β = 3 |
| --- | --- | --- | --- |
| 1.0 (1,000 h) | 45 | 45 | 45 |
| 1.25 | 33 | 29 | 23 |
| 1.5 | 25 | 20 | 14 |
| 2.0 | 16 | 12 | 6 |
| 2.5 | 12 | 8 | 3 |

```chart
{"type": "lines", "title": "Units needed for a zero-failure test of R = 0.95 at 90% confidence", "x": ["1.0", "1.25", "1.5", "2.0", "2.5"], "series": [{"name": "β = 1.5", "y": [45, 33, 25, 16, 12]}, {"name": "β = 2", "y": [45, 29, 20, 12, 8]}, {"name": "β = 3", "y": [45, 23, 14, 6, 3]}], "xLabel": "Test length (multiple of mission time)", "yLabel": "Units"}
```

**What if β is wrong?** The team picks 20 units for 1,500 hours, assuming β = 2. If the true shape were 1.5, passing the test would give only 1 − 0.95^(20 × 1.5^1.5) = 84.8% confidence instead of 90%. If it were 3, the confidence would be 96.9%. Overestimating β makes the plan too lenient.

**Allowing one failure.** To tolerate one failure at 1,000 hours, the plan needs 77 units (probability of 0 or 1 failures = 0.097). At 1,500 hours with β = 2 (p = 1 − 0.95^2.25 = 0.109 per unit), it needs 35 units.

**For comparison, an MTBF test.** To show an MTBF of 5,000 hours at 90% confidence with zero failures needs T = 5,000 × 4.605 / 2 = 11,513 unit-hours; with one failure allowed, 5,000 × 7.779 / 2 = 19,449 unit-hours.

## How to read the results

### In plain words

To back the claim with 90% certainty and no failures allowed, test 45 bearings for 1,000 hours. If they wear out as earlier bearings did, 20 bearings tested for 1,500 hours, or 12 for 2,000 hours, back it just as well. That shortcut rests on the assumed wear pattern: if bearings actually wear out more slowly, 20 bearings for 1,500 hours give only about 85% certainty. Allowing one failure needs 77 bearings at 1,000 hours. A pass backs the goal at that certainty and nothing more; a failure means the plan fails, and the failed part shows what to fix.

### The details

- **A pass demonstrates the goal at the stated confidence, nothing more.** Zero failures in 45 units does not mean R = 1; it means you are 90% confident that R ≥ 0.95.
- **A failure is information.** If a unit fails, analyze it. The plan fails, and the failure mode tells you what to fix.
- **Check the β assumption before you shorten the test.** Fewer units tested longer is only valid if the failure mechanism and its shape are the same over the extended time.

## Common mistakes

- **Taking β from a handbook for a new design.** Use your own data on similar parts, and pick a conservative (lower) value when unsure.
- **Testing far beyond the mission time.** At k = 3 or more, a wear-out mode that never appears in use may cause failures, or a weak early mode may be hidden by the extrapolation.
- **Confusing confidence with reliability.** "95% reliability at 90% confidence" has two different numbers for two different ideas.
- **Using test conditions milder than use.** The demonstration applies only to the conditions tested.

## Frequently asked questions

### Why is a zero-failure test so popular?

It needs the fewest units for a given goal and confidence, and its pass or fail rule is simple. The drawback is that a single failure fails the plan, even if the product is acceptable.

### Can I combine the Weibull approach with accelerated stress?

Yes. An [accelerated test](learn:accelerated-life-testing) converts test hours at high stress into equivalent use hours with an acceleration factor, which then enters the k in the formula. Both assumptions, β and the acceleration factor, must hold.

### How does this relate to acceptance sampling?

The binomial math is the same as in attribute [acceptance sampling](learn:acceptance-sampling): you choose n and an acceptance number so that a lot (here, a design) at the limit quality has a small chance of passing.

### What confidence level should I use?

Customers and industry standards usually set it; 90% and 95% are common. Higher confidence costs units: at 95% confidence, the 1,000-hour zero-failure test above needs 59 units instead of 45.
