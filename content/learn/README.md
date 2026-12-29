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
`time-series`, `multivariate`, `predictive`, `graphs`, `data`, `improvement`, `reference`.

## Body

Plain Markdown with `##` and `###` headings (the title is the page's only `#`). Tool articles
follow this outline; topic guides may use their own.

1. An opening paragraph that answers "what is it?" in two to four sentences.
2. `## In plain words` (`## En palabras sencillas`): what the tool is for, the question it answers
   and how to read its answer, told through an everyday situation, for someone who has never
   studied statistics. Every article has it, topic guides too, right after the opening paragraph.
3. `## When to use it` (Spanish: `## Cuándo usarla` or `## Cuándo usarlo`)
4. `## How it works` (`## Cómo funciona`)
5. `## Example` (`## Ejemplo`): an original situation at a plant or lab, with data and worked numbers.
6. `## How to read the results` (`## Cómo interpretar los resultados`), read twice: first
   `### In plain words` (`### En palabras sencillas`), the example's own numbers and what to do
   next, then `### The details` (`### Los detalles`), for the specialist.
7. `## Common mistakes` (`## Errores comunes`)
8. `## Frequently asked questions` (`## Preguntas frecuentes`): three to five `###` questions,
   each followed by its answer. Search engines read these as an FAQ.

The plain words use short sentences, no formulas and no symbols (no Greek letters, ±, =, <,
superscripts or subscripts: write units in words), and avoid the specialist's terms (hypothesis,
null, variance, degrees of freedom, residual, parameter and the like). A term they need, such as
p-value, confidence, standard deviation, median, control limit or power, is explained in the same
sentence where it first appears in that section. `crates/statlab-site/src/plain_words.rs` checks
all of this for every article in both languages, with the same rules as the results' In plain
words (`statlab_report::views::plain`).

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
| `control` | `y` (points), `center`, `ucl`, `lcl` (numbers, or arrays for limits that vary), optional `x` labels, `xLabel`, `yLabel`. Points beyond the limits show in red. Optional `flags`: one entry per point, `null` or a short label such as `"2"` (the special-cause test that point fails), drawn with the label above it, orange when the point is inside the limits: only a point past a limit is red. The first chart of an article with an orange point gets a line below it that says what orange means. Optional `limitNames`: two names for the limits in place of UCL and LCL. Optional `divider`: the last point before a dashed vertical line, with optional `phases`: two labels for the two sides (`["Baseline", "After the change"]`). Optional `yMin`, `yMax`: the least range the y axis shows. |
| `run` | `y`, optional `center` (default: the median), `xLabel`, `yLabel`. |
| `histogram` | `values`, optional `bins`, `lsl`, `usl`, `target`, `xLabel`, `xMin` and `xMax` (the least range the x axis shows), `normal` (`true` for a normal curve fitted to the values, or `{ "mean": 10, "sd": 0.2 }`), `markers` (labelled lines: `[{ "value": 10, "label": "μ" }]`). |
| `curve` | A normal curve: `mean`, `sd`, optional `from` and `to` (the area between them is shaded and labelled with its probability; leave one out for a tail), `xMin` and `xMax` (default: the mean ± 4 sd), `xLabel`, `yLabel`. |
| `pareto` | `categories`, `counts` (largest first), optional `yLabel`. |
| `bar` | `categories`, `values`, optional `yLabel` and `lines` (labelled lines to judge the bars against, such as a limit or a target: `[{ "value": 60, "label": "Takt 60 s" }]`). A no-break space in a category keeps two words on one line. |
| `scatter` | `x`, `y`, optional `fit: true` for a least-squares line, `xLabel`, `yLabel`. |
| `lines` | `x` (labels; when they are all numbers in one unit, each point sits at its number), `series`: `[{ "name": "...", "y": [...] }]`, `xLabel`, `yLabel`. |
| `boxplot` | `groups`: `[{ "name": "...", "values": [...] }]`, `yLabel`. |

````
```chart
{"type": "control", "title": "Individuals chart of fill weight", "y": [500.2, 499.8, 501.1], "center": 500.1, "ucl": 502.3, "lcl": 497.9, "xLabel": "Bottle", "yLabel": "Weight (g)"}
```
````

### Demos

A fenced block marked `demo` holds a small JSON description of an interactive chart: the reader
moves a slider and the chart, its numbers and a sentence that explains them change at once. The
build draws the demo with its starting settings, so the page reads correctly without
JavaScript (the sliders stay hidden); a small script, loaded only on pages with a demo, then
shows the sliders. The data are simulated from a fixed seed, so every reader sees the same
chart and the numbers you quote in the text match it.

Every demo needs `type` and a `title` (shown above the chart and read out by screen readers).
Labels and units are optional; the demo's own words (slider names, the sentence) come in the
page's language. Settings in *italics* below are where the sliders start; leave them out to
start at the default.

| `type` | Shows | Settings (default) |
| --- | --- | --- |
| `control-shift` | An individuals chart: 25 baseline points set the limits (X̄ ± 3·MR̄/1.128), then 25 new points move with the sliders. Points that fail tests 1, 2 or 3 are marked and named: red past a limit, orange inside the limits. A key under the chart says so. | `mean` (50), `sigma` (2, more than 0), `unit`, `xLabel`, `yLabel`, `seed`; *`shift`* in σ (0, from −3 to 3 in steps of 0.1), *`spread`* as a multiple of σ (1, from 0.5 to 2.5 in steps of 0.1), *`drift`* in σ per point (0, from 0 to 0.2 in steps of 0.01) |
| `xbar-subgroup` | An Xbar chart of 20 baseline subgroups and 10 after a shift; the slider sets the subgroup size n, and the limits use A₂ and d₂ for that n. | `mean` (10), `sigma` (1, more than 0), `shift` in σ (1, from −3 to 3, not 0), *`n`* (2, whole number from 2 to 10), `unit`, `xLabel`, `yLabel`, `seed` |
| `capability` | A histogram of 125 parts against the specification, with Cp, Cpk, Pp, Ppk and the expected parts per million out of specification. Sliders: the process mean and σ. | `lsl` (9), `usl` (11), `target` (midway), *`mean`* (the target, between `lsl` and `usl`), *`sigma`* (tolerance/8, from tolerance/24 to tolerance/3), `unit`, `xLabel`, `seed` |
| `normal-area` | A normal curve with the area between two bounds shaded and its probability. Sliders: mean, σ and the two bounds. | *`mean`* (0), *`sd`* (1), *`lower`* (mean − sd), *`upper`* (mean + sd), `min` and `max` (the axis and slider range; default: mean ± 4 sd), `unit`, `xLabel` |
| `sample-means` | 400 means of samples of size n from a skewed (exponential) population, with the normal curve the central limit theorem predicts and the standard error σ/√n. | `mean` (10, more than 0; σ equals the mean), *`n`* (1, whole number from 1 to 50), `unit`, `xLabel`, `seed` |
| `correlation` | 50 points whose correlation is exactly r, with the least-squares line, r and R². | *`r`* (0.5, from −0.95 to 0.95 in steps of 0.05), `xLabel` ("X"), `yLabel` ("Y"), `xMean` (0), `xSd` (1), `yMean` (0), `ySd` (1), `seed` |

`seed` is a whole number that picks a different simulated data set; the defaults were chosen so
each demo starts with a clear picture, so change it only with a reason (and check the chart).
The `capability` and `normal-area` sliders choose their own steps from the range, fine enough
that every slider starts exactly at the value you give (`"lower": -1.96` gives steps of 0.02).

````
```demo
{"type": "capability", "title": "Shaft diameter against its specification", "lsl": 24.95, "usl": 25.05, "unit": "mm", "xLabel": "Diameter (mm)"}
```
````

The build fails, naming the demo by its number on the page, when a demo has an unknown `type`,
a setting its type does not take, or a value its slider cannot start at (`demo 2: "shift" must
be a number from -3 to 3 in steps of 0.1`).

## Quizzes, exercises and paths

Learning by doing lives beside the articles, in JSON files with both languages side by side:
every text is `{ "en": "...", "es": "..." }`. The build stops and names the file when a field is
missing or unknown, a question has no right answer, a number does not parse, something points to an
article, exercise or example that does not exist, or a trademark slips in. The pages read without
JavaScript (the answers sit in a closed list); the `learn` WebAssembly then marks the answers and
keeps the progress in the reader's browser.

### Quizzes: `quizzes/<article id>.json`

Three to five questions at the end of that article. Every article on a path has one.

```json
{ "questions": [
  { "text": { "en": "One point is above the upper limit. What do you do first?", "es": "..." },
    "options": [
      { "right": true, "text": { "en": "Look for what changed at that hour", "es": "..." }, "why": { "en": "...", "es": "..." } },
      { "text": { "en": "Widen the limits", "es": "..." }, "why": { "en": "...", "es": "..." } }
    ] },
  { "text": { "en": "How many parts per hour is that?", "es": "..." },
    "answer": 96, "tolerance": 0.5, "unit": { "en": "parts", "es": "piezas" },
    "why": { "en": "...", "es": "..." }, "hint": { "en": "...", "es": "..." },
    "traps": [{ "value": 160, "why": { "en": "...", "es": "..." } }] }
] }
```

- A question has options, one or several of them `right`, or a number with its `tolerance`.
- Every option says why it is right or wrong; that is where the teaching happens. A number says why
  it is right, gives a `hint` for any other number and names the `traps`: wrong numbers people really
  reach, and what they come from.
- Ask about a small situation and what to do in it. No trick questions, no "all of the above", no
  definitions to recite, and don't let the right answer be the longest one.

### Exercises: `exercises/<id>.json`

A plant situation with its data, at `/learn/practice/<slug>/`. The build writes the data as a
`.statlab` file, which the page's button opens in StatLab, and as CSV.

| Field | What it is |
| --- | --- |
| `slug`, `title`, `description` | As in an article's front matter, in both languages |
| `article` | The id of the article that teaches its tool |
| `story`, `task` | The situation and the question, in Markdown |
| `columns` | `[{ "key": "new", "name": { ... }, "values": [47.6, 42.3] }]`; for text, `"text": true` and the values, or `{ "en": [...], "es": [...] }` |
| `run` | What to do in StatLab, a step an item, in Markdown; `{menu:stat.basic.two-t}` becomes the command's menu path |
| `steps` | The same as [recipe](https://statlab.cc/learn/recipes/) steps, `[{ "command": "...", "settings": { "first": "$new" } }]`, a column named by its key as `$key` |
| `questions` | As in a quiz, at least one number and one decision. Each number also has `from`, the place in the engine's result that holds it: `1:/estimates/0/p` is step 1's result, then a JSON pointer; `100*1:/...` multiplies it, `1+1:/...` adds 1, and `en place \| es place` when the languages order their groups differently |
| `givens` | Numbers the solution takes from the story or works out from others, as written |
| `plain`, `details` | The worked solution read both ways, by the rules of In plain words and The details |

`xtask/src/practice.rs` runs the steps in the engine and fails when an answer is not the engine's, when
the solution quotes a number no result shows (and `givens` does not list), or when its plain words are
not plain. Run `cargo test -p xtask practice`.

### Paths: `paths/<id>.json`

`order` (its place in the list), `slug`, `title`, `description`, `who` it is for, `belt` when it covers
the topics of a belt's course (the page then says it is not a certification), `modules` and `final`:

```json
"modules": [{ "title": { ... }, "why": { ... },
  "steps": [{ "article": "what-is-spc" }, { "exercise": "i-mr-bath-ph" }, { "example": "shaft-diameters" }] }],
"final": [{ "quiz": "what-is-spc", "question": 1 }]
```

The final check takes questions from the quizzes of the path's own articles, numbered from 1.

## Writing

- Original words and data. Do not copy text, tables or datasets from books, manuals or other
  sites; examples are made-up situations with numbers you generate.
- Check every number: compute it (Python with NumPy, or StatLab itself) rather than writing it
  from memory.
- Plain, direct language: short sentences, second person, no hype. American English; Spanish
  for Latin America, with "tú", and the terms the app uses (gráfica de control, capacidad de
  proceso, sistema de medición).
- Trademarks stay out: say "dominant-cause search", "measurement agreement plot", "capability
  summary", "random forest", and do not name other statistics software.
