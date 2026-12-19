---
title: Stack columns: turn wide data into one column with groups
description: How to stack columns in StatLab so that values from several columns sit in one column with a group column beside it, the layout most graphs and tests expect.
slug: stack-columns
category: data
tools: data.stack
related: unstack-column, two-sample-t-test, one-way-anova, boxplot, import-data
updated: 2026-12-02
---

**Stacking** puts several columns one under the other in a single new column, and can add a second column that says which original column each value came from. It turns *wide* data, with one column per group (*Before*, *After*; *Supplier A*, *Supplier B*, *Supplier C*), into *stacked* data, with one column of values and one column of group names. Most statistical tools, from a [boxplot](learn:boxplot) by group to [one-way ANOVA](learn:one-way-anova), work best with the stacked layout.

## In plain words

Data often arrive with one column per group, such as one column for the old fixture and one for the new. Most analyses want them stacked instead: one column with all the values and a second column that says which group each value came from, like pouring several labeled jars into one bowl while keeping a tag on every spoonful. Stacking does that in one step.

## When to use it

- Data arrives with one column per machine, cavity, supplier or condition, and you want to compare the groups in one graph or test.
- You have *Before* and *After* columns from an improvement trial with different numbers of parts.
- You want to add a new group later by typing rows at the bottom, rather than by adding a column.
- You want a single column of all the values to describe the whole population, with the group still recorded beside each value.

The reverse, splitting one column into a column per group, is [Unstack column](learn:unstack-column).

## How to do it in StatLab

1. Select a cell in one of the columns to stack, or select several columns. The dialog starts from your selection.
2. Choose **Data › Stack columns…**.
3. Under **Columns to stack**, choose the columns. Hold <kbd>Ctrl</kbd> (<kbd>⌘</kbd> on a Mac) or <kbd>Shift</kbd> to choose several. They are stacked in worksheet order, left to right.
4. Set **Name of the stacked column**. It is *Stacked* unless you change it.
5. Keep **Also store which column each value came from** checked to get the group column, and set **Name of that column** (*Source* by default).
6. Press **OK**. The new columns go after the last column in use. Results records how many columns were stacked and where, and <kbd>Ctrl</kbd>+<kbd>Z</kbd> undoes it.

What goes into the new columns:

- The values of the leftmost chosen column, then the next one, and so on, top to bottom.
- The group column holds each value's column name (or its label, such as C2, if the column has no name).
- Columns can have different lengths. A column ends at its last value, so blank cells below it are not stacked; missing values (\*) inside a column are stacked as missing.
- The original columns stay as they were.
- Stacking numbers with text gives a text column, since one column holds one type.

## Example

A machining cell suspects its shaft-holding fixture causes runout. It measures total runout (mm) on six shafts with the old fixture and five with a new one, and records them side by side:

| C1 Old fixture | C2 New fixture |
| --- | --- |
| 0.42 | 0.31 |
| 0.38 | 0.27 |
| 0.45 | 0.33 |
| 0.41 | 0.29 |
| 0.47 | 0.34 |
| 0.36 | |

In **Data › Stack columns…** the engineer chooses both columns, names the stacked column *Runout (mm)*, keeps **Also store which column each value came from** checked and names that column *Fixture*. Results: *Stacked 2 columns into C3.*

After:

| C1 Old fixture | C2 New fixture | C3 Runout (mm) | C4-T Fixture |
| --- | --- | --- | --- |
| 0.42 | 0.31 | 0.42 | Old fixture |
| 0.38 | 0.27 | 0.38 | Old fixture |
| 0.45 | 0.33 | 0.45 | Old fixture |
| 0.41 | 0.29 | 0.41 | Old fixture |
| 0.47 | 0.34 | 0.47 | Old fixture |
| 0.36 | | 0.36 | Old fixture |
| | | 0.31 | New fixture |
| | | 0.27 | New fixture |
| | | 0.33 | New fixture |
| | | 0.29 | New fixture |
| | | 0.34 | New fixture |

C3 holds all eleven runouts and C4 says which fixture produced each. The blank cell at the bottom of *New fixture* was not stacked: that column simply ends after five values. This layout is ready for a boxplot of Runout by Fixture or a [2-sample t-test](learn:two-sample-t-test):

```chart
{"type": "boxplot", "title": "Shaft runout by fixture", "groups": [{"name": "Old fixture", "values": [0.42, 0.38, 0.45, 0.41, 0.47, 0.36]}, {"name": "New fixture", "values": [0.31, 0.27, 0.33, 0.29, 0.34]}], "yLabel": "Runout (mm)"}
```

The old fixture's runouts average 0.415 mm and the new one's 0.308 mm, and the two groups do not overlap. A formal test would tell you how sure you can be, but the graph already says where to look.

## How to read the results

### In plain words

The new runout column holds all eleven values, and the fixture column beside it says which fixture made each one; the blank at the bottom of the new fixture's column was not carried over. Check that the count adds up, here 6 plus 5 makes 11, and that the group column shows each name in one block. If the stacked column is marked as text, one of the original columns held text: fix it there and stack again. The data are now ready for a boxplot by fixture, which already shows the new fixture's runouts all lower than the old one's.

### The details

- **Count the rows.** The stacked column should have as many values as the chosen columns together (here 6 + 5 = 11). Fewer means a column ended earlier than you thought.
- **Check the group column.** It should show every group name, each in one block, in the order of the columns in the worksheet.
- **Check the type.** A stacked column of measurements labelled -T (text) means one of the columns contained text. Fix it in the source column, then stack again.

## Common mistakes

- **Stacking columns measured in different units.** Stacking diameters in mm with diameters in inches gives a column that means nothing. Convert first with the [calculator](learn:calculator).
- **Stacking paired data and forgetting the pairs.** If *Before* and *After* are the same parts measured twice, the stacked layout loses which rows belong together. For a [paired t-test](learn:paired-t-test), keep the two columns side by side, or add a part column before stacking.
- **Leaving the group column out.** Without **Also store which column each value came from**, you get one column of values with no way to tell the groups apart. Keep it checked unless you really want one pooled column.
- **Mixing text into numbers.** A single `n/a` in a source column makes the stacked column text. Clear it or use \* for missing.

## Frequently asked questions

### Can the columns have different numbers of values?

Yes. Each column contributes the values it has. Missing values (\*) inside a column are carried over as missing.

### Does stacking delete the original columns?

No. They stay as they were. Delete them with **Data › Delete columns** if you no longer need them.

### What if a column has no name?

The group column then holds its label, such as C2. Name your columns before stacking to get readable group names.

### How do I get back to one column per group?

Use **Data › Unstack column…** on the stacked column, with the group column as **Groups (subscripts)**.
