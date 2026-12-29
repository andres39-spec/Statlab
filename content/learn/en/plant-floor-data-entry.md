---
title: Plant-floor data entry: a control chart run by the operator
description: How to turn a tablet into a station where the operator keys in readings and a live control chart raises an alarm, with a worked shift at a lathe.
slug: plant-floor-data-entry
category: data
tools: data.plant-floor
related: what-is-spc, i-mr-chart, special-cause-tests, pre-control, spc-implementation-guide, control-plan
updated: 2026-12-25
---

**Plant-floor data entry** turns a tablet, a phone or an old laptop beside a machine into a station. The operator types or taps each reading, or a gauge types it, and sees at once a live chart and, when something has changed, an alarm in words. What was found and what was done go into the worksheet beside the reading. An engineer sets the station up once; everything stays on that device, with or without internet.

## In plain words

A chart drawn at the end of the week tells you what went wrong last Tuesday. A chart that grows with each part tells you now, while the part, the tool and the person who saw it are still there. This screen keeps such a chart for you. The operator only enters what the gauge shows. The screen says either "No alarm. Go on." or what looks unusual, and then asks two questions: what did you find, and what did you do? It is like the warning light on a car's dashboard, with a notebook beside it: the light says when to look, and the notebook remembers what it was.

## When to use it

- Someone measures or counts parts beside the machine, on paper or in a spreadsheet, and the chart comes later or never.
- The process has been studied enough to know what to do when it changes. An alarm with no reaction teaches people to ignore alarms; write the reactions in the [control plan](learn:control-plan) first.
- The gauge can be read in seconds, or sends its reading as if it were a keyboard.

One station keeps one chart. For several characteristics, keep a project for each, or enter them in the worksheet and chart them from the Stat menu.

## How it works

**The chart** is the ordinary one: [I-MR](learn:i-mr-chart), [Xbar-R](learn:xbar-r-chart), [Xbar-S](learn:xbar-s-chart), [P](learn:p-chart), [NP](learn:np-chart), [C](learn:c-chart), [U](learn:u-chart) or [Pre-Control](learn:pre-control). The same engine that draws it from the Stat menu works out its limits and tests here.

**The limits** can come from three places, and stay fixed once they are set:

- **The station's first points.** The station waits for as many as you say (20 by default), works out the limits once and holds every later point to them. Limits worked out again after each point would follow a drifting process and never catch it.
- **Readings already in the worksheet**, such as last month's study.
- **Known values** of the mean and the standard deviation (or of the share or rate, for counts).

**The alarms** are a point past a limit (test 1), nine in a row on one side (test 2), two of three points far out (test 5) and four of five leaning one way (test 6), unless you choose others. The four together find a jump, a slow drift and a lasting shift. Each test added also stops a steady process more often for nothing:

| Tests on | False alarms in a steady process | Points to notice a shift of 1 σ |
| --- | --- | --- |
| 1 | about 1 in 370 points | about 43 |
| 1 and 2 | about 1 in 215 | about 17 |
| 1, 2, 5 and 6 | about 1 in 110 | about 10 |

(Simulated averages for single readings from a normal distribution.) Tests 3, 4, 7 and 8 look for patterns an operator can seldom act on at the machine, so they start off. On the moving range of an I-MR chart only test 1 raises an alarm: two ranges in a row share a reading, so they run high or low together even when nothing has changed.

**Out of specification is a different matter** and is said apart. A part beyond the drawing must be set aside whether or not the process changed; a process can change while every part is still good. The screen marks each alarm **Chart** or **Specification**.

**An alarm waits for its answer.** Entry goes on meanwhile. Once the answer is written, the tests that count points in a row start again after that point, so one shift does not raise the same alarm on every reading that follows.

**A reading nobody would expect** is asked about before it is written: one more than 8 standard deviations from the center, or a whole tolerance past the specification. When moving the decimal mark gives an ordinary reading, the station offers it. It never throws a reading away without asking: until someone answers, that reading and the ones after it are kept with the project, and the station stays open.

## How to do it in StatLab

1. Choose **Data › Plant-floor data entry…**. Say what is measured and its unit, choose the chart and give the specification if there is one.
2. Say where the limits come from. Under **Tests that raise an alarm** and **Answers to an alarm**, change the usual lists if you need to: the causes and actions are what the operator will pick from.
3. Add other things to record, one a line, such as `Operator: Ana, Luis, Marta` or `Lot`.
4. Press **Open the station** and hand the tablet over.

On the station's screen, the operator enters a reading with the keypad, a keyboard or a gauge, and **Enter**. A comma and a point both mark decimals. For counts, **+** and **−** count defects one by one, and a sample with none is typed as 0. **Undo last reading** takes back a mistake. **Alarm sound** turns a sound on or off, and the screen stays awake while the station is open, where the browser allows it.

Every reading goes into the worksheet at once with its time, so nothing is lost if the battery dies: the station comes back where it was when the page opens again. **Send the chart to Output** makes the chart an ordinary result, with its explanations, for the shift report. **Exit** goes back to StatLab with all the data.

## Example

A CNC lathe turns pins with a diameter of 8.00 ± 0.05 mm. The operator measures one every 15 minutes with a digital micrometer that types into the tablet. The station is an I-MR chart whose limits come from its first 20 readings:

8.002, 7.996, 8.005, 7.999, 8.008, 7.994, 8.001, 8.004, 7.997, 8.000, 8.006, 7.993, 8.003, 7.998, 8.007, 8.001, 7.995, 8.002, 7.999, 8.004 mm

At the twentieth, the station works out a mean of 8.0007 mm and a standard deviation of 0.00625 mm, so the limits are 7.982 and 8.019 mm, and holds them. Then the shift goes on:

| Reading | Diameter (mm) | What the station said | What the operator wrote |
| --- | --- | --- | --- |
| 21, 22 | 8.003, 7.999 | No alarm | |
| 23 | 8.024 | Reading 23 is unusually high; readings 22 and 23 are unusually far apart | Chips in the chuck; cleaned it |
| 24 | 80.02, then 8.002 | Is 80.02 right? It was 8.002 | |
| 25 to 29 | 7.998, 8.005, 8.008, 8.010, 8.012 | No alarm | |
| 30 | 8.011 | 4 of the last 5 readings lean toward the top line | Tool worn; changed the insert |
| 31, 32 | 8.001, 7.997 | No alarm | |

```chart
{"type": "control", "title": "Pin diameter through the shift", "y": [8.002, 7.996, 8.005, 7.999, 8.008, 7.994, 8.001, 8.004, 7.997, 8.0, 8.006, 7.993, 8.003, 7.998, 8.007, 8.001, 7.995, 8.002, 7.999, 8.004, 8.003, 7.999, 8.024, 8.002, 7.998, 8.005, 8.008, 8.01, 8.012, 8.011, 8.001, 7.997], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, "1", null, null, null, null, null, null, "6", null, null], "center": 8.0007, "ucl": 8.0195, "lcl": 7.9819, "xLabel": "Reading", "yLabel": "Diameter (mm)"}
```

## How to read the results

### In plain words

Both alarms came while every pin was still good: the largest, 8.024 mm, is well inside the 8.05 mm the drawing allows. That is the point of the chart. The first alarm was a sudden jump, and the operator found chips in the chuck. The second was a slow creep: no single reading looked odd, but four of the last five sat high, and the tool was worn. Without the chart, the creep would have gone on until pins came out too large. The question about 80.02 saved a wrong reading from the record: the decimal mark had slipped.

### The details

- **Reading 23 fails test 1 on both charts.** 8.024 is above the upper limit of 8.0195, and its moving range of 0.025 is above the range's limit of 0.0230. The screen gives both as one alarm, since one cause explains them.
- **Reading 30 fails test 6.** Readings 27 to 30 are more than 1 σ above the center (8.0007 + 0.00625 = 8.0070 mm), four of the last five. Test 1 alone would have said nothing.
- **The limits did not move.** Worked out again with the high readings among them, they would have widened and made the next creep harder to see.
- **The answers are data.** The columns Found and Done stand beside the readings. A [Pareto chart](learn:pareto-chart) of Found at the end of the month says what to fix for good.

## Common mistakes

- **Using specification limits as the chart's limits.** The chart then stays silent until parts are bad. The specification has its own alarm.
- **Taking the first 20 readings from an unsettled process.** Limits from a machine that was still warming up are too wide. When a point among the first ones stands out from the limits it helped set, the station says so: find out why, and set the limits again from a steady stretch.
- **Turning on all eight tests.** People stop looking at an alarm that is usually false.
- **Answering "nothing to do" every time.** It is an honest answer once. If it is the usual one, the tests, the limits or the reactions need a second look.
- **Leaving the only copy on the tablet.** Autosave lives in that browser. Save the project file at the end of the shift.

## Frequently asked questions

### Does it work without internet?

Yes. After StatLab has opened once in that browser, the station, the chart and the alarms all work offline, and nothing is sent anywhere.

### Which gauges can send readings?

Any that acts as a keyboard: most wireless and USB gauge interfaces have such a mode, which types the number and then Enter. A unit after the number, or a channel before a signed number, is understood.

### Why did the same shift not raise the alarm again?

A run that goes on past its alarm says nothing new until the alarm is answered. After the answer, the tests that count points in a row begin again, so a shift that was not corrected raises a new one within a few points.

### Can I change the setup later?

Yes. **Setup…** opens it with everything filled in. The station goes on with the same columns, and keeps its limits unless you choose others. Readings entered before a change to the tests or the limits are not judged again.

### Can several stations share one chart?

No. Each device keeps its own project. Bring the data together by exporting each worksheet, or send the project files to whoever keeps the records.
