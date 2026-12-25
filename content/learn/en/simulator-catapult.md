---
title: Catapult simulator: practice design of experiments
description: Shoot a designed experiment with StatLab's virtual catapult, find which settings move the ball, and land it on the target. A guided exercise, free.
slug: simulator-catapult
category: doe
tools: help.simulators
related: doe-explained, factorial-design, response-optimizer, interaction-plot, effects-plots, simulator-machining-line, simulator-gage
updated: 2026-12-25
---

The **catapult simulator** is a bench catapult with six settings: the pull angle, the angle where the arm stops, the height of the hook, the tension of the band, the place of the cup and the ball. Each shot lands somewhere across the floor, a little differently every time. Your job is to land the ball on a target. You plan an experiment, shoot it, let StatLab find what each setting does, and aim.

## In plain words

Think of learning a new oven. You could change the temperature, then the time, then the rack, one at a time, and never notice that a hotter oven needs a much shorter time. Or you could plan a handful of bakes that change several things at once in a set pattern, and learn how they work together.

The catapult is that oven, with nothing to burn. A planned set of shots, called a designed experiment, tells you which settings move the ball, by how much, and which ones need each other. Then you ask for the settings that land it at 240 centimeters, shoot, and find out whether you understood it.

## When to use it

- To practice the whole path of an experiment in 15 minutes: plan, run, analyze, predict, confirm.
- In a class, in place of a wooden catapult: with the same process number everyone has the same machine and the same target.
- To compare designs: shoot a half fraction, a full factorial and a [response surface design](learn:response-surface-design) on the same machine, and see what each one finds.

## How it works

Open Help › Simulators and choose Catapult. The distance comes from mechanics, not from an equation made up for the lesson. The arm turns 10 cm above the floor. The band, hooked on a post 10 cm in front of the pivot, holds the arm 12 cm along it, so its length at arm angle θ, with the hook at height h, is

```formula
L(θ) = √((0.12·cos θ − 0.10)² + (0.12·sin θ − h)²)
```

It pulls with T + k(L − 0.15) newtons, where T is the tension you set. Between the pull angle and the stop angle it gives the arm its energy, and a share η of that reaches the arm and the ball:

```formula
E = T(Lp − Ls) + k·((Lp − 0.15)² − (Ls − 0.15)²)/2
ω = √(2ηE / (J + m·r²))
```

The ball, on the cup at a distance r along the arm, leaves at speed r·ω, at the stop angle less 90 degrees, and flies against the air. Each shot then scatters: its speed by 0.8%, its angle by 0.4 degrees and the tape by 1 cm, as standard deviations. The band also tires a little with every shot. The process number sets k, η, the tiring and the target.

| Setting | From | To |
| --- | --- | --- |
| Pull angle (degrees) | 150 | 180 |
| Stop angle (degrees) | 100 | 140 |
| Hook height (cm) | 10 | 20 |
| Band tension (newtons) | 4 | 12 |
| Cup position (cm) | 20 | 30 |
| Ball | Foam | Rubber |

## Example

Follow it on your own screen; the numbers come out the same.

1. Open Help › Simulators › Catapult, type the process number **3** and press Start. The target is at 240 cm.
2. Open Stat › DOE › Factorial design › Create 2-level factorial design. Choose 3 factors in 8 runs: Pull angle from 155 to 175, Band tension from 6 to 10 and Cup position from 22 to 28. Ask for 3 center points and the random seed 1.
3. Back in the simulator, the three columns are already chosen under **Shoot a design**. Press **Shoot every run left**. The 11 distances go into a Distance column beside the design.
4. Run Stat › DOE › Factorial design › Analyze factorial design on Distance.
5. Run Stat › Regression › Response optimizer: Distance should hit a target of 240, between 230 and 250, on the three settings with their interactions.
6. Type the settings it gives, press **Shoot 5 at the target**, and then **End and show the truth**.

| Term | Effect (cm) | p-value |
| --- | --- | --- |
| Pull angle | 74.5 | 0.001 |
| Band tension | 68 | 0.001 |
| Cup position | 65.5 | 0.001 |
| Pull angle × Band tension | 10 | 0.136 |
| Pull angle × Cup position | 9.5 | 0.150 |
| Band tension × Cup position | 12 | 0.094 |

## How to read the results

### In plain words

Eleven shots were enough to learn the machine. Pulling the arm from 155 to 175 degrees sends the ball 74.5 centimeters farther, tightening the band 68 more, and moving the cup outward 65.5 more. Nothing else stood out from the shots' own luck.

The optimizer asks for a pull of about 159.5 degrees, a tension of 9.2 and the cup at 27.3. Many other mixes would land at the same place, so if one of the settings is cheaper to change, start there. The five confirming shots landed at 245, 240, 241, 234 and 235 centimeters, an average of 239, all of them within 10 of the target. That last step is what makes it knowledge rather than a guess.

### The details

The model of three main effects and their two-factor interactions has S = 6.99 cm on 3 degrees of freedom, R² = 99.51% and R²(pred) = 83.98%. The center points show no curvature (p = 0.336), and the lack of fit is not significant (p = 0.299).

The interactions, 10, 9.5 and 12 cm, do not reach 0.05 here. The mechanics says they are real: the energy of the band multiplies the leverage of the cup. Eleven shots simply cannot tell 12 cm from noise with this scatter. Two replicates of the corners leave more degrees of freedom and make each effect's standard error smaller; [power and sample size for designs](learn:sample-size-2-level-factorial-design) says by how much.

The predicted distance at the optimum is 240 cm with a 95% confidence interval from 228.605 to 251.395 cm. In the long run the settings you shot land at 239 cm.

The stop angle was held at 120 in this experiment. The debrief shows what you did not see: the ball flies farthest with the stop near 113 degrees and falls shorter on both sides. A setting you leave out of a design keeps its secrets.

## Common mistakes

- **Shooting the runs in the order of the table.** The band tires, and in standard order that drift lands on the setting that changes slowest. Random order spreads it out.
- **Changing one setting at a time.** You reach the target eventually, and still don't know why. Try it with the same process number and count the shots.
- **Skipping the confirming shots.** The model was fitted to the shots you had. New shots are the test.
- **Aiming outside the levels you shot.** The model only knows what it has seen; past those levels it guesses.

## Frequently asked questions

### How do I name the columns so the simulator finds them?

Name each factor as the simulator names the setting: Pull angle, Stop angle, Hook height, Band tension, Cup position, Ball. Or choose the columns yourself; any names work.

### What happens to the settings I leave out of the design?

They stay where you set them in the panel. In the example the stop angle stays at 120 degrees, the hook at 15 cm and the ball is the rubber one.

### Can I shoot one run at a time?

Yes. **Shoot the next run** shoots them one by one from top to bottom, writing each distance beside its row, as you would at a real bench.
