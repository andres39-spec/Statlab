#!/usr/bin/env node
// `statlab` in the npx package: StatLab's command line, written in Rust and compiled to WebAssembly
// (statlab_cli.js and statlab_cli_bg.wasm beside this file, from crates/statlab-cli through
// statlab-web's `cli` feature). Everything it does is in there; this only starts it.
'use strict'
process.exitCode = require('./statlab_cli.js').runCli(process.argv.slice(2))
