//! StatLab's build tasks, run with `cargo xtask <task>`.
//!
//! - `wasm`: build the engine's WebAssembly for the app's web worker into src/engine/rust/, the
//!   worksheet's for the page into src/data/rust/, and Excel's into src/files/rust/
//!   (`npm run engine:rust`, which `dev`,
//!   `typecheck`, `test` and `build` run first). It compiles statlab-web for wasm32-unknown-unknown
//!   with each one's features, runs wasm-bindgen (whose version must be exactly the crate's),
//!   shrinks the result with wasm-opt -Oz (from npm's binaryen) and fails if any is over its
//!   size budget.
//! - `licenses`: write public/licenses/rust.txt, the licenses of the crates compiled into those
//!   WebAssembly files, which the site serves at /licenses/ (a test fails when it is out of date).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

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
/// U+FFFD rather than refuse it; raise it as commands move to Rust, a little above each measurement).
const ENGINE_BUDGET: u64 = 445 * 1024;
/// The worksheet's WebAssembly (formats, the formula language, the Data and Calc operations and
/// the text files, from statlab-data, for the page), measured at 375.6 KB in R5a and 405.3 KB
/// with the text files, most of that serde's code for each command's JSON, a couple of KB each;
/// 481.3 KB with project files, which bring a JSON reader and writer that behave as JavaScript's,
/// the checks of the 21 kinds of saved result, the output log and the report settings; 552.2 KB
/// with recipes and every command's shape of settings, much of it the JSON each command takes and
/// gives through `commands.rs`, which the page does not load yet and the Rust interface (R8 to
/// R10) will call without; raise it a little above each measurement as R5 adds to it.
const DATA_BUDGET: u64 = 560 * 1024;
/// Budget for the Excel WebAssembly (statlab-data's workbook reader and writer, with deflate), loaded
/// only when a workbook is opened or saved, as v1 loads read-excel-file and write-excel-file;
/// measured at 239.7 KB in R5.
const EXCEL_BUDGET: u64 = 250 * 1024;
/// Budget for the outputs' WebAssembly (statlab-report: the charts as shapes and SVG, and from R6 on
/// the result views and reports), which the page does not load until R10. Measured at 604.5 KB
/// with the charts; R6's four parts each added to it on their own: the result views to 1253.2 KB
/// (about 120 KB of it the words of `resultStrings.ts` in both languages, much of the rest serde's
/// code for the 70 kinds of result and row the views read), Help › Examples and the file for AI
/// assistants to 1090.1 KB (statlab-data's formulas, recipes and project files and the guide's
/// two templates), the analyses' builders with their Show-code Python, and the report writers to
/// 901.5 KB (57 KB of it Unicode's normalization tables); 2249.5 KB with all four together, and
/// 2314.8 KB (869 KB gzipped) once the reports use the views and the examples run their steps
/// through the analyses' readers. R10, which loads it, can split it or load parts on first use.
const REPORT_BUDGET: u64 = 2330 * 1024;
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
        _ => Err("Usage: cargo xtask wasm | cargo xtask licenses".to_owned()),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("xtask: {message}");
            ExitCode::FAILURE
        }
    }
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
    features: &'static [&'static str],
    name: &'static str,
    folder: &'static str,
    budget: u64,
}

const BUILDS: [Build; 4] = [
    Build { what: "The engine's WebAssembly", features: &[], name: "statlab_engine", folder: "src/engine/rust", budget: ENGINE_BUDGET },
    Build {
        what: "The worksheet's WebAssembly",
        features: &["--no-default-features", "--features", "data"],
        name: "statlab_data",
        folder: "src/data/rust",
        budget: DATA_BUDGET,
    },
    Build {
        what: "The Excel WebAssembly",
        features: &["--no-default-features", "--features", "excel"],
        name: "statlab_excel",
        folder: "src/files/rust",
        budget: EXCEL_BUDGET,
    },
    Build {
        what: "The outputs' WebAssembly",
        features: &["--no-default-features", "--features", "report"],
        name: "statlab_report",
        folder: "src/report/rust",
        budget: REPORT_BUDGET,
    },
];

fn wasm(args: &[String]) -> Result<()> {
    if !args.is_empty() {
        return Err("Usage: cargo xtask wasm".to_owned());
    }
    let root = root();
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());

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
    let wasm_opt = root.join(if cfg!(windows) { "node_modules/.bin/wasm-opt.cmd" } else { "node_modules/.bin/wasm-opt" });
    if !wasm_opt.exists() {
        return Err("wasm-opt is missing: run npm ci (it comes from npm's binaryen package).".to_owned());
    }

    for build in &BUILDS {
        run(Command::new(&cargo)
            .current_dir(&root)
            .args(["build", "--quiet", "--locked", "--profile", "wasm", "--package", "statlab-web", "--target", TARGET])
            .args(build.features))?;
        let compiled = root.join(format!("target/{TARGET}/wasm/statlab_web.wasm"));
        let staging = root.join("target").join(build.name);
        if staging.exists() {
            fs::remove_dir_all(&staging).map_err(|error| error.to_string())?;
        }
        run(Command::new("wasm-bindgen")
            .arg("--target")
            .arg("web")
            .arg("--out-name")
            .arg(build.name)
            .arg("--out-dir")
            .arg(&staging)
            .arg(&compiled))?;
        let wasm = staging.join(format!("{}_bg.wasm", build.name));
        run(Command::new(&wasm_opt).arg("-Oz").arg(&wasm).arg("-o").arg(&wasm))?;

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
        println!("{summary}");
    }
    Ok(())
}

/// The licenses of the crates compiled into the engine's WebAssembly: statlab-web's normal
/// dependencies for wasm32, not its build tools or procedural macros, and not StatLab's own crates.
/// For a crate offered under a choice of licenses, MIT's text; for one under several at once
/// (such as Unicode-3.0 as well), each text.
fn rust_licenses() -> Result<String> {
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

    let mut crates: Vec<&serde_json::Value> =
        seen.iter().filter_map(|id| package(id)).filter(|package| !package["source"].is_null()).collect();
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
        let mut files: Vec<&str> = Vec::new();
        // The MIT text where a crate offers a choice, else its one license file, whatever its name.
        files.push(
            ["LICENSE-MIT", "LICENSE", "LICENSE.txt", "LICENSE.md"]
                .into_iter()
                .find(|file| folder.join(file).exists())
                .unwrap_or("LICENSE"),
        );
        if license.contains("AND") && folder.join("LICENSE-UNICODE").exists() {
            files.push("LICENSE-UNICODE");
        }
        for file in files {
            let body = fs::read_to_string(folder.join(file)).map_err(|error| format!("{name} {version}, {file}: {error}"))?;
            text.push('\n');
            text.push_str(body.trim_end());
            text.push('\n');
        }
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::locked_version;

    /// The site's list of the engine's licenses matches Cargo.lock: run `cargo xtask licenses`.
    #[test]
    fn serves_the_licenses_of_the_crates_in_the_engine() {
        let written = std::fs::read_to_string(super::root().join(super::LICENSES)).unwrap_or_default();
        assert!(written == super::rust_licenses().unwrap(), "public/licenses/rust.txt is out of date: run cargo xtask licenses");
        for name in ["serde_json", "wasm-bindgen", "Unicode"] {
            assert!(written.contains(name), "{name}");
        }
    }

    #[test]
    fn reads_a_version_from_cargo_lock() {
        let lock = "[[package]]\nname = \"wasm-bindgen\"\nversion = \"0.2.130\"\n\n[[package]]\nname = \"wasm-bindgen-macro\"\nversion = \"0.2.130\"\n";
        assert_eq!(locked_version(lock, "wasm-bindgen").as_deref(), Some("0.2.130"));
        assert_eq!(locked_version(lock, "serde"), None);
    }

    /// The script that installs the CLI on build machines installs the version Cargo.lock has.
    #[test]
    fn installs_the_wasm_bindgen_cli_the_crate_needs() {
        let root = super::root();
        let lock = std::fs::read_to_string(root.join("Cargo.lock")).unwrap();
        let script = std::fs::read_to_string(root.join("scripts/rust/cargo.sh")).unwrap();
        let pinned = script.lines().find_map(|line| line.strip_prefix("WASM_BINDGEN=")).unwrap();
        assert_eq!(Some(pinned.to_owned()), locked_version(&lock, "wasm-bindgen"));
    }
}
