# CLAUDE.md — Statlab

Free, open-source statistics for quality engineers. Runs entirely in the browser:
no backend, no accounts, and user data never leaves the machine.

## Product

- A desktop-style web app with a menu bar (**Stat**, **Graph**, later **Data** and
  **Calc**) over a worksheet and an output pane, the layout quality engineers
  already know from commercial stats packages.
- Audience: quality, manufacturing and process engineers (SPC, capability, MSA,
  hypothesis tests, DOE). Clarity and correct numbers beat breadth.
- Results must match established references (R, NIST StRD, textbook examples)
  within stated tolerances. A wrong p-value is a critical bug.

## Stack

- Vite + React + TypeScript (strict), npm, Node 22 (see `.nvmrc`).
- Plain CSS with custom properties for now; no UI framework until one is needed.
- Tests: Vitest (added in Phase 0, session 2).
- Hosting: Cloudflare Pages via its Git integration. Cloudflare builds and deploys
  on push; GitHub Actions only runs CI checks. Vite `base` stays `/`.
  Production: https://statlab.cc (`www.statlab.cc` redirects to it).

## Architecture rules

- `src/stats/`: pure TypeScript statistics engine. No React, no DOM. Every
  function is deterministic and unit-tested against reference values.
- `src/charts/`: chart rendering. The charting library is decided in Phase 3.
- `src/app/`: shell, menus, dialogs, worksheet, output pane.
- Menu entries are data (`src/app/menus.ts`), so adding an analysis means adding
  an entry plus its dialog, not editing the menu component.
- Heavy computation goes in a Web Worker once anything takes more than ~100 ms.

## Commands

- `npm run dev`: local dev server
- `npm run build`: typecheck + production build into `dist/`
- `npm run lint`: ESLint
- `npm run typecheck`: `tsc` with no emit
- `npm test`: Vitest (from Phase 0, session 2)

CI (`.github/workflows/ci.yml`) runs install, typecheck, lint, build (and test
once it exists) on every push and PR. Don't merge red CI.

## Working conventions

- Work on a feature branch, small focused commits, push when the build passes.
- Before committing: `npm run typecheck && npm run lint && npm run build`.
- Each statistical function gets tests with cited reference values (source in a
  comment: R command, NIST dataset, or book and page).
- No new runtime dependency without a short justification in the commit message.
- Keep the UI accessible: keyboard-operable menus and dialogs, visible focus,
  labelled inputs.

## Roadmap

### Phase 0: Foundation
- Session 1: Vite + React + TS scaffold, app shell with Stat and Graph menus
  (placeholder entries), GitHub Actions CI, Cloudflare Pages deploy.
- Session 2: Vitest, `src/stats/` skeleton with first tested functions (mean,
  variance, quantiles), dialog component pattern, output pane.

### Phase 1: Worksheet
- Editable grid, paste from Excel/Sheets, CSV import/export, numeric/text/date
  columns, missing values, column naming. Session saved to local storage.

### Phase 2: Basic statistics
- Descriptive statistics, normality tests (Anderson–Darling, Shapiro–Wilk),
  1-sample/2-sample/paired t, 1 and 2 proportions, confidence intervals,
  1-variance and 2-variance tests.

### Phase 3: Graphs
- Choose charting approach. Histogram, boxplot, normal probability plot,
  scatter, time series, Pareto. Export PNG/SVG.

### Phase 4: Control charts (SPC)
- I-MR, Xbar-R, Xbar-S, P, NP, C, U. Nelson/Western Electric run rules,
  stages, historical limits.

### Phase 5: Process capability
- Normal capability (Cp, Cpk, Pp, Ppk, PPM), capability sixpack-style
  summary, then non-normal (Box-Cox, Johnson, Weibull).

### Phase 6: Measurement systems analysis
- Gage R&R crossed (ANOVA and Xbar-R methods), nested, attribute agreement.

### Phase 7: ANOVA, regression, DOE
- One-way/two-way ANOVA, multiple comparisons, linear regression with
  diagnostics, 2-level factorial designs.

## Status

- [ ] Phase 0, session 1
