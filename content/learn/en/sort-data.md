---
title: Sort data by one or more columns, keeping rows together
description: How to sort a worksheet in StatLab by one or more columns, ascending or descending, with text, dates and missing values, and keep rows together.
slug: sort-data
category: data
tools: data.sort
related: subset-worksheet, unstack-column, recode-values, run-chart, descriptive-statistics
updated: 2026-12-02
---

**Sorting** puts the rows of a worksheet in order by the values of one or more columns: smallest to largest diameter, or by line and then by diameter within each line. In a statistics worksheet each row belongs to one part or one sample, so a correct sort moves every column of the row together. Sorting is a way to look at data, find extremes and group rows; it is not a step most analyses need.

## In plain words

Sorting puts the rows of a worksheet in order by one or more columns, such as smallest to largest diameter, or by line and then by diameter within each line, like arranging a deck of cards by suit and then by number. Each row belongs to one part, so a sort moves every column of the row together. It helps you look at the data and find the extremes; most analyses do not need it.

## When to use it

- You want to see the largest and smallest values with the rows they came from: which part, which lot, which operator.
- You want rows grouped by a category, such as line or supplier, before reading them or copying a block to a report.
- You need a list in a fixed order, for example parts in part-number order for a measurement study.
- You want to check for duplicates or typing errors, which often show up next to each other once sorted.

Do not sort data you will chart in time order, such as data for a [run chart](learn:run-chart) or a control chart, unless you can sort it back.

## How to do it in StatLab

1. Select a cell in the column you want to sort by. The dialog starts from it.
2. Choose **Data › Sort…**.
3. Under **Columns to sort**, choose the columns that move. All columns are chosen at first, which keeps every row together. Leave that as it is unless you have a reason.
4. Choose **Sort by** and its **Order** (**Ascending** or **Descending**). To break ties, add up to two **Then by** columns, each with its own order.
5. Press **OK**. Results records the sort, and <kbd>Ctrl</kbd>+<kbd>Z</kbd> undoes it.

How values are ordered:

- **Numbers and dates** in numeric order.
- **Text** the way people read it: upper and lower case sort together, and numbers inside text compare by value, so *Line 2* comes before *Line 10*.
- **Missing values** go last, whether the order is ascending or descending.
- **Ties keep their order.** Rows with equal keys stay in the order they had, so sorting is predictable and repeatable.

## Example

A turning cell runs three lines. An inspector logs eight parts with their part number and diameter (mm). Part 103 could not be measured, so its diameter is missing.

Before:

| C1-T Line | C2 Part | C3 Diameter |
| --- | --- | --- |
| Line 10 | 101 | 12.031 |
| Line 2 | 102 | 12.018 |
| Line 10 | 103 | \* |
| Line 1 | 104 | 12.044 |
| Line 2 | 105 | 12.052 |
| Line 10 | 106 | 12.027 |
| Line 1 | 107 | 12.009 |
| Line 2 | 108 | 12.035 |

She wants each line together, with its largest diameter first. In **Data › Sort…** she keeps all three columns under **Columns to sort**, chooses **Sort by** Line, **Ascending**, and **Then by** Diameter, **Descending**. Results: *Sorted 3 columns by C1-T Line ↑, C3 Diameter ↓.*

After:

| C1-T Line | C2 Part | C3 Diameter |
| --- | --- | --- |
| Line 1 | 104 | 12.044 |
| Line 1 | 107 | 12.009 |
| Line 2 | 105 | 12.052 |
| Line 2 | 108 | 12.035 |
| Line 2 | 102 | 12.018 |
| Line 10 | 101 | 12.031 |
| Line 10 | 106 | 12.027 |
| Line 10 | 103 | \* |

Three details to notice. *Line 10* comes after *Line 2*, because the number inside the text is compared by value. Within Line 10, the missing diameter is last even though the order is descending. And every diameter is still next to its own part number.

## How to read the results

### In plain words

Each line's parts now sit together, largest diameter first, and every diameter is still beside its own part number. The extremes are at the ends of each group: the largest diameter, 12.052 mm, is part 105 on Line 2. Line 10 comes after Line 2 because the number inside the name is compared as a number. Missing diameters sit at the bottom of their group, which makes it easy to count the parts not measured. The Results line names the columns that moved and the order used, so check it matches what you meant.

### The details

- **Read the top and bottom rows.** After sorting by a measurement, the extremes are at the ends, with their part, lot or operator beside them. Here the largest diameter, 12.052 mm, is part 105 on Line 2.
- **Count the missing values at the end.** They are collected at the bottom of each group, which makes it easy to see how many parts in each group were not measured.
- **Check the Results line.** It names the columns that moved and the sort keys with their direction (↑ ascending, ↓ descending).

## Common mistakes

- **Sorting one column on its own.** If only Diameter is chosen under **Columns to sort**, the diameters are put in order but the part numbers stay where they were. In the example that would put 12.009 next to part 101, which is wrong. Keep every column chosen unless you really want to reorder one column alone, and undo at once if you did it by accident.
- **Destroying the time order.** Control charts, run charts and many tests assume the rows are in production order. Before sorting, add a sequence column (**Calc › Make patterned data…** from 1 to the number of rows) so you can sort back by it.
- **Text that looks like numbers.** If a numeric column became text because of one stray value, it sorts as text. Fix the column with [Change data type](learn:change-data-type) first.
- **Sorting to remove outliers.** Sorting makes extreme values easy to see, and tempting to delete. Find out why a value is extreme before you remove it: it may be the most important part in the data.

## Frequently asked questions

### How do I sort from largest to smallest?

Choose **Descending** under **Order** for that key. Each key has its own order, so you can sort by Line ascending and Diameter descending at the same time.

### Where do missing values go?

Always last, in ascending and descending order alike.

### Why does Line 10 come after Line 2?

Numbers inside text compare by value, the way people read them. Plain character-by-character sorting would put *Line 10* before *Line 2*.

### Can I undo a sort?

Yes. A sort is one step: press <kbd>Ctrl</kbd>+<kbd>Z</kbd>. To get back the original order after other changes, sort by a sequence column you added beforehand.

### Are upper and lower case sorted separately?

No. *line a* and *Line A* sort together.
