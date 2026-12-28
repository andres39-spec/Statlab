---
title: Project files: save, share and back up your work
description: How StatLab saves your data, results and notes as a .statlab project file, how to share it with a coworker, and why autosave is not a backup.
slug: project-files
category: data
tools: file.new, file.open, file.save, file.save-as, file.share, file.details, file.preferences
related: import-data, export-data, subset-worksheet, free-statistics-software
updated: 2026-12-26
---

A **project file** is a single file with the extension `.statlab` that holds your whole project: the worksheet (every value, column name and column type), the results and notes in the Output pane, and the project's title and description. You save it wherever you keep your work, open it again later on any computer with a browser, and send it to a coworker, who can add to it and send it back. It is the safe copy of your work; the copy the browser keeps on its own is only a convenience.

## In plain words

A project file is like a binder that holds everything about one piece of work: the data, the results with their notes, and the project's title and description, all in a single file ending in .statlab. You save it where you keep your work, open it later on any computer with a browser, and send it to a coworker who can add to it and send it back. It is your safe copy; what the browser keeps on its own is only a convenience.

## When to use it

- You collected data today and want to continue tomorrow, possibly on another computer.
- You are about to make a big change, such as deleting rows with [Subset worksheet](learn:subset-worksheet), and want a copy to go back to.
- You want a coworker to check your analysis, add their own results or notes, and send it back.
- You want to hand a dataset to a colleague with its column names and types intact, which a spreadsheet file does not always preserve.
- You keep a record of a study (a capability baseline, a measurement study) and want the exact data that produced the result.

## How to do it in StatLab

All these commands are in the **File** menu.

1. **File › Save project** (<kbd>Ctrl</kbd>+<kbd>S</kbd>). The first time, choose a folder and a file name. The name then appears in the top-right corner and in the browser tab.
2. **File › Save project as…** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>) saves a copy under another name, for example before you try something risky. From then on, Save writes to the new file.
3. **File › Open project…** (<kbd>Ctrl</kbd>+<kbd>O</kbd>) opens a `.statlab` file. You can also drag the file from your computer and drop it on the worksheet. Opening replaces what you have open; if you have unsaved changes, StatLab first asks whether to save them.
4. **File › Download a copy to share** downloads the project as a `.statlab` file to send to someone, without changing the file Save writes to.
5. **File › Project details…** holds the project's title and description, and your name, which signs the results and notes you add.
6. **File › New project** starts with an empty worksheet and an empty output, after asking whether to save unsaved work.

A dot (**•**) next to the project name means you have changes that are not in the file yet. The Output pane notes every open, with the number of columns and rows and who last saved the file.

What Save does depends on what your browser allows:

| Browser | What Save does |
| --- | --- |
| Chrome, Edge | Writes over the same file each time, after you choose it once. |
| Firefox, Safari, others | Downloads a new copy to your Downloads folder each time. Accents are removed from the file name so every browser keeps the name and extension. |

Separately, StatLab saves every change automatically in the browser, so closing the tab loses nothing. That copy lives only in this browser on this computer. Clearing browsing data deletes it, and a private window forgets it when it closes. Use project files for anything you want to keep.

How StatLab itself behaves is not part of a project. **File › Preferences…** holds the language, light or dark theme, text size, decimal separator and order of dates, the confidence level and the tests for special causes that dialogs start with, and the paper size of reports. They stay in your browser, so a project you share opens with your coworker's own preferences and keeps the settings each of its results was made with.

## Example

A process engineer records the torque of six fasteners on a new assembly station. The worksheet looks like this when she leaves on Monday:

| C1-D Date | C2-T Station | C3 Torque (N·m) |
| --- | --- | --- |
| 2026-11-30 | ST-4 | 12.45 |
| 2026-11-30 | ST-4 | 12.61 |
| 2026-11-30 | ST-4 | 12.38 |
| 2026-11-30 | ST-5 | 12.72 |
| 2026-11-30 | ST-5 | \* |
| 2026-11-30 | ST-5 | 12.55 |

(Dates are written here as year-month-day; the worksheet shows them in your region's order.)

She presses <kbd>Ctrl</kbd>+<kbd>S</kbd>, names the file `torque-st4-st5.statlab` and saves it to the team's network folder. The dot next to the name disappears.

On Tuesday she opens StatLab on a laptop on the shop floor, chooses **File › Open project…** and picks the same file. The Output pane shows *Opened torque-st4-st5.statlab: 3 columns, 6 rows.* The worksheet is exactly as she left it: the date column is still a date column (C1-D), Station is still text, and the missing torque in row 5 is still missing, not zero. She adds four readings, and the dot appears again until she saves.

Her laptop uses Firefox, so each save downloads a new copy. She moves the newest one back to the network folder at the end of the shift.

On Wednesday she runs descriptive statistics on the torque, adds a note (*ST-5 reads higher; check the tool calibration*) and chooses **File › Download a copy to share** to email the file to the maintenance lead. He opens it at [statlab.cc](https://statlab.cc), adds a note that the tool was recalibrated, saves it and sends it back. When she opens his copy, his note is at the end of the output, signed with the name he wrote in **File › Project details…**.

## How to read the results

### In plain words

After opening, the Output pane says how many columns and rows came in; if that is not what you expected, you probably opened an older copy. The name at the top right is the file that Save writes to, and a dot beside it means the worksheet has changes the file does not have yet, so save before you leave. Notes from coworkers appear signed with the name each one entered in the project details. If a message says the file came from a newer version, reload the page and open it again.

### The details

- **The name in the top-right corner** is the file Save writes to. If it shows the wrong file, use **Save project as…**.
- **The dot (•)** tells you the file is behind the worksheet. No dot means the file holds exactly what you see.
- **The Output pane** confirms the column and row counts after Open, and says who last saved the file. If they differ from what you expected, you probably opened an older copy.
- **An error saying the file was saved by a newer version** means someone saved it with a newer StatLab. Reload the page to get the latest version, then open it again.

## Common mistakes

- **Treating autosave as a backup.** The automatic copy is tied to one browser on one computer. A cleared history, a different browser or a private window means it is gone. Save a project file at the end of every session.
- **Losing track of downloaded copies.** In browsers that download on every save, the newest file is in Downloads, possibly with a number added by the browser. Open the newest one, or use Chrome or Edge to save over the same file.
- **Opening a coworker's copy over your own work.** Opening replaces what you have open. When StatLab asks about unsaved changes, save them first if you want to compare the two versions.
- **Forgetting your name.** Without a name in **File › Project details…**, your results and notes are not signed, and a coworker cannot tell who added what.
- **Exporting to CSV instead of saving.** A CSV file keeps values but not column types, so a column of lot codes such as `0012` comes back as numbers. Use a project file for your own work and [export](learn:export-data) only to share with other programs.

## Frequently asked questions

### Where is my project file stored?

Wherever you chose to save it, or in your Downloads folder in browsers that download on each save. StatLab never uploads it: the file goes only between the browser and your computer.

### Can I open a .statlab file on another computer?

Yes. Copy it by any means (network drive, USB stick, email) and open it with **File › Open project…** in any modern browser.

### What does a project file contain?

The worksheet (data, column names and column types), the results and notes in the Output pane with who added them and when, the project's title and description, and the report settings. It is a text file in JSON format, with a format version number so StatLab can tell which version of the format wrote it. Files saved by earlier versions of StatLab still open.

### Can two people edit the same project at once?

No. A project file is a copy, not a shared document: each person works on their own copy and sends it on. Take turns, and open the newest copy before you add to it.

### Can I use confidential production data?

StatLab never uploads your data: it stays in your browser and in the files you save, and there is no account. Whether you may use confidential data, and with whom you may share a project file, is still up to your company's rules. Treat the `.statlab` file like any other confidential file you store or email.
