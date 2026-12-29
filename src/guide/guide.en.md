## Welcome to StatLab {#welcome}

StatLab is a free, open-source statistics app for engineers. It runs in your web browser: there is nothing to install and no account to create. It is written in Rust from end to end, so it starts fast, runs well on phones and works offline after the first visit.

**Your data never leaves your computer.** Everything you type, paste or import stays in this browser on this computer. StatLab never uploads your data. Whether you may use confidential data is still up to your company's rules.

With StatLab you can:

- enter, paste and edit data in the worksheet; import CSV, text and Excel files and export to CSV and Excel; and save your work as a StatLab project file;
- sort, filter, stack, recode and convert your data with the **Data** menu, and calculate new columns, make patterned or random data and work out quick answers in the super calculator with the **Calc** menu;
- enter readings at the machine with a live control chart and alarms in [plant-floor data entry](#plant-floor);
- describe your data and test it with **Stat › Basic Statistics**: descriptive statistics, a graphical summary, normality tests, tests of means, proportions, Poisson rates and variances, correlation, covariance and outlier tests;
- compare groups with **Stat › ANOVA** (one-way ANOVA with Tukey's, Fisher's, Dunnett's, Hsu's and Games-Howell's comparisons, analysis of means, the test for equal variances, the general linear model, mixed effects models, MANOVA, main effects and interaction plots), **Stat › Tables**, **Stat › Nonparametrics** and **Stat › Equivalence Tests**;
- plan a study with **Stat › Power and Sample Size**, and draw conclusions without assuming a shape with **Stat › Resampling**;
- check a measurement system with gage R&R (crossed, nested or expanded with more factors), gage linearity and bias, type 1, attribute gage and attribute agreement studies, Wheeler's EMP and a VDA 5 study (**Stat › Quality Tools › Gage study**);
- fit lines and models with **Stat › Regression**: the fitted line plot, regression with categorical terms, stepwise selection and best subsets, binary, ordinal and nominal logistic and Poisson regression, nonlinear, orthogonal and partial least squares regression, prediction and the response optimizer;
- design and analyze experiments with **Stat › DOE**: two-level factorial, Plackett-Burman, general factorial, response surface, mixture, Taguchi, definitive screening, split-plot and optimal designs, with effects plots and power for designs;
- check whether a process is stable with **Stat › Control Charts**: the Shewhart charts with the tests for special causes, time-weighted, Laney, Z-MR, zone, rare-event, multivariate and acceptance control charts;
- measure how well a process meets its specification with **Stat › Quality Tools**: normal, nonnormal, nonparametric, between/within, batch, binomial, Poisson and automated capability, the identification of the distribution that fits, the Box-Cox and Johnson transformations, tolerance intervals, acceptance sampling and the OEE calculator, besides the run chart, Pareto chart, cause-and-effect diagram and chunky-data check;
- find out how long products last with **Stat › Reliability/Survival**: the distribution analysis of lives with units still running, accelerated life testing, regression with life data, Cox regression, probit analysis, repairable systems, test plans, warranty analysis and stability studies;
- find the dominant cause of a problem with **Stat › Dominant-Cause Tools**: components and variables search, the concentration chart, Tukey's end-count test, the B vs C test, paired comparisons and product/process search;
- run a capable process from its specification with **Stat › Dominant-Cause Tools › Pre-Control**;
- forecast a series with **Stat › Time Series**: trend analysis, decomposition, exponential smoothing, Winters' method and ARIMA, with the best model found for you;
- find what many measurements have in common, or tell groups apart, with **Stat › Multivariate**: principal components, factor, discriminant, cluster, correspondence and item analysis;
- draw histograms, boxplots and the other graphs of the **Graph** menu, 3D plots among them;
- let the **[Assistant](#assistant)** menu ask you a few everyday questions, choose the analysis, and check the data behind it with a report card;
- read every result twice, **In plain words** and **The details**, and see the Python and Rust code behind it with **Show code**;
- run an improvement project with the **Project** menu: a [workspace](#workspace) that follows a roadmap such as DMAIC, with its phases, tollgate reviews, tools such as the project charter and SIPOC, and the analyses attached to each phase;
- put your results together in a report (PDF, web page or Markdown) with **File › Report**, and save the analyses you ran as a [recipe](#recipes) to run again on new data, or have an AI assistant write one for you.

Every command in the menus works; [What's coming](#coming) lists what they cover and what happens next.

To see all of it at work, open [Help › Examples](#examples).

> **On a Mac**, press <kbd>⌘ Command</kbd> wherever this guide says <kbd>Ctrl</kbd>.

## Examples {#examples}

**Help › Examples** offers ten finished projects that together use every tool StatLab has today:

- **Shaft diameters on a CNC lathe:** descriptive statistics, normality, tests of means, control charts for subgroups and individuals, a run chart, the chunky-data check, gage studies (gage R&R, an expanded one of three micrometers, run chart, type 1, linearity and bias, an attribute gage, EMP and a VDA 5 budget), capability within and between subgroups and beyond the normal, the Box-Cox transformation, an acceptance control chart and a dominant-cause search (a measurement agreement plot, multi-vari and variability charts and a realistic tolerance parallelogram), and an orthogonal regression of a caliper against the micrometer, among others.
- **Defects in an injection-molding cell:** attributes and Laney charts, rare-event charts, Pareto charts, a cause-and-effect diagram, tests of proportions and Poisson rates, tables and chi-square tests, attribute agreement, binary, ordinal and nominal logistic and Poisson regression, binomial and Poisson capability, acceptance sampling and the OEE of a week of shifts, among others.
- **Choosing a resin supplier in the lab:** graphs of relations, a parallel coordinates plot, a probability plot, one-way ANOVA, analysis of means, equal variances, nonparametric tests, regression with stepwise selection and best subsets, the response optimizer, a drying curve, a near-infrared probe calibrated by partial least squares, a mixture design, multivariate charts and batch capability, among others.
- **Fill weights on a two-head filler:** tests of means and variances, outlier tests, nonparametric and equivalence tests, resampling, time-weighted charts, Pre-Control and tolerance intervals, among others.
- **Settings for a spot weld:** main effects and interaction plots, a two-level factorial and its binary response, a general linear model, a response surface design with contour and 3D plots, a Taguchi design, a definitive screening design, a split-plot design, power for designs, a mixed effects model, a nested gage R&R, a Friedman test, a 2×2 crossover and a dominant-cause search (paired comparisons, product/process search, a B vs C test and an end-count test), among others.
- **Noisy pumps, a dominant-cause search:** a components search on two pumps, a variables search of the assembly settings and a concentration chart of where the test-bench leaks come from.
- **A coffee roastery’s demand and taste:** trend analysis, decomposition, moving averages, single and double exponential smoothing, Winters’ method, ARIMA and the Dickey-Fuller test, autocorrelation, partial autocorrelation and cross correlation of five years of monthly sales, a promotion budget and a roaster’s temperature, and principal components, MANOVA, factor, discriminant and correspondence analysis, cluster analysis of observations and variables and an item analysis of a tasting panel, the lab, complaints and a customer survey.
- **An uneven oxide film on wafers:** wafer plots of a film’s thickness, wafer by wafer and stacked, a map of which dies fail, and a binned scatterplot of a day of the furnace’s log.
- **How long does an LED driver last?** life tests of two designs of a driver for street lights, with drivers still running when the test ended, what failed in each, a damp-heat test checked only now and then, a test without a single failure, a hot test carried back to the street, what makes drivers fail sooner in service, a surge test, the repairs of the cabinets that feed them, how many drivers the next test needs, the returns still to come under warranty and the shelf life of the sealing gel.
- **Which castings will leak?** 400 records of a die-casting cell: a decision tree that finds which settings and which cavities make a housing leak, judged on housings it had not seen, one of their porosity judged on whole new melts, a comparison with a forest, gradient boosting and regressions that shows whether anything beats the tree, and predictions for settings the plant has not run yet.

Each one tells a factory story. Notes between the results explain each analysis (why it was run, what its result shows and what the team decides), and the last note lists the findings and actions.

- **Open in StatLab** opens the project with its worksheet and results, as if you had made it: read it from the top, open **Show code** under any result, change a value and watch the results run again, or add your own analyses. If you have unsaved work, StatLab asks first whether to save it. To keep your changes, save the project under a name of your own.
- **Report (PDF)** downloads the project's report, and **Report (web page)** opens it in a new tab.

The examples download from statlab.cc, so they need an internet connection; nothing of yours is sent. As new tools arrive, the examples grow to show them.

## Simulators {#simulators}

**Help › Simulators** opens a panel beside your worksheet with three processes to practice on. Each hides something, writes real readings into the worksheet as you take them, and tells you the truth when you ask. You analyze the readings with the same commands you use for your own data.

- **Machining line.** A lathe turns a shaft a minute for two shifts, and something may change along the way: an insert chips, a tool wears, a new lot of material scatters more. Choose a level, how many shafts each sample takes and how often. **Next sample** and **Next 5 samples** take them, **Stop and look for a cause** costs 15 minutes, and you can move the setting yourself or have it corrected after every sample, to see what that does. Chart the samples with an Xbar-R chart: it follows each new sample.
- **Gauge.** Pins, people and an instrument that may be good, average or poor. Choose a gage R&R study, with how many pins, people and trials, or master pins of known size, and press **Measure**. Run the study, decide what you would do, and compare your answer with the truth.
- **Catapult.** Six settings, a ball and a target. **Shoot once** takes a free shot. Under **Shoot a design**, choose the columns that hold the settings of a design made with Stat › DOE (columns named like the settings are chosen for you) and shoot its runs one at a time or all at once: the distances go into a new column beside them. Analyze it, find the settings that reach the target, and **Shoot 5 at the target**.

**The process number** decides everything hidden, so the same number gives everyone the same process: share it with a class, or run it twice and act differently. **End and show the truth** closes the run and tells it twice, in plain words and in detail, with your own numbers. **New run** starts another.

Each press that writes readings is one step to undo. Your browser keeps each simulator where you left it, on this computer only; your project keeps the readings, not the simulator. Each one has a guided exercise in Learn: the [machining line](https://statlab.cc/learn/simulator-machining-line/), the [gauge](https://statlab.cc/learn/simulator-gage/) and the [catapult](https://statlab.cc/learn/simulator-catapult/).

## The screen {#screen}

Each visit opens on a welcome page with a few words about StatLab and links to its lessons. Choose **OK**, always in sight at the bottom, and start working. To go straight to work from then on, untick **Show this page each time** first; [Preferences](#preferences) brings it back.

From top to bottom:

1. **The app bar.** The StatLab logo, then the menus: **File**, **Data**, **Calc**, **Stat**, **Graph** and **Help**. On the right are the name of the open project (if you saved or opened one) and the language selector.
2. **Output.** A running log of your work: the results of every analysis, your [notes](#notes), and what you did to the data. **Add note** writes a comment into it; the **×** on an entry removes it, and **Clear** removes everything (**Undo** puts it back). With **Auto-update** on, results run again by themselves when their data change (see [Results that follow their data](#live-results)). The output is saved with the project. It follows the interface language: switch languages and the whole log switches too, the reason an analysis could not run included.
3. **Worksheet.** Your data, in columns C1, C2, C3… like a spreadsheet. Messages about your data (for example, a column that changed type) appear at the right end of its title bar.
4. **The status bar.** A reminder that your data stays on this computer, and the build number of the version you are using (for example *Build 6d7a121*), with **Check for updates** beside it (see [Updates](#updates)). Please include the build number when you report a problem.

A new result shows from its start: scroll down for the rest of it. Drag the bar between **Output** and **Worksheet** to give either more room, or move to it with Tab and press the up and down arrow keys; Home and End take it to its limits, and a double click (or Enter) puts it back. This browser remembers where you left it. On a phone the two are stacked and the page scrolls, so there is no bar.

When the [super calculator](#super-calculator) or the [simulators](#simulators) are open, they sit to the right of the output and the worksheet (above them on a phone), one of the two at a time.

In a window narrower than about 1100 pixels (1360 in Spanish, whose words are longer) or shorter than 760, a menu's submenus open inside it, indented, instead of to its side, and a long menu scrolls, so no command falls off the screen.

In a dialog, a field that has to be filled says **(required)** after its name, and a field you may leave alone says (optional); where one of several will do, such as either specification limit, the note under them says so. While something is missing, or a field in red needs correcting, **OK** waits and the dialog says so beside it.

When you press **OK** in a dialog and the settings can't be used with your data (a column of groups that has three groups where a 2-sample t needs two, say), the dialog stays open and says why in red above its buttons, so you can change what it asks and try again.

### Language and number formats {#language}

Choose **English** or **Español** in the top-right corner. StatLab remembers your choice.

How numbers and dates are written follows your **browser's language and region**, not the interface language. An engineer in Spain can use the English interface and still type `10,25`:

| Browser region | Decimal number | Date |
| --- | --- | --- |
| Mexico, Latin America, US, UK | `10.25` | Mexico and UK: `02/12/2026` is 2 December. US: `12/02/2026` is 2 December |
| Spain, most of Europe | `10,25` | `02/12/2026` is 2 December |

To change it, choose the decimal separator and the order of dates in [**File › Preferences…**](#preferences), or set your preferred language and region in your browser's settings (for example *Español (México)* or *Español (España)*) and reload StatLab.

### Dark mode {#dark-mode}

StatLab follows your computer's light or dark setting, unless you choose one in [Preferences](#preferences). It also works with Windows high-contrast themes.

### Preferences {#preferences}

**File › Preferences…** holds what you like StatLab to do in this browser:

- **Language and appearance:** the interface language, the theme (as your system, light or dark) and the text size (100, 115 or 130%, for the whole app), and whether the welcome page shows each time StatLab opens.
- **Numbers and dates:** the decimal separator and the order of dates, when you want others than your browser's.
- **What dialogs offer:** whether each dialog [remembers its last settings](#remember), the confidence level dialogs start with, and the [tests for special causes](#special-causes) ticked in a new control chart.
- **Reports and notes:** the paper size for reports whose project does not choose its own, and your name, which signs notes and results.

**Save** applies them at once, with no reload. A preference changes only what a dialog offers first: a result, a recipe or a project you open keeps the settings it has. **Reset** puts back what StatLab starts with, except the language and your name.

Preferences stay in this browser and are never part of a project file, so each computer has its own.

## The worksheet {#worksheet}

The worksheet holds your data in columns. Each column has:

- a **label**: C1, C2, C3… It ends in **-T** for a text column (C2-T) or **-D** for a date column (C3-D); numeric columns have no ending;
- a **name** in the row just below the labels, such as *Diameter* or *Line*. Names are optional but make results easier to read.

Rows are numbered on the left. The worksheet scrolls as far as your data goes; hundreds of thousands of rows are fine.

### Entering data {#entering}

1. Click a cell (or move to it with the arrow keys).
2. Type the value. Typing replaces what was in the cell. Characters typed with <kbd>AltGr</kbd>, such as @ on a Spanish keyboard, work too.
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

A column ends at its last value. Blank cells below that are not part of it, so they are not counted anywhere. To record that the last rows of a column are missing, for example the parts you could not measure, type `*` in them: they then count as missing values (N\*), and the column shows them as `*`. Clearing the last cells of a column shortens it again.

**When a column changes type.** If you type text into a numeric or date column (say `n/a`), the whole column becomes a text column, and a message says so above the worksheet. Press <kbd>Ctrl</kbd>+<kbd>Z</kbd> to undo it, or turn it back later with [Data › Change data type](#change-type). Numbers typed into a text column stay text. If you clear every cell of a column, it takes its type again from the next value you type.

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
- <kbd>Ctrl</kbd>+<kbd>Z</kbd> undoes the last change, up to 100 steps back: typing, pasting, clearing, imports, opening a project, starting a new worksheet, and every Data and Calc command.
- <kbd>Ctrl</kbd>+<kbd>Y</kbd> (or <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd>) redoes it.

Both work right after a menu command, without clicking back into the worksheet. In a text box, such as the calculator's formula, they undo your typing instead.

## Saving your work {#saving}

StatLab keeps your work in two ways.

### Automatic saving in this browser {#autosave}

Every change is saved automatically in this browser on this computer, so closing the tab or the browser loses nothing: the worksheet, the output and the project details are there the next time you open StatLab.

This copy is **not a backup**:

- it lives only in this browser on this computer (it is not shared with other browsers or computers);
- clearing your browser's history or site data deletes it;
- a private or incognito window forgets it when you close the window.

To keep your work safely, save it as a project file.

### Project files (.statlab) {#projects}

A project file holds everything in one file that you keep wherever you like (your documents, a network drive, a USB stick, email):

- the worksheet: data, column names and types;
- the output: every analysis with its results and code, your notes, and what was done to the data (messages about opening, saving and exporting stay behind);
- the [project details](#project-details): title, description, and who saved it last;
- the settings of the report.

- **Save:** **File › Save project** or <kbd>Ctrl</kbd>+<kbd>S</kbd>. The first time, choose where to save it.
- **Save a copy under another name:** **File › Save project as…** or <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>.
- **Open:** **File › Open project…** or <kbd>Ctrl</kbd>+<kbd>O</kbd>. You can also drag a `.statlab` file onto the worksheet. Opening replaces the worksheet, the output and the project details. If you have unsaved work, StatLab first asks whether to save it; after opening, <kbd>Ctrl</kbd>+<kbd>Z</kbd> still brings the previous worksheet back.

Project files saved by older versions of StatLab open as before, with an empty output.

The project's name appears in the top-right corner and in the browser tab. A dot (**•**) next to it means there are changes you have not saved yet.

**How saving works depends on your browser:**

| Browser | What Save does |
| --- | --- |
| Chrome, Edge | Writes over the same file each time, after you choose it once. |
| Firefox, Safari, others | Downloads a new copy to your Downloads folder each time. Accents are removed from the file name (*Sin título* becomes *Sin titulo*) so every browser keeps the name and extension. |

### Sharing a project with a coworker {#sharing}

A project file opens the same way on any computer with a browser, so it is the way to share your work: your coworker sees the same data, results, notes and history, adds to them, and sends the file back.

1. Choose **File › Download a copy to share**. The project downloads as a `.statlab` file, without changing where **Save** writes.
2. Send the file by email, chat or a shared folder.
3. Your coworker opens [statlab.cc](https://statlab.cc), chooses **File › Open project…** and picks the file. Nothing to install, no account.
4. They look, run more analyses, add notes, and save it (**File › Save project**). Then they send the file back.
5. You open the file they sent: their results and notes are at the end of the output, signed with their name.

Results and notes show who added them and when, once each of you writes your name in **File › Project details…** (it is kept in your browser, and goes into the files you save). Opening a project replaces what you have open, so save your own copy first if you want to compare.

The file holds your data in plain form, as the Show code scripts do: share it only with people who may see the data.

### Notes {#notes}

**Add note**, at the top of the output, writes a comment where you are in the log: what you checked, what you decided, a question for a coworker. <kbd>Ctrl</kbd>+<kbd>Enter</kbd> (<kbd>⌘</kbd>+<kbd>Return</kbd> on a Mac) saves it and <kbd>Esc</kbd> cancels. **Edit** under a note changes it; the note then says *edited*. Notes are saved with the project and go into the report.

### Project details {#project-details}

**File › Project details…** holds:

- **Project title**, which heads the report, and a **description**: the problem, the goal, or what a coworker should know first. Both are saved with the project.
- **Your name**, which signs the results and notes you add and the projects you save. It is kept in this browser, not in the project, until you save a file.

### Starting over {#new}

**File › New project** starts with an empty worksheet and an empty output, after asking whether to save unsaved work. Press <kbd>Ctrl</kbd>+<kbd>Z</kbd> to bring the previous worksheet back.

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
| **Decimal separator** | Point (`1.5`) or comma (`1,5`). When every number in the file has three digits after its separator (`25.012`, `1,234`), the numbers alone cannot tell: a comma-separated file then uses the point, a semicolon-separated one the comma, and for tabs or bars StatLab follows this computer's language and says so above the preview, since a wrong choice reads each number a thousand times off. |
| **Dates** | Day/month/year, month/day/year or year-month-day. |
| **First row has column names** | Uncheck it if the first row is data. |
| **Sheet** | For a workbook with several sheets, which one to import. |
| **Put the data** | When the worksheet already has data: **Replace the worksheet**, or **Add after the current columns**. |

Press **Import** to bring the data in, or **Cancel** (or <kbd>Esc</kbd>) to leave the worksheet as it was. The output records what was imported. <kbd>Ctrl</kbd>+<kbd>Z</kbd> undoes an import.

Delimiter, decimal separator and dates are settings for text files only; Excel files store real numbers and dates.

### Good to know {#import-tips}

- **Text encodings.** Files saved by Excel as *CSV* (Windows-1252) or *CSV UTF-8*, and Excel's *Unicode Text*, are all read correctly, accents included.
- **Codes with leading zeros.** In Excel files, cells stored as text keep their text: lot number `0012` stays `0012`. In a CSV file there is no such marking, so a column of `0012`, `0013`… is read as numbers. Use an Excel file to keep the zeros.
- **Duplicate names.** If an imported column name is already in use, StatLab adds a number: *Line_2*.
- **Blank rows at the end** of a file are ignored.
- **TRUE/FALSE** cells from Excel are imported as text.
- **Missing values written as words.** In a column of numbers or dates, `NA`, `N/A`, `#N/A`, `NaN`, `NULL` and a lone `-` are read as missing values. In a column with other text they stay as written.
- **Numbers stored as text.** A number Excel stores as text among real numbers (the green triangle) is read as a number. A whole column of them, or codes such as `0012`, `+5` or `1e5`, stay text.
- **Chart sheets** in a workbook are left out; only worksheets are listed.

## Exporting data {#exporting}

**File › Export data** saves the worksheet as:

- **CSV file:** readable by Excel and any other program. StatLab writes it the way Excel in your region expects: commas and decimal points where people write `1.5`, semicolons and decimal commas where they write `1,5`. Dates are written as `2026-12-02`, which every program reads the same way. Missing values are blank.
- **Excel workbook (.xlsx):** one sheet called *Data*, with the column names in bold in a frozen first row, and real numbers and dates.

The first row holds the column names (or the label, such as C3, for a column without a name). The file name follows the project name, or *Untitled*. Export saves a copy: it does not change your project.

## Reports {#report}

**File › Report…** writes up the project for someone who will read it: the title and description from Project details, the data, and each result with its table, summary plot and explanation, in Output order. The dialog lists what the report can hold, each with a check box, and shows the report as it will print next to the list.

- **Cover:** the title, the description, who prepared the work (the names that signed results and notes, and yours), the date and the project file's name.
- **Data:** the worksheet as a table, at most its first 500 rows. It starts unticked when the worksheet has more than 1,000 cells.
- **Each analysis,** with boxes for its table, its graph, **In plain words**, **The details** and the Python code (unticked at first). Untick either explanation to leave it out. Analyses that failed or are still running are left out.
- **Notes** start ticked; **messages** such as imports start unticked.

The small buttons next to an item download just that piece: the data or a table as **CSV** or **Excel**, a graph as **SVG** (sharp at any size) or **PNG** (for slides), and the code as a **.py** script or an **.ipynb** notebook.

The buttons at the bottom download the whole report:

- **Print…** opens your browser's print dialog, with numbered pages; most browsers can also save a PDF from there.
- **PDF** has numbered pages, bookmarks for each section and working links. It uses fonts every PDF reader has, which cover English, Spanish and the other Western European languages; letters from other alphabets show as `?`, so use the web page for those.
- **Web page (HTML)** is one file that opens in any browser.
- **Markdown** is plain text with tables, for wikis and notes apps, with the graphs embedded in the file.
- **Everything (ZIP)** holds the report in all three formats, each graph as SVG and PNG, each table as CSV, each script as a `.py` file, every script together in one notebook (`code/notebook.ipynb`), all the data as CSV, and the project file.

The paper size follows your browser's region (Letter in the Americas and the Philippines, A4 elsewhere) unless you choose one. Your choices are saved with the project, so a coworker who opens it gets the same report; **Back to the defaults** clears them. Reports are made in your browser: nothing is uploaded.

## Recipes {#recipes}

A recipe is a list of StatLab commands with their settings, columns by name. Saved from your results, it holds no values from the worksheet, so you can run the same analyses again on next week's data or share them with a coworker. A recipe can also carry a whole project: its data, title and description, and notes between the analyses. That is how an AI assistant hands you a finished project (see [StatLab for AI assistants](#ai-assistants)). Recipes run the **Stat** and **Graph** commands, and the **Data** and **Calc** commands that prepare the data for them: sort, subset, stack, unstack, recode, change data type, extract from dates, the calculator, patterned and random data, and probability distributions.

### Save a recipe {#save-recipe}

**File › Save recipe…** lists the results in the output, each ticked. Untick the ones to leave out, give the recipe a name (the project's name at first) and check the preview, which shows the file as it will be saved. **Save** writes `name.recipe.json` (in Chrome and Edge you choose where; other browsers download it), and **Copy** puts the text on the clipboard. Each result goes in with every setting it ran with, so the recipe makes the same result on the same data. Results made before StatLab kept their settings can't go in a recipe and aren't listed. It holds the analyses only; to save what you did to the data too, use the [command history](#history).

### Run a recipe {#run-recipe}

**File › Run recipe…** takes a recipe pasted into its box, an AI assistant's whole answer (StatLab reads the first JSON block in it) or a file from **Open a recipe file…**. **File › Open project…** also opens a recipe file (`.json`) straight into Run recipe, and so does dropping one on StatLab, or a text file holding an assistant's answer. Before anything runs, StatLab checks each step against the worksheet as it is now and lists the steps:

- **✓** the step is ready; the columns it will read are shown under it.
- **✕** the step can't run, with each reason: a column the worksheet doesn't have, a setting that is missing, misspelled or out of range, settings the dialog would refuse (such as subgroups of 1 on an Xbar-R chart), or a command that is planned for a later phase.
- **✎** a note, which goes into the output as it is.

The button says what will run, such as **Run 3 steps** or **Run 2 of 3 steps**. Each step adds a result or a note to the output, or changes the worksheet, just as its dialog would; a step that changes the worksheet can be undone, and the steps after it are checked against the worksheet it leaves. A message in the output names the recipe and how many of its steps ran. The results show their code, go into reports and follow their data like any other. If the project has no title yet, it takes the recipe's name and description.

A recipe that brings its own data starts a new project. Run recipe then shows a **Data** section with each column, its type and the number of rows, and the steps are checked against those data, not your worksheet. If the data have a problem, such as text in a numeric column or two columns with the same name, StatLab names each one by column and row, and nothing runs until whoever wrote the recipe fixes it. **Start the project** asks whether to save your current work (as File › Open project… does), then puts the data in the worksheet, takes the recipe's name and description as the project's details, and adds its notes and results in order, ready for **File › Report…**.

Columns are found by name, in any case; a column without a name is `C1`, `C2` and so on by its place. A setting a step leaves out takes the value its dialog starts with. The [Learn article on recipes](https://statlab.cc/learn/recipes/) shows the file format.

### Command history and saved scripts {#history}

**File › Command history…** lists, in order, what you ran since you opened this project: each **Data**, **Calc**, **Stat** and **Graph** command with what it did or the columns it read. Tick the ones you want (**Tick all** and **Tick none** help), then:

- **Run them again** on the worksheet as it is now, in the same order. If a command can't run any more (a column it names is gone, say), StatLab opens [Run recipe](#run-recipe) with the list, which says why.
- **Save as recipe…** writes them as a recipe file: a script that repeats the whole job, from sorting and calculating columns to the charts, on next week's data. Give it a name first.
- **Copy** puts the same recipe on the clipboard.

A command you undid is marked **undone** and starts unticked, and so do the earlier settings of a result you [edited](#remember). A script leaves out what you typed, pasted or imported, rows and columns you inserted or deleted by hand, and the run sheets of experiments and gage studies: the list says so where they happened. If a later command needs those columns, the worksheet must have them before you run the script.

The history belongs to this session: opening or starting a project begins a new one. To keep the work, save it as a recipe. A recipe with Data or Calc commands is written as version 3, which an earlier StatLab refuses rather than run in part; one with analyses only is still version 2.

### StatLab for AI assistants {#ai-assistants}

With an AI assistant, you don't need to know StatLab to get a finished project. **Assistant › Don’t know where to start?** downloads a Markdown file for the assistant; anyone can also download it from the site, without opening StatLab, at [statlab.cc/ai/statlab-for-ai-assistants.md](https://statlab.cc/ai/statlab-for-ai-assistants.md) ([in Spanish](https://statlab.cc/ai/statlab-para-asistentes-de-ia.md)).

1. Give the file to your assistant (attach it in a chat, or add it to a project) and say what you want to find out, such as "Is lathe 3 capable of holding 25.00 ± 0.05 mm?".
2. The assistant interviews you, as the file tells it: your question, the facts it needs (specification limits, how the samples were taken), then your data, which you paste from a spreadsheet, attach or type. It reads the data back to you, asks about anything odd and proposes a plan.
3. It writes one project: your data, a title and description, notes that tell the story, and the analyses in order. It gives it to you as a `.json` file or as a block of text.
4. Open the file with **File › Open project…** (or drop it on StatLab), or paste the answer into **File › Run recipe…**. Check the list and click **Start the project**: every analysis runs, and the project is ready for **File › Report…**. If StatLab names a problem, send its message back to the assistant.

**Which assistant to use.** Five assistants can do this well, each in its reasoning mode: it takes a moment longer, but follows the file's rules and copies your data without mistakes. A fast or "instant" mode may skip steps or drop values.

| Assistant | At least | Effort |
| --- | --- | --- |
| ChatGPT | The Thinking model, on a paid plan (the free plan's Think option is enough for a small project) | Medium; High for large data |
| Claude | Sonnet or Opus (not Haiku), with extended thinking on | On; more for large data |
| Gemini | Pro, or Flash with Thinking (not Fast or Flash-Lite) | Medium; High for large data |
| Grok | Its thinking mode, Think or Expert (not Fast) | Think; Expert for large data |
| DeepSeek | DeepThink on | On |

"Large data" means more than about 500 values or more than five analyses. Model names change often; pick the newest model at the level in the table. With more data than an assistant can copy reliably, it asks you to import the file into StatLab yourself and writes the analyses for it.

You don't need to know any statistics: describe what's going wrong in your own words ("scrap went up on line 2", "the customer says our parts are oversized"). The file starts from about 40 common problems on the shop floor and in the office, from scrap and complaints to drifting dimensions, downtime and late deliveries, with the questions to ask about each and the analyses that answer it, so the assistant can pick the right ones for you and explain each in plain words.

The file holds every command StatLab can run, with each setting, its values and default and the rules between settings, which question each command answers, the project format with a worked example, and the commands that aren't built yet, so the assistant never invents one. It tells the assistant never to state results: every number comes from StatLab's tested code. If you paste results back, it helps you read them and can write a closing note with the findings.

Made from the app, the file also lists your worksheet's column names, types and counts, so the assistant can write a recipe for data you already have. Tick **Add each column's summary statistics** to include each column's mean, standard deviation, minimum and maximum (distinct values for text, first and last date for dates); otherwise the file holds no values from your data.

Data you give an AI assistant go to the company that runs it, so whether you may share them, or even column names, is up to your organization's rules. StatLab itself uploads nothing.

### The command line {#command-line}

To run a recipe without opening the app, for example on each new file a test bench writes, use StatLab's command line. It needs [Node.js](https://nodejs.org/) 22 or later; npm, which comes with Node.js, gets it from statlab.cc:

```
npx -y https://statlab.cc/cli/statlab-2.8.0.tgz run weekly.recipe.json lot-12.csv -o lot-12.pdf
```

Or install it once with `npm install -g https://statlab.cc/cli/statlab.tgz` and type `statlab` (run the install again to update it).

Without Node.js, download the program for Windows, macOS (Apple silicon or Intel) or Linux from [StatLab's releases on GitHub](https://github.com/andres39-spec/Statlab/releases/latest), each with a `.sha256` file to check it, rename it `statlab` (`statlab.exe` on Windows) and run it the same way, `statlab mcp` included. On macOS and Linux, make it executable first with `chmod +x statlab`; the programs aren't signed, so macOS asks you to allow it in **System Settings › Privacy & Security** the first time. The Linux programs need glibc 2.34 or later (Ubuntu 22.04, Debian 12, RHEL 9 and later); on older systems use npx.

- `statlab run <recipe> [data]` checks every step as **File › Run recipe…** does and, when all are ready, runs them and writes the files you name with `-o`: the report (`.pdf`, `.html` or `.md`), the report with its graphs, tables, code and data in a ZIP (`.zip`), the project (`.statlab`) or the code as a notebook (`.ipynb`). Without `-o` it writes a PDF named after the data file. A recipe that brings its own data, such as a project an AI assistant wrote, runs without a data file; its name and description become the report's title and description.
- `statlab check <recipe> [data]` lists the steps with ✓ or ✕ and the reasons, and runs nothing.
- `statlab ai-file [data]` writes the file for AI assistants with the data's column names; `--statistics` adds each column's summary statistics.
- `statlab mcp` serves StatLab's tools to an AI app on your computer (see [Connect an AI app](#mcp)).

The data can be a CSV or text file (the delimiter, decimal mark, dates and column names are detected as in **File › Import data…**), an Excel workbook (`--sheet` picks the sheet) or a `.statlab` project, whose results the run adds to. `--lang es` and `--locale es-MX` set the language and the number formats, which otherwise follow the computer's; `--title` names the report. The exit status is 0 when every step ran, 1 when a step wasn't ready or an analysis failed, and 2 for any other problem, so a script can tell. `statlab help` lists every option.

The data stays on your computer, and nothing else is downloaded: the package holds StatLab's own Rust code, the same analyses, reports and recipe checks as the app, compiled to WebAssembly, so it doesn't need Python or an internet connection to run.

### Connect an AI app (MCP) {#mcp}

AI apps that support the Model Context Protocol (MCP), such as Claude, Codex and others, can run StatLab on your computer themselves: they check and run the project, write the report and the `.statlab` file, and read the report back to explain it. `statlab mcp` is that connection; the app starts it when it needs it, and it needs Node.js 22 or later, like the command line, or the program from GitHub in its place.

In Claude Code, the easiest way is StatLab's plugin. Type these two commands in a terminal (or, inside Claude Code, the same with `/plugin` in place of `claude plugin`):

```
claude plugin marketplace add andres39-spec/Statlab
claude plugin install statlab@statlab
```

Plugins from this repository don't update by themselves unless you turn that on in `/plugin` › Marketplaces; to update by hand, run `claude plugin marketplace update statlab`, then `claude plugin update statlab@statlab`. For reports in Spanish, ask Claude: every tool takes the language.

In other apps, add the server yourself:

```
claude mcp add statlab -- npx -y https://statlab.cc/cli/statlab-2.8.0.tgz mcp
codex mcp add statlab -- npx -y https://statlab.cc/cli/statlab-2.8.0.tgz mcp
```

Other apps take the same command in their settings: `npx` with the arguments `-y`, `https://statlab.cc/cli/statlab-2.8.0.tgz` and `mcp`. Add `--lang es` for Spanish reports. `npx` keeps the copy it first downloads from an address, so the address carries the version: when a new version comes out, this guide shows its address, and you add the server again with it. To keep up without that, install the command line once with `npm install -g https://statlab.cc/cli/statlab.tgz` (run it again to update) and add `statlab mcp` as the server, for example `claude mcp add statlab -- statlab mcp`.

Then ask the app to use StatLab with your question. It gets four tools:

- **get_guide** gives it the same guide as the file for AI assistants, so it interviews you and plans the analyses the same way.
- **describe_data** reads a data file on your computer (CSV, text, Excel or a `.statlab` project) and tells it the columns, their types and summary statistics, never the values.
- **check_recipe** checks a recipe against a data file or the data it brings, and names every problem.
- **run_recipe** runs it and writes the files it names: the report (PDF, web page, Markdown or ZIP), the project and the code as a notebook. It answers with what the report says, without your data, so the app can explain the results quoting StatLab's numbers.

The tools read and write files where the app asks, relative to the folder the app started them in. From a data file, the app gets only column names, types and summary statistics, and the report text without the data table; anything you paste into the chat, though, goes to the app's company, as with any assistant.

## Project workspace {#workspace}

An improvement project follows a roadmap: DMAIC's Define, Measure, Analyze, Improve and Control, or another set of phases. The **Project** menu keeps that roadmap in the project file, beside the data and the analyses, so each tool and result sits in the phase it serves and each phase ends with a review.

### Start a workspace {#workspace-new}

Choose **Project › New workspace…** and pick a roadmap. Each one names its phases and what it is for: DMAIC to improve an existing process, DMADV and CDOV to design a new product or process, dominant-cause search, 8D for a customer complaint, A3, PDCA, a kaizen event, QFD, or Just do it for a quick fix. **Create** opens the workspace's pane beside the Output and the worksheet. A project has one workspace; starting another asks first, and replaces its tools and reviews but keeps the analyses in the Output pane.

**Project › Show workspace** hides the pane and shows it again. It opens by itself when you open a project that has a workspace, and when StatLab restores your work after a reload.

### Phases and tollgates {#workspace-phases}

The top of the pane shows the roadmap's phases in order: the current phase is filled, a phase that passed its review shows a ✓. Click a phase, or move between them with the arrow keys, Home and End, to see its work. For the phase you are looking at, the pane shows:

- **Tollgate**: what the review at the end of the phase approves, such as "an approved charter with a baseline metric and a goal".
- **Tools**: the tools you added to this phase. Click one to open it, or × to remove it (**Undo** puts it back). Pick another under **Tool to add**: the tools usual in this phase come first, then every tool by family.
- **Analyses**: the results attached to this phase. Click one to scroll the Output pane to it.
- **Suggested analyses**: the analyses this phase usually needs. Each opens its dialog.

**Tollgate review…** (in the pane, or **Project › Tollgate review…** for the current phase) lists the phase's questions as check boxes, with notes, the reviewer's name (your name from Project details, to start) and the date. **Save** keeps your answers. **Pass the phase** marks it passed with the reviewer and the date and makes the next open phase current. A passed phase can be reopened from the same dialog, and it becomes current again.

### Tools {#workspace-tools}

The **Project** menu lists the tools by family: Define and Plan, Maps, Ideas and Causes, Risk and Control, Decisions, Lean, and Improve and Hand Off. Choosing one adds it to the current phase and opens it; without a workspace, StatLab asks for a roadmap first.

A tool opens in its own window. Its fields are labelled boxes; a table has **Add row**, and each row can move up or down or be removed with the buttons at its end. Values worked out from the others (such as the gap between a charter's baseline and goal) are shown as they are worked out, never typed, and a table's totals sit beneath it. The tool's title, at the top, names it in the pane and in reports. Under the title is what the tool is for and, below its buttons, a link to its lesson in Learn. What you type is kept as you go, with the project: **Done** closes the window.

Coded values, such as an FMEA's action priority, a Kano category or an idea's quadrant, are shown as words. Many tools draw a picture of what you typed beneath their fields, as the Output pane draws charts, and the storyboard report carries it: the fishbone, mind map, CT tree and CTQ tree as trees; the cause-and-effect matrix, Pugh matrix, house of quality, Kano analysis and the FMEAs as bars (an FMEA's by RPN, colored by action priority, with a mark at the RPN after the action); the stakeholder analysis and impact vs. effort as grids; the SWOT as its four quadrants; the project plan as a Gantt chart; the process map and value stream map as flows; line balancing, quick changeover, the 5S audit, the work combination chart and process certification's readiness by area as bars; and the Monte Carlo simulation as a histogram.

A new tool starts from what the project already holds, where one tool feeds another:

- A **cause-and-effect matrix** starts with every cause on the project's fishbones as an input, its category as the step, and three outputs to weigh.
- A **process FMEA** starts with the last cause-and-effect matrix's inputs that scored at or above the mean total (the mean over the inputs that have at least one score), highest first, at most 15.
- A **control plan** starts with the last process FMEA's process as its part and a row for each failure mode with a cause, its controls as the control method.
- A **key-settings lock plan** starts with the last control plan's characteristics, each with its step, its specification as the tolerance, its owner and its reaction plan; without a control plan, with the last cause-and-effect matrix's top inputs. At most 15.
- A **CTQ tree** starts with each voice's need and CTQ from the voice of the customer.
- A **solution desirability matrix** starts with the last Pugh matrix's concepts.
- A **pilot plan** starts with the charter's metric, unit, baseline and goal.
- A **handoff checklist** starts with the action plans' actions not yet done, with their owners and dates.
- **Standard work** takes its takt time from the last line balance, and a **work combination chart** its steps and takt from the last standard work (or the takt from the last line balance).
- A new **5S audit** of an area starts with the last audit's area, with its scores kept as an earlier audit.

The FMEAs' **action priority** (high, medium or low, from severity, occurrence and detection) follows StatLab's own criteria, written out in the [FMEA lesson](https://statlab.cc/learn/fmea-explained/), not the AIAG-VDA handbook's table; a plant that holds a license to that table can use it beside the ratings.

The **key-settings lock plan** and **process certification** (**Project › Risk and Control**, in the dominant-cause roadmap's phase Lock it in) close a dominant-cause search. The lock plan lists each key setting with its target and tolerance, who may change it, how it is locked (a physical lock or seal, a fixture or fixed stop, a software lock or password, an interlock, a visual control or other), where, how often it is checked and the reaction plan, and works out the share of settings with an owner, with a lock method, with a check frequency, and with all three. Process certification is a checklist by area (management, equipment, materials, measurement, method, environment and people), each item ready, not ready or not applicable with a note; it gives the readiness, the share of the applicable items that are ready (an item with no status counts as not ready), overall and for each area, and says whether production may start: yes only when every applicable item is ready. See the [lock plan](https://statlab.cc/learn/key-settings-lock-plan/) and [process certification](https://statlab.cc/learn/process-certification/) lessons.

The **Monte Carlo simulation** (**Project › Risk and Control**) draws each input from its own distribution (normal, uniform, triangular or lognormal) and works out the output's formula, written as in the calculator (such as `Housing - (A + B + C)`), run by run: 10 to 1,000,000 runs (10,000 when blank) from a seed (1 when blank), so the same seed gives the same result. It gives the output's mean, standard deviation, percentiles, the parts per million outside the specification limits, Pp and Ppk, and each input's share of the variation, with the output's histogram against the limits.

### Attaching analyses {#workspace-analyses}

While a workspace is open, each analysis in the Output pane has a **Phase** list beside its title. Choose the phase the result belongs to, or **No phase**. An analysis you run while a workspace is open goes to the current phase by itself, so the evidence for each tollgate collects as you work.

The workspace is saved in the `.statlab` file with everything else, and autosaved in this browser.

### Storyboard report {#workspace-storyboard}

When the project has a workspace, **File › Report** writes it as a storyboard, the project told phase by phase; **Project › Storyboard report…** opens the same dialog. Its item **Storyboard: the project phase by phase, with its tools** is ticked to start; untick it for the plain report of the analyses. The storyboard opens with the roadmap and a table of its phases, then takes each phase in order: its status (passed, by whom and when, or open), its tollgate, the checklist's answers and notes, each tool filed in the phase with what it is for, its fields and tables (worked-out values included, empty fields and rows left out) and its drawing, and the analyses attached to the phase. What is attached to no phase follows, then the data. It comes in every format File › Report writes: HTML, Markdown, PDF and the rest.

## Changing your data: the Data menu {#data}

The **Data** menu rearranges and converts the data in your worksheet. Every command:

- opens a dialog that starts from the column you selected, so select a cell in the column you mean first;
- shows what it will do before you press **OK**, where it can (how many rows a subset keeps, for example);
- changes the worksheet as **one step** that <kbd>Ctrl</kbd>+<kbd>Z</kbd> undoes;
- writes what it did in the **Output** pane.

New columns go after the last column in use, and take a name based on the original (*Line_coded*, *Measured_weekday*). If that name is taken, a number is added (*Line_coded_2*).

### Sort {#sort}

**Data › Sort…** puts rows in order.

1. Under **Columns to sort**, choose the columns that move. All columns are chosen at first, which keeps every row together. Columns you leave out stay as they are.
2. Choose **Sort by** and its **Order**. Add up to two **Then by** columns to break ties: sort by *Line*, then by *Diameter* from largest to smallest.
3. Press **OK**.

Missing values go last, ascending or descending. Text sorts the way people read it: upper and lower case sort together, and numbers inside the text compare by value, so *Line 2* comes before *Line 10*. Rows that tie keep their order.

### Subset worksheet {#subset}

**Data › Subset worksheet…** keeps or deletes rows.

- **By a condition:** a formula that is true for the rows you mean, written as in the [calculator](#formulas). For example `'Diameter' > 10.5`, `Line = "A"`, or `Shift = "Night" AND NOT ISMISSING(Diameter)`.
- **By row numbers:** a list such as `1:10, 15, 20:25`.

Then choose **Keep these rows, delete the rest** or **Delete these rows**. The dialog tells you how many rows remain before you press **OK**. Rows are kept or deleted across every column, so each row stays together.

> **Tip.** Subset changes this worksheet. To keep the full data, save the project first (or undo afterwards).

### Stack and unstack columns {#stack}

Data often arrives with one column per group (*Before*, *After*), while most analyses want one column of values and one column saying which group each value belongs to. Stack and unstack switch between the two layouts.

**Data › Stack columns…** puts the chosen columns one under the other in a new column (named *Stacked* unless you change it). With **Also store which column each value came from** checked, a second new column (*Source*) holds each value's column name. Mixing numbers and text gives a text column.

**Data › Unstack column…** does the reverse. Choose the **Column to unstack** and the **Groups** column: each different group value becomes a new column, in the order the groups first appear, named like *Diameter_A*, *Diameter_B*. Rows with no group are left out.

### Recode values {#recode}

**Data › Recode values…** replaces values by rules, for example shift codes `1`, `2`, `3` with *Morning*, *Afternoon*, *Night*.

1. Choose the **Column**.
2. Fill in one rule per row: a **Current value** and its **New value**. **Add a rule** gives more rows. A current value can be:
   - one value: `3`, `Line A` (text must match exactly, including capitals);
   - a range of numbers: `1:5` covers every value from 1 to 5;
   - `*`: missing values.
3. Choose **In a new column** (*Column_coded*) or **Replace the original column**.

Values that no rule matches stay as they are. The new column is numeric if every result is a number, and text otherwise.

### Change data type {#change-type}

**Data › Change data type…** converts a column between numbers, text and dates and times. The dialog shows what the column holds now.

| From | To | What happens |
| --- | --- | --- |
| Text | Numbers | Each value is read as you would type it. Values that are not numbers become missing, and the output says how many. |
| Text | Dates | Read in your region's date order. Values that are not dates become missing. |
| Numbers or dates | Text | Each value becomes text, written in full as you would type it. |
| Dates | Numbers | Day numbers, as in Excel: `46358.5` is 2 December 2026 at 12:00. |
| Numbers | Dates | Excel day numbers back into dates. |

This is the fix for a column that became text because of one stray value: correct or clear that value, then change the column back to numbers.

### Extract from date/time {#extract-date}

**Data › Extract from date/time…** takes one part of each date in a date column into a new numeric column: the year, quarter, month, day of the month, day of the week (Monday is 1), week of the year (ISO weeks, which start on Monday), hour, minute or second. **Date without the time** gives a date column with the time removed, handy for grouping readings by day.

### Inserting and deleting rows and columns {#rows-columns}

These four commands act on the cells you have selected; they open no dialog.

- **Data › Insert rows** adds as many empty rows as you have selected, above the selection. Every column moves down, so rows stay together.
- **Data › Delete rows** deletes the selected rows from every column.
- **Data › Insert columns** adds as many empty columns as you have selected, to the left of the selection.
- **Data › Delete columns** deletes the selected columns, with their names. Columns to the right move left and are relabelled (C4 becomes C3).

To delete rows 5 to 9, for example, click row number 5, <kbd>Shift</kbd>+click row number 9, and choose **Data › Delete rows**.

### Plant-floor data entry {#plant-floor}

**Data › Plant-floor data entry…** turns a tablet or a phone beside a machine into a station: the operator enters each reading and sees a live control chart, with an alarm in words when something has changed. The article [Plant-floor data entry](https://statlab.cc/learn/plant-floor-data-entry/) works a whole shift.

**Set the station up** (an engineer, once):

- **What is measured or counted**, its unit and the **Chart**: I-MR, Xbar-R, Xbar-S, P, NP, C, U or Pre-Control. Give the specification limits if there are any; Pre-Control needs them.
- **The chart's limits come from**: the station's first points (20 unless you say otherwise), which then stay fixed; readings already in the worksheet; or known values.
- **Tests that raise an alarm**: 1, 2, 5 and 6 unless you choose others; the moving range takes only test 1. **Answers to an alarm** holds the causes and actions the operator picks from.
- **Other things to record with each reading**, one a line: `Operator: Ana, Luis` gives a list to choose from, `Lot` a box to type in.
- **The readings go into** new columns, a column already there, or the station's own columns after its last reading.

**Enter readings** with the keypad on the screen, a keyboard, a gauge that types like one, or by pasting a column; <kbd>Enter</kbd> writes each one. A comma or a point marks the decimals, whatever your region. Counts have **+** and **−** keys; a count of none is typed as 0, so an empty <kbd>Enter</kbd> writes nothing. Each reading goes into the worksheet at once with its time, as one step, so autosave keeps it, and **Undo last reading** takes it back. A reading far from anything expected is asked about first, never dropped without a word; until you answer, it and the readings after it are kept with the project, and the station doesn't close over them.

**When an alarm comes**, it says which reading and why, and whether it comes from the **Chart** or the **Specification**. It waits, while entry goes on, until **Write what was found and done** is answered; the answer goes into the *Found* and *Done* columns beside the reading, and the chart marks the point ✓. After that, the tests that count points in a row start again. **Alarm sound** turns a sound on or off (off to begin with).

**Send the chart to Output** adds the chart as an ordinary result. **Exit** (or <kbd>Esc</kbd>) returns to StatLab with the readings in the worksheet. If the page closes with the station open, it opens there again. The station is saved with the project; a project that has one cannot be opened by earlier versions of StatLab.

## Calculating: the Calc menu {#calc}

### The calculator {#calculator}

**Calc › Calculator…** computes a new column from a formula, row by row, like a spreadsheet formula filled down a column.

1. Under **Store the result in**, keep **New column** and optionally give it a name, or choose an existing column to overwrite (it keeps its name).
2. Type the **Formula**, for example `'Diameter' - 10` or `ROUND(MEAN(Width), 2)`. To add a column or a function at the cursor, choose it under **Insert a column** or **Insert a function** and press **Insert**.
3. Watch the **Preview**: it shows the kind of result and its first values, or what is wrong and where.
4. Press **OK** (or <kbd>Enter</kbd> in the formula; <kbd>Shift</kbd>+<kbd>Enter</kbd> starts a new line).

The output says which formula went into which column, so your work stays traceable.

### The super calculator {#super-calculator}

**Calc › Super calculator** (<kbd>Ctrl</kbd>+<kbd>K</kbd>) opens a calculator panel beside the worksheet for quick answers: a probability, a critical value, the mean of a column, a unit conversion. It uses the same [formulas](#formulas) as the calculator, plus variables, and it never changes the worksheet.

1. Type an expression, for example `NORMINV(0.975)` or `MEAN(Diameter) + 3 * STDEV(Diameter)`. The answer appears under the box as you type, or what is wrong and where.
2. Press <kbd>Enter</kbd>. The line and its answer join the list above, and the box empties for the next one.
3. Press <kbd>↑</kbd> and <kbd>↓</kbd> to bring back earlier lines, to fix or reuse them.

**Variables.** Write `name = formula` to keep an answer under a name, then use the name in later lines. For example, a quick Cp:

```
usl = 10.1
lsl = 9.9
s = STDEV(Diameter)
(usl - lsl) / (6 * s)
```

`ans` always holds the last answer, so `ans * 1000` carries it on. The **Variables** list shows what you have stored; click a name to put it in the box.

- Variable names follow the rules for bare column names (letters, digits and `_`) and ignore case. They cannot be the name of a function, `AND`, `OR`, `NOT` or `ans`.
- A variable hides a column with the same bare name. Write the column in quotes (`'Diameter'`) or as `C1` to reach the column.
- `:=` and `LET x = …` store a variable too. Since `=` at the start of a line stores a variable, compare with `==` there: `x == 5`.

**Columns.** A formula that works row by row, such as `Diameter - 10`, gives a whole column; the list shows how many values and the first few. Keep it in a variable to use with column functions later (`d = Diameter - 10`, then `MEAN(d)`). To put it in the worksheet, press **Copy** and paste it into a column, or use [Calc › Calculator…](#calculator).

**Copy** puts an answer on the clipboard at full precision (15 significant digits), and a column as one value per line. The list shows up to 12 significant digits.

The super calculator remembers its lines and variables in this browser until you press **Clear**. <kbd>Esc</kbd> or the × button closes it.

### Formula reference {#formulas}

**Columns.** Write `C1`, `C2`… or the column's name in single quotes: `'Wall thickness'`. A name made only of letters, digits and `_` also works without quotes: `Diameter`, `Diámetro`. Upper and lower case do not matter. To put a single quote inside a quoted name, double it: `'Operator''s note'`. A label past the worksheet's last column, such as `C50` in a worksheet of 8 columns, is an error rather than missing values, so a mistyped number is caught.

**Values.** Numbers always use a decimal point in formulas (`2.5`), whatever your region, because the comma separates values in functions; you can also separate them with `;`. Text goes in double quotes: `"Line A"`. A lone `*` stands for a missing value.

| Operators | Meaning |
| --- | --- |
| `+` `-` `*` `/` | add, subtract, multiply, divide |
| `^` or `**` | power: `C1 ^ 2` |
| `&` | join as text: `Line & "-" & Shift` |
| `=` `<>` `<` `<=` `>` `>=` | compare (`==` and `!=` work too); true is stored as 1 and false as 0 |
| `AND` `OR` `NOT` | combine conditions (`&&` `\|\|` `!` work too) |
| `( )` | group: `(C1 + C2) / 2` |

Powers come before a minus sign and are worked from the right, as in mathematics: `-2^2` is −4 and `2^3^2` is 512. Excel gives 4 and 64, so write `(-x)^2` to square a negative number. A formula may nest up to 100 parentheses and hold about 500 terms; for longer sums, use `SUM` over a column.

**Row by row.** Most functions work on each row: `SQRT(Area)` takes the square root of every value.

| Kind | Functions |
| --- | --- |
| Math | `ABS`, `SQRT`, `EXP`, `LN`, `LOG10` (or `LOG`), `SIN`, `COS`, `TAN`, `ASIN`, `ACOS`, `ATAN` (radians), `SIGN`, `FLOOR`, `CEILING`, `ROUND(x, digits)`, `MOD(x, y)`, `PI()` (or just `PI`) |
| Logic | `IF(condition, value if true, value if false)`, `ISMISSING(x)` |
| Text | `UPPER`, `LOWER`, `TRIM`, `LEN`, `LEFT(text, n)`, `RIGHT(text, n)`, `MID(text, start, n)`, `CONCATENATE(a, b, …)`, `TEXT(x)` (a number or date as text), `VALUE(text)` (text to a number) |
| Dates | `YEAR`, `MONTH`, `DAY`, `HOUR`, `MINUTE`, `SECOND`, `WEEKDAY` (Monday is 1), `DATE(year, month, day)` |

**Probability.** These work row by row too, so `NORMCDF(Diameter, 10, 0.05)` gives the cumulative probability of every value.

| Function | Gives |
| --- | --- |
| `NORMCDF(x, mean, sd)`, `NORMPDF(x, mean, sd)`, `NORMINV(p, mean, sd)` | the normal distribution. Leave out the mean and standard deviation for the standard normal (0 and 1). Excel's `NORMSDIST(z)` and `NORMSINV(p)` work too |
| `TCDF(x, df)`, `TPDF(x, df)`, `TINV(p, df)` | Student's t with df degrees of freedom |
| `CHISQCDF(x, df)`, `CHISQPDF(x, df)`, `CHISQINV(p, df)` | chi-square with df degrees of freedom |
| `FCDF(x, df1, df2)`, `FPDF(x, df1, df2)`, `FINV(p, df1, df2)` | F with numerator and denominator degrees of freedom |
| `LOGNORMCDF(x, location, scale, threshold)`, `LOGNORMPDF`, `LOGNORMINV(p, …)` | lognormal: location and scale are the mean and standard deviation of ln(x − threshold) |
| `EXPONCDF(x, scale, threshold)`, `EXPONPDF`, `EXPONINV(p, …)` | exponential, with the scale as its mean (1 / rate) |
| `WEIBULLCDF(x, shape, scale, threshold)`, `WEIBULLPDF`, `WEIBULLINV(p, …)` | Weibull |
| `GAMMACDF(x, shape, scale, threshold)`, `GAMMAPDF`, `GAMMAINV(p, …)` | gamma, with mean shape × scale |
| `BETACDF(x, a, b)`, `BETAPDF`, `BETAINV(p, a, b)` | beta, for values between 0 and 1 |
| `UNIFCDF(x, lower, upper)`, `UNIFPDF`, `UNIFINV(p, lower, upper)` | uniform between two ends |
| `BINOMPDF(k, n, p)`, `BINOMCDF(k, n, p)`, `BINOMINV(q, n, p)` | binomial: the chance of exactly k, or at most k, in n trials with probability p |
| `POISSONPDF(k, mean)`, `POISSONCDF(k, mean)`, `POISSONINV(q, mean)` | Poisson: the chance of exactly k, or at most k, events |
| `FACT(n)`, `COMBIN(n, k)` | n factorial, and the number of ways to choose k items from n |

The `…CDF` functions give the probability of a value at or below x (the lower tail), and the `…INV` functions turn a lower-tail probability back into a value (the inverse cumulative probability). So the two-sided 95% t value with 10 degrees of freedom is `TINV(0.975, 10)` (2.228), and the share of parts above an upper limit of 10.1 is `1 - NORMCDF(10.1, 10, 0.03)`. The threshold of the lognormal, exponential, Weibull and gamma, the lowest possible value, can be left out for 0. For counts, `BINOMINV` and `POISSONINV` give the smallest k whose cumulative probability reaches q. Past about 9 × 10^15 (2^53), where whole numbers can no longer be told apart, they give a missing value. With very large parameters (counts or degrees of freedom in the billions, say) a function gives a missing value rather than a wrong number wherever its calculation would keep fewer than about 6 significant digits or does not converge. Counts (k and n) are rounded down to whole numbers, and parameters outside their range, such as a standard deviation of 0 or a probability above 1, give a missing value. Every function is tested against reference values, agreeing to at least 12 significant digits at the tested points.

> **Coming from Excel?** Excel's newer T.INV, CHISQ.INV and F.INV match StatLab. Its older `TINV` is two-sided and its older `FINV` and `CHIINV` use the upper tail, so for those, `TINV(0.05, 10)` in old Excel is `TINV(0.975, 10)` here, and `FINV(0.05, 3, 10)` is `FINV(0.95, 3, 10)`.

**Whole columns.** These reduce a column to one value, which then applies to every row. Missing values are skipped. A result that is not a number, such as `MOD` of a value too large to hold, has no place in the order, so `MEDIAN` over it gives a missing value.

| Function | Gives |
| --- | --- |
| `MEAN`, `MEDIAN` | the average and the middle value |
| `STDEV` | the sample standard deviation (divides by n − 1, like Excel's STDEV.S) |
| `SUM`, `MIN`, `MAX`, `RANGE` | the total, smallest, largest, and largest minus smallest |
| `N`, `NMISS`, `COUNT` | the number of values present, missing, and in total |

So `('Diameter' - MEAN(Diameter)) / STDEV(Diameter)` standardizes a column, and `IF(Diameter > MEAN(Diameter) + 3 * STDEV(Diameter), 1, 0)` flags values more than three standard deviations above the mean.

**Dates.** Adding a number to a date adds days: `Measured + 7`. Subtracting two dates gives days: `Shipped - Made`; multiply by 24 for hours.

**Missing values** carry through: a missing value in a row gives a missing result for that row. Results that are undefined, such as dividing by zero or `SQRT(-1)`, are missing too, so one bad row never stops the whole column.

### Make patterned data {#patterned}

**Calc › Make patterned data…** fills a new column with a sequence: **From** a first value **To** a last one **In steps of** any size (negative to count down). **Repeat each value** and **Repeat the whole list** build the factor columns of a study:

| From, To, Step | Each value | Whole list | Result |
| --- | --- | --- | --- |
| 1, 3, 1 | 2 | 1 | 1 1 2 2 3 3 |
| 1, 3, 1 | 1 | 2 | 1 2 3 1 2 3 |
| 0, 1, 0.25 | 1 | 1 | 0 0.25 0.5 0.75 1 |

For example, 10 parts measured by 3 operators twice: parts 1 to 10 with each value repeated 2 times and the list 3 times, then operators 1 to 3 with each value repeated 20 times.

### Random data {#random-data}

**Calc › Random data…** fills new columns with random values from a distribution: for a simulation, a practice dataset or to see how much samples vary.

1. Choose the **Distribution** and type its parameters. The 13 distributions are those of [Probability distributions](#probability-distributions); the line under the list says what the parameters mean.
2. Give the number of **Rows** (it starts at the worksheet's length) and **Columns**, up to a million values in all, and optionally a name. Parameters too large to draw from faithfully, such as a Poisson mean of a billion, are refused with a message rather than drawn wrongly.
3. Check the **Seed**. The same seed and settings always give the same values, on any computer, so a simulation can be repeated; a new seed is chosen each time the dialog opens, and the output keeps the one used.
4. The preview shows the first values; press **OK** to add the columns at the right of the worksheet, as one undo step.

The numbers come from xoshiro128\*\*, a well-tested generator, turned into each distribution by standard exact methods; tests check every distribution's values against its own cumulative probabilities.

### Probability distributions {#probability-distributions}

**Calc › Probability distributions…** answers questions such as "what share of parts falls below 9.95?" or "what value cuts off the top 1%?" for 13 distributions: normal, lognormal, exponential, Weibull, gamma, beta, uniform, t, chi-square, F, binomial, Poisson and integer (every whole number from a minimum to a maximum, like a die).

1. Choose the **Distribution** and type its parameters.
2. Under **Calculate**, choose the **Probability density** f(x) (for counts, the **Probability** P(X = x)), the **Cumulative probability** P(X ≤ x), or the **Inverse cumulative probability**, the x that has a given probability at or below it.
3. Under **Input**, type one or more values separated by spaces, or choose a column to get the results in a new column.
4. The preview shows the answers; press **OK** to write them to the output, or to store the column.

For counts the inverse gives the smallest x whose cumulative probability reaches the one asked for, and says the probability it reaches, since a count can rarely hit it exactly. The same calculations are available as [formula functions](#formulas), such as `WEIBULLINV(0.1, 2, 1000)`, for the calculator and the super calculator.

## Analyses: the Stat menu {#stat}

Analyses read columns of the worksheet and write their results in the **Output** pane. They never change your data. Each result shows Python code that reproduces it (see [Show the code](#show-code)).

### Descriptive statistics {#descriptive}

**Stat › Basic Statistics › Descriptive statistics…** summarizes numeric columns. Choose one or more columns under **Variables** (the dialog starts with the columns you had selected) and press **OK**. For each column you get:

| Statistic | What it is |
| --- | --- |
| N | how many values the column has |
| N\* | how many are missing (`*`), counting missing values at the end of the column |
| Mean | the average |
| SE Mean | the standard error of the mean: StDev divided by the square root of N |
| StDev | the sample standard deviation (dividing by N − 1) |
| Minimum, Maximum | the smallest and largest values |
| Q1, Median, Q3 | the quartiles, at rank (N + 1)p of the sorted data, interpolating between neighbours (the definition of the NIST/SEMATECH e-Handbook) |

Results show two more decimals than your data have; the code (below) gives every value in full. A statistic that cannot be worked out, such as the standard deviation of a single value, shows as `*`. The means and standard deviations are checked against the certified values of NIST's Statistical Reference Datasets.

### Reading the results {#reading-results}

Under the table, each result helps you read it:

- **Graphs.** Each analysis and graph draws its own (see each one below); point at a bar or a point to see its value, and read the line under the graph for what its marks mean. Descriptive statistics draws a summary plot: for each column, a box from Q1 to Q3 with a line at the median, whiskers out to the minimum and maximum, and a diamond (◆) at the mean. A box pushed to one side, or a mean far from the median, shows the data lean that way.
- **In plain words.** The result told for someone who has never studied statistics, with its own numbers: the question you asked, the answer, how sure it is and why, what the answer leans on, and what to do next. Each statistical word it needs (such as p-value or confidence) is explained in the sentence where it first appears, with no formulas or symbols. It opens first. Every analysis has it. A test saved before it existed gains it when you run it again; graphs, summaries, control charts and the quality tools write theirs from the numbers they saved, so they have it at once.
- **The details.** For specialists: the reading in technical terms, then the method and its options, the formulas with this result's numbers, the assumptions and whether these data meet them, and the reference the method follows. For descriptive statistics it gives the same numbers in words: how many values were used and left out, where the middle is, whether the data lean to one side (with 10 values or more), how spread out they are, whether the minimum or maximum is unusually far out (beyond 1.5 × IQR from the quartiles, Tukey's rule), and a 95% confidence interval for the mean, the mean ± t × SE Mean. Read the interval only if the values are a random sample from a stable process.
- **What each statistic means.** A short definition of every column of the table.
- **Learn more.** A link to the Learn article about the tool, with a worked example and common mistakes, and, for analyses with formulas of their own, **Formulas**: the section of the formulas page that gives them. Both open in a new tab.

Close a section you don't need, and new results remember it in this browser.

### Graphical summary {#graphical-summary}

**Stat › Basic Statistics › Graphical summary…** describes numeric columns with one picture each and one table. Choose the columns under **Variables** and a **Confidence level** (90%, 95% or 99%), and press **OK**. For each column you get:

- **A histogram** with the normal curve of the column's mean and standard deviation drawn over it. Bars are centred on round numbers and are never narrower than the data's resolution, so whole numbers get a bar each instead of empty gaps between them. A value on the edge between two bars counts in the right-hand one.
- **A boxplot** on the same scale: a box from Q1 to Q3 with a line at the median, and whiskers out to the last values within 1.5 × IQR of the quartiles (Tukey's rule). Values beyond the whiskers are drawn as open circles.
- **Confidence intervals** for the mean and the median, drawn under the boxplot.

The table has one column per variable:

| Statistic | What it is |
| --- | --- |
| A², P-value | the Anderson-Darling normality test (see [Normality test](#normality)) |
| Mean, StDev, Variance | the average, the sample standard deviation (dividing by N − 1) and its square |
| Skewness, Kurtosis | the shape, adjusted for sample size (as Excel's SKEW and KURT): 0 for a normal distribution; positive skewness means a longer tail to the right, positive kurtosis heavier tails |
| N, N\* | values used and values missing |
| Minimum, Q1, Median, Q3, Maximum | the quartiles as in [Descriptive statistics](#descriptive) |
| Confidence intervals | for the mean, the mean ± t × SE Mean; for the median, from the sorted values, interpolated between the two nearest (the method of Hettmansperger and Sheather), or `*` when the column is too short for the level; for the standard deviation, from the chi-square distribution |

Files and reports get each interval as two rows, lower and upper, with every value at full precision. The statistics are checked against values computed independently with high-precision arithmetic.

### Normality test {#normality}

**Stat › Basic Statistics › Normality test…** checks whether one column could come from a normal distribution, which many tools, such as capability analysis and t tests, assume. Choose the **Variable** and a **Test**:

- **Anderson-Darling**, the usual choice: it gives extra weight to the tails. The p-value comes from D'Agostino and Stephens' formula for A² adjusted for the sample size; very small ones show as <0.005.
- **Ryan-Joiner**: the correlation between the sorted data and their normal scores, close to the Shapiro-Wilk test. The p-value is interpolated between critical values and shows as <0.010 or >0.100 beyond them. Past 500 values the critical values come from Royston's approximation for the Shapiro-Francia test, since the usual formulas drift there and would call too few large samples nonnormal.
- **Kolmogorov-Smirnov**: the largest gap between the data's cumulative percentages and those of the fitted normal, in Lilliefors' version, since the mean and standard deviation come from the data. The p-value is interpolated from Stephens' table and shows as <0.010 or >0.150 beyond it.

The result is a **normal probability plot**: each value against the percent of the data at or below it ((i − 0.3)/(n + 0.4), Benard's approximation), on a scale where data from a normal distribution fall along a straight line. The line is the normal with the data's mean and standard deviation. The table gives N, N\*, the mean, the standard deviation, the test statistic and the p-value.

A p-value below 0.05 says the data are unlikely to come from a normal distribution. A larger one says only that the test found no evidence against it, not that the data are normal. With fewer than 20 values a test rarely rejects; with hundreds it rejects departures too small to matter, so look at the plot as well. The test needs at least 3 values that are not all the same.

### Tests of means {#means-tests}

Four commands under **Stat › Basic Statistics** test a mean, or the difference between two, and give its confidence interval:

- **1-sample t…**: is a process mean equal to a target? Choose one or more columns (one test each). Leave **Hypothesized mean** empty to get only the confidence interval.
- **1-sample Z…**: the same, when the process's standard deviation is known from long experience rather than estimated from these data; type it as **Known standard deviation (σ)**.
- **2-sample t…**: do two independent samples, such as two machines or two suppliers, have the same mean? Choose a column for each, or, with **Both samples in one column**, the column of values and a column of groups that has exactly two (StatLab sorts them as it sorts any groups, and the first is the first sample); the difference tested, and estimated, is the first sample's mean minus the second's. By default it is Welch's test, which does not assume equal variances (its degrees of freedom need not be whole); tick **Assume equal variances** for the pooled test.
- **Paired t…**: two measurements of the same items, before and after or by two gauges. Choose the two columns; the test is of their differences, the first column minus the second, row by row, and rows missing either value are left out.

Each takes its data from columns or, with **Summarized data**, from a sample's size, mean and standard deviation (for the paired test, the differences'). **Alternative hypothesis** is two-sided (≠) or one-sided (< or >); a one-sided test gives a confidence bound instead of an interval. Type the **Confidence level** in percent (95 by default).

The result has two tables: each sample's N, N\*, mean, standard deviation and standard error of the mean, then the estimate with its interval or bound, the Z or T value, the degrees of freedom and the p-value. The reading says in words whether the p-value is below α, 1 minus the confidence level. A p-value above α means the data do not give enough evidence at that level; it is not proof that the means are equal: the interval, or bound, holds every value the data allow. The tests assume roughly normal data, or samples large enough for their means to be nearly normal: about 20 values for one sample or 15 in each of two, more when the data are skewed. They are checked against NIST's worked examples (the ZARR13 and AUTO83B datasets of the e-Handbook), Student's 1908 sleep data and a textbook Z test, and against SciPy.

### Tests of proportions, rates and variances {#basic-tests}

Six more commands under **Stat › Basic Statistics** test a proportion, a rate of events or a standard deviation, or compare two of them:

- **1 proportion…**: is the share of defective units (or of any event) equal to a value? From columns, each row is one unit, and a column holds at most two different values; **Event** names the one that counts (empty: the largest number, or the last text in order). The **Method** is exact by default: the adjusted Blaker interval for a two-sided test, Clopper-Pearson's bound for a one-sided one, with the exact binomial test. Wilson's score, Agresti-Coull's and the normal approximation are the others.
- **2 proportions…**: do two samples have the same proportion? The test is the normal approximation, with each sample's own proportion or, ticked, the pooled one (only for a difference of 0); for a difference of 0, Fisher's exact test comes beside it.
- **1-sample Poisson rate…**: is a rate of events (breakdowns per month, flaws per square meter) equal to a value? Each value is a count; **Length of observation of each count** says how much time or area each count covers, so the rate is per one unit of it. The exact method gives Garwood's interval and the exact test.
- **2-sample Poisson rate…**: do two rates differ? The normal approximation, with the samples' own rates or the pooled one, and for a difference of 0 the exact test, which compares the first sample's events with the binomial distribution their total would follow.
- **1 variance…**: is a standard deviation equal to a value? Bonett's interval and test, which do not assume a normal distribution, beside the chi-square ones, which do.
- **2 variances…**: do two samples spread alike? Bonett's and Levene's tests (Levene's on the distances from each sample's median), or, ticked, the F test for normal data. The hypothesis is a ratio of standard deviations, σ₁/σ₂.

From **Summarized data** they take counts (events and trials; a total and the number of counts) or each sample's size and standard deviation. The alternative hypothesis and confidence level work as in the [tests of means](#means-tests), and a two-sample test's difference or ratio is the first sample against the second. The results show each sample's statistics, the estimate with its interval or bound by each method, and each test's statistic and p-value, with a reading in words. They are checked against published worked examples, NIST's e-Handbook (the GEAR and JAHANMI2 datasets) and SciPy, with every case worked out by mpmath at 30 digits.

### Correlation, covariance, outliers and Poisson fit {#association-tests}

Four more commands under **Stat › Basic Statistics** look at how columns relate and at single values:

- **Correlation…**: how closely each pair of the columns chosen follows a straight line, from −1 to 1. **Pearson** measures a straight line; **Spearman** works on ranks, so it measures any steady rise or fall and resists outliers. Each pair gets its correlation, a confidence interval (Fisher's z) and the p-value of a test that the correlation is 0. A correlation does not show that one variable causes the other; look at a [scatterplot](#scatterplot) too.
- **Covariance…**: the covariance of each pair of columns, in the product of their units, with each column's variance on the diagonal.
- **Outlier test…**: Grubbs' test or Dixon's ratio test (**Test**) of each column's smallest value, its largest, or either (**Value to test**: for Grubbs', whichever is farther from the mean; for Dixon's, the end with the larger ratio). Dixon's ratios suit small samples: r₁₀ for 3 to 7 values, r₁₁ for 8 to 10, r₂₁ for 11 to 13 and r₂₂ for 14 to 25, with r₁₂ and r₂₀ beside them; their p-values are worked out exactly rather than read from a table (testing either end doubles the larger ratio's, a little above the exact chance, on the safe side). Both assume the other values are normal and test one value at a time; the result names the value and its row when the data give evidence, at the level chosen, that it is an outlier. A flagged value is a question to look into, not a reason to delete it.
- **Goodness-of-fit test for Poisson…**: whether a column of counts (defects per unit, calls per hour) follows a Poisson distribution, as C and U charts assume. **Frequencies**, optional, says how many times each row's count was seen. The mean is the data's, or a **Historical mean** you type. The counts are grouped into categories that each expect about 2 or more, and the chi-square test compares what was seen with what a Poisson distribution expects; the result warns when more than 20% of the categories expect fewer than 5.

Each pair, or each column, uses the rows that have a value. The results are checked against NIST's e-Handbook (the ZARR13 dataset for Grubbs' test), a simulation of Dixon's ratios, Bortkiewicz's horse kicks with SciPy and published worked examples, with every case worked out by mpmath at 30 digits.

### One-way ANOVA {#one-way-anova}

**Stat › ANOVA › One-way ANOVA…** tests whether the means of two or more groups differ, such as the strength of bars from three suppliers. Put the measurements in **Response** and the column naming each row's group in **Factor**; or leave **Factor** empty and choose two or more columns, one group each. It takes up to 30 groups.

- **Assume equal variances**, on, gives the F test, with every group's interval from the pooled standard deviation S. Off, it gives Welch's test, which lets each group keep its own spread.
- **Comparisons of the means** say which groups differ. **Tukey** compares every pair at once, so the chance of any false difference stays at 1 minus the confidence level; **Fisher** tests one pair at a time, finding more differences and more false ones. Without equal variances, **Games-Howell** compares every pair on each pair's own spread and degrees of freedom.
- **Dunnett (each level with a control)** compares every group only with one you name, such as the current supplier or process: choose it as the **Control level** and, under **Look for levels**, whether any difference counts, or only a higher or a lower mean (decide that before you see the data). With fewer comparisons than Tukey's, its intervals are narrower, and the chance of any false difference still stays at 1 minus the confidence level.
- **Hsu MCB (each level with the best)** says which groups may still be the best and which the data rule out: each mean less the best of the others, with an interval that stops at 0. Under **The best mean is**, say whether that is the largest or the smallest. A group whose interval ends at 0 on the side of the best (at the top when the largest is best) is ruled out; the only group whose interval starts at 0 on the other side is the best.

The result gives the analysis of variance table (degrees of freedom, sums of squares, mean squares, F and its p-value), S, R², adjusted R² and predicted R², each group's mean with its confidence interval, and, for each comparison, every pair's difference with its interval and p-value, and letters that group the means: means that share no letter differ. The results reproduce NIST's certified values for its SiRstv, AtmWtAg and SmLs01 to SmLs09 data sets, and Montgomery's plasma etch example; the studentized range behind Tukey's and Games-Howell's p-values is worked out by StatLab's own integration, held to mpmath within about 1e-15. Dunnett's critical values and p-values, which Hsu's comparisons use too, are exact for groups of any sizes, where the printed tables hold only for equal ones; with unequal sizes each group has its own critical value in Hsu's comparisons. [Help › Examples](#examples) compares the resin's three suppliers by Tukey's method and, taking supplier B as the current one, by Dunnett's and Hsu's. Values the same in decimal that the computer stores a rounding apart, such as 0.1 + 0.2 and 0.3, count as equal: they give no test rather than an infinite F.

### Analysis of means {#analysis-of-means}

**Stat › ANOVA › Analysis of means…** draws each group against decision limits around the overall mean, like a control chart: a point outside the limits differs from the overall mean, and the risk of a false alarm, **Significance level (α)**, holds for the chart as a whole. Where one-way ANOVA says whether the groups differ, analysis of means shows which ones and in which direction. Choose the **Distribution of the data**:

- **Normal (measurements)**: the measurements in **Response** and the column naming each row's group in **Factor**. Each group's mean gets its own limits, from the pooled standard deviation. A **Second factor** gives a chart for each factor and one for their interaction, whose points are each combination's effect beyond the two factors', centered on 0; every combination then needs the same number of values.
- **Binomial (defectives in samples of one size)**: one row per sample with its number of defectives in **Counts**, and the **Sample size** every sample shares. The chart shows each sample's proportion.
- **Poisson (defects counted per sample)**: one row per sample with its number of defects in **Counts**.

It takes up to 100 groups or samples. The result gives a table of each chart's center and critical value h, and for each chart its points with their limits and whether each is outside. With equal-sized groups h is exact, the value tables of analysis of means print to three digits, which StatLab computes for any α by its own integration, held to mpmath; with unequal sizes, and on the interaction chart, it is Šidák's bound, a little wider. Binomial and Poisson data use the normal approximation, and the result warns when n·p̄ or n(1 − p̄) is 5 or less, or the mean count below 5. The [Learn article on analysis of means](https://statlab.cc/learn/analysis-of-means/) works an example through, and the [formulas page](https://statlab.cc/learn/formulas/) gives the limits.

### Test for equal variances {#test-for-equal-variances}

**Stat › ANOVA › Test for equal variances…** asks whether two or more groups share one spread: machines, heads or suppliers compared on consistency, or a check before one-way ANOVA pools their variances. Lay the data out as for one-way ANOVA: the measurements in **Response** with the column naming each row's group in **Factor**, or one column per group with no factor. It takes up to 30 groups, each with at least two values.

Each group's standard deviation comes with a **Bonferroni interval**, each at 1 − α/k so that all k hold together at the **Confidence level**. Then:

- By default, for any shape of data, the **multiple comparisons test** compares every pair of groups with Bonett's test, keeping the chance of any false difference at α, and gives each group a second interval: two groups whose intervals don't overlap differ. **Levene's test**, with deviations from each group's median (Brown–Forsythe's form), comes beside it.
- **Assume normal data** gives **Bartlett's test** instead (the F test for two groups), with chi-square intervals, and Levene's test. Bartlett's test is more powerful for normal data but misleads with heavy tails or an outlier.

The result reads which pairs differ. The intervals and tests reproduce the white paper of Banga and Fox (2013) on its ovens and the e-Handbook's Bartlett and Levene tests on its gear diameters, with every other case worked out by mpmath at 40 digits. The [Learn article on the test for equal variances](https://statlab.cc/learn/test-for-equal-variances/) works an example through, and the [formulas page](https://statlab.cc/learn/formulas/) gives the tests.

### Main effects and interaction plots {#factor-plots}

**Stat › ANOVA › Main effects plot…** and **Stat › ANOVA › Interaction plot…** show what the settings of an experiment do to a result, such as current, weld time and force on a weld's strength. Choose one or more **Responses** (a plot for each) and the **Factors**: columns whose values name each row's level, numbers or text, up to 9 factors with at most 50 levels each. A row counts when its response and every factor have a value.

- **The main effects plot** draws, for each factor, the mean response at each of its levels, all on one scale with the overall mean dashed: the steeper the line, the more that factor moves the result. Tables give each level's count and mean, and each factor's spread (largest mean less smallest), largest first.
- **The interaction plot** draws, for each pair of factors, the mean of each combination: the first factor along the bottom and a line for each level of the second. Parallel lines mean each factor acts on its own; lines far from parallel, or crossing, mean the effect of one depends on the other. **Draw each pair both ways round** adds each pair with the factors swapped. Tables give each combination's mean, and for two-level factors in a balanced experiment (every combination run equally often) the reading gives each pair's interaction effect.

Neither plot has a test, and with unbalanced data a level's mean mixes in the other factors' effects; the reading says so. The means are checked against exact fractions, and against the welding experiment the [Learn article on the main effects plot](https://statlab.cc/learn/main-effects-plot/) works through, which [Help › Examples](#examples) also opens.

### General linear model {#general-linear-model}

To compare the levels of several factors at once, with the data unbalanced (some combinations run more often than others) or with a measured quantity that also moves the result: **Stat › ANOVA › General linear model…** takes:

- **Response**: the numeric column to compare.
- **Factors**: columns whose values are groups, text or numbers, such as supplier, oven or shift; at least one, with at most 50 levels each.
- **Covariates**: optional numeric columns that change from row to row, such as a material's glass content; their effect is taken out before the levels are compared (analysis of covariance).
- **Terms**: **Main effects** (each factor and covariate alone), **Two-way interactions** (every pair of factors too) or **Full factorial** (every interaction of up to four factors, the default).
- **Fitted means** and **Tukey's comparisons**: each factor's and each interaction's fitted means with their intervals, and each factor's levels compared in pairs.
- **Compare the means of a factor with a control (Dunnett)**: optionally one of the factors, whose fitted means are each compared with that of its **Control level**, such as the current supplier or setting; under **Look for levels**, say whether any difference counts, or only a higher or a lower mean, as in [one-way ANOVA](#one-way-anova).
- **Confidence level**, **Residual plots** and **Predict the rows that have every predictor but no response**, as in [Fit regression model](#fit-regression).

Each factor is coded (1, 0, −1), so a coefficient is a level's departure from the average of its factor's levels. The analysis of variance gives each term's **adjusted** sum of squares, what it adds after every other term, with its F test: the test to read, since it does not depend on the order of the terms. A second table gives the **sequential** sums of squares, in the order covariates, factors, interactions. The **fitted means** weigh every level of the other factors alike and hold each covariate at its mean, so an unbalanced design or an uneven covariate does not tilt them: they answer what each level would give if everything else were the same. **Tukey's comparisons** test every pair of a factor's fitted means with intervals that hold all together, and group the levels by letters: levels that share no letter differ. **Dunnett's comparisons** ask the narrower question of which levels differ from one, so they need less data to answer it. Their critical value is exact when the correlations of the differences have a product structure: always with two or three levels compared both ways, with any number in a balanced design or with one factor alone, and usually with four. With five or more levels and a covariate or uneven combinations they usually have none; there, rather than a rough value, the result says so and gives none, and Tukey's comparisons still hold. When a combination of levels was never run, its interaction can't be estimated, and the result gives neither the fitted means nor the comparisons. StatLab solves the fit in double-double arithmetic and the studentized range by its own integral; its numbers are checked against Montgomery's worked examples and the [Learn article](https://statlab.cc/learn/general-linear-model/), and [Help › Examples](#examples) fits the spot welding experiment's full factorial.

### MANOVA {#manova}

When the same pieces give several measurements that move together, testing each one alone can miss a difference spread over all of them, and testing many raises false alarms. **Stat › ANOVA › MANOVA…** compares them at once. It takes:

- **Responses**: 2 to 20 numeric columns measured on the same pieces; rows with a missing value in any of them are left out.
- **Factors**, **Covariates** and **Terms**, as in the [general linear model](#general-linear-model).
- **Fitted means, and each factor's levels compared in pairs**, **Each response's own analysis of variance** and **Matrices of sums of squares and cross products, and the error's correlations**: what else to show; all are ticked to begin with.

For each term the result gives the four usual statistics, Wilks' lambda, Lawley and Hotelling's trace, Pillai's trace and Roy's largest root, with their F tests, and says which are exact and which approximate, with s, m and n. They usually agree; when they do not, Pillai's trace is the safest with unequal spreads, and Roy's is a bound that makes a result look surer than it is. Then come the eigenvalues and eigenvectors that show which mix of the responses separates the levels, each response's own F tests, the pairs of levels compared on all the responses at once with Hotelling's T², and the correlations between the responses once the factors are taken out. Roy's F test and the pairwise comparisons are not in every package; the details say how each is worked. The [Learn article](https://statlab.cc/learn/manova/) works an example, and the numbers are checked against Johnson and Wichern's examples, exact fractions and mpmath. [Help › Examples](#examples) compares a roastery's light, dark and decaf coffees on six tasting scores at once.

### Mixed effects model {#mixed-model}

When some factors are settings you chose and others only a sample of many (five batches of all those to come, the days, the operators), **Stat › ANOVA › Mixed effects model…** compares the settings in a way that holds for the batches to come too, and measures how much each source of scatter gives. It takes:

- **Response**: the numeric column to explain.
- **Fixed factors** (up to 50 levels each) and **Random factors** (at least one, up to 600 levels in all the random terms together), and numeric **Covariates**.
- **Nested factors**: which factor belongs to which, when each lot is one supplier's, or each coupon one batch's. **Add a nested factor** adds a row.
- **Terms**: **Main effects**, **Two-way interactions** (the default), **Full factorial**, or **Choose the terms one by one**, which lists every term to tick. A term that holds a random factor is random. A random term with a single row for each of its combinations cannot be told from the error, and the dialog says so: leave it out.
- **Estimate the variances by** restricted maximum likelihood (REML, the default) or maximum likelihood, and **Test the fixed terms by** Kenward and Roger's method (the default) or Satterthwaite's.
- **Fitted means of the fixed terms**, **Tukey's comparisons of each fixed factor's means**, **Confidence level**, **Residual plots** and **Predict the rows that have every predictor but no response**, where a random factor may have a level the data do not: a new batch.

The result gives each random term's variance with its share of the total, drawn as bars, its standard error, interval and Z test; the F tests of the fixed terms, each on the degrees of freedom the data support; the coefficients; the effect of each random level; and the means, comparisons, predictions and residual plots asked for. A variance estimated at 0 has no test or interval, and the result says that this is not proof that there is none. With few levels the Z test of a variance hardly ever shows it, so read its interval. With balanced data and no variance at 0 the results are those of the classical analysis of variance; its numbers are checked against published studies, against 40-digit arithmetic worked from the definitions, and against the [Learn article](https://statlab.cc/learn/mixed-effects-model/).

### Tables: tally, cross tabulation and chi-square {#tables}

The commands under **Stat › Tables** count categories, defect types, reasons, shifts, suppliers or small whole numbers, and summarize measurements by them. Every category column can hold numbers or text; an empty cell is left out and counted as missing.

- **Tally individual variables…** counts each category of one or more **Variables**, in order (numbers by value, text alphabetically), with **Show percents** and **Show cumulative counts and percents**. It has no test; it is where a [Pareto chart](#pareto) or a goodness-of-fit test starts.
- **Cross tabulation and chi-square…** counts the rows by two columns at once: the categories **For rows** down the side and **For columns** across the top, with totals. **Frequencies** is a column of how many times each row was seen, for data already counted; with none, each row counts once. **Percents** adds a table of each row's, each column's or the total's percents; **Show expected counts**, **Show each cell's contribution to chi-square** and **Show standardized and adjusted residuals** add their tables. The tests ask whether the two variables are independent (every row has the same column percents): Pearson's chi-square and the likelihood-ratio chi-square, with (rows − 1)(columns − 1) degrees of freedom, and for a 2 × 2 table Fisher's exact test as well. An adjusted residual beyond about ±2 marks a cell that holds clearly more, or fewer, than independence expects. The reading warns when an expected count is below 5, and again when one is below 1, since the chi-square approximation may then be rough.
- **Chi-square goodness-of-fit test…** asks whether counts follow proportions set in advance. Its data are either **Observed counts, one category a row**, with **Category names** from another column if you like, or **A column of categories, one item a row**, which it counts first. The **Test proportions** are **Equal**, **Specific proportions (adding up to 1)** or **In proportion to historical counts**, such as last month's counts of each defect, from a column with one value per category. It gives each category's expected count and contribution, and chi-square with (categories − 1) degrees of freedom; the reading warns when more than 20% of the expected counts are below 5.
- **Tabulated statistics…** gives the count, mean, standard deviation or any of 14 **Statistics** of the **Columns to summarize**, up to 20 numeric columns, for each category **For rows**, or for each combination with a second column **For columns** and a third **For layers**. The margins (**All**) are worked from the rows themselves, not from the cells, so larger groups weigh more. It describes the groups and tests nothing: [one-way ANOVA](#one-way-anova) or the [general linear model](#general-linear-model) says whether their means differ. The [Learn article](https://statlab.cc/learn/tabulated-statistics/) works an example by line and shift.

The statistics are worked out with exact whole numbers where the counts allow, so a count close to its expected one keeps its digits, and Fisher's tails are summed outward from the observed table. The references are the [Learn articles on the cross tabulation](https://statlab.cc/learn/cross-tabulation-chi-square/) and [the goodness-of-fit test](https://statlab.cc/learn/chi-square-goodness-of-fit-test/), and mpmath at 30 digits. [Help › Examples](#examples) tallies a shift's rejects, tests this week's defects against last month's, crosses defect types with shifts and tabulates the caps' weights by cavity in the molding defects.

### Nonparametric tests {#nonparametrics}

The commands under **Stat › Nonparametrics** compare medians and check sequences without assuming the data follow a normal distribution. They work from the order of the values (their ranks), so one wild reading or a skewed shape barely moves them. Use them when a [normality test](#normality) fails on a small sample, or when the data are ranks or scores to begin with; with normal data the [tests of means](#means-tests) and [one-way ANOVA](#one-way-anova) see a real difference with fewer values.

- **1-sample sign test…** counts the values above and below a **Hypothesized median** in each of the **Samples**, and gives the exact binomial p-value whatever the sample size. Its confidence interval for the median takes two of the sorted values, so it cannot hit the level exactly: it shows the interval just below the level, the one just above, and between them an interval interpolated to the level, each with its confidence. Leave the median empty to show only the intervals.
- **1-sample Wilcoxon…** also tests a median, from the ranks of the distances to it, and assumes the values spread symmetrically about it. The estimate is the median of the Walsh averages (every pair of values averaged), and the interval comes with the confidence it achieves: exact, and at least the level asked for (common quality software takes the closest level by a normal approximation, so the two can differ by one Walsh average).
- **Mann-Whitney…** compares two independent samples, **Sample 1** and **Sample 2**: W is the first sample's rank sum, the estimate is the median of every difference between a value of sample 1 and one of sample 2, and the interval is for that difference, with its exact achieved confidence, as for Wilcoxon. With ties it also gives the p-value adjusted for them.
- **Kruskal-Wallis…** compares the medians of three or more levels, a **Response** by a **Factor** column: each level's median, mean rank and z, and H with (levels − 1) degrees of freedom, adjusted for ties where there are any.
- **Mood's median test…** asks the same with a cruder count: how many values of each level fall at or below the overall median, and how many above, tested by chi-square. It resists outliers better than Kruskal-Wallis but sees less with clean data. It gives each level's median with a 95% interval.
- **Friedman test…** compares **Treatment**s measured in **Blocks**, such as settings tried on each day or by each operator: one value for each treatment and block, ranked within each block, so the differences between blocks drop out. It gives each treatment's rank sum and estimated median, and S, adjusted for ties.
- **Runs test…** asks whether a sequence is random: it counts runs of values above and at or below a value (each column's mean, unless you give one) against the number randomness expects. Too few runs suggest clustering or a trend, too many an alternation such as two streams taking turns.

Each test gives the approximation commercial packages print, a normal one with a continuity correction or chi-square, so results can be compared; where the sizes allow (any size for the sign test, up to 400 values for Wilcoxon, 100 in both samples for Mann-Whitney, any size for the runs test) it gives the exact p-value too, and the reading takes it. Values are ranked exactly, so values that differ only in their last digit never tie. The references are the Learn articles' worked examples ([sign test](https://statlab.cc/learn/sign-test/), [Wilcoxon](https://statlab.cc/learn/wilcoxon-signed-rank-test/), [Mann-Whitney](https://statlab.cc/learn/mann-whitney-test/), [Kruskal-Wallis](https://statlab.cc/learn/kruskal-wallis/), [Mood's median](https://statlab.cc/learn/moods-median-test/), [Friedman](https://statlab.cc/learn/friedman-test/) and [runs](https://statlab.cc/learn/runs-test/)) and exact counts in whole numbers. [Help › Examples](#examples) runs a sign test and a runs test on the shaft diameters, Wilcoxon and Mann-Whitney on the fill weights, Kruskal-Wallis and Mood's median test on the resin suppliers, and the Friedman test on the spot welds.

### Equivalence tests {#equivalence}

A usual test can only fail to find a difference, and failing to find one is not showing there is none: a small sample fails to find almost anything. The commands under **Stat › Equivalence Tests** show the opposite, that a difference is too small to matter. Before you look at the data, decide how far apart still counts as the same: the **Lower limit** and **Upper limit**, such as ±1 g on a fill weight or 0.8 to 1.25 for a ratio. Each limit gets its own one-sided t test (TOST), and the difference is shown equivalent when both reject, which is when the interval for equivalence lies within the limits.

- **1-sample…** compares a **Sample**'s mean with a **Target**, from a column or from its size, mean and standard deviation; tick **Limits are multiples of the target** to give them as fractions of it (0.05 for 5%).
- **2-sample…** compares a **Test sample** with a **Reference sample**, with Welch's degrees of freedom unless you assume equal variances.
- **Paired…** compares a test and a reference measurement of the same items, row by row, such as a new gage against the reference one.
- **2×2 crossover design…** compares two treatments given to each **Subject** in two **Period**s, half of them in each order: the response by subject, period and **Treatment** columns, and which treatment is the **Test treatment**. Each subject is its own control, so differences between subjects drop out; it also tests the period effect and a carryover from the first period.

**What to compare** is the difference (test − reference) or, for 2-sample and paired, the ratio (test / reference), by Fieller's method or by log transformation, which compares geometric means; a ratio's limits are above 0. The **Alternative hypothesis** is equivalence (between the limits), noninferiority (above the lower limit) or nonsuperiority (below the upper limit). The result gives the estimate with its standard error, the interval for equivalence at the confidence level and, for equivalence, the 100(1 − 2α)% interval, the two one-sided tests with their p-values, and a reading that says whether equivalence is shown. The references are the Learn articles' worked examples ([1-sample](https://statlab.cc/learn/equivalence-test-one-sample/), [2-sample](https://statlab.cc/learn/equivalence-test-two-sample/), [paired](https://statlab.cc/learn/equivalence-test-paired/) and [2×2 crossover](https://statlab.cc/learn/equivalence-test-crossover/)) and every case worked out by mpmath at 30 digits. [Help › Examples](#examples) shows Head 2 on target and the two heads not shown equivalent in the fill weights, the caliper agreeing with the micrometer in the shaft diameters, and new electrode caps equivalent to the current ones in a crossover trial in the spot welds.

### Power and sample size {#power}

Before collecting data, **Stat › Power and Sample Size** answers how many parts a test needs, or what a given sample can find. Choose the test you will run: **1-sample Z…**, **1-sample t…**, **2-sample t…**, **Paired t…**, **1 proportion…**, **2 proportions…**, **1 variance…**, **2 variances…** or **One-way ANOVA…**. No worksheet data are needed. Fill in two of **Sample sizes**, the effects and **Power values**, each a list of numbers separated by spaces, and leave the third empty: StatLab works it out for every pair of the values you gave. Power is the chance of finding the effect if it is real, such as 0.9.

- **The effect** is a **Difference** in the measurement's units for the t and Z tests, with the **Standard deviation** you expect from past data or a pilot; the **Comparison proportions** against the **Hypothesized proportion** (1 proportion) or the **Second group's proportion** (2 proportions); **Ratios** of standard deviations or of variances for the variance tests (the F test for normal data or Levene's test); and the **Largest differences between means** with the **Number of levels** for one-way ANOVA.
- **Sample sizes** are for each group when there are two or more.
- The **Alternative hypothesis** and **Significance level** (such as 0.05) are those of the test you will run.

The result gives a table of sizes, effects and powers (with the actual power beside the target when it works out the size, since the smallest whole size reaches the target or just passes it), a power curve for each sample size with the values you gave marked on it, and a reading. The t tests use the noncentral t distribution and one-way ANOVA the noncentral F, both computed by StatLab itself so that far tails keep their digits; proportions use the normal approximation, and variances the chi-square and F distributions or Levene's normal approximation. The references are the Learn articles' worked examples ([1-sample Z](https://statlab.cc/learn/sample-size-1-sample-z/), [1-sample t](https://statlab.cc/learn/sample-size-1-sample-t/), [2-sample t](https://statlab.cc/learn/sample-size-2-sample-t/), [paired t](https://statlab.cc/learn/sample-size-paired-t/), [1 proportion](https://statlab.cc/learn/sample-size-1-proportion/), [2 proportions](https://statlab.cc/learn/sample-size-2-proportions/), [1 variance](https://statlab.cc/learn/sample-size-1-variance/), [2 variances](https://statlab.cc/learn/sample-size-2-variances/) and [one-way ANOVA](https://statlab.cc/learn/sample-size-one-way-anova/)), Cohen's tables, and every case worked out by mpmath at 30 digits. [Help › Examples](#examples) plans the next studies in each project: how many jars to weigh, shafts to measure, parts to inspect and resin batches to test.

Two more commands size a study that estimates rather than tests:

- **Sample size for estimation…** finds how many units an interval needs to fall within a margin of error, or the margins a given number of units gives. Choose **What to estimate** (a mean, a proportion, a rate, a standard deviation or a variance), give its **planning** value from past data or a pilot, then **Margins of error** or **Sample sizes**, the **Interval** (two-sided, or a lower or upper bound) and the confidence level. The intervals are the ones StatLab reports: t for a mean (z when **The standard deviation is known**), the exact (Clopper-Pearson) interval for a proportion, Poisson's exact interval for a rate over units of a given **Length of observation**, and chi-square for a standard deviation or variance, whose margins below and above differ.
- **Sample size for tolerance intervals…** sizes an interval meant to hold at least a **Minimum percentage of the population** with the confidence you choose, without being needlessly wide: it should cover more than one of the **Maximum acceptable percentages** only with a small **Chance of covering more than the maximum** (0.05). It gives the smallest sample size for the normal method and for the nonparametric one (from order statistics, for any distribution), or, given **Sample sizes**, the maximum each allows and the confidence the nonparametric interval reaches. The normal method's coverage is worked out by Odeh, Chou and Owen's integral (two-sided) or the noncentral t (one-sided).

Their references are published worked examples, the [estimation](https://statlab.cc/learn/sample-size-for-estimation/) and [tolerance interval](https://statlab.cc/learn/sample-size-for-tolerance-intervals/) Learn articles, and every case worked out by mpmath at 30 digits. [Help › Examples](#examples) asks how many shafts would pin their mean down closer and what a tolerance interval of 30 or 100 jars could promise.

Two more size an experiment:

- **2-level factorial design…** and **Plackett-Burman design…** find how many replicates of a design show an effect, the change in a factor's mean from its low level to its high level, with the power you want. Give the **Number of factors**, the **Runs** of one replicate (the full factorial or a fraction, with its resolution, or 12 to 48 runs for Plackett-Burman) and, for a factorial, the **Terms in the model** (the preview says how many effects it estimates once aliases are merged), then two of **Replicates**, **Effects** and **Power values**. **Center points per block**, **Each replicate is a block** and **Include a term for curvature in the model** set the degrees of freedom left for the error, as the analysis will have them; the **Standard deviation** is that of runs at the same settings. The power is the two-sided t test's, from the noncentral t; a design with nothing left for the error has none.

Their references are the [factorial](https://statlab.cc/learn/sample-size-2-level-factorial-design/) and [Plackett-Burman](https://statlab.cc/learn/sample-size-plackett-burman-design/) Learn articles' tables, every value they print, and every case worked out by mpmath at 30 digits. [Help › Examples](#examples) asks how many copies of the spot welds' 2³ would show an effect of 0.3 kN, and what a screen of seven welding settings needs.

### Resampling {#resampling}

**Stat › Resampling** draws on the data themselves instead of a formula or a normal curve:

- **1-sample bootstrap…** resamples each of the **Samples** with replacement, as many values as it has, the **Number of resamples** times (10,000 by default), and works out the **Statistic** each time: the mean, median, standard deviation, variance, sum, minimum or maximum. The spread of those results gives the statistic's bootstrap standard error, and their middle part its percentile interval, two-sided or a lower or upper bound, at the confidence level you choose.
- **2-sample bootstrap…** does the same for the difference between the means or medians of **Sample 1** and **Sample 2** (the first minus the second), resampling each sample on its own.
- **Randomization test…** asks whether two samples' means or medians differ by more than chance: if the sample a value came from did not matter, any split of the values into groups of the same sizes would be as likely. By default it tries every split when there are at most a million or so, which gives an exact p-value; otherwise, or when you choose **Shuffles**, it shuffles the values the number of resamples times and gives the p-value with its standard error.

Each result shows the observed statistic, a histogram of the resampled statistics with the observed value and the interval's ends marked, and a reading. The **Seed** (2026 by default) fixes the random draws, so the same seed gives the same result every time, in the app, the report and Show code, whose Python draws the same numbers with NumPy's `default_rng`. The references are the three Learn articles' worked examples ([1-sample bootstrap](https://statlab.cc/learn/bootstrap-one-sample/), [2-sample bootstrap](https://statlab.cc/learn/bootstrap-two-sample/) and [randomization test](https://statlab.cc/learn/randomization-test/)), and the exact splits counted in Python's exact fractions. [Help › Examples](#examples) bootstraps the fill weights' medians and spreads, and tests their heads by randomization.

### Control charts {#control-charts}

A control chart plots a process measure in time order, with a center line and control limits 3 standard deviations to either side. Points inside the limits, with no pattern, show only common-cause variation: the process is stable ("in statistical control"), so its output can be predicted. A point beyond a limit, or a pattern such as a long run on one side, signals a special cause worth finding. Control limits come from the process's own variation, not from the specification; whether the output meets the specification is a question for a [capability analysis](#capability).

The charts are under **Stat › Control Charts**:

| Submenu | Charts | For |
| --- | --- | --- |
| Variables charts for subgroups | Xbar-R, Xbar-S, Xbar, R, S | measurements taken in small subgroups, such as 5 parts every hour |
| Variables charts for individuals | I-MR, Individuals, Moving range | one measurement at a time |
| Attributes charts | P, NP, C, U | counts of defective units or of defects |
| Time-weighted charts | Moving average, EWMA, CUSUM | small, lasting shifts of the mean, one value at a time or in subgroups ([more](#time-weighted-charts)) |

Each dialog takes the columns to chart (one chart per column), optional [stages and known values](#stages), and the [tests for special causes](#special-causes) to run; test 1 is ticked at first. The result has:

- **The chart**: the points joined by lines, the center line in green and the limits in red, labelled on the right (UCL, CL and LCL: upper control limit, center line, lower control limit). A point that fails a test is a red square with the test number above it. Point at a point to see its value, its worksheet rows and the tests it fails. Charts with two panels (Xbar-R, Xbar-S, I-MR) stack them on the same time axis.
- **Estimates**: for each stage, the number of points, the mean (or the proportion or rate) and the standard deviation, marked "(known)" when you gave them.
- **Control limits**: each panel's LCL, center line and UCL per stage. When subgroup sizes vary the limits vary too, and the table gives their range.
- **Tests for special causes**: the points that fail each test, numbered from 1 (or named by their subgroup ID).
- A reading in words, a glossary, **Show code** and a place in reports, like every analysis.

The limits and tests are checked against the published examples of the NIST/SEMATECH e-Handbook of Statistical Methods and against values computed independently. StatLab works out the constants d2, d3 and c4 exactly instead of reading them from the usual 3-decimal tables, so a limit can differ from a hand calculation in the fifth significant digit.

### Charts for subgroups {#subgroup-charts}

**Xbar-R**, **Xbar-S**, **Xbar**, **R** and **S chart…** plot the subgroup means (Xbar), ranges (R) or standard deviations (S). Under **How the data are arranged**, choose:

- **All observations in one column**, then either a **Subgroup size** (consecutive rows of that size form each subgroup, and a shorter last subgroup is kept) or **Subgroup IDs in a column** (a new subgroup starts wherever the ID changes, such as a batch number or a date).
- **One subgroup per row, across columns**: choose 2 or more columns, and each row is a subgroup.

Missing values are left out of their subgroup, so subgroups can differ in size. The process mean μ is the mean of all the observations. The standard deviation σ within subgroups comes from the method chosen under **Estimate σ within subgroups with**:

- **Rbar**, the average range (the default for Xbar-R and R charts): each subgroup's range divided by d2 for its size, averaged with weights d2²/d3², so larger subgroups count more.
- **Sbar**, the average standard deviation (the default for Xbar-S and S charts): each subgroup's standard deviation divided by c4, averaged with weights c4²/(1 − c4²).
- **Pooled standard deviation** (the default for the Xbar chart): the square root of the pooled variance, divided by c4(d + 1), where d is its degrees of freedom.

Only subgroups of 2 or more values count toward σ; a subgroup of one value gets a point on the Xbar chart but none on the R or S chart. For a subgroup of n values:

| Chart | Center line | Limits |
| --- | --- | --- |
| Xbar | μ | μ ± 3σ/√n |
| R | d2·σ | d2·σ ± 3·d3·σ, not below 0 |
| S | c4·σ | c4·σ ± 3·σ·√(1 − c4²), not below 0 |

d2 and d3 are the mean and standard deviation of the range of n values from a normal distribution, in units of σ; c4 is the mean of the sample standard deviation, in units of σ.

### Charts for individuals {#individuals-charts}

**I-MR chart…**, **Individuals chart…** and **Moving range chart…** plot single measurements (I) and the moving range (MR), the absolute difference between each value and the one before. μ is the mean of the values, and σ is the average moving range divided by d2 = 1.128 (the d2 for 2 values). The I chart's limits are μ ± 3σ. The MR chart's center line is d2·σ and its limits d2·σ ± 3·d3·σ, not below 0. A moving range needs both of its values, so a missing value leaves a gap on the MR chart. A moving range never spans two stages, so the first point of each stage has none.

### Attributes charts {#attributes-charts}

Attributes charts plot counts, one row per subgroup:

| Chart | Plots | Center line | Limits |
| --- | --- | --- | --- |
| P | the proportion defective, count/n | p̄ = total defective / total inspected | p̄ ± 3·√(p̄(1 − p̄)/n), between 0 and 1 |
| NP | the number defective | n·p̄ | n·p̄ ± 3·√(n·p̄(1 − p̄)), between 0 and n |
| C | the number of defects | c̄, the mean count | c̄ ± 3·√c̄, not below 0 |
| U | defects per unit, count/n | ū = total defects / total units | ū ± 3·√(ū/n), not below 0 |

For P, NP and U charts, give the **Subgroup sizes** n: **The same for every row**, or **In a column**. For a U chart the size is the number of units inspected and can have decimals, such as square meters of fabric. A row with a missing count or size, or a size of 0, is left out. When sizes vary, the limits step in and out: a smaller subgroup gets wider limits.

### Tests for special causes {#special-causes}

The tests look for patterns that are unlikely when only common causes are at work. Their numbering follows the convention of common quality software, with Test 2 at 9 points:

| Test | A point fails when it completes |
| --- | --- |
| 1 | 1 point more than 3 standard deviations from the center line |
| 2 | 9 points in a row on the same side of the center line |
| 3 | 7 points in a row, all rising or all falling (6 steps the same way) |
| 4 | 15 points in a row, alternating up and down (14 steps) |
| 5 | 2 out of 3 points more than 2 standard deviations from the center line (same side) |
| 6 | 4 out of 5 points more than 1 standard deviation from the center line (same side) |
| 7 | 15 points in a row within 1 standard deviation of the center line (either side) |
| 8 | 8 points in a row more than 1 standard deviation from the center line (either side) |

All 8 run on Xbar and I charts; R, S, MR, P, NP, C and U charts take tests 1 to 4. A standard deviation here is that of each point, such as σ/√n on an Xbar chart, so the zones follow the limits when sizes vary. The point that completes a pattern fails, and so does every later point while the pattern goes on: a 10th point in a row on one side fails test 2 too. The label above a failing point lists every test it fails.

Where descriptions of the tests leave a choice, StatLab:

- counts a point exactly on the center line on neither side, so it ends a run for test 2;
- treats two equal values in a row as neither rising nor falling, so they end a run for tests 3 and 4; test 3 counts 6 rises or 6 falls, so its run spans 7 points, and test 4 counts 14 alternating steps over 15 points, as common quality software does;
- flags a point for tests 5 and 6 only when that point itself is beyond the zone;
- starts every test afresh at each stage, and passes over missing points, so a run continues across a gap.

### Stages and known values {#stages}

Choose a column under **Stages** to split a chart where the process changed, such as before and after an improvement. A new stage starts wherever the column's value changes; each stage gets its own center line and limits from its own data, a dashed line where it starts and its name at the top. On a chart for subgroups, a stage takes the value from each subgroup's first row.

Under **Known values**, give values to use instead of the estimates, such as limits set from a stable period (historical limits): a mean and a standard deviation for variables charts, a proportion defective (between 0 and 1) for P and NP charts, a mean count for C charts and a mean count per unit for U charts. Leave a field empty to estimate it from the data. Write one value for every stage, or one per stage separated by spaces, with `*` for a stage to estimate: with 2 stages, `10 *` fixes the first stage's mean at 10 and estimates the second's. If your numbers use a decimal comma, separate the values with spaces or semicolons.

### Time-weighted charts {#time-weighted-charts}

An ordinary chart judges each point on its own, so it can miss a shift of the mean of about one standard deviation for dozens of points. **Stat › Control Charts › Time-weighted charts** pools each point with the ones before it, and catches such a shift much sooner:

- **Moving average chart…** plots the mean of the last **Span** points (3 at first); its first limits are wider, since they average fewer points.
- **EWMA chart…** plots an exponentially weighted moving average, each point adding a share **λ** (0.2 at first) of the newest mean to 1 − λ of the last average, starting at the target; its limits widen from the first point toward a steady width.
- **CUSUM chart…** keeps two running sums, of how far each mean sits above the target less an allowance **k**, and below it, each restarting at 0, in standard deviations of a mean; a sum past **h** (4 at first) signals a shift. It draws the upper sum and the lower sum, below zero, on two charts, names the point where each sum first passed h, the point where its climb started and the new mean it points to.

Each takes one column, with **Subgroup size** (1 for one value at a time) or a column of **Subgroup IDs**. Give the **Target** μ₀ the process should run at (empty takes the mean of the data) and the **Standard deviation** σ if you know it (empty estimates it within subgroups, by the pooled standard deviation, Rbar or Sbar, or for single values by the average moving range over 1.128). **L** sets how many standard deviations wide the moving average's and the EWMA's limits are (3 at first). Points past the limits are red and named in a table of every point. The tests for special causes do not apply: each point reuses the ones before it, so runs and patterns are expected. The formulas are on the Learn formulas page; the results are checked against Montgomery's worked examples and the e-Handbook's EWMA.

### Charts for large samples, short runs and between/within variation {#special-charts}

Some processes break the assumptions of the ordinary charts, which then flag nearly every point or cannot be drawn at all. **Stat › Control Charts** has five charts for them:

- **Attributes charts › Laney P′ chart…** and **Laney U′ chart…** take the same counts and **Subgroup sizes** as the P and U charts. With samples of hundreds or thousands, the P and U charts' limits are so narrow that ordinary sample-to-sample variation looks like trouble; these measure how much the samples really vary, σ_z, the average moving range of the samples' z-scores over 1.128, and widen (or narrow) the limits by it. σ_z = 1 gives the ordinary chart. You can give the proportion or rate and σ_z if you know them.
- **Variables charts for individuals › Z-MR chart…** charts short runs of different parts on one line: give the **Part column** naming each row's part, and each value is turned into how many standard deviations it lies from its own part's mean, so every part shares one chart about 0 with limits at ±3, and a moving range chart of the z-scores. The **Standard deviation** is the same for every part, relative to size (on the logarithms, for spread that grows with the part's size), by part or by run; columns of **Known means** and **Known standard deviations** can give them part by part.
- **Variables charts for subgroups › I-MR-R/S chart (between/within)…** charts the subgroup means on an I chart, with limits from how much the means really move from one subgroup to the next, their moving ranges on an MR chart, and the ranges or standard deviations inside each subgroup on an R or S chart. It suits subgroups that differ a little by nature (batches, cavities, coils), where an Xbar chart flags nearly every point, and reports the standard deviations within, between and in total.
- **Variables charts for subgroups › Zone chart…** gives each point (a subgroup mean, or a single value) a score by its zone, 0 within one standard deviation of the center, 2 within two, 4 within three and 8 beyond, adds the scores while the points stay on one side, and signals when the total reaches 8: one rule in place of the eight tests. **Zone scores** sets the four scores, and **Start the score afresh after a signal** restarts it.

The charts for subgroups take the data as the Shewhart charts do (one column with a **Subgroup size** or **Subgroup IDs in a column**, or one subgroup per row) and estimate σ within subgroups by Rbar, Sbar or the pooled standard deviation. The tests for special causes apply as they do on the ordinary charts (tests 1 to 4 to the Laney and within-subgroup charts, test 1 to the moving range charts). The formulas are on the Learn formulas page; the results are checked against each Learn article's worked example.

### Charts for rare events and for several variables at once {#rare-multivariate-charts}

Two kinds of process need charts of their own. **Stat › Control Charts › Rare event charts** charts events too rare to count per sample, by how long passes between them:

- **G chart…** takes a column of the opportunities between events (procedures, parts, days with none), in order. The gaps follow a geometric distribution with the chance of an event p = 1/(ḡ + 1), or the **Chance of an event per opportunity** you give; the center line is its median and the limits leave Φ(−K) in each tail, the tail of a normal chart beyond **K** standard deviations (3), so the lower limit is usually 0. Low points are the warning: short gaps mean events come more often.
- **T chart…** takes a column of the times between events. Their **Distribution** is a Weibull fitted by maximum likelihood (or with the **Weibull shape** and **Weibull scale** you give), or exponential, with the mean time from the data or given.

Both take **Points that set the lines**, how many of the first points estimate the parameters (every point if left empty), and test 1 (a point past a limit) and test 2 (K points in a row on one side of the center line, 9 by default).

**Stat › Control Charts › Multivariate charts** watches 2 to 10 related measurements with one statistic, so a change in how they move together shows even when each one alone looks fine. Each takes the **Variables**, a **Subgroup size** (1 for individual observations), how many of the first points estimate the means and covariance, or the **Means** and **Covariance matrix** if known:

- **T² chart…** charts Hotelling's T², each point's squared distance from the mean in units of the covariance. Its upper limit leaves the **False-alarm rate** α (0.00135) above it: from the beta distribution for the points that set the mean and covariance (Phase I), from the F distribution for later points (Phase II), from the chi-square when they are known; give **Observations behind the given values** to judge new points against means and a covariance estimated earlier.
- **Generalized variance chart…** charts the determinant |S| of each subgroup's covariance matrix, which grows when the variables spread more or stop moving together, with limits K standard deviations of |S| about its mean; the subgroups need at least one more value than the variables.
- **MEWMA chart…** charts the exponentially weighted average of the deviations from the mean, with weight **λ** (0.1), as a T² in units of its own covariance, against a limit **h**, given or found so that a steady process runs the **In-control average run length** (200) on average before a false alarm.

Each result lists every point with its value and the ones past the limits, and for the multivariate charts how much each variable moved at each point, to see which one drove a signal. The formulas are on the Learn formulas page; the results are checked against each Learn article's worked example.

### Acceptance control chart {#acceptance-chart}

When a process drifts by design, as a tool wears or a bath ages, and only the specification matters, an ordinary chart flags every hour of the drift. **Stat › Control Charts › Acceptance control chart…** sets its lines from the **Lower specification limit** and **Upper specification limit** (or just one) instead: it takes the data as the Xbar chart does (one column in subgroups of a size or by an ID column, or a subgroup per row) with the **Standard deviation (σ)** given or estimated within subgroups (**Method**: pooled standard deviation, Sbar or Rbar; the average moving range for single values), the **Acceptable fraction beyond a limit p₁ (%)** (0.1%) and the **Risk of a false alarm α** (0.05).

The acceptable process levels sit z(p₁)σ inside each limit, and the acceptance control limits z(α)σ/√n further out, so an average right at an acceptable level crosses a line only α of the time. Give a **Rejectable fraction beyond a limit p₂ (%)** and a **Risk of missing it β** (0.1) and the result also gives the subgroup size that meets both risks. It lists each subgroup's mean, its limits and the parts in a million its mean would put beyond the specification, with the means past a line marked. The numbers are checked against the [Learn article](https://statlab.cc/learn/acceptance-control-chart/)'s rivet heads, and [Help › Examples](#examples) charts the shaft diameters.

### Pre-Control {#pre-control}

Pre-Control lets an operator run a capable process straight from its specification, with a gauge and three colors instead of a chart. **Stat › Dominant-Cause Tools › Pre-Control…** takes one column of **Readings in production order**: the single pieces of each qualification, then the two consecutive pieces of each sample. Give the **Lower specification limit** and **Upper specification limit**; for one limit give a **Target** too (with an upper limit alone it may be left empty for 0, as for flatness or runout).

Green is the middle half of the tolerance, between the Pre-Control lines at a quarter of it from each limit; yellow, the outer quarters; red, beyond the limits (with one limit, the line sits halfway between the target and the limit). Production starts after five greens in a row; a yellow restarts the count, and a second yellow in a row or a red calls for an adjustment. Then each pair continues when both are green or one is yellow, adjusts when both are yellow on one side, and stops when they are yellow on opposite sides (the spread has grown) or either is red; every signal goes back to qualifying. The result lists each reading's zone and each step's decision with the counts, draws the readings over the green, yellow and red bands, compares the pairs between signals with the six the method aims for, and gives the exact normal chances that a pair continues, adjusts or stops, and that five greens come at once, for a centered process at Cpk 1.00, 1.33, 1.67 and 2.00 and at the readings' own mean and standard deviation. The rules follow Satterthwaite (1954) as Bhote and Bhote give them in *World Class Quality*. The numbers are checked against the [Learn article](https://statlab.cc/learn/pre-control/)'s shafts, and [Help › Examples](#examples) runs Head 1 of the filler against the label's limits.

### Process capability {#capability}

A capability analysis compares a process's spread with its specification: how much of the tolerance it uses, and how many parts per million (PPM) would fall outside. It assumes a stable process and roughly normal data, so check both first with a [control chart](#control-charts) and a [normality test](#normality), or use the [capability summary](#capability-summary), which shows them together.

**Stat › Quality Tools › Capability analysis › Normal…** takes:

- **How the data are arranged**: **All observations in one column**, with a **Subgroup size** (1 for single values in time order) or **Subgroup IDs in a column**; or **One subgroup per row, across columns**, as for the [charts for subgroups](#subgroup-charts).
- **Specification**: the **Lower specification limit** (LSL), the **Upper specification limit** (USL), or both, and an optional **Target**, which must lie between the limits. With one limit, the indices measure the distance to that limit, and Cp and Pp, which need the tolerance width, are missing.
- **Estimate σ within with**: for **Subgroups of 2 or more values**, the pooled standard deviation (the default), Rbar or Sbar; for **Single values**, the average moving range (the default), the median moving range or the square root of MSSD. **Use unbiasing constants** divides the pooled standard deviation and Sbar by c4, and MSSD by c4′.
- **Historical values** (optional): a mean, which replaces the sample mean in every index, and a standard deviation, which replaces σ within.
- **Process spread, in standard deviations**: 6 by default, so Cp compares the tolerance with 6σ.
- **Also show**: **Confidence intervals for the indices** (two-sided, or lower bounds, at the level you choose) and **Benchmark Z values**.

The result has:

- **Process data**: the limits and target, the sample mean (and the historical mean if you gave one), N, N*, the number of subgroups, and the standard deviations overall and within, marked "(historical)" when you gave σ.
- **Potential (within) capability**: Cp, CPL, CPU and Cpk, from σ within, which measures short-term variation inside subgroups (or between neighbouring single values).
- **Overall capability**: Pp, PPL, PPU and Ppk from the overall standard deviation, which also includes shifts between subgroups, and Cpm when there is a target.
- **Performance**: parts per million below the LSL, above the USL and in total: observed in the data (a value equal to a limit counts as inside), and expected from the normal curve with each standard deviation.
- **The capability histogram**: the data's histogram with the normal curves for the overall (solid) and within (dashed) standard deviations, and dashed lines at the limits (red) and target (green).
- A reading in words, a glossary, **Show code** and a place in reports, like every analysis.

Cpk below Cp means the process is off center; Ppk well below Cpk means it moves between subgroups more than its short-term variation shows, so a control chart is the next stop. A Ppk of 1.33 is a common minimum, and customers often ask for 1.67 on new or critical characteristics.

### Capability summary {#capability-summary}

**Stat › Quality Tools › Capability analysis › Capability summary (normal)…** takes the same choices, plus the [tests for special causes](#special-causes) for its control charts, and shows one picture with:

- **Control charts**: Xbar-R when the largest subgroup has up to 8 values, Xbar-S above that, and I-MR for single values. Their σ comes from Rbar, Sbar or the average moving range, as in Stat › Control Charts, whatever you chose for the capability indices; historical values, if you gave them, set their limits too.
- **The latest 25 subgroups** (or observations), each value above its subgroup, to spot a recent change.
- **The capability histogram**.
- **A normal probability plot** with the Anderson-Darling test.
- **The capability plot**: the process spread (the mean ± 3 standard deviations, within and overall) drawn over the specification.

The tables are those of the normal capability analysis, plus the normality test. Read the control charts first: the indices only predict future output if the process is stable.

### How capability is calculated {#capability-formulas}

With mean μ (or the historical mean), σ within or overall, and the process spread K (6 by default):

| Index | Formula |
| --- | --- |
| Cp, Pp | (USL − LSL) / (K·σ) |
| CPL, PPL | (μ − LSL) / (K/2·σ) |
| CPU, PPU | (USL − μ) / (K/2·σ) |
| Cpk, Ppk | the smaller of the two |
| Cpm | min(T − LSL, USL − T) / (K/2 · √(Σ(x − T)²/N)), with target T |

The overall standard deviation is the ordinary sample standard deviation. σ within comes from the method you chose:

- **Pooled standard deviation**: the square root of the pooled within-subgroup variance, divided by c4(d + 1), where d is its degrees of freedom.
- **Rbar** and **Sbar**: each subgroup's range divided by d2 (or standard deviation divided by c4), averaged with the weights given under [Charts for subgroups](#subgroup-charts).
- **Average moving range**: the mean of the moving ranges of 2 divided by d2 = 1.128. **Median moving range**: their median divided by 0.954. **Square root of MSSD**: √(½·Σd²/m) over the m successive differences d, divided by c4′. A missing value breaks a moving range.

Expected PPM comes from the normal curve's tails: 10⁶·Φ((LSL − μ)/σ) below and 10⁶·(1 − Φ((USL − μ)/σ)) above. Z.LSL and Z.USL are each limit's distance from the mean in standard deviations, and Z.Bench is the expected total proportion out of specification written as a standard normal value (with no 1.5 shift). Confidence intervals use the chi-square distribution for Cp, Pp and Cpm, and Bissell's normal approximation for Cpk and Ppk, with the degrees of freedom of each σ.

These choices match the defaults of common quality software, and the results reproduce published examples, such as Montgomery's piston rings, and values computed independently. StatLab works out c4′ for MSSD exactly, so it can differ from a table's in the third or fourth decimal.

### Capability beyond the normal {#capability-more}

The normal analysis assumes a bell-shaped process measured in single values or subgroups. **Stat › Quality Tools › Capability analysis** has six more for other cases; those for measurements take the same **Lower specification limit** and **Upper specification limit** (one is enough):

- **Nonnormal…** fits a **Distribution to fit** to one column, lognormal (the default), Weibull, gamma, exponential, smallest or largest extreme value, by maximum likelihood, and measures the spread from its 0.135th and 99.865th percentiles: Pp = (USL − LSL)/(X₀.₉₉₈₆₅ − X₀.₀₀₁₃₅), and PPL and PPU from the median, X₀.₅. Expected PPM is the fitted distribution's tail beyond each limit. The Anderson-Darling statistic tells how well each fit follows the data; compare it between fits, the lower the better.
- **Nonparametric…** assumes no shape: the percentiles are the data's own (by interpolation between the sorted values), and the share outside the limits has a one-sided upper bound at the **Confidence level** you choose (95%), from the binomial distribution. It needs many values: with fewer than about 1,000 the outer percentiles are the extreme values themselves, so the indices are rough.
- **Between/within…** is for subgroups that drift between each other, such as coils or shifts: σ between subgroups comes from the average moving range of the subgroup means, less the part the variation within explains, σ within from the pooled standard deviation, Rbar or Sbar, and σ B/W = √(σ_between² + σ_within²) gives Cp and Cpk; Pp and Ppk use the overall standard deviation, and the within-only indices show what the process could do without the drift.
- **Batch…** is for batches that differ in a way to remove, such as raw material lots: a one-way random-effects analysis of variance splits the variance into between and within batches, gives Ppk within batches and in total, and each batch's own mean, standard deviation, Ppk and expected PPM.
- **Binomial…** takes a column of defectives and each sample's size (a number or a column): the overall percent defective with its exact Clopper-Pearson interval at the **Confidence level**, PPM, the process Z (the standard normal value of the yield) with its interval, a P chart, the cumulative percent defective, the rate against the sample size and a histogram of the samples' percents.
- **Poisson…** takes a column of defects and each sample's units inspected: the defects per unit (DPU) with its exact interval, the yield e^(−DPU) and, if you give the **Opportunities for a defect on each unit**, the defects per million opportunities (DPMO), with a U chart and the like charts.

**Stat › Quality Tools › Box-Cox transformation…** finds the power λ that makes one column most nearly normal, by the profile likelihood of (x^λ − 1)/λ (ln x at λ = 0), with its 95% interval. **λ to use** is **The best λ**, **The best λ rounded to a simple value** (the default: the nearest multiple of 0.5, 0 being the logarithm) or **A λ of my own**, and the values become x^λ (ln x at 0). With limits, it transforms them too (swapping them when λ is below 0) and gives the normal capability of the transformed values, with a normality test of them. The values must be above 0.

**Stat › Quality Tools › Individual distribution identification…** fits up to 14 distributions (normal, lognormal, exponential, Weibull, smallest and largest extreme value, gamma, logistic and loglogistic, and the versions of five of them with a threshold, a value nothing falls below) and the Box-Cox and Johnson transformations to one column, or to several columns taken together. For each it gives the parameters, the Anderson-Darling statistic with its p-value, for a threshold the test of whether it earns its place, the **Percentiles (%)** you ask for with their intervals, and a probability plot, four to a panel. Use it to choose the distribution of a nonnormal capability analysis: a small p-value rules a distribution out, and among those left pick the one that also makes sense for what you measure. Tick only the ones you want to compare, or leave all of them.

**Stat › Quality Tools › Johnson transformation…** looks for a Johnson curve (bounded, SB; lognormal, SL; or unbounded, SU) that turns the values into nearly normal ones. It tries 101 values of z from 0.25 to 1.25 and keeps the curve with the best fit, if its p-value passes the **P-value a Johnson curve must pass** (0.1 by default); if none does, or if the values pass as they are, it says so and transforms nothing. The result has the function with its numbers, the plots before and after and the p-value against z, and **Write the transformed values into a new column** puts them in the worksheet when the analysis first runs. Values may be negative or 0.

**Stat › Quality Tools › Capability analysis › Automated…** chooses the method for you and runs it. It tries the normal, then ten more distributions, the Box-Cox transformation and the Johnson transformation, always in the same order, and uses the first whose p-value is above **α for choosing the method** (0.05 by default); if none is, it takes the data's own percentiles. When the normal fails, it is judged once more as values recorded in the data's own steps, such as 0.01 mm, since a coarse gauge repeats values and that alone makes every smooth curve fail. The table of methods shows every one with its Ppk and why it was passed over or left, so you can see how much the answer depends on the choice, and the chosen method's full capability follows. It also draws the control chart of the values in time order and says whether the process looks stable, allowing for the few false alarms every chart gives, since no method can describe a process that is moving. When the method used passes only narrowly and a later one fits much better, it says so and gives the score of both. Values go in one column with a **Subgroup size** (1 for single values) or an ID column, or one subgroup per row.

Each result explains itself in plain words and in detail, like every analysis, and is checked against the Learn articles' worked examples and values computed independently.

### Run chart {#run-chart}

A run chart plots values in time order around their median and tests whether the pattern looks random. It needs no control limits and no normal data, so it suits a first look at a process, or too few data for a control chart.

**Stat › Quality Tools › Run chart…** takes the data arranged as for the [charts for subgroups](#subgroup-charts): **All observations in one column**, with a **Subgroup size** (1 for single values in time order) or **Subgroup IDs in a column**, or **One subgroup per row, across columns**. With subgroups, **Each subgroup’s point** is **Its mean** or **Its median**, and the subgroup's values appear as small gray points behind it.

The chart has the median of the points as its center line. Two tests follow:

- **Runs about the median**: a run is a stretch of points on the same side of the median. Too few runs suggest **clustering**, points bunched together as when the process shifts; too many suggest **mixtures**, points alternating as when two streams are mixed. A point exactly on the median counts as below it.
- **Runs up or down**: a run is a stretch of steps in the same direction. Too few suggest **trends**, a drift; too many suggest **oscillation**, as when a process is adjusted too often. A step to an equal value counts as a step down.

Each test gives the number of runs, the number expected if the order were random, the longest run (counted in points) and two p-values, one for each kind of departure; a p-value below 0.05 is worth investigating. The p-values use the normal approximation. With m points above the median and n on or below it (N in all), the expected number of runs is 1 + 2mn/N, with variance 2mn(2mn − N)/(N²(N − 1)); the expected number of runs up or down is (2N − 1)/3, with variance (16N − 29)/90. The approximation needs about 10 points or more, and the reading warns when there are fewer.

### Pareto chart {#pareto}

A Pareto chart sorts problems by size so the few that matter most stand out: bars from the largest category down, and a line of the cumulative percent, read on the right-hand axis.

**Stat › Quality Tools › Pareto chart…** takes:

- **Defects or categories**: a column with one row per defect, each counted once, or one row per category with its count in another column.
- **Frequencies** (optional): that column of counts, or of costs to rank the problems by money.
- **By variable** (optional): one chart for each of its values, such as each shift or line, in the order the values first appear in the worksheet.
- **Combine the smallest categories into Other**: once the cumulative percent passes the percent you give (95 by default), the remaining categories share one bar, **Other**, drawn last. A single category left over keeps its own name.

Categories with equal counts keep the order in which they first appear. Rows without a category, or with a missing or negative frequency, are left out, and the reading says how many. Each chart comes with a table of counts, percents and cumulative percents, and the reading names the few categories that make up 80% of the total, or says when the problem is spread more evenly.

### Cause-and-effect diagram {#cause-effect}

A cause-and-effect (fishbone) diagram lays out the possible causes of a problem in groups, so a team can see them together and choose which ones to check with data.

**Stat › Quality Tools › Cause-and-effect diagram…** takes:

- **Effect (the problem)**: written in the box at the head of the diagram.
- **Branches**: each with a name and a worksheet column that lists its causes, one per row. The dialog starts with the usual six groups (Personnel, Machines, Materials, Methods, Measurements and Environment) or, if you selected two or more columns, with those columns. Rename a branch, choose its column, or **Add a branch**, up to 12. A branch without a name takes its column's name; one with neither is left out.
- **Leave out branches without causes**: hides the branches whose column is empty or not chosen.

Blank cells and repeated causes are left out. Up to 12 causes are drawn on a branch; the rest are counted on the drawing, and the table under it lists every cause. The diagram collects ideas, not proof: check the likely causes with data, for example with a [Pareto chart](#pareto) or a [run chart](#run-chart).

### Chunky-data check {#chunky-data}

Data recorded too coarsely, such as to the nearest 0.01 mm when the process varies by a few thousandths, hide the process's variation in the rounding. Many ranges come out zero, the control limits come out too tight, and the charts show signals that are not real. This check, following Donald J. Wheeler, tells you whether the measurement increment is fine enough for control charts and capability.

**Stat › Quality Tools › Chunky-data check…** takes the data arranged as for the [run chart](#run-chart), and an optional **Measurement increment**. Left empty, the increment is found in the data as the greatest common divisor of the differences between the values (written to 12 significant digits, so floating-point noise doesn't shrink it); or type your gage's resolution, such as 0.01. Type it too when the readings need more than 12 digits, such as 1000000000.000001, since those digits are past the reading.

A range is the difference of two recorded values, so it can only be 0, 1, 2… times the increment. The result draws the range chart (the moving range chart for single values) with these possible values as dashed lines, and counts how many lie within its limits: from zero, or from the lower limit for subgroups of 7 or more, up to the upper limit. The limits are those of an R or MR chart from the average range; when subgroups differ in size, each size gets its own limits and its own count. Wheeler's rule reads the count:

| Ranges | Chunky | Borderline | Adequate |
| --- | --- | --- | --- |
| Moving ranges, and subgroups of 2 | 3 or fewer | 4 | 5 or more |
| Subgroups of 3 or more | 4 or fewer | 5 | 6 or more |

A count below 3 (or 4) is reported as severely chunky. The tables also give the increment, the number of distinct values, σ within and the number of zero ranges. When the data are chunky, record one more decimal or measure with a finer gage before trusting control limits or capability indices.

### Gage R&R study worksheet {#gage-worksheet}

Plan a gage study before anyone picks up the gage. **Stat › Quality Tools › Gage study › Create gage R&R study worksheet…** writes the run sheet of a crossed study into six new columns after your last one: **Run order**, **Std order** (the run's place in the standard order: trial by trial, each operator in turn, each part in turn), **Part** (numbered 1, 2, 3…), **Operator**, **Trial** and an empty column for the readings. Choose:

- **Number of parts**, **Number of operators** and **Number of trials** (how many times each operator measures each part): at least 2 parts, 1 operator and 1 trial, and at most 100,000 runs.
- **Operators' names (optional)**, separated by commas, one for each operator; left empty, they are A, B, C and on.
- **Name of the readings' column**.
- **Run order**: shuffle the parts within each operator and trial (each operator still measures every part in turn, but no one can tell which part comes next; the usual choice), shuffle every run, or keep the standard order.
- **Seed**: the same seed gives the same sheet again.

The preview shows the first runs. Take the readings in the run order and type each one in its row; then run the [crossed study](#gage-rr) or the [gage run chart](#gage-run-chart) on the Part, Operator and readings columns. Keep the parts' numbers hidden from the operators if you can. The [Learn article](https://statlab.cc/learn/gage-study-worksheet/) says how to choose the parts and keep the study blind.

### Gage R&R (crossed) {#gage-rr}

Before you trust a chart or a capability index, check that the measurements themselves are good enough: a gage R&R study tells you how much of the variation you see comes from the measuring system (the instrument and the people using it) rather than from the parts. In a crossed study several operators each measure the same parts, usually 10 parts, 3 operators and 2 or 3 readings each, in random order.

**Stat › Quality Tools › Gage study › Gage R&R (crossed)…** takes the data stacked, one reading a row:

- **Parts**: the column naming the part each reading is of. Every operator must measure every part the same number of times.
- **Operators (optional)**: the column naming who took each reading; leave it empty when one person took them all.
- **Measurement data**: the readings.
- **Method**: **ANOVA**, which also estimates the part × operator interaction and is the one to prefer, or **Xbar and R**, the hand method from the ranges. With ANOVA, the interaction is removed and the table fitted again when its p-value is at least the **significance level to remove the interaction** (0.05).
- **Study variation**: how many standard deviations make the study variation, 6 by default (5.15 is an older convention).
- **Specification (optional)**: the lower and upper limits, one of them, or the tolerance's width, for **%Tolerance**.
- **Historical standard deviation (optional)**: the process's standard deviation from past data. When it is at least the gage's own, it sets the total variation, so %Study Var compares the gage with the whole process rather than with the parts you happened to pick.

The result gives the ANOVA tables, the variance components with **%Contribution**, and the gage evaluation: each source's standard deviation, study variation, **%Study Var** and %Tolerance, with the **number of distinct categories**, how many groups of parts the gage can tell apart. Common guidelines read a total gage R&R under 10% as acceptable, 10% to 30% as possibly acceptable depending on the use, and over 30% as not, with 5 or more distinct categories. The charts show the components side by side, each operator's ranges (a point above the limit is a part that operator could not read consistently) and averages (here most points should fall outside the limits, since the parts should differ more than the gage's error), the readings by part and by operator, and each operator's average for each part. The [Learn article](https://statlab.cc/learn/gage-rr-crossed/) works an example step by step, and the formulas are on the [formulas page](https://statlab.cc/learn/formulas/).

### Gage R&R (nested) {#gage-rr-nested}

When measuring destroys the part, such as a tensile, pull or burst test, no operator can measure a part that another operator has already tested, so the crossed study above can't be run. In a nested study each operator tests parts of their own, and each "part" is a batch of pieces made as alike as possible (side by side, from the same bar or the same run), whose pieces stand in for the repeat readings: usually 3 operators, 5 parts each and 2 or 3 pieces of each.

**Stat › Quality Tools › Gage study › Gage R&R (nested)…** takes the data stacked, one reading a row:

- **Parts**: the column naming the part each reading is of. A part belongs to one operator: number the parts through (1 to 15) or again for each operator (1 to 5); both read the same.
- **Operators**: the column naming who tested each piece. Every operator must test the same number of parts, each the same number of times.
- **Measurement data**: the readings.
- **Study variation**, **Specification (optional)** and **Historical standard deviation (optional)**: as in the [crossed study](#gage-rr).

The result gives the nested ANOVA table (operators tested over the parts within operators, the parts over repeatability, and no interaction, since no part is tested by two operators), the variance components and the gage evaluation with the number of distinct categories, read as in the crossed study, and the same charts, the parts labelled with their operator. Repeatability holds any real difference between the pieces of one part too, so make them as alike as you can: the gage itself scatters at most that much. The [Learn article](https://statlab.cc/learn/gage-rr-nested/) works an example step by step.

### Expanded gage R&R {#gage-expanded}

When more than the parts and the operators changed in a study (two gauges of the same kind, several fixtures, stations, labs or days), or some readings are missing, the crossed and nested studies above can't take it. The expanded study can: it splits the variation among all of its factors.

**Stat › Quality Tools › Gage study › Expanded gage R&R…** takes the data stacked, one reading a row:

- **Parts**, **Operators (optional)** and **Measurement data**: as in the [crossed study](#gage-rr). Parts may be read an uneven number of times.
- **Other factors**: up to 8 columns, numbers or text, for whatever else changed.
- **Fixed factors**: tick those whose levels are all there are, such as the plant's only two stations. The others are random: a sample of the many gauges, days or people the measurement will meet.
- **Factors of the process**: tick those whose differences belong to the parts, such as the cavities of a mold. They count as part-to-part variation rather than against the measurement.
- **Nested factors**: a factor and the one it is nested in, when each of its levels belongs to one level of the other, such as operators within labs.
- **Model**: the factors alone, their two-way interactions too (the default), every interaction of up to four factors, or the terms you tick. An interaction whose p-value is at least the **significance level to remove the interaction** is left out and the rest fitted again; 1 keeps them all. With one reading of each combination, leave out the interaction of every factor, since nothing would be left to measure the repeatability by.
- **Study variation**, **Specification (optional)** and **Historical standard deviation (optional)**: as in the crossed study.

The result gives the analysis of variance with every term and again without those left out, what each mean square is expected to be, the variance components, the gage evaluation with a line for each term, the number of distinct categories, the crossed study's charts (when every operator read each of their parts equally often) and each factor's means. An F test marked approximate had no single mean square to be measured against, so StatLab combines several. A factor's variance that comes out negative counts as 0, and the result says which. With only parts and operators and no reading missing, the numbers are the crossed or the nested study's. The [Learn article](https://statlab.cc/learn/gage-rr-expanded/) works an example step by step.

### EMP crossed {#emp-crossed}

Wheeler's EMP method (Evaluating the Measurement Process) judges the same crossed data by how well the measurement can follow the process, without a specification. **Stat › Quality Tools › Gage study › EMP crossed…** takes:

- **Parts**, **Operators** and **Measurement data**: as in the [crossed study](#gage-rr); here an operator column is required, with 2 or more operators each measuring every part 2 or more times.
- **Method**: ANOVA or Xbar and R, for the variance components, and, for ANOVA, the **significance level** for removing the interaction (0.05).
- **Chance of a false alarm on the decision charts** (0.05): for the analysis of main effects (do the operators read alike?) and of mean ranges (do they repeat alike?).
- **Measurement increment (optional)**: the step the readings are recorded in; empty takes it from the data's decimals.

The result gives the ANOVA tables, the variance components and the EMP statistics: the test-retest error (repeatability) and its probable error, the typical miss of one reading (half of all readings fall within it); the intraclass correlation, the share of the readings' variation that is the parts' own, without the operators' bias, with it and, when kept, with the interaction, each with its class (first from 0.8, second from 0.5, third from 0.2, fourth below) and how much it dulls a signal on a control chart; and the effective resolution, whether the increment lies between 0.22 and 2.2 probable errors, with the recommended increment. Four charts check the study: the repeatability chart (each operator's range for each part, or standard deviation from 9 trials), the signal-to-noise chart (each part's average against limits that the measurement's noise alone would keep it within), the analysis of main effects (each operator's average against decision limits, outside meaning that operator reads high or low) and the analysis of mean ranges (each operator's consistency). A first or second class measurement is fine for watching the process; a third class one still follows it but misses small shifts; a fourth class one needs fixing first. The [Learn article](https://statlab.cc/learn/emp-crossed/) works an example.

### Gage run chart {#gage-run-chart}

Before the numbers of a gage study, look at its readings. **Stat › Quality Tools › Gage study › Gage run chart…** plots every reading by part, each operator's in the order taken (the order of the rows), one line for each operator, with a gap between parts and a dashed line at the mean of all the readings. It takes the same columns as the studies above:

- **Parts**: the column naming the part each reading is of.
- **Operators (optional)**: the column naming who took each reading; leave it empty when one person took them all.
- **Measurement data**: the readings.

The study need not be balanced or crossed, so a nested study's data plot too. The result gives each part's number of readings, mean and each operator's range on it (the largest of their readings of it less the smallest), each operator's and each round's mean, and R̄, the average range. When every part was read the same number of times by every operator, it also gives the range chart's upper limit D₄R̄ and names any operator and part whose range is above it: a repeat that disagrees more than the rest of the study explains, so check that reading's record. It has no test: read it for parts well apart compared with the repeat scatter, operators who sit apart, and a drift between the first and last rounds, then run the [crossed](#gage-rr) or [nested](#gage-rr-nested) study to put numbers on them. The [Learn article](https://statlab.cc/learn/gage-run-chart/) reads an example.

### Gage linearity and bias {#gage-linearity}

A gage can repeat well and still read wrong. **Stat › Quality Tools › Gage study › Gage linearity and bias…** checks a gage against reference parts whose true values are known (certified standards, or parts measured in a calibration lab), usually five or more spanning the range the gage is used for, each read several times in random order. One reading a row:

- **Reference values**: each reading's reference value.
- **Readings**: what the gage read.
- **Process variation (optional)**: six standard deviations of your process, for linearity, %linearity and %bias.
- **Repeatability for the bias tests**: **Sample range** (the default, as the automotive MSA manual: each reference's range over d₂*, and the average range over d₂* for the average when every reference has the same number of readings) or **Sample standard deviation** (each reference's own standard deviation, and the pooled one for the average).

Each reading's bias is the reading less its reference, worked as the values are written (so a reading equal to its reference has a bias of exactly 0). The result fits a line of bias against reference value: a slope that differs from 0 means the bias changes over the range (the gage's **linearity**), usually a span or gain error; an intercept with a flat slope means a constant offset, usually a zero error. It tests each reference's average bias against 0 with that level's own readings, and the average bias of all readings with the repeatability of every level together. The chart shows every bias, each reference's average, the fitted line with its 95% band, and the line of no bias: if that line stays inside the band over the whole range, the gage reads true. The [Learn article](https://statlab.cc/learn/gage-linearity-and-bias/) works an example.

### Type 1 gage study {#gage-type-1}

The simplest check of a gage, before a gage R&R study: one operator reads a single reference part of known value many times, usually 25 or 50, taking it out and putting it back each time. **Stat › Quality Tools › Gage study › Type 1 gage study…** takes:

- **Readings of the reference part**: the readings, in the order taken.
- **Reference value**: the part's true value.
- **Tolerance**: the tolerance's width, or both specification limits.
- **Share of the tolerance, percent (K)**: 20 by default; some company rules take 15.
- **Gage spread (number of standard deviations, L)**: 6 by default; some company rules take 4.
- **Resolution (optional)**: the gage's smallest step.

The result gives the mean, the standard deviation s, the bias (the mean less the reference value) with a t-test of it, **Cg** = (K% of the tolerance)/(L·s), which compares the gage's scatter with its share of the tolerance, and **Cgk**, which takes the bias off that share too, with %Var = K/Cg and K/Cgk and the resolution as a percent of the tolerance. A common rule asks for Cg and Cgk of at least 1.33 and a resolution of at most 5% of the tolerance. The run chart shows the readings in order between the lines reference ± K/2 of the tolerance, to show drift, steps or outliers during the study. A passing Cg with a failing Cgk calls for resetting the gage against its master, not a new gage. The [Learn article](https://statlab.cc/learn/type-1-gage-study/) works an example.

### Attribute gage study {#gage-attribute}

For a gauge that only says pass or fail (a go/no-go plug, snap or ring gauge, a leak tester with a fixed threshold, a visual check against a limit): parts whose true values are known from a better instrument, around the limit, each checked many times. The manual's design is 8 parts checked 20 times each: one always rejected, one always accepted, and 6 accepted some of the time. **Stat › Quality Tools › Gage study › Attribute gage study…** takes:

- **Parts**: the column naming each part.
- **Reference values**: each part's true value (the same on every row of a part).
- **Data**: **Acceptances of each part, one row a part**, with the **Acceptances** column and the **Checks of each part** (20 by default); or **Each check's answer, one row a check**, with the **Answers** column (two answers, such as Accept and Reject) and the **Answer that means accepted**, as written (capitals do not matter).
- **The gauge checks the**: **Lower limit** (parts below it should fail) or **Upper limit**.
- **Specification limit**: the limit's value.
- **Test of the bias**: **AIAG**, the manual's t test, which holds for its design only, or **Regression**, the fitted line's own test, for any layout.

Each part's share of acceptances is moved half a count toward one half and turned into a normal score, and a line is fitted to the scores against the reference values (over the parts accepted some of the time and the nearest part never and always accepted). The result gives that table, the line with its R², the **bias** (the limit less the value the gauge accepts half the time; positive means the gauge switches below the limit), the width between 0.5% and 99.5% acceptance and the **repeatability** (that width divided by 1.08), the chance a part exactly at the limit is accepted, and the test of the bias: the manual's t = 31.3·|bias|/repeatability on 19 degrees of freedom when the study has its design, or the regression test. The **gauge performance curve** draws the chance of acceptance against the reference value, with each part's share and the limit, and a second chart the normal scores against the line. A bias with a p-value below 0.05 calls for resetting the gauge; a wide repeatability means parts near the limit are better measured with an instrument that gives a number. The [Learn article](https://statlab.cc/learn/attribute-gage-study/) works an example.

### Attribute agreement analysis {#attribute-agreement}

For people (or machines) who sort items into categories by judgment: inspectors calling covers pass or fail, graders giving a grade of 1 to 5, auditors classing a defect. Each appraiser rates each sample several times, in a random order and without seeing their earlier answers, and if possible every sample's correct rating is known from an expert or a better test. **Stat › Quality Tools › Attribute agreement analysis…** takes, one rating a row:

- **Ratings**: each rating, text or numbers, such as Pass and Fail or a grade.
- **Samples**: the column naming the sample each rating is of.
- **Appraisers**: who gave each rating. Each appraiser must rate every sample the same number of times.
- **Known standard (optional)**: each sample's correct rating, the same on every row of a sample.
- **The categories are ordered (grades)**: adds Kendall's coefficients, which give credit for being close.
- **Confidence level (%)**: for the intervals (95 by default).

The result gives, for each appraiser, how many samples they rated the same way on every try (**within appraisers**) and, with a standard, how many they rated correctly on every try (**each appraiser versus the standard**); then how many samples every appraiser rated alike (**between appraisers**) and how many every rating got right (**all appraisers versus the standard**). Each percent comes with its confidence interval (one-sided when it is 0% or 100%) and with Fleiss' kappa for each category and overall, its standard error, z and p-value; a kappa of 1 is perfect agreement, 0 is no more than chance, and 0.9 or more is usually wanted, below 0.7 a call for training or clearer criteria. With ordered categories it adds Kendall's coefficient of concordance (within and between) or Kendall's correlation with the standard. With two categories and a standard, a table counts each appraiser's errors both ways (good parts called bad, bad parts called good) and the samples they rated differently on different tries. A chart shows each appraiser's percent within and versus the standard with its interval. The [Learn article](https://statlab.cc/learn/attribute-agreement-analysis/) works an example.

### VDA 5 study {#vda-5}

A customer in the automotive supply chain may ask for measurement capability by VDA 5 or ISO 22514-7: every source of doubt in a measurement added into one uncertainty and compared with the tolerance. **Stat › Quality Tools › Gage study › VDA 5 study…** takes an **Uncertainty budget**, one row per component with its name, its **Stage** (**Measurement system (MS)**, the gauge on a reference, or **Measurement process (MP)**, what real use adds) and how it was **Found**: a **Standard deviation**, an **Expanded uncertainty U** with its k (from a calibration certificate), the **Half-width of limits** either way (bias, temperature, form), a **Resolution** or a **Repeatability**. **Add a component** adds rows. Optionally, a column of **Readings of a reference standard** with its **Reference value** adds the system's repeatability and bias. Give the **Lower specification limit** and **Upper specification limit**, or the **Tolerance**, the **Coverage factor k** (2) and the largest Q_MS, Q_MP and resolution allowed (15%, 30% and 5%, common values; your customer may set others).

Each component becomes a standard uncertainty (U/k, a/√3, RE/√12); of the resolution and repeatability components only the largest counts. The result gives the budget with each component's share, u, U = k·u and Q = 2U/TOL for the system and the process with their verdicts, the resolution's share of the tolerance, and the conformance zone, the specification pulled in by U_MP at each end, where a reading proves a part good. The numbers are checked against the [Learn article](https://statlab.cc/learn/vda-5-study/)'s micrometer, and [Help › Examples](#examples) builds the shaft micrometer's budget.

### Tolerance intervals {#tolerance-intervals}

A tolerance interval is a range that holds at least a given share of all the values a process makes, such as 99% of its parts, with a given confidence; a confidence interval, by contrast, holds only the mean. **Stat › Quality Tools › Tolerance intervals…** takes **Samples in columns**, one interval for each, or **Summarized data** (the sample size, mean and standard deviation), with the **Minimum percentage of the population in the interval** (95%), the **Confidence level** (95%) and a **Two-sided interval**, **Lower bound** or **Upper bound**.

The normal method's interval is the mean ± k standard deviations. Its k is exact: for two sides it solves Odeh, Chou and Owen's integral, where most tables print Howe's approximation, a little narrower for small samples; for one side it comes from the noncentral t distribution. The nonparametric method assumes no shape and takes the r-th smallest and largest values, with r the largest that still reaches the confidence; small samples can't reach it, and then the interval is the smallest to the largest value with the confidence it does reach. With columns the result adds an Anderson-Darling test of normality and a histogram with both intervals, so you can tell which one to trust.

### Acceptance sampling {#acceptance-sampling}

An acceptance sampling plan decides from a sample whether to accept a lot. **Stat › Quality Tools › Acceptance sampling…** works **By attributes**, counting defectives or defects in n items and accepting the lot with c or fewer, or **By variables**, measuring n items against one specification limit and accepting the lot when the mean is at least k standard deviations inside it (**Standard deviation** known or estimated from each sample).

Give the **Acceptable quality level, AQL (%)**, the percent defective a good lot has, the **Rejectable quality level, RQL (%)**, one that should be rejected, the **Producer's risk (α)** of rejecting a lot at the AQL (0.05) and the **Consumer's risk (β)** of accepting one at the RQL (0.1). By attributes the **Distribution** is **Binomial** (defectives in a large lot), **Hypergeometric** (defectives in a lot of the **Lot size** you give) or **Poisson** (defects per unit, AQL and RQL in defects per 100 units). **Create a sampling plan** finds the smallest plan that meets both risks; **Compare plans of my own** takes **Sample sizes** and their **Acceptance numbers (c)** or **Critical distances (k)**.

The result gives each plan's chance of accepting a lot at the AQL and at the RQL, the risks it actually runs and the operating characteristic (OC) curve. With a lot size, plans by attributes add the average outgoing quality (AOQ) when rejected lots are sorted and their defectives replaced, the average total inspection (ATI) and the AOQL, the worst outgoing quality in the long run, with their curves.

### OEE calculator {#oee}

Overall equipment effectiveness (OEE) is the share of a machine's planned time that turned into good parts at its ideal speed: availability × performance × quality. **Stat › Quality Tools › OEE calculator…** takes **Columns, one row per shift, day or line**, or **Numbers for one period**: the **Planned production time**; the availability losses as **Downtime in one figure** or **Breakdowns and setups apart**; the **Small stops** if you log them; the **Ideal cycle time**, a column or one number for every row; the **Total count** and **Good count**; and the **Startup rejects** if you log them, with an optional column of **Row names**. Say whether the times are in minutes, hours or seconds, and the ideal cycle time too.

Availability is the run time over the planned time, performance the ideal cycle time × the total count over the run time, quality the good parts' ideal time over the total's (the good count over the total for one cycle time), and OEE their product, the good parts' ideal time over the planned time. The overall figures come from the summed times and counts, not the mean of the rows' OEEs. The result gives them for all the rows and each one, the losses in time units and as shares of the planned time (the six big losses, breakdowns, setups and adjustments, small stops, reduced speed, startup rejects and production rejects, where you give their parts), and bars from the planned time down to the fully productive time. A row faster than its ideal cycle time is marked: a performance above 100% means the cycle time given is too slow. The numbers are checked against the [Learn article](https://statlab.cc/learn/oee-calculator/)'s packaging machine and Nakajima's worked example, and [Help › Examples](#examples) works a week of shifts on the molding press.

### Multi-vari chart {#multi-vari}

Before testing suspects one by one, a multi-vari study narrows the search to one family of variation: does the output change most along a part, from part to part, or from hour to hour? Collect a few consecutive parts at several times, measuring each in several places, and **Stat › Quality Tools › Multi-vari chart…** takes:

- **Response**: the numeric column measured.
- **Factors, from the outermost in**: 1 to 4 columns, numbers or text, each nested in the one before it, such as the hour, then the part within the hour, then the position on the part. Each factor may have up to 100 levels.
- **Join the groups'**: **Means** (the usual) or **Medians**.

The chart draws every value in its slot, with the levels in rows under the axis, and joins the centers of each factor's levels within the factor above it, so the family that moves the most stands out. The result gives each **family** of variation with its average range, each level's and each cell's mean, and, when every cell has the same number of values, the **variance components** of the nested random-effects model (a component estimated below 0 is shown as 0), each one's share of the total. In plain words name the family that dominates and what to look into next. The [Learn article](https://statlab.cc/learn/multi-vari-chart/) works an example, and [Help › Examples](#examples) puts most of the shaft diameters' variation in the hour.

### Variability chart {#variability-chart}

A variability chart shows every value under the levels of 1 to 4 factors, as a multi-vari chart does, for factors either nested or **crossed** (every level of each factor with every level of the others, such as each hour with each position on the part). **Stat › Quality Tools › Variability chart…** takes the **Response**, the **Factors, from the outermost in**, **How the factors relate** (**Nested** or **Crossed**) and **Chart each combination's standard deviation below** (on by default), a second panel that shows which combinations scatter the most. The result gives each level's and each combination's mean and standard deviation, and the variance components of the nested or crossed random-effects model with their shares, the interactions too when crossed (a crossed model needs every combination to have values). The [Learn article](https://statlab.cc/learn/variability-chart/) works an example.

### Measurement agreement plot {#measurement-agreement}

Before a dominant-cause search, check that the gauge can tell the parts apart. Measure 30 or so parts twice, in a random order, and **Stat › Dominant-Cause Tools › Measurement agreement plot…** sets the **Second reading** against the **First reading**, one part a row. Points on the 45° line mean the readings agree. The band around the points is long along the line by the parts' spread (Δp) and wide across it by the measurement's (Δm); following Bhote's World Class Quality, Δp/Δm should be 6 or more (**Least ratio**, 6 by default). The **Spread across and along the line** is the band enclosing every point (Bhote's method) or six standard deviations; both are given. The result also gives the parts' and the measurement's standard deviations, and the mean difference between the readings with a paired t test and its interval at the **Confidence level** (95%), which tells whether the second reading runs higher or lower than the first. The [Learn article](https://statlab.cc/learn/measurement-agreement-plot/) works an example.

### Realistic tolerance parallelogram {#tolerance-parallelogram}

Once a dominant cause is found, its tolerance should come from how it drives the output, not from habit. Run 25 or so units across the cause's range, measure the output on each, and **Stat › Dominant-Cause Tools › Realistic tolerance parallelogram…** takes the **Cause (X)**, the **Output (Y)** and the output's **lower** and **upper specification limits** (one or both). It fits the least-squares line of the output on the cause and draws a band parallel to it: **A multiple of the scatter about the line** (3 by default), **Enclosing every point** (Bhote's method) or **A prediction interval** at a confidence level. Where the band's edges cross the specification limits, it reads off the **realistic tolerance** for the cause: the range that keeps the output in specification even at the band's edges. A falling line works the same way, its limits swapped; a band wider than the specification, or a line too flat to move the output, leaves no tolerance, and the result says why. The [Learn article](https://statlab.cc/learn/realistic-tolerance-parallelogram/) works an example, and [Help › Examples](#examples) sets the shaft lathe's spindle temperature.

### Fitted line plot {#fitted-line}

To see how one measurement changes with another and put a number on it: clamp force against torque, hardness against tempering temperature, strength against moisture. **Stat › Regression › Fitted line plot…** takes:

- **Response (Y)**: the numeric column the line predicts.
- **Predictor (X)**: the numeric column it is predicted from. Rows where either value is missing are left out.
- **Type of regression model**: **Linear** (a straight line), **Quadratic** (a curve with one bend) or **Cubic** (two bends).
- **Confidence level (%)**: for the bands and the predictions (95 by default).
- **Predict at these values of X**: optional, numbers separated by spaces.
- **Draw the confidence interval** and **Draw the prediction interval**: the bands around the line.
- **Residual plots**: the normal probability plot, residuals versus fits and versus order, and their histogram.

The result gives the **equation**, each coefficient with its standard error, t and p-value, **S** (the typical distance of the points from the line), **R²**, **R²(adj)** and **R²(pred)** (from PRESS, how well the line predicts points it was not fitted to), the analysis of variance and, for a quadratic or cubic, the sequential analysis of variance, whose last p-value says whether the highest power earns its place. The plot draws the points, the line, the **confidence band** (where the mean response likely lies) and the wider **prediction band** (where a single new value likely falls). Each value you asked to predict gets its fit with both intervals, flagged when it lies outside the data. Points with a standardized residual beyond ±2 (R) or an unusual x (X) are listed. StatLab solves the fit in double-double arithmetic, so it reproduces NIST's certified regression results, the hard ones included, to at least 13 digits. The [Learn article](https://statlab.cc/learn/fitted-line-plot/) works an example.

### Fit regression model {#fit-regression}

To see how a result depends on several settings at once, measured ones (temperature, pressure, moisture) and grouped ones (supplier, machine, shift): **Stat › Regression › Fit regression model…** takes:

- **Response (Y)**: the numeric column the model predicts.
- **Continuous predictors**: numeric columns taken as measured.
- **Categorical predictors**: columns whose values are groups, text or numbers; each is compared with its first level. Choose at least one predictor of either kind. Rows missing any value are left out.
- **Type of regression model**: **Linear** (each predictor's own effect), **With interactions** (every pair of predictors too, where one setting's effect depends on another's) or **Quadratic** (those and the continuous predictors' squares, for effects that bend).
- **Weights**: optional, a numeric column of weights of at least 0 for weighted least squares.
- **Residual plots**: the normal probability plot, residuals versus fits and versus order, and their histogram.
- **Predict the rows that have every predictor but no response**: each such row, a setting you plan to run typed below the data or a row whose response is still blank, gets its **fit** with its standard error, a **confidence interval** (where the mean response at that setting likely lies) and a **prediction interval** (where a single new value likely falls), flagged when the setting lies farther from the center of the data than any row fitted, where the model can only guess. The rows predicted are not fitted.
- **Confidence level**: for those intervals (95% by default).
- **Choose the terms**: **None** fits every term. **Stepwise** adds and removes terms one at a time by their p-values: at each step it removes the term with the largest p-value above **Alpha to remove**, or else adds the one with the smallest p-value at or below **Alpha to enter** (0.15 each by default). **Forward** only adds (0.25), **Backward** starts from every term and only removes (0.1), and **Forward, keeping the lowest AICc** or **BIC** adds the best term at each step and keeps the step with the lowest criterion. **Keep the model hierarchical**, on by default, lets a product or square in only after its predictors and takes a predictor out only after its products and squares. A table shows each step's change with its p-value, S, R², R²(adj), R²(pred), Mallows' Cp, AICc and BIC, and marks the step kept. Terms picked for small p-values look more convincing than they are, so check the model on new data.

The result gives the **equation**, one for each combination of the groups when there are categorical predictors; each coefficient with its standard error, t, p-value and **VIF** (above about 5 to 10, the predictors move together and their effects are hard to separate); **S**, **R²**, **R²(adj)**, **R²(pred)**, **AICc** and **BIC** (to compare models of the same response: smaller is better); the analysis of variance with each term's adjusted sum of squares and its test, given the other terms; and, when rows repeat a setting of every predictor, the **lack-of-fit** test, which says whether the model misses a bend or an interaction. A term that can't be told apart from the ones before it (a predictor that is the sum of two others, a combination of groups never run) is listed as aliased and left out. Rows with a standardized residual beyond ±2 (R) or an unusual mix of settings (X) are listed. StatLab solves the fit in double-double arithmetic, so it reproduces NIST's certified regression results to at least 13 digits. The [Learn article](https://statlab.cc/learn/regression-analysis/) works an example.

### Best subsets {#best-subsets}

To find which few of many measured settings best explain a result: **Stat › Regression › Best subsets…** takes:

- **Response (Y)**: the numeric column to explain.
- **Free predictors**: numeric columns whose every combination is fitted, at most 15 (2ᵏ − 1 models for k of them).
- **Predictors in every model**: optional numeric columns every model holds.
- **Models of each size**: how many of the best models to list for each number of free predictors, 1 to 10 (2 by default).

Rows missing any value are left out. The result lists the best models of each size, those with the highest R², with **R²**, **R²(adj)**, **R²(pred)**, **Mallows' Cp**, **S**, **AICc** and **BIC**, and an X under each predictor a model holds. R² always rises with more predictors, so compare it only within a size; R²(adj) and R²(pred) charge for size, and a model that leaves out nothing that matters has a Cp close to its number of coefficients. The readings name the models with the highest R²(adj) and R²(pred). The best of many combinations looks better than it will on new data, and predictors that move together can stand in for each other, so fit the model you choose with [Fit regression model](#fit-regression) to test its terms and check its residuals. The [Learn article](https://statlab.cc/learn/best-subsets/) works an example.

### Binary logistic regression {#binary-logistic}

To see how the chance of a yes-or-no outcome (pass or fail, defective or good) depends on settings: **Stat › Regression › Binary logistic regression…** takes:

- **Response (Y)**: the outcome, either one a row with two values (text or numbers), or each row's count of events out of the trials below.
- **Trials**: optional, a numeric column of each row's number of trials, when each row is a batch and the response counts its events.
- **Event**: with one outcome a row, the value that counts as the event; leave it blank for the second in order (the larger number, or the later text).
- **Continuous predictors**, **Categorical predictors** and **Type of regression model**: as in [Fit regression model](#fit-regression).
- **Link function**: **Logit**, the usual one, whose coefficients turn into odds ratios; **Normit** (the normal distribution) or **Gompit** (for an event whose chance rises slowly and then quickly).
- **Confidence level**: for the intervals of the odds ratios and the predictions (95% by default).
- **Residual plots**: the deviance residuals' normal probability plot, against the fits and in order, and their histogram.
- **Predict the rows that have every predictor but no response**: as in [Fit regression model](#fit-regression), each such row gets its fitted chance with its standard error and an interval at the confidence level, worked out on the link's scale and turned back, so it stays between 0 and 1.

Rows missing any value are left out. The result gives the response's events and nonevents; the **equation** of the link's scale, Y′, one for each combination of the groups, and how the chance follows from it; each coefficient with its standard error, **Z** and p-value and **VIF**; the **odds ratios**, for a step of one unit of each continuous predictor and between each pair of levels of each categorical one, with their intervals (an odds ratio of 1.2 multiplies the odds, the chance of the event against the chance of not, by 1.2); **deviance R²**, AIC, AICc and BIC; the deviance table with each term's likelihood-ratio test, given the others; the deviance and Pearson goodness-of-fit tests, which need several trials in each covariate pattern, and with one outcome a row the **Hosmer-Lemeshow** test instead; the **area under the ROC curve**, how well the fitted chances sort the events from the nonevents (0.5 a coin toss, 1 a perfect sort); and the unusual patterns. StatLab refuses data whose predictors separate the events from the nonevents completely, since no finite model then fits them. The [Learn article](https://statlab.cc/learn/binary-logistic-regression/) works an example.

### Poisson regression {#poisson-regression}

To see how a count (defects, breakdowns, complaints) depends on settings: **Stat › Regression › Poisson regression…** takes:

- **Response (Y)**: the counts, whole numbers of at least 0.
- **Exposure**: optional, a numeric column of the area, length, time or units each count was taken over, so that a row watched twice as long is expected to count twice as many.
- **Continuous predictors**, **Categorical predictors**, **Type of regression model**, **Confidence level**, **Residual plots** and **Predict the rows that have every predictor but no response**: as for binary logistic regression; with an exposure, a row to predict needs its exposure too, and its expected count is for that exposure.

The result gives the equation of the log of the expected count, each coefficient's test, the **rate ratios** (how many times each step of a setting multiplies the expected count) with their intervals, deviance R², AIC, AICc and BIC, the deviance table and the deviance and Pearson goodness-of-fit tests. When those tests fail, the counts swing more than chance alone allows (overdispersion) or the model misses a setting, and the intervals are too narrow. The [Learn article](https://statlab.cc/learn/poisson-regression/) works an example.

### Ordinal logistic regression {#ordinal-logistic}

To see what moves a grade (good, fair, poor; a rating from 1 to 5) up or down its scale: **Stat › Regression › Ordinal logistic regression…** takes:

- **Response (Y)**: the grades, one a row, as text or numbers: 2 to 20 categories.
- **Order of the categories, from first to last**: type them separated by semicolons, such as Good; Fair; Poor. Left blank, StatLab keeps their natural order, which the dialog shows: numbers by size, text by the alphabet.
- **Frequencies**: optional, a numeric column of how many observations each row stands for, when the data are counts of parts by setting and grade.
- **Continuous predictors**, **Categorical predictors** and **Type of regression model**: as in [Fit regression model](#fit-regression).
- **Link function**: **Logit**, the usual one, the proportional odds model, whose coefficients turn into odds ratios; **Normit** (the normal distribution) or **Gompit**.
- **Confidence level**: for the intervals of the odds ratios and the predictions (95% by default).
- **Predict the rows that have every predictor but no response**: each such row gets the chance of every category with its standard error and interval.

The model gives the chance of each category *or an earlier one* its own constant and one set of slopes for the whole scale, so a **positive coefficient makes the first categories more likely**, as in common quality software; some programs write it with the sign turned. The result gives the coefficients with their **Z** and p-values; the odds ratios with their intervals; the log-likelihood with McFadden's R², AIC, AICc and BIC; the test that every slope is 0 and each term's, by Wald's chi-square and by the likelihood ratio (G); the Pearson and deviance goodness-of-fit tests, which need several observations at each setting; the **test of proportional odds**, a score test that one slope serves every step of the scale (below 0.05, it doesn't: try the nominal model); the **concordant, discordant and tied pairs** with **Somers' D**, **Goodman-Kruskal's gamma** and **Kendall's tau-a**, which say how well the model sorts the grades; the observed counts beside the fitted chances where settings repeat; and a picture of each category's chance across each predictor. The standard errors come from the expected information; programs that take the observed one differ slightly. StatLab refuses data whose predictors separate the categories completely, since no finite model then fits them, and says what to do. The [Learn article](https://statlab.cc/learn/ordinal-logistic-regression/) works an example.

### Nominal logistic regression {#nominal-logistic}

To see what shifts the mix of outcomes that have no order, such as the kind of defect: **Stat › Regression › Nominal logistic regression…** takes the same choices, with a **Reference event** in place of the order and the link: the category every other one is compared with, the last in order unless you choose another. It gives each other category an equation of its own, the log of its odds against the reference event, so a positive coefficient makes that category more likely against the reference; the fitted chances come out the same whichever category is the reference. The result gives each equation's coefficients and odds ratios, the tests that the slopes are 0, the goodness-of-fit tests, the observed counts beside the fitted chances where settings repeat, the predictions and the pictures of the chances. With only two categories, both commands give [binary logistic regression](#binary-logistic)'s fit. The [Learn article](https://statlab.cc/learn/nominal-logistic-regression/) works an example.

### Nonlinear regression {#nonlinear-regression}

When the response follows a curve whose shape you know (a strength that levels off, a moisture that dies away, an S-shaped growth, a peak), **Stat › Regression › Nonlinear regression…** fits it and finds the numbers in it, such as the level it heads for and how fast. It takes:

- **Response (Y)** and **Predictors (X)**: one numeric predictor for the curves of the list, 1 to 10 for a formula of your own.
- **Curve**: a common curve, with its formula under the box, or **My own formula**.
- **What the response equals**, for your own formula: such as `a*(1 - exp(-b*x))`, where `x` is the predictor and every other name a number to find. With several predictors, write their columns' names, in 'quotes' when they are more than one word, or `C1`, `C2`… It knows + − * / ^, `exp`, `ln`, `log10`, `sqrt`, `abs`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `sinh`, `cosh`, `tanh` and `pi`.
- **Starting values and limits (optional)**: leave a start blank and StatLab finds it from the data (your own formula may have up to three numbers to find besides those it is linear in; past that, give some). A least and a largest value keep a number within what makes sense, and **Lock** keeps it at its start. **Method** is Gauss-Newton or Levenberg-Marquardt; when the one chosen reaches no minimum, StatLab tries the other.
- **Predict Y at these values of X**, or the rows that have every predictor but no response, and the **Confidence level** (95% by default).
- What to draw: the confidence band, the prediction band and the plots of the residuals.

The result gives each number with its standard error and its profile likelihood interval, Wald's intervals, the correlations of the estimates, S beside the S of a straight line, the lack-of-fit test when settings repeat, the predictions, the unusual observations and the fitted curve with its bands. When the data cannot tell two numbers apart, or show too little of the curve to settle on one, StatLab says so rather than print a fit it cannot stand behind. The [Learn article](https://statlab.cc/learn/nonlinear-regression/) works through a curing curve.

### Orthogonal regression {#orthogonal-regression}

To compare two instruments that both measure with error (a handheld gauge against the lab's microscope, a caliper against a micrometer): **Stat › Regression › Orthogonal regression…**, also called Deming regression. Ordinary least squares would take X as exact and tilt the line toward flat. It takes:

- **Readings of the instrument to judge (Y)** and **of the one to compare it with (X)**: the same parts in the same rows, one column each, or up to 10, one for each repeat.
- **How much each one errs**: the error variance ratio, Y's over X's (1 when the two err alike, 4 when Y's error is twice X's), or estimated from the repeated readings.
- **Both measure the same thing in the same units**: compares the line with equal readings, a slope of 1 and a constant of 0. Clear it for two different quantities.
- **Read the line at these values of X (optional)**, such as a specification limit, and the **Confidence level** (95% by default).
- What to draw: the least-squares line beside it and the plots of the residuals.

The result gives the line with its intervals and tests, the same by the jackknife (the line refitted without each part), each instrument's error, and the gap between the two at the smallest part, the mean and the largest, each with its range: that gap, not the correlation, says whether one can stand in for the other. The [Learn article](https://statlab.cc/learn/orthogonal-regression/) compares two coating gauges.

### Partial least squares {#partial-least-squares}

To predict from many columns that move together, such as the zones of an extruder, a machine's sensors or the wavelengths of a spectrum, even more columns than rows: **Stat › Regression › Partial least squares…**. Ordinary regression would split their shared effect almost by chance; partial least squares mixes them into a few components first. It takes:

- **Responses (Y)**: 1 to 10 numeric columns, predicted together from the same components.
- **Continuous predictors** and **Categorical predictors**, 300 columns at most once each group has its own.
- **To choose the number of components, leave out**: one row at a time, runs of rows, the groups of a column (when neighboring rows are alike, such as samples of one batch), or nothing, with the number of components given.
- **Most components to try (optional)**: 10, or as many as the data allow, when blank.
- **Predict the rows that have every predictor but no response**, with ranges at the **Confidence level** (95% by default), **List every row's scores, fits and residuals**, and the plots of the residuals.

StatLab fits each number of components, predicts every row from a model that never saw it, and keeps the number that predicts best. The result gives R-sq and R-sq(pred) for each number, how far a prediction usually misses, the coefficients raw and standardized with each term's importance (VIP), the weights and loadings, the rows far from the rest and the predictions, with plots of the selection, the predicted against the measured values, the coefficients, the scores and the loadings. Judge it by R-sq(pred) and the typical error on rows left out, not by R-sq, which always rises. The [Learn article](https://statlab.cc/learn/partial-least-squares/) predicts the melt flow of an extruder from eight signals.

### Response optimizer {#response-optimizer}

To find the settings that meet several goals at once (strong but not brittle, on target but cheap): **Stat › Regression › Response optimizer…** takes:

- **Responses and goals**: for each response, its column and its **Goal**: **Maximize** (give the **Lower** limit, below which it is no good, and the **Target**, at which it is all you need), **Minimize** (the **Target** and the **Upper** limit) or **Target** (all three). **Weight**, from 0.1 to 10, shapes its score between the limit and the target (1 a straight line, above 1 a score that rises only near the target); **Importance**, from 0.1 to 10, is how much it counts against the others. **Add a response** adds another, up to 25.
- **Continuous predictors**: the numeric settings to search, over their range in the data, up to 10.
- **Categorical predictors**: settings in groups (a supplier, a machine), each tried at every level.
- **Type of regression model**: as in [Fit regression model](#fit-regression); **Quadratic**, the default, lets the best setting lie inside the range.
- **Confidence level**: for the intervals at the best settings (95% by default).

Rows missing any value are left out. StatLab fits each response by least squares, scores each fit from 0 (its goal missed) to 1 (met in full), combines the scores into the **composite desirability** D, and searches for the settings with the highest D. The result gives the best settings with each predictor's range in the data, or the best level of each group; each response there with its goal, its fit and the intervals for its average and for a single new value, and its own score; D; each model's S and R²; a table of each group's levels with the others at the best settings; and, for each continuous predictor, a chart of the scores across its range. The readings say when a setting sits at an end of the range you tried, since the best may then lie beyond it, and when no setting meets every goal. Make a few parts at the settings it finds before you change the process. The [Learn article](https://statlab.cc/learn/response-optimizer/) works an example.

### Create a 2-level factorial design {#doe-factorial}

Plan an experiment before you run it. **Stat › DOE › Factorial design › Create 2-level factorial design…** writes the runs of a factorial design into new columns after your last one: **Std order** (the run's place in the standard order, where the first factor changes fastest), **Run order** (the order to make the runs in), **Center pt** (1 for a corner run, 0 for a center point), **Blocks**, and one column for each factor in its own units. Choose:

- **Number of factors**: 2 to 15.
- **Runs**: the full factorial, with every combination of the levels, or a fraction of it. Each fraction says its **resolution**: III mixes main effects with two-factor interactions, IV mixes two-factor interactions with each other, and V or more keeps main effects and two-factor interactions apart. The first choice is the smallest design of resolution IV or more.
- **Factors**: each factor's name and its low and high levels, two numbers (such as 160 and 180) or two words (such as Supplier A and Supplier B).
- **Replicates of the corner runs**: how many times the whole set of corner runs is made.
- **Center points per block**: runs with every factor at the middle of its range, to check for curvature and estimate the pure error; they need every factor in numbers.
- **Blocks**: one block, one block per replicate, or each replicate split in 2, 4 or 8 blocks where the design allows it (up to 128 runs a replicate). The blocks are confounded with the highest-order interactions the design can spare.
- **Randomize the runs within each block** and its **Seed**: the same seed gives the same order again.

The preview gives the number of runs, the design's generators and defining relation, its aliases up to three-factor interactions and the effects the blocks are confounded with. Make the runs in the run order, type each response in a new column, and keep the design's columns as they are. The [Learn article](https://statlab.cc/learn/factorial-design/) explains fractions and resolution.

### Create a general full factorial design {#doe-general}

When a factor has more than two levels (three temperatures, four suppliers), **Stat › DOE › Factorial design › Create general full factorial design…** writes every combination of the levels into the same columns as a factorial design. Give the **Number of factors** (2 to 15) and, for each one, its name and its **levels** separated by semicolons: numbers such as `150; 175; 200`, or words such as `North; South; East` (2 to 100 levels each). In the standard order the first factor changes slowest and the last fastest. Choose the **Replicates**, the **Blocks** (one, or one per replicate) and whether to **Randomize the runs within each block** with its **Seed**. The design has no center points, and every main effect and interaction can be estimated. Make the runs in the run order, type each response in a new column, and analyze them with [General linear model](#general-linear-model), with the factors as its factors and every interaction you want to test.

### Create a split-plot design {#doe-split-plot}

Some factors are too slow or costly to reset for every run: an oven's temperature, a mold, a batch. **Stat › DOE › Factorial design › Create split-plot design…** plans the experiment so that they are set once for a **whole plot**, a group of runs done together, while the other factors change from run to run within it. Give the **Number of factors** (2 to 10), how many of them are **hard to change** (1 to 3, the first in the table) and each factor's name and low and high levels, numbers or words. **Runs of the base design** is the full factorial or a fraction in which every easy factor still changes within the whole plots. **Times each whole plot is set up** matters most: only setups of the same settings, made anew each time, show how far two whole plots differ by themselves, which is what judges the hard factors; the preview says how many degrees of freedom they leave. **Times each run is repeated within its whole plot** repeats the runs inside instead. Each repetition of the whole plots can be a block, such as a day, and the whole plots are shuffled first, then the runs within each, from the **Seed**.

The new columns are Std order, Run order, Blocks, Whole plot and each factor in its own units. Set the hard factors anew for every whole plot, even when the next one has the same settings. Then use [Analyze split-plot design](#doe-split-plot-analyze). The [Learn article](https://statlab.cc/learn/split-plot-design/) works an example.

### Create a Plackett-Burman design {#doe-plackett-burman}

**Stat › DOE › Screening design › Create Plackett-Burman design…** writes a screening design for 2 to 47 factors in 12, 20, 24, 28, 36, 40, 44 or 48 runs, more runs than factors, into the same columns as a factorial design. Each factor is set high in half the runs and every pair of factors is balanced, so each main effect is estimated with all the runs; each one is partly mixed with the two-factor interactions, so use it to find the few factors that matter and study them in a factorial design after. Replicates, center points, blocks (one, or one per replicate) and the run order work as for the factorial design. The [Learn article](https://statlab.cc/learn/screening-design/) says when to screen.

### Create a definitive screening design {#doe-definitive}

**Stat › DOE › Screening design › Create definitive screening design…** writes a screening design in which every numeric factor runs at three levels, low, middle and high, in about two runs a factor. No main effect is mixed with another or with any two-factor interaction or square, so it finds the few factors that matter and also shows a best setting inside a range, which a Plackett-Burman design cannot. Give the **Number of factors** (3 to 24, at least 3 of them numbers with a middle level) and each one's name and low and high levels; tick **only its two levels** for a factor with nothing in between, or type words, such as two suppliers. **Extra runs to judge the error by** builds the design for two to six factors more than you have and leaves those out: four runs more for every two, worth it since few degrees of freedom are left without them. **Center runs in each block** repeat the middle settings, and **Blocks** split the design into groups of opposite pairs, each with a center run of its own.

The preview counts the runs and what they leave for the error. Make them in the run order, then use [Analyze screening design](#doe-screening-analyze). The designs are built from conference matrices, as Jones and Nachtsheim (2011) and Xiao, Lin and Bai (2012) describe, and two-level factors as Jones and Nachtsheim (2013) do; the [Learn article](https://statlab.cc/learn/definitive-screening-design/) works an example.

### Create an optimal design {#doe-optimal}

When no standard design fits, because some combinations are impossible, a factor has five categories or the runs left are too few, **Stat › DOE › Optimal design…** searches for the runs that fit your model best. Choose **Where the runs come from**:

- **Factors I describe here**: each factor's name and the levels it may take, separated by semicolons (`160; 180; 200`, a series as `160:200/5`, or words such as `North; South`); numbers can be taken as categories.
- **Runs already in the worksheet, and some more**: keeps the runs done and chooses the ones that add most, optionally as a block of their own.
- **Rows of the worksheet, choosing among them**: picks from a list of settings you can run, with an optional column of the times each row must be in the design. The columns can be a mixture's components.

**Only settings where** takes a condition on the factors' names, such as `'Temperature' + 2 * 'Time' <= 240`; settings that break it are never used. **The model the runs must fit** is linear, with the two-factor interactions, quadratic, special cubic for mixtures, or the terms you list (`A; B; A*B; A*A`). Then choose the runs that **pin the model down best (D-optimal)** or that **spread out most over the settings (distance-based)**, for when you have no model to trust yet, the number of runs and the **Random starts** of the search.

The runs go into new columns, those to do shuffled, and the Output pane says how good the design is: the determinant |X′X|, the D-, A- and G-efficiencies, the condition number, the average leverage and the mean prediction variance, and how many of the random starts reached the same determinant: when many do, a better design is unlikely, and when few do, ask for more starts. Compare these numbers between designs for the same model and settings, for example with a run more or fewer. Analyze the results with [Fit regression model](#fit-regression), or a mixture's with [Analyze mixture design](#doe-mixture-analyze). The [Learn article](https://statlab.cc/learn/optimal-design/) explains the criteria.

### Create a response surface design {#doe-response-surface}

Once a factorial design has found the few factors that matter, a response surface design maps how the response curves between their levels, to find the best settings. **Stat › DOE › Response surface design › Create response surface design…** writes one into new columns: Std order, Run order, Pt type (1 a cube point, −1 an axial point, 2 the middle of an edge, 0 a center point), Blocks and each factor in its own units. Choose the **Design**:

- **Central composite** (2 to 10 factors): a 2-level factorial, the **Cube** (the full factorial or a fraction of resolution V or more), with two axial points on each factor's axis at a distance **α** from the center and center points. **Rotatable** sets α to the cube's runs to the power ¼ (1.682 for three factors), so every point at the same distance from the center is predicted as precisely; **Orthogonal blocks** sets α so the blocks stay out of the model's terms; **Face-centered** puts the axial points on the cube's faces (α = 1), three levels a factor; or give **Another value**. **Blocks** split each replicate: the cube and the axial points apart, with the cube in 2 or 4 blocks when it is large enough. **Inscribed** shrinks the design so that the axial points fall on the levels you give rather than beyond them.
- **Box-Behnken** (3 to 7 factors): each factor at three levels, the runs at the middles of the cube's edges and center points, never at a corner where every factor is extreme at once. **Put each replicate in a block of its own** blocks it by replicate.

Give each factor's name and its **low** and **high** levels in numbers (the cube's corners), the **Center points** (the number usually run is offered, such as 6 for a central composite design of three factors), the **Replicates**, and whether to **Randomize the runs within each block** with its **Seed**. The preview counts the runs, gives α and, when the axial points reach past your levels, the range each factor then runs over: check that the process can run there. The designs follow the NIST/SEMATECH e-Handbook's tables and Box and Behnken's (1960). Analyze the results with [Analyze response surface design](#doe-response-surface-analyze); the [Learn article](https://statlab.cc/learn/response-surface-design/) explains the designs.

### Create a mixture design {#doe-mixture}

When you test blends, such as grades of a polymer, the parts of an adhesive or a recipe, the components must add up to a fixed total: more of one means less of the others, so a factorial design does not fit. **Stat › DOE › Mixture design › Create mixture design…** writes the blends to try into new columns: Std order, Run order, Pt type (1 a vertex, 2 the middle of an edge, 3 the center of a face, 0 the overall centroid, −1 an axial check blend), Blocks and each component's amount. Choose the **Design**:

- **Simplex lattice** (2 to 10 components): every blend whose shares are multiples of 1 over the **Degree of the lattice**; degree 2 gives the pure components and the half-and-half blends, degree 3 the blends in thirds.
- **Simplex centroid**: the pure components, every half-and-half blend, every blend of three in equal parts, and so on up to the blend of all of them in equal parts.
- **Extreme vertices**: when each component must stay between a **lower limit** and an **upper limit**, the corners of the region that leaves (McLean and Anderson's method). **Degree of the design** 1 runs the corners alone, 2 adds the middle of each edge, 3 the center of each face too.

Give the **Total of the components** (1 for shares, 100 for percents, or a batch's mass) and each component's name and lower limit (0 when it may be left out); with lower limits, a lattice or centroid design fills the smaller region they leave. **Add the overall centroid** adds the blend in the middle, and **Add the axial check blends** one blend halfway between it and each corner, so that the model is checked inside the region and not only on its edges. Then the **Replicates**, whether to **Put each replicate in a block of its own**, and whether to **Randomize the runs within each block** with its **Seed**. The preview counts the blends of each kind. The [Learn article](https://statlab.cc/learn/mixture-design/) explains the designs and the model that fits them.

### Create a Taguchi design {#doe-taguchi}

A Taguchi design looks for settings that keep a result good while things you cannot control vary, such as material lots, tool wear or the weather. **Stat › DOE › Taguchi design › Create Taguchi design…** writes the runs of an **Orthogonal array** into new columns, one for each factor: L4, L8, L12, L16 and L32 for two-level factors, L9 and L27 for three levels, L16 (4⁵) for four, L25 for five, and the mixed L18 (one two-level column and seven three-level ones) and L36. Give the **Number of factors**, then each factor's name, its levels separated by semicolons (numbers or words) and the array **column** it goes in; the column decides how many levels the factor needs. The preview says which columns hold the factors and, for the two- and three-level arrays, which column holds the interaction of two factors, so the effect of a factor placed there mixes with it; L12, L18 and L36 spread each interaction thinly over their columns and suit main effects only. Run each row under every noise condition and add a column of results for each, then use [Analyze Taguchi design](#doe-taguchi-analyze). The arrays follow the NIST/SEMATECH e-Handbook's and Phadke's tables; the [Learn article](https://statlab.cc/learn/taguchi-design/) explains them.

### Analyze a factorial design {#doe-analyze}

**Stat › DOE › Factorial design › Analyze factorial design…** analyzes the results of a 2-level factorial or Plackett-Burman design, whether StatLab wrote it or you typed it in. Choose the **Response (Y)**, the **Factors** (1 to 15 columns, each with two levels, numbers or words; numbers may add center points halfway between) and, if the runs were made in blocks, the **Blocks** column. **Terms in the model** sets the highest interaction (two-factor ones by default), **Test the center points for curvature** adds a term that compares the center points with the corner runs, and the **Significance level (α)** sets the tests and the margins on the effects plots. You get each term's effect (the change from the low level to the high) and coefficient with its test, the analysis of variance with the blocks, the curvature and the lack of fit, the terms a fraction mixes together (its aliases), the equation in your own units, and the Pareto, normal and half-normal plots of the effects. When no run is left to estimate the error (an unreplicated design with every term), the effects are judged by Lenth's method, which treats the many small effects as noise. If some runs missed their settings (a botched run, such as a force logged at 3.42 kN where 3.5 was set), type each numeric factor's planned low and high levels in **Planned levels**, in the order the factors were chosen with a semicolon between them (such as `2.5 3.5` for one factor, or `150 170; ; 0.5 1.5` to leave the second to the data): each run is then coded as it was actually set, the effects stay the change from low to high, and In plain words says how many runs missed. Without planned levels, a factor with more than two settings besides its midpoint is refused. The [Learn article](https://statlab.cc/learn/effects-plots/) reads the plots.

### Analyze a split-plot design {#doe-split-plot-analyze}

**Stat › DOE › Factorial design › Analyze split-plot design…** judges the factors set once for a whole plot against how far whole plots differ, and the factors changed within them against how far runs differ. Treating every run as set up anew, as an ordinary factorial analysis does, makes the hard factors look surer than they are and hides the easy ones. Choose the **Response (Y)**, the **Hard-to-change factors** (1 to 3) and the **Easy-to-change factors**, up to 10 factors in all, of 2 to 50 levels each, numbers or words, the **Whole plots** column and any **Blocks** column. The **Whole plot** column that StatLab's own design writes is chosen for you. Without a whole-plot column, the runs that share a block and the hard factors' settings are one whole plot, which is wrong when one was set up twice alike; the result says so. **Terms in the model** goes up to every interaction.

You get the analysis of variance in two parts, each term tested against its own part's error; for factors of two levels, each term's effect with its test, the equation in your own units and an effects plot for each part, since the two have different scatter; the variance between whole plots and between runs; S, R² and each part's own R²; and the unusual runs. When a part has no error left, its effects are judged by Lenth's method among themselves if there are three or more. Every whole plot must hold the same number of runs, with the easy factors' settings balanced in it: StatLab says what is missing and refuses the rest. The interactions of the replicates with the easy factors are part of the runs' error, where some textbooks keep them apart. The [Learn article](https://statlab.cc/learn/split-plot-design/) works an example.

### Analyze a screening design {#doe-screening-analyze}

**Stat › DOE › Screening design › Analyze screening design…** finds the few terms that matter in a definitive screening or Plackett-Burman design, whose interactions and squares are more than its runs can estimate all at once. Choose the **Response (Y)**, the **Factors** (2 to 47) and any **Blocks**, then the **Terms to choose among**: main effects, two-factor interactions and squares (a square only for a factor also run at its middle), up to 255 terms in all. **Choose the terms** adds them one at a time and keeps the model with the lowest AICc, by default; stepwise, forward and backward selection by p-values and forward selection by BIC are there too, as in [Fit regression model](#fit-regression). **Keep the model hierarchical** lets an interaction or square in only with its main effects. In designs this small BIC tends to keep too many terms.

You get the steps with each model's S, R², AICc and BIC, the terms kept with their effects, tests and Pareto, normal and half-normal plots, the equation in your own units and, for each term kept, the effect left out that looks most like it in these runs: the data alone cannot always tell the two apart. The p-values of terms chosen this way look surer than they are, so repeat the best settings before you change the process. The [Learn article](https://statlab.cc/learn/definitive-screening-design/) works an example.

### Analyze a binary response {#doe-binary}

**Stat › DOE › Factorial design › Analyze binary response…** analyzes a 2-level factorial or Plackett-Burman design whose result is an event, such as a part that passes or fails. Choose the **Response**: each run's count of events with a column of **Trials** (the parts each run made), or one row per part with its outcome, a column of two values, and the **Event** that counts (the second value in order if you leave it empty). Then choose the **Factors**, any **Planned levels**, the **Blocks**, **Terms in the model** and **Test the center points for curvature** as in Analyze factorial design, the **Link function** (logit, the default, which gives each factor's odds ratio; normit or gompit) and the **Significance level (α)**. StatLab fits the chance of the event by logistic regression on the coded terms: you get each term's effect (the change in the link's scale from the low level to the high) and coefficient with its z test, the odds ratios with their intervals, the deviance table with each term's chi-square test, the deviance and Pearson tests of fit, deviance R², AIC, AICc and BIC, the aliases, the equation in your own units, the effects plots on z and the residual plots. Terms that separate the events from the nonevents completely (a level where every part failed, say) are refused, since their effects run off without bound. The [Learn article](https://statlab.cc/learn/factorial-design/) explains factorial designs.

### Analyze a response surface design {#doe-response-surface-analyze}

**Stat › DOE › Response surface design › Analyze response surface design…** fits a curved surface to the results of a central composite or Box-Behnken design, whether StatLab wrote it or you typed it in. Choose the **Response (Y)**, the **Factors** (2 to 10 numeric columns of settings) and, if the runs were made in blocks, the **Blocks** column. StatLab codes each factor −1 and +1 at its levels: a factor with five values set evenly about its middle (a central composite design's) at its second and fourth values, any other at its lowest and highest. If runs missed their settings, which breaks that pattern, type the levels to code −1 and +1 in **Planned levels**, as for a factorial design. **Terms** chooses the model: the **Full quadratic** (each factor, its square and every pair's interaction, by default), or the linear terms alone, with the squares or with the interactions. The **Significance level (α)** sets the tests. You get each term's coefficient in coded units with its test and VIF, S, R², R²(adj) and R²(pred), the analysis of variance by blocks, linear terms, squares and interactions with the lack-of-fit test against the runs repeated at the center, the equation in your own units, the unusual runs and, with every linear term and square in the model, the stationary point: where the surface is flat, in coded and in your own units, its predicted response, and whether it is a maximum, a minimum or a saddle, from the eigenvalues; a ridge or a plane, where a curvature is too small to tell from rounding, has none, and when no square term stands out from chance, In plain words says the data do not pin the top or bottom down. A stationary point outside the range the runs covered is a guess; the next experiment should move toward it. To balance several responses, use the [Response optimizer](#response-optimizer). The [Learn article](https://statlab.cc/learn/response-surface-design/) explains how to read the surface.

### Analyze a mixture design {#doe-mixture-analyze}

**Stat › DOE › Mixture design › Analyze mixture design…** fits Scheffé's model to the results of a mixture design, whether StatLab wrote it or you typed it in. Choose the **Response (Y)**, the **Components** (2 to 10 columns of each ingredient's amount, in grams, percent or shares: StatLab divides each run's amounts by the run's total, which must be about the same in every run) and, if the batches were made in blocks, the **Blocks** column. The **Model** is **Quadratic** by default (each component and each pair's blending), or **Linear**, **Special cubic** (each three's blending too) or **Full cubic** (each pair's lopsided blending too). **Fit on pseudo-components** rescales each component from the least of it the runs hold, which keeps the coefficients readable for a design with lower limits. The **Significance level (α)** sets the tests. You get each term's coefficient (a linear one is the fitted response of the pure component, so it is not tested against 0), each pair's departure from the straight line at half and half with its p-value, S, R², R²(adj) and R²(pred), the analysis of variance by linear terms and blending groups with the lack-of-fit test against the repeated blends, the unusual runs, the residual plots and the **Response trace plot**: from the average blend run, one line for each component as more of it replaces the others in proportion, so a line that climbs belongs to an ingredient that raises the response. The [Learn article](https://statlab.cc/learn/mixture-design/) explains the model.

### Analyze a Taguchi design {#doe-taguchi-analyze}

**Stat › DOE › Taguchi design › Analyze Taguchi design…** analyzes the results of a Taguchi design, whether StatLab wrote it or you typed it in. Choose the **Responses** (one column for each noise condition, a run's results side by side), the **Control factors** (the array's columns, numbers or words) and the **Signal-to-noise ratio** that matches your goal: **Larger is better** (strength), **Smaller is better** (wear, defects), **Nominal is best: 10·log₁₀(mean²/variance)** (a size on target, where the spread grows with the mean) or **Nominal is best: −10·log₁₀(variance)** (the spread alone, when another setting moves the mean); the nominal ratios need at least two responses. The **Significance level (α)** sets the tests. You get each run's ratio, mean and standard deviation; a response table of the ratio, the means and the standard deviations, with each factor's mean at each level, its delta (the largest less the smallest) and its rank; when the array leaves columns free, a linear model of the ratio and of the means with each factor's test; the main effects plots of the ratio and of the means; the best levels, those with the highest ratio; and the ratio and mean predicted there, which add the factors' effects and so hold only when the factors do not interact: confirm the best levels with new runs. The [Learn article](https://statlab.cc/learn/taguchi-design/) works an example.

### Components search {#components-search}

When a good unit and a bad one of the same assembly differ and no one knows why, components search swaps parts between them until the problem follows one part (the method of Bhote's *World Class Quality*). Type the runs in four columns, one row each: the **Stage** (1 for the best and worst units as built and after each disassembly and reassembly, 2 for a swap, 3 for the capping run that swaps every important part at once), the **Part swapped** (blank in stage 1; a group's parts separated by commas or +), the **Best unit's result** (with the worst unit's part, in a swap) and the **Worst unit's result** (with the best unit's part). **Stat › Dominant-Cause Tools › Components search…** takes the four columns.

StatLab reads whether higher or lower is better from stage 1 and checks that every best reading beats every worst one and that D, the gap between the medians, is at least 1.25 times d, the average range of the rebuilds, Bhote's rule. Each unit's decision limits are its median ± t·d/d₂*, with d₂* and t worked out for the number of readings. Each swap reads as unimportant (both stay inside their limits), important (one or both leave them) or the dominant cause (the units trade places), and each part gets its verdict, with a chart of every result against both bands. With up to four important parts, every run is also read as a factorial of them, with each part's effect, their interactions and their tests. The [Learn article](https://statlab.cc/learn/components-search/) works an example, and [Help › Examples](#examples) runs one on two pumps.

### Variables search {#variables-search}

Variables search does the same with process settings: 5 to 20 suspects, each with a best and a marginal level. Type the runs in four columns: the **Stage** (1 for all best and all marginal, 2 for a swap, 3 for the capping run), the **Setting swapped** (blank in stage 1; a group's names separated by commas or +), the **Best settings' result** (the swapped settings at their marginal level, the rest at best) and the **Marginal settings' result** (the swapped settings at best, the rest marginal). **Stat › Dominant-Cause Tools › Variables search…** takes them.

The stage 1 check, the decision limits and the verdicts are those of components search; a setting whose group stayed inside its limits is cleared, one swapped alone and moved is important, and one only ever swapped in groups that moved is left unresolved. With two to four important settings, every run is read as a factorial of them, each combination's runs averaged, with each setting's effect, their interactions and their t tests; with more than four, or a combination no run covers, StatLab says which runs to add. The [Learn article](https://statlab.cc/learn/variables-search/) works an example.

### Concentration chart {#concentration-chart}

A concentration chart shows where on a part the defects fall. StatLab does not take a picture of the part: mark the defects on a drawing as usual, then type what the marks say. **Stat › Dominant-Cause Tools › Concentration chart…** works **By zone**, from a **Zone** column with one row per defect, or each zone once with a **Counts** column, and an optional **Zone areas** column when the zones differ in size; or **By position on a grid**, from **X position** and **Y position** columns with optional **Counts**, the **Grid columns** and **Grid rows** (counted from the left and from the bottom) and, if the positions do not reach the part's edges, the part's left, right, bottom and top edges.

The result gives each zone's or cell's count, share of the area, expected count, density (observed over expected) and standardized deviation, the densest places and how much of the defects they hold, and the chi-square test of an even spread by area. When some places expect fewer than 5 defects, it adds the exact p-value, counting every way the defects can fall, or, when there are too many ways, a simulated one from the **Seed** and **Simulations** you give. By zone the counts are drawn as bars; on a grid, as a heat map shaded from light to dark. The [Learn article](https://statlab.cc/learn/concentration-chart/) works an example.
### Tukey end-count test {#end-count}

**Stat › Dominant-Cause Tools › Tukey end-count test…** asks whether two groups differ in level by looking only at the ends of their combined ranking: the values of one group above every value of the other, plus the values of the other below every value of the first. Put the groups in **Each group in its own column** (**First group** and **Second group**) or **Both groups in one column, with a column naming each row's group** (a column of **Values** and a column of **Groups** naming two groups). A value tied with the other group's last one counts as a half. The result gives the end count, which group holds the top, the exact chance of a count at least as large when the groups do not differ (counted over every way the values could split between the groups, ties included; past 500 values, Tukey's formula for large groups, and it says so), the count against Tukey's critical counts 7, 10 and 13 (about 5%, 1% and 0.1%, with his correction for groups of unequal size, which takes one or more off the count; the verdict itself takes the exact chance), Bhote's confidence for the count (6 for 90%, 7 for 95%, 10 for 99%, 13 for 99.9%), both groups' medians and a rank-order plot. A count of 0 does not show the groups alike: a group that scatters more can hold both ends. The [Learn article](https://statlab.cc/learn/tukey-end-count-test/) works an example, and [Help › Examples](#examples) compares two weld schedules.

### B vs C test {#b-vs-c}

**Stat › Dominant-Cause Tools › B vs C test…** confirms that a better way (B) beats the current one (C) from a few units of each, usually 3 and 3, made in random order. Choose the columns of **B: units made the better way** and **C: units made the current way**, and whether **Better values are** **Higher** or **Lower**. StatLab ranks all the units together: if every B beats every C, the chance of that by luck is 1/C(n_B + n_C, n_B), 1/20 = 0.05 for 3 and 3; if they overlap, it gives the exact one-sided Mann-Whitney test of B's ranks. It also gives the gap between the worst B and the best C, the medians' difference and a plot of the units in rank order. Up to 100 units in all. The [Learn article](https://statlab.cc/learn/b-vs-c-test/) explains the test, and [Help › Examples](#examples) tests new electrode caps.

### Paired comparisons {#paired-comparisons}

**Stat › Dominant-Cause Tools › Paired comparisons…** sets good units against bad ones, one measured characteristic at a time, to find what sets the bad units apart. Put one row per unit: a column for each characteristic and a column saying whether the unit is good or bad (two values). Choose the **Characteristics**, the **Good/bad column** and type the **Value that means good**. StatLab works out each characteristic's Tukey end count between the good and the bad units with its exact chance, ranks them, largest count first, and marks those Bhote reads as 90% confidence or more (a count of 6) and 95% (7); the table gives both groups' medians and which group runs higher, and rank-order plots show the leading characteristics. With many characteristics, one can stand out by luck, and what differs may be a result of the problem rather than its cause, so confirm a suspect with a B vs C test. The [Learn article](https://statlab.cc/learn/paired-comparisons/) works an example, and [Help › Examples](#examples) compares passed and failed spot welds.

### Product/process search {#product-process-search}

**Stat › Dominant-Cause Tools › Product/process search…** does the same with the process records of good and bad units: the settings and readings logged while each unit was made, such as a machine's pressures, temperatures and times. Choose the **Process parameters**, the **Good/bad column** and the **Value that means good**. Each parameter gets its end count and exact chance, ranked, with its medians for the good and the bad units, so the condition that sets the bad units apart rises to the top. Set the lead suspect on purpose, high and low, to confirm it. The [Learn article](https://statlab.cc/learn/product-process-search/) works an example, and [Help › Examples](#examples) searches the spot welder's logs.

### Trend analysis {#trend-analysis}

**Stat › Time Series › Trend analysis…** fits one smooth curve of time to a **Series**, one value per period in time order, and carries it forward. Choose the **Model type**: **Linear** (the same change every period), **Quadratic** (a change that grows or shrinks steadily), **Exponential growth** (the same share every period) or **S-curve** (Pearl and Reed's logistic, which levels off toward a ceiling); the last two need every value above 0. Give the **Number of forecasts** and, to see how the model would have done on data it had not seen, a **Forecast origin**, the last row to fit. An empty cell is left out and keeps its period.

The result gives the equation, MAPE (the mean of the errors as a percentage of the values), MAD (the mean of the errors' sizes) and MSD (the mean of their squares) to compare models, the forecasts (with the actual values after an origin), each period's fit and error, and a plot of the data, the fits and the forecasts. The exponential and S-curve are fitted by nonlinear least squares on the data's own scale; when the S-curve's b₀ comes out at or below 0 the data show no ceiling and the result says so, and when its b₂ comes out above 1 the curve falls, so 10ᵃ/b₀ is the level it starts from rather than one it nears. Values that scatter about a level with no rise or fall give the S-curve no best fit, and the result says to try another model. Trend analysis has no seasonal part and no intervals around its forecasts: for a series with seasons use [Decomposition](#decomposition). The numbers are checked against exact fractions and mpmath, the [Learn article](https://statlab.cc/learn/trend-analysis/)'s fasteners and the census of the United States, and [Help › Examples](#examples) fits the coffee roastery's bags sold.

### Decomposition {#decomposition}

**Stat › Time Series › Decomposition…** splits a **Series** with seasons into a trend, seasonal indices and what is left, and forecasts from the trend and the seasons together. Give the **Seasonal length** (12 for months, 4 for quarters, 7 for days of the week), the **Model type**, **Multiplicative** when the seasonal swings grow with the level or **Additive** when they stay the same size, the **Model components**, **Trend plus seasonal** or **Seasonal only**, and the **First value's place in the season** when the series does not start at a season's start (4 for a monthly series that starts in April). The series needs no empty cells inside it, at least two full seasons, and for the multiplicative model every value above 0. Give the **Number of forecasts** and an optional **Forecast origin**.

StatLab takes the classical method: a centered moving average of one season, each value's ratio to it (or difference from it), the median of each season's ratios rescaled to average 1 (or sum to 0) as its index, and a least-squares line through the data with the seasons taken out. The result gives the indices, the trend line (or the level, for seasonal only), MAPE, MAD and MSD, the forecasts, each period's moving average, ratio, trend, season, fit, error, detrended and seasonally adjusted values, and plots of the data with the fits and forecasts, of each component and of the indices. The numbers are checked against exact fractions, the [Learn article](https://statlab.cc/learn/decomposition/)'s circulator pumps and the airline passengers of Box and Jenkins, and [Help › Examples](#examples) splits the coffee roastery's bags sold into trend and months.
### Cluster observations {#cluster-observations}

Cluster analysis groups items (parts, lots, machines, suppliers) that are alike on several measurements at once. **Stat › Multivariate › Cluster observations…** takes 2 to 50 numeric **Variables**, one row per item, with an optional column of **Observation labels**; **Standardize the variables** when they are in different units, so that none counts more for its scale. Choose the **Distance** (**Euclidean**, the default, **Squared Euclidean**, **Manhattan**, or **Pearson** and **Squared Pearson**, which divide each squared difference by its variable's variance) and the **Linkage**, the rule for the distance between two clusters (**Single**, the default, **Complete**, **Average**, **Centroid**, **Median**, **McQuitty** or **Ward**). Under **Final partition**, give the **Number of clusters** to keep or a **Similarity level**, which carries out the joins in order while their similarity, 100 × (1 − d / d_max), is at least that level.

StatLab starts with each item alone and joins the two closest clusters at each step, updating the distances by Lance and Williams's formulas. The result lists every join with its similarity and distance levels, the clusters joined, the new cluster's number and its size, and draws the dendrogram, the final clusters in color and the cut dashed. For the final partition it gives each cluster's size, within-cluster sum of squares and average and largest distance from its centroid, the centroids (and, standardized, each cluster's means in the data's units), the distances between centroids and each item's cluster. Rows with a missing value are left out and counted. When two distances tie (within 10⁻¹² of the largest distance), the pair with the lowest row numbers joins first; common quality software does not say how it breaks ties, so its order can differ there. Ward's, centroid and median linkage keep their textbook meaning on squared Euclidean distances; on others a join can pass the largest distance, a similarity below 0. The numbers are checked against Johnson and Wichern's worked examples and the [Learn article](https://statlab.cc/learn/cluster-observations/)'s extrusion dies, and [Help › Examples](#examples) groups the coffee roastery's 18 coffees by their tasting scores.

### Cluster variables {#cluster-variables}

**Stat › Multivariate › Cluster variables…** groups 2 to 50 numeric **Variables** by how closely they move together, to find measurements that carry the same information. The **Distance** is **Correlation (1 − r)**, the default, or **Absolute correlation (1 − |r|)**, which puts variables that move in opposite directions close together too; the **Linkage** and the **Final partition** are as in cluster observations, the similarity divided by the largest distance possible (2 for 1 − r, 1 for 1 − |r|). The result gives Pearson's correlations between the variables (over the rows where all of them have a value), every join, the dendrogram and the variables in each final cluster. The cut puts every variable somewhere, so In plain words name any variable whose average correlation with the rest of its cluster (absolute, with 1 − |r|) is below 0.3, as one there only because of the cut. The [Learn article](https://statlab.cc/learn/cluster-variables/) works an example, and [Help › Examples](#examples) groups the coffee panel's six scores.
### Autocorrelation {#autocorrelation}

**Stat › Time Series › Autocorrelation…** checks whether readings taken in time order lean on the ones before them, as a bath, an oven or a slowly wearing tool's readings do, before you trust a control chart or a test that assumes independent values. Choose the **Series**: one column of readings taken at even intervals. Leave **Number of lags** blank for the default (n/4 for up to 240 values, √n + 45 above) or give one from 1 to half the values (at most 1,000, since past half the values fewer than half of them pair up), and set **Differences at lag** to take each value less the one that many steps before it first (1 for a trend, 12 for a monthly season; 0 for none). Empty cells at the ends of the column are left out; a gap inside the series is refused, so fill it or shorten the series. StatLab gives each lag's autocorrelation, Bartlett's standard error, t, the limit ±t(n − 1; 0.975)·SE, which widens with the lag as common quality software draws it, and Ljung and Box's Q with its degrees of freedom and p-value, with a correlogram whose spikes past the dashed limits are red. The [Learn article](https://statlab.cc/learn/autocorrelation/) works an example, and [Help › Examples](#examples) checks a coffee roaster's exhaust temperature.

### Partial autocorrelation {#partial-autocorrelation}

**Stat › Time Series › Partial autocorrelation…** shows how many readings back a process remembers: the tie between a reading and the one k steps earlier once the readings in between are accounted for. It takes the same **Series**, **Number of lags** and **Differences at lag**, works the values out from the autocorrelations by the Durbin–Levinson recursion, and gives each with its t and the limits ±t(n − 1; 0.975)/√n, with a correlogram. A cutoff after lag p points to an autoregressive process of order p. The [Learn article](https://statlab.cc/learn/partial-autocorrelation/) works an example, and [Help › Examples](#examples) finds the roaster remembering one minute.

### Cross correlation {#cross-correlation}

**Stat › Time Series › Cross correlation…** finds whether one series moves with another after a delay, such as a promotion and the next month's sales, or booth humidity and the coating weight 20 minutes later. Choose the **First series**, the one that may lead, and the **Second series**, both in time order and of the same length. At lag k StatLab pairs the first series at time t + k with the second at time t, so a peak at a negative lag means the first series leads by that many periods, as R and common quality software read it. Leave **Number of lags** blank for √n + 10 each way (at most half the values and 1,000), and use **Differences at lag** when either series climbs or repeats a season, since that makes every lag look linked. It gives the cross correlation at each lag with the limits ±2/√n and a correlogram. The [Learn article](https://statlab.cc/learn/cross-correlation/) works an example, and [Help › Examples](#examples) shows promotion leading the roastery's sales by a month once the season is taken out.
### Principal components {#principal-components}

When a part, lot or batch has many measurements that rise and fall together, principal components replace them with a few new variables that carry most of their variation. **Stat › Multivariate › Principal components…** takes 2 to 50 numeric **Columns** (rows with a missing value in any of them are left out, and the result says how many), the **Matrix** (**Correlation**, the default, which puts columns in different units on the same footing, or **Covariance**, for columns in the same units), an optional **Number of components** to describe, and **List every row's scores**.

The result gives each component's eigenvalue, the share of the variation it carries and the running total; the eigenvectors, the coefficients that make each component from the columns, with the largest coefficient of each made positive, so the signs stay the same from run to run (another program may show a component with every sign flipped, which is the same component); each column's mean and standard deviation and the matrix; a scree plot with a line at the average eigenvalue (1 for the correlation matrix), the usual line for how many components to keep; a plot of every row's scores on the first two components, worked from the centred values (standardized for the correlation matrix) so that each component's scores average 0; and a loading plot of each column's coefficients on them. When two eigenvalues are equal, their eigenvectors are not unique, and the result gives none for them. A column with no spread is refused. The eigenvalues are worked in double-double arithmetic and checked against the e-Handbook's wafer example and the [Learn article](https://statlab.cc/learn/principal-components/)'s resin lots; [Help › Examples](#examples) finds what the coffee roastery's six tasting scores have in common.

### Factor analysis {#factor-analysis}

When many answers or measurements rise and fall together because a few hidden things drive them, factor analysis looks for those hidden factors and says which columns belong to each. **Stat › Multivariate › Factor analysis…** takes 3 to 50 numeric **Columns**, holding **Rows of data** or a correlation or covariance matrix typed in the worksheet (one row for each column; half of it is enough), and then:

- **Matrix**: **Correlation** or **Covariance**, as in [principal components](#principal-components).
- **Extraction**: **Principal components**, or **Maximum likelihood**, which also tests whether the factors are enough.
- **Number of factors**: empty for one for each eigenvalue above the average.
- **Rotation**: **Varimax** (the default), **Quartimax**, **Equimax**, **Orthomax with gamma** or **None**. A rotation turns the factors so that each column loads mainly on one of them, which makes them easier to name and changes nothing in the fit.
- **Sort the columns by the factor they load on most**, and **The matrix, and what the factors leave of it**.

The result gives the loadings before and after the rotation with each column's communality (the share of it the factors explain), the variance each factor explains, a scree plot, a loading plot, the score coefficients and a plot of every row's scores. When the columns show no sign of moving together at all (Bartlett's test of sphericity), it says that first, since there is then nothing for the factors to find. When maximum likelihood gives a column no variance of its own (a Heywood case), the result says so, since it often means too many factors or too few rows. StatLab lists the factors from the one that explains most, with each one's largest loading positive; another program may order or sign them differently, and it is the same solution. The [Learn article](https://statlab.cc/learn/factor-analysis/) works an example. [Help › Examples](#examples) finds the two factors behind a tasting panel's six scores.

### Discriminant analysis {#discriminant-analysis}

When you know which past lots, parts or customers fell in which group and have measurements of each, discriminant analysis builds a rule that sorts new ones. **Stat › Multivariate › Discriminant analysis…** takes the column of **Known groups** (2 to 20, numbers or text), 1 to 50 numeric **Predictors**, and:

- **Rule**: **Linear**, when the groups spread alike, or **Quadratic**, which gives each group its own spread and needs more rows.
- **How common each group is**: **All alike**, **As in these rows** or **As given**, one probability for each group.
- **Cross-validation: judge each row by the rule of all the others**, ticked to begin with: the fairer count of the rule's mistakes, since a rule flatters the rows it was built from.
- **List every row, not only those put in another group**, and **The groups' means, standard deviations and covariance matrices**.

A row with its predictors but no group is classified: leave the group empty for the new lot, and the result gives the group it looks most like, the probability of each, and a warning when it looks like none of them. The result also gives the tables of true groups against the groups the rule gives, the squared distances between the groups, the linear functions, the rows put in another group with their probabilities, and a map of the rows on the directions that separate the groups best. The constants of the linear functions include the logarithm of each group's prior probability. The [Learn article](https://statlab.cc/learn/discriminant-analysis/) works an example; the numbers are checked on Fisher's irises against exact fractions. [Help › Examples](#examples) tells how a coffee was roasted from three quick lab readings.

### Correspondence analysis {#correspondence-analysis}

A table of counts with many rows and columns hides its pattern. Correspondence analysis draws it as a map, where the rows and columns that go together lie on the same side of the center. **Stat › Multivariate › Correspondence analysis…** takes its **Data** in one of three forms:

- **Two columns of categories, one row per item**, with optional **Frequencies**.
- **A table typed in columns of counts**: the **Columns of counts**, with an optional column of **Names of the rows**.
- **Several columns of categories (multiple correspondence analysis)**: 2 to 50 **Variables**, with 100 categories at most in all.

**Supplementary** rows, columns or variables are placed on the map but do not draw it. The **Number of axes** is 2 for one map; from 3 on, the third axis is drawn against the first two. For a table, the **Map** is **Symmetric**, **Rows among the columns** or **Columns among the rows**, and **The table, its expected counts, residuals and profiles** adds those tables.

The result gives the chi-square test that the rows and columns are independent, each axis's inertia (its share of the table's departure from independence), and for each point its quality (how well the map shows it), mass and share of the inertia, with its coordinate, squared correlation and contribution on each axis. For several variables it also gives the inertias adjusted by Greenacre's method, since the plain percentages always look low. On the symmetric map the distance between a row and a column has no measure; read the direction. Check the test first: with no evidence that rows and columns are related, the map draws noise. The [Learn article](https://statlab.cc/learn/correspondence-analysis/) works an example, and the numbers reproduce Greenacre's smoking example. [Help › Examples](#examples) maps a roastery's complaints by sales channel.

### Decision tree {#decision-tree}

A decision tree turns records into rules: "if the pressure is 61.5 MPa or less, it will probably leak". **Stat › Predictive Analytics › Decision tree…** takes the **Response** (text for classes, numbers for a measurement, or numbers that stand for classes if you tick **These numbers name classes**) and up to 50 **Continuous** and **Categorical predictors**. Rows times predictors can come to about 350,000 with 10 parts, 1,250,000 with 5, on 100,000 rows at most.

- **How to judge the tree** decides whether to believe it. **In turns** (10 parts unless you change it) has each part of the rows judge a tree that never saw it and whose size was chosen without it; **By a share of the rows held back** sets some aside once to judge, while turns among the others choose the size; judging it on its own rows flatters it, and the result says so. Give the batch or part number under **Rows that belong together** when several rows come from one. The **Seed** deals out the rows, so the same seed gives the same result.
- **Size of the tree**: the smallest whose error is within one standard error of the best (recommended), the one with the smallest error, or at most the number of leaves you ask for. **Most questions in a row**, **Fewest rows to ask a question of** (10) and **Fewest rows in a leaf** (3) bound it as it grows.
- For classes, **How common each class is** can be as in these rows, all alike or as you give it: with a rare defect, all alike keeps the tree from calling everything good. A leaf can then answer with a class that few of its rows were, so each rule gives the rows' own counts.

The result draws the tree, read from the top, each question's **yes** first; a tree with more than 20 leaves is drawn folded, with every leaf's rule listed below it. In plain words begin with whether the tree beats one same answer for every row by more than luck; when it doesn't, they say so first and offer no rule to use. Then come the accuracy on rows it had not seen beside that of the commonest answer and that on the tree's own rows, the table of true against predicted classes and the ROC curve (or R², the typical error and the fit against the actual values), the error of each size, and each predictor's importance. A row with predictors but no response is predicted, and marked when a predictor lies beyond the data. Rows with missing predictors are used: each question learns which way to send them, where common quality software often uses surrogate splits. Importance is not cause, and a split point is not a law of nature: confirm a rule with a planned trial. The [Learn article](https://statlab.cc/learn/decision-tree/) works an example by hand.

### Random forest {#random-forest}

A random forest asks hundreds of decision trees, each grown on its own random draw of the rows with a few predictors to choose from at every question, and averages their answers: it usually predicts better than one tree, but gives no rules to read. **Stat › Predictive Analytics › Random forest…** takes the **Response** (text for classes, numbers for a measurement, or numbers that stand for classes if you tick **These numbers name classes**) and up to 200 **Continuous** and **Categorical predictors**, on up to 100,000 rows; the three limits share one of time, so that 10 predictors and 300 trees take about 36,000 rows.

- **How to judge the forest**: **Each row by the trees that never saw it** (recommended) costs nothing, since every tree leaves out about a third of the rows; **In turns** or **By a share of the rows held back** grow more forests to judge it. Give the batch or part number under **Rows that belong together** when several rows come from one: a tree then draws or leaves out all of them.
- **Number of trees** (300, up to 3000): more never hurt, and the graph of the error against the number of trees shows when to stop. **Predictors tried at each split** (a third of them for a number, their square root for classes) and **Fewest rows in a leaf** (5 and 1) are left empty for the usual values. The **Seed** sets every draw.
- For classes, **What counts the same** can be every row or every class, which looks harder for a rare one once **Fewest rows in a leaf** is about a twentieth of the rows (with leaves of a single row it changes next to nothing) and gives scores rather than chances, and with two classes **Class to look for** is the one whose chance the graphs show.

The result compares the forest's accuracy on rows its trees had not seen with that on its own rows and with the simplest guess; when it does no better than the guess, In plain words say so first. Then come the table of true against predicted classes and the ROC curve (or the fit against the actual values), the error against the number of trees, what each predictor is worth (how much worse the forest does when its values are shuffled, and whether that stands out from chance once all the predictors are weighed together; "perhaps" marks one that does only by itself), how the prediction moves with the leading ones, the largest misses, and a prediction for each row with predictors but no response, marked when it lies beyond the data. The range of the trees printed beside a predicted number shows how much they disagree; it is not an interval a new part must fall in. A forest too large to finish in reasonable time (some 10,000 rows of 20 predictors with 1,000 trees) is refused with what to change. The [Learn article](https://statlab.cc/learn/random-forest/) works an example.

### Gradient boosting {#gradient-boosting}

Gradient boosting adds up many small trees, each correcting a little of what the ones before it still get wrong. It often predicts better than a single tree, at the price of rules nobody can read. **Stat › Predictive Analytics › Gradient boosting…** takes the **Response** (numbers, or 2 to 10 classes; numbers that stand for classes if you tick **These numbers name classes**) and up to 50 **Continuous** and **Categorical predictors**, on up to 100,000 rows. Not both at their most: with the usual settings, 100,000 rows of 23 predictors or 48,000 rows of 50, and with three or more classes that many divided by the classes. Rows with missing predictors are used.

- **How to judge the model.** Left to StatLab, up to 2,000 rows are judged **in turns**, each fifth of them by a model that never saw it; with more rows, 30% are held back. Give the batch or part number under **Rows that belong together** when several rows come from one. Judging the model on the rows it learned from flatters it, and the result says so.
- **Most trees to add** (300) and **Stop at the number that predicts rows held back best.** The accuracy reported never comes from the rows that chose the number of trees, so the choice doesn't flatter it.
- **Learning rate** (0.1): the share of each tree's correction that is added. Halve it and allow twice the trees for a steadier model.
- **Size of each tree**: 3 questions in a row unless you change it, or a number of leaves, with at least 5 rows in each leaf. With 1 question the predictors only add up; with 3, up to three can work together.
- **Share of the rows each tree learns from** (0.5), drawn at random, and **Predictors tried at each question** (all). The **Seed** starts every draw, so the same seed gives the same result.
- For classes, **How much each class counts**: as often as it comes, or the same for all, which keeps a rare defect from being ignored. With two classes you can name the one whose chance is shown.

The result begins with whether the model beats the simple guess (the mean, or each class's share) on rows held back, counting whole groups when you name them; when rows repeat all their predictors exactly and you named none, it asks whether they share a batch. A chance of almost 0 for what then happened counts as 1 in twice the rows judged, or the log loss would have no end: the result says when that acts, and never claims that the model beats the guess because of it. Then come the error by the number of trees with the number kept marked, the importance of each predictor (by the trees' splits, and by how much the error on rows held back grows when its values are shuffled, marked **perhaps** when that is no more than the luckiest of so many might do), the average prediction along the four most important, how much pairs of them work together, with the strongest put to the test against trees that can only add effects up, the predictions against the actual values or the table of classes with the ROC curve, and the rows it misses most. A row with predictors but no response is predicted, and marked when a predictor lies beyond the data, where the model only repeats what it learned at the edge. What it leans on is not what causes the result: confirm it with a planned trial. A very large request is refused with what to change. The [Learn article](https://statlab.cc/learn/gradient-boosting/) works an example.

### Automated model comparison {#model-comparison}

Which kind of model should predict this result? **Stat › Predictive Analytics › Automated model comparison…** tries several on the same rows and judges each on rows it did not learn from. It takes the **Response** (numbers, or 2 to 10 classes; numbers that stand for classes if you tick **These numbers name classes**) and up to 50 **Continuous** and **Categorical predictors**, on 10 to 100,000 rows. Not both at their most: with every model and 10 parts, there is room for about 12,000 rows of 5 predictors, 6,500 of 10 or 1,700 of 20 when the response is a number, 11,000, 4,200 or 600 for two classes, and fewer for more classes. Fewer parts or models make room for more rows: the first regression and the decision tree take 100,000 rows of 20 predictors.

- **Models to compare with guessing**: regression on each predictor's own effect, with every pair's interaction, and with the squares too; a decision tree; a random forest; and gradient boosting, the last three as their own commands start them. For classes the regressions are logistic. Guessing, the average or each class's share, always takes part. The regressions need every predictor in a row, so untick them to use rows with gaps.
- **Number of parts (folds)** (10): the rows are dealt once into that many parts, the same for every model, and each part is predicted by models that learned from the others. Give the batch or part number under **Rows that belong together** when several rows come from one.
- **Rank the models by**, for classes: the log loss, which rewards honest chances, or the share of rows put in the wrong class.
- **Significance level for telling models apart** (0.05), and the **Seed** that starts every draw, so the same seed gives the same comparison.

The result begins with the model StatLab suggests: the simplest one that does better than guessing and that the data cannot tell from the best. If no model is shown to beat guessing, that comes first and none is suggested. Then come each model's accuracy on its own rows and on rows held out, how sure it is that it beats guessing and that it falls behind the best, a dot for each fold, the suggested model's predictions against what happened (or its table of classes and ROC curve), and which command to open next, with its settings. The tests compare the models row by row, or by whole groups when you name them. Ranked by the log loss, a chance of almost 0 for what then happened counts as 1 in twice the rows; the result says for which models that acts, and none is said to beat guessing because of it. A category whose rows all fall in one part judges no model, and is named, as long as such rows are at most a tenth; a regression that still cannot be fitted in some part is named with the reason and gets no place in the ranking. When rows repeat all their predictors exactly, the result asks whether they share a batch. Not being told from the best is not proof of being as good, and the winner's figure flatters it a little, since it was picked for being the best: StatLab also gives the figure of its own suggestion, made anew without each part. A row with predictors but no response is predicted by the suggested model and by the best, and marked when it lies beyond the data. A comparison that would take more than a minute or two is refused with what to change; with 1,000 rows and 10 predictors, expect 10 to 40 seconds. The [Learn article](https://statlab.cc/learn/automated-model-comparison/) works an example.

### Item analysis {#item-analysis}

Before adding several survey questions, checklist items or ratings into one score, check that they measure the same thing. **Stat › Multivariate › Item analysis…** takes 2 to 50 **Items** columns, one row per person or part (rows with a missing answer are left out), and **Standardize each item first**, for items on different scales. Score every item in the same direction first: recode a reverse-worded item with **Calc › Calculator**.

The result gives Cronbach's alpha, the standardized alpha from the average correlation between the items, each item's and the total's mean and standard deviation, the correlation and covariance matrices, and for each item left out in turn the total's mean and standard deviation without it, its correlation with the total of the others, its squared multiple correlation with the others and alpha without it; an item whose removal would raise alpha is marked. The reading takes an item as scored the other way round only when its correlation with the others' total is −0.2 or lower and at least 2/√n below 0 (n the rows); a correlation a little below 0 is what an item unrelated to the rest gives by chance, and the reading says the item does not follow the others. With the items standardized, alpha is worked from the correlation matrix and equals the standardized alpha. The numbers are checked in exact fractions against the [Learn article](https://statlab.cc/learn/item-analysis-cronbachs-alpha/)'s work instructions survey, and [Help › Examples](#examples) checks the coffee roastery's survey of six statements.
### Moving average {#moving-average}

**Stat › Time Series › Moving average…** forecasts a series as the average of its last few periods. Put the values in one column in time order, one per period, with no empty cells in between. Choose the **Series**, the **Length** (how many periods each average takes; 12 for monthly data averages out a year's seasons), and, to show each average in the middle of its window as a picture of the level, tick **Center the moving averages**. Give the **Number of forecasts**, and **Forecasts from period** to forecast from an earlier period than the last. StatLab gives each period's moving average, fit (the average of the periods before it) and residual, MAPE, MAD and MSD over the periods it could fit, the forecasts with 95% prediction limits (the forecast plus and minus 1.96 times the square root of MSD), and a chart of the data, the fits and the forecasts. Every forecast is the same: the method has no trend. The [Learn article](https://statlab.cc/learn/moving-average-forecast/) works an example, and [Help › Examples](#examples) averages a coffee roastery's monthly sales over a year.

### Single exponential smoothing {#single-exponential}

**Stat › Time Series › Single exponential smoothing…** forecasts a series that wanders about a level, with no steady trend or season, from a smoothed level that moves part of the way toward each new value. Choose the **Series**; under **Weights**, **Optimal** lets StatLab choose the weight α between 0 and 1 that makes the one-period-ahead errors' squares smallest, and **Given** takes yours, from 0 to 1, where 0 leaves the level at its start and 1 follows each value at once. The level starts at the mean of the first six values, so every period has a fit. StatLab gives α, the starting level, MAPE, MAD and MSD, each period's smoothed level, fit and residual, the forecasts (all equal to the last level) with 95% prediction limits of the forecast plus and minus 1.96 times 1.25 times MAD, and the chart. Common quality software chooses α from an ARIMA model instead, so its weight can differ a little; The details say which StatLab used. The [Learn article](https://statlab.cc/learn/single-exponential-smoothing/) works an example, and [Help › Examples](#examples) follows a roaster's exhaust temperature.

### Double exponential smoothing {#double-exponential}

**Stat › Time Series › Double exponential smoothing…** (Holt's method) forecasts a series that climbs or falls, smoothing a level and a trend with weights α and γ. Choose the **Series** and the **Weights**, **Optimal** or **Given**, each from 0 to 1; with α at 0 the level and trend never leave the starting line, so γ makes no difference. Given weights start from the least-squares line through every period, as common quality software does; when StatLab chooses them, it starts from the line through the first six periods, since a line through all of them already knows where the series ends. StatLab gives α and γ, the starting level and trend, MAPE, MAD and MSD, each period's level, trend, fit and residual, the forecasts along a straight line with 95% prediction limits that widen with each period ahead, and the chart. A series that peaks in the same months every year needs Winters' method, which follows the seasons too. The [Learn article](https://statlab.cc/learn/double-exponential-smoothing/) works an example, and [Help › Examples](#examples) shows why it does no better than a moving average on a seasonal series.
### Time series {#time-series}

**Stat › Time Series** analyzes one value a period, oldest first, in a single column: monthly sales, weekly demand, quarterly shipments. A series must have no gaps; empty cells after its last value are left out, so you can leave room below it. Draw it first with [Graph › Time series plot](#time-series-plot) to see whether it drifts and repeats a pattern.

### Winters' method {#winters}

**Stat › Time Series › Winters' method…** forecasts a series that drifts up or down and repeats a pattern every cycle, such as sales that grow each year and peak each December. Choose the **Series in time order** and the **Seasonal length**, the periods in one cycle (12 for months, 4 for quarters, 7 for days of the week); the series needs at least two full cycles. **Multiplicative** suits swings that grow with the level, **Additive** swings that keep their size. The three **Weights**, 0.2 each, set how quickly the level, the trend and the seasonal pattern follow new values, from 0 (never) to 1 (at once); tick **Find the weights that make the one-step errors smallest** to let StatLab search for them instead. With the level's weight at 0 the trend never changes, so its weight makes no difference; the search then gives it as 0. Give a **Number of forecasts** and, if you like, an **Origin**, the row they start from: an origin inside the series lets the values after it check the forecasts. The result gives the weights, the accuracy of each guess one period ahead (MAPE, MAD and MSD), the starting values, the forecasts with their prediction limits at the **Confidence level**, and a table of every period's level, trend, seasonal index, fit and error, with a chart of the data, the fits and the forecasts. StatLab starts the method as common quality software's help describes and gives its prediction limits as that help does; where it differs, The details says so. The [Learn article](https://statlab.cc/learn/winters-method/) works an example, and [Help › Examples](#examples) forecasts the coffee roastery's bags for 2027.

### ARIMA {#arima}

**Stat › Time Series › ARIMA…** describes a series by its own past: how much each value leans on the values before it (the autoregressive terms, p) and on the surprises before it (the moving average terms, q), after taking differences (d) if the series wanders. Choose the **Series in time order** and the three **Terms**; for a pattern that repeats, give the **Seasonal length** (12 for months) and the three **Seasonal terms**. **Include a constant** gives a series with no differences its level, and one with a difference a steady rise or fall. A gap inside the series is refused, since the model needs a value in every period.

**Maximum likelihood, exact** is StatLab's method; **Least squares, exact** comes close to what common quality software reports. StatLab looks for the best estimates from several **Starting values** of its own; give yours, one for each term, only to try others. Moving average terms are written with a minus sign, as common quality software writes them; R and statsmodels print them with the opposite sign. The result gives each term with its standard error, t and p-value, the log-likelihood with AIC, AICc and BIC, Ljung and Box's test of the residuals at lags 12, 24, 36 and 48, the residuals' autocorrelations with a chart of each, the terms' correlations, and the forecasts after the **Origin** with their limits at the **Confidence level**, drawn after the data. It says so when a model asks for more than the data can pin down: a moving average part at its very edge, which often means one difference too many, or two terms that nearly cancel. The [Learn article](https://statlab.cc/learn/arima/) works an example, and [Help › Examples](#examples) models a roaster's exhaust temperature.

### Forecast with best ARIMA {#best-arima}

**Stat › Time Series › Forecast with best ARIMA…** fits every ARIMA model up to the limits you set, keeps the one with the best balance of fit and size, and forecasts with it. Choose the **Differences** first, since models are compared on the same differences: one for a series that wanders (the [augmented Dickey-Fuller test](#dickey-fuller) helps), a seasonal one when a yearly pattern repeats. Then set how many terms of each kind and in all to try, whether the models have a **Constant** (in every model, in none, or each both ways; with two differences or more none has one) and what to choose by: **AICc**, AIC or BIC. The result lists every model tried, the best first, and names any that could not be fitted; then it gives the chosen model as **ARIMA** does. When other models come almost as close, it says so: the data do not settle which one is right. The [Learn article](https://statlab.cc/learn/forecast-with-best-arima/) works an example, and [Help › Examples](#examples) forecasts the coffee roastery's sales next to Winters' method.

### Augmented Dickey-Fuller test {#dickey-fuller}

**Stat › Time Series › Augmented Dickey-Fuller test…** asks whether a series keeps coming back to a level (or to a trend) or wanders with no home, which decides whether to take differences before an ARIMA model. Choose the **Series in time order** and what it may have besides its wandering: nothing, a constant level (the usual choice), a straight trend or a curved one. The regression keeps as many lagged changes as AIC chooses, or BIC, or a t test of the last one, up to Schwert's limit or yours, or a number you give. **Differences to take first** tests the changes instead of the series. The result gives τ, MacKinnon's critical values for the length of your series with his approximate p-value, the regression, every number of lagged changes tried, and charts of the series and of its changes. A series that does not pass has not been shown to wander: the test misses many slow returns in short series, and the result says so. The [Learn article](https://statlab.cc/learn/augmented-dickey-fuller-test/) works an example.

### Cox regression {#cox-regression}

**Stat › Reliability/Survival › Cox regression…** says which conditions make units fail sooner, and how many times sooner, without assuming a Weibull or any other life. Choose the **Time** each unit ran and, under **How it ended**, the column that tells the units that failed from those still running when last seen; StatLab reads which of its two values means still running (the lower of two numbers, or a word such as *Running* or *Censored*), and you can type it. Units watched only from some age on have a **Start time**, and so do rows that each cover a stretch in which a predictor stayed the same, which is how a load that changes over time goes in. Then give the **Continuous predictors** and the **Categorical predictors**, with their interactions or squares if you want them.

The rest is for special cases. **Strata** are up to two columns of groups that may wear out each at its own pace: units are compared only within them. **Clusters** are rows that belong together, such as several rows of one unit, and give standard errors that allow for it. **Failures at the same time** are handled by Efron's method, Breslow's or the exact likelihood. **Give the survival at these times** takes the ages you care about, such as the end of a warranty. **Give the relative risk of the rows that have every predictor but no time** answers for settings typed below the data.

The result gives each relative risk with its interval, the coefficients with their tests, the likelihood-ratio, Wald and score tests of the model and of each term, the concordance, the test of proportional hazards, the survival at the reference setting (each continuous predictor at its mean, each categorical one at its first level), and the residual plots. A relative risk of 2 means twice the risk of failing at any moment. When the test of proportional hazards falls below 0.05, that multiple changes with age: look at the plot of the coefficient over time, or make the predictor a stratum. If the predictors put the failures in perfect order, no multiple fits them, and StatLab says so. The [Learn article](https://statlab.cc/learn/cox-regression/) works an example on pump seals, and [Help › Examples](#examples) asks what makes street-light drivers fail sooner.

### Repairable systems {#repairable-systems}

**Stat › Reliability/Survival › Repairable systems…** follows machines that fail, are repaired and go on: whether their repairs come closer together with age, how far apart to expect them now, and how many are coming. Give one row per repair with the **Age at each repair**, the use the machine had by then counted from new (hours, kilometres, cycles), not the time since its last repair, and one more row per machine with its age when it was last seen. Under **Repair or end of watch** choose the column that tells those rows apart; StatLab reads which of its two values means the end (the lower of two numbers, or a word such as *End* or *Running*), and you can type it. A machine with no such row is taken as followed until its last repair. **System** names the machine of each row, **Groups to compare** its maker, site or design (up to 10; two are tested against each other), and **Cost of each repair** adds up money or hours lost instead of counting repairs.

**Pace of the repairs** lets the rate change with age (the power law process, also called Crow-AMSAA) or takes it as constant. The power law is fitted by maximum likelihood, by the estimate **conditional on the number of repairs**, which lets each machine have a rate of its own when it works out the shape, or by least squares, which gives no limits. **Give the estimates at these ages** and **Expect the repairs of the next** answer for the ages and the stretch of use you plan for.

The result gives the mean number of repairs a machine had by each age with its limits, which needs no model; the model's shape (above 1, repairs come closer together with age; below 1, further apart) and scale, or the constant rate; the expected repairs, the rate and the mean time between repairs at the ages asked; exact limits where they are known; the MIL-HDBK-189, Laplace and Anderson-Darling tests of a trend; a test that the machines are alike; and, for two groups, their difference at each age with a test that they need repairs alike. Its graphs draw the mean with the model, the difference, each machine's life with its repairs when there are several, and the total time on test, which follows its diagonal when the pace is steady. The models take a repair as putting the machine back to work just as worn as it was; if it leaves it as good as new, analyze the times between repairs as lifetimes instead. The [Learn article](https://statlab.cc/learn/repairable-systems/) works an example on an air compressor, and [Help › Examples](#examples) compares vented and sealed cabinets of street lights.

### Distribution analysis of life data {#life-distribution}

**Stat › Reliability/Survival › Distribution analysis…** says how long units last from a life test or field records in which some units had not failed. Those count too: a unit still running after 2,000 hours says that life can be that long, and leaving it out would make lives look too short. First choose **What do you want to know?**:

- **How long units last** fits one distribution (a Weibull unless you choose another of the twelve) and gives the time by which 1 in 10 and half have failed, the mean life, the share still running at the times you ask for, such as the end of the warranty, and how sure each number is, with graphs of the share still running, the probability plot and the failure rate as units age.
- **Which distribution fits best** sets several side by side, by AIC, the adjusted Anderson-Darling distance and the correlation of their probability plots, with the life each one gives, since a distribution can fit the middle well and still disagree about the first failures.
- **The share still running over time, with no distribution assumed** draws the staircase of Kaplan and Meier's estimate with its limits, or an actuarial table by stretches of time, and tests whether groups last alike (log-rank and Wilcoxon).
- **How much each way of failing shortens life** takes a column of **What failed**, fits each way on its own and shows the life of the whole unit and what it would be without each way: the gain from fixing it.

Then the data, one unit a row. **Time to failure, or time on test** holds the time each unit failed at, or how long it had run if it had not. **Which units were still running** is a column that says so on every row; StatLab knows words such as Running, Censored, Suspended or 0 and says which it took, and you choose the word when it cannot tell. If a test simply stopped, give instead the time at which **the test stopped**, or the number of failures after which it did. If units were only looked at now and then, choose **They were looked at now and then** and give two columns: when each was last seen running and when it was first found failed, blank for a unit that had failed before the first look or still ran at the last. **How many units each row stands for** counts rows of several units alike, and **Compare groups by** parts up to 12 designs, suppliers or temperatures, each with its own fit, tests of whether they share their shape and scale, and intervals for how many times longer one lasts than another.

**Shape to assume** is for tests with few failures, or none: with a Weibull shape known from earlier tests of the same failure, twelve units that ran 2,000 hours without one failing still give the life they show at the least, at your confidence level. The number is only as good as the shape, so take it from data. **Fit by** takes maximum likelihood, the usual choice, or least squares through the points of the probability plot, whose place **Points of the probability plot** sets (median ranks as usual).

StatLab reads a column the way common quality software does and takes its usual estimates, so results compare. One place can differ, and The details says so when it matters: where no threshold fits best, because the likelihood keeps rising toward the first failure, StatLab takes the threshold that expects the first failure when it came. The [Learn article](https://statlab.cc/learn/reliability-distribution-analysis/) works an example, and [Help › Examples](#examples) follows the drivers of LED street lights from their life test to a sealed design that has not failed yet.

### Accelerated life testing {#accelerated-life}

**Stat › Reliability/Survival › Accelerated life testing…** tells how long units will last in ordinary use from a test that ran them hotter, harder or at a higher voltage until they failed. Give the **Times**, one unit a row, and the **Status** column that tells the units that failed from those still running, which count too; StatLab reads which value means failed, and you can type it. For units looked at only now and then, give the last time each was seen working as the time and the first time it was **Seen failed by** instead of a status. Rows that stand for several units have a **Number of units**.

Then give the **Stress** each unit ran under and how life goes with it: **Arrhenius** for a temperature in °C, **Inverse temperature**, **Power** for a voltage, load, pressure or speed, or **Linear**; a **Second stress** has a relation of its own. **Stress in ordinary use** is where you want the answer. Pick the **Distribution** (Weibull, lognormal, exponential, loglogistic, normal, logistic, or smallest or largest extreme value), the **Percents to give the time of failure of** (10 for the B10 life) and, if you have a target, the **Times to give the chance of lasting past**. If earlier tests of the same failure gave the shape, type it in **Shape, if known**.

The result gives the coefficients (the activation energy, for Arrhenius), the shape, the life in ordinary use and at each stress tested with intervals, how many hours of ordinary use an hour of each test is worth, the plot of life against stress, a probability plot of each stress with its own line and the common one, and two checks when each stress has about five failures: whether they share one shape, and whether life follows the relation. It also says how far your use lies from the nearest stress tested: the further it is, the more the answer leans on the relation rather than on the test. The [Learn article](https://statlab.cc/learn/accelerated-life-testing/) works an example on capacitors, and [Help › Examples](#examples) carries a hot test of LED drivers back to the street.

### Regression with life data {#life-regression}

**Stat › Reliability/Survival › Regression with life data…** says which conditions lengthen or shorten life, and how many times over, with units still running counted as what they are. Give the **Times**, the **Status** and the **Distribution** as in accelerated life testing, then the **Continuous predictors** and the **Categorical predictors**, with their interactions or squares if you want them. Tick **Give the times for the rows that have every predictor but no life** to predict settings you type below the data.

The result gives how many times as long units last for each predictor with its interval, the coefficients with their tests, each term's Wald and likelihood-ratio tests, the shape, the lives of the new rows (marked when they lie beyond the data) and the plots of the residuals; when settings repeat with about five failures each, also a test of lack of fit and one of equal shapes. The [Learn article](https://statlab.cc/learn/regression-with-life-data/) compares two suppliers' hoses at two pressures, and [Help › Examples](#examples) asks what cracks the drivers' solder joints.

### Probit analysis {#probit}

**Stat › Reliability/Survival › Probit analysis…** finds how much units withstand when each test only says whether one gave way: drops, surges, overloads, doses. Give the **Stress**, the **Units that gave way** and the **Units tried** at each stress, or one unit a row with its outcome and no units tried. **Groups** compares kinds of unit, such as two designs. Pick the **Distribution** of the strengths: normal is the classic probit, logistic is logit, and lognormal, loglogistic and Weibull suit strengths that cannot be negative. If some units give way with no stress at all, say so under **Units that give way with no stress at all**, with the share you know or estimated from the data.

The result gives the stress at which each percent of the units gives way, with its fiducial interval, the chance of holding at the **Stresses to give the chance of holding at**, how many times as strong one group is as another, the tests of equal slopes and equal groups, the Pearson and deviance tests of fit, and the curve with the shares seen. If every unit gives way above some stress and none below it, the data say between which stresses the limit lies but not how it varies, and StatLab says so; it says so too when, above an estimated share that gives way anyway, such a sudden step fits better than any curve. The [Learn article](https://statlab.cc/learn/probit-analysis/) drops scanner housings from six heights, and [Help › Examples](#examples) hits two designs of driver with surges.


### Reliability test plans {#reliability-test-plans}

**Stat › Reliability/Survival › Test plans…** works out how many units a life test needs, and for how long, before you run it. Choose the **Kind of plan**:

- **Demonstrate a requirement** passes when no more units fail than you allow. Give the distribution of the lives with the shape you expect (Weibull) or its **Scale σ**, what to show (a reliability at a time, the time by which a percent fail, the mean life or the scale), the **Confidence level** and the **Failures allowed**, one or several. Fill in the **Test times of each unit** and StatLab gives the units, or the **Sample sizes** and it gives the time. Each plan comes with the confidence it really reaches, and a graph shows the chance that a product passes when its lives are so many times the required ones.
- **Estimate a life within a precision** gives the units that pin down a percentile or a reliability. Say what life you expect, by its scale and shape, by two points or by one point and the shape; when **The test ends** (when every unit has failed, at a time, once a percent of the units have failed, or at the last of several inspections); and how far the lower or upper bound may lie from the estimate, or how many units you have.
- **Estimate it from harder stresses (accelerated)** does the same for the life at the **Design stress** from units run at harder ones. Choose how life follows the stress (Arrhenius or inverse temperature in °C, a power law, or a straight line), the **Stress levels of the test**, and two points at different stresses or one point and the slope (the **Activation energy** in eV for Arrhenius). The units go to the levels in equal shares, in shares you give, or in the best ones, which StatLab works out; it also names the best plan with only two levels.

A plan rests on what you assumed: try a lower shape before you trust it. The [Learn article](https://statlab.cc/learn/reliability-test-plans/) works an example, and [Help › Examples](#examples) plans the next tests of an LED driver.

### Warranty analysis {#warranty-analysis}

**Stat › Reliability/Survival › Warranty analysis…** turns units shipped and units returned into the life of the product and a forecast of the returns to come. Put **A row per batch**, the oldest first and one period apart, with the **Units shipped** and a column of **Returns** for each period; say whether the first of those columns is each batch's first period in service or the period the first batch was shipped in, and leave the cells a batch has not reached empty. Or put **A row per group of units** with the ages between which they came back, and how many units each row stands for. Units not returned count as still in use at the age they have reached. Choose the **Life distribution** (Weibull, exponential, lognormal or loglogistic), or tick that you give it rather than fit it, as when nothing has come back yet.

The other fields may stay empty: the **Length of the warranty**, past which no unit counts; other ages; the **Periods to forecast** (5); the units to be shipped in each of them; and the **Cost of a return**. StatLab gives the returns so far against those the fit expects, the distribution with its intervals, the share returned by each age, the rate of returns at each age, and the forecast with two sets of limits. The Poisson limits take the fit as exact, as common quality software does; the wider ones also count how uncertain a fit from few returns is, and they are the ones to plan with. The [Learn article](https://statlab.cc/learn/warranty-analysis/) works an example, and [Help › Examples](#examples) forecasts the returns of an LED driver.

### Stability study {#stability-study}

**Stat › Reliability/Survival › Stability study…** finds a shelf life: how long a product stays within its limits in storage. Put one row per value measured, with **What was measured (the response)**, the **Time in storage** and the **Batch**, and give a **Lower limit**, an **Upper limit** or both; with both, say whether the response can only fall or only rise.

- With batches that **are the ones the shelf life is for**, StatLab fits a line to each and tests whether they can share a slope, and then one line, at the **Significance level for pooling the batches**, 0.25 as the guideline ICH Q1E proposes. A batch's shelf life is the time up to which the confidence bound of its mean stays within the limits, and the study's is the shortest. Type a **Percent of the units to keep within the limits** to ask for that share of the units rather than for the mean.
- With batches that are **a sample of all the batches to come**, at least three and better six or more, it estimates how much batches differ in level and in slope, and gives the time up to which that percent of the units of any batch stays within the limits.

**Create stability study worksheet…**, in the same menu, writes the rows of a study you are planning into new columns: the **Number of batches** and their names, the **Times to measure them at**, how many measurements of each, shuffled within each time if you like, with an empty column for the response.

The result gives the tests, each batch's line, when it meets the limit and its shelf life, the values with their fits and residuals, and a graph. A shelf life past the last time measured is a forecast: confirm it with later measurements. The [Learn article](https://statlab.cc/learn/stability-study/) works an example, and [Help › Examples](#examples) finds how long a sealing gel keeps its strength.

### Show the code {#show-code}

Under every result, **Show code** opens Python that reproduces it, with your data written in. **Copy code** copies it and **Download .py** saves it as a file. **Download notebook** saves it as a Jupyter notebook (`.ipynb`) that opens in Jupyter, VS Code or Google Colab: a heading with the result's name, the script, and a cell that shows `result`, the values StatLab reads from it. The code runs as is with Python 3 and NumPy (and SciPy, for the analyses that use it), so you can check a result, reuse the calculation or learn how it works. File › Report downloads the scripts of several results together in one notebook (see [Reports](#report)).

**Rust**, next to **Python** at the top of the code, shows the Rust that computed the result instead. First comes a short program that runs StatLab's engine (the `statlab-engine` crate, taken from StatLab's repository at the version you are using) on the same input, your data written in: **Copy code** copies it and **Download main.rs** saves it, and the comments at its top say how to run it with Cargo. Below it, under **The engine's source**, are the engine's own files for that analysis and the numerical functions it calls; open one to read it. They come with the app, so they open offline too. If you have changed the result's data since it ran, StatLab can't write its program until you run the analysis again, but the files still show.

### Results that follow their data {#live-results}

A result remembers the columns it read, by name, and what you chose in its dialog. When you change those columns (type a value, paste, sort, recode, delete a row), the result runs again by itself a moment after you stop editing, in the same place in the Output pane. The old result stays on show, marked **Updating with the changed data…**, until the new one arrives; its line then says when it was **updated**, and **Show code** shows the new script. Results whose columns did not change are left alone.

**Auto-update**, at the top of the Output pane, turns this on or off in this browser. With it off, a result whose data changed says so and offers **Update**, which runs it again on the data as they are now.

A result finds its columns by name, so moving a column, or inserting others before it, changes nothing. If a column it reads is renamed or deleted, the result keeps showing the data as they were and says which name it is missing: give a column that name again, or run the analysis again from its menu. Columns without a name are found by their position (C1, C2…), so name the columns you analyze. A result can't follow its data if it was saved before StatLab could do this, or if its settings come from a StatLab this one can't read.

Reports always use each result as it is in the Output pane.

### Dialogs that remember, and editing a result's settings {#remember}

A dialog opens with the settings its command last ran with in this project, as long as the columns it used are still there and of the right type; what no longer fits goes back to the usual choice. Its **Reset** button puts back the settings it normally starts with. The memory lasts until you open another project or close StatLab, and [Preferences](#preferences) can turn it off. Random data and shuffled run orders always start from a new seed, so repeating the command does not repeat the numbers.

**Edit settings…**, under each result, opens its command's dialog filled in with that result's own settings: change the confidence level or add a column without choosing the rest again.

- **Update result** runs it again in the same place in the output. **Undo**, in the line that follows, puts the earlier result back.
- **Add as new result** leaves the first one alone and adds another below, to compare the two.

If the result reads a column the worksheet no longer has, the dialog says which and starts from its usual settings.

### The analysis engine {#engine}

Every Stat and Graph analysis runs in StatLab's own engine, written in Rust and compiled to WebAssembly. It replaced the Python engine of earlier versions one command at a time, and each command moved only once it gave the same results as before, to 12 significant digits, on published reference data and on thousands of random datasets. The engine is part of the app itself (under 1 MB compressed): it starts in a moment, even on a phone, and works offline from your first visit, with nothing more to download. The probability functions and random numbers behind [Probability distributions](#probability-distributions) and [Random data](#random-data) have been rewritten in Rust too, checked against the earlier ones at over 150,000 points, and those dialogs use them.

**Show code** still shows Python for every result, and that Python gives the same numbers, so you can check any result with code StatLab did not write; its **Rust** shows the engine's own code. The engine comes from statlab.cc, like the rest of the app: no data is sent anywhere.

## Graphs: the Graph menu {#graph}

Graphs read columns of the worksheet and draw in the **Output** pane, like analyses: each comes with a small table of the numbers behind it, a reading in words, **Show code** and a place in reports. Point at a bar, box or point to see its value. Graphs are drawn the same way on screen, in reports and in downloaded SVG and PNG files.

A graph of more than 5,000 points leaves out those that would fall on the same half pixel as others already drawn, so it looks the same and opens quickly; a time series keeps the lowest and the highest value at each place along the axis. The key under the graph says how many values it stands for and how many it drew. The statistics always use every value.

### Selecting points {#brushing}

A graph whose points are rows of the worksheet has a **Select points** button above it: scatterplots, matrix and bubble plots, time series, individual value plots, dotplots, the outliers of boxplots, probability plots, residual plots, control charts, parallel coordinates and wafer plots, among others. Press it, then:

- **Click** a point to select its row, or **drag** a box around several. With Shift or Ctrl held, a click adds a point or takes it out and a box adds its points. A click on an empty place clears the selection.
- **On a touch screen**, tap points to add them or take them out, or drag a box with a finger.
- **From the keyboard**, move to the graph with Tab. The arrow keys go from point to point, Page Up and Page Down in larger steps, and Home and End to the first and the last; Space selects or releases the point, Enter selects it alone, Shift with an arrow selects on the way and Ctrl+A selects them all. Each point's row and values are read out and shown under the graph. Escape clears the selection, and pressed again leaves the graph.

The rows you select are ringed in every graph that is up to date with the worksheet, and marked in the worksheet, which scrolls to the first. A panel beside the results (below them in a narrow window) says how many there are and lists up to 100 of them; open **Columns to list** to see other columns beside them, such as a machine or a cavity, and press a row's number to go to it. From the panel you can:

- **Mark** the rows with a 1 in a new column, where the others get 0, or in a column that marks rows already, whose other marks stay.
- **Keep only these rows**, which takes every other row out of the worksheet, as [Subset worksheet](#subset) does.
- **Clear the selection.**

Marking and keeping are one step each for [undo](#undo). Several rows can share a place on a graph, and a point of a chart of subgroups stands for its whole subgroup: selecting it selects them all.

The selection lasts until you close the page and is not saved with the project. When the data a graph was drawn from change, its points may no longer match the rows, so the selection is cleared and the panel says why; update the result to select its points again. The Learn article on [selecting points](https://statlab.cc/learn/select-points-in-a-graph/) traces two odd points to one cavity of a mold.

### Histogram {#histogram}

**Graph › Histogram…** draws one histogram per numeric column chosen under **Variables**. Bars are as wide as each other, centred on round numbers, and never narrower than the data's resolution, so data recorded to 0.1 don't leave every other bar empty. There are about √N bars, from 5 to 25; fewer only when the data are too coarse for 5, such as whole numbers from 1 to 3. A value on the edge between two bars counts in the right-hand one. Tick **Fit a normal distribution** to draw the normal curve with the column's mean and standard deviation over the bars. The table gives N, N\*, the mean, the standard deviation and the skewness.

### Dotplot {#dotplot}

**Graph › Dotplot…** draws one dot per value along a number line; values in the same narrow interval stack up, so the height of a stack shows how many share it. Choose one or more columns under **Variables**: without groups each gets a row of dots, all on one scale. Choose a column under **Groups** to give each group its own row, with one graph per variable (at most 50 groups).

- The intervals are as wide as the data's resolution, the finest step they are recorded to, when the range spans at most 60 such steps, so each possible value has its own column. Otherwise they take the smallest round width (1, 2 or 5 times a power of 10) that keeps about 60 columns. Every row uses the same width, and a value on the edge between two intervals counts in the upper one.
- When the tallest stack would not fit, each dot stands for several values, and the key under the graph says how many.
- Regular columns with empty ones between them come from rounding or a coarse gage, not from the process: see the [chunky-data check](#chunky-data).
- The table gives each row's N, N\*, mean, standard deviation, minimum, median and maximum.

### Boxplot {#boxplot}

**Graph › Boxplot…** draws a box from Q1 to Q3 with a line at the median, whiskers to the last values within 1.5 × IQR of the box (Tukey's rule) and circles for the values beyond them. Quartiles are those of [Descriptive statistics](#descriptive). Choose one or more columns under **Variables**: without groups they stand side by side on one graph. Choose a column under **Groups** to split each variable by its values, with one graph per variable and a box per group; groups are ordered from smallest to largest (text alphabetically), and rows with no group are left out. A graph shows at most 50 groups. Tick **Mark the means** to add a diamond at each mean. The table gives each box's N, N\*, minimum, quartiles, maximum, IQR and number of outliers.

### Individual value plot {#individual-value-plot}

**Graph › Individual value plot…** draws every value as a point, by variable or by group, with the same choices as the boxplot. Points with the same or nearly the same value are set side by side, centred, so none hides another. It suits small samples, where a box says little. The table gives each group's N, N\*, mean, standard deviation, minimum, median and maximum.

### Interval plot {#interval-plot}

**Graph › Interval plot…** draws each mean as a dot with a bar for how precisely it is known, by variable or by group, with the same **Variables** and **Groups** as the boxplot.

- **Bars show** a confidence interval for the mean, x̄ ± t × s/√n with t from Student's t distribution on n − 1 degrees of freedom (95% unless you change the level), or the mean ± 1 standard error, s/√n.
- With groups, tick **Use the groups' pooled standard deviation** to give every group of a variable one standard deviation, √(Σ(n − 1)s² / Σ(n − 1)) on Σ(n − 1) degrees of freedom, as one-way ANOVA does. Equal-sized groups then get bars of equal width, and a group with a single value gets a bar too.
- Tick **Show the data** to draw the values as light points beside each bar.
- The table gives each bar's N, N\*, mean, standard deviation, standard error of the mean and its two ends; with pooling, a second table gives each variable's pooled standard deviation and degrees of freedom.

Bars show how precisely each mean is known, not how much single values vary. Confidence intervals that do not overlap point to a real difference, but overlapping ones do not prove the means equal; [one-way ANOVA](#one-way-anova) compares them properly. The pooled standard deviation reproduces NIST's certified values for its SiRstv and AtmWtAg one-way ANOVA data sets.

### Scatterplot {#scatterplot}

**Graph › Scatterplot…** plots each column chosen under **Y variables** against the **X variable**, one graph per Y, with a point for every row that has both values; rows missing either are left out and counted. The dialog starts with the selected columns: the first as X and the next as Y.

- Choose a column under **Groups** to mark its groups with colors and symbols (up to 16), named in a key.
- **Line**: none; the **least-squares line**, one per group over that group's x values; or **Connect the points** from the smallest x to the largest, as for a response measured at increasing settings.
- The table gives N and Pearson's correlation r for each graph or group; with the least-squares line, also its intercept and slope, the residual standard deviation S = √(SSE / (n − 2)) and R-sq. The reading puts r in words: 0.9 or more (in size) is very strong, 0.7 strong, 0.4 moderate, and below 0.2 little or no straight-line relationship.

A correlation and a line describe only straight-line patterns, so look at the points for curves, clusters and unusual values. The line reproduces NIST's certified fit of the Norris data.

### Matrix plot {#matrix-plot}

**Graph › Matrix plot…** draws a small scatterplot of every pair of 2 to 10 columns in a grid, to scan many relationships at once. The panel in row i and column j plots row i's variable up the side against column j's along the bottom; panels in a row share their vertical scale and panels in a column their horizontal one, so a point can be followed across the grid.

- **Panels**: **Every pair, both ways**, or **Each pair once**, below the diagonal.
- Choose a column under **Groups** to color the points by group, and tick **Add least-squares lines** to draw a line in each panel (one per group).
- Each pair uses the rows that have both of its values, so a missing value removes a point only from the panels of its column. The table gives Pearson's r of each pair, and a second table the number of rows behind it when those differ.

### Bubble plot {#bubble-plot}

**Graph › Bubble plot…** plots the **Y variable** against the **X variable** with a circle for each row whose area, not its radius, is proportional to the **Bubble size** column: a bubble with twice the area stands for twice the value. A key on the right shows reference sizes.

- Rows with a missing value are left out, and so are rows with a negative size, since an area cannot be negative; the reading counts both.
- Choose a column under **Groups** to color the bubbles by group (up to 4, as bubbles tell groups apart by color alone), and a column under **Bubble labels** to write its value beside each bubble, such as a machine or a supplier.
- The largest bubbles are drawn first, so small ones stay visible on top. The table gives N, the mean, standard deviation, minimum and maximum of X, Y and the size over the plotted bubbles.

Read positions first and sizes second: the eye compares areas only roughly, so use the table or the worksheet for exact values.

### Bar chart {#bar-chart}

**Graph › Bar chart…** compares a number across categories, one bar per category on an axis that always starts at zero. **Bars show**:

- **Counts of each category**: the number of rows with each value of the column under **Categories along the axis**, such as defect types.
- **A function of a variable**: a statistic of each column under **Variables**, for each category: the sum, mean, median, minimum, maximum, standard deviation, the count of values (N) or the count of missing values (N\*). Without a category, each variable gets one bar.
- **Values from a table**: the values as they are, when the worksheet already holds totals, with the category column naming each row; a category with several rows gets their sum. Without a category, each row gets a bar, numbered.

To split each bar, choose a column under **Groups within each category**, or choose several variables (up to 7), which then form the groups. **Groups within a category** sets them **Side by side**, to compare within each category, or **Stacked**, to show each category's total and its make-up. Each group keeps one color in every bar, named in a key under the chart. A chart tells at most 7 groups apart by color, so a column with more values belongs along the axis instead.

- **Show** the values, the **Percent of all bars**, or the **Percent within each category**, where each category's bars add up to 100%. Percents are offered only for values that add up: counts, sums, N, N\* and tables.
- **Order of the categories**: alphabetical (numbers and dates ascending, and "Line 2" before "Line 10"), as they first appear in the worksheet, or by increasing or decreasing size, by the total of each category's bars.
- Tick **Write each bar's value on it** to label the bars.
- Rows without a category are left out and counted. The table lists every bar with its value, its percent when shown, and for a function the number of values behind it.

A bar of a mean or median hides how spread out the values are and how many there are; the reading says so, and the [interval plot](#interval-plot) or [individual value plot](#individual-value-plot) shows both. Stacked means or medians add up to a total that rarely means anything. The counts, sums, means and percents reproduce Freedman, Pisani and Purves's Berkeley admissions table and Montgomery's etch-rate totals and averages.

### Pie chart {#pie-chart}

**Graph › Pie chart…** shows how a whole divides into parts: each slice's angle is its share of the total. Slices start at 12 o'clock and go clockwise, each with its name and percent beside it.

- **Slices show** **Counts of each category**, a pie for each column under **Categorical variables**, counting its rows; or **Values from a table**, a pie for each column under **Values**, adding up the values of each category in the **Categories** column. Rows with a missing or negative value are left out and counted. Up to 10 columns.
- Choose a **By variable** for one pie per value, such as each shift (up to 24). A category has the same color in every pie.
- **Order of the categories**: decreasing size (to start, so the largest slice comes first), increasing size, alphabetical, or as in the worksheet.
- Tick **Combine small slices into Other** to put the categories under a percent (5% to start) into one grey slice, Other, which always combines at least two. At most 7 slices keep their own name and color: beyond that, the smallest go into Other whether or not you tick it.
- **Slice labels** show the name with the percent, the value, or both.
- The table lists every category with its value and percent, including those in Other.

A pie suits a few large shares of a meaningful whole. To compare similar shares, rank many categories or compare periods, a [bar chart](#bar-chart) or a [Pareto chart](#pareto) reads more accurately, and the reading suggests one when a pie has more than six slices.

### Contour, surface and wireframe plots {#3d-plots}

**Graph › 3D plots** draws a response over two settings, such as a yield over temperature and time. Choose the **Z variable (the height)**, the **Y variable** and the **X variable**, three numeric columns; rows missing any of the three are left out and counted.

- **Contour plot…** shows Z from above, like a hiking map: lines join the points where Z is the same, and each band of color between them covers the range of Z its key names, from the lowest color of the key to the highest.
- **3D surface plot…** shows Z as a landscape seen from above at an angle, shaded by the same bands.
- **3D wireframe plot…** shows the same landscape as a net of lines, so you can see through it to the back.

When the rows cover every pairing of the values of X and Y, as a factorial or a table of trials does, each point of the plot is the mean of its rows, with nothing guessed. Otherwise StatLab fills a mesh between the rows (**Mesh nodes along each axis**, 25 to start, from 2 to 100), each node an average of the rows weighted toward the nearest ones; the surface passes through every row and never goes above the highest or below the lowest, and the contour plot marks the rows with dots. **Contour levels** at 0 picks round levels by itself; 1 to 6 spaces that many evenly between the lowest and highest Z. The tables give how the plot was drawn, the highest and lowest points with whether each lies on the edge of the region tried, and the contour levels. Between the rows the picture is a smooth guess, not a fitted model: to fit one and find its peak, use [Analyze response surface design](#doe-response-surface-analyze). The [Learn article](https://statlab.cc/learn/contour-plot/) explains how to read them.

### Heatmap and correlogram {#advanced-plots}

**Graph › Advanced plots** turns a large table into colors.

- **Heatmap…** colors every pairing of the categories **For rows** and **For columns**, such as press and weekday, by a **Statistic of each cell** (the mean to start, or the median, sum, count, minimum, maximum or standard deviation) of the **Value** column; without a value it colors by how many rows fall on each cell. **One color** suits amounts; **Two colors, above and below a center** suits values with a center that means something, such as a target. A **lowest** or **highest color** caps the scale, so one extreme cell does not wash out the rest. Rows and columns come in the data's order, sorted, by mean, or clustered so that lines alike sit together. A cell with no data stays empty, and when some cells rest on fewer than 5 values, a dot marks them. The tables give the cells, each row's and column's mean, and the highest and lowest cells, and the reading says whether the highest stands alone or belongs to a high row or column. It shows where to look and tests nothing.
- **Correlogram…** maps the correlation of every pair of 2 to 50 columns, by Pearson's or Spearman's method, orange for pairs that rise together and blue for pairs that move opposite ways. Draw each pair once or the full square, in the worksheet's order or clustered. Many pairs mean false alarms: the result says how many pairs would pass the level by chance alone, and beside each pair's own p-value gives Holm's, which allows for every pair tested. Bold marks a pair that passes on its own, a dot one that still passes by Holm's method; treat the others as leads to check with new data.

The Learn articles on the [heatmap](https://statlab.cc/learn/heatmap/) and the [correlogram](https://statlab.cc/learn/correlogram/) work an example of each, and [Help › Examples](#examples) draws the defects by type and shift in the molding defects and the correlations of the bars' measurements in the resin.

### Parallel coordinates plot {#parallel-coordinates-plot}

**Graph › Advanced plots › Parallel coordinates plot…** draws every row of the data as a line across one upright axis per column, so whole batches or parts can be compared at once.

- Choose 2 to 20 numeric columns under **Columns (one axis each)**. **Order of the axes** lists them from left to right: the arrow buttons move an axis, and **Upside down** turns it over. Only neighboring axes show how two columns go together, so put side by side the ones you want to compare.
- **Scale of the axes:** each column from its own smallest value to its largest, in standard deviations from its mean, or all on one scale, for columns in the same units.
- **Groups** colors the lines by a column of up to 7 groups, and **Group on top** draws one of them last, thicker, and compares it with everyone else.
- A row with a missing value is drawn in the pieces that exist, and the reading says how many there are.

The tables give each axis's range, the correlation of each pair of neighbors and, for the group on top, whether its values stay apart from the rest on each axis and the share of pairs in which its value is the higher. The more columns you look at, the more easily luck alone separates a small group on one of them; the reading gives that chance, so take a separation as a lead to confirm. The [Learn article](https://statlab.cc/learn/parallel-coordinates-plot/) works an example.

### Binned scatterplot {#binned-scatterplot}

**Graph › Advanced plots › Binned scatterplot…** is a scatterplot for thousands or millions of rows: it divides the picture into small bins and colors each by how many points fall in it, leaving empty bins blank.

- Choose the **Y variable** and the **X variable**, and the **Shape of the bins**, rectangles or hexagons.
- **Size of the bins** is automatic (Scott's rule, rounded to a round number), a number of bins along each axis, or a width in each, with an edge to start from if you want one.
- **Color of the counts** takes even steps, or logarithmic steps so that bins with few points still show beside very full ones.
- The mean of Y in each strip of X can be drawn on top, with its standard error.

The tables give the fullest bins with their share of the points, the correlation, the least-squares line and, if asked, the means of the strips, all worked out from the points themselves rather than from the bins. The [Learn article](https://statlab.cc/learn/binned-scatterplot/) works an example.

### Wafer plot {#wafer-plot}

**Graph › Advanced plots › Wafer plot…** puts each measurement, or each die, at its place on a round silicon wafer.

- Choose the **X position** and **Y position**, in mm from the wafer's center, and **What to draw**: a measurement at each site, or a column of pass and fail or bin codes, with the codes that pass.
- With a **Wafer** column, draw a map for each wafer (up to 25, all on one color scale) or stack them, each site showing its mean over the wafers.
- Leave **Diameter** blank for the smallest of 100, 125, 150, 200 and 300 mm that holds every site. **Notch** says where the notch is, **Edge exclusion** leaves out the sites near the edge, which stay drawn as outlines, and **Rings** sets how many rings are compared.
- **Colors** go from low to high, or below and above a target. **Shade between the sites** fills the wafer with a smooth guess from the sites around each place; the sites stay drawn, since only they were measured.

For measurements the tables give the mean, both usual measures of non-uniformity, by the range and by the standard deviation, each ring's mean, and two patterns: the center against the edge, and the lean from one side to the other. For codes they give the yield, by ring and by quadrant. The reading names a pattern, a ring or a quadrant only when luck would hardly give it. The [Learn article](https://statlab.cc/learn/wafer-plot/) works an example.

### Graph builder {#graph-builder}

**Graph › Graph builder…** is for looking at data before you know which graph you want. Put columns in roles and the picture draws itself as you go, with a table of each group's count, mean, median and standard deviation beneath.

- **Roles.** **Y** takes the numbers to draw, up to 12 columns, each in panels of its own; **X** goes across, as groups or, for a scatterplot, numbers; **Color** gives each of its values a color; **Panel** gives each of its values a small picture, up to 24 in all, and says which ones did not fit; **Size**, for a scatterplot, makes larger numbers larger points. A column has one role at a time.
- **To put a column in a role,** drag it there (on a touch screen, by the dots at its left), or press it and choose from its menu, or choose it from the role's own list; the **×** beside the list empties the role. With the keyboard, <kbd>Tab</kbd> to a column, <kbd>Enter</kbd> opens its menu, the arrows move in it and <kbd>Enter</kbd> chooses. <kbd>Ctrl</kbd>+<kbd>Z</kbd> and <kbd>Ctrl</kbd>+<kbd>Y</kbd>, or the buttons, undo and redo each step.
- **Kind of picture.** Histogram, dotplot, boxplot, individual values, interval (means with their 95% confidence intervals), bars, line of means, scatterplot, time series and heat map (X across and Color down). Until you choose one, StatLab draws the plainest that fits. A kind that does not fit is dimmed; press it to read what it needs. Bars, the line of means and the heat map count rows when Y is empty.
- **Options** follow the picture: which statistic to show of each group, several Y columns on the same axes, a line joining the groups or the points, marks for the means, a fitted line for each group, the same scales in every panel (on to start, so that heights compare), and a title. **Filter the rows by** a column to keep only chosen values or a range.
- **Keep it** puts the picture in the output, where it works like any other result: it draws again when the data change, saves with the project, and goes into reports, recipes and Show code. **Open in** turns it into the result of the command made for that graph, when one draws the same picture, with more options.

The explanations of a kept picture say that groups differ, or that two columns rise together, only where a check supports it, and allow for how many comparisons the picture makes; everything else the picture suggests is a lead to confirm with new data. The [Learn article](https://statlab.cc/learn/graph-builder/) follows an engineer through coating thickness by line, shift and oven temperature.

### Time series plot {#time-series-plot}

**Graph › Time series plot…** draws each column's values in worksheet order, joined by lines, with a gap where a value is missing. Choose the columns under **Series**. The time axis numbers the points 1, 2, 3…, or shows the values of a **Time stamp** column, such as dates (the dialog starts with the first date column). With several series, tick **All series on one graph** to overlay them in different colors with a key, dashed from the eighth series on; otherwise each gets its own graph. Points are marked up to 150 per series; longer series are drawn as lines. The table gives each series' N, N\*, mean, standard deviation, minimum and maximum.

### Probability plot {#probability-plot}

**Graph › Probability plot…** shows whether data follow a distribution, and fits it. Each value is plotted at its plotting position, the percent of values expected at or below it ((i − 0.3) / (n + 0.4) for the i-th smallest of n, the median ranks); the axes are stretched so a sample from the distribution falls on a straight line.

- Choose one or more columns under **Variables**, and the **Distribution**: normal, lognormal, exponential or Weibull. The last three need values above 0 and draw them on a log scale.
- The line is the fitted distribution: the normal with the data's mean and standard deviation; the lognormal with the mean and standard deviation of the logarithms; the exponential and the Weibull by maximum likelihood.
- With **Confidence intervals for the percentiles** ticked (95% unless you change it), dashed lines show the interval for each fitted percentile; points that leave them are worth a look.
- The table gives the fitted parameters and the Anderson-Darling statistic (AD), which is smaller for a closer fit; for the normal and lognormal it also gives a p-value (below 0.05 means the data are unlikely to come from that distribution). For the exponential and Weibull, compare AD between distributions fitted to the same data. A second table lists the fitted percentiles (1%, 5%, 10%, 50%, 90%, 95%, 99%) with their intervals, such as the B10 life of a part.

The intervals use the normal approximation for each estimate: for the Weibull, the delta method on the log scale with the asymptotic covariance of the maximum likelihood estimates. The fits reproduce Lawless's published Weibull fit of Lieblein and Zelen's ball-bearing data, and every number is checked against an independent calculation.

### Distribution plot {#distribution-plot}

**Graph › Distribution plot…** draws a distribution's density, or for counts the probability of each value as bars, to see its shape or an area under it.

- Choose the **Distribution** and its parameters. **Add a distribution to compare** overlays up to four, each in its own color with a key.
- With a single distribution, **Shade an area**: the right tail, the left tail, both tails or the middle. Define it by **Its probability**, and the plot finds where the area starts and ends (both tails split the probability evenly; the middle is centered), or by **Values of x**, and the plot gives the area's probability.
- For counts, the area includes the values typed (P(X ≥ x), P(X ≤ x), or from the lower value to the upper one); by probability, each tail is the largest one that does not exceed its share, since counts move in whole steps.
- The table gives each distribution's mean and standard deviation (\* where they do not exist, as for the t with 2 or fewer degrees of freedom) and the shaded area's probability.

For example, the normal with both tails at a probability of 0.05 marks ±1.96, and the t with 10 degrees of freedom and a right tail of 0.025 marks 2.228, the value a t-table gives.

## The Assistant menu {#assistant}

If you only know that something is wrong, start with **Don’t know where to start?**, the first choice in the menu: it gives you a file with which an AI such as ChatGPT or Claude interviews you and prepares a whole project (see [StatLab for AI assistants](#ai-assistants)). The rest of the menu is StatLab's own: it uses no AI, and your data stay on your device.

Those choices are for when you know what you want to find out, but not which analysis answers it. Choose what you want to do: **Check a measurement system…**, **Check whether a process meets its limits…**, **Choose a graph…**, **Compare with a target, two groups or more…**, **Relate one thing to another…**, **Plan and analyze an experiment…** or **Choose a control chart…**. A dialog asks a few questions in everyday words, one at a time; each answer says what it means, and where you may not know there is **I'm not sure**, with a safe way to go on. **Next** goes on, **Back** returns to the question before with your answer still marked, and the line at the top says which question you are on.

The last step names the analysis StatLab suggests and why it fits, keeps **Your answers** to look back on, and offers the columns that fit it. What is wrong with a choice (text where numbers belong, the same column twice, too few values) is listed under **Put these right first** before you can run it. For a few answers, such as planning an experiment, the button is **Open it** and opens that command's own dialog.

It all works from the keyboard: the arrows choose an answer, <kbd>Enter</kbd> goes on, and each new step takes the focus.

### Report cards {#report-cards}

**Run with a report card** adds two results to the Output: the analysis, the same as from its own menu, and a **report card** on the data behind it. The card lists its checks, such as enough data, unusual values, the shape of the data or whether the process held steady, each with a verdict in a word and a symbol: **• Good**, **! Caution** (use the result, but read the note first), **× Stop** (don't act on the result until you have dealt with the note) or **– Not checked** (these data cannot answer it, or you did not say what the check needs). Beside each verdict stand what was found, what it means and what to do, and below them **The numbers behind the checks**.

- **The smallest difference that would matter to you** lets the card say whether you had enough data to notice it, and how many values would do. Leave it empty if you can't say.
- **The rows are in the order the values were taken** lets it check that nothing drifted on the way.

A Caution is a reason to look, not a verdict: even perfect data get one now and then. The thresholds are StatLab's own; the [Learn article](https://statlab.cc/learn/assistant-report-cards/) lists each one with its reason, and how often good data are cautioned. A card runs again when its data change or when **Edit settings…** changes the analysis beside it, goes into reports, has its **Show code**, and works in [recipes](#recipes) as a step whose command is `assistant.tests` (or another area) and whose settings hold the analysis it checks. [Help › Examples](#examples) has one in the shaft diameters and one in the fill weights.

## Menus and keyboard {#menus}

Use the menus with the mouse or the keyboard. With the mouse (or a finger), click a menu or a submenu to open it, and click it again to close it; clicking anywhere else closes every menu. With the keyboard:

1. Press <kbd>Tab</kbd> until the menu bar is selected (it is near the start of the page).
2. Use <kbd>←</kbd> and <kbd>→</kbd> to choose a menu, and <kbd>↓</kbd>, <kbd>Enter</kbd> or <kbd>Space</kbd> to open it.
3. Use <kbd>↑</kbd> and <kbd>↓</kbd> to choose an item, <kbd>→</kbd> to open a submenu, and <kbd>Enter</kbd> to run it. Typing a letter jumps to the next item that starts with it.
4. <kbd>Esc</kbd> closes a menu.

A menu item that has a keyboard shortcut shows it.

## Keyboard shortcuts {#shortcuts}

| Action | Windows and Linux | Mac |
| --- | --- | --- |
| Save project | <kbd>Ctrl</kbd>+<kbd>S</kbd> | <kbd>⌘</kbd>+<kbd>S</kbd> |
| Save project as | <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> | <kbd>⌘</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> |
| Open project | <kbd>Ctrl</kbd>+<kbd>O</kbd> | <kbd>⌘</kbd>+<kbd>O</kbd> |
| Open the super calculator | <kbd>Ctrl</kbd>+<kbd>K</kbd> | <kbd>⌘</kbd>+<kbd>K</kbd> |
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

- **Who is responsible.** StatLab and statlab.cc are run by Jose Andres Ledezma Sanchez, who is responsible for this notice. For questions about privacy, open an issue at [github.com/andres39-spec/Statlab/issues](https://github.com/andres39-spec/Statlab/issues); please do not include confidential data.
- **Nothing is uploaded.** Your data is processed inside your browser. Files you open, import, save and export go between StatLab and your own computer only.
- **No account, no tracking.** StatLab has no accounts, adds no analytics or advertising of its own, and sets no cookies. StatLab is served by Cloudflare, which processes your IP address, your browser type and the files requested in order to deliver and protect the site, as any web host does. It never receives your data.
- **What your browser keeps.** To save your work automatically, remember your language, your name, the calculator's history and your progress on the learning paths, and work offline, StatLab stores data in this browser (IndexedDB, localStorage and the service worker's cache). Nobody else can see it. Clearing this site's data in your browser deletes it.
- **Offline.** After your first visit, StatLab opens and works with no internet connection: your browser keeps a copy of the app, its analysis engine included. The [examples](#examples) under **Help › Examples** download when you ask for one, and the Learn articles behind every **Learn more** link are web pages, so both need a connection.

### Updates {#updates}

StatLab looks for a new version when it opens, whenever you come back to it, and every hour while it stays open. When it finds one, your browser downloads it in the background, and the status bar then says **A new version of StatLab is ready**, with a **Reload** button. Reloading keeps your worksheet and your output. If you don't reload, the new version starts by itself the next time you open StatLab, unless another StatLab window or tab is open; then the status bar offers **Reload** again. An [installed app](#install) updates the same way.

To look right away, click **Check for updates** in the status bar, beside the build number. The status bar says **Checking for updates…**, then either **StatLab is up to date** or **Downloading the new version…** followed by the **Reload** offer. Checking needs an internet connection; offline, it says it couldn't reach statlab.cc.

### Install StatLab as an app {#install}

Installing puts StatLab on your Home Screen, dock or Start menu, with its own icon and window and no browser bars. It's the same StatLab: it works offline once it has loaded, it updates itself, and your data still stays on your device. There is no app store involved.

**iPhone and iPad**

1. Open **statlab.cc** in Safari.
2. Tap the **Share** button (a square with an arrow). On iOS 26, tap **•••** first if you don't see it.
3. Scroll down and tap **Add to Home Screen**.
4. Leave **Open as Web App** on, if it's shown, and tap **Add**.

Chrome and Edge on an iPhone or iPad offer **Add to Home Screen** in their Share menu too (iOS 16.4 and later).

**Android**

1. Open **statlab.cc** in Chrome.
2. Tap the **⋮** menu at the top right.
3. Tap **Install app** (in some versions, **Add to Home screen**, then **Install**).

Samsung Internet, Edge and Firefox have the same option in their menus.

**Computer**

- **Chrome or Edge** (Windows, macOS, Linux and ChromeOS): click the install icon at the right end of the address bar, or open the browser menu and choose **Install StatLab SPC** (in Chrome it's under **Cast, save and share**; in Edge, under **Apps**).
- **Safari on a Mac** (macOS Sonoma and later): choose **File › Add to Dock**.

**Good to know**

- On an iPhone or iPad, the Home Screen app keeps its own storage, apart from Safari: a worksheet autosaved in Safari doesn't appear in the app, and the other way round. To move your work, save a [project file](#projects) in one and open it in the other.
- Removing the app also removes what it autosaved, so save a project file of anything you want to keep first.

## Accessibility {#accessibility}

StatLab is meant to be fully usable from the keyboard and with screen readers:

- the menus and the worksheet follow the standard patterns screen readers expect, and announce the current cell, its column and whether it is selected;
- every action has a keyboard path (see [Keyboard shortcuts](#shortcuts));
- dialogs keep the keyboard inside them until they close;
- StatLab follows your system's dark mode and Windows high-contrast themes.

If something does not work for you, please tell us (see [Help and feedback](#feedback)).

## What's coming {#coming}

StatLab followed a published build plan, and every command in its menus now works. What it covers today:

| Area | What you can do |
| --- | --- |
| Data | The worksheet, CSV and Excel files, projects, the Data and Calc menus, the super calculator, random data and probability distributions, plant-floor mode |
| Graphs | Every graph of the Graph menu, 3D plots, the Graph Builder and points selected in graphs |
| Basic statistics | Descriptive statistics, the graphical summary, normality tests, hypothesis tests, tables and chi-square, nonparametric and equivalence tests, power and sample size, and resampling |
| ANOVA and regression | One-way ANOVA with its comparisons, the general linear model, mixed effects models, MANOVA, linear, logistic, Poisson, nonlinear, orthogonal and partial least squares regression, and the response optimizer |
| Design of experiments | Factorial, Plackett-Burman, response surface, mixture, Taguchi, optimal, definitive screening and split-plot designs, and their analysis |
| Quality | Control charts, from Shewhart's to multivariate ones, capability, measurement systems analysis, tolerance intervals, acceptance sampling, the dominant-cause tools, Pre-Control and OEE |
| Time series, multivariate and reliability | Trends, smoothing, ARIMA, principal components, clusters, factor and discriminant analysis, life data, warranty and stability studies |
| Predictive analytics | Decision trees, random forest models, gradient boosting and the automated model comparison |
| Projects and learning | The project workspace with its roadmaps, the Assistant, the simulators, lessons, quizzes, practice exercises and learning paths |

Every analysis explains its result twice (**In plain words** and **The details**), shows the Python and Rust code behind it, and has a lesson with a worked example.

StatLab is in beta. What comes next is what real use asks for: fixing what people find, faster loading, and the improvements you suggest (see [Help and feedback](#feedback)).

## Troubleshooting {#troubleshooting}

**The Home Screen app doesn't show the latest version.** A phone often resumes an app where you left it instead of opening it again. Scroll to the bottom of the page, tap **Check for updates**, then **Reload** when it offers the new version. If the button isn't there yet, your app predates it: close the app (swipe it away in the app switcher), open it again, wait a few seconds and tap **Reload** when the status bar offers a new version.

**The top of the Home Screen app looks blurred on an iPhone.** Get the latest version, as in the previous answer.

**My numbers became text.** A cell in the column contains text (for example `n/a`, `<0.5` or a typo). Press <kbd>Ctrl</kbd>+<kbd>Z</kbd> right away to undo. Otherwise fix or clear the text cells, then use [Data › Change data type](#change-type) to turn the column back into numbers.

**The calculator says a column does not exist.** Check the spelling, and put names with spaces or symbols in single quotes: `'Wall thickness (mm)'`. Choosing the column under **Insert a column** writes it correctly for you.

**TINV or FINV gives a different answer from Excel.** StatLab's inverse functions take the lower-tail probability, like Excel's newer T.INV and F.INV. See the note under [Probability](#formulas).

**A result has fewer decimals than I expected.** Cells show up to 12 significant digits. Edit the cell (<kbd>F2</kbd>) to see the full value; copies and exports always carry it. To round on purpose, use `ROUND(x, digits)` in the calculator.

**Decimal points or commas are read wrongly when I import.** In the import dialog, change **Decimal separator** and check the preview. When typing, StatLab follows your browser's region (see [Language and number formats](#language)).

**An analysis says the values are too large or too close.** Control charts, capability, the normality test and the normal and exponential probability plots work with squares of the values, which a computer cannot hold past about 1e300. They refuse values beyond 1e150 in size, or values that differ by less than 1e-150, rather than give wrong numbers. Record the values in other units (divide or multiply them all by the same power of ten) and run the analysis again.

**Dates have day and month swapped.** In the import dialog, change **Dates**. When typing, use the year-month-day form (`2026-12-02`), which is never ambiguous.

**Save downloads a copy every time.** Your browser cannot write over files. Use Chrome or Edge to save over the same file, or keep the newest download.

**"The analysis engine could not start".** The engine comes with the app the first time you open StatLab. If that visit was cut short, check your internet connection and reload the page.

**"StatLab couldn't start".** The page could not load the part of StatLab that draws its menus and windows. Reload the page; if the message stays, update your browser, or try a recent Chrome, Edge, Firefox or Safari.

**My worksheet is gone.** The automatic copy lives in one browser on one computer and is deleted when browsing data is cleared or a private window closes. Open your latest `.statlab` file with **File › Open project…**.

**A file will not import.** Check that it is CSV, text or `.xlsx` (not `.xls`), and that it is not open and locked in another program.

## About StatLab {#about}

StatLab is free and open-source software under the GNU Affero General Public License (AGPL), version 3, made and run by Jose Andres Ledezma Sanchez. You can use it for anything, your company's work included, at no cost. Your data, results and reports, and the Python code StatLab writes for you, are yours to use as you like. Only someone who shares StatLab itself, or runs a changed copy of it for others, has to share its source code too. It is written in Rust, compiled to WebAssembly for the browser. Its code, build plan and progress are public at [github.com/andres39-spec/Statlab](https://github.com/andres39-spec/Statlab).

The build number at the bottom right of the screen identifies exactly which version you are using.

### No warranty {#warranty}

StatLab is free software provided "as is", without warranty of any kind, express or implied, including fitness for a particular purpose. Results can be wrong because of software errors, unsuitable methods or data, or misuse. Check important results independently ([Show the code](#show-code) helps) and have them reviewed by a qualified person before you base decisions about product release, safety, health or compliance on them. StatLab is not validated for regulated uses such as GxP, FDA 21 CFR Part 11, medical devices or clinical laboratories; if your work requires validated software, validating it for your intended use is your responsibility. The Learn articles are general education, not professional advice. To the extent permitted by law, the authors and contributors are not liable for any damages arising from the use of StatLab, its results or its articles. The full terms are in the [GNU AGPL license](/licenses/).

### Trademarks {#trademarks}

StatLab is an independent open-source project, not affiliated with, sponsored or endorsed by any software company, standards body or consulting firm. Excel, Windows and Edge (Microsoft); Google Sheets and Chrome (Google); Safari, iPhone, iPad and Mac (Apple); Firefox (Mozilla); LibreOffice (The Document Foundation); NumPy; SciPy; GitHub; Cloudflare; Six Sigma (Motorola); ISO, AIAG and VDA are trademarks of their respective owners, mentioned only to identify those products and standards. Python is a registered trademark of the Python Software Foundation. Methods are credited to the authors and books that describe them, for reference only. Use of NIST reference data does not imply endorsement by NIST.

### Open-source licenses {#licenses}

StatLab is built with open-source software by other people, including Leptos, serde and wasm-bindgen in its Rust code, and the Sora font of its wordmark. Their licenses and copyright notices are at [statlab.cc/licenses](/licenses/).

### Learn statistics {#learn}

**Help › Learn statistics (articles)** opens StatLab's articles in a new tab, at [statlab.cc/learn](https://statlab.cc/learn/) (in Spanish, [statlab.cc/es/aprende](https://statlab.cc/es/aprende/)). There is one for every tool in the menus, plus guides such as "SPC explained": when to use each method, how it works, a worked example, how to read the results and the mistakes to avoid. Each opens, after its first paragraph, with **In plain words**: what the tool is for and how to read its answer, through an everyday situation, with no formulas or symbols, for someone who has never studied statistics. Where an article works an example, it reads the example's results twice, first in plain words and then in **The details**, for specialists.

Every dialog links to them at the bottom left: **Learn about this tool** opens the tool's article, and **Formulas**, in the analyses that have their own, opens the formulas behind it. Both open in a new tab, so the dialog stays as you left it.

Three reference pages sit with the articles:

- **Formulas**: the formulas behind StatLab's results, from descriptive statistics to control limits, capability indices, run chart tests, the chunky-data check and probability plots.
- **Control chart constants**: A₂, A₃, c₄, B₃, B₄, d₂, d₃, D₃, D₄ and E₂ for subgroups of 2 to 25, to four decimals, from the exact values StatLab uses, and how each is calculated.
- **Glossary**: the terms the results use, in alphabetical order, each with its name in the other language (English and Spanish) and a link to the article that explains it.

### Learning paths, quizzes and exercises {#learning-paths}

**Help › Learning paths** opens [statlab.cc/learn/paths](https://statlab.cc/learn/paths/) in a new tab: the articles put in an order that builds, with something to do along the way.

- **Paths.** Seven of them: the topics of typical Yellow, Green and Black Belt courses, statistical process control, measurement systems, design of experiments and dominant-cause search. Each lists its modules, why each one matters and about how many hours it takes, and ends with a final check. A belt path covers a typical course's topics; it is not a certification.
- **Quizzes.** Every article on a path ends with a few questions. Choose an answer and press **Check answer**: the page says why it is right or wrong, and you can try again as often as you like.
- **Practice exercises.** Short situations from a plant, each with its data, at [statlab.cc/learn/practice](https://statlab.cc/learn/practice/). **Open the data in StatLab** opens them in the worksheet, in a new tab; if there is unsaved work, StatLab asks before replacing it. Run the analysis, type what you found (with a decimal point or a decimal comma) and the page checks it. The worked solution is there when you want it.

The paths remember what you have read, answered and practiced, and show the next step. That progress stays in this browser, on this computer: it is sent nowhere, it does not follow you to another computer, and you can start a path over or erase all of it from the paths' pages.

### Help and feedback {#feedback}

**Help › Report a problem…** says what beta means and helps you tell us what went wrong; the **Beta** label beside the name and **Report a problem** in the status bar open it too. Write what you did, what you expected and what happened, then choose **Continue on GitHub**, which opens a report with your words filled in, or **Copy** to send it another way. Your build number, browser and language go with the report, shown before they do; nothing from your worksheet is included, and nothing is sent until you send it. Reports on GitHub are public and need a free account, so please leave out confidential data. You can also write one yourself at [github.com/andres39-spec/Statlab/issues](https://github.com/andres39-spec/Statlab/issues).

StatLab is in **beta**: it works and its numbers are checked against published answers, but you may still find mistakes. Before an important decision, check the result a second way.
