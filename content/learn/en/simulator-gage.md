---
title: Gauge simulator: practice gage R&R and linearity studies
description: Measure virtual pins with a gauge that hides its faults, run a gage R&R in StatLab, and compare its answer with the truth. A guided exercise, free.
slug: simulator-gage
category: msa
tools: help.simulators
related: gage-rr-crossed, gage-linearity-and-bias, measurement-system-analysis-explained, gage-study-worksheet, simulator-machining-line, simulator-catapult
updated: 2026-12-25
---

The **gauge simulator** gives you a set of pins, a few people and an instrument that you don't know much about. You choose how many pins, people and trials; StatLab takes the readings and writes them into your worksheet; you run the study with the usual command. Then the simulator does what no real gauge can do. It tells you the pins' true sizes and each person's habits, so you can see how close your study came.

## In plain words

Suppose you weigh yourself three times and get three numbers. You haven't changed, so the difference is the scale. Now ask a friend to read the needle: they stand to one side and read a little higher. And the scale itself may be two kilos off for everybody, which no amount of repeating will tell you.

Every gauge in a plant has these three troubles: its own scatter, the people, and an error that is the same every time. A gage study separates the first two. The third needs something whose size you already know. In this simulator you meet all three, make your best judgment, and then lift the lid and look.

## When to use it

- Before your first real study, to learn what its numbers look like when you know the right answer.
- To see how far a study can be from the truth with 2 people, or 5 pins, before you decide how large yours should be.
- In a class: with the same process number, everyone has the same instrument, the same pins and the same people.

## How it works

Open Help › Simulators and choose Gauge. A reading is

```formula
y = x + b + λ(x − 25) + o(j) + σ·f(j)·z
```

rounded to the instrument's step. x is the pin's true size, b the error everyone gets, λ how that error changes with size, o(j) what person j adds and f(j) how much more or less that person scatters, and z is a standard normal draw. The pins' sizes scatter by 0.018 mm around 25.000 mm, and the drawing accepts 24.940 to 25.060 mm.

| Instrument | Scatter σ (mm) | People, typical habit (mm) | Smallest step (mm) |
| --- | --- | --- | --- |
| Good | 0.0010 to 0.0014 | 0.0004 | 0.001 |
| Average | 0.0024 to 0.0030 | 0.0018 | 0.001 |
| Poor, worn | 0.0065 to 0.0080 | 0.0020 | 0.005 |
| Poor, held differently | 0.0026 to 0.0034 | 0.0080 | 0.001 |

Every instrument also has an error of 0.001 to 0.006 mm for everybody, and a slope of up to 0.08. Hand the pins over in order rather than shuffled, and people remember: each later reading leans six tenths of the way toward that person's first.

## Example

Follow it on your own screen; the numbers come out the same.

1. Open Help › Simulators › Gauge. Type the process number **14**, leave **Let the number decide**, and choose the gage R&R study with 10 pins, 3 people and 3 times each, in random order. Press **Measure**: 90 readings go into the columns Pin, Person, Trial and Reading.
2. Run Stat › Quality Tools › Gage study › Gage R&R (crossed) with Pin as the parts, Person as the operators and Reading as the measurement. The limits are 24.94 and 25.06.
3. Write down what you would do: keep the gauge, train the people, or buy another one.
4. Press **End and show the truth**.
5. Press **New run**, keep the process number 14, and choose the **Master pins**. Ana reads five pins of known size ten times each. Run Gage linearity and bias, with the master sizes as the reference.

| Source | StdDev (mm) | %Study Var | %Tolerance |
| --- | --- | --- | --- |
| Total gage R&R | 0.00559 | 32.94 | 27.97 |
| Repeatability | 0.00277 | 16.29 | 13.83 |
| Reproducibility | 0.00486 | 28.63 | 24.31 |
| Pin | 0.01604 | 94.42 | 80.18 |

## How to read the results

### In plain words

The gauge's scatter is about a third as wide as the scatter of all the readings, 32.94 percent. The usual advice is to act above 30, so this gauge is not good enough to sort these pins. The truth, 32.3 percent, says the same.

Now look at where the scatter comes from. The gauge repeats itself well. It is the people who differ, and the biggest difference is one person: Bruno reads 0.008 millimeters higher than the other two. A new instrument would have cost money and changed nothing. One agreed way of holding this one fixes most of it.

Then the surprise. The gauge also reads too high for everybody, by about 0.006 millimeters on average, and the study never mentioned it. It couldn't, because it only compares readings with each other. The master pins show it: in Ana's hands the readings sit 0.0032 millimeters too high on average, and further off on the small pins than on the large ones.

### The details

The interaction between pins and people has p = 0.436, so it is pooled and the error's mean square rests on 78 degrees of freedom. The simulator has no interaction built in, so a study that finds one has found chance. The number of distinct categories is 4, below the usual 5.

The true standard deviations are 0.00298 mm for repeatability, 0.00453 mm for reproducibility and 0.01589 mm for the pins. Reproducibility rests on only 2 degrees of freedom with three people, so expect that estimate to move most from one process number to the next.

In the linearity study the bias falls from 0.00452 mm at 24.94 to 0.00192 mm at 25.06 on the fitted line. The slope is −0.02167 with p = 0.046, against a true λ of −0.0235. The average bias of 0.00322 mm has p < 0.001; its true value in Ana's hands is 0.00419 mm.

## Common mistakes

- **Trusting a good gage R&R to mean correct readings.** It says that people and repeats agree with each other. They can agree on the wrong number.
- **Buying a gauge before asking where the scatter comes from.** When reproducibility is the larger share, the method needs work, not the instrument.
- **Measuring the pins in order.** People remember, and the gauge looks better than it is. Run the same number both ways and compare the repeatability.
- **Taking one study as the last word.** Change the process number a few times and see how much the percent moves with the same kind of gauge.

## Frequently asked questions

### Why does my study differ from the truth?

It rests on a sample: 90 readings, 10 pins, 3 people. The study's 32.94% against the true 32.3% is a close one. With fewer people the gap is often much wider, and the simulator is a good place to see that.

### Which instrument will I get?

If you let the number decide, the process number picks a good, an average or a poor one. You can also choose, to see what each looks like in a study.

### Can I use other commands on the same readings?

Yes. The readings are ordinary columns. Try the [gage run chart](learn:gage-run-chart) first, to see Bruno's readings sit above the others, and [EMP](learn:emp-crossed) for another way to judge the same data.
