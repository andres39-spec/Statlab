# StatLab — Product & Build Plan

Dec 2, 2026 · @Andres Ledezma · rewritten for Rust on 4 December 2026

## Goal and principles

StatLab is a free, open-source statistics app that runs in any browser and covers Minitab's quality toolkit. It adds a built-in project workspace for DMAIC and Shainin-style problem solving.

It is for engineers, Six Sigma belts and students who need commercial-grade analysis, held to published reference answers, without a license.

- **Free and open source:** MIT license, public GitHub repo from day one.
- **Runs in the browser, offline:** no install, no account, no server; it keeps working without internet after the first load.
- **Data stays on the PC:** nothing is uploaded. Whether a company's confidential data may be used is still up to its own rules.
- **Numbers you can trust:** no analysis ships until it reproduces published reference answers (see Validation plan).
- **Familiar to users of commercial packages:** conventional menus and the widely used default estimators, so results can be compared.
- **Teaches as it works:** every tool ships with a lesson and a worked example (see Learning center).
- **Shows its work:** every result can display Python code (NumPy and SciPy) that reproduces it, and tests check that this code gives the engine's numbers. The Rust source behind every result is public.
- **Bilingual:** English and Spanish interface from the first release.
- **Rust throughout (decided 4 December 2026):** the interface, the statistics engine and the command line are being rewritten in Rust, compiled to WebAssembly for the browser and to native programs for the command line. The aim is one small, fast codebase that runs anywhere, phones included, and a validated open-source statistics library that others can use too.

## Architecture

Everything runs in the browser tab, written in Rust: the interface and the statistics engine compile to WebAssembly, the engine runs in a web worker so the interface stays responsive, and project files stay on the user's PC. No data leaves the tab. The command line is the same Rust code compiled as a native program.

Today (4 December 2026) the app is still the TypeScript interface with a Python engine (Pyodide) in a web worker. The transition in Roadmap and effort replaces it piece by piece while statlab.cc keeps working; this is where it ends up:

| Crate (planned) | What it holds | What it replaces |
| --- | --- | --- |
| `statlab-core` | The numerics: special functions, the 13 distributions, seeded random numbers, root finding, quadrature, optimization, linear algebra on faer | `src/data/distributions.ts`, `random.ts` and the NumPy and SciPy calls |
| `statlab-engine` | Every Stat and Graph analysis: settings in, result out, in the result shapes the app already stores in project files | The Python scripts built in `src/analyses/` |
| `statlab-data` | The worksheet model, number and date formats, the formula language, the Data and Calc operations, CSV, Excel and `.statlab` files, recipes | `src/data/`, `src/files/`, `src/recipes/` |
| `statlab-report` | Chart shapes, SVG, PDF, HTML, Markdown, notebooks (the Show-code Python), ZIP, the examples and the file for AI assistants | `src/charts/`, `src/report/`, `src/examples/` |
| `statlab-web` | The interface (Leptos, confirmed by the trial on 4 December 2026) and the engine's worker | `src/app/`, `src/worksheet/`, `src/tools/`, `src/output/` and React |
| `statlab-cli` | `statlab` and `statlab mcp`, native for Windows, macOS and Linux, and as WebAssembly for `npx` | `src/node/` |
| `statlab-site` | The Learn pages, sitemap and guide, built at build time | `src/site/` and the Vite plugins |

A few pieces stay in other languages by necessity: the HTML shell and the CSS; the service worker, which browsers run only as JavaScript; Python, mpmath, SciPy and statsmodels as the referee in tests, never in the app; the Playwright end-to-end tests; the CI workflow (YAML); and the lessons and guides (Markdown).

The first load drops from tens of MB (Pyodide, NumPy and SciPy; SciPy alone is 13.4 MiB) to a few MB, and analyses start at once. The size budgets are set in R0 from measurements, and CI checks them. After the first load the service worker serves everything from the cache, as today.

## Minitab features we will match

The plan matches Minitab Statistical Software 22.6 (released 21 October 2026) area by area. Phases P0 and P1 deliver everyday SPC and capability work as v1.

Phase numbers name areas of work; Roadmap and effort gives the order they are built in, after the move to Rust (R0 to R11). The hardest math of several areas waits for P11, last. Sources: Minitab's [features list](https://minitab.com/en-us/products/minitab/features) and [22.x release notes](https://www.minitab.com/en-us/support/minitab/).

| Minitab area | What we will build | Phase |
| --- | --- | --- |
| Data and Calc | Worksheet with typed columns; paste from Excel; CSV and XLSX import and export; sort, subset, stack, recode; date/time columns; column calculator | P0 |
| Simulations and distributions | Random data, PDF, CDF and inverse CDF, random sampling | P1 |
| Resampling | Bootstrapping and randomization tests | P2 |
| Graphs: core | Histogram, dotplot, boxplot, individual value, interval, scatter, matrix, bubble, bar, pie and time series plots; probability and distribution plots; graphs update when data change | P1 |
| Graphs: advanced | Heatmap, parallel plot, correlogram, binned scatterplot, wafer plot, brushing | P10 |
| Graphs: 3D | Contour, surface and wireframe plots | P7 |
| Graph Builder | Drag-and-drop chart builder with live editing; tabulated statistics | P10 |
| Descriptive statistics | Descriptive statistics, graphical summary, normality tests (Anderson-Darling, Ryan-Joiner, Kolmogorov-Smirnov) | P1 |
| Basic tests | 1-sample Z; 1- and 2-sample t (Welch df); paired t; 1 and 2 proportions (exact, Wilson, Agresti-Coull); 1 and 2 variances; Poisson rates; correlation and covariance; outlier tests; Poisson goodness of fit | P2 |
| ANOVA | One-way ANOVA; Tukey, Fisher, Dunnett and Hsu MCB comparisons; test for equal variances; analysis of means; main effects and interaction plots | P2; Dunnett and Hsu MCB in P11 |
| ANOVA: advanced | General linear model, mixed models, MANOVA | P6 (general linear model with fixed factors); P11 (mixed models, MANOVA) |
| Tables | Tally, cross tabulation, chi-square, Fisher's exact, chi-square goodness of fit | P2 |
| Nonparametrics | Sign, Wilcoxon, Mann-Whitney, Kruskal-Wallis, Mood's median, Friedman, runs test | P2 |
| Equivalence tests | 1-sample, 2-sample, paired, 2x2 crossover | P2 |
| Power and sample size | Every test above, power curves, sample size for estimation and tolerance intervals; factorial and Plackett-Burman designs | P2, designs in P7 |
| Control charts: core | I-MR, I, MR, Xbar-R, Xbar-S, Xbar, R, S, P, NP, C, U; 8 tests for special causes; stages and historical limits | P1 |
| Control charts: advanced | I-MR-R/S, zone, Z-MR, Laney P' and U', MA, EWMA, CUSUM, T², generalized variance, MEWMA, G and T charts | P8 |
| Control charts: new in 22.6 | Shewhart charts with extended control limits, acceptance control charts | P8 |
| Capability: core | Normal capability and Capability Sixpack (Cp, Cpk, Pp, Ppk, Cpm, PPM) | P1 |
| Capability: advanced | Individual distribution ID; Box-Cox and Johnson transforms; nonnormal, nonparametric, automated, binomial, Poisson, batch and between/within capability; AIAG/VDA index names | P8; individual distribution ID, Johnson transforms and automated capability in P11 |
| Pareto, cause-and-effect, run chart | Pareto chart, fishbone diagram, run chart | P1 |
| Multi-Vari and variability charts | Multi-vari chart, variability chart | P5 |
| Tolerance intervals and acceptance sampling | Tolerance intervals; sampling plans with OC curves | P8 |
| Measurement systems | Data collection worksheets; gage R&R crossed (ANOVA and Xbar-R), nested and expanded; gage run chart; linearity and bias; Type 1; attribute gage study; attribute agreement; EMP crossed (Wheeler's method) | P3; expanded gage R&R in P11 |
| Measurement systems: VDA 5 | VDA 5 for Type 1 and gage R&R studies | P8 |
| Regression | Linear with categorical terms; stepwise (p-value, AICc, BIC); best subsets; residual plots; prediction; response optimizer; model validation | P6 |
| Regression: other models | Nonlinear, orthogonal, partial least squares, binary/ordinal/nominal logistic, Poisson | P6 (binary logistic, Poisson); P11 (the rest) |
| Design of experiments | Two-level full and fractional factorial, Plackett-Burman, definitive screening, general factorial, split-plot, response surface, mixture, D-optimal, Taguchi and user-specified designs; binary responses; botched runs; normal, half-normal and Pareto effects plots; optimizer | P7; D-optimal, definitive screening and split-plot designs in P11 |
| Reliability and survival | Distribution analysis (exact and censored data), threshold distributions, multiple failure modes, Weibayes, accelerated life testing, regression with life data, Cox regression, probit, test plans, repairable systems, warranty, stability studies | P11 |
| Time series | Trend, decomposition, moving average, exponential smoothing, Winters' method, ACF, PACF, CCF, ARIMA, augmented Dickey-Fuller, best-ARIMA forecast | P9; ARIMA, augmented Dickey-Fuller and best-ARIMA forecast in P11 |
| Multivariate | Principal components, factor, discriminant, cluster, correspondence, item analysis (Cronbach's alpha) | P9 (principal components, cluster, item analysis); P11 (factor, discriminant, correspondence) |
| Assistant | Guided MSA, capability, graphical analysis, hypothesis tests, regression, DOE and control charts, with data checks and report cards | P10 |
| Macros and customization | Recipes (shipped early) and saved scripts instead of Minitab macros; command history; preferences; a Python console is an open decision | P10 |
| Predictive Analytics module | Decision trees, random forests, gradient boosting, automated model comparison | After P11 |

Not planned: Minitab's separate server products for live data connections (Connect), server-side SPC (Real-Time SPC) and model deployment (Model Ops). The app stays offline and local by design.

## Project workspace

Yes: DMAIC, dominant-cause search and other improvement projects live in the same file as the data and analyses. Each analysis sits inside a project phase, so tollgate reviews pull from work already done.

Minitab sells this as a separate product, [Minitab Workspace](https://www.minitab.com/en-us/products/workspace/features/), with roadmaps for DMAIC, CDOV, QFD, kaizen event, PDCA and Just Do It. Workspace records results through capture forms; here the analyses themselves live in the project and rerun when data change.

| DMAIC phase | Tools in the app | Tollgate output |
| --- | --- | --- |
| Define | Project charter, SIPOC, VOC plan and summary, CTQ tree, stakeholder analysis, RACI, financial benefits, Gantt and tasks | Approved charter with a baseline metric and goal |
| Measure | Process map with swimlanes, data collection plan, MSA studies, baseline control chart and capability | Accepted measurement system and baseline capability |
| Analyze | Fishbone, 5 Whys, C&E matrix, multi-vari, dominant-cause search, hypothesis tests, regression | Root cause confirmed with data |
| Improve | DOE, Pugh matrix, solution desirability matrix, PFMEA with AIAG-VDA action priority, pilot plan, before/after test | Improvement proven against the baseline |
| Control | Control plan, control charts, Pre-Control, key-settings lock plan, standard work, handoff checklist | Stable process and owner sign-off |

Other roadmaps, each a template with its own phases and tollgates:

- **DMADV and CDOV** for new product and process designs.
- **Dominant-cause search:** define the problem output, check the measurement, converge with multi-vari, components search and paired comparisons, confirm with B vs C, set realistic tolerances, then lock in with a key-settings lock plan and Pre-Control.
- **8D** for customer complaints, D0 to D8.
- **A3, PDCA and kaizen event** for lean improvements.
- **QFD and Just do it** for design planning and quick fixes.

The tool library matches Workspace's:

- **Maps:** process map with swimlanes; value stream map with takt time and a cycle-time timeline.
- **Ideas and causes:** fishbone, mind map, CT tree, 5 Whys, C&E matrix.
- **Risk and control:** DFMEA and PFMEA (AIAG-VDA), control plan, Monte Carlo simulation.
- **Decisions:** Pugh matrix, impact vs. effort, Kano, house of quality, SWOT.
- **Lean:** line balancing, quick changeover (SMED), kanban and supermarket sizing, 5S audit, standard work combination chart.

Tools share data: the X's on a fishbone feed the C&E matrix, then the FMEA, then the control plan. One click exports the whole project as a storyboard report (PDF or HTML) with every attached analysis.

P4 builds the workspace. Tools that need later analyses (DOE, Monte Carlo) plug in as those phases land.

## Learning center

Yes: a Learn area teaches every tool with lessons and worked examples, so people study in the same app where they analyze. Each phase ships the lessons for its own tools.

| Piece | What learners get | Phase |
| --- | --- | --- |
| Lessons | A 5 to 10 minute lesson per tool: when to use it, its assumptions, how to read the output, common mistakes | Every phase, for its tools |
| Worked examples | A factory story and dataset per analysis; one click opens it, runs it and walks through the output step by step | Every phase |
| Explain-this links | Every dialog and result links to its lesson and the formula behind it | P1 |
| Practice exercises | New datasets with a question, such as "Is this process capable?"; the app checks the learner's answer | Every phase |
| Quizzes | Short knowledge checks at the end of each lesson | Every phase |
| Case-study projects | Complete DMAIC, dominant-cause and 8D projects at a fictional plant, worked in the project workspace | P4 onward |
| Simulators | Virtual processes to sample from: a machining line for SPC, a gage for MSA, a catapult for DOE | P10 |
| Learning paths | Tracks covering the topics of typical Yellow, Green and Black Belt courses (not a certification) plus SPC, MSA, DOE and dominant-cause tracks; progress saves in the browser | P10 |
| Reference | Formulas, control chart constants and a bilingual glossary | P1 |

Example: the capability lesson loads 125 shaft diameters (mm) from a CNC lathe, runs the analysis, and asks why Cpk is lower than Cp. The answer points to the off-center mean on the histogram.

Lessons live in the repo as Markdown files with small JSON exercise files, so anyone can add or translate one. All lessons and datasets are original or public domain, in English and Spanish.

## New tools Minitab doesn't have

Yes to Red X: the Red X approach becomes a dominant-cause toolkit, and it heads this list of tools Minitab lacks. Most come from Bhote's World Class Quality; the rest come from Wheeler, lean practice and the app's design.

In the app these tools carry generic names, because Red X®, Shainin® and Isoplot® are registered trademarks (see Naming and legal).

| Tool | What it does | Closest in Minitab | Phase |
| --- | --- | --- | --- |
| Concentration chart | Marks defect locations on a part image to show where they cluster | Wafer plot (wafers only) | P5 |
| Components search | Swaps parts between a best and a worst unit until the problem follows one part | None | P5 |
| Paired comparisons | Compares matched good and bad units feature by feature, with an end-count test | None | P5 |
| Product/process search | Compares process records of good and bad units to find the parameter that differs | None | P5 |
| Variables search | Isolates the dominant cause among 5 to 20 suspects by splitting the list in halves | Screening designs | P5 |
| B vs C | Confirms an improvement with 3 better and 3 current units ranked together (95% confidence when all B outrank all C) | 2-sample t | P5 |
| Tukey end-count test | Fast two-group rank test from the overlap at the ends | Mann-Whitney | P5 |
| Realistic tolerance parallelogram | Sets the cause's tolerance from a scatter plot against the output spec | Fitted line plot | P5 |
| Measurement agreement plot | Plots two readings of the same parts to compare measurement and part variation (Bhote's Isoplot method) | Gage R&R | P5 |
| Pre-Control | Green, yellow and red zones from the spec, with qualification and sampling rules | Acceptance control charts | P5 |
| Key-settings lock plan and process certification | Locks who, how, where and when for key settings; checks readiness before production | Control plan (Workspace) | P5 |
| Dominant-cause and 8D roadmaps | Project templates that walk through these tools in order | Not among Workspace's roadmaps | P4 |
| Chunky-data check | Flags measurements recorded too coarsely to show process variation (Wheeler) | None | P1 |
| Super calculator | A calculator panel beside the worksheet (Ctrl+K): probabilities and critical values, column statistics, variables and `ans`, with a history kept in the browser | Calc › Calculator (columns only) | P0 |
| OEE calculator | Availability × performance × quality, with a loss breakdown | None | P5 |
| Live analyses in projects | Analyses rerun inside the project when data change | Capture forms (Workspace) | P4 |
| Learning center | Lessons, worked examples, practice, simulators and learning paths in the same app | None in the statistics app | P1 to P10 |
| Show the code | Shows the Python behind every result and exports it as a notebook | Python integration for scripts | P1 |
| Plant-floor mode | Tablet data entry with a live chart and rule alarms | Real-Time SPC (separate product) | P10 |
| Free, offline, local | No license, install, account or internet after the first load | Paid subscription | P0 |

## Roadmap and effort

Decided on 4 December 2026: StatLab moves to Rust in full. First the transition (R0 to R11) rewrites what v1 already does, the easier and most used parts first, while statlab.cc keeps working; new features wait until it ends. Then the remaining phases are built in Rust, the everyday analyses first, and the hardest math, gathered in P11, comes last.

A session is one Claude Code run that ends in tested, reviewed work. Every phase includes the lessons and worked examples for its tools; the transition changes a lesson only where a screen looks different.

### The transition to Rust

| Phase | What moves to Rust | Sessions | Effort |
| --- | --- | --- | --- |
| R0 | Foundations: a Cargo workspace; CI with rustfmt, clippy, the tests and the WebAssembly build with size budgets; Workers Builds installing Rust before it builds (its image has none, see Deployment), proved on a Worker Preview before `main`; the Rust engine inside today's web worker, with a switch per command between Rust and Python; the differential test harness; the menus' phase labels updated to this plan | 1–2 | high |
| R1 | The numerical core: special functions, the 13 distributions to 12 significant digits (`references/distributions.json`), the seeded generator value for value, root finding, quadrature (exact d2 and d3), optimization and least squares | 2 | high; xhigh for far tails |
| R2 | Descriptive statistics, graphical summary, normality tests, and the statistics behind every Graph command | 2 | high |
| R3 | The 12 control charts with the 8 tests, stages and known values; run chart, Pareto chart, cause-and-effect diagram and chunky-data check | 2 | high |
| R4 | Capability analysis and summary with their intervals; probability plot (maximum likelihood fits, percentile intervals); distribution plot. **M1: every v1 analysis runs on Rust, and the app no longer downloads Python** | 2 | high; xhigh for the intervals |
| R5 | The worksheet model, number and date formats, the formula language (checked against NIST NumAcc), the Data and Calc operations, CSV, text, Excel and `.statlab` files, recipes versions 1 and 2 | 2 | high |
| R6 | Chart shapes, SVG, PDF, HTML, Markdown, notebooks with the Show-code Python, ZIP, the examples and the file for AI assistants | 2 | high |
| R7 | `statlab` and `statlab mcp` as native programs for Windows, macOS and Linux, and the npx package as WebAssembly with no Python download. **M2: the command line is Rust** | 1 | medium |
| R8 | The interface shell: menus, dialogs, status bar, updates, autosave, shortcuts, both languages | 2 | medium |
| R9 | The worksheet grid: virtual scrolling, editing, selection, copy and paste with Excel and Google Sheets, undo | 2–3 | high |
| R10 | Every dialog, the Output pane and result views, the super calculator, live results, File › Report, recipes and Help › Examples | 3–4 | medium |
| R11 | The Learn site and the guide built by Rust; statlab.cc switches to the Rust app; TypeScript, React and Pyodide leave the repo. **M3: StatLab is Rust** | 1–2 | medium |

That is 22 to 26 sessions; plan on 24. Two of 2026's large AI-assisted ports set how each phase is done (see Open decisions): translate first and refactor after M3, and once R1 is in, port independent commands in parallel, which may shorten R2 to R6; the re-estimate after R4 says by how much. M1 comes first because it is the biggest gain for users: a first load of a few MB instead of tens, and analyses that start at once on phones.

### After the transition

| Order | Phase | What | Sessions | Effort |
| --- | --- | --- | --- | --- |
| 1 | P2 | Basic tests, one-way ANOVA with Tukey and Fisher comparisons, tables, nonparametrics, equivalence tests, power and sample size, resampling | 9 | high |
| 2 | P3 | Measurement systems, except expanded gage R&R | 6 | high |
| 3 | P6 | Regression: linear with categorical terms, stepwise, best subsets, binary logistic and Poisson, prediction, the response optimizer; general linear model with fixed factors | 6 | high |
| 4 | P7 | Design of experiments: factorial, fractional, Plackett-Burman, general factorial, response surface, mixture and Taguchi designs, effects plots and the optimizer; 3D graphs | 7 | high |
| 5 | P8 | Advanced control charts and capability, tolerance intervals, acceptance sampling. **M4: most everyday quality work** | 7 | high |
| 6 | P4 | The project workspace | 8 | medium |
| 7 | P5 | The dominant-cause toolkit, Pre-Control, the OEE calculator | 5 | high for the tests, medium for the rest |
| 8 | P9 | Time series and multivariate methods, except those in P11 | 5 | high |
| 9 | P10 | Assistant, Graph Builder, advanced graphs, plant-floor mode, simulators, learning paths. **M5: everything but the hardest math** | 10 | medium |
| 10 | P11 | The hardest math, last: mixed models and MANOVA; expanded gage R&R; nonlinear, orthogonal, partial least squares and ordinal and nominal logistic regression; D-optimal, definitive screening and split-plot designs; Dunnett and Hsu MCB; individual distribution identification and Johnson transforms; ARIMA and the augmented Dickey-Fuller test; reliability and survival (censored data, accelerated life, Cox regression, warranty, repairable systems); factor, discriminant and correspondence analysis. **M6: the full plan** | 25 | Fable 5.2 high (Opus 5.5 xhigh without Fable) |

The predictive analytics module comes after P11.

| Milestone | Reached after | Sessions from the start of R0 | Weeks at 3 sessions a week |
| --- | --- | --- | --- |
| M1: no Python in the app | R4 | about 10 | 3–4 |
| M2: Rust command line | R7 | about 15 | 5 |
| M3: StatLab is Rust | R11 | about 24 | 8 |
| M4: most everyday quality work | P8 | about 59 | 20 |
| M5: everything but the hardest math | P10 | about 87 | 29 |
| M6: the full plan | P11 | about 112 | 37 |

Compared with staying on Python (about 69 sessions left), the move costs about 43 more: 24 for the transition and about 19 for writing in Rust the numerics that SciPy and statsmodels would have given. These estimates are less certain than the old ones; re-estimate after R4, with the first measured Rust sessions, and again at M3.

Before the move: v1 (P0 and P1) shipped in its 13 planned sessions, with extra builds alongside for the super calculator, reports, plain-language readings, interactive demos, a legal review, recipes, the file for AI assistants, Help › Examples, the command line, the MCP server and the Claude Code plugin (re-estimated 3 December 2026).

## Validation plan

Every analysis ships only after automated tests reproduce reference answers, and the suite runs on every code change. A phase passes its gate when every test passes. You test the whole app once it is finished (decided 3 December 2026), so gates no longer wait for a demo approval; the reference tests still block anything that fails.

- **Certified data:** NIST's [Statistical Reference Datasets](https://www.nist.gov/itl/sed/statistical-reference-datasets-strd) give certified values for univariate statistics, ANOVA, and linear and nonlinear regression. Target: at least 6 matching significant digits on the lower- and average-difficulty sets.
- **Textbook examples:** worked examples from Wheeler's Understanding Statistical Process Control, Pyzdek and Keller's Six Sigma Handbook and Bhote's World Class Quality become test cases, cited by page. Capability reproduces Montgomery's piston rings as Minitab's help prints them and the e-Handbook's capability example (`scripts/references/capability.py`). The chunky-data check reproduces Wheeler's rheostat knobs and his Figure 9 from "What is Chunky Data?" (Quality Digest manuscript 235), and the run chart follows the runs formulas of Minitab's help (`scripts/references/qualityTools.py`). The probability plot reproduces Lawless's Weibull fit of Lieblein and Zelen's ball bearings (Statistical Models and Methods for Lifetime Data, 2nd ed., section 5.2), with the percentiles' intervals from the smallest-extreme-value covariance (`scripts/references/probabilityPlot.py`). The interval plot's pooled standard deviation reproduces NIST StRD's certified SiRstv and AtmWtAg one-way ANOVA values and Montgomery's plasma etch intervals (Design and Analysis of Experiments, 8th ed., Example 3.1), and the scatterplot's least-squares line NIST's certified Norris fit (`scripts/references/graphStatistics.py`). The Learn page of control chart constants is drawn from the engine's exact d2, d3 and c4 and checked against the published table (Montgomery, Introduction to Statistical Quality Control, Appendix VI, and the e-Handbook's section 6.3.2) in `src/site/reference.test.ts`. The bar and pie charts reproduce Freedman, Pisani and Purves's Berkeley admissions table (Statistics, 4th ed., ch. 2 §4) and Montgomery's etch-rate totals and averages (Table 3.1), worked out with exact fractions (`scripts/references/categoryGraphs.py`).
- **Published studies:** SAS documents Wheeler's EMP wafer study with its full data ([SAS example](https://support.sas.com/documentation/cdl/en/qcug/66857/HTML/default/qcug_grr_sect010.htm)), a ready test for P3.
- **Widely used defaults:** within-subgroup sigma from Rbar on Xbar-R and R charts, Sbar on Xbar-S and S charts (Minitab's Stat menu; its Assistant uses the pooled standard deviation on every Xbar chart), and the pooled standard deviation on the Xbar chart alone, where Minitab's help does not say, and an average moving range of length 2 for I-MR ([Minitab white paper](https://support.minitab.com/en-us/minitab/19/media/pdfs/translate/Assistant_Variables_Control_Charts.pdf)). Every dialog lets the user choose the estimator. Using the same estimators lets our Cpk be compared with other packages' on the same data.
- **Cross-checks:** random datasets run through R's qcc package and statsmodels to catch silent errors. In P11, statsmodels and R's packages for mixed models, survival and time series (pinned versions, in CI only) check the hardest methods.
- **Differential tests during the transition:** a Rust command replaces its Python version only when it passes every reference test the Python version passes and agrees with the Python engine, on the reference datasets and on seeded random ones, to 12 significant digits (or a tolerance written in the test, with its reason). The `references/*.json` files and `scripts/references/*.py` stay the source of truth, and the Rust tests read the same files.
- **Python as the referee:** after the transition, CI still runs mpmath, SciPy and statsmodels (pinned) to make reference values and to check that every result's Show-code Python reproduces the Rust engine's numbers.
- **Automation:** each analysis keeps its input CSV files and expected results in the repo. GitHub Actions runs the suite (cargo, and npm until M3) on every push and blocks a merge on any mismatch.

## Building it with Claude

Yes, Opus 5.5 can build all of it, in Rust too. Use high effort for the numerics, the statistics engines and the worksheet grid, and medium for interface work. Bring in Fable 5.2 for the hardest math (P11) and to review each phase's tests.

|  | Opus 5.5 | Fable 5.2 |
| --- | --- | --- |
| Role in this project | Main builder for every phase | Specialist for the hardest math; reviewer at each gate |
| API price per million tokens, input / output | $4 / $20 | $8 / $40 |
| FrontierSWE v2 coding score | 62.3% | 69.9% |
| Claude Code command | /model opus | /model fable |
| Minimum Claude Code version | v2.1.280 | v2.1.321 |

Fable 5.2 is Anthropic's most capable model for technical work, and it costs 2× Opus 5.5 per token. For this app it means fewer retries on hard algorithms, not a different product: the phases and tests stay the same. Both models default to medium effort in Claude Code.

| Work | Model | Effort |
| --- | --- | --- |
| Rust foundations, numerics and engine ports (R0 to R6) | Opus 5.5 | high |
| Far-tail precision of special functions; intervals from maximum likelihood fits | Opus 5.5 | xhigh, or Fable 5.2 at high |
| Command line, interface shell, dialogs and views (R7, R8, R10, R11) | Opus 5.5 | medium |
| Worksheet grid (R9) | Opus 5.5 | high |
| New statistics engines and their tests (P2 to P10) | Opus 5.5 | high |
| Interface, layout, lessons and translations | Opus 5.5 | medium |
| Long unattended runs, over 30 minutes | Opus 5.5 | xhigh |
| The hardest math (P11): mixed models, DOE generators, censored-data fitting and the rest | Fable 5.2 | high (Opus 5.5 at xhigh when Fable is unavailable) |
| Review of each phase's and milestone's tests and math | Fable 5.2 | high, as a fresh reviewer (Opus 5.5 at xhigh when Fable is unavailable) |

Claude applies this table itself (decided 4 December 2026). The session starts at high; within it, Claude hands a piece of work to a subagent or a separate cloud session with the model and effort the table gives, and does so for P11's hardest math and for every review, without asking first. When Fable 5.2 is unavailable it uses Opus 5.5 at xhigh and says so.

Anthropic's rule of thumb: raise effort when Claude skips steps such as running tests, and switch to a bigger model when the problem is genuinely hard.

Each build session runs the same way:

1. Start Claude Code in the repo with `claude --model opus`, then type `/effort high`.
2. Claude writes the reference tests first, then the code, then runs the full suite (cargo, and npm until M3).
3. Claude merges to `main` through a pull request every three builds, or at a major build or milestone, once CI is green; Cloudflare deploys `main` to statlab.cc. You test the whole app when it is finished.
4. At each gate and milestone, a fresh reviewer (Fable 5.2 when credits are available, otherwise Opus 5.5 at xhigh) checks the tests and the math.

Sources: [Fable 5.2](https://anthropic.com/claude/fable), [Opus 5.5](https://platform.claude.com/docs/en/models/opus-5-5), [effort levels](https://platform.claude.com/docs/en/build-with-claude/effort), [Claude Code model settings](https://code.claude.com/docs/en/model-config), [choosing model vs effort](https://www.claude.com/blog/claude-model-and-effort-level-in-claude-code).

## Naming and legal

Give the app and its tools original names: the statistical methods are free to implement, but several names are trademarks. This is general information, not legal advice.

- **Minitab® and Process Capability Sixpack™** belong to Minitab, LLC. Keep them out of the app name and UI; ours is a "capability summary".
- **RED X®** is a live US registration (no. 3707402) held by Shainin II LLC ([record](https://markinton.com/trademark/red-x-77407209)). SHAININ® and ISOPLOT® are registered too ([portfolio](https://trademarkdir.com/owner/red-x-technologies-inc)). The UI says "dominant-cause search" and "measurement agreement plot".
- **CART®, TreeNet®, MARS® and Random Forests®** appear as trademarks on Minitab's features page. Use "decision tree", "gradient boosting", "adaptive regression splines" and "random forest".
- **No copying:** Minitab's help text, sample data, icons and screen layouts stay out. Same methods, our own words and design.
- **Book examples** serve as test references cited by page; the app ships only original or public-domain lessons and data.
- **More names to avoid**, also rejected by `menus.test.ts` and `content.test.ts`: GREEN Y®, Rolling Top 5, Shainin System, Gemba Kaizen, Blitz QFD and Global 8D. KAIZEN® is registered for software (Kaizen Institute), so write "kaizen" only in lowercase, as a description. POSITROL® is registered by unrelated companies, so the UI says "key-settings lock plan" and articles may credit the Positrol method to Bhote. Learning paths say they cover a typical course's topics and are not a certification.
- **Standards' tables are copyrighted:** don't ship the AIAG-VDA FMEA action priority tables, VDA 5 or ISO 2859 tables verbatim. Write original criteria, let users load their own licensed tables, or use public-domain sources (MIL-STD-105E, MIL-STD-414) and OC formulas.
- **Notices the site carries:** open-source licenses at /licenses/ (`public/licenses/`, plus Vite's `licenses/third-party.txt`; `licenses.test.ts` checks they match the engine's versions), and no-warranty, trademark and privacy wording in the guide's About and Privacy sections and the Learn footer. Never write "NIST-certified" or imply that NIST or any standards body endorses StatLab.

| Library | Role | License |
| --- | --- | --- |
| Pyodide | Python in the browser and in Node; leaves the app at M1 and the repo at M3 | MPL-2.0 |
| NumPy, SciPy, pandas, statsmodels | Statistics today; after the transition, only the referee in tests | BSD-3-Clause |
| React | Interface until M3 | MIT |
| TanStack Virtual (with our own grid) | Worksheet grid until M3 | MIT |
| read-excel-file, write-excel-file | Excel import and export until R5 | MIT |
| Sora (via Fontsource) | Wordmark font, bundled | OFL-1.1 |
| marked | Markdown for the user guide and lessons until R11 | MIT |

Planned Rust libraries, each checked for a permissive license before it is added: faer (linear algebra), wasm-bindgen and web-sys (the browser), Leptos 0.8 (the interface, confirmed by the trial on 4 December 2026), calamine and rust_xlsxwriter (Excel), pulldown-cmark (Markdown), serde and serde_json (files and results). The special functions and distributions are our own code, ported from the tested TypeScript and Python.

All are permissive, so the app itself can be MIT. AGPL-3.0, jamovi's choice, would instead require anyone who runs a modified copy as a website to share its source with its users.

## Open decisions

Most choices are settled; the open ones are at the end. The move to Rust (4 December 2026) replaces some earlier choices, which stay below as history and are marked.

Decided on 2 December 2026:

- **Name:** StatLab at statlab.cc, branded as StatLab SPC to stand apart from the TU Eindhoven and FU Berlin teaching tools and StatLab Medical Products.
- **License:** MIT.
- **Interface:** React (replaced by Rust on 4 December 2026).
- **Learning center:** built fresh, not reused from PyQuest.
- **v1 scope:** P0 + P1 (worksheet, core graphs, SPC, capability and the learning center shell).

Also decided: special-cause rules follow Minitab's defaults (Test 2 = 9 points in a row on one side).

Hosting, decided on 2 December 2026: Cloudflare Workers (static assets, deployed by Workers Builds) at statlab.cc instead of GitHub Pages. GitHub Actions only runs the checks.

Libraries, decided on 2 December 2026 (P0, session 2):

- **Worksheet grid:** our own grid on TanStack Virtual instead of Glide Data Grid. Glide supports React 19 only in a 2025 alpha (no stable release since February 2024), and its canvas rendering is not readable by screen readers.
- **Excel files:** read-excel-file and write-excel-file (.xlsx) instead of SheetJS. The npm copy of SheetJS is outdated with known security advisories, and current versions are published only on SheetJS's own CDN. Legacy .xls files are not supported.

Charts and testing, decided on 3 December 2026 (P1, session 6):

- **Charts:** our own SVG charts (`src/charts/`) instead of Plotly.js. Python computes the numbers and TypeScript draws them as shapes, which become SVG on screen and in files and vector graphics in the PDF report, so every output shows the same picture. Plotly.js is a download of about 3.5 MB, and its graphs cannot go into our PDF writer as vectors. Interactive features such as brushing (P10) get built on the same shapes.
- **SciPy** joins NumPy in the engine (normal quantiles, distributions, special functions). Its 14 MB wheel loads the first time an analysis needs it, not with the app.
- **Testing:** build straight through; you test the whole app at the end instead of approving a demo at each gate.

Recipes, the AI file and a command line, decided on 3 December 2026:

- **Finish v1 first** (P1, sessions 10 to 13), then three extra builds before P2.
- **Recipes** (one build): a short, documented list of StatLab commands with their settings, by column name, that StatLab runs on the current worksheet (File › Run recipe) and can save from the output log to rerun on new data. It brings forward P10's saved scripts and command history.
- **StatLab for AI assistants** (same build): a downloadable Markdown file, generated from the menus, with every command, its options, the recipe format, when to use each tool and the user's column names (summary statistics only if the user chooses). The user gives it to an AI with a question, and the AI answers with a recipe; the data never has to leave the computer, and every number still comes from StatLab's validated code.
- **Command line** (one or two builds): `npx` runs a recipe on a CSV file and writes the report, reusing the app's code with Pyodide in Node, as the tests already do.

Rust, decided on 4 December 2026:

- **Rust in full:** the interface, the engine, the command line and the site's generator move to Rust (see Architecture); TypeScript, React and Pyodide leave the repo at M3.
- **Transition first, features after:** R0 to R11 come before P2, with no new features meanwhile, only fixes. statlab.cc keeps working throughout, since commands switch from Python to Rust one at a time.
- **Nothing breaks for users:** `.statlab` files (versions 1 and 2), recipes (versions 1 and 2), the results stored in projects, autosaved work, URLs, the command line's arguments and exit codes, and the MCP tools all stay compatible.
- **Show the code:** results show Python (NumPy and SciPy) that reproduces them, checked by tests, instead of the code that produced them; the Rust source is public.
- **Interface framework:** Leptos, confirmed on 4 December 2026 by a trial in Chromium (Leptos 0.8, client-side rendering): a 100,000-row grid with 8 columns and a Sort dialog came to 67 KB gzipped (61 KB of WebAssembly after wasm-opt, 6 KB of JavaScript), against about 500 kB for today's main bundle; it mounted in under 0.2 s, kept about 200 cells in the page, worked from the keyboard alone (arrows, Page Up and Down, Ctrl+Home and End, editing, Escape, focus back to the opener) and exposed the right grid, row, header, cell and dialog roles in the accessibility tree. Left for R9: scrolling redraws every visible row (a frame took up to 72 ms), so key the rows; give an edit box focus when it appears (`autofocus` does nothing on inserted elements); and a pass with a real screen reader (NVDA or VoiceOver), which a cloud session can't run. Dioxus is no longer needed.
- **Our own numerics:** the special functions and distributions are ported from our tested code rather than taken from statrs, whose generic inverse CDF its own documentation says may be ill-behaved; faer does the linear algebra.
- **Build order:** after the transition, the everyday analyses (P2, P3, P6, P7, P8) come before the workspace and the remaining areas; the hardest math is gathered in P11, last.
- **Effort and delegation:** Claude follows the table in Building it with Claude by itself, handing work to Fable 5.2 or a fresh reviewer where it says.
- **Lessons from other ports:** GitHub moved Copilot's agent runtime from TypeScript to Rust (over 800,000 lines) one component per pull request, with the remaining TypeScript calling the new Rust through a thin wrapper, as our per-command switch does ([GitHub Blog](https://github.blog/ai-and-ml/migrating-the-github-copilot-runtime-to-rust-using-copilot/)). Bun ported 535,496 lines of Zig to Rust with Claude agents working in parallel, first as a faithful file-by-file translation, refactored only after the release, and held to its existing test suite ([Bun blog](https://bun.com/blog/bun-in-rust.md)). StatLab is about 40,000 lines of code and 15,000 of tests, so we take both: translate first, and port in parallel where commands are independent. The difference is the Python engine: SciPy has no Rust equivalent, so R1 to R4 write new numerics against the reference tests rather than translate.
- **The command line ships two ways:** native programs attached to GitHub releases (built by a release workflow, R7) and the npx package from statlab.cc as WebAssembly, so the Claude Code plugin keeps working.

Still open:

- [ ] Sessions per week, which sets the calendar (3 sessions a week puts M3, StatLab in Rust, at about 8 weeks).
- [ ] Publishing the Rust statistics library on crates.io: its name and when (M1 at the earliest, with your go-ahead).
- [ ] A Python console in P10: drop it, since recipes cover saved scripts, or offer it as an optional download.
- [ ] Create the public GitHub repo (in progress) and build in Claude Code.

Names ruled out on 2 December 2026: Microtab is an existing cross-tabulation package ([review](https://www.quirks.com/articles/software-review-microtab-data-editing-and-cleaning-workhorse-gets-an-update), [USPTO filing](https://trademarks.justia.com/742/07/microtab-74207595.html)) and reads as a play on Minitab. QualityQuest is listed as quality-management software ([Capterra](https://www.capterra.it/alternatives/136111/compliancequest)), and SigmaQuest was a quality-data software company ([record](https://markinton.com/trademark/sigmaquest-78250266)). Check any finalist with USPTO and Mexico's IMPI before launch.

## Development

The sections above say what to build; this one says how the code is organized and checked. Until M3 the repo holds both today's TypeScript app and the Rust crates that replace it.

### Commands

Node 22 (see `.nvmrc`), npm.

| Command | What it does |
| --- | --- |
| `npm run dev` | Dev server at http://localhost:5173 |
| `npm test` | Run the Vitest suite once (`npm run test:watch` keeps watching) |
| `npm run typecheck` | TypeScript in strict mode |
| `npm run lint` | oxlint; any warning fails |
| `npm run build` | Typecheck, then production build into `dist/`: the app, its service worker and the Learn pages |
| `npm run engine` | Copy the Python engine (Pyodide) into `public/pyodide/`; `dev`, `test` and `build` run it first |
| `npm run cli:smoke` | Install the command line from `dist/cli/statlab-<version>.tgz` (after `build`; it must match `dist/cli/statlab.tgz` byte for byte) into a new folder, as npm does from statlab.cc, and run it, including `statlab mcp` driven by the official MCP client |
| `npx wrangler dev` | Serve `dist/` the way Cloudflare does (routing, `_headers`) |
| `cargo test --workspace` | The Rust tests (from R0) |
| `cargo clippy --workspace --all-targets -- -D warnings` | Rust lint; any warning fails (from R0) |
| `cargo fmt --all --check` | Rust formatting (from R0) |

Run typecheck, lint, test and build before every commit, and from R0 also cargo's fmt, clippy and test. CI (`.github/workflows/ci.yml`) runs the same on every push and pull request, then the command line's smoke test; don't merge red CI. The cloud environment has Rust 1.97, and its setup script adds the WebAssembly target (`wasm32-unknown-unknown`) and wasm-bindgen-cli 0.2.130 (rustup needs `RUSTUP_USE_CURL=1` behind the session's proxy). R0 pins the toolchain in `rust-toolchain.toml` and the `wasm-bindgen` crate at exactly the CLI's version, since the two must match; wasm-opt comes from npm's `binaryen` package (`npx -p binaryen wasm-opt -Oz`, run after wasm-bindgen rather than stripping in Cargo, which loses the target-features section wasm-bindgen reads).

### Deployment

The site is a Cloudflare Worker named `statlab` that serves `dist/` as static assets, with no Worker code. Workers Builds is connected to this repo: it runs `npm run build`, then deploys `main` to statlab.cc (`npx wrangler deploy`) and gives every other branch a Worker Preview (`npx wrangler preview`) with a stable URL on workers.dev, posted on the branch's pull request and linked from the commit's check in GitHub. This needs the one-time switch to Worker Previews in the dashboard (Settings › Builds) and Preview builds turned on there. The build also writes the examples (`/examples/`), the files for AI assistants (`/ai/statlab-for-ai-assistants.md` and `/ai/statlab-para-asistentes-de-ia.md`, for an empty worksheet) and the command line's package, twice: at this version's address (`/cli/statlab-<version>.tgz`, which every `npx` command names, since npx keeps the copy it first downloads from an address) and at `/cli/statlab.tgz`, always the newest, for `npm install -g`; so all of them come from the deployed commit. It ends by checking `dist/` against Cloudflare's free plan (20,000 files, 25 MiB a file): over 15,000 files or a file over 20 MiB fails the build, above 80% of either (12,000 files, a 16 MiB file) it warns, and its last line says how close the site is (`scripts/vite/limits.ts`, with the rules in `src/site/assetLimits.ts`). On GitHub Actions the check also writes its warnings and failures as annotations (on the run's page and the pull request's checks) and a "Site size on Cloudflare's free plan" section in the run's summary. A failed build shows as a red check on the commit and its pull request, GitHub emails the account that pushed when CI fails, and Workers Builds keeps the last good deploy live. `wrangler.jsonc` configures the Worker (unknown paths get `404.html` with a 404 status; `preview_urls` keeps the workers.dev Preview URLs on); response headers live in `public/_headers`. There is no deploy workflow in GitHub Actions, and GitHub Pages stays off. From R0, `npm run build` also compiles the Rust code to WebAssembly. Workers Builds' image (Ubuntu 24.04, x86_64) has Node, Python, Go, Ruby and Bun but no Rust (checked 4 December 2026), so when `WORKERS_CI` is set the build first installs rustup with the toolchain in `rust-toolchain.toml`, the wasm32 target and wasm-bindgen-cli at the crate's version (its release binary is quicker than `cargo install`). Nothing is cached between builds, so each one compiles from scratch: a few minutes on the free plan's 2 vCPUs, inside its 20-minute limit and 3,000 build minutes a month. R0 proves it on the branch's Worker Preview before anything reaches `main`. If it can't be made to work, the fallback is to build in GitHub Actions and deploy with wrangler and an API token kept as a GitHub secret, which reverses the no-deploy-workflow decision and needs your go-ahead. From R7, a release workflow in GitHub Actions builds the native command line for GitHub releases; it deploys nothing.

### Code layout

This is today's TypeScript app, which the transition replaces. Each Rust crate (see Architecture) gets its entry here when it lands, and an entry leaves when its TypeScript is removed.

- `src/app/`: the shell (`App.tsx`, `MenuBar.tsx`, `OutputPane.tsx`, `Dialog.tsx` on the native `<dialog>`, `shortcuts.ts`), `learnLinks.ts` and `formulaLinks.ts` (each tool's Learn article and its section of the formulas page; the second loads only with dialogs and results), and `useLiveResults.ts`, which compares each result's data fingerprint with the worksheet after every pause in editing and runs changed results again in place (or offers Update when Auto-update is off).
- `src/app/menus.ts`: the menus as data. An unbuilt command names the phase that delivers it, from the feature table above; a working command has no phase, is listed in `COMMANDS`, and gets its handler in `App.tsx` (a test keeps the two in step). Building a tool means wiring up its entry, not editing the menu component.
- `src/data/`: the worksheet model in plain TypeScript (no React): typed columns, parsing and formatting by the browser locale's number and date conventions, clipboard text, undo history, storage format and autosave. Also the Calc › Calculator formula language (`formula.ts`, a parser and vector evaluator with no `eval`, plus `calculate` with variables for the super calculator), its probability functions (`distributions.ts`, checked against `references/distributions.json`, which `scripts/references/distributions.py` generates with mpmath and SciPy), the 13 distributions that Calc › Probability distributions, Calc › Random data and Graph › Distribution plot offer, with their parameters and samplers (`distributionCatalog.ts`; the ids alone in `distributionIds.ts`, so result checks stay light), seeded random numbers (`random.ts`, xoshiro128**, the same values from the same seed in every browser) and the Data and Calc operations (`operations.ts`), each a pure function from worksheet to worksheet so it is one undo step. Cells show numbers with `displayNumber` (12 significant digits); editing, copying and export use `formatNumber` (15).
- `src/worksheet/`: the worksheet grid (`WorksheetGrid.tsx`), its pane, and `useWorksheet` (undo/redo and autosave to IndexedDB, with a localStorage backup as the page closes).
- `src/tools/`: the Data and Calc dialogs, loaded on first use through `ToolHost.tsx`. Shared pieces are in `ToolDialog.tsx` (form, fields, column pickers, and the footer's links to the tool's Learn article and formulas, which `ToolHost` and `AnalysisHost` provide through `dialogHelp.ts`) and `columns.ts`; `DataTools.tsx` and `CalculatorTool.tsx` hold the dialogs, and `DistributionTools.tsx` holds Calc › Random data and Probability distributions (their arithmetic in `probability.ts`; the distribution and parameter fields, shared with Graph › Distribution plot, in `DistributionFields.tsx` and `distributionState.ts`). A dialog builds a change and a log line; `App.tsx` applies it as one undo step and logs it. The super calculator panel (`SuperCalculator.tsx`, with its history and variables in `calcPad.ts`) loads on first use too and never changes the worksheet.
- `src/files/`: import, export and project files. Format detection (`detect.ts`), CSV, Excel (read/write-excel-file, loaded on first use), the `.statlab` format (`project.ts`, version 2: worksheet, output, project details and report settings; version 1 files still open), opening and saving on the user's computer (`fileAccess.ts`; File › Open project… also takes a recipe, which `recipeFile.ts` recognizes, and hands it to Run recipe), the import dialog, the Project details and "save your changes?" dialogs, and `useProject` behind the File menu (including Download a copy to share, and `startProject`, which starts a project from a recipe's data after the "save your changes?" prompt).
- `src/output/`: the Output pane's log as data. `entries.ts` defines the entries (analyses, notes, messages; a message marked `transient` and planned-tool notices are not saved) and reads them back from a file entry by entry, since a shared file may come from anyone; `useOutput` keeps the log, the project details and the report settings, autosaves them next to the worksheet (`session.ts`) and handles remove and Undo; `author.ts` is the user's name, which signs new results and notes.
- `src/guide/`: the user guide, `guide.en.md` and `guide.es.md`, shown from the Help menu.
- `src/engine/`: the Python engine. Pyodide runs in a module web worker (`engine.worker.ts`); `engine.ts` starts it on first use, runs scripts one at a time and starts a new worker after a failure; `run.ts` runs a script in a fresh namespace and returns its `result` as JSON. `pyodide.json` pins the version and packages. `scripts/pyodide/prepare.mjs` (`npm run engine`) copies Pyodide from `node_modules` and downloads the package wheels (checked against the lock file's sha256, cached in `node_modules/.cache`) into `public/pyodide/<version>/`, which git ignores; the site serves them itself.
- `src/analyses/`: the Stat and Graph menu analyses. Each one builds a Python script with the data written into it (what Show code shows) and checks the script's result (`descriptive.ts`, `graphicalSummary.ts`, `normality.ts`, `graphs.ts` for the Graph menu's histogram, boxplot, individual value and time series plots, with the group split done in TypeScript and the result types and checks in `graphsResult.ts`, `probabilityPlot.ts` and `distributionPlot.ts` for Graph › Probability plot and Distribution plot, with theirs in `distributionResult.ts`, `spreadGraphs.ts` for Graph › Dotplot and Interval plot and `relationGraphs.ts` for Graph › Scatterplot, Matrix plot and Bubble plot, with theirs in `spreadGraphsResult.ts` and `relationGraphsResult.ts`, `categoryGraphs.ts` for Graph › Bar chart and Pie chart, with theirs in `categoryGraphsResult.ts`, and `controlCharts.ts` for the 12 Stat › Control Charts commands, which assembles only the Python each chart needs from `controlPython.ts` after `controlData.ts` splits the worksheet into subgroups, sizes and stages; `capability.ts` for Stat › Quality Tools › Capability analysis › Normal and Capability summary, with its Python in `capabilityPython.ts`, which reuses the control chart code for the summary's charts, and its result types and project-file check in `capabilityResult.ts`; `runChart.ts`, `pareto.ts`, `causeEffect.ts` and `chunky.ts` for the rest of Stat › Quality Tools, with their result types and checks in `qualityResult.ts`; shared Python in `pythonParts.ts`), with a dialog loaded through `AnalysisHost.tsx` (`GraphDialogs.tsx` for the graphs, `DistributionGraphDialogs.tsx` for the probability and distribution plots, `RelationGraphDialogs.tsx` for the scatterplot, matrix plot and bubble plot (the dotplot and interval plot are in `GraphDialogs.tsx`), `CategoryGraphDialogs.tsx` for the bar and pie charts, one `ControlChartDialog` in `ControlChartDialogs.tsx` for every control chart, one `CapabilityDialog` in `CapabilityDialogs.tsx` for both capability commands, and `QualityToolDialogs.tsx` for the run chart, Pareto chart, cause-and-effect diagram and chunky-data check; `dialogColumns.ts` picks the columns a dialog starts with and counts a group column's groups). Dialogs fill in a settings object and run it through `commands.ts`, which holds every analysis as a command: the shape of its settings (`shape.ts`: checked field by field when read from a file, with columns by name, every problem named by its path), the checks its dialog makes (`valid`, so a recipe can't ask for what a dialog would refuse) and its script builder. A result keeps its settings and a fingerprint of the columns it read (`source.ts`, small enough for the main bundle), so it can run again when its data change, and recipes can reuse them. `types.ts` lists the analyses. A view (`view.ts`: `xxxView(result, regional, lang)` in `descriptiveView.ts`, `graphicalSummaryView.ts`, `normalityView.ts`, `graphsView.ts`, `probabilityPlotView.ts`, `distributionPlotView.ts`, `spreadGraphsView.ts`, `relationGraphsView.ts`, `categoryGraphsView.ts`, `controlChartView.ts`, `capabilityView.ts`, `runChartView.ts`, `paretoView.ts`, `causeEffectView.ts`, `chunkyView.ts`) turns a result into tables, graphs, plain-language sentences and a glossary, which `AnalysisOutput.tsx` shows with the Learn link and Show code (the tables and graphs themselves in `ResultBody.tsx`, loaded with the first result), and the report reuses. `explain.ts` holds the descriptive statistics' sentences, each an `{ en, es }` pair. Reference values come from `scripts/references/*.py` (mpmath and SciPy) as `references/*.json`.
- `src/charts/`: charts as lists of shapes (`shapes.ts`) that become SVG on screen and in files and vector graphics in PDF reports, so every output draws the same picture; a palette of CSS variables on screen, fixed colors in files. `axes.ts` lays out a frame with nice ticks; `histogram.ts` (bars, normal curve, horizontal box, interval panel), `groups.ts` (vertical boxplots, individual value plots and interval plots, with equal values set side by side), `dotplot.ts` (stacked dots in rows on one scale), `scatter.ts` (points with group colors and symbols, least-squares or connecting lines, and bubbles with a size key), `matrixPlot.ts` (a grid of scatterplots sharing scales by row and column), `timeSeries.ts`, `probabilityPlot.ts` (normal or Weibull probability scale, log x, fitted line and confidence band), `distributionPlot.ts` (curves or bars of up to four distributions, shaded areas and cut lines), `summaryPlot.ts`, `controlChart.ts` (stacked panels with stepped limits, stage separators and failing points labelled with their tests, plus optional subgroup values and level lines, which the run chart and the chunky-data check use), `capability.ts` (the capability histogram against the specification, the capability plot and the latest subgroups), `pareto.ts` (bars with the cumulative percent on a right-hand axis), `barChart.ts` (single, clustered or stacked bars from zero, with a key), `pieChart.ts` (slices from 12 o'clock clockwise, labels spread apart beside them) and `fishbone.ts` (the cause-and-effect diagram) draw on it; categories take their colors from `CATEGORY_FILLS` in `shapes.ts`, 7 in a fixed order, never cycled (more go into Other or are refused); `geometry.ts` clips lines and paths. `*.python.test.ts` files run the real scripts in Pyodide under Node, against reference data in `references/` (NIST StRD, the NIST/SEMATECH e-Handbook's control chart examples, `capability.json` from `scripts/references/capability.py`, `quality-tools.json` from `scripts/references/qualityTools.py`, `probability-plot.json` from `scripts/references/probabilityPlot.py`, `graph-statistics.json` from `scripts/references/graphStatistics.py` and `category-graphs.json` from `scripts/references/categoryGraphs.py`).
- `src/report/`: File › Report. `document.ts` turns the project into the items the dialog ticks (choices saved with the project as `ReportSettings`, `settings.ts`) and a list of blocks; `html.ts`, `markdown.ts` and `pdf.ts` lay the blocks out (the PDF is written directly on the standard fonts, with widths in `fontMetrics.ts`, so nothing is embedded or uploaded); `notebook.ts` writes the results' code as a Jupyter notebook (nbformat 4.5), for one result from Show code or the whole project; `bundle.ts` and `zip.ts` make the ZIP; `ReportDialog.tsx`, loaded on first use, previews the report in a sandboxed frame and offers every download.
- `src/recipes/`: File › Run recipe and Save recipe, and Help › StatLab for AI assistants, loaded on first use (`RecipeDialogs.tsx`, through `RecipeHost`). `recipe.ts` reads a recipe (`{ "format": "statlab-recipe", "version": 2, "name", "description", "data", "steps": [{ "command", "settings" } or { "note" }] }`; version 1 files, without data, description or notes, still run; leniently: the first JSON block of an assistant's answer will do), checks each step against the worksheet with its command's shape and `valid` rules, naming every problem, and writes one from results (each with every setting it ran with, so it remakes the same result); `recipeData.ts` reads the data a recipe brings (`{ "columns": [{ "name", "type", "values" }] }`, exactly, with every problem named by column and row) and `prepareRecipe` checks the steps against those data or the worksheet; `defaults.ts` fills in what a step leaves out with the values its dialog starts with; `docs.ts` holds a note per setting and each command's rules in words. `aiFile.ts` writes the Markdown file for AI assistants by filling a template per language (`aiGuide.en.md`, `aiGuide.es.md`: `<!-- if flag -->` blocks for a chat assistant or an MCP app and for a worksheet with or without columns, `{{placeholders}}`; `fillTemplate` refuses unknown ones): it sets the assistant to interview the person, take their data and write the whole project (data, details, notes and analyses) as one recipe, with a worked example (`aiExample.ts`, checked to run as it stands), the questions each command answers, and every command, setting, default and rule from the command shapes, the notes and the Learn summaries, plus the worksheet's column names and types (summary statistics only if the user ticks them). `aiProject.app.test.tsx` opens such a project in the app and starts it.
- `src/sw/`: the service worker (`sw.ts`, with its own `tsconfig.sw.json`) and its tested routing and precache rules; `scripts/vite/serviceWorker.ts` builds it into `dist/sw.js`. `src/app/serviceWorker.ts` registers it (production only), looks for new versions as the app opens, whenever it comes back into view (a phone resumes Home Screen apps rather than reopening them) and when the status bar's Check for updates is clicked, and offers them there; a new version already waiting when the app opens takes over at once if no other app window is open (`mayTakeOver` in `routes.ts`).
- `src/examples/`: Help › Examples, three finished projects that together use every working Stat and Graph command. An example (`example.ts`) is its columns, named in each language, and its story: notes and analysis steps in order, with the numbers the notes take from the story rather than a result as `givens`; `data.ts` holds the data as fixed values, `notes.ts` the notes, and `shaftDiameters.ts`, `moldingDefects.ts` and `resinStrength.ts` the three examples. `build.ts` runs one in a language (checking each step as a recipe step, through `runSteps.ts` in `src/recipes/`) into a project and its report; `ExamplesDialog.tsx`, loaded on first use, offers each one to open, with its report as a PDF and a web page. Its words are in `recipeStrings.ts`.
- `src/node/`: code that runs in Node, with its own `tsconfig.cli.json`: the Python engine without a browser (`engine.ts`: Pyodide from `node_modules`, its packages from a folder checked by sha256, downloaded there from Pyodide's release on jsDelivr when missing), the command line and the examples' published files. The command line is `cli.ts` (`runCli(argv, io)`: `run` and `check` with a recipe and a data file, which a recipe that brings its data doesn't need, `ai-file`, and `mcp`, through the recipe checks, `runSteps.ts` and the report writers; its words in `src/i18n/cliStrings.ts`), `cliArgs.ts` (the arguments), `cliData.ts` (a CSV, text, Excel or `.statlab` file read as the app's import does), `cliIo.ts` (the real files, terminal and Python), `mcp.ts` (`statlab mcp`: a Model Context Protocol server on standard input and output, JSON-RPC written here with no SDK, whose tools `get_guide`, `describe_data`, `check_recipe` and `run_recipe` run the command line's own code, so an AI app on the same computer can run StatLab and read the report's text, with the data file's column names and summary statistics but never its values) and `bin.ts` (the `statlab` command); `cliVersion.ts` holds `CLI_VERSION`, `CLI_TARBALL` (this version's address, for npx) and `CLI_LATEST` (`/cli/statlab.tgz`, for `npm install -g`), and `cliAddress.test.ts` checks that every command in the README, the guide, the Learn articles, the AI guides and the plugin names this version's address, and that no `npx` command names the newest-version one. `scripts/vite/cli.ts` bundles `bin.ts` for Node with everything but Pyodide and packs it (`tarball.ts`, a reproducible ustar .tgz) with its package.json, README and licenses at both addresses (`CLI_PATHS`), which `npx` and `npm install -g` take from statlab.cc; nothing goes to the npm registry. `scripts/cli/smoke.mjs` installs the versioned tarball and runs it, on a CSV file, on a project that brings its own data and as an MCP server driven by the official client (`@modelcontextprotocol/sdk`, a dev dependency). The examples' published files (`examples.ts`: for each example and language, `/examples/<lang>/<file>.statlab`, `.pdf` and `.html`; `aiFiles` writes the files for AI assistants at `/ai/`). `scripts/vite/examples.ts` writes those and the AI files into the site at build time (loading the generator through a Vite server, so the app's virtual modules resolve) and makes them on request in `npm run dev`. `examples.python.test.ts` builds every example in both languages and checks that each number a note quotes is one a result shows (or a given) and that the control charts flag the points the notes explain.
- `.claude-plugin/marketplace.json` and `plugins/statlab/`: the Claude Code plugin marketplace this repository is, and its one plugin, which starts `statlab mcp` with npx from `CLI_TARBALL` (`.mcp.json`), with the app's icon, the hosts it reaches and a README. Users run `claude plugin marketplace add andres39-spec/Statlab`, then `claude plugin install statlab@statlab`; the marketplace is read from `main`, so the plugin reaches users once it is merged and its version is deployed. The plugin's version is `CLI_VERSION` (users keep their copy until it changes), and `src/node/plugin.test.ts` checks that, the server command, the icon and the install commands in the plugin README and both guides. `claude plugin validate . --strict` and `claude plugin validate plugins/statlab --strict --profile directory` should pass.
- `content/learn/` and `src/site/`: the Learn articles at /learn/ and /es/aprende/, one or more per menu tool, written in Markdown (format in `content/learn/README.md`). `src/site/` turns them into static pages with SVG charts, structured data, hubs, `sitemap.xml`, `robots.txt` and `404.html`; Interactive demos (```demo blocks: `demos.ts` defines them, `demoModels.ts` holds their statistics, `demoClient.ts` redraws them as sliders move) are drawn at build time and made live by a small script only pages with a demo load. The Reference category holds the formulas page, the control chart constants (a ```constants block, `reference.ts`, from the engine's exact d2, d3 and c4) and the bilingual glossary (a ```glossary block, its terms in `glossary.ts`, mostly the results' own definitions). `scripts/vite/learn.ts` runs it in the build, serves the pages in `npm run dev`, and gives the app `virtual:learn-links` (the article for each menu tool, used by `src/app/learnLinks.ts`) `virtual:learn-formulas` (each tool's section of the formulas page, named by heading in `formulaSections.ts`; the build fails if a heading is missing) and `virtual:learn-summaries` (each tool's article title and description, for the file for AI assistants). `content.test.ts` checks that every menu tool has an article in both languages, that links and charts work and that no trademark appears. `assetLimits.ts` holds the free-plan limits the build checks.
- `src/i18n/`: English and Spanish. Every visible string is an `{ en, es }` pair: menu labels in `menus.ts`, the words of analysis results (readings, glossaries, graph titles, keys, tooltips) in `resultStrings.ts`, which loads with the result views rather than the app, the Stat and Graph dialogs' fields, choices and hints in `dialogStrings.ts`, which loads with the dialogs, the recipe dialogs, the file for AI assistants and Help › Examples in `recipeStrings.ts`, which loads with them, the command line's in `cliStrings.ts`, and everything else in `strings.ts`; no key name is in two of them. Tests fail if a language is missing or the placeholders differ.
- Tests sit next to the code as `*.test.ts(x)`; shared setup is in `src/test/setup.ts`.

### Conventions

- TypeScript strict. Add a runtime dependency only with a reason in the commit message (today: `react`, `react-dom`, `@tanstack/react-virtual` for the worksheet grid, `read-excel-file` and `write-excel-file` for Excel files, `marked` for the guide and the Learn pages, the `@fontsource-variable/sora` wordmark font, and `pyodide`, the Python runtime, which is copied into the site at build time rather than bundled). Load anything heavy that only one feature needs with `import()` when that feature is first used.
- Statistics follow the Validation plan: reference tests with cited sources first, then the code.
- Keyboard and screen-reader access are part of done. The menus follow the WAI-ARIA menubar pattern; keep focus visible and every control labelled.
- Help › Examples shows everything that works: a phase that adds a Stat or Graph command adds it to one of the examples in `src/examples/`, with notes that explain it (`examples.test.ts` fails until every command is used), and updates any note whose numbers change (`src/node/examples.python.test.ts`). Bump `EXAMPLES_DATE` when the examples change.
- Raise `CLI_VERSION` (`src/node/cliVersion.ts`) whenever the command line or `statlab mcp` changes, since npx never fetches an address again; `cliAddress.test.ts` and `plugin.test.ts` then fail until the guide, the Learn article and the plugin name the new address and version.
- Names follow "Naming and legal"; `menus.test.ts` rejects trademarked names in menu labels.
- Rust (from R0): the stable toolchain pinned in `rust-toolchain.toml`; rustfmt; clippy with warnings as errors; no `unsafe`; a dependency only with a reason in the commit message; the WebAssembly files kept within size budgets that CI checks. Load the engine's WebAssembly in the worker on first use, as the Python engine is today.
- Translate first: during the transition, port TypeScript faithfully, module by module, keeping its names, structure and order, so each pull request can be read side by side with the code it replaces; refactor into idiomatic Rust only after M3. Code that calls NumPy or SciPy is the exception: its Rust is new numerics, held to the reference tests.
- Parallel ports: once R1 is in, commands with their own reference tests can be ported by several agents at once, one command each, every one passing its differential tests before it switches. That spends a burst of tokens, so Claude asks before each such run.
- During the transition, a command switches from Python to Rust only when it passes its reference and differential tests (Validation plan), one command at a time, so statlab.cc never loses a feature. No new features until M3, only fixes; file formats, the result shapes stored in projects, recipes, URLs, command-line arguments and MCP tools stay compatible.
- Effort and model follow the table in "Building it with Claude", including handing the hardest math and reviews to Fable 5.2 or a fresh reviewer.
- The user guide describes every working feature. Any change a user can see updates `src/guide/guide.en.md` and `guide.es.md` in the same commit; tests require both to have the same sections, with an explicit `{#id}` on every heading.
- Check user-facing changes in a real browser (Playwright with the preinstalled Chromium), not only in jsdom: several bugs (download names, autosave on reload, dialog focus) only showed up there.
- Work on a feature branch in small, focused commits. Merge to `main` through a pull request every three build sessions, or sooner at a major build (such as the end of a phase), once CI and the Cloudflare preview look right. Between merges, push each build to the branch.

### Progress

- [x] P0, session 1 (2 December 2026): Vite + React + TypeScript scaffold; bilingual app shell with Stat and Graph menus; CI; Cloudflare Workers deployment.
- [x] P0, session 2 (2 December 2026): worksheet with typed columns (numeric, text, date), missing values, column names, keyboard and mouse editing, range selection, copy and paste with Excel and Google Sheets, undo/redo, autosave in the browser.
- [x] P0, session 3 (2 December 2026): File menu with shortcuts; `.statlab` project files (saved in place in Chrome and Edge, downloaded elsewhere); CSV, TXT and Excel import with detected delimiter, decimal separator, date order, header row and encoding; CSV and Excel export; drag-and-drop; Help menu with the bilingual user guide; fix for autosave losing the last changes on reload.
- [x] P0, session 4 (2 December 2026): Data menu (sort, subset, stack and unstack, recode, change data type, extract from date/time, insert and delete rows and columns) and Calc menu (calculator with a formula language checked against NIST StRD NumAcc1–4, patterned data); undo and redo also work right after a menu command; cells hide floating-point noise in calculated values while keeping full precision.
- [x] P0, extra build (2 December 2026): super calculator (Calc › Super calculator, Ctrl+K), a docked panel with history, variables and `ans`; probability functions in the formula language (normal, t, chi-square, F, binomial, Poisson, factorials and combinations), checked to 12 significant digits against mpmath and the NIST/SEMATECH e-Handbook tables. The Calc › Probability distributions dialog with its graphs stays in P1. First build of the next three-build batch.
- [x] P0, session 5 (2 December 2026): Python engine (Pyodide 314, self-hosted) in a web worker; Stat › Basic statistics › Descriptive statistics with Show code, checked against NIST StRD; offline use through a service worker, with updates offered in the status bar; trailing missing values kept as N*. Also: marketing for engineers in general, and the Learn site (one article or more per menu tool, in English and Spanish, with sitemap and structured data) for search. P0 is complete; its gate needs your demo approval.
- [x] P0, extra builds (3 December 2026): File › Report (preview, then PDF, web page, Markdown or a ZIP of everything, or single graphs, tables and scripts; choices saved with the project); results explained in plain words with a summary plot and a Learn link; interactive demos in Learn articles; legal review (license notices at /licenses/, no-warranty and trademark wording, no trademarked names).
- [x] P1, session 6 (3 December 2026): chart toolkit and shared result views on our own SVG charts; Stat › Basic Statistics › Graphical summary and Normality test (Anderson-Darling, Ryan-Joiner, Kolmogorov-Smirnov), checked against mpmath references and simulated critical values; Graph › Histogram (optional normal fit), Boxplot and Individual value plot (by variable or by group, optional means) and Time series plot (index or time stamp, one graph or overlaid); SciPy in the engine; all of them in File › Report.
- [x] P1, session 7 (3 December 2026): Stat › Control Charts: Xbar-R, Xbar-S, Xbar, R, S, I-MR, I, MR, P, NP, C and U charts with the 8 tests for special causes (test 1 on by default, tests 5 to 8 on Xbar and I charts), stages, and known values per stage; data in one column by size or subgroup ID, or one subgroup per row; Rbar, Sbar or pooled σ with Minitab's weights for unequal subgroups; exact d2, d3 and c4. Checked against the e-Handbook's published C, P and I charts and an independent point-by-point reference (`scripts/references/controlCharts.py`). Where published descriptions of the tests leave a choice, the guide's "Tests for special causes" section states ours. First build of the next three-build batch.
- [x] P1, session 8 (3 December 2026): Stat › Quality Tools › Capability analysis › Normal and Capability summary (normal): Cp, CPL, CPU, Cpk, Pp, PPL, PPU, Ppk and Cpm, observed and expected PPM, benchmark Z, confidence intervals (chi-square, and Bissell's for Cpk and Ppk) or lower bounds; σ within from the pooled standard deviation (default), Rbar or Sbar for subgroups, and the average moving range (default), median moving range or MSSD for single values, with or without unbiasing; historical mean and σ; any process spread in σ; one-sided specifications. The summary adds Xbar-R, Xbar-S or I-MR charts with the tests for special causes, the last 25 subgroups, a normal probability plot with Anderson-Darling and the capability plot. Checked against Montgomery's piston rings as Minitab prints them, the e-Handbook's example and an independent reference (`scripts/references/capability.py`). Second build of the current three-build batch.
- [x] P1, session 9 (3 December 2026): the rest of Stat › Quality Tools for P1: run chart (single values or subgroup means or medians, runs about the median and up or down with their p-values), Pareto chart (counts or weights such as cost, By groups, Other), cause-and-effect diagram (branches from worksheet columns, the 6M in plain words as defaults) and the chunky-data check (Wheeler's count of the possible range values within the range chart's limits, with the increment found or typed). Checked against Wheeler's rheostat knobs and Figure 9, the Learn articles' examples and an independent reference (`scripts/references/qualityTools.py`). Third build of the 7–8–9 batch, merged to `main`.
- [x] P1, session 10 (3 December 2026): 13 distributions (normal, lognormal, exponential, Weibull, gamma, beta, uniform, t, chi-square, F, binomial, Poisson, integer) with their functions in formulas, checked to 12 significant digits against mpmath; Calc › Random data (seeded, so the log line remakes the same values) and Calc › Probability distributions (density, cumulative and inverse, for typed values or a column); Graph › Probability plot (normal, lognormal, exponential or Weibull, with maximum likelihood fits, Anderson-Darling, fitted percentiles and their confidence intervals), checked against Lawless's ball bearings and the Learn article's tensile tests; Graph › Distribution plot (up to four distributions overlaid, or one with a tail, both tails or the middle shaded by x values or by probability). First build of the 10–11–12 batch.
- [x] P1, session 11 (3 December 2026): Graph › Dotplot (one row of stacked dots per variable or group on a shared scale, intervals at the data's resolution or a round width for about 60 columns, each dot standing for several values when a stack would not fit), Interval plot (t confidence intervals or ±1 standard error, optionally with each variable's pooled standard deviation, and the data beside them), Scatterplot (several Y against one X, groups by color and symbol, least-squares or connecting lines, with r, the line, S and R-sq), Matrix plot (2 to 10 columns, full or lower layout, pairwise deletion, lines per group) and Bubble plot (area proportional to size, a size key, groups and labels). Checked against NIST StRD's SiRstv, AtmWtAg and Norris certified values, Montgomery's plasma etch example and the Learn articles' examples (`scripts/references/graphStatistics.py`). The dialogs' strings moved to `dialogStrings.ts`, loaded with the dialogs, to keep the main bundle under 500 kB. Second build of the 10–11–12 batch.
- [x] P1, session 12 (3 December 2026): results that follow their data (each result keeps its settings and a fingerprint of the columns it read, and runs again in place after a pause in editing, or offers Update when Auto-update is off; a missing column is named); Show code as a Jupyter notebook, for one result or the whole project from File › Report; Graph › Bar chart (counts, a function of a variable or values from a table; a second category or several variables side by side or stacked, as values, percents of all bars or percents within each category; four orders) and Graph › Pie chart (counts or a table, a pie per column or per By value with each category's color kept across pies, Other for small slices and beyond 7 named slices), on a palette of 7 category colors in a fixed order. Checked against Freedman, Pisani and Purves's Berkeley admissions table, Montgomery's etch rates and the Learn articles' examples (`scripts/references/categoryGraphs.py`). Third build of the 10–11–12 batch, merged to `main`.
- [x] P1, session 13 (3 December 2026): the learning center's Reference pages in English and Spanish: the formulas behind every result, the control chart constants for n = 2 to 25 from the engine's exact values (checked against Montgomery's Appendix VI and the e-Handbook), and a glossary of about 70 terms with each one's name in the other language; explain-this links in every Stat, Graph, Data and Calc dialog (the tool's Learn article, and its section of the formulas page) and a Formulas link beside each result's Learn link. P1 gate: every P1 analysis has Python reference tests against its cited sources, and the full suite passes; re-estimated in Roadmap and effort. P1 is complete. Merged to `main`: v1.
- [x] Extra build (3 December 2026): recipes and StatLab for AI assistants. File › Save recipe writes the chosen results as a recipe (commands and settings, columns by name, no data); File › Run recipe checks every step against the worksheet first (missing columns, misspelled or out-of-range settings, what the dialog would refuse, planned commands), lists each step as ready or not with its reasons, and runs the ready ones as ordinary results. Help › StatLab for AI assistants downloads a Markdown file, generated from the menus and the command shapes, with every command, setting, default and rule, the recipe format, the planned commands and the worksheet's column names and types (summary statistics only if ticked); an assistant answers with a recipe, and every number still comes from StatLab. The dialogs' rules moved into the commands (`valid`), so project files and recipes get the same checks; a saved recipe remakes its results' scripts exactly (tested). Learn article and guide section in both languages. First build of the next three-build batch.
- [x] Extra build (3 December 2026): Help › Examples, three finished projects at fictional plants (shaft diameters on a CNC lathe, defects in an injection-molding cell, choosing a resin supplier) that together use all 34 Stat and Graph commands, with notes in English and Spanish that explain each step and end with findings and actions. The site's build runs every analysis with Pyodide in Node and publishes each example as a project file, a PDF report and a web report; the dialog opens a project (starting at its first note) or its reports. Tests require every working command to appear in an example and every number a note quotes to match a result.
- [x] Extra build (3 December 2026): the command line. `statlab run <recipe> <data>` checks every step as File › Run recipe does and, when all are ready, runs them with Pyodide in Node and writes the report (PDF, web page, Markdown or ZIP), the project and the code as a notebook; `statlab check` only checks, and `statlab ai-file` writes the file for AI assistants. It reads CSV, text and Excel files and `.statlab` projects (adding to their results), speaks English or Spanish, and exits with 0, 1 (a step not ready or failed) or 2. The site publishes it as an npm tarball at /cli/statlab.tgz (from 1.1.0 also at a versioned address, see below); the first run downloads NumPy and SciPy, checked by sha256, into a cache folder. Tested in-process, end to end with Python, and by installing the tarball in CI. Merged to `main`.
- [x] Fix (3 December 2026): updates on the iPhone. The status bar has Check for updates beside the build number, saying whether StatLab is up to date, downloading a new version or couldn't reach statlab.cc; StatLab also looks for a new version as it opens and whenever it comes back into view, since a Home Screen app is resumed rather than reopened and its hourly timer stops in the background; and a new version already waiting when the app opens takes over at once unless another app window is open. Checked in Chromium against a server publishing successive builds.
- [x] Extra build (3 December 2026): projects built by an AI, and StatLab for AI apps. Recipes (version 2) can bring their data, a title, a description and notes, so one file holds a whole project; File › Open project…, dropping the file or Run recipe shows the data and every step checked, and **Start the project** puts the data in the worksheet and adds the notes and results, ready for File › Report. The file for AI assistants is now an interview: the assistant asks the person's question, the facts it needs and their data, reads the data back, proposes a plan and writes the project, never stating a result; it is also published for an empty worksheet at /ai/. `statlab run` takes such a project without a data file, and `statlab mcp` serves StatLab's guide, data description, check and run to AI apps on the same computer over MCP. The build checks the site against Cloudflare's free-plan limits, and the Report dialog's file buttons now wrap below their label instead of squeezing it. Tested in jsdom, in Node with Python, by installing the tarball and driving `statlab mcp` with the official client, and in Chromium.
- [x] Extra build (3 December 2026): StatLab's Claude Code plugin and the command line's versioned address. The repository is a plugin marketplace (`.claude-plugin/marketplace.json`) with one plugin (`plugins/statlab/`) that starts `statlab mcp`, so Claude Code users install StatLab with `claude plugin marketplace add andres39-spec/Statlab` and `claude plugin install statlab@statlab`. npx keeps the copy it first downloads from an address, and 1.0.0 had shipped before `mcp` without a new version, so the command line is now 1.1.0 at `/cli/statlab-1.1.0.tgz` as well as `/cli/statlab.tgz`; every npx command names the versioned address, and tests keep the guide, Learn article, help text and plugin in step with `CLI_VERSION`. The free-plan check now warns above 80% of its limits and, on GitHub Actions, writes annotations and a section in the run's summary. Validated with `claude plugin validate` and installed from the local marketplace in a clean Claude Code home.
- [x] Plan (4 December 2026): StatLab moves to Rust in full. The transition (R0 to R11, about 24 sessions) ports what v1 does, the most used and easiest parts first, while statlab.cc keeps working: the numerical core and engine first (M1, no Python in the app), then the files, reports and command line (M2), then the interface (M3). Afterwards the everyday analyses (P2, P3, P6, P7, P8) come first, then the workspace and the remaining areas, and the hardest math, gathered in P11, last. Claude applies the effort table itself.
- [x] R0 groundwork (4 December 2026): the interface trial confirmed Leptos (numbers under Open decisions); Workers Builds has no Rust, so the build will install it (Deployment); the cloud environment's setup script installs the WebAssembly target and wasm-bindgen-cli. Next: R0.
