---
title: Insert and delete rows and columns in a worksheet
description: How to insert and delete rows and columns in a StatLab worksheet without breaking rows apart, with a worked example of cleaning a measurement log.
slug: insert-delete-rows-columns
category: data
tools: data.insert-rows, data.delete-rows, data.insert-columns, data.delete-columns
related: subset-worksheet, sort-data, patterned-data, calculator
updated: 2026-12-02
---

**Inserting and deleting rows and columns** changes the shape of the worksheet: a row for a reading that was left out, no rows for setup parts that should never have been logged, a new column for the operator, no column for notes you no longer need. In a statistics worksheet each row is usually one part, one sample or one run, so these commands always act on whole rows across every column. That keeps each part's values together.

## In plain words

These commands change the shape of the worksheet: add a row for a reading that was left out, remove rows for setup pieces that should never have been logged, add a column for the operator, remove a column you no longer need. In a worksheet each row is usually one part or one sample, so rows are always inserted or deleted across every column at once. That keeps each part's values together, like removing a whole line from a form rather than one box.

## When to use it

- Setup pieces, test shots or first-off parts were logged with production parts and must not count in a capability study.
- A reading is missing from the log and you find it on the paper record: it needs a row in the right place, so the time order stays correct for a [run chart](learn:run-chart) or a control chart.
- You want a new column between existing ones, for example an operator or a lot column next to the part number.
- A column holds notes or intermediate results you no longer need.

To delete rows that meet a condition, such as every row from the night shift, [Subset worksheet](learn:subset-worksheet) is faster than selecting them by hand.

## How to do it in StatLab

These four commands are in the **Data** menu. They act on the cells you have selected and open no dialog.

1. **Select first.** Click a row number to select a whole row, or a column label (C1, C2…) to select a whole column. <kbd>Shift</kbd>+click another row number or label to extend the selection. Selecting ordinary cells works too: the commands use the rows or columns your selection covers.
2. Choose the command:
   - **Data › Insert rows** adds as many empty rows as you have selected, above the selection. Every column moves down from there, so rows stay together.
   - **Data › Delete rows** deletes the selected rows from every column.
   - **Data › Insert columns** adds as many empty columns as you have selected, to the left of the selection.
   - **Data › Delete columns** deletes the selected columns with their names. Columns to the right move left and take new labels (C4 becomes C3).
3. Results records what changed, such as *Deleted rows 1 to 2.* Each command is one step that <kbd>Ctrl</kbd>+<kbd>Z</kbd> undoes.

An inserted row is empty: it shows \* (missing) in numeric and date columns and a blank in text columns until you type values.

## Example

An inspector measures the gap between a door panel and its frame (mm) on a gage block and logs the readings by sample number. The log has three problems: samples 1 and 2 were setup pieces, sample 5 was written on paper but never typed, and the Note column is only there for the setup pieces.

Before:

| C1 Sample | C2-T Note | C3 Gap (mm) |
| --- | --- | --- |
| 1 | setup | 0.52 |
| 2 | setup | 0.47 |
| 3 | | 0.42 |
| 4 | | 0.44 |
| 6 | | 0.41 |
| 7 | | 0.45 |

1. **Delete the setup rows.** Click row number 1, <kbd>Shift</kbd>+click row number 2, and choose **Data › Delete rows**. Results: *Deleted rows 1 to 2.* Samples 3 to 7 move up to rows 1 to 4.
2. **Insert the missing reading.** Click any cell in row 3 (sample 6) and choose **Data › Insert rows**. Results: *Inserted an empty row before row 3.* Row 3 now shows \* for Sample and Gap. Type `5` and `0.43`.
3. **Delete the Note column.** It is now empty. Click the C2 label and choose **Data › Delete columns**. Results: *Deleted column C2.* Gap moves from C3 to C2.
4. **Make room for the operator.** Click the C2 label and choose **Data › Insert columns**. Results: *Inserted an empty column before C2.* Gap moves back to C3, and C2 is ready for the operator's initials.

After:

| C1 Sample | C2 | C3 Gap (mm) |
| --- | --- | --- |
| 3 | | 0.42 |
| 4 | | 0.44 |
| 5 | | 0.43 |
| 6 | | 0.41 |
| 7 | | 0.45 |

Every reading is still next to its sample number, and the samples are in time order again.

## How to read the results

### In plain words

After the four steps, the setup pieces are gone, the missing reading is back in its place, the empty note column is removed and an empty column waits for the operator's initials. Every reading still sits next to its sample number, in time order. After each command, read the message in the Output pane to confirm which rows or columns changed. Column numbers shift when columns come and go, so refer to columns by name where you can. And fill or remove any inserted row you leave empty, or it will count as a missing value in later analyses.

### The details

- **Read the Output pane after each command.** It names the rows or columns that changed, so you can confirm you deleted rows 1 to 2 and not 1 to 20.
- **Check the column labels.** After deleting or inserting columns, labels shift. A formula or a note that says "C3" may now mean a different column; refer to columns by name where you can.
- **Look for \* in inserted rows.** An empty inserted row counts as a missing value in every numeric column until you fill it. If you insert a row by mistake, delete it or undo, or it adds to N\* in later analyses.

## Common mistakes

- **Clearing cells instead of deleting rows.** <kbd>Delete</kbd> on the keyboard empties cells but keeps the rows, so the values below do not move up and other columns keep their values in that row. To remove a part from the data, delete its row.
- **Deleting rows in one column only.** Cutting values out of one column and pasting them higher up shifts that column against the others, so measurements end up next to the wrong part numbers. **Data › Delete rows** always removes the whole row.
- **Selecting the wrong rows.** Long selections are easy to overshoot. Check the row numbers in the Output pane, and undo at once if they are wrong.
- **Deleting data you will need for the record.** Removing setup parts from an analysis is fine; losing the record of them is not. Save a [project file](learn:project-files) first, or keep the full data in another project.

## Frequently asked questions

### How do I delete many rows that meet a condition?

Use **Data › Subset worksheet…** with a condition such as `Note = "setup"` and choose **Delete these rows**. It tells you how many rows remain before it changes anything.

### Can I undo a deletion?

Yes. Each command is one step in the undo history, up to 100 steps back. Press <kbd>Ctrl</kbd>+<kbd>Z</kbd>.

### Do column names move with the columns?

Yes. Deleting a column removes its name with it, and the names of the columns to the right move left with their data.

### Why did a column label lose its -T ending?

A label shows -T or -D only while the column holds data. In the example, the Note column became empty after the setup rows were deleted, so its label changed from C2-T to C2.
