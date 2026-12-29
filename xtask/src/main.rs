//! StatLab's build tasks, run with `cargo xtask <task>`.
//!
//! - `wasm`: build the engine's WebAssembly for the app's web worker into src/engine/rust/, the
//!   interface's into src/app/rust/, the Learn demos' into src/site/rust/, the service worker's
//!   into src/sw/rust/ and the command line's for Node into src/node/rust/ (`build` runs it
//!   first). It compiles statlab-web for wasm32-unknown-unknown
//!   with each one's features, runs wasm-bindgen (whose version must be exactly the crate's),
//!   shrinks the result with wasm-opt -Oz (binaryen's own program where the build machine has it,
//!   else npm's, which writes the same file about five times slower) while the next one compiles,
//!   and fails if any is over its size budget.
//!   It also renders the how-to-use guide (src/guide/) into src/app/rust/ for the guide dialog.
//! - `build`: the whole site into dist/ (see build.rs), in place of v1's Vite build.
//! - `serve`: serve dist/ at http://localhost:5173 as Cloudflare does (see serve.rs).
//! - `site-publish`: put dist/ where Cloudflare takes it from, on GitHub Actions (see site_publish.rs).
//! - `licenses`: write public/licenses/rust.txt, the licenses of the crates compiled into those
//!   WebAssembly files, which the site serves at /licenses/ (a test fails when it is out of date).

#[cfg(test)]
mod assistant_cards;
#[cfg(test)]
mod brushing;
mod build;
mod cli_smoke;
// P12: model comparison.
#[cfg(test)]
mod comparison_article;
#[cfg(test)]
mod correlogram_readings;
#[cfg(test)]
mod curve_readings;
mod e2e;
#[cfg(test)]
mod example_notes;
// P12: the random forest.
#[cfg(test)]
mod forest_article;
mod icons;
mod learn_links;
#[cfg(test)]
mod life_readings;
// P11: accelerated life testing, regression with life data and probit analysis.
#[cfg(test)]
mod life_stress_words;
mod limits;
#[cfg(test)]
mod mixed_words;
mod notices;
#[cfg(test)]
mod plain_words;
mod practice;
mod referee;
#[cfg(test)]
mod repo_checks;
mod rust_source;
mod serve;
#[cfg(test)]
mod simulators;
mod site_publish;
mod tarball;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::mpsc;
use std::thread;

/// The engine's WebAssembly may not grow past this many bytes (measured at 118 KB in R0 with
/// Pareto alone, and at about 152 KB once serde_json reads every number exactly, its
/// float_roundtrip feature; at 209 KB, 89 KB gzipped, in R1 with the 13 distributions, their
/// special functions, the seeded generator and its samplers, and the math library WebAssembly has
/// to carry; at 218 KB in R2 with Descriptive statistics, which sorts with statlab-core's own
/// merge sort rather than the standard library's, 6 KB smaller; at 231 KB with the Normality test,
/// which brings `erfc`, the normal inverse and `corrcoef` that later commands share; at 252 KB with
/// the Graphical summary, which rounds its bins with exact integer arithmetic rather than the
/// standard library's float formatting and parsing, 20 KB larger; at 220 KB with the core graphs,
/// once built at opt-level "z" (Cargo's `wasm` profile), which saved 50 KB; at 234 KB with the
/// Dotplot and Interval plot, most of it serde's code for their inputs and results; at 260 KB with
/// the Scatterplot, Matrix plot and Bubble plot, again mostly serde's, after reading group numbers
/// as floats saved the 7 KB of integer sorting and parsing; at 294 KB with the Bar chart and Pie
/// chart, after writing their comprehensions as loops saved 13 KB (each iterator chain with its own
/// closure is its own copy of the iterator's code), the rest their logic and serde's code for their
/// inputs; at 332 KB with the 12 control charts, after writing them as loops saved 5 KB, about 17 KB
/// of it serde's code for their inputs and results, 4 KB the quadrature behind d2 and d3; at 364 KB
/// with the Run chart, Chunky-data check and Cause-and-effect diagram, 7 KB of it the exact decimal
/// arithmetic that finds the measurement increment as Python's Decimal and int do, and reading
/// that number back through the same serde_json reader as every input, since a second one costs
/// 5 KB; 365 KB once the gate review's fixes refused malformed stages and sizes rather than read
/// past them; 387 KB with the Capability analysis and summary, whose intervals need χ²'s inverse;
/// 400 KB with the Probability plot; 429 KB with the Distribution plot, SciPy's 13 frozen
/// distributions with their tails and inverses; 437 KB once the gate review gave it incomplete gamma
/// and beta functions that keep their digits from shapes of 0.001 to 10⁹, beside v1's, which Calc
/// keeps until R10; 440 KB once R6's gate review had it read a lone surrogate in its input as
/// U+FFFD rather than refuse it; 448 KB once R11 moved the worker itself into it (`worker.rs`, which
/// reads each request and answers it, in place of v1's worker script); 471.5 KB with P2a's tests of
/// means (their serde types written as plain structs, since an untagged enum and a flattened row
/// cost 7 KB more); 544.2 KB with P2b's tests of proportions, rates and variances (the adjusted
/// Blaker interval, Fisher's and the exact Poisson tests, Bonett's and Levene's methods, each
/// interval inverted by brentq, which they call through `dyn` so it is compiled once, 7 KB less);
/// 581.8 KB with P2c's correlation, covariance, outlier test and goodness-of-fit test for Poisson
/// (Pearson's and Spearman's r with 1 − r² from the residuals, Fisher's z, Grubbs' exact p-value,
/// the Poisson categories with Loader's pmf, and their serde types); 630.9 KB with P2d's one-way
/// ANOVA (the studentized range's distribution, upper tail and inverse by panels of Gauss-Legendre
/// quadrature in logarithms, Welch's test, Tukey's, Fisher's and Games-Howell's comparisons with
/// their letters, and their serde types); 668.6 KB with P2d's analysis of means (its exact critical
/// values by Gauss-Kronrod quadrature, Mills' ratio's asymptotic series along rays and a Chebyshev
/// fit for the inverse, and Šidák's bounds); 685.1 KB with P2d's test for equal variances (Bonett's
/// and the chi-square intervals, the multiple comparisons test with its roots for unequal sizes,
/// Levene's and Bartlett's tests); 705.9 KB with P2d's main effects and interaction plots (the
/// means of each level and combination, two passes each, and their serde types); 733.7 KB with
/// P2e's tally, cross tabulation and chi-square goodness-of-fit test (exact 128-bit O·N − R·C, the
/// likelihood ratio's series and the hypergeometric pmf behind Fisher's test); 806.1 KB with P2f's
/// nonparametric tests (the sign, Wilcoxon, Mann-Whitney, Kruskal-Wallis, Mood, Friedman and runs
/// tests: ranks compared exactly in double-double, the exact distributions counted given the ties,
/// the Walsh averages' and differences' order statistics by halving the doubles, and their serde
/// types); 842.6 KB with P2g's equivalence tests (TOST for 1-sample, 2-sample, paired and 2×2
/// crossover, Fieller's bounds for ratios by Brent's method, and their serde types); 866.3 KB with
/// P2h's power and sample size (the noncentral t's tails by quadrature in logarithms, the
/// noncentral F's Poisson mixture, sizes by search and effects by Brent's method, and their serde
/// types); 893.9 KB with P2h's sample size for estimation and for tolerance intervals (Odeh, Chou
/// and Owen's integral by adaptive quadrature with a half-width solved at each node, the
/// one-sided factor, the order statistics' search, and their serde types); 949.2 KB with P2i's resampling (NumPy's
/// SeedSequence and PCG64 draw for draw, the bootstraps' resamples and percentile intervals, the
/// randomization test's exact splits and shuffles, NumPy's histogram bins, and their serde types);
/// 955.5 KB with Dixon's outlier tests (the exact distribution of his six ratios, a double integral
/// by adaptive Gauss-Kronrod quadrature in logarithms); 962.9 KB with P2's gate review fixes; 988.2
/// KB with P3b's crossed gage R&R (the two-way tables, the variance components, Duncan's d₂* by
/// Patnaik's approximation, the charts by operator, and their serde types); 998.2 KB with P3c's
/// nested gage R&R (the nested ANOVA and its serde types); 1008.2 KB with the gage run chart (its
/// means and ranges by part, operator and trial); raised to 1100 KB for the rest of P3's measurement
/// systems: 1031.5 KB with P3d's gage linearity and bias and type 1 gage study, 1056.2 KB with P3e's
/// attribute gage study, 1082.2 KB with its attribute agreement analysis, and 1099.7 KB with P3f's
/// EMP crossed (the probable error, intraclass correlations, effective resolution, its four charts
/// with the analysis of means' exact h and the beta form for mean ranges); raise it a little above
/// each measurement, and as far as accuracy needs). Raised to 1200 KB for P6's regression: 1130.6 KB
/// with the fitted line plot and its least squares in double-double arithmetic, 1175.6 KB with Fit
/// regression model; raised to 1300 KB for the rest of P6; 1264.8 KB with P6e's binary logistic
/// and Poisson regression and P6f's predictions, raised to 1400 KB for the general linear model and
/// the response optimizer; 1600 KB for P7's designs of experiments, and 1700 KB at 1498.9 KB with
/// P7h's Taguchi designs, for the rest of P7; 2000 KB at 1550.9 KB with P8a's time-weighted
/// charts, for P8's advanced control charts and capability; 2400 KB for P9's time series and
/// multivariate methods; 2600 KB at 2436.9 KB with P10's graphs, tabulated statistics and report cards;
/// 3,800 KB for P11's mixed models, life data, ARIMA and the rest; 4,800 KB at 4,035.9 KB with nine of its
/// eleven parts (precision comes before size), for the last two and its review's fixes.
const ENGINE_BUDGET: u64 = 5_600 * 1024;
/// The command line for the npx package (R7): the recipes' checks, the engine, the outputs and the
/// MCP server in one file, which Node loads from the package, so its size costs only the download:
/// 2320.7 KB, 59 KB of it the native programs' locale tables, which the WebAssembly does not use (it
/// asks Node's `Intl`) but kept for the `locale.*` commands that v1's differential tests called;
/// after M3 they can leave this file. 2,410 KB with P2a's tests of means (2.1.0), and 2,632 KB with
/// P2b's tests of proportions, rates and variances (their engine, Show-code Python, view, words and
/// AI guide situations), and 2,718 KB with P2c's correlation, covariance, outlier test and Poisson
/// fit, and 2,813 KB with P2d's one-way ANOVA (the studentized range, its Show-code Python, view and
/// words), and 2,907 KB with P2d's analysis of means (its engine with the exact critical values,
/// Show-code Python, view and words), 2,951 KB with P2d's test for equal variances (its engine,
/// Show-code Python, view, words and AI guide), and 3,030 KB with P2d's main effects and interaction
/// plots (their engine, Show-code Python, plot of means, words and the spot welding example), and
/// 3,116 KB with P2e's tables (their engine, Show-code Python, readers, words and examples), and
/// 3,278 KB with P2f's nonparametric tests (their engine, Show-code Python, readers, words and the
/// examples' notes), and 3,384 KB with P2g's equivalence tests (their engine, Show-code Python,
/// readers, words and the examples' cap trial), and 3,474 KB with P2h's power and sample size
/// (their engine, Show-code Python, power curve, readers, words and the examples' plans), and
/// 3,546 KB with sample size for estimation and for tolerance intervals (their engine, Show-code
/// Python, readers, words and the examples' notes), and 3,646 KB with P2i's resampling (its engine
/// with NumPy's generator, Show-code Python, readers, words and the examples' notes), and 3,666 KB
/// with Show code's Rust, the stacked 2-sample t and Dixon's outlier tests (their distribution,
/// Show-code Python, reader and words), and 3,675 KB with P2's gate review's fixes, and 3,909 KB
/// with P3a's two explanations (In plain words and The details, which the command line's reports
/// carry too) for every test so far, and 4,047 KB with them for every result (the summaries, graphs,
/// control charts, capability and quality tools), and 4,054 KB with P3a's gate review fixes, and
/// 4,170 KB with P3b's crossed gage R&R (its engine, Show-code Python, reader, charts and both
/// explanations), and 4,208 KB with P3c's nested gage R&R (the same for the nested study), and 4,259
/// KB with the gage run chart; raised to 4,600 KB for the rest of P3's measurement systems: 4,370 KB
/// with P3d's gage linearity and bias and type 1 gage study, 4,452 KB with P3e's attribute gage
/// study, 4,550 KB with its attribute agreement analysis, and 4,655 KB with P3f's EMP crossed. Raised to
/// 4,900 KB for P6's regression: 4,768 KB with the fitted line plot, 4,899 KB with Fit regression
/// model; raised to 5,300 KB for the rest of P6; 5,194.7 KB with P6f's predictions, raised to
/// 5,700 KB for the general linear model and the response optimizer; 6,200 KB for P7's designs of
/// experiments, and 6,600 KB at 5,975.8 KB with P7h's Taguchi designs, for the rest of P7; 7,600 KB
/// at 6,221.2 KB with P8a's time-weighted charts, for P8's advanced control charts and capability;
/// 8,400 KB at 7,559.8 KB with P4's project workspace and its storyboard, for the rest of P4;
/// 9,000 KB for P5; 10,000 KB at 8,994.1 KB with P9's time series and multivariate methods;
/// 11,000 KB at 10,301.6 KB with P10; 15,500 KB for P11.
const CLI_BUDGET: u64 = 17_500 * 1024;
/// The interface shell (R8): Leptos with the menus, the app bar, the status bar and the keyboard
/// shortcuts, which the page loads before it starts; measured at 291.7 KB (about 124 KB gzipped)
/// with the menus, app bar, status bar and shortcuts, 300.4 KB with the update checks and 331.4 KB
/// (about 136 KB gzipped) with autosave and the dialog frame, and 471.1 KB (198 KB gzipped) with the worksheet grid
/// (R9): about 35 KB of it reading and writing numbers and dates exactly as v1 does, and the cells
/// drawn by a small painter, since reactive views for each cell came to 519 KB. Raise it a little
/// above each measurement as R10 brings the rest of the interface: the Output pane brings the
/// result views and charts of statlab-report, which v1 loaded with the first result (1,521 KB),
/// and the Data and Calc dialogs statlab-data's formula language and operations and
/// statlab-core's distributions and seeded generator, which v1 ran in TypeScript (1,965 KB), and
/// the super calculator, with its memory kept as v1's JSON, and the guide's dialog (2,072 KB), and
/// the Stat and Graph dialogs (2,382.1 KB): their form helpers box their closures, since a copy
/// of each field's view for every dialog took them to 2,677 KB. With the app's state and the rest
/// of the page (project files and Excel workbooks, imports, recipes, File › Report with its PDF,
/// HTML, Markdown, notebook and ZIP writers, Help › Examples and the file for AI assistants), it is
/// the page's only WebAssembly besides the engine's worker: 3,615 KB (about 1,404 KB gzipped),
/// where the page loaded this file, the worksheet's and Excel's (about 3,190 KB) and React before;
/// 3,716 KB with P2a's tests of means (their dialogs, view, Show-code Python, words and the fill
/// weights example); 3,908 KB with P2b's tests of proportions, rates and variances (about 92 KB
/// of code for their Show-code Python, reader, view and dialogs, and the rest their Python helpers,
/// words, example notes and the AI guide's situations); 3,974 KB with P2c's correlation,
/// covariance, outlier test and Poisson fit (their dialogs, reader, Show-code Python, words and
/// example notes); 4,042 KB with P2d's one-way ANOVA (its dialog, reader, Show-code Python, words
/// and the resin example's notes); 4,116 KB with P2d's analysis of means (its dialog, reader,
/// Show-code Python, decision charts and words); 4,154 KB with P2d's test for equal variances (its
/// dialog, reader, Show-code Python, words and the resin example's note); 4,234 KB with P2d's main
/// effects and interaction plots (their dialog, reader, Show-code Python, plot of means and words),
/// and 4,320 KB with P2e's tables (three dialogs, readers, Show-code Python and words), and 4,434 KB
/// with P2f's nonparametric tests (five dialogs for seven commands, readers, Show-code Python, words
/// and the examples' notes), and 4,545 KB with P2g's equivalence tests (four dialogs, readers,
/// Show-code Python, words and the examples' notes), and 4,652 KB with P2h's power and sample size
/// (one dialog for nine commands, the power curve, reader, Show-code Python, words, the AI guide's
/// goals and the examples' plans), and 4,725 KB with sample size for estimation and for tolerance
/// intervals (two dialogs, readers, Show-code Python, words, the AI guide's situations and the
/// examples' notes), and 4,806 KB with P2i's resampling (three dialogs, readers, Show-code Python
/// with NumPy's generator and histogram bins, the histograms of resampled statistics, words, the AI
/// guide's situations and the examples' notes), and 4,849 KB with Show code's Rust (the program
/// written for each result, the source files' list and its words) and the 2-sample t from one column
/// split by a column of groups, and 4,901 KB with P3a's two explanations (the Output pane's and
/// reports' In plain words and The details, their shared words and checks, and the tests of means'
/// texts in both languages), and 5,098 KB with them for every test so far (the proportions, rates,
/// spreads, association, ANOVA, tables, nonparametrics, equivalence, power, sample size and
/// resampling), and 5,236 KB with them for every result (the summaries, graphs, control charts,
/// capability and quality tools, whose stories the views write from their own numbers), and 5,243 KB
/// with P3a's gate review fixes, and 5,360 KB with P3b's crossed gage R&R (its dialog, reader,
/// Show-code Python, charts by operator, both explanations in both languages and the examples'
/// notes), and 5,395 KB with P3c's nested gage R&R (its dialog, reader, Show-code Python, both
/// explanations and the examples' pull test study), and 5,443 KB with the gage run chart (its
/// dialog, reader, chart, Show-code Python and both explanations); raised to 5,800 KB for the rest of
/// P3's measurement systems: 5,580 KB with P3d's gage linearity and bias and type 1 gage study,
/// 5,654 KB with P3e's attribute gage study, 5,740 KB with its attribute agreement analysis, and
/// 5,838 KB with P3f's EMP crossed (its dialog, reader, four charts, Show-code Python, both
/// explanations in both languages and the examples' note). A later phase can load parts of it on
/// first use. Raised to 6,100 KB for P6's regression: 5,937 KB with the fitted line plot (its dialog,
/// reader, plots, Show-code Python and both explanations in both languages), 6,039 KB with Fit
/// regression model; raised to 6,500 KB for the rest of P6; 6,284.7 KB with P6f's predictions,
/// raised to 6,900 KB for the general linear model and the response optimizer; 7,400 KB for P7's
/// designs of experiments, and 7,900 KB at 7,248.7 KB with P7h's Taguchi designs, for the rest of P7;
/// 8,900 KB at 7,518.2 KB with P8a's time-weighted charts, for P8's advanced control charts and
/// capability; 10,000 KB at 9,045.9 KB with P4's project workspace (its pane, tool editor, 41
/// tools' forms and drawings, tollgate review and storyboard report in both languages), for the rest
/// of P4; 11,000 KB at 9,891.2 KB with P9's moving average and exponential smoothing, for the rest
/// of P9; 14,000 KB at 12,949.7 KB with P10 (the Assistant, the Graph Builder, the advanced graphs,
/// points selected in graphs, plant-floor mode, the simulators, remembered settings, preferences and
/// the command history), for its review's fixes; 19,000 KB for P11, under the 20 MiB a file
/// that the site's check allows.
const INTERFACE_BUDGET: u64 = 20_000 * 1024;
/// The first screen (statlab-web's `first`), which a first visit opens with while the interface loads
/// behind it: as small as it can be, since its size is what people wait for.
const FIRST_BUDGET: u64 = 1_000 * 1024;
/// The interactive demos of the Learn pages (R11), which a page loads only when it has one: the six
/// demos with their charts, numbers and words in both languages, measured at 250.8 KB; 300 KB at
/// 287.1 KB with P10's quizzes, exercises and learning paths (marking answers, reading numbers with
/// either decimal mark, and the progress kept in the browser), which most articles now load.
const LEARN_BUDGET: u64 = 300 * 1024;
/// The service worker (R11), which the build writes into sw.js as base64 so it starts at once:
/// measured at 43.9 KB, most of it web-sys's and wasm-bindgen-futures's code for the Cache API.
const SW_BUDGET: u64 = 50 * 1024;
/// Above this share of the budget, the build says so.
const WARN_SHARE: f64 = 0.8;

const TARGET: &str = "wasm32-unknown-unknown";
/// Where the licenses of the engine's crates go, from the repository's root.
const LICENSES: &str = "public/licenses/rust.txt";

type Result<T> = std::result::Result<T, String>;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let outcome = match args.first().map(String::as_str) {
        Some("wasm") => wasm(&args[1..]),
        Some("licenses") => rust_licenses().and_then(|text| fs::write(root().join(LICENSES), text).map_err(|error| error.to_string())),
        Some("learn-links") => learn_links::learn_links()
            .and_then(|text| fs::write(root().join(learn_links::LEARN_LINKS), text).map_err(|error| error.to_string())),
        Some("notices") => notices::notices(),
        Some("crates-tag") => notices::crates_tag(&args[1..]),
        Some("cli-release") => cli_release(&args[1..]),
        Some("build") => build::build(&args[1..]),
        Some("serve") => serve::serve(&args[1..]),
        Some("site-publish") => site_publish::site_publish(&args[1..]),
        Some("e2e") => e2e::e2e(&args[1..]),
        Some("referee") => referee::referee(&args[1..]),
        Some("cli-smoke") => cli_smoke::cli_smoke(&args[1..]),
        Some("icons") => icons::icons(&args[1..]),
        _ => {
            Err("Usage: cargo xtask wasm | build | serve | e2e [<filter>…] | referee [<filter>…] | cli-smoke | icons [<folder>] | licenses | notices | learn-links | crates-tag <tag> | cli-release <target> [<tag>] | site-publish <commit>"
                .to_owned())
        }
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("xtask: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Where `cli-release` puts the programs it builds.
const CLI_RELEASE: &str = "target/cli-release";

/// The native command line for one target, for a GitHub release (.github/workflows/release.yml):
/// built with the target added to the toolchain, copied to `target/cli-release/` as
/// `statlab-<version>-<target>` (`.exe` on Windows) with its SHA-256 beside it, and run once with
/// `--version` when it is built for this machine. With a tag (not empty), it must name the version.
fn cli_release(args: &[String]) -> Result<()> {
    let target = args.first().ok_or("Name the target, such as x86_64-unknown-linux-gnu.")?;
    let version = cli_version(&fs::read_to_string(root().join("crates/statlab-cli/src/lib.rs")).map_err(|error| error.to_string())?)
        .ok_or("crates/statlab-cli/src/lib.rs has no CLI_VERSION")?;
    if let Some(tag) = args.get(1).filter(|tag| !tag.is_empty())
        && tag != &format!("cli-v{version}")
    {
        return Err(format!("The tag {tag} does not name the command line's version, {version}: tag cli-v{version}."));
    }
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    // rustup is how the runners install Rust; elsewhere the target must be there already.
    let _ = Command::new("rustup").current_dir(root()).args(["target", "add", target]).status();
    let status = Command::new(&cargo)
        .current_dir(root())
        .args(["build", "--release", "--locked", "--package", "statlab-cli", "--target", target])
        .status()
        .map_err(|error| error.to_string())?;
    if !status.success() {
        return Err(format!("cargo build for {target} failed"));
    }
    let exe = if target.contains("windows") { ".exe" } else { "" };
    let built = root().join(format!("target/{target}/release/statlab{exe}"));
    let out = root().join(CLI_RELEASE);
    fs::create_dir_all(&out).map_err(|error| error.to_string())?;
    let name = format!("statlab-{version}-{target}{exe}");
    // A copy keeps the program's permissions, so it can run.
    fs::copy(&built, out.join(&name)).map_err(|error| format!("{}: {error}", built.display()))?;
    let bytes = fs::read(&built).map_err(|error| format!("{}: {error}", built.display()))?;
    let sum = sha256(&bytes).iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    fs::write(out.join(format!("{name}.sha256")), format!("{sum}  {name}\n")).map_err(|error| error.to_string())?;
    let host = run(Command::new(env::var("RUSTC").unwrap_or_else(|_| "rustc".to_owned())).current_dir(root()).arg("-vV"))?;
    if host.lines().any(|line| line == format!("host: {target}")) {
        let said = run(Command::new(out.join(&name)).arg("--version"))?;
        if !said.starts_with(&format!("StatLab command line {version} ")) {
            return Err(format!("{name} --version said: {said}"));
        }
    }
    println!("{CLI_RELEASE}/{name}, {:.1} MB, SHA-256 {sum}", bytes.len() as f64 / 1_048_576.0);
    Ok(())
}

/// `CLI_VERSION` in the command line's source.
fn cli_version(source: &str) -> Option<String> {
    let line = source.lines().find(|line| line.starts_with("pub const CLI_VERSION: &str = \""))?;
    Some(line.split('"').nth(1)?.to_owned())
}

/// SHA-256 (FIPS 180-4), for the checksums published beside the programs.
fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be,
        0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa,
        0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85,
        0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3,
        0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f,
        0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for block in message.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            (hh, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t1), c, b, a, t1.wrapping_add(t2));
        }
        for (state, add) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *state = state.wrapping_add(add);
        }
    }
    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// The repository's root: xtask's parent folder.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the repository").to_path_buf()
}

fn run(command: &mut Command) -> Result<String> {
    let shown = format!("{command:?}");
    let output = command.output().map_err(|error| format!("could not run {shown}: {error}"))?;
    if !output.status.success() {
        return Err(format!("{shown} failed:\n{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr)));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The version of a package in Cargo.lock.
fn locked_version(lock: &str, package: &str) -> Option<String> {
    let mut lines = lock.lines();
    while let Some(line) = lines.next() {
        if line.trim() == format!("name = \"{package}\"") {
            let version = lines.next()?.trim().strip_prefix("version = \"")?.strip_suffix('"')?;
            return Some(version.to_owned());
        }
    }
    None
}

/// One WebAssembly file of statlab-web: its features, its name and folder, and its budget.
struct Build {
    what: &'static str,
    /// Its own feature, with `shared`, every file's dependencies, so that Cargo compiles the crates
    /// they have in common once.
    features: &'static [&'static str],
    /// wasm-bindgen's target: `web` for the browser, `no-modules` for the service worker (which a
    /// browser may not start as a module), `nodejs` for the npx package.
    target: &'static str,
    name: &'static str,
    folder: &'static str,
    budget: u64,
}

/// The large ones first, since each is shrunk while those after it compile.
const BUILDS: [Build; 6] = [
    Build {
        what: "The engine's WebAssembly",
        features: &["--no-default-features", "--features", "engine,shared"],
        target: "web",
        name: "statlab_engine",
        folder: "src/engine/rust",
        budget: ENGINE_BUDGET,
    },
    Build {
        what: "The interface's WebAssembly",
        features: &["--no-default-features", "--features", "ui,shared"],
        target: "web",
        name: "statlab_interface",
        folder: "src/app/rust",
        budget: INTERFACE_BUDGET,
    },
    Build {
        what: "The command line's WebAssembly",
        features: &["--no-default-features", "--features", "cli,shared"],
        target: "nodejs",
        name: "statlab_cli",
        folder: "src/node/rust",
        budget: CLI_BUDGET,
    },
    Build {
        what: "The first screen's WebAssembly",
        features: &["--no-default-features", "--features", "first,shared"],
        target: "web",
        name: "statlab_first",
        folder: "src/first/rust",
        budget: FIRST_BUDGET,
    },
    Build {
        what: "The Learn demos' WebAssembly",
        features: &["--no-default-features", "--features", "learn,shared"],
        target: "web",
        name: "statlab_learn",
        folder: "src/site/rust",
        budget: LEARN_BUDGET,
    },
    Build {
        what: "The service worker's WebAssembly",
        features: &["--no-default-features", "--features", "sw,shared"],
        target: "no-modules",
        name: "statlab_sw",
        folder: "src/sw/rust",
        budget: SW_BUDGET,
    },
];

/// The how-to-use guide in each language, rendered from src/guide/guide.<lang>.md as JSON
/// (`{ html, sections: [{ id, title }] }`) into src/app/rust/, where the guide dialog loads it.
fn write_guides(root: &Path) -> Result<()> {
    let folder = root.join("src/app/rust");
    fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    for lang in ["en", "es"] {
        let source = root.join(format!("src/guide/guide.{lang}.md"));
        let markdown = fs::read_to_string(&source).map_err(|error| format!("{}: {error}", source.display()))?;
        let guide = statlab_site::guide::render_guide(&markdown);
        let sections: Vec<serde_json::Value> =
            guide.sections.iter().map(|section| serde_json::json!({ "id": section.id, "title": section.title })).collect();
        let json = serde_json::json!({ "html": guide.html, "sections": sections }).to_string();
        let path = folder.join(format!("guide.{lang}.json"));
        // Rewritten only when it changes, so the dev server does not reload for nothing.
        if fs::read_to_string(&path).ok().as_deref() != Some(json.as_str()) {
            fs::write(&path, json).map_err(|error| format!("{}: {error}", path.display()))?;
        }
    }
    Ok(())
}

/// Binaryen's wasm-opt: its own program on the path where its version is npm's (scripts/rust/cargo.sh
/// installs it on build machines), else npm's, which runs inside Node.
fn wasm_opt(root: &Path) -> Result<PathBuf> {
    let package = fs::read_to_string(root.join("package.json")).map_err(|error| format!("package.json: {error}"))?;
    let wanted = binaryen_version(&package).ok_or("package.json has no binaryen")?;
    let native = Command::new("wasm-opt").arg("--version").output().ok().filter(|output| output.status.success());
    if native.is_some_and(|output| String::from_utf8_lossy(&output.stdout).split_whitespace().nth(2) == Some(wanted)) {
        return Ok("wasm-opt".into());
    }
    let npm = root.join(if cfg!(windows) { "node_modules/.bin/wasm-opt.cmd" } else { "node_modules/.bin/wasm-opt" });
    if npm.exists() { Ok(npm) } else { Err("wasm-opt is missing: run npm ci (it comes from npm's binaryen package).".to_owned()) }
}

/// Binaryen's version as its programs give it (132) from package.json's "132.0.0".
fn binaryen_version(package: &str) -> Option<&str> {
    package.split_once("\"binaryen\": \"")?.1.split(['.', '"']).next()
}

fn wasm(args: &[String]) -> Result<()> {
    if !args.is_empty() {
        return Err("Usage: cargo xtask wasm".to_owned());
    }
    let root = root();
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    write_guides(&root)?;

    // The CLI writes glue for its own version of the crate's ABI, so the two must match.
    let lock = fs::read_to_string(root.join("Cargo.lock")).map_err(|error| format!("Cargo.lock: {error}"))?;
    let wanted = locked_version(&lock, "wasm-bindgen").ok_or("Cargo.lock has no wasm-bindgen")?;
    let installed = run(Command::new("wasm-bindgen").arg("--version"))
        .map_err(|error| format!("{error}\nInstall it with: cargo install --locked wasm-bindgen-cli --version {wanted}"))?;
    if installed.split_whitespace().nth(1) != Some(wanted.as_str()) {
        return Err(format!(
            "wasm-bindgen-cli {wanted} is needed, but {} is installed.\nInstall it with: cargo install --locked wasm-bindgen-cli --version {wanted}",
            installed.trim()
        ));
    }
    // After wasm-bindgen, not by stripping in Cargo, which loses the target-features section
    // wasm-bindgen reads.
    let wasm_opt = wasm_opt(&root)?;
    let staging = |build: &Build| root.join("target").join(build.name);
    let bound = |build: &Build| staging(build).join(format!("{}_bg.wasm", build.name));

    // Cargo links each file on one core for minutes, so a second thread shrinks the one before it
    // meanwhile, one at a time to keep within a build machine's memory.
    thread::scope(|scope| {
        let (sender, receiver) = mpsc::channel::<PathBuf>();
        let shrink = scope.spawn(move || {
            for wasm in receiver {
                run(Command::new(&wasm_opt).arg("-Oz").arg(&wasm).arg("-o").arg(&wasm))?;
            }
            Ok(())
        });
        for build in &BUILDS {
            run(Command::new(&cargo)
                .current_dir(&root)
                .args(["build", "--quiet", "--locked", "--profile", "wasm", "--package", "statlab-web", "--target", TARGET])
                .args(build.features))?;
            let staging = staging(build);
            if staging.exists() {
                fs::remove_dir_all(&staging).map_err(|error| error.to_string())?;
            }
            run(Command::new("wasm-bindgen")
                .arg("--target")
                .arg(build.target)
                .arg("--out-name")
                .arg(build.name)
                .arg("--out-dir")
                .arg(&staging)
                .arg(root.join(format!("target/{TARGET}/wasm/statlab_web.wasm"))))?;
            // Fails only once the thread has stopped on an error, which it returns below.
            if sender.send(bound(build)).is_err() {
                break;
            }
        }
        drop(sender);
        shrink.join().unwrap_or_else(|_| Err("wasm-opt's thread stopped.".to_owned()))
    })?;

    for build in &BUILDS {
        let (staging, wasm) = (staging(build), bound(build));
        let size = fs::metadata(&wasm).map_err(|error| error.to_string())?.len();
        let share = size as f64 / build.budget as f64;
        let summary =
            format!("{} is {:.1} KB, {:.0}% of its {} KB budget.", build.what, size as f64 / 1024.0, share * 100.0, build.budget / 1024);
        if size > build.budget {
            return Err(format!("{summary} Make it smaller, or raise its budget in xtask/src/main.rs with a reason."));
        }
        if share > WARN_SHARE {
            eprintln!("xtask: warning: {summary}");
        }

        // Copy what changed, so Vite reloads only when the WebAssembly did.
        let out = root.join(build.folder);
        fs::create_dir_all(&out).map_err(|error| error.to_string())?;
        let name = build.name;
        for file in [format!("{name}.js"), format!("{name}.d.ts"), format!("{name}_bg.wasm"), format!("{name}_bg.wasm.d.ts")] {
            let from = staging.join(&file);
            let to = out.join(&file);
            let bytes = fs::read(&from).map_err(|error| format!("{}: {error}", from.display()))?;
            if fs::read(&to).ok().as_deref() != Some(bytes.as_slice()) {
                fs::write(&to, bytes).map_err(|error| format!("{}: {error}", to.display()))?;
            }
        }
        // wasm-bindgen writes CommonJS for Node, and the repo's package.json says its .js files are
        // modules, so this folder says otherwise for the tests that load it.
        if build.target == "nodejs" {
            let to = out.join("package.json");
            let bytes = b"{ \"type\": \"commonjs\" }\n";
            if fs::read(&to).ok().as_deref() != Some(bytes.as_slice()) {
                fs::write(&to, bytes).map_err(|error| format!("{}: {error}", to.display()))?;
            }
        }
        println!("{summary}");
    }
    Ok(())
}

/// The licenses of the crates compiled into the engine's WebAssembly: statlab-web's normal
/// dependencies for wasm32, not its build tools or procedural macros, and not StatLab's own crates.
/// For a crate offered under a choice of licenses, MIT's text; for one under several at once
/// (such as Unicode-3.0 as well), each text.
fn rust_licenses() -> Result<String> {
    /// License files of repositories whose crates are published without them, by repository.
    const STORED_LICENSES: [(&str, &str); 2] =
        [("https://github.com/leptos-rs/leptos", "leptos.txt"), ("https://github.com/rustwasm/gloo", "gloo.txt")];
    /// The MIT license's text after its copyright line.
    const MIT_TEXT: &str = "Permission is hereby granted, free of charge, to any person obtaining a copy\n\
of this software and associated documentation files (the \"Software\"), to deal\n\
in the Software without restriction, including without limitation the rights\n\
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell\n\
copies of the Software, and to permit persons to whom the Software is\n\
furnished to do so, subject to the following conditions:\n\
\n\
The above copyright notice and this permission notice shall be included in all\n\
copies or substantial portions of the Software.\n\
\n\
THE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR\n\
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,\n\
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE\n\
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER\n\
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,\n\
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE\n\
SOFTWARE.";
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let json = run(Command::new(&cargo).current_dir(root()).args([
        "metadata",
        "--format-version",
        "1",
        "--locked",
        "--all-features",
        "--filter-platform",
        TARGET,
    ]))?;
    let metadata: serde_json::Value = serde_json::from_str(&json).map_err(|error| error.to_string())?;
    let packages = metadata["packages"].as_array().ok_or("cargo metadata has no packages")?;
    let package = |id: &str| packages.iter().find(|package| package["id"] == id);
    let nodes = metadata["resolve"]["nodes"].as_array().ok_or("cargo metadata has no resolve")?;
    let root_id = packages
        .iter()
        .find(|package| package["name"] == "statlab-web")
        .and_then(|package| package["id"].as_str())
        .ok_or("no statlab-web")?;

    let mut seen: Vec<String> = Vec::new();
    let mut stack = vec![root_id.to_owned()];
    while let Some(id) = stack.pop() {
        if seen.contains(&id) {
            continue;
        }
        let node = nodes.iter().find(|node| node["id"] == id.as_str()).ok_or("a package without a node")?;
        for dep in node["deps"].as_array().into_iter().flatten() {
            let normal = dep["dep_kinds"].as_array().into_iter().flatten().any(|kind| kind["kind"].is_null());
            let id = dep["pkg"].as_str().unwrap_or_default();
            let macro_only = package(id).and_then(|package| package["targets"].as_array()).is_some_and(|targets| {
                targets.iter().any(|target| target["kind"].as_array().is_some_and(|kinds| kinds.iter().any(|kind| kind == "proc-macro")))
            });
            if normal && !macro_only {
                stack.push(id.to_owned());
            }
        }
        seen.push(id);
    }

    // `cargo metadata` unifies features across the whole workspace, so an optional dependency that
    // only another member turns on (xtask's tungstenite turns on getrandom's rand_core) can look
    // built in; `cargo tree` resolves statlab-web on its own, as its WebAssembly is built.
    let tree = run(Command::new(&cargo).current_dir(root()).args([
        "tree",
        "--locked",
        "-p",
        "statlab-web",
        "--all-features",
        "--target",
        TARGET,
        "-e",
        "normal",
        "--prefix",
        "none",
        "--format",
        "{p}",
    ]))?;
    let built: Vec<(String, String)> = tree
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            Some((words.next()?.to_owned(), words.next()?.strip_prefix('v')?.to_owned()))
        })
        .collect();
    let in_tree = |package: &serde_json::Value| {
        built.iter().any(|(name, version)| package["name"] == name.as_str() && package["version"] == version.as_str())
    };
    let mut crates: Vec<&serde_json::Value> =
        seen.iter().filter_map(|id| package(id)).filter(|package| !package["source"].is_null() && in_tree(package)).collect();
    crates.sort_by_key(|package| {
        (package["name"].as_str().unwrap_or_default().to_owned(), package["version"].as_str().unwrap_or_default().to_owned())
    });
    let mut text = String::from(
        "Open-source software in StatLab's Rust engine (the WebAssembly in /assets/), with its licenses.\n\
         Where a crate offers a choice of licenses, StatLab uses it under the MIT license.\n\
         Written by `cargo xtask licenses` from Cargo.lock.\n",
    );
    for package in crates {
        let name = package["name"].as_str().unwrap_or_default();
        let version = package["version"].as_str().unwrap_or_default();
        let license = package["license"].as_str().unwrap_or("see its files");
        let folder =
            Path::new(package["manifest_path"].as_str().unwrap_or_default()).parent().ok_or("a manifest without a folder")?.to_path_buf();
        text.push_str(&format!("\n{}\n{name} {version} ({license})\n{}\n", "=".repeat(78), "=".repeat(78)));
        let mut files: Vec<PathBuf> = Vec::new();
        // The MIT text where a crate offers a choice, else its one license file, whatever its name.
        let own = ["LICENSE-MIT", "LICENSE-MIT.txt", "LICENSE", "LICENSE.txt", "LICENSE.md", "LICENSE-ZLIB.md"]
            .into_iter()
            .map(|file| folder.join(file))
            .find(|path| path.exists());
        let repository = package["repository"].as_str().unwrap_or_default();
        match own {
            Some(path) => files.push(path),
            // Some crates are published without their repository's license file: that file, kept in
            // xtask/licenses/, or else the MIT license's standard text with the crate's authors.
            None => match STORED_LICENSES.iter().find(|(prefix, _)| repository.starts_with(prefix)) {
                Some((_, file)) => files.push(root().join("xtask/licenses").join(file)),
                None if license.split(" OR ").any(|choice| choice.trim() == "MIT") => {
                    let authors: Vec<&str> =
                        package["authors"].as_array().into_iter().flatten().filter_map(|author| author.as_str()).collect();
                    let holders = if authors.is_empty() { format!("the {name} authors") } else { authors.join(", ") };
                    text.push_str(&format!("\nMIT License\n\nCopyright (c) {holders}\n\n{MIT_TEXT}\n"));
                }
                None => return Err(format!("{name} {version}: no license file, and none kept in xtask/licenses/")),
            },
        }
        if license.contains("AND") && folder.join("LICENSE-UNICODE").exists() {
            files.push(folder.join("LICENSE-UNICODE"));
        }
        for file in files {
            let body = fs::read_to_string(&file).map_err(|error| format!("{name} {version}, {}: {error}", file.display()))?;
            text.push('\n');
            text.push_str(body.trim_end());
            text.push('\n');
        }
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    #[test]
    fn hashes_as_sha256_does() {
        let hex = |data: &[u8]| sha256(data).iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        assert_eq!(hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let two_blocks = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        assert_eq!(hex(two_blocks), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
        assert_eq!(hex(&[b'a'; 1_000_000]), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
    }

    #[test]
    fn reads_the_command_line_version() {
        let source = fs::read_to_string(root().join("crates/statlab-cli/src/lib.rs")).unwrap();
        let version = cli_version(&source).unwrap();
        assert!(version.split('.').count() == 3 && version.split('.').all(|part| part.parse::<u32>().is_ok()), "{version}");
        assert_eq!(cli_version("pub const CLI_VERSION: &str = \"3.1.4\";"), Some("3.1.4".to_owned()));
    }

    use super::{BUILDS, cli_version, fs, locked_version, root, sha256};

    /// The site's list of the engine's licenses matches Cargo.lock: run `cargo xtask licenses`.
    #[test]
    fn serves_the_licenses_of_the_crates_in_the_engine() {
        let written = std::fs::read_to_string(super::root().join(super::LICENSES)).unwrap_or_default();
        assert!(written == super::rust_licenses().unwrap(), "public/licenses/rust.txt is out of date: run cargo xtask licenses");
        for name in ["serde_json", "wasm-bindgen", "Unicode"] {
            assert!(written.contains(name), "{name}");
        }
    }

    /// The licenses page links every license file the site serves and gives StatLab's own (v1's
    /// `src/engine/licenses.test.ts`).
    #[test]
    fn links_every_license_from_the_licenses_page_with_statlabs_own() {
        let root = super::root();
        let page = std::fs::read_to_string(root.join("public/licenses/index.html")).unwrap();
        let mut files: Vec<String> = std::fs::read_dir(root.join("public/licenses"))
            .unwrap()
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| name.ends_with(".txt"))
            .collect();
        // `cargo xtask build` writes the fonts' licenses beside the page.
        files.push("third-party.txt".to_owned());
        for file in &files {
            assert!(page.contains(&format!("href=\"{file}\"")), "{file}");
        }
        for (at, _) in page.match_indices("href=\"") {
            let target = &page[at + 6..at + 6 + page[at + 6..].find('"').unwrap()];
            if !target.contains('/') {
                assert!(files.iter().any(|file| file == target), "the page links {target}, which the site does not serve");
            }
        }
        let license = std::fs::read_to_string(root.join("LICENSE")).unwrap();
        let escaped = license.trim().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        let escaped = escaped.replace('"', "&quot;").replace('\'', "&#x27;");
        assert!(page.contains(&escaped), "the page gives LICENSE as it is");
    }

    #[test]
    fn reads_a_version_from_cargo_lock() {
        let lock = "[[package]]\nname = \"wasm-bindgen\"\nversion = \"0.2.130\"\n\n[[package]]\nname = \"wasm-bindgen-macro\"\nversion = \"0.2.130\"\n";
        assert_eq!(locked_version(lock, "wasm-bindgen").as_deref(), Some("0.2.130"));
        assert_eq!(locked_version(lock, "serde"), None);
    }

    /// The script that installs the CLI on build machines installs the version Cargo.lock has.
    /// A dependency missing from `shared` would have Cargo compile StatLab's crates once for each
    /// WebAssembly file again, and the site's build run past Cloudflare's time limit.
    #[test]
    fn gives_every_webassembly_file_the_same_dependencies() {
        let manifest = include_str!("../../crates/statlab-web/Cargo.toml");
        let features = manifest.split_once("\n[features]\n").unwrap().1;
        let (each, shared) = features.split_once("\nshared = [").unwrap();
        let named = |text: &str| -> std::collections::BTreeSet<String> {
            text.split('"').filter(|word| word.starts_with("dep:")).map(str::to_owned).collect()
        };
        assert!(!named(each).is_empty());
        assert_eq!(named(shared), named(each));
        for build in &BUILDS {
            assert!(build.features.last().is_some_and(|features| features.ends_with(",shared")), "{}", build.what);
        }
    }

    #[test]
    fn installs_the_wasm_bindgen_cli_the_crate_needs() {
        let root = super::root();
        let lock = std::fs::read_to_string(root.join("Cargo.lock")).unwrap();
        let script = std::fs::read_to_string(root.join("scripts/rust/cargo.sh")).unwrap();
        let pinned = script.lines().find_map(|line| line.strip_prefix("WASM_BINDGEN=")).unwrap();
        assert_eq!(Some(pinned.to_owned()), locked_version(&lock, "wasm-bindgen"));
        let package = std::fs::read_to_string(root.join("package.json")).unwrap();
        let binaryen = script.lines().find_map(|line| line.strip_prefix("BINARYEN=")).unwrap();
        assert_eq!(Some(binaryen), super::binaryen_version(&package));
    }
}
