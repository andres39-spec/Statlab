# StatLab

Free, open-source statistics for engineers, in the browser.

StatLab aims to cover the everyday quality toolkit (SPC, capability, measurement systems analysis, hypothesis tests, DOE) in an app that needs no install, no account and no server. Your data never leaves your computer. The interface is in English and Spanish.

**Status:** early development. The worksheet (typing, paste from Excel, undo, autosave in your browser), project files, CSV and Excel import and export, the Data and Calc menus (sort, subset, stack, recode, calculator) a super calculator with probability functions, the Python statistics engine with descriptive statistics and Show code, and offline use are in place; the analyses arrive phase by phase. Each menu entry shows the phase that delivers it. Inside the app, **Help › How to use StatLab** explains everything that works today, in English and Spanish, and [statlab.cc/learn](https://statlab.cc/learn/) has an article for every tool. See [CLAUDE.md](CLAUDE.md) for the full product and build plan.

Live site: https://statlab.cc

## Develop

Requires Node 22 (see `.nvmrc`).

```sh
npm install
npm run dev        # http://localhost:5173
npm test           # unit and interaction tests
npm run lint
npm run build      # typecheck + production build into dist/
```

`dev`, `test` and `build` first copy the Python engine (Pyodide) into `public/pyodide/`, downloading its package wheels once. Learn articles live in `content/learn/` as Markdown; see its README.

Every push runs the same checks in GitHub Actions. Cloudflare Workers Builds deploys `main` to statlab.cc and gives every other branch a preview URL.

## License

[MIT](LICENSE)
