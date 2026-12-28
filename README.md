# StatLab

Free, open-source statistics for engineers, in the browser. StatLab is written in Rust: its interface, statistics engine, command line, site generator, build and end-to-end tests (see Status).

StatLab is building the everyday quality toolkit in an app that needs no install, no account and no server: SPC, capability and the quality tools today, then hypothesis tests, measurement systems analysis and DOE. It works in any browser and keeps working offline. In Rust, it compiles to WebAssembly for the browser, phones included, and to native command-line programs for Windows, macOS and Linux. Your data never leaves your computer. The interface is in English and Spanish, and every result is checked against published reference answers.

Live site: https://statlab.cc · Learn: [statlab.cc/learn](https://statlab.cc/learn/) · Plan: [CLAUDE.md](CLAUDE.md)

## Status

statlab.cc runs the Rust app: the worksheet, project files, CSV and Excel import and export, the Data and Calc menus, a super calculator, descriptive statistics, normality tests, every core graph, 12 control charts with the tests for special causes, capability analysis, the quality tools, reports, recipes, worked examples, the Learn site and a command line. Inside the app, **Help › How to use StatLab** explains everything that works.

v1 was built in TypeScript with a Python engine. Phases R0 to R11 brought it into Rust one command at a time while the site kept working: each command switched only when it reproduced the published reference answers and matched v1 to 12 significant digits.

| Milestone | What it means |
| --- | --- |
| M1 | Every analysis runs in Rust; the app loads in a few MB and analyses start at once |
| M2 | The command line is a native Rust program |
| M3 | StatLab is Rust, and v1's TypeScript has left the repo |

All three are reached; next come new analyses, starting with hypothesis tests (see the plan). What stays outside Rust for good is short and listed in [CLAUDE.md](CLAUDE.md#architecture): the HTML page and its CSS, generated JavaScript glue, a few lines to start the service worker and the npx package, Python as an independent referee in the tests, the CI file and the Markdown docs.

## Develop

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

The build needs Node 22 (see `.nvmrc`) only for wasm-opt and Cloudflare's wrangler:

```sh
npm ci
npm run dev        # cargo xtask build, then serve http://localhost:5173
npm run build      # cargo xtask build, into dist/
cargo xtask e2e    # the app in Chromium, after the build
```

Learn articles live in `content/learn/` as Markdown; see its README. Every push runs the same checks in GitHub Actions. Cloudflare Workers Builds deploys `main` to statlab.cc and gives every other branch a preview URL.

## License

Copyright (c) 2026 Andres Ledezma. [GNU AGPL, version 3](LICENSE): use StatLab for anything, work included, and share or change it; whoever shares it, or runs a changed copy for others over a network, shares its source under the same license. What StatLab makes for you (results, reports, the Python of Show code) is [yours to use as you like](LICENSE-OUTPUT.md). StatLab is provided as is, without warranty: check important results independently, and note that it is not validated for regulated uses such as GxP or FDA 21 CFR Part 11. The open-source software it includes keeps its own licenses, listed at [statlab.cc/licenses](https://statlab.cc/licenses/).

"StatLab SPC" and its logo identify this project; the license covers the code, not the name or logo. StatLab is independent and not affiliated with, sponsored or endorsed by any statistics software company or standards body. Other product names are trademarks of their owners and are used only to identify those products.
