---
title: Machining line simulator: practice control charts
description: A guided run on StatLab's virtual lathe: sample shafts, chart them, stop when the chart says so, and see what over-adjusting does. Free, in your browser.
slug: simulator-machining-line
category: spc
tools: help.simulators
related: control-charts-explained, xbar-r-chart, common-vs-special-cause-variation, special-cause-tests, simulator-gage, simulator-catapult
updated: 2026-12-25
---

The **machining line simulator** is a virtual lathe that turns one shaft a minute for two shifts. You take samples, StatLab writes them into your worksheet, and you chart them with the same commands you would use at work. Somewhere in the run something may go wrong: an insert chips, a tool wears, the second shift sets the lathe its own way. You decide when to stop and look. At the end the simulator tells you what really happened, and how many bad shafts your decisions cost or saved.

## In plain words

Imagine learning to drive on a closed track: the car is real enough to teach you, and nobody gets hurt. This is a closed track for running a machine. The lathe makes shafts that are all a little different, as every real machine does. Most of the time those differences mean nothing, and touching the machine only makes things worse. Once in a while something really changes, and every minute you wait makes more bad shafts.

The skill is telling the two apart. A control chart does it: it draws your samples in the order you took them, between two lines, the control limits, which mark how far the samples wander on ordinary days, when nothing has changed. While the points stay between the lines, leave the machine alone. When a point crosses a line, stop and look for the reason.

## When to use it

- Before you put your first control chart on a real machine, to make your mistakes where they are free.
- In a class: give everyone the same process number, and everyone meets the same lathe. What differs is what each person did.
- To settle an argument about adjusting after every sample: run the same process number twice, once each way, and compare.

## How it works

Open Help › Simulators and choose Machining line. The process number fixes everything that is hidden, down to the luck of each shaft, so the same number always gives the same process. Each shaft comes out as

```formula
x(i) = 20 + offset + Σ causes(i) + σ·z(i)
```

in millimeters, rounded to a micrometer. σ lies between 0.0055 and 0.0070 mm for each process number, z(i) is a standard normal draw, and the drawing asks for 19.975 to 20.025 mm. The offset is the one you dial in.

| Cause | What it does | Easy | Medium | Hard |
| --- | --- | --- | --- | --- |
| Setup, chipped insert or second shift | Moves every shaft from then on | 2.5 to 3.5σ | 1.5 to 2.5σ | 0.8 to 1.5σ |
| Tool wear | Adds more with every shaft, per 100 shafts | 1 to 1.3σ | 0.5 to 0.8σ | 0.25 to 0.4σ |
| New material lot | Multiplies the scatter | 2.2 to 2.6 | 1.7 to 2 | 1.4 to 1.6 |
| How many in a run | | 1 | 1 or 2 | 0 to 3 |

Stopping takes 15 minutes. If something is wrong, you find it and it is put right; if nothing is, you have lost a quarter of an hour.

## Example

Follow this run on your own screen. Every number below comes out the same on yours.

1. Open Help › Simulators › Machining line. Type the process number **51**, choose **Medium**, 5 shafts in each sample and a sample every 20 shafts. Press Start.
2. Press **Next 5 samples** five times. The Diameter column fills up with 125 shafts.
3. Chart them: Stat › Control Charts › Variables charts for subgroups › Xbar-R chart, with Diameter as the data and the Sample column as the subgroups. Under the known values, give the mean 20, since that is where the lathe should run.
4. Take one sample at a time and look at the chart after each. It redraws itself.
5. When a point crosses a limit, press **Stop and look for a cause**. Then take the samples left, and press **End and show the truth**.

```chart
{"type": "control", "title": "Xbar chart of the first 28 samples of process 51", "y": [20.0032, 20.0074, 19.9944, 19.9960, 19.9970, 20.0002, 19.9984, 20.0004, 20.0010, 20.0018, 20.0072, 20.0020, 19.9944, 19.9976, 19.9960, 19.9994, 19.9948, 20.0070, 20.0008, 19.9982, 19.9988, 20.0046, 19.9970, 20.0058, 20.0022, 20.0022, 20.0044, 20.0108], "center": 20, "ucl": 20.00962, "lcl": 19.99038, "xLabel": "Sample", "yLabel": "Mean diameter (mm)"}
```

Now the other lesson. Start a new run with the process number **3**, **Hard**, 1 shaft in each sample and a sample every 10 shafts. Tick **Correct the setting after every sample by all it was off**, take samples until the shifts end, and show the truth.

## How to read the results

### In plain words

For 27 samples the points wander between the lines, and the right thing to do is nothing. Sample 28 averages 20.0108 millimeters, above the upper line at 20.0096. You stop, and there it is: the insert chipped at shaft 541. You were turning shaft 560, so only 20 shafts came from the chipped insert, and 1 of them was bad. Had nobody been watching, the two shifts would have ended with 20 bad shafts instead of 1.

In the second run nothing went wrong all day. The lathe left alone would have made no bad shafts. But you moved the setting 92 times, each time to answer a difference that was only luck, and the shafts ended up scattered 1.40 times as much, with 3 of them bad. The care was real and it did harm. That is why the chart comes first and the adjustment second.

### The details

The limits come from the average range of the samples, 0.01668 mm, so σ̂ = R̄/d₂ = 0.00717 mm (the true σ of this process is 0.00687 mm), and 20 ± 3σ̂/√5 gives 19.99038 and 20.00962 mm. The chipped insert moved the center by 2.05σ. With n = 5, any one sample signals such a shift with probability 0.9437, so the chart needs 1.1 samples on average. On a chart of single shafts the same shift would wait far longer, which is why samples of four or five are the custom.

The standard deviation of the 940 shafts turned was 0.00698 mm, against 0.00974 mm for the same shafts had nobody stopped the lathe.

The second run is the classic funnel experiment. Moving the setting by the whole distance of the last shaft from the target adds that shaft's own noise to the next ones. Two independent noises of the same size add up to a standard deviation √2 = 1.41 times as large, and this run gave 0.00918 mm against 0.00656 mm, 1.40 times.

## Common mistakes

- **Adjusting to the last sample.** It feels careful and it adds scatter. Adjust when the chart shows a change, and by the average of several samples.
- **Taking the limits from a stretch that already holds the change.** Wide ranges or a shifted mean hide it. Use the first two hours, or a mean you know, as here.
- **Reading the drawing's limits as the chart's.** Shafts were still inside the drawing when sample 28 signaled. That is the point: you hear about it before the customer does.
- **Judging by one run.** At the hard level a small change can hide for hours by plain luck. Try several process numbers.

## Frequently asked questions

### Is the data real?

No. It is simulated from a formula you can read above, with changes the size real lathes have. The practice is real: the samples, the chart and the decision are the ones you would face at a machine.

### Can a whole class work on the same process?

Yes. Give everyone the same process number, level, sample size and spacing. The hidden events and the luck of every shaft are then the same for all, so any difference in the final count of bad shafts is down to decisions.

### Why does the chart change when I take another sample?

StatLab keeps results up to date with the worksheet. The new shafts go into the same columns, so the chart is worked out again with them.

### What if I stop and nothing is wrong?

You lose 15 minutes, as you would at work, and the debrief counts it as a false alarm. With 3-sigma limits that happens on about 3 samples in 1,000 when nothing has changed.
