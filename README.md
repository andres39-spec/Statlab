# StatLab

Free, open-source statistics for engineers, in the browser. StatLab is becoming a fully Rust app: its interface, statistics engine and command line are being rewritten in Rust, one command at a time (see Status).

StatLab is building the everyday quality toolkit in an app that needs no install, no account and no server: SPC, capability and the quality tools today, then hypothesis tests, measurement systems analysis and DOE. It works in any browser and keeps working offline. In Rust, it compiles to WebAssembly for the browser, phones included, and to native command-line programs for Windows, macOS and Linux (from R7). Your data never leaves your computer. The interface is in English and Spanish, and every result is checked against published reference answers.

Live site: https://statlab.cc · Learn: [statlab.cc/learn](https://statlab.cc/learn/) · Plan: [CLAUDE.md](CLAUDE.md)

## Status

statlab.cc runs v1: the worksheet, project files, CSV and Excel import and export, the Data and Calc menus, a super calculator, descriptive statistics, normality tests, every core graph, 12 control charts with the tests for special causes, capability analysis, the quality tools, reports, recipes, worked examples and a command line. Inside the app, **Help › How to use StatLab** explains everything that works.

v1 was built in TypeScript with a Python engine, and is being brought into Rust one command at a time, while the site keeps working. Each command switches only when it reproduces the published reference answers and matches v1 to 12 significant digits. In Rust so far: the Pareto chart, which statlab.cc already runs in Rust, and the numerical core: seeded random numbers, the special functions and the 13 distributions, held to v1 at over 150,000 points, which the Calc dialogs switch to when they move; and root finding, quadrature, the control chart constants and least squares, held to the NumPy, SciPy and v1 Python they replace, ready for the analyses that use them.

| Milestone | What it means |
| --- | --- |
| M1 | Every analysis runs in Rust; the app loads in a few MB and analyses start at once |
| M2 | The command line is a native Rust program |
| M3 | StatLab is Rust, and v1's TypeScript leaves the repo |

Until M3, GitHub's language bar shows mostly TypeScript. What stays outside Rust for good is short and listed in [CLAUDE.md](CLAUDE.md#architecture): the HTML page and its CSS, generated JavaScript glue, a few lines to start the service worker and the npx package, Python as an independent referee in the tests, the CI file and the Markdown docs.

## Develop

```sh
cargo test --workspace   # the Rust tests (from R0)
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

Until M3, v1 needs Node 22 (see `.nvmrc`):

```sh
npm install
npm run dev        # http://localhost:5173
npm test
npm run build      # into dist/
```

Learn articles live in `content/learn/` as Markdown; see its README. Every push runs the same checks in GitHub Actions. Cloudflare Workers Builds deploys `main` to statlab.cc and gives every other branch a preview URL.

## License

[MIT](LICENSE). StatLab is provided as is, without warranty: check important results independently, and note that it is not validated for regulated uses such as GxP or FDA 21 CFR Part 11. The open-source software it includes keeps its own licenses, listed at [statlab.cc/licenses](https://statlab.cc/licenses/).

"StatLab SPC" and its logo identify this project; the MIT license covers the code, not the name or logo. StatLab is independent and not affiliated with, sponsored or endorsed by any statistics software company or standards body. Other product names are trademarks of their owners and are used only to identify those products.
