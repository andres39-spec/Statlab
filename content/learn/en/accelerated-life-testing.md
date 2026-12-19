---
title: Accelerated life testing: Arrhenius and inverse power law models
description: How accelerated life tests predict life at use conditions from failures at high stress, with an Arrhenius-Weibull example, activation energy and B10 life.
slug: accelerated-life-testing
category: reliability
tools: stat.reliability.accelerated-life
related: reliability-distribution-analysis, regression-with-life-data, reliability-test-plans, probit-analysis
updated: 2026-12-02
---

**Accelerated life testing** (ALT) runs units at higher stress than they see in use, such as higher temperature or voltage, so they fail in weeks instead of years. A model links life to stress, and the analysis fits that model to the test failures and extrapolates it back to the use condition. The result is a life estimate at use stress, such as a B10 life, that would take far too long to measure directly.

## In plain words

Some parts are meant to last for years, and nobody can wait years to find out whether they will. Accelerated life testing runs a few parts in harsher conditions than they will ever see, such as much more heat, so they wear out in weeks. Because heat speeds up wear by a known rule, the results in the heat can be carried back to say how long parts will last in normal use. The answer comes with a range, and that range grows wider the further normal use is from the test conditions.

## When to use it

- Units last years at normal conditions and you need a life estimate in a few months.
- The failure mechanism is known to speed up with one stress (temperature, voltage, humidity, load) without changing its nature.
- You want to compare designs or suppliers on life, not just on pass or fail.
- You need the acceleration factor of a burn-in or a qualification test.

## How it works

The analysis has two parts: a life distribution at each stress level (usually Weibull or lognormal, with the same shape at every level) and a **life-stress relationship** for the scale parameter.

For temperature-driven chemical mechanisms (electrolyte loss, diffusion, corrosion), the standard choice is the **Arrhenius** model. With T in kelvin, Boltzmann's constant k = 8.617 × 10⁻⁵ eV/K and an activation energy Eₐ in electron-volts:

```formula
η(T) = A · exp( Eₐ / (k · T) )
AF = exp[ (Eₐ / k) · (1/T_use − 1/T_test) ]
```

The acceleration factor AF says how many hours at use temperature one test hour is worth. For voltage, pressure or mechanical load, the **inverse power law** is common:

```formula
η(V) = A / Vⁿ        AF = (V_test / V_use)ⁿ
```

Taking logs makes both models linear: ln η = γ₀ + Eₐ · (1/kT), or ln η = γ₀ − n · ln V. The software then fits γ₀, the stress coefficient and the Weibull shape β together by maximum likelihood, using failures and censored units (survivors) from every stress level. This is [regression with life data](learn:regression-with-life-data) with one stress variable.

Good practice for the test plan:

- Use at least three stress levels, so you can see whether the relationship holds.
- Put more units at the lowest stress, the one closest to use, because it carries the most weight in the extrapolation.
- Keep the highest stress below the point where a new failure mechanism appears (a melted seal, a different chemistry).

## Example

A drive maker qualifies an electrolytic capacitor that runs at 55 °C inside the enclosure. Ten capacitors are tested at each of 85, 105 and 125 °C for 3,000 hours. A capacitor fails when its capacitance drops 20%. Hours to failure (+ marks a unit still good at 3,000 h):

| Temperature | Hours |
| --- | --- |
| 85 °C | 1,140; 1,460; 1,920; 2,510; 2,800; 3,000+ (5 units) |
| 105 °C | 730; 1,260; 2,030; 2,290; 2,670; 2,690; 2,810; 3,000+ (3 units) |
| 125 °C | 150; 610; 630; 650; 700; 830; 860; 1,050; 1,450; 1,930 |

The Arrhenius-Weibull model, fitted by maximum likelihood to all 30 units:

| Estimate | Value | Approximate 95% CI |
| --- | --- | --- |
| Weibull shape β | 1.97 | – |
| Activation energy Eₐ | 0.444 eV | 0.236 to 0.653 eV |
| Scale η at 55 °C | 18,240 h | – |
| B10 at 55 °C | 5,820 h | 2,050 to 16,500 h |

The acceleration factor from 125 °C to 55 °C:

```formula
AF = exp[ (0.444 / 8.617×10⁻⁵) · (1/328.15 − 1/398.15) ] = 15.8
```

so one hour at 125 °C is worth about 16 hours at 55 °C. From 105 °C the factor is 8.0.

```chart
{"type": "bar", "title": "Estimated B10 life of the capacitor by temperature", "categories": ["55 °C (use)", "85 °C", "105 °C", "125 °C"], "values": [5816, 1559, 728, 367], "yLabel": "B10 life (hours)"}
```

The B10 life at use, about 5,800 hours, is only about 0.66 years of continuous operation. If the drive runs around the clock and needs a 5-year life, this capacitor is not good enough, even at the upper confidence bound of 16,500 hours.

## How to read the results

### In plain words

Each hour at 125 °C wore the capacitors about as much as 16 hours at their normal 55 °C. Taking all 30 test parts together, one capacitor in ten would fail by about 5,800 hours of normal use, well under a year of running day and night. Allowing for the uncertainty of a small test, that figure could be anywhere from about 2,050 to 16,500 hours. Even the hopeful end is far short of a five-year life, so this capacitor is not good enough for the drive.

### The details

- **Check that the shape is the same at every stress.** Fit each temperature on its own first; if the probability plots have clearly different slopes, the mechanism changes with stress and the extrapolation is not valid.
- **Compare Eₐ with known values for the mechanism.** If the estimate is far from what similar parts show, look for a new failure mode at the highest stress.
- **Read the interval, not just the estimate.** The B10 interval spans a factor of eight here, because 55 °C is far below the test range. Each step of extrapolation widens it.
- **Use the lower bound for decisions.** A design review should ask whether the lower confidence bound on B10 meets the requirement.

## Common mistakes

- **Assuming an activation energy.** Values such as 0.7 eV are often copied from handbooks; the true value for your part can be quite different, and life estimates are very sensitive to it.
- **Using Celsius in the Arrhenius equation.** The temperature must be in kelvin (°C + 273.15).
- **Stressing too hard.** At extreme stress the part may fail by a mechanism that never occurs in use, and the model then predicts nonsense.
- **Ignoring the survivors.** The censored units at 85 °C carry most of the information about low-stress life.

## Frequently asked questions

### What is a typical activation energy?

It depends on the mechanism; published values for electronic failure mechanisms range from a few tenths of an eV to more than 1 eV. Estimate it from your own test at three or more temperatures whenever you can.

### Can I use only two stress levels?

You can fit the model, but you cannot check whether the life-stress relationship is straight. Three or more levels let you see curvature or a change of mechanism.

### What about humidity or combined stresses?

Models such as Peck's (temperature and humidity) or the generalized Eyring model add a second stress term. They are fitted the same way, with one coefficient per stress, but need more test cells.

### Should I use Weibull or lognormal?

Fit both and compare the probability plots and log-likelihoods at each stress level, as in [reliability distribution analysis](learn:reliability-distribution-analysis). Pick the one that fits and matches the physics; when it is unclear, report both answers.
