---
title: Warranty analysis: forecasting returns from shipments and claims
description: How to turn monthly shipments and warranty returns into a Weibull model and a returns forecast, with a Nevada table example and the warranty failure fraction.
slug: warranty-analysis
category: reliability
tools: stat.reliability.warranty
related: reliability-distribution-analysis, repairable-systems, reliability-test-plans, pareto-chart
updated: 2026-12-02
---

**Warranty analysis** estimates how the failure rate of a product in the field depends on its age, using only shipment counts and warranty returns, and forecasts how many returns are still to come. It treats each shipment batch as a group of units that have been in service for a known number of months: the returns are failures, and the units not yet returned are censored. The result is a life distribution, the fraction expected to fail within the warranty, and a month-by-month returns forecast for budgets and spare parts.

## In plain words

Warranty returns trickle in over months, and the products shipped last week have barely started their lives. Warranty analysis uses the shipment counts and the returns so far, counting each batch's unreturned units as "still working at this age", to work out how the failure rate changes with age and to forecast how many returns are still to come, much as a doctor reads a child's growth from a few check-ups.

## When to use it

- You ship product every month and receive warranty claims with the shipment month or the age at failure.
- Finance needs a warranty reserve, or service needs a spare parts plan, for the coming months.
- You want an early signal of a field problem from the first few months of returns.
- You want to compare the field reliability of two designs or production periods.

## How it works

**Arrange the data in a Nevada table.** One row per shipment month, one column per month in service. Each cell holds the returns from that batch at that age. The table is a triangle: the most recent batch has been in service for only one month.

**Count who was at risk.** Units from a batch that have not been returned are still in service, so they are censored at the batch's current age. Dividing the returns at each age by the units at risk at that age gives a simple estimate of the hazard by month in service, which shows whether failures are early, constant or growing with age.

**Fit a life distribution.** A Weibull model is fitted by maximum likelihood, treating the returns in month k as failures between ages k − 1 and k, and the survivors as censored at their current age:

```formula
ln L = Σ rᵢₖ · ln[ F(k) − F(k − 1) ] + Σ Sᵢ · ln[ 1 − F(aᵢ) ]
```

where rᵢₖ is the number of returns from batch i at age k, Sᵢ the units of batch i still in service, aᵢ its current age and F the Weibull cumulative distribution.

**Forecast.** For each batch, the expected returns in the next month are the survivors times the conditional probability of failing in that month:

```formula
Expected returns = Sᵢ · [ F(aᵢ + 1) − F(aᵢ) ] / [ 1 − F(aᵢ) ]
```

Summing over the batches, and adding future shipments if you know them, gives the total.

## Example

An appliance maker launched a new dishwasher drain pump in January. By the end of June it has shipped 16,350 pumps and received 36 warranty returns. This example assumes each pump enters service in its shipment month.

| Shipped | Units | Month 1 | Month 2 | Month 3 | Month 4 | Month 5 | Month 6 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Jan | 2,400 | 1 | 4 | 1 | 5 | 2 | 2 |
| Feb | 2,650 | 2 | 1 | 2 | 0 | 4 | |
| Mar | 2,500 | 1 | 1 | 3 | 1 | | |
| Apr | 2,900 | 1 | 0 | 2 | | | |
| May | 3,100 | 0 | 1 | | | | |
| Jun | 2,800 | 2 | | | | | |

**Hazard by age.** In month 1 all 16,350 pumps were at risk and 7 came back, 0.043%. In month 2, 13,545 were at risk (the January to May batches, minus their month-1 returns) and 7 came back, 0.052%. Months 3, 4 and 5 give 0.077%, 0.080% and 0.119%. The rate grows with age, a sign of wear-out rather than early defects.

**Weibull fit** (maximum likelihood on the table above):

| Estimate | Value |
| --- | --- |
| Shape β | 1.37 (approximate 95% CI 1.00 to 1.87) |
| Scale η | 308 months |
| Fraction failed by 12 months, F(12) | 1.17% |
| Fraction failed by 24 months, F(24) | 2.99% |

The 36 returns so far are only the beginning. Under a 12-month warranty, the model expects about 1.17% of these pumps, about 191 units, to come back.

**Forecast for the next three months**, from the units already shipped:

```chart
{"type": "bar", "title": "Warranty returns of the drain pump by calendar month", "categories": ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul (forecast)", "Aug (forecast)", "Sep (forecast)"], "values": [1, 6, 3, 9, 5, 12, 14.0, 15.4, 16.6], "yLabel": "Returns"}
```

July's 14.0 returns, for example, come mostly from the older, larger batches: the January batch is entering its seventh month, where the hazard is highest. New shipments from July on add to these numbers.

## How to read the results

### In plain words

Returns per unit rise with age, from about 0.04% in a pump's first month to about 0.12% in its fifth, a sign that pumps wear out rather than fail early. The 36 returns so far are only the beginning: the model expects about 1.2% of these pumps, around 191, to come back within the 12-month warranty, with about 14 returns in July alone, mostly from the oldest batches. The data cover only six months of age, so the long-range forecast is uncertain. Update the table every month, and watch each new batch's first month for signs of a production problem.

### The details

- **Look at the shape first.** β above 1 means returns per unit will keep rising as the fleet ages, so this month's return rate understates next year's.
- **Watch the early columns of each new batch.** A batch with unusually many month-1 returns points to a production problem in that month.
- **Treat the long-range forecast with care.** The data cover six months of age; the 24-month estimate extrapolates far beyond them.
- **Update monthly.** Each new month adds a diagonal to the table and sharpens the shape estimate.

## Common mistakes

- **Dividing total returns by total shipments.** 36 / 16,350 = 0.22% mixes old and new units and badly understates the warranty failure rate.
- **Ignoring the delay between shipment and use.** Products sit in warehouses and stores. If you know sale or installation dates, use them; otherwise, estimate the lag and shift the ages.
- **Forgetting reporting lag.** Claims for last month's failures may not have arrived yet, which makes the newest cells look too good.
- **Counting "no fault found" returns as failures.** Separate them, or the model describes customer behavior rather than product life.

## Frequently asked questions

### Why is it called a Nevada table?

Because the triangle of filled cells, drawn with shipment months down the side, resembles the outline of the state of Nevada. It is also called a shipment-by-return-month table.

### What if units are sold long after they ship?

Then age since shipment overstates time in use, and the model makes the product look better than it is. Use sale or registration dates when available, or model the sales lag explicitly.

### Can I use months of usage instead of calendar months?

Yes, if you know usage, such as cycles or mileage. Life in usage units is usually more meaningful, but the forecast then also needs a model of how fast customers accumulate usage.

### How is this different from repairable systems analysis?

Warranty analysis looks at the first failure of each unit across a population. [Repairable systems analysis](learn:repairable-systems) follows repeated repairs of the same machines.
