# StatLab for Claude Code

[StatLab SPC](https://statlab.cc) is a free, open-source statistics app for quality work: control
charts with the tests for special causes, process capability, histograms, boxplots, Pareto charts,
probability plots and more, with reports. This plugin lets Claude Code run StatLab on your computer.
Claude asks what you want to find out and for your data, runs the analyses with StatLab, writes the
report and a StatLab project, and explains the results, quoting StatLab's numbers.

## Install

```
claude plugin marketplace add andres39-spec/Statlab
claude plugin install statlab@statlab
```

Inside Claude Code, the same is `/plugin marketplace add andres39-spec/Statlab`, then
`/plugin install statlab@statlab`. The plugin needs [Node.js](https://nodejs.org/) 22 or later. The
first time Claude uses it, it downloads StatLab's command line from statlab.cc, and the Python
packages StatLab computes with (NumPy and SciPy, checked against their published hashes).

## Use

Ask Claude with your question and your data file, for example: *"Use StatLab: is lathe 3 capable of
25.00 ± 0.05 mm? The diameters are in lot-12.csv."* Claude reads StatLab's guide, asks what it still
needs, checks the analyses and runs them. You get the report (PDF, web page or Markdown) and a
`.statlab` project, which opens at [statlab.cc](https://statlab.cc) with **File › Open project…**,
where you can see, change and add to every result.

The plugin gives Claude four tools:

- **get_guide**: how to interview you, which analyses answer which question, and the project format.
- **describe_data**: a data file's columns, their types and summary statistics.
- **check_recipe**: checks the analyses against the data and names every problem.
- **run_recipe**: runs them and writes the report, the project and the Python code as a notebook.

## Your data

StatLab reads your data files on your computer. From a file, Claude gets the column names, types
and summary statistics and the report's text, never the values themselves. Anything you paste into
the conversation goes to the company that runs your AI app, as with any conversation; whether you may
share your data is up to your organization's rules.

## Updates

Auto-update is off for this marketplace unless you turn it on in `/plugin` › Marketplaces. To update
by hand:

```
claude plugin marketplace update statlab
claude plugin update statlab@statlab
```

## En español

Instala con los mismos comandos y pídele a Claude que use StatLab con tu pregunta y tu archivo de
datos. Para reportes en español, pídeselo a Claude: cada herramienta acepta el idioma `es`.

## More

- [How to use StatLab: Connect an AI app](https://statlab.cc/) (in the app, **Help › How to use StatLab**)
- [Recipes and AI projects](https://statlab.cc/learn/recipes/)
- [Source code](https://github.com/andres39-spec/Statlab), MIT License
