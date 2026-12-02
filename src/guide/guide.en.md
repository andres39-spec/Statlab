## Welcome to StatLab {#welcome}

StatLab is a free, open-source statistics app for quality, manufacturing and test engineers. It runs in your web browser: there is nothing to install and no account to create.

**Your data never leaves your computer.** Everything you type, paste or import stays in this browser on this computer. Nothing is uploaded, so confidential production data is safe to use.

StatLab is being built in phases. Today you can:

- enter, paste and edit data in the worksheet;
- import CSV, text and Excel files, and export to CSV and Excel;
- save your work as a StatLab project file and open it again later.

The statistics themselves (graphs, control charts, capability, hypothesis tests and more) arrive phase by phase. The **Stat** and **Graph** menus already list everything that is planned; see [What's coming](#coming).

> **On a Mac**, press <kbd>⌘ Command</kbd> wherever this guide says <kbd>Ctrl</kbd>.

## The screen {#screen}

From top to bottom:

1. **The app bar.** The StatLab logo, then the menus: **File**, **Stat**, **Graph** and **Help**. On the right are the name of the open project (if you saved or opened one) and the language selector.
2. **Results.** A running log of what you do: files opened, saved, imported and exported, and later the output of every analysis. **Clear** empties it. The log follows the interface language: switch languages and the whole log switches too.
3. **Worksheet.** Your data, in columns C1, C2, C3… like a spreadsheet. Messages about your data (for example, a column that changed type) appear at the right end of its title bar.
4. **The status bar.** A reminder that your data stays on this computer, and the build number of the version you are using (for example *Build 6d7a121*). Please include it when you report a problem.

### Language and number formats {#language}

Choose **English** or **Español** in the top-right corner. StatLab remembers your choice.

How numbers and dates are written follows your **browser's language and region**, not the interface language. An engineer in Spain can use the English interface and still type `10,25`:

| Browser region | Decimal number | Date |
| --- | --- | --- |
| Mexico, Latin America, US, UK | `10.25` | Mexico and UK: `02/12/2026` is 2 December. US: `12/02/2026` is 2 December |
| Spain, most of Europe | `10,25` | `02/12/2026` is 2 December |

To change it, set your preferred language and region in your browser's settings (for example *Español (México)* or *Español (España)*), then reload StatLab.

### Dark mode {#dark-mode}

StatLab follows your computer's light or dark setting. It also works with Windows high-contrast themes.

## The worksheet {#worksheet}

The worksheet holds your data in columns. Each column has:

- a **label**: C1, C2, C3… It ends in **-T** for a text column (C2-T) or **-D** for a date column (C3-D); numeric columns have no ending;
- a **name** in the row just below the labels, such as *Diameter* or *Line*. Names are optional but make results easier to read.

Rows are numbered on the left. The worksheet scrolls as far as your data goes; hundreds of thousands of rows are fine.

### Entering data {#entering}

1. Click a cell (or move to it with the arrow keys).
2. Type the value. Typing replaces what was in the cell.
3. Press <kbd>Enter</kbd> to confirm and move **down**, or <kbd>Tab</kbd> to confirm and move **right**. <kbd>Shift</kbd>+<kbd>Enter</kbd> and <kbd>Shift</kbd>+<kbd>Tab</kbd> move up and left.

While you type over a cell, an arrow key also confirms the value and moves in that direction, as in Excel.

To **change part of a value** instead of replacing it, press <kbd>F2</kbd> or double-click the cell. Now the arrow keys move the cursor inside the value. Press <kbd>Enter</kbd> to confirm.

Press <kbd>Esc</kbd> to cancel what you are typing and keep the cell as it was.

### Column types {#types}

A column takes its type from the **first value** you enter in it:

| You type | The column becomes | Shown as |
| --- | --- | --- |
| A number: `10.25`, `-3`, `1.5e-3` | Numeric | right-aligned |
| A date: `2026-12-02`, `02/12/2026`, `02/12/2026 14:30` | Date (label ends in -D) | in your region's date order |
| Anything else: `Line A`, `OK`, `<0.5` | Text (label ends in -T) | left-aligned |

**Numbers.** Both decimal styles are understood when they can only mean one thing: `1,5` and `1.234,5` (decimal comma), `1.5` and `1,234.5` (decimal point). A number that could be read both ways, such as `1,234`, follows your region.

Cells show up to 12 significant digits, so a calculated 10.2 − 10 shows as `0.2`, not `0.199999999999999`. StatLab keeps the full value: you see it when you edit the cell (<kbd>F2</kbd>), and it is what you copy and export.

**Dates.** `2026-12-02` (year-month-day) works everywhere. Dates with slashes, dots or dashes follow your region's order (day/month/year or month/day/year). Two-digit years are read as 1970–2069. You can add a time: `14:30` or `14:30:15`.

**Missing values.** Leave the cell blank, or type `*`. Missing numbers and dates show as `*`. In a text column only a blank cell is missing; `*` is kept as text.

**When a column changes type.** If you type text into a numeric or date column (say `n/a`), the whole column becomes a text column, and a message says so above the worksheet. Press <kbd>Ctrl</kbd>+<kbd>Z</kbd> to undo it. Numbers typed into a text column stay text. If you clear every cell of a column, it takes its type again from the next value you type.

### Naming columns {#names}

Click the cell in the **name row**, just under a column label (or press <kbd>↑</kbd> from row 1). Type the name and press <kbd>Enter</kbd>.

Each name must be unique, ignoring upper and lower case: if another column is already called *Diameter*, StatLab will not let you name a second one *diameter*, and tells you why.

### Selecting cells {#selecting}

- **A range:** hold <kbd>Shift</kbd> and press the arrow keys, drag across cells with the mouse, or click one corner and <kbd>Shift</kbd>+click the other.
- **A whole column:** click its label (C1, C2…).
- **A whole row:** click its row number.
- **All your data:** <kbd>Ctrl</kbd>+<kbd>A</kbd>.
- <kbd>Esc</kbd> shrinks the selection back to one cell.

### Moving around {#moving}

| Keys | Moves to |
| --- | --- |
| Arrow keys | the next cell |
| <kbd>Ctrl</kbd>+<kbd>↓</kbd> / <kbd>Ctrl</kbd>+<kbd>↑</kbd> | the last value in the column / row 1 |
| <kbd>Ctrl</kbd>+<kbd>→</kbd> / <kbd>Ctrl</kbd>+<kbd>←</kbd> | the last column in use / C1 |
| <kbd>Home</kbd> / <kbd>End</kbd> | the first / last column in use, same row |
| <kbd>Ctrl</kbd>+<kbd>Home</kbd> / <kbd>Ctrl</kbd>+<kbd>End</kbd> | the first cell / the last cell of your data |
| <kbd>Page Up</kbd> / <kbd>Page Down</kbd> | one screen up / down |

When you are not typing, <kbd>Tab</kbd> moves out of the worksheet to the next part of the page.

### Copy, cut and paste {#clipboard}

StatLab copies and pastes in the same format as Excel, Google Sheets and LibreOffice, so you can move data both ways.

- <kbd>Ctrl</kbd>+<kbd>C</kbd> copies the selected cells. Missing values are copied as blank cells. If the selection includes the name row, the names are copied too.
- <kbd>Ctrl</kbd>+<kbd>X</kbd> copies and then clears the cells.
- <kbd>Ctrl</kbd>+<kbd>V</kbd> pastes, starting at the selected cell. The worksheet grows as needed.

When you paste:

- **A table with a header row** pasted at row 1 of empty columns: the header becomes the column names, if its first row is text above numbers or dates.
- **Into the name row:** the first pasted line always becomes the column names.
- **One value over a selection:** the value fills every selected cell.
- **Decimal commas or points:** pasted numbers are read the way the pasted data writes them. Data copied from Excel in Spanish with `2,5` is read as 2.5, even if your region uses decimal points.

### Clearing, undo and redo {#undo}

- <kbd>Delete</kbd> or <kbd>Backspace</kbd> clears the selected cells. Column types and names stay; select the name row too to clear names.
- <kbd>Ctrl</kbd>+<kbd>Z</kbd> undoes the last change, up to 100 steps back: typing, pasting, clearing, imports, opening a project and starting a new worksheet.
- <kbd>Ctrl</kbd>+<kbd>Y</kbd> (or <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd>) redoes it.

## Saving your work {#saving}

StatLab keeps your work in two ways.

### Automatic saving in this browser {#autosave}

Every change is saved automatically in this browser on this computer, so closing the tab or the browser loses nothing: the worksheet is there the next time you open StatLab.

This copy is **not a backup**:

- it lives only in this browser on this computer (it is not shared with other browsers or computers);
- clearing your browser's history or site data deletes it;
- a private or incognito window forgets it when you close the window.

To keep your work safely, save it as a project file.

### Project files (.statlab) {#projects}

A project file holds your whole worksheet (data, column names and types) in one file that you keep wherever you like: your documents, a network drive, a USB stick, email.

- **Save:** **File › Save project** or <kbd>Ctrl</kbd>+<kbd>S</kbd>. The first time, choose where to save it.
- **Save a copy under another name:** **File › Save project as…** or <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>.
- **Open:** **File › Open project…** or <kbd>Ctrl</kbd>+<kbd>O</kbd>. You can also drag a `.statlab` file onto the worksheet. Opening replaces the worksheet; <kbd>Ctrl</kbd>+<kbd>Z</kbd> brings the previous one back.

The project's name appears in the top-right corner and in the browser tab. A dot (**•**) next to it means there are changes you have not saved yet.

**How saving works depends on your browser:**

| Browser | What Save does |
| --- | --- |
| Chrome, Edge | Writes over the same file each time, after you choose it once. |
| Firefox, Safari, others | Downloads a new copy to your Downloads folder each time. Accents are removed from the file name (*Sin título* becomes *Sin titulo*) so every browser keeps the name and extension. |

### Starting over {#new}

**File › New worksheet** empties the worksheet and closes the project. Press <kbd>Ctrl</kbd>+<kbd>Z</kbd> if you change your mind.

## Importing data {#importing}

Bring in data from a file with **File › Import data…**, or drag the file from your computer and drop it on the worksheet.

StatLab reads:

- **CSV and text files** (`.csv`, `.tsv`, `.txt`, `.tab`, `.dat`) separated by commas, semicolons, tabs or vertical bars;
- **Excel workbooks** (`.xlsx`, `.xlsm`).

Old Excel files (`.xls`) cannot be read: open them in Excel, choose *Save as › Excel Workbook (.xlsx)*, and import that file.

### The import dialog {#import-dialog}

Before anything changes, StatLab shows a preview of the first 10 rows, typed the way the worksheet will show them, with the number of rows and columns at the bottom. StatLab works out the settings from the file itself; check them, change any that look wrong, and the preview follows.

| Setting | What it means |
| --- | --- |
| **Delimiter** | What separates the columns: comma, semicolon, tab or vertical bar. CSV files from Excel in Spanish use semicolons. |
| **Decimal separator** | Point (`1.5`) or comma (`1,5`). |
| **Dates** | Day/month/year, month/day/year or year-month-day. |
| **First row has column names** | Uncheck it if the first row is data. |
| **Sheet** | For a workbook with several sheets, which one to import. |
| **Put the data** | When the worksheet already has data: **Replace the worksheet**, or **Add after the current columns**. |

Press **Import** to bring the data in, or **Cancel** (or <kbd>Esc</kbd>) to leave the worksheet as it was. The Results log records what was imported. <kbd>Ctrl</kbd>+<kbd>Z</kbd> undoes an import.

Delimiter, decimal separator and dates are settings for text files only; Excel files store real numbers and dates.

### Good to know {#import-tips}

- **Text encodings.** Files saved by Excel as *CSV* (Windows-1252) or *CSV UTF-8*, and Excel's *Unicode Text*, are all read correctly, accents included.
- **Codes with leading zeros.** In Excel files, cells stored as text keep their text: lot number `0012` stays `0012`. In a CSV file there is no such marking, so a column of `0012`, `0013`… is read as numbers. Use an Excel file to keep the zeros.
- **Duplicate names.** If an imported column name is already in use, StatLab adds a number: *Line_2*.
- **Blank rows at the end** of a file are ignored.
- **TRUE/FALSE** cells from Excel are imported as text.

## Exporting data {#exporting}

**File › Export data** saves the worksheet as:

- **CSV file:** readable by Excel and any other program. StatLab writes it the way Excel in your region expects: commas and decimal points where people write `1.5`, semicolons and decimal commas where they write `1,5`. Dates are written as `2026-12-02`, which every program reads the same way. Missing values are blank.
- **Excel workbook (.xlsx):** one sheet called *Data*, with the column names in bold in a frozen first row, and real numbers and dates.

The first row holds the column names (or the label, such as C3, for a column without a name). The file name follows the project name, or *Untitled*. Export saves a copy: it does not change your project.

## Menus and keyboard {#menus}

Use the menus with the mouse or the keyboard:

1. Press <kbd>Tab</kbd> until the menu bar is selected (it is near the start of the page).
2. Use <kbd>←</kbd> and <kbd>→</kbd> to choose a menu, and <kbd>↓</kbd>, <kbd>Enter</kbd> or <kbd>Space</kbd> to open it.
3. Use <kbd>↑</kbd> and <kbd>↓</kbd> to choose an item, <kbd>→</kbd> to open a submenu, and <kbd>Enter</kbd> to run it. Typing a letter jumps to the next item that starts with it.
4. <kbd>Esc</kbd> closes a menu.

Menu items that work show their keyboard shortcut. Items with a phase badge (such as **P1**) are planned: choosing one tells you in Results which phase brings it.

## Keyboard shortcuts {#shortcuts}

| Action | Windows and Linux | Mac |
| --- | --- | --- |
| Save project | <kbd>Ctrl</kbd>+<kbd>S</kbd> | <kbd>⌘</kbd>+<kbd>S</kbd> |
| Save project as | <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> | <kbd>⌘</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> |
| Open project | <kbd>Ctrl</kbd>+<kbd>O</kbd> | <kbd>⌘</kbd>+<kbd>O</kbd> |
| Undo | <kbd>Ctrl</kbd>+<kbd>Z</kbd> | <kbd>⌘</kbd>+<kbd>Z</kbd> |
| Redo | <kbd>Ctrl</kbd>+<kbd>Y</kbd> or <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | <kbd>⌘</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> |
| Copy / cut / paste | <kbd>Ctrl</kbd>+<kbd>C</kbd> / <kbd>X</kbd> / <kbd>V</kbd> | <kbd>⌘</kbd>+<kbd>C</kbd> / <kbd>X</kbd> / <kbd>V</kbd> |
| Select all data | <kbd>Ctrl</kbd>+<kbd>A</kbd> | <kbd>⌘</kbd>+<kbd>A</kbd> |
| Confirm and move down / up | <kbd>Enter</kbd> / <kbd>Shift</kbd>+<kbd>Enter</kbd> | same |
| Confirm and move right / left (while typing) | <kbd>Tab</kbd> / <kbd>Shift</kbd>+<kbd>Tab</kbd> | same |
| Edit the value in a cell | <kbd>F2</kbd> or double-click | <kbd>F2</kbd> (or <kbd>fn</kbd>+<kbd>F2</kbd>) or double-click |
| Cancel typing | <kbd>Esc</kbd> | same |
| Clear cells | <kbd>Delete</kbd> or <kbd>Backspace</kbd> | <kbd>Delete</kbd> |
| Extend the selection | <kbd>Shift</kbd>+arrow keys | same |
| Jump to the edge of the data | <kbd>Ctrl</kbd>+arrow keys | <kbd>⌘</kbd>+arrow keys |
| First / last cell of the data | <kbd>Ctrl</kbd>+<kbd>Home</kbd> / <kbd>Ctrl</kbd>+<kbd>End</kbd> | <kbd>⌘</kbd>+<kbd>Home</kbd> / <kbd>⌘</kbd>+<kbd>End</kbd> |

## Privacy and offline use {#privacy}

- **Nothing is uploaded.** Your data is processed inside your browser. Files you open, import, save and export go between StatLab and your own computer only.
- **No account, no tracking.** StatLab does not use analytics or advertising. Like any website, the server that delivers the app sees requests for the app's own files, never your data.
- **Offline.** Once StatLab is open, the worksheet keeps working without internet. Opening StatLab with no connection at all, and the Python statistics engine, arrive later in phase P0.

## Accessibility {#accessibility}

StatLab is meant to be fully usable from the keyboard and with screen readers:

- the menus and the worksheet follow the standard patterns screen readers expect, and announce the current cell, its column and whether it is selected;
- every action has a keyboard path (see [Keyboard shortcuts](#shortcuts));
- dialogs keep the keyboard inside them until they close;
- StatLab follows your system's dark mode and Windows high-contrast themes.

If something does not work for you, please tell us (see [Help and feedback](#feedback)).

## What's coming {#coming}

StatLab follows a published build plan. The phase badges in the menus refer to it:

| Phase | What it brings |
| --- | --- |
| P0 (now) | Worksheet, files, Data and Calc menus (sort, subset, stack, recode, calculator), the Python statistics engine, offline use |
| P1 | Core graphs, descriptive statistics and normality tests, control charts (I-MR, Xbar-R, Xbar-S, P, NP, C, U) with the tests for special causes, process capability, Pareto, cause-and-effect and run charts, probability distributions, and the start of the learning center |
| P2 | Hypothesis tests, ANOVA, tables and chi-square, nonparametric and equivalence tests, power and sample size |
| P3 | Measurement systems analysis: gage R&R, linearity and bias, attribute agreement |
| P4 | The project workspace for DMAIC, dominant-cause and 8D projects |
| P5 | Dominant-cause tools (components search, paired comparisons, B vs C, Pre-Control and more), multi-vari charts, OEE |
| P6 | Regression and the general linear model |
| P7 | Design of experiments and 3D graphs |
| P8 | Advanced control charts and capability, tolerance intervals, acceptance sampling |
| P9 | Reliability, time series and multivariate analysis |
| P10 | Assistant, graph builder, advanced graphs and plant-floor mode |

Every analysis will show the Python code behind its result, and every tool will come with a lesson and a worked example.

## Troubleshooting {#troubleshooting}

**My numbers became text.** A cell in the column contains text (for example `n/a`, `<0.5` or a typo). Press <kbd>Ctrl</kbd>+<kbd>Z</kbd> right away to undo, or fix or clear the text cells. Converting a text column back to numbers arrives with the Data menu later in P0.

**Decimal points or commas are read wrongly when I import.** In the import dialog, change **Decimal separator** and check the preview. When typing, StatLab follows your browser's region (see [Language and number formats](#language)).

**Dates have day and month swapped.** In the import dialog, change **Dates**. When typing, use the year-month-day form (`2026-12-02`), which is never ambiguous.

**Save downloads a copy every time.** Your browser cannot write over files. Use Chrome or Edge to save over the same file, or keep the newest download.

**My worksheet is gone.** The automatic copy lives in one browser on one computer and is deleted when browsing data is cleared or a private window closes. Open your latest `.statlab` file with **File › Open project…**.

**A file will not import.** Check that it is CSV, text or `.xlsx` (not `.xls`), and that it is not open and locked in another program.

## About StatLab {#about}

StatLab is free and open-source software under the MIT license. Its code, build plan and progress are public at [github.com/andres39-spec/Statlab](https://github.com/andres39-spec/Statlab).

The build number at the bottom right of the screen identifies exactly which version you are using.

### Help and feedback {#feedback}

Found a problem or have an idea? Open an issue at [github.com/andres39-spec/Statlab/issues](https://github.com/andres39-spec/Statlab/issues). Include your browser, what you did, what you expected, and the build number. Please do not attach confidential data.
