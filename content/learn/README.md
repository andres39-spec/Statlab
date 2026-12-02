# Learn articles

The articles at statlab.cc/learn/ (English) and statlab.cc/es/aprende/ (Spanish): one or more
for every StatLab tool, plus topic guides such as "SPC explained". They are plain Markdown, so
anyone can fix, add or translate one. `npm run build` turns them into static pages, with the
site's header, an "In StatLab" box for the tools a page covers, links between articles, a
sitemap and structured data for search engines.

## Files

- `en/<id>.md` and `es/<id>.md`: the same article in each language, under the same file name
  (the article's id). Every article exists in both languages.
- The id is lowercase words and hyphens: `xbar-r-chart`, `what-is-spc`.

## Front matter

Each file starts with these lines, one `key: value` per line:

```
---
title: Xbar-R chart: how to make and read one
description: What an Xbar-R chart shows, how its limits are calculated, a worked example with 20 subgroups, and the mistakes to avoid.
slug: xbar-r-chart
category: control-charts
tools: stat.control-charts.subgroups.xbar-r
related: xbar-s-chart, i-mr-chart, control-charts-explained, special-cause-tests
updated: 2026-12-02
---
```

| Key | What it is |
| --- | --- |
| `title` | The page title and heading, at most 65 characters. Put the words people search for first. |
| `description` | The search-result snippet: one or two plain sentences, 120 to 160 characters. |
| `slug` | The address: `/learn/<slug>/` in English, `/es/aprende/<slug>/` in Spanish. Lowercase letters, digits and hyphens; Spanish words in Spanish files (`grafica-xbarra-r`). |
| `category` | One of the categories below. |
| `tools` | The menu commands the article covers, by dotted id (as in `src/app/menus.ts`), separated by commas. Empty for a topic guide. The page shows where each one is in the menus and whether it works yet. |
| `related` | Three to six other article ids, separated by commas, shown under the article. |
| `updated` | The date of the last real change, `YYYY-MM-DD`. |

Categories: `spc`, `control-charts`, `capability`, `msa`, `quality-tools`, `dominant-cause`,
`basic-statistics`, `hypothesis-tests`, `anova`, `regression`, `doe`, `power`, `reliability`,
`time-series`, `multivariate`, `predictive`, `graphs`, `data`, `improvement`.

## Body

Plain Markdown with `##` and `###` headings (the title is the page's only `#`). Tool articles
follow this outline; topic guides may use their own.

1. An opening paragraph that answers "what is it?" in two to four sentences.
2. `## When to use it` (Spanish: `## Cuándo usarla` or `## Cuándo usarlo`)
3. `## How it works` (`## Cómo funciona`)
4. `## Example` (`## Ejemplo`): an original situation at a plant or lab, with data and worked numbers.
5. `## How to read the results` (`## Cómo interpretar los resultados`)
6. `## Common mistakes` (`## Errores comunes`)
7. `## Frequently asked questions` (`## Preguntas frecuentes`): three to five `###` questions,
   each followed by its answer. Search engines read these as an FAQ.

Do not write an "In StatLab" section: the page adds one from the `tools` line.

### Links

- To another article: `[control charts](learn:control-charts-explained)`, by id. The build
  links to the article in the same language and fails if the id does not exist.
- To the app: `[open StatLab](app:)`.
- Other sites: full `https://` links, only to sources worth citing (such as the NIST/SEMATECH
  e-Handbook of Statistical Methods).

### Formulas

Write formulas in plain text with Unicode symbols (x̄, R̄, σ̂, √, ≤, ±, ², subscripts such as
A₂). Put a formula on its own in a fenced block marked `formula`:

````
```formula
UCL = x̄̄ + A₂R̄
```
````

### Charts

A fenced block marked `chart` holds a small JSON description, which the build draws as an
SVG chart. Give every chart a `title` (read out by screen readers). Types:

| `type` | Fields |
| --- | --- |
| `control` | `y` (points), `center`, `ucl`, `lcl` (numbers, or arrays for limits that vary), optional `x` labels, `xLabel`, `yLabel`. Points beyond the limits show in red. Optional `flags`: one entry per point, `null` or a short label such as `"2"` (the special-cause test that point fails), drawn in red with the label above it. Optional `divider`: the last point before a dashed vertical line, with optional `phases`: two labels for the two sides (`["Baseline", "After the change"]`). Optional `yMin`, `yMax`: the least range the y axis shows. |
| `run` | `y`, optional `center` (default: the median), `xLabel`, `yLabel`. |
| `histogram` | `values`, optional `bins`, `lsl`, `usl`, `target`, `xLabel`, `xMin` and `xMax` (the least range the x axis shows), `normal` (`true` for a normal curve fitted to the values, or `{ "mean": 10, "sd": 0.2 }`), `markers` (labelled lines: `[{ "value": 10, "label": "μ" }]`). |
| `curve` | A normal curve: `mean`, `sd`, optional `from` and `to` (the area between them is shaded and labelled with its probability; leave one out for a tail), `xMin` and `xMax` (default: the mean ± 4 sd), `xLabel`, `yLabel`. |
| `pareto` | `categories`, `counts` (largest first), optional `yLabel`. |
| `bar` | `categories`, `values`, optional `yLabel`. |
| `scatter` | `x`, `y`, optional `fit: true` for a least-squares line, `xLabel`, `yLabel`. |
| `lines` | `x` (labels), `series`: `[{ "name": "...", "y": [...] }]`, `xLabel`, `yLabel`. |
| `boxplot` | `groups`: `[{ "name": "...", "values": [...] }]`, `yLabel`. |

````
```chart
{"type": "control", "title": "Individuals chart of fill weight", "y": [500.2, 499.8, 501.1], "center": 500.1, "ucl": 502.3, "lcl": 497.9, "xLabel": "Bottle", "yLabel": "Weight (g)"}
```
````

## Writing

- Original words and data. Do not copy text, tables or datasets from books, manuals or other
  sites; examples are made-up situations with numbers you generate.
- Check every number: compute it (Python with NumPy, or the functions in
  `src/data/distributions.ts`) rather than writing it from memory.
- Plain, direct language: short sentences, second person, no hype. American English; Spanish
  for Latin America, with "tú", and the terms the app uses (gráfica de control, capacidad de
  proceso, sistema de medición).
- Trademarks stay out: say "dominant-cause search", "measurement agreement plot", "capability
  summary", "random forest", and do not name other statistics software.
