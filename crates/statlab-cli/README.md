# statlab-cli

The command line of [StatLab](https://statlab.cc), a free statistics app for quality work:

```sh
cargo install statlab-cli
statlab run recipe.json data.csv   # run a recipe's steps on the data and write the report (PDF)
statlab check recipe.json data.csv # check every step against the data, without running it
statlab ai-file data.csv           # the file an AI assistant reads to write a recipe for the data
statlab mcp                        # serve StatLab's tools to an AI app on this computer (MCP)
```

A recipe is a `.json` file from StatLab's File › Save recipe, or an AI assistant's answer; data
files are CSV, text, Excel (`.xlsx`) or `.statlab` projects. `statlab help` lists every option. The same program is published as native
downloads on GitHub's releases and as an npx package at statlab.cc; the guide at
https://statlab.cc explains each analysis.

License: GNU AGPL version 3 only (AGPL-3.0-only), with the notices in NOTICE (Unicode-3.0).
