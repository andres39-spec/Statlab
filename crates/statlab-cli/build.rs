//! The commit the command line was built from (v1's `__APP_COMMIT__`), from STATLAB_COMMIT or
//! Workers Builds' WORKERS_CI_COMMIT_SHA, or "dev". Its Learn links are in `src/learn_links.rs`,
//! which `cargo xtask learn-links` writes from content/learn/.

use std::fmt::Write as _;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-env-changed=WORKERS_CI_COMMIT_SHA");
    println!("cargo:rerun-if-env-changed=STATLAB_COMMIT");
    let mut out = String::new();
    let commit = std::env::var("STATLAB_COMMIT").or_else(|_| std::env::var("WORKERS_CI_COMMIT_SHA")).unwrap_or_default();
    let commit: String = commit.chars().take(7).collect();
    let commit = if commit.is_empty() { "dev".to_owned() } else { commit };
    writeln!(out, "/// The commit the command line was built from (v1's `__APP_COMMIT__`).\npub const BUILD: &str = {commit:?};").unwrap();
    let path = Path::new(&std::env::var("OUT_DIR").unwrap()).join("site.rs");
    std::fs::write(path, out).unwrap();
}
