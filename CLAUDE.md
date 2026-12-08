# StatLab — Product & Build Plan

4 December 2026 · @Andres Ledezma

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
- **Only Rust:** the interface, the statistics engine, the command line, the site's generator, the build and the end-to-end tests are written in Rust, compiled to WebAssembly for the browser and to native programs for the command line. The few files that can't be Rust are listed in Architecture, and none of them holds the app's logic. The aim is one small, fast codebase that runs anywhere, phones included, and a validated open-source statistics library that others can use too.

## Architecture

Everything runs in the browser tab, written in Rust: the interface and the statistics engine compile to WebAssembly, the engine runs in a web worker so the interface stays responsive, and project files stay on the user's PC. No data leaves the tab. The command line is the same Rust code compiled as a native program.

The code is a Cargo workspace of seven crates:

| Crate | What it holds |
| --- | --- |
| `statlab-core` | The numerics: special functions, the 13 distributions, seeded random numbers, root finding, quadrature, optimization, linear algebra on faer |
| `statlab-engine` | Every Stat and Graph analysis: settings in, result out, in the result shapes the app already stores in project files |
| `statlab-data` | The worksheet model, number and date formats, the formula language, the Data and Calc operations, CSV, Excel and `.statlab` files, recipes |
| `statlab-report` | Chart shapes, SVG, PDF, HTML, Markdown, notebooks (the Show-code Python), ZIP, the examples and the file for AI assistants |
| `statlab-web` | The interface (Leptos, confirmed by the trial on 4 December 2026) and the engine's worker |
| `statlab-cli` | `statlab` and `statlab mcp`, native for Windows, macOS and Linux, and as WebAssembly for `npx` |
| `statlab-site` | The Learn pages, sitemap and guide, built at build time |

**Only Rust.** All of StatLab's logic is Rust. What can't be is kept as small as possible and listed here; anything else in another language needs your go-ahead first.

| Not Rust | Why | How small |
| --- | --- | --- |
| The HTML page and its CSS | Browsers need a page and styles | One page and one stylesheet |
| JavaScript glue | wasm-bindgen generates it to load the WebAssembly | Generated at build time, never written by hand |
| The service worker's start | Browsers start a service worker only from JavaScript | A few lines that load the offline rules compiled from Rust; R11 checks this in every browser, and if one can't, the worker stays a small JavaScript file |
| The npx launcher | npx and the Claude Code plugin start packages through Node | A few lines that start the command line compiled to WebAssembly (`crates/statlab-cli/npm/statlab.cjs`); the native programs need none |
| Python (mpmath, SciPy, statsmodels) | An independent referee: our numbers are checked against code we didn't write | Only in `scripts/references/` and CI, never in the app or the command line; Show code writes Python for users as text |
| `scripts/rust/cargo.sh` | Workers Builds' image has no Rust, and a build can only start from a shell command | One short shell script that installs the pinned toolchain and wasm-bindgen-cli on build machines, then hands every argument to `cargo` |
| The CI and release workflows | GitHub Actions reads YAML | They only call `cargo` and `cargo xtask` (and GitHub's own actions to check out, keep and publish files), so the steps themselves are Rust |
| Lessons, guides and READMEs | Words, not code | Markdown |

At R11 the build moves from Vite and the npm scripts to `cargo xtask`, and the end-to-end tests from Playwright to Rust driving the same Chromium, so after M3 working on StatLab needs only Rust; Cloudflare's own deploy step (`wrangler`) still runs on Node, outside our code. Until M3, GitHub's language bar shows mostly TypeScript; Rust's share grows with each phase.

The live app at statlab.cc is v1, built before this plan in TypeScript with a Python engine. Phases R0 to R11 bring all of it into Rust (see Roadmap and effort), and [docs/v1-code-map.md](docs/v1-code-map.md) maps its code for the port.

The first load is a few MB, and analyses start at once, phones included. The size budgets are set from measurements and CI checks them: R0 measured the engine's WebAssembly at about 152 KB (about 70 KB gzipped) with one command, and R1, with the 13 distributions and the seeded generator, at about 209 KB (89 KB gzipped), R2's Descriptive statistics at 218 KB (94 KB gzipped) its Normality test at 231 KB (97 KB gzipped) and its Graphical summary at 252 KB (107 KB gzipped); built for size from then on (opt-level "z", a few milliseconds slower on 100,000 values), it came to 220 KB (98 KB gzipped) with the core graphs, 234 KB with the Dotplot and Interval plot 260 KB (109 KB gzipped) with the Scatterplot, Matrix plot and Bubble plot and 294 KB (125 KB gzipped) with the Bar chart and Pie chart, R3's 12 control charts at 332 KB and its Run chart, Chunky-data check and Cause-and-effect diagram at 365 KB (149 KB gzipped), and R4's capability analysis at 387 KB, Probability plot at 400 KB and Distribution plot at 430 KB (179 KB gzipped), every analysis of the app, and 437 KB (178 KB gzipped) once R4's gate review gave it incomplete gamma and beta functions that keep their digits from the smallest shapes to the largest; 440 KB once R6's gate review had it read a lone surrogate in its input rather than refuse it; its budget is 445 KB (`ENGINE_BUDGET` in `xtask/src/main.rs`), raised a little above each new measurement as commands move. R5 added two more files, which the page does not load yet: the worksheet's (formats, formulas, the Data and Calc operations, text and project files, recipes) at 552 KB within 560 KB (`DATA_BUDGET`), much of it the JSON its commands take and give for the TypeScript, which the Rust interface will not need, and Excel's at 240 KB within 250 KB (`EXCEL_BUDGET`), loaded only when a workbook is opened or saved. R6 added the outputs' file (the charts, result views, Show-code builders, reports, notebooks, examples and the file for AI assistants) at 2,318 KB (869 KB gzipped) within 2,330 KB (`REPORT_BUDGET`); the page loads it from R10, which can split it or load its parts on first use. R7 added the command line's file for npx (`statlab-cli` with statlab-data and statlab-report, for Node) at 2,321 KB (about 900 KB gzipped) within 2,330 KB (`CLI_BUDGET`), 59 KB of it the locale tables the native programs use, kept in it for the tests; the native program for Linux is about 6 MB, and the native programs have no budget. After the first load the service worker serves everything from the cache, the engine included, so the app works offline; since M1 the app no longer downloads Python (about 16 MB, and 14 MB more for SciPy).

## Minitab features we will match

The plan matches Minitab Statistical Software 22.6 (released 21 October 2026) area by area. Phases R0 to R11 bring into Rust what statlab.cc already does; phases P2 to P11 add the rest, in the order Roadmap and effort gives. The hardest math of several areas waits for P11, last. Sources: Minitab's [features list](https://minitab.com/en-us/products/minitab/features) and [22.x release notes](https://www.minitab.com/en-us/support/minitab/).

| Minitab area | What we will build | Phase |
| --- | --- | --- |
| Data and Calc | Worksheet with typed columns; paste from Excel; CSV and XLSX import and export; sort, subset, stack, recode; date/time columns; column calculator | R5 |
| Simulations and distributions | Random data, PDF, CDF and inverse CDF, random sampling | R1 |
| Resampling | Bootstrapping and randomization tests | P2 |
| Graphs: core | Histogram, dotplot, boxplot, individual value, interval, scatter, matrix, bubble, bar, pie and time series plots; probability and distribution plots; graphs update when data change | R2, R6 |
| Graphs: advanced | Heatmap, parallel plot, correlogram, binned scatterplot, wafer plot, brushing | P10 |
| Graphs: 3D | Contour, surface and wireframe plots | P7 |
| Graph Builder | Drag-and-drop chart builder with live editing; tabulated statistics | P10 |
| Descriptive statistics | Descriptive statistics, graphical summary, normality tests (Anderson-Darling, Ryan-Joiner, Kolmogorov-Smirnov) | R2 |
| Basic tests | 1-sample Z; 1- and 2-sample t (Welch df); paired t; 1 and 2 proportions (exact, Wilson, Agresti-Coull); 1 and 2 variances; Poisson rates; correlation and covariance; outlier tests; Poisson goodness of fit | P2 |
| ANOVA | One-way ANOVA; Tukey, Fisher, Dunnett and Hsu MCB comparisons; test for equal variances; analysis of means; main effects and interaction plots | P2; Dunnett and Hsu MCB in P11 |
| ANOVA: advanced | General linear model, mixed models, MANOVA | P6 (general linear model with fixed factors); P11 (mixed models, MANOVA) |
| Tables | Tally, cross tabulation, chi-square, Fisher's exact, chi-square goodness of fit | P2 |
| Nonparametrics | Sign, Wilcoxon, Mann-Whitney, Kruskal-Wallis, Mood's median, Friedman, runs test | P2 |
| Equivalence tests | 1-sample, 2-sample, paired, 2x2 crossover | P2 |
| Power and sample size | Every test above, power curves, sample size for estimation and tolerance intervals; factorial and Plackett-Burman designs | P2, designs in P7 |
| Control charts: core | I-MR, I, MR, Xbar-R, Xbar-S, Xbar, R, S, P, NP, C, U; 8 tests for special causes; stages and historical limits | R3 |
| Control charts: advanced | I-MR-R/S, zone, Z-MR, Laney P' and U', MA, EWMA, CUSUM, T², generalized variance, MEWMA, G and T charts | P8 |
| Control charts: new in 22.6 | Shewhart charts with extended control limits, acceptance control charts | P8 |
| Capability: core | Normal capability and Capability Sixpack (Cp, Cpk, Pp, Ppk, Cpm, PPM) | R4 |
| Capability: advanced | Individual distribution ID; Box-Cox and Johnson transforms; nonnormal, nonparametric, automated, binomial, Poisson, batch and between/within capability; AIAG/VDA index names | P8; individual distribution ID, Johnson transforms and automated capability in P11 |
| Pareto, cause-and-effect, run chart | Pareto chart, fishbone diagram, run chart | R3 |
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
| Explain-this links | Every dialog and result links to its lesson and the formula behind it | R10 |
| Practice exercises | New datasets with a question, such as "Is this process capable?"; the app checks the learner's answer | Every phase |
| Quizzes | Short knowledge checks at the end of each lesson | Every phase |
| Case-study projects | Complete DMAIC, dominant-cause and 8D projects at a fictional plant, worked in the project workspace | P4 onward |
| Simulators | Virtual processes to sample from: a machining line for SPC, a gage for MSA, a catapult for DOE | P10 |
| Learning paths | Tracks covering the topics of typical Yellow, Green and Black Belt courses (not a certification) plus SPC, MSA, DOE and dominant-cause tracks; progress saves in the browser | P10 |
| Reference | Formulas, control chart constants and a bilingual glossary | R11 |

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
| Chunky-data check | Flags measurements recorded too coarsely to show process variation (Wheeler) | None | R3 |
| Super calculator | A calculator panel beside the worksheet (Ctrl+K): probabilities and critical values, column statistics, variables and `ans`, with a history kept in the browser | Calc › Calculator (columns only) | R10 |
| OEE calculator | Availability × performance × quality, with a loss breakdown | None | P5 |
| Live analyses in projects | Analyses rerun inside the project when data change | Capture forms (Workspace) | P4 |
| Learning center | Lessons, worked examples, practice, simulators and learning paths in the same app | None in the statistics app | R11 to P10 |
| Show the code | Shows Python (NumPy and SciPy) that reproduces every result, checked by tests, and exports it as a notebook; from P2 also the Rust that computed it | Python integration for scripts | R6; the Rust in P2 |
| Recipes | A short file of commands and settings, by column name, that reruns an analysis on new data or brings a whole project with its data | Macros (exec files) | R5 |
| StatLab for AI assistants | A guide an AI assistant reads to interview the person and write their project as a recipe, starting from their problem in plain words (about 40 shop-floor and office situations, each with its questions and analyses) so beginners need no statistics; every number still comes from StatLab | None | R6 |
| Command line, MCP server and Claude Code plugin | `statlab run` writes a project's report; `statlab mcp` lets AI apps on the same computer run StatLab; the plugin installs it in Claude Code | None | R7 |
| Plant-floor mode | Tablet data entry with a live chart and rule alarms | Real-Time SPC (separate product) | P10 |
| Free, offline, local | No license, install, account or internet after the first load | Paid subscription | R11 |

## Roadmap and effort

StatLab is built in two stretches. First R0 to R11 bring everything statlab.cc already does into Rust, the most used and easiest parts first, one command at a time while the site keeps working; new features wait until that ends at M3. Then P2 to P11 add the rest, the everyday analyses first and the hardest math, gathered in P11, last.

A session is one Claude Code run that ends in tested, reviewed work. Every phase includes the lessons and worked examples for its tools; R0 to R11 change a lesson only where a screen looks different.

### Bringing v1 into Rust (R0 to R11)

| Phase | What moves to Rust | Sessions | Effort |
| --- | --- | --- | --- |
| R0 | Foundations: a Cargo workspace; CI with rustfmt, clippy, the tests and the WebAssembly build with size budgets; Workers Builds installing Rust before it builds (its image has none, see Deployment), proved on a Worker Preview before `main`; the Rust engine inside today's web worker, with a switch per command between Rust and Python; the differential test harness; the menus' phase labels updated to this plan | 1–2 | high |
| R1 | The numerical core: special functions, the 13 distributions to 12 significant digits (`references/distributions.json`), the seeded generator value for value, root finding, quadrature (exact d2 and d3) and least squares; optimization moves to P6, with the first analysis that needs it | 2 | high; xhigh for far tails |
| R2 | Descriptive statistics, graphical summary, normality tests, and the statistics behind every Graph command | 2 | high |
| R3 | The 12 control charts with the 8 tests, stages and known values; run chart, Pareto chart, cause-and-effect diagram and chunky-data check | 2 | high |
| R4 | Capability analysis and summary with their intervals; probability plot (maximum likelihood fits, percentile intervals); distribution plot. **M1: every v1 analysis runs on Rust, and the app no longer downloads Python** | 2 | high; xhigh for the intervals |
| R5 | The worksheet model, number and date formats, the formula language (checked against NIST NumAcc), the Data and Calc operations, CSV, text, Excel and `.statlab` files, recipes versions 1 and 2 | 2 | high |
| R6 | Chart shapes, SVG, PDF, HTML, Markdown, notebooks with the Show-code Python, ZIP, the examples and the file for AI assistants | 2 | high |
| R7 | `statlab` and `statlab mcp` as native programs for Windows, macOS and Linux, and the npx package as WebAssembly with no Python download. **M2: the command line is Rust** | 1 | medium |
| R8 | The interface shell: menus, dialogs, status bar, updates, autosave, shortcuts, both languages | 2 | medium |
| R9 | The worksheet grid: virtual scrolling, editing, selection, copy and paste with Excel and Google Sheets, undo | 2–3 | high |
| R10 | Every dialog, the Output pane and result views, the super calculator, live results, File › Report, recipes and Help › Examples | 3–4 | medium |
| R11 | The Learn site and the guide built by Rust; the build moves to `cargo xtask` and the end-to-end tests to Rust; statlab.cc switches to the Rust app; TypeScript, React, Pyodide, Vite and Playwright leave the repo. **M3: StatLab is Rust** | 1–2 | medium |

That is 22 to 26 sessions; plan on 24. Two of 2026's large AI-assisted ports set how each phase is done (see Open decisions): translate first and refactor after M3, and once R1 is in, port independent commands in parallel, which may shorten R2 to R6; the re-estimate after R4 says by how much. M1 comes first because it is the biggest gain for users: a first load of a few MB instead of tens, and analyses that start at once on phones.

### New features (P2 to P11)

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

The estimates include writing our own numerics, about 19 sessions across the phases, since Rust has no SciPy or statsmodels. Re-estimate after R4, with the first measured Rust sessions, and again at M3.


## Validation plan

Every analysis ships only after automated tests reproduce reference answers, and the suite runs on every code change. A phase passes its gate when every test passes. You test the whole app once it is finished; until then the reference tests block anything that fails.

- **Certified data:** NIST's [Statistical Reference Datasets](https://www.nist.gov/itl/sed/statistical-reference-datasets-strd) give certified values for univariate statistics, ANOVA, and linear and nonlinear regression. Target: at least 6 matching significant digits on the lower- and average-difficulty sets.
- **Textbook examples:** worked examples from Wheeler's Understanding Statistical Process Control, Pyzdek and Keller's Six Sigma Handbook and Bhote's World Class Quality become test cases, cited by page. Capability reproduces Montgomery's piston rings as Minitab's help prints them and the e-Handbook's capability example (`scripts/references/capability.py`). The chunky-data check reproduces Wheeler's rheostat knobs and his Figure 9 from "What is Chunky Data?" (Quality Digest manuscript 235), and the run chart follows the runs formulas of Minitab's help (`scripts/references/qualityTools.py`). The probability plot reproduces Lawless's Weibull fit of Lieblein and Zelen's ball bearings (Statistical Models and Methods for Lifetime Data, 2nd ed., section 5.2), with the percentiles' intervals from the smallest-extreme-value covariance (`scripts/references/probabilityPlot.py`). The interval plot's pooled standard deviation reproduces NIST StRD's certified SiRstv and AtmWtAg one-way ANOVA values and Montgomery's plasma etch intervals (Design and Analysis of Experiments, 8th ed., Example 3.1), and the scatterplot's least-squares line NIST's certified Norris fit (`scripts/references/graphStatistics.py`). The Learn page of control chart constants is drawn from the engine's exact d2, d3 and c4 and checked against the published table (Montgomery, Introduction to Statistical Quality Control, Appendix VI, and the e-Handbook's section 6.3.2) in `src/site/reference.test.ts`. The bar and pie charts reproduce Freedman, Pisani and Purves's Berkeley admissions table (Statistics, 4th ed., ch. 2 §4) and Montgomery's etch-rate totals and averages (Table 3.1), worked out with exact fractions (`scripts/references/categoryGraphs.py`).
- **Published studies:** SAS documents Wheeler's EMP wafer study with its full data ([SAS example](https://support.sas.com/documentation/cdl/en/qcug/66857/HTML/default/qcug_grr_sect010.htm)), a ready test for P3.
- **Widely used defaults:** within-subgroup sigma from Rbar on Xbar-R and R charts, Sbar on Xbar-S and S charts (Minitab's Stat menu; its Assistant uses the pooled standard deviation on every Xbar chart), and the pooled standard deviation on the Xbar chart alone, where Minitab's help does not say, and an average moving range of length 2 for I-MR ([Minitab white paper](https://support.minitab.com/en-us/minitab/19/media/pdfs/translate/Assistant_Variables_Control_Charts.pdf)). Every dialog lets the user choose the estimator. Using the same estimators lets our Cpk be compared with other packages' on the same data.
- **Cross-checks:** random datasets run through R's qcc package and statsmodels to catch silent errors. In P11, statsmodels and R's packages for mixed models, survival and time series (pinned versions, in CI only) check the hardest methods.
- **Differential tests during R0 to R11:** a Rust command replaces its Python version only when it passes every reference test the Python version passes and agrees with the Python engine, on the reference datasets and on seeded random ones, to 12 significant digits (or a tolerance written in the test, with its reason). The `references/*.json` files and `scripts/references/*.py` stay the source of truth, and the Rust tests read the same files. Each moved command has a `*.differential.test.ts` beside the code it replaces, such as `src/analyses/pareto.differential.test.ts` (see Code layout).
- **Python as the referee:** from M1, CI still runs mpmath, SciPy and statsmodels (pinned) to make reference values and to check that every result's Show-code Python reproduces the Rust engine's numbers.
- **Automation:** each analysis keeps its input CSV files and expected results in the repo. GitHub Actions runs the suite (cargo, and npm until M3) on every push and blocks a merge on any mismatch.

## Building it with Claude

Opus 5.5 builds all of it in Rust. Use high effort for the numerics, the statistics engines and the worksheet grid, and medium for interface work. Bring in Fable 5.2 for the hardest math (P11) and to review each phase's tests.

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

Claude applies this table itself. The session starts at high; within it, Claude hands a piece of work to a subagent or a separate cloud session with the model and effort the table gives, and does so for P11's hardest math and for every review, without asking first. When Fable 5.2 is unavailable it uses Opus 5.5 at xhigh and says so.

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
| faer | Linear algebra | MIT |
| wasm-bindgen, js-sys, web-sys | WebAssembly in the browser, and its text order for the worksheet | MIT or Apache-2.0 |
| libm | fdlibm's exp, log, trig and pow, as JavaScript engines use, so formulas give v1's numbers in WebAssembly too; also `erfc` | MIT or Apache-2.0 |
| Leptos 0.8 | The interface | MIT |
| miniz_oxide | Deflate, inside Excel's ZIP archives (the Excel reader and writer themselves are translations of v1's read-excel-file and write-excel-file, so files read and write as before) | MIT, Zlib or Apache-2.0 |
| pulldown-cmark | Markdown for the guide and lessons | MIT |
| serde, serde_json | Files and results | MIT or Apache-2.0 |
| Sora (via Fontsource) | Wordmark font, bundled | OFL-1.1 |

Each library's license is checked again when it is added. The special functions and distributions are our own code, ported from v1's tested code and held to the reference tests. v1's own libraries are listed in [docs/v1-code-map.md](docs/v1-code-map.md).

All are permissive, so the app itself can be MIT. AGPL-3.0, jamovi's choice, would instead require anyone who runs a modified copy as a website to share its source with its users.

## Open decisions

Decided:

- **Name:** StatLab at statlab.cc, branded as StatLab SPC to stand apart from the TU Eindhoven and FU Berlin teaching tools and StatLab Medical Products.
- **License:** MIT.
- **Hosting:** Cloudflare Workers (static assets, deployed by Workers Builds) at statlab.cc. GitHub Actions only runs the checks.
- **Only Rust:** the interface, the engine, the command line, the site's generator, the build and the end-to-end tests are Rust; the few exceptions are listed in Architecture.
- **One command at a time:** R0 to R11 come before P2, with no new features meanwhile, only fixes. statlab.cc keeps working throughout, since each command switches to Rust only when it passes its reference and differential tests.
- **Nothing breaks for users:** `.statlab` files (versions 1 and 2), recipes (versions 1 and 2), the results stored in projects, autosaved work, URLs, the command line's arguments and exit codes, and the MCP tools all stay compatible.
- **Show the code:** results show Python (NumPy and SciPy) that reproduces them, checked by tests; the Rust source is public.
- **Show the Rust code too** (decided 7 December 2026): Show code also offers the Rust that computed a result, the engine's own functions for that command, beside the Python, which stays. It is a new feature, so it waits for M3 and comes at the start of P2.
- **Chart images through MCP** (decided 7 December 2026): `run_recipe` returns what the report says, in words and numbers; returning its charts as images, so they show in the AI app, waits until after M3.
- **Which AI assistants** (decided 7 December 2026): the guide recommends ChatGPT, Claude, Gemini, Grok and DeepSeek, each in its reasoning mode, naming the lowest model level and effort that work rather than version numbers, which change too often.
- **Interface framework:** Leptos, confirmed on 4 December 2026 by a trial in Chromium (Leptos 0.8, client-side rendering): a 100,000-row grid with 8 columns and a Sort dialog came to 67 KB gzipped (61 KB of WebAssembly after wasm-opt, 6 KB of JavaScript); it mounted in under 0.2 s, kept about 200 cells in the page, worked from the keyboard alone (arrows, Page Up and Down, Ctrl+Home and End, editing, Escape, focus back to the opener) and exposed the right grid, row, header, cell and dialog roles in the accessibility tree. For R9: key the rows, since redrawing every visible row made a frame take up to 72 ms; give an edit box focus when it appears (`autofocus` does nothing on inserted elements); and test with a real screen reader (NVDA or VoiceOver), which a cloud session can't run.
- **Our own numerics:** the special functions and distributions are ours rather than statrs's, whose generic inverse CDF its own documentation says may be ill-behaved; faer does the linear algebra.
- **Charts:** our own vector shapes, drawn as SVG on screen and in files and as vector graphics in PDF reports, so every output shows the same picture; no charting library.
- **Excel:** .xlsx only; legacy .xls files are not supported.
- **Special-cause rules:** Minitab's defaults (Test 2 = 9 points in a row on one side).
- **Build order:** after R11, the everyday analyses (P2, P3, P6, P7, P8) come before the workspace and the remaining areas; the hardest math is gathered in P11, last.
- **Effort and delegation:** Claude follows the table in Building it with Claude by itself, handing work to Fable 5.2 or a fresh reviewer where it says.
- **How to port:** GitHub moved Copilot's agent runtime from TypeScript to Rust (over 800,000 lines) one component per pull request, with the remaining TypeScript calling the new Rust through a thin wrapper, as our per-command switch does ([GitHub Blog](https://github.blog/ai-and-ml/migrating-the-github-copilot-runtime-to-rust-using-copilot/)). Bun ported 535,496 lines of Zig to Rust with Claude agents working in parallel, first as a faithful file-by-file translation, refactored only after the release, and held to its existing test suite ([Bun blog](https://bun.com/blog/bun-in-rust.md)). v1 is about 40,000 lines of code and 15,000 of tests, so we take both: translate first, and port in parallel where commands are independent. The exception is v1's Python engine: Rust has no SciPy, so R1 to R4 write new numerics against the reference tests rather than translate.
- **The command line ships two ways:** native programs attached to GitHub releases (built by a release workflow, R7) and the npx package from statlab.cc as WebAssembly, so the Claude Code plugin keeps working.
- **Testing:** you test the whole app at the end instead of approving a demo at each gate.

Still open:

- [ ] Sessions per week, which sets the calendar (3 sessions a week puts M3, StatLab in Rust, at about 8 weeks).
- [ ] Publishing the Rust statistics library on crates.io: its name and when (M1 at the earliest, with your go-ahead).
- [ ] A Python console in P10: drop it, since recipes cover saved scripts, or offer it as an optional download.
- [ ] Create the public GitHub repo (in progress) and build in Claude Code.

Names ruled out on 2 December 2026: Microtab is an existing cross-tabulation package ([review](https://www.quirks.com/articles/software-review-microtab-data-editing-and-cleaning-workhorse-gets-an-update), [USPTO filing](https://trademarks.justia.com/742/07/microtab-74207595.html)) and reads as a play on Minitab. QualityQuest is listed as quality-management software ([Capterra](https://www.capterra.it/alternatives/136111/compliancequest)), and SigmaQuest was a quality-data software company ([record](https://markinton.com/trademark/sigmaquest-78250266)). Check any finalist with USPTO and Mexico's IMPI before launch.

## Development

The sections above say what to build; this one says how the code is organized and checked. Until M3 the repo also holds v1's TypeScript, mapped in [docs/v1-code-map.md](docs/v1-code-map.md).

### Commands

Rust, with the toolchain pinned in `rust-toolchain.toml` (from R0); and, for v1 until M3, Node 22 (see `.nvmrc`) and npm.

| Command | What it does |
| --- | --- |
| `cargo test --workspace` | The Rust tests (from R0) |
| `cargo clippy --workspace --all-targets -- -D warnings` | Rust lint; any warning fails (from R0) |
| `cargo fmt --all --check` | Rust formatting (from R0) |
| `npm run dev` | Dev server at http://localhost:5173 |
| `npm test` | Run the Vitest suite once (`npm run test:watch` keeps watching) |
| `npm run typecheck` | TypeScript in strict mode |
| `npm run lint` | oxlint; any warning fails |
| `npm run build` | Typecheck, then production build into `dist/`: the app, its service worker and the Learn pages |
| `npm run engine` | Prepare both engines: copy Pyodide into `node_modules/.statlab/pyodide/` for the tests, the examples and the command line's smoke test, which still run Python (`engine:python`; the site does not ship it), and build the Rust engine's WebAssembly (`engine:rust`); `dev`, `test` and `build` run it first, and `typecheck` runs `engine:rust` |
| `cargo xtask wasm` | Build the Rust engine's WebAssembly into `src/engine/rust/` (git ignores it): wasm-bindgen, then wasm-opt -Oz, then the size budget; likewise the worksheet's, Excel's, the outputs' and the command line's (`src/node/rust/`, for Node) |
| `cargo xtask cli-release <target> [<tag>]` | Build the native command line for one target (such as `x86_64-unknown-linux-gnu`) into `target/cli-release/statlab-<version>-<target>`, with its SHA-256; a tag, if given, must be `cli-v<version>`. The release workflow runs it |
| `cargo xtask licenses` | Rewrite `public/licenses/rust.txt`, the licenses of the crates in that WebAssembly (a test fails when it is out of date) |
| `npm run cli:smoke` | Install the command line from `dist/cli/statlab-<version>.tgz` (after `build`; it must match `dist/cli/statlab.tgz` byte for byte) into a new folder, as npm does from statlab.cc, and run it, including `statlab mcp` driven by the official MCP client |
| `npx wrangler dev` | Serve `dist/` the way Cloudflare does (routing, `_headers`) |

Run typecheck, lint, test and build before every commit, and from R0 also cargo's fmt, clippy and test. In a shell without Rust on its path, `sh scripts/rust/cargo.sh <args>` runs cargo (and on CI or Workers Builds installs it first). CI (`.github/workflows/ci.yml`) runs the same on every push and pull request, then the command line's smoke test; don't merge red CI. The cloud environment has Rust 1.97, and its setup script adds the WebAssembly target (`wasm32-unknown-unknown`) and wasm-bindgen-cli 0.2.130 (rustup needs `RUSTUP_USE_CURL=1` behind the session's proxy). R0 pins the toolchain in `rust-toolchain.toml` and the `wasm-bindgen` crate at exactly the CLI's version, since the two must match; wasm-opt comes from npm's `binaryen` package (`node_modules/.bin/wasm-opt -Oz`, so `npm ci` comes first; run after wasm-bindgen rather than stripping in Cargo, which loses the target-features section wasm-bindgen reads).

### Deployment

The site is a Cloudflare Worker named `statlab` that serves `dist/` as static assets, with no Worker code. Workers Builds is connected to this repo: it runs `npm run build`, then deploys `main` to statlab.cc (`npx wrangler deploy`) and gives every other branch a Worker Preview (`npx wrangler preview`) with a stable URL on workers.dev, posted on the branch's pull request and linked from the commit's check in GitHub. This needs the one-time switch to Worker Previews in the dashboard (Settings › Builds) and Preview builds turned on there. The build also writes the examples (`/examples/`), the files for AI assistants (`/ai/statlab-for-ai-assistants.md` and `/ai/statlab-para-asistentes-de-ia.md`, for an empty worksheet) and the command line's package, twice: at this version's address (`/cli/statlab-<version>.tgz`, which every `npx` command names, since npx keeps the copy it first downloads from an address) and at `/cli/statlab.tgz`, always the newest, for `npm install -g`; so all of them come from the deployed commit. It ends by checking `dist/` against Cloudflare's free plan (20,000 files, 25 MiB a file): over 15,000 files or a file over 20 MiB fails the build, above 80% of either (12,000 files, a 16 MiB file) it warns, and its last line says how close the site is (`scripts/vite/limits.ts`, with the rules in `src/site/assetLimits.ts`). On GitHub Actions the check also writes its warnings and failures as annotations (on the run's page and the pull request's checks) and a "Site size on Cloudflare's free plan" section in the run's summary. A failed build shows as a red check on the commit and its pull request, GitHub emails the account that pushed when CI fails, and Workers Builds keeps the last good deploy live. `wrangler.jsonc` configures the Worker (unknown paths get `404.html` with a 404 status; `preview_urls` keeps the workers.dev Preview URLs on); response headers live in `public/_headers`. There is no deploy workflow in GitHub Actions, and GitHub Pages stays off. From R0, `npm run build` also compiles the Rust code to WebAssembly. Workers Builds' image (Ubuntu 24.04, x86_64) has Node, Python, Go, Ruby and Bun but no Rust (checked 4 December 2026), so when `WORKERS_CI` (or `CI`) is set, `scripts/rust/cargo.sh`, which `npm run engine:rust` calls, first installs rustup with the toolchain in `rust-toolchain.toml`, the wasm32 target and wasm-bindgen-cli at the crate's version (its release binary, checked against a pinned sha256, is quicker than `cargo install`; an xtask test checks that the script's version is Cargo.lock's). Nothing is cached between builds, so each one compiles from scratch: a few minutes on the free plan's 2 vCPUs, inside its 20-minute limit and 3,000 build minutes a month. R0 proves it on the branch's Worker Preview before anything reaches `main`. If it can't be made to work, the fallback is to build in GitHub Actions and deploy with wrangler and an API token kept as a GitHub secret, which reverses the no-deploy-workflow decision and needs your go-ahead. From R7, a release workflow in GitHub Actions (`.github/workflows/release.yml`) builds the native command line for Linux (x86_64 and ARM), macOS (Apple silicon and Intel) and Windows (x86_64) with `cargo xtask cli-release`, on a pushed `cli-v<version>` tag or by hand, and attaches the programs and their SHA-256 files to that tag's GitHub release; it deploys nothing, and run by hand it only keeps them as the run's artifacts.

### Code layout

Each crate (see Architecture) gets its entry here when it lands.

- `Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `.cargo/config.toml`: the workspace (edition 2024; `unsafe_code` forbidden; release builds with LTO, and the engine's WebAssembly built for size in the `wasm` profile), the pinned toolchain with the wasm32 target, wide lines like the TypeScript's, and the `cargo xtask` alias.
- `crates/statlab-core`: the numerics. `fsum`, a translation of CPython's `math.fsum`, which v1's Python uses for every total, tested with CPython's own cases; and translations of v1's TypeScript: `random.rs` (xoshiro128**, value for value), `distributions.rs` (the special functions, among them the regularized incomplete gamma and beta functions and the gamma's inverse, the 13 distributions' density, cumulative probability and inverse, `FACT` and `COMBIN`, and the formula functions with their defaults) and `distribution_catalog.rs` (each distribution's parameters, checks and sampler). Then what v1's Python takes from NumPy, SciPy and CPython: `np_sum` in `sum.rs` (NumPy's pairwise sum, bit for bit), `pymath.rs` (CPython's own `lgamma`, and `erfc` from the `libm` crate, within 2 units in the last place of the correctly rounded value), `roots.rs` (SciPy's `brentq`, step for step), `quadrature.rs` (`np.arange` and Gauss-Legendre nodes and weights), `sum.rs`'s `np_quantile_weibull` (NumPy's quantile at rank (n + 1)p, bit for bit) and `np_median` and `sort_floats` (a merge sort, 6 KB smaller in WebAssembly than the standard library's), `pymath.rs`'s `normal_inv_cdf` (Python's `NormalDist().inv_cdf`, bit for bit), `constants.rs` (v1's `range_constants`, d2 and d3, and `c4`) and `moments.rs` (v1's `mean_sd`, the least-squares `line_fit` and NumPy's `corrcoef`, whose sums of products are a plain loop as in Pyodide's NumPy, which has no BLAS), and `scipy.rs`, what SciPy gives the analyses: `ndtr` (rounded as SciPy's near 1), `log_ndtr` (within a few ulps of SciPy's, whose erfc rounds differently), `skew` and `kurtosis` with bias=False, `binom.cdf(k, n, 0.5)`, Loader's saddle-point `binomial_pmf` (as SciPy's `binom.pmf`, which keeps its digits where sums of ln Γ cancel, at n = 1,000 and beyond) and Student's t (`t.sf`, and `t.ppf` by Newton steps on it), held to mpmath's exact values within 1e-14 out to a million degrees of freedom, where v1's t inverse loses 2e-11 by 10,000; its continued fraction is written in u = t²/ν, since x = ν/(ν + t²), rounded, would cost 1e-12. `incomplete.rs` holds SciPy's incomplete gamma and beta functions and their inverses for the Distribution plot: Loader's saddle-point factor in front (as R's `dpois_raw` and `dbinom_raw`), ln Γ(1 + a) by its own series for shapes below 1, as many terms as the shapes need, and the inverses solved in ln x and then polished in x, held to mpmath within 1e-13 for shapes from 0.001 to 10⁶ and 5e-12 at 10⁹ (where SciPy turns to asymptotic expansions this does not port); v1's in `distributions.rs` stay for Calc until R10. Its native tests are bit for bit where both sides use the same exp, ln and pow (glibc's); in the app, WebAssembly's and Pyodide's can differ in the last bit, so there they agree to about 1e-14. Its tests in `tests/` read `src/data/references/distributions.json`, `src/data/references/numerics.json` (`scripts/references/numerics.py`, which runs v1's own Python taken from the TypeScript that holds it) and the reference files of the commands that will use them.
- `crates/statlab-engine`: the analyses. `run(command, input)` takes the JSON of the variables v1's Python script starts with and returns the JSON its `result` is, so v1's `read` functions take either engine's output unchanged. `COMMANDS` lists what has moved: Descriptive statistics (`descriptive.rs`), the Graphical summary (`graphical_summary.rs`, with `parts.rs`, v1's shared Python: Python's exact `round`, NumPy's histogram bins, the quartiles and the box), the Normality test (`normality.rs`), the Pareto chart (`pareto.rs`), the Histogram, Boxplot, Individual value plot and Time series plot (`graphs.rs`), the Dotplot and Interval plot (`spread_graphs.rs`) the Scatterplot, Matrix plot and Bubble plot (`relation_graphs.rs`) the Bar chart and Pie chart (`category_graphs.rs`, with Python's `statistics.median` and `stdev`), the 12 control charts with the 8 tests for special causes, stages and known values (`control_charts.rs`) and the Run chart, Chunky-data check and Cause-and-effect diagram (`quality_tools.rs`, with the exact decimal arithmetic of Python's `Decimal` and `int` that finds the measurement increment), capability analysis and summary (`capability.rs`, sharing the summary's charts with `control_charts.rs`), the Probability plot (`probability_plot.rs`, its Weibull fit by `brentq`) and the Distribution plot (`distribution_plot.rs`, with SciPy's own density, distribution, quantile and moment formulas for the 13 distributions and the generic rules of `rv_continuous` and `rv_discrete` at the ends of their support), each a line-by-line translation of its Python, and Calc › Random data and Probability distributions (`calc.rs`), which v1 computes in TypeScript, so they take the arguments of `randomColumns` and `probabilityOf` in `src/tools/probability.ts` and stay in TypeScript in the app until R10. Its tests in `tests/` read the same `src/analyses/references/*.json` as the TypeScript tests.
- `crates/statlab-data`: the worksheet and its files, translated from v1's TypeScript line by line (R5). `js.rs` gives JavaScript's own number and date rules (Number's shortest digits, `toPrecision`, `toFixed`, `Date.UTC`, `trim`, UTF-16 lengths and slices), so cells read and write as in v1; `regional.rs`, `parse.rs` and `format.rs` the regional settings and reading and writing cells; `worksheet.rs` the model and its edits; `formula.rs` the formula language with variables and the super calculator (checked against NIST's NumAcc1 to NumAcc4); `operations.rs` the Data and Calc operations; `history.rs` undo. The files: `delimited.rs` and `files/csv.rs`, `files/detect.rs` (delimiter, decimal separator, date order, and bytes decoded as browsers' TextDecoder does), `files/import_data.rs`, `storage.rs` (the stored worksheet and autosave records), `files/xlsx.rs`, `files/xml.rs` and `files/zip.rs` (translations of read-excel-file and write-excel-file, with fflate's inflate, so workbooks read and write exactly as before), and `files/project.rs` (`.statlab` files, versions 1 and 2) with what it checks: `json.rs` (JSON as `JSON.parse` and `JSON.stringify` read and write it: a number too large is Infinity, a repeated key keeps its first place and last value, integer keys come first), `results/` (the checks of the 21 kinds of saved result), `entries.rs` (the output log), `source.rs` (what a result remembers to run again and its data fingerprint) and `report_settings.rs`. Recipes: `shape.rs` and `settings.rs` (each command's shape of settings and the rules its dialog makes), `recipe.rs` (a recipe found in a text, as v1's fence pattern finds it, each step checked with its defaults, and recipe files written), `recipe_data.rs` (the data a version 2 recipe brings) and `menu_leaves.rs` (the menus' commands, until R8 moves the menus). `commands.rs` runs each of them on JSON in v1's shapes, for the differential tests and, until R8 to R10 bring the interface into Rust, the page; the page does not load them yet. Where they differ from v1, each says so: a lone surrogate (in a JSON escape, a slice or an Excel string) becomes U+FFFD, JSON nesting deeper than 1,000 levels is refused, times are read only in ISO 8601 (V8's `Date.parse` guesses at more), `JSON.parse`'s error messages are not V8's words, and formulas with SIN, COS, LN, LOG10, ^ or a distribution agree with V8 to 12 significant digits, since V8's `Math` functions part from fdlibm's in the last bit. Its tests in `tests/` hold `js.rs` to Node's outputs and the formula language to v1's tests.
- `crates/statlab-report`: StatLab's outputs, translated from v1's TypeScript line by line (R6). `charts/` the charts as lists of shapes and their SVG (`src/charts/`), with `axes.rs`'s ticks and V8's own powers of ten where they are not fdlibm's; `i18n.rs` the interface's words in both languages (`strings.ts`, `translate`, `plural`); `views/` the result views (`resultView`: tables, graphs, readings and glossary for every kind of result, with `resultStrings.ts`'s words, and `results.rs` reading results from JSON); `scripts/` each command's builder with its Show-code Python and its Rust input (`build.run`, `build.rerun`), the 21 readers that check an engine's result (`readers.rs`) and `steps.rs`, which runs a recipe's steps into Output entries (`runAnalysisEntry`, `runSteps`) with the engine given as a function; `writers/` the reports as HTML, Markdown and PDF (with v1's font metrics), notebooks, ZIP files and the downloads' bundle, from `document.rs`'s blocks, with `intl.rs` (`Intl.DateTimeFormat`'s dates in English and Spanish) and `normalize.rs` (Unicode's NFC and NFD); and `examples/` Help › Examples and the file for AI assistants. `run(command, input)` takes and gives JSON in v1's shapes; where text must keep v1's key order (the `ui` words, results and entries) it returns ordered pairs or JSON text. Where it differs from v1, each module says so: dates are read only in ISO 8601 and local time is a fixed offset from UTC the caller gives, a lone surrogate becomes U+FFFD (in its input too, as in the engine's), the pie and probability charts' sines, cosines and logarithms agree with V8's to 12 significant digits, and a message's placeholders fill in the order of their names. Its tests in `tests/`, and its differential tests beside v1's code.
- `crates/statlab-web`: `run`, `commands` and `version` for JavaScript through wasm-bindgen, built five ways: the engine (the default), the worksheet (`--features data`, `src/data/rust/`, statlab-data's commands, with the browser's `localeCompare` and `Intl.Collator` through js-sys so text sorts as in v1), Excel workbooks (`--features excel`, `src/files/rust/`, loaded when one is opened or saved) and the outputs (`--features report`, `src/report/rust/`, statlab-report's commands), and the command line for Node (`--features cli`, `node.rs`, built with wasm-bindgen's `nodejs` target into `src/node/rust/`, which the npx package holds); R8 adds the interface here.
- `crates/statlab-cli`: `statlab` and `statlab mcp` (R7), translated from v1's `cli.ts`, `cliArgs.ts`, `cliData.ts`, `mcp.ts` and `cliStrings.ts` line by line, running statlab-data's recipes and files and statlab-report's steps, views and writers with the engine's `run`. One core over an `Io` trait (files, terminal, clock, locale): `native.rs` for the native programs (`main.rs`; the locale from `sys-locale`, local time from `jiff`), and statlab-web's `cli` feature for the npx package, compiled to WebAssembly for Node (`src/node/rust/`, built by `cargo xtask wasm`) with Node's files, clock and `Intl` (`node.rs`). `locale.rs` stands in for the `Intl` the native programs lack: the decimal mark and date order of every locale ICU knows (`locale_data.rs`, generated from Node 22's ICU by `src/node/cliLocale.differential.test.ts` with `STATLAB_LOCALE_TABLES=1`) and the column order of `Intl.Collator`; that test holds them to Node's `Intl` on random tags. `words.rs` holds the command line's words (v1's `cliStrings.ts`), `texts.rs` the guide and AI files it writes, `args.rs` the arguments, `data.rs` reading data files, `cli.rs` the commands and `mcp.rs` the MCP server (JSON-RPC on standard input and output, no SDK). Where it differs from v1: a file it can't read is described in the system's words rather than Node's, the native programs ignore a locale's extensions (`-u-nu-…`), which Intl reads, and the MCP server answers requests in the order they come. Its tests in `tests/` run the commands on the Help › Examples projects and drive the MCP server; `npm run cli:smoke` runs the packed npx package.
- `xtask`: the build tasks (`wasm`, with a size budget for each WebAssembly file, `licenses` and `cli-release`), in Rust.
- `scripts/rust/cargo.sh`: cargo for npm scripts and build machines (see Deployment).
- The engine in the app: every command's build gives its Rust input beside its Python script (`AnalysisRun.rust`), `runIn` in `src/analyses/types.ts` sends it to the engine, and the browser's worker (`src/engine/engine.worker.ts`) loads the Rust engine on first use; the service worker keeps it with the app and deletes the Python engine's cache of earlier visits. The per-command switch between Python and Rust (`RUST_COMMANDS`) went at M1, once every command had moved. Show code and the examples stay on the Python script; the command line runs the Rust since R7.
- The differential tests: `src/analyses/*.differential.test.ts` run a command in both engines in Node (Python through Pyodide, Rust through `src/node/rustEngine.ts`) on the reference datasets and on 100 seeded random worksheets, and `differences` in `src/engine/differential.ts` reports every number that disagrees beyond 12 significant digits. `src/data/distributions.differential.test.ts` holds the Rust distributions to the TypeScript at over 150,000 points of seeded random parameters (out to 1e±300, and large ones on purpose), and random data value for value; where an ill-conditioned point parts beyond 12 digits (the two languages' exp, ln and pow can differ in the last bit), the Rust value must be one the TypeScript gives for an input agreeing to 12 digits, and that must stay rare; an inverse may also differ where both answers have the same probability (only at subnormal ones), and at large parameters by the cancellation of their ln Γ terms (ε·P ln P, only for the distributions built on ln Γ, and never beyond 1e-6), each tolerance written in the test with its reason. `src/node/rustEngine.test.ts` fails if any command the Rust engine runs has no such test. v1's TypeScript, which R0 to R11 port, is mapped in [docs/v1-code-map.md](docs/v1-code-map.md), and an entry leaves that map when its Rust replacement takes over. The worksheet's Rust runs beside v1's TypeScript in Node through `src/node/rustData.ts`: `src/data/worksheet.differential.test.ts`, `formula.differential.test.ts` and `operations.differential.test.ts`, `src/files/files.differential.test.ts`, `xlsx.differential.test.ts` and `project.differential.test.ts`, and `src/recipes/recipe.differential.test.ts`, on seeded random inputs and the Help › Examples projects damaged thousands of ways (their shared pieces in `src/node/differentialProjects.ts`); `src/node/rustData.test.ts` fails if any of its commands has no such test. The outputs' Rust runs beside v1's TypeScript through `src/node/rustReport.ts`: `src/charts/charts.differential.test.ts` (every chart, on seeded random results out to the largest and smallest doubles), `src/i18n/strings.differential.test.ts` and `resultStrings.differential.test.ts`, `src/analyses/views.differential.test.ts`, `builders.differential.test.ts` (each command's Show-code Python, its Rust input and its file name, byte for byte) and `readers.differential.test.ts` (the readers, entries and steps, on the engine's own outputs and damaged ones), `src/report/report.differential.test.ts` and `reportViews.differential.test.ts` (every Help › Examples project's report in both languages and both regional settings), `src/examples/examples.differential.test.ts` (the examples built end to end, byte for byte) and `src/recipes/aiFile.differential.test.ts`; `src/node/rustReport.test.ts` fails if any of its commands has no such test.

### Conventions

- v1's TypeScript gets fixes only, under the rules in [docs/v1-code-map.md](docs/v1-code-map.md), until each part is ported.
- Statistics follow the Validation plan: reference tests with cited sources first, then the code.
- Keyboard and screen-reader access are part of done. The menus follow the WAI-ARIA menubar pattern; keep focus visible and every control labelled.
- Help › Examples shows everything that works: a phase that adds a Stat or Graph command adds it to one of the examples in `src/examples/`, with notes that explain it (`examples.test.ts` fails until every command is used), and updates any note whose numbers change (`src/node/examples.python.test.ts`). Bump `EXAMPLES_DATE` when the examples change.
- Raise `CLI_VERSION` (`src/node/cliVersion.ts`) whenever the command line or `statlab mcp` changes, since npx never fetches an address again; `cliAddress.test.ts` and `plugin.test.ts` then fail until the guide, the Learn article and the plugin name the new address and version.
- Names follow "Naming and legal"; `menus.test.ts` rejects trademarked names in menu labels.
- Only Rust: new code is Rust. A file in another language needs a row in Architecture's list of what isn't Rust, and your go-ahead. v1's TypeScript and Python only shrink.
- Rust (from R0): the stable toolchain pinned in `rust-toolchain.toml`; rustfmt; clippy with warnings as errors; no `unsafe`; a dependency only with a reason in the commit message; the WebAssembly files kept within size budgets that CI checks. Load the engine's WebAssembly in the worker on first use, as the Python engine is today.
- Translate first: in R0 to R11, port v1's TypeScript faithfully, module by module, keeping its names, structure and order, so each pull request can be read side by side with the code it replaces; refactor into idiomatic Rust only after M3. v1's Python engine is the exception: its Rust is new numerics, held to the reference tests.
- Parallel ports: once R1 is in, commands with their own reference tests can be ported by several agents at once, one command each, every one passing its differential tests before it switches. That spends a burst of tokens, so Claude asks before each such run.
- During R0 to R11, a command switches from Python to Rust only when it passes its reference and differential tests (Validation plan), one command at a time, so statlab.cc never loses a feature. No new features until M3, only fixes; file formats, the result shapes stored in projects, recipes, URLs, command-line arguments and MCP tools stay compatible.
- Effort and model follow the table in "Building it with Claude", including handing the hardest math and reviews to Fable 5.2 or a fresh reviewer.
- The user guide describes every working feature. Any change a user can see updates `src/guide/guide.en.md` and `guide.es.md` in the same commit; tests require both to have the same sections, with an explicit `{#id}` on every heading.
- Check user-facing changes in a real browser (Playwright with the preinstalled Chromium until R11, then the Rust end-to-end tests driving the same Chromium), not only in jsdom: several bugs (download names, autosave on reload, dialog focus) only showed up there.
- Work on a feature branch in small, focused commits. Merge to `main` through a pull request every three build sessions, or sooner at a major build (such as the end of a phase), once CI and the Cloudflare preview look right. Between merges, push each build to the branch.

### Progress

- [x] v1 (2 to 3 December 2026): live at statlab.cc in English and Spanish with the worksheet, project files, CSV and Excel import and export, the Data and Calc menus, the super calculator, 34 Stat and Graph commands checked against published references, live results, reports, Show code as notebooks, the Learn site, recipes, the file for AI assistants, Help › Examples, the command line, `statlab mcp` and the Claude Code plugin. Its history is in git.
- [x] Plan and R0 groundwork (4 December 2026): the Rust plan; Leptos confirmed by a trial (see Open decisions); Workers Builds checked (it has no Rust, so the build installs it, see Deployment); the cloud environment installs the WebAssembly target and wasm-bindgen-cli.
- [x] R0 (5 December 2026): the Cargo workspace (`statlab-core`, `statlab-engine`, `statlab-web`, `xtask`); CI with rustfmt, clippy, the Rust tests and the WebAssembly build with its size budget; Workers Builds installing Rust (`scripts/rust/cargo.sh`); the Rust engine in the browser's worker beside Python, with a switch per command, and the Pareto chart the first command to run in Rust; the differential test harness, which caught a planted off-by-one that the reference datasets missed; the menus' phase labels on this plan.
- [x] R1a (5 December 2026): the seeded generator, the special functions, the 13 distributions and their samplers in `statlab-core`, run in the engine as `calc.random` and `calc.distributions` and held to v1's TypeScript by differential tests; they found that `BINOMINV` and `POISSONINV` searched for minutes past 2^53, and the gate review that very large parameters gave wrong numbers; fixed in both languages, so a function that does not converge or would keep fewer than about 6 digits gives a missing value, the inverse searches are bounded, Random data refuses parameters too large to sample, and `COMBIN` stops once past the largest double.
- [x] R1b (5 December 2026): more of the numerical core in `statlab-core`, translated from what v1's Python uses: NumPy's pairwise sums and CPython's `lgamma` (bit for bit in the native tests), `erfc`, SciPy's `brentq` step for step (it reproduces the probability plot's Weibull fits), Gauss-Legendre quadrature for v1's d2 and d3 (12 digits against both v1 and the exact values), `c4`, and v1's mean, standard deviation and least-squares line (NIST's certified Norris fit). v1's Python uses no optimizer beyond root finding, so optimization comes with the first analysis that needs one (P6). These run in the engine as the commands that use them move (R2 to R4), which add the rest they need (listed in docs/v1-code-map.md). The gate review also made a value too uncertain to tell from 0 give no value rather than 0 (a Poisson with mean 3e17). Next: R2.
- [x] R2 (7 December 2026): Descriptive statistics, the Graphical summary, the Normality test and the statistics behind every Graph command but the Probability and Distribution plots (R4) run in Rust: the Histogram, Boxplot, Individual value plot, Time series plot, Dotplot, Interval plot, Scatterplot, Matrix plot, Bubble plot, Bar chart and Pie chart, each a line-by-line translation of its Python, held to its reference tests and to Pyodide on the references and seeded random worksheets to 12 significant digits. `statlab-core` gained what they use from SciPy and Python (`skew`, `kurtosis`, `log_ndtr`, Student's t, `binom.cdf`, NumPy's quantile and median, Python's `round`, `statistics.median` and `stdev`). The engine was built for size from the core graphs on (opt-level "z"), and plain loops instead of iterator chains kept it at 294 KB (125 KB gzipped). The gate review (Opus 5.5 at xhigh, since Fable 5.2 had reached its usage limit) found no errors in the math and checked the numerics against SciPy and mpmath; it found that v1's Python stacked dotplot values past 2^31 widths together (Pyodide's int is 32 bits; fixed with int64), that the Rust gave bars where the Python raises on data too close to 0 or too far apart (now an error), and that skewness and kurtosis near 0 part by a few ulps of their terms in WebAssembly (a written 1e-12 tolerance, with symmetric datasets in the differential tests). Next: R3.
- [x] R3 (7 December 2026): the 12 control charts (Xbar-R, Xbar-S, Xbar, R, S, I-MR, I, MR, P, NP, C and U) with the 8 tests for special causes, stages and known values, the Run chart, the Chunky-data check and the Cause-and-effect diagram run in Rust (`control_charts.rs`, `quality_tools.rs`), each a line-by-line translation of its Python, held to its reference tests and to Pyodide on the references, sequences built to set off every test, and seeded random worksheets with every chart and setting, to 12 significant digits (subgroups above 2,000 values within c4's own error, a written 1e-12·n). The Chunky-data check finds the measurement increment with exact decimal arithmetic, as Python's `Decimal` and `int` do; that and serde's code for the inputs took the engine to 365 KB (149 KB gzipped). The gate review (Opus 5.5 at xhigh, since Fable 5.2 had reached its usage limit) found no errors in the limits, the estimates of σ, the 8 tests or the runs tests; it found that the Rust worked out, and could refuse, the data of a name given twice where Python's dict keeps only the last (now the same), that a subgroup mean whose sum overflows gave a point where Python's `math.fsum` raises, and that an increment past the largest double gave none where Python's is infinite (both now as in Python), and that stages out of order or too few subgroup sizes, which the app never sends, crashed the Rust (now refused). It also noted that v1's Test 3 flags the 6th point of a rising or falling run (5 increases) while some sources say Minitab flags the 7th; that is v1's own rule, kept until a Minitab run settles it. Next: R4.
- [x] R4 and M1 (7 December 2026): capability analysis and summary (`capability.rs`), the Probability plot (`probability_plot.rs`) and the Distribution plot (`distribution_plot.rs`) run in Rust, each a line-by-line translation of its Python, held to its reference tests (Montgomery's piston rings, the e-Handbook's capability example, Lawless's Weibull fit of the ball bearings, and textbook areas of the 13 distributions) and to Pyodide on the references and seeded random worksheets to 12 significant digits, with tolerances written in the tests where SciPy's own rounding is the difference: the normal fit's percentiles within 1e-12 of the terms they add, and the Distribution plot's grids and densities at subnormal points and where a Poisson's terms cancel. `statlab-core` gained SciPy's `ndtr`, the regularized incomplete gamma and beta functions and Loader's binomial pmf, which keeps its digits at n = 1,000 where v1's lost 1e-12. **M1: every Stat and Graph command runs in Rust, and the app no longer downloads Python**: the worker loads only the Rust engine (437 KB, 178 KB gzipped), the service worker keeps it with the app and deletes the Python engine's cache, the status bar's Python indicator is gone, and Pyodide moved out of `public/` to `node_modules/.statlab/`, where only the tests, the examples and the command line's smoke test use it. Checked in Chromium: four analyses, offline too, with no request for Pyodide. The gate review (Opus 5.5 at xhigh, since Fable 5.2 had reached its usage limit) found that the Anderson-Darling p-value, whose fitted curve turns up again past A*² ≈ 153, gave large p-values to very large statistics (now below 0.005 from A*² = 10 on, in v1's Python too); that the Distribution plot's tails and quantiles lost digits or gave none for shapes past about 10⁴ and below 0.1 (a gamma of shape 0.01, a Poisson of mean 10⁷), now `incomplete.rs`; that shading a range of counts by probability listed every count, so integers from 0 to 10⁹ ran out of memory (now found by halving, in about 60 steps); and that v1's Python squared integer ranges in 32 bits on Pyodide, so 0 to 50,000 got a negative variance (now int64, as the Rust). Next: R5.
- [x] R5 (7 December 2026): the worksheet and its files in Rust, in a new crate, `statlab-data`, each module a line-by-line translation of v1's TypeScript: JavaScript's number and date rules, the regional settings, reading and writing cells, the worksheet and its edits, the formula language with the super calculator (NIST's NumAcc1 to NumAcc4), the Data and Calc operations, undo, CSV and delimited text with the detection of delimiter, decimal separator, date order and encoding, the stored worksheet and autosave, Excel workbooks (translations of read-excel-file and write-excel-file with fflate's inflate, replacing the plan's calamine and rust_xlsxwriter, so files read and write exactly as before), `.statlab` project files (versions 1 and 2) with the checks of every kind of saved result, the output log and the report settings, and recipes (versions 1 and 2) with every command's shape of settings and its dialog's rules. Differential tests hold each to v1 in Node on seeded random inputs and on the Help › Examples projects damaged thousands of ways, and agree to the last bit, with the differences each module notes (formulas with SIN, COS, LN, LOG10, ^ or a distribution to 12 digits, since V8's `Math` parts from fdlibm's in the last bit; lone surrogates; JSON nesting past 1,000 levels; times outside ISO 8601; `JSON.parse`'s own error words). They found three bugs in v1, fixed in v1 too: MIN, MAX and RANGE, and files and graphs of more than about 100,000 rows, overflowed the call stack (`Math.max(...values)`), and a row list past 2^53 looped for ever. The gate review (Opus 5.5 at xhigh, since Fable 5.2 had reached its usage limit) found no translation errors in what it fuzzed (recipe fences, JSON, number formats, ZIP and inflate against fflate, damaged projects and workbooks) and two defects: MEDIAN over a NaN (`MOD` of an infinity) crashed the Rust's sort and gave v1 whatever value its sort left in the middle (now a missing value in both), and a 102-byte ZIP64 directory claiming 4 billion entries ran the Rust's Excel reader out of memory where v1 hangs for minutes (now it stops at the first entry past the data, with v1's message). It also noted documented differences that matter once the page runs the Rust (R10): an Output entry dated in a form V8 guesses at but ISO 8601 does not allow (`2026-12-07 10:00:00`) is skipped rather than kept, Excel dates without an offset read as UTC rather than local time, and formula names with combining marks (Devanagari) split differently; English and Spanish are unaffected. The page still runs the TypeScript, which leaves as the interface moves to Rust (R8 to R10). Next: R6.
- [x] R6 (8 December 2026): StatLab's outputs in Rust, in a new crate, `statlab-report`, each module a line-by-line translation of v1's TypeScript: the charts as shapes and SVG, the interface's words, the result views of all 22 kinds of result, each command's builder with its Show-code Python and its readers, the steps of a recipe, the reports as HTML, Markdown and PDF, notebooks, ZIP files and downloads, Help › Examples and the file for AI assistants. Four agents ported the views, the builders, the writers and the examples in parallel after the charts; wired together, the Rust builds the Help › Examples projects end to end, byte for byte as v1 does, and writes their reports with its own views as v1 writes them, in both languages and both regional settings. Differential tests hold each part to v1 in Node on seeded random inputs, damaged results and the examples, exactly but where V8's sine, cosine and logarithm part from fdlibm's in the last bit (the pie chart, the probability plot, and the views that draw them, to 12 significant digits). They found bugs in v1, fixed in v1 too: tick marks looped for ever on values a unit in the last place apart, the smallest subnormals and NaN, and gave none on ranges below 1e-100; the bubble plot's Show code broke on a group column whose name held "GROUPS"; a title, file name or author with `$&` came out as a placeholder in reports and notebooks; and the capability summary's plot description read "{lsl} to {usl}". The outputs' WebAssembly is 2,318 KB (869 KB gzipped), which R10 can split or load in parts. The gate review (Opus 5.5 at xhigh, since Fable 5.2 had reached its usage limit) found that the Rust views refused a saved result with an extra statistic that is not a number, which v1 shows (now read as v1 reads them); that a lone surrogate anywhere in the input made the engine and the outputs refuse it (now U+FFFD, as statlab-data reads one); and, in both languages, that tick marks recursed until the stack ran out on a range given the wrong way round and found no ticks from one end of the doubles to the other (a summary plot of the largest double crashed the Rust), that a clipped line could break in two where its segments met (a + 1·(b − a) is not always b), that a distribution plot saved with too few parameters drew "NaN" or threw (now refused when the project opens); all fixed in both, with tests; and that a PDF table of about 130,000 rows overflowed v1's call stack (now a fold). Next: R7.
