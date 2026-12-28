---
title: Power and sample size for Plackett-Burman screening designs
description: How to check that a Plackett-Burman screening design can detect the effects you care about: run size, empty columns, center points and power, with an example.
slug: sample-size-plackett-burman-design
category: power
tools: stat.power.plackett-burman
related: screening-design, sample-size-2-level-factorial-design, effects-plots, factorial-design, doe-explained
updated: 2026-12-02
---

**Power and sample size for a Plackett-Burman design** tells you whether a screening experiment with a given number of runs can detect main effects of the size you care about. Plackett-Burman designs come in multiples of 4 runs (12, 20, 24, 28 and so on) and study up to N − 1 factors in N runs. The usual planning questions are which run size to pick, how many factors to put in it, and whether to add center points, all decided before any part is made.

## In plain words

A screening experiment tests many candidate factors in few runs to find the handful that matter, like a quick tasting of a dozen spices to see which ones change a dish. This calculation says whether a plan with a given number of runs has a good chance of noticing an effect of the size you care about, and helps you choose between, say, 12 and 20 runs before any part is made.

## When to use it

- You are planning a [screening design](learn:screening-design) for 5 to 20 factors and want to know if 12 runs are enough.
- You need to justify the choice between 12 and 20 runs, or between more factors and more error degrees of freedom.
- You want to know which effect size the screen can reliably find, so that "not significant" means something.

## How it works

A Plackett-Burman design is an orthogonal 2-level array, so each main effect is the difference between the averages of N/2 runs at the high level and N/2 at the low level, exactly as in a [2-level factorial](learn:sample-size-2-level-factorial-design). With effect size Δ and run-to-run standard deviation σ:

```formula
Var(effect) = 4σ² / N
noncentrality δ = (Δ / σ) √N / 2
df = total runs − factors − (1 if center points) − 1
Power = P( |T′| > t₁₋α/₂, df ),   T′ ~ noncentral t(df, δ)
```

The analysis is a main-effects model. The columns you do not assign to factors carry no effect (if interactions are small), so they become the error estimate. That is the key trade-off in a screen: **every factor you add removes one error degree of freedom**.

| 12-run design | Error df | Δ = 1.5σ | Δ = 2.0σ | Δ = 3.0σ |
| --- | --- | --- | --- | --- |
| 5 factors | 6 | 0.585 | 0.821 | 0.989 |
| 7 factors | 4 | 0.506 | 0.737 | 0.966 |
| 9 factors | 2 | 0.316 | 0.471 | 0.745 |
| 11 factors | 0 | no test | no test | no test |
| 11 factors + 4 center points | 3 | 0.432 | 0.644 | 0.917 |

With 11 factors in 12 runs there is nothing left to estimate the error, and the effects must be judged on a half-normal [effects plot](learn:effects-plots) with Lenth's method instead of t tests.

The power values come from the noncentral t distribution. As a check, 1,000,000 simulated 12-run experiments with 7 factors and one true effect of 2σ (NumPy, seed 5) gave significant results in 73.7% of them, against 0.737 computed.

## Example

A powder coating line has 7 candidate factors for coating thickness: gun voltage, powder flow, air pressure, line speed, gun distance, booth humidity and part pretreatment. Repeat parts at a fixed setting vary with σ ≈ 2 µm. The team wants to find any factor that moves the average thickness by 4 µm (Δ = 2σ), with at least 80% power.

| Plan | Runs | Error df | Power for 4 µm | Power for 3 µm |
| --- | --- | --- | --- | --- |
| 12-run design | 12 | 4 | 74% | 51% |
| 12-run design + 4 center points | 16 | 7 | 84% | 61% |
| 20-run design | 20 | 12 | 98% | 87% |
| 12-run design, replicated | 24 | 16 | 99.6% | 93% |

The plain 12-run design falls short of 80%. Four center points lift it to 84% for 16 runs, because they add error degrees of freedom; they also check for curvature. If the team also cares about 3 µm effects, the 20-run design is the better buy: 87% for 20 runs. The team chooses the 20-run design, which also leaves room to add more factors later without losing the error estimate.

```chart
{"type": "lines", "title": "Power to detect a main effect, 7 factors, α = 0.05", "x": ["0.5", "1.0", "1.5", "2.0", "2.5", "3.0"], "series": [{"name": "12 runs", "y": [0.104, 0.267, 0.506, 0.737, 0.892, 0.966]}, {"name": "20 runs", "y": [0.178, 0.538, 0.868, 0.983, 0.999, 1.0]}, {"name": "24 runs", "y": [0.211, 0.633, 0.931, 0.996, 1.0, 1.0]}], "xLabel": "Effect size Δ/σ", "yLabel": "Power"}
```

## How to read the results

### In plain words

With seven candidate factors, the plain 12-run plan falls short of an 80% chance of noticing a 4 micrometer effect. Adding four center runs lifts it to 84% for 16 runs, and also checks for curvature. If 3 micrometer effects matter too, the 20-run plan is the better buy, with an 87% chance for the 4 micrometer effects, and it leaves room for more factors later. Plan screens for big effects: a factor with a small real effect will often look inactive in 12 runs, so "no effect found" only means something at the size you planned for.

### The details

- **A 12-run screen finds big effects.** Plan it for effects of 2σ to 3σ, not for 1σ effects, which it finds only about a quarter of the time.
- **The number of factors matters as much as the number of runs.** Moving from 7 to 9 factors in 12 runs drops power at 2σ from 74% to 47%.
- **A result of "not significant" is only meaningful at the planned size.** A factor with a true 1σ effect will often look inactive in a 12-run screen.
- **Center points are cheap error degrees of freedom.** They are most useful when the design is nearly saturated.

## Common mistakes

- **Filling every column with a factor.** A saturated design has no error estimate. Keep a few columns empty, add center points, or plan to analyze with a half-normal plot.
- **Ignoring interactions.** In a 12-run design each two-factor interaction is partially aliased with main effects (with weights of ±1/3). Large interactions bias the main effects and inflate the error from the empty columns, which lowers the real power.
- **Using a σ from all production data.** Take σ from repeat parts at one setting, or the screen is planned for the wrong noise.
- **Treating a screen as the last experiment.** A screen picks the few factors worth studying; follow it with a factorial or response surface design on those.

## Frequently asked questions

### Why do Plackett-Burman designs come in multiples of 4?

Orthogonal 2-level arrays, where every column is balanced against every other, exist only when the number of runs is a multiple of 4. Plackett-Burman designs fill the sizes between powers of 2, such as 12, 20 and 28.

### Is a 20-run design better than a 16-run fractional factorial?

For power, slightly: effects have variance 4σ²/N, so 20 runs are a little more precise than 16. The bigger difference is aliasing. A 16-run fraction has complete aliasing in known patterns, while the 20-run design spreads each two-factor interaction over many main effects with partial weights of ±0.2 or ±0.6.

### Can I add runs later if the screen is unclear?

Yes. A fold-over (running the design again with all signs reversed) clears main effects of two-factor interactions and doubles the runs, which also raises power.

### How do I get σ before the experiment?

From repeat measurements at one setting, the residuals of a previous experiment, or a control chart of the process at its usual conditions.
