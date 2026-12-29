//! Checks of the repository's own files that no crate builds from: the command line's address
//! wherever a command names it, and the Claude Code plugin with its marketplace. v1's
//! `src/node/cliAddress.test.ts` and `src/node/plugin.test.ts`.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

fn root() -> PathBuf {
    super::root()
}

fn text(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn json_of(path: &str) -> Value {
    serde_json::from_str(&text(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The command line's version, `CLI_VERSION` in crates/statlab-cli/src/lib.rs.
fn cli_version() -> String {
    super::cli_version(&text("crates/statlab-cli/src/lib.rs")).expect("CLI_VERSION in statlab-cli")
}

/// This version's package, which `npx -y <address>` runs; the site keeps only the current one.
fn cli_tarball() -> String {
    format!("https://statlab.cc/cli/statlab-{}.tgz", cli_version())
}

/// Always the newest version: `npm install -g` fetches it again each time it is run.
const CLI_LATEST: &str = "https://statlab.cc/cli/statlab.tgz";

fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir).unwrap().filter_map(Result::ok).map(|entry| entry.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() { files_under(&path, out) } else { out.push(path) }
    }
}

/// Every file a user reads a command in, and the plugin's own files.
fn sources() -> Vec<(String, String)> {
    let root = root();
    let mut paths: Vec<PathBuf> = [
        "README.md",
        "src/guide/guide.en.md",
        "src/guide/guide.es.md",
        "crates/statlab-report/src/examples/aiGuide.en.md",
        "crates/statlab-report/src/examples/aiGuide.es.md",
    ]
    .iter()
    .map(|path| root.join(path))
    .collect();
    files_under(&root.join("content/learn"), &mut paths);
    files_under(&root.join("plugins"), &mut paths);
    paths.push(root.join(".claude-plugin/marketplace.json"));
    paths
        .into_iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(&path).ok()?;
            Some((path.strip_prefix(&root).unwrap().to_string_lossy().into_owned(), text))
        })
        .collect()
}

/// Whether a line runs npx (with its options) on `address`: `npx -y https://statlab.cc/cli/statlab.tgz mcp`.
fn npx_runs(line: &str, address: &str) -> bool {
    line.match_indices("npx").any(|(at, _)| {
        let starts_word = !line[..at].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_');
        let mut words = line[at + 3..].split_whitespace();
        if !starts_word || !line[at + 3..].starts_with(char::is_whitespace) {
            return false;
        }
        words.find(|word| !word.starts_with('-')).is_some_and(|word| word.starts_with(address))
    })
}

#[test]
fn the_address_carries_the_rust_command_lines_own_version() {
    let version = cli_version();
    assert!(text("crates/statlab-cli/src/lib.rs").contains(&format!("pub const CLI_VERSION: &str = \"{version}\";")));
    assert!(text("crates/statlab-cli/src/lib.rs").contains("https://statlab.cc/cli/statlab-{CLI_VERSION}.tgz"));
    assert!(text("xtask/src/build.rs").contains(&format!("npm install -g {CLI_LATEST}")));
}

#[test]
fn the_address_is_this_versions_wherever_a_version_is_named() {
    let version = cli_version();
    let prefix = "statlab.cc/cli/statlab-";
    let mut stale = Vec::new();
    for (path, text) in sources() {
        for (at, _) in text.match_indices(prefix) {
            let named: String = text[at + prefix.len()..].chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            let Some(named) = named.strip_suffix('.').filter(|_| text[at + prefix.len() + named.len()..].starts_with("tgz")) else {
                continue;
            };
            if named != version {
                stale.push(format!("{path}: {prefix}{named}.tgz"));
            }
        }
    }
    assert_eq!(stale, Vec::<String>::new());
}

#[test]
fn the_address_after_npx_is_never_the_newest_versions_which_npx_would_keep() {
    assert!(npx_runs(&format!("npx -y {CLI_LATEST} mcp"), CLI_LATEST));
    assert!(npx_runs(&format!("npx --yes {CLI_LATEST}"), CLI_LATEST));
    assert!(!npx_runs(&format!("npx -y {} mcp", cli_tarball()), CLI_LATEST));
    let unversioned: Vec<String> = sources()
        .into_iter()
        .flat_map(|(path, text)| {
            text.lines().filter(|line| npx_runs(line, CLI_LATEST)).map(|line| format!("{path}: {}", line.trim())).collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(unversioned, Vec::<String>::new());
    // The help, in English and Spanish, names this version's address through {tarball}.
    let words = text("crates/statlab-cli/src/words.rs");
    let start = words.find("pub const cliHelp").unwrap();
    let help = &words[start..start + 1 + words[start + 1..].find("pub const").unwrap()];
    assert_eq!(help.matches("npx -y {tarball} mcp").count(), 4);
}

#[test]
fn the_address_appears_in_the_guide_in_both_languages() {
    for path in ["src/guide/guide.en.md", "src/guide/guide.es.md"] {
        assert!(text(path).contains(&format!("npx -y {}", cli_tarball())), "{path}");
    }
}

const PLUGIN: &str = "plugins/statlab";
const INSTALL: [&str; 2] = ["claude plugin marketplace add andres39-spec/Statlab", "claude plugin install statlab@statlab"];

#[test]
fn the_plugin_is_listed_by_the_repositorys_marketplace_as_statlab_at_statlab() {
    let marketplace = json_of(".claude-plugin/marketplace.json");
    assert_eq!(marketplace["name"], "statlab");
    assert_eq!(marketplace["owner"]["name"], "StatLab SPC");
    let plugins = marketplace["plugins"].as_array().unwrap();
    assert_eq!(plugins.len(), 1);
    assert_eq!(plugins[0]["name"], "statlab");
    assert_eq!(plugins[0]["source"], format!("./{PLUGIN}"));
    assert_eq!(json_of(&format!("{PLUGIN}/.claude-plugin/plugin.json"))["name"], "statlab");
}

#[test]
fn the_plugin_has_the_command_lines_version_so_a_new_one_reaches_users_when_they_update_it() {
    // Users keep their copy of a plugin until its version changes, and the plugin changes when the
    // command line's address does; the marketplace names no version of its own.
    assert_eq!(json_of(&format!("{PLUGIN}/.claude-plugin/plugin.json"))["version"], cli_version());
    assert!(json_of(".claude-plugin/marketplace.json")["plugins"][0].get("version").is_none());
}

#[test]
fn the_plugin_has_the_apps_icon_and_names_the_hosts_it_reaches() {
    let icon = std::fs::read(root().join(PLUGIN).join(".claude-plugin/icon.png")).unwrap();
    assert!(icon == std::fs::read(root().join("public/icon-512.png")).unwrap());
    // npx fetches the command line from statlab.cc; it has no dependencies and downloads nothing else.
    assert_eq!(json_of(&format!("{PLUGIN}/.claude-plugin/plugin.json"))["network"], json!({ "hosts": ["statlab.cc"] }));
}

#[test]
fn the_plugin_starts_statlab_mcp_from_this_versions_address() {
    assert_eq!(
        json_of(&format!("{PLUGIN}/.mcp.json")),
        json!({ "mcpServers": { "statlab": { "command": "npx", "args": ["-y", cli_tarball(), "mcp"] } } })
    );
}

#[test]
fn the_plugin_tells_people_how_to_install_it_here_and_in_the_guide() {
    for path in [&format!("{PLUGIN}/README.md"), "src/guide/guide.en.md", "src/guide/guide.es.md"] {
        for command in INSTALL {
            assert!(text(path).contains(command), "{path}: {command}");
        }
    }
}

#[test]
fn the_plugin_keeps_trademarks_out() {
    for path in
        [format!("{PLUGIN}/README.md"), format!("{PLUGIN}/.claude-plugin/plugin.json"), ".claude-plugin/marketplace.json".to_owned()]
    {
        let lower = text(&path).to_lowercase();
        for name in [concat!("mini", "tab"), "red x", "shainin", "isoplot", "sixpack"] {
            assert!(!lower.contains(name), "{path}: {name}");
        }
    }
}

/// Show code shows the Python templates and the engine's own Rust sources, so none of them may name
/// another product: CLAUDE.md keeps the leading package's name out of everything a user sees.
#[test]
fn show_code_names_no_other_product() {
    let mut found = Vec::new();
    for folder in ["crates/statlab-report/src/scripts", "crates/statlab-engine/src", "crates/statlab-core/src"] {
        let mut stack = vec![root().join(folder)];
        while let Some(path) = stack.pop() {
            if path.is_dir() {
                stack.extend(std::fs::read_dir(&path).unwrap().map(|entry| entry.unwrap().path()));
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                for (number, line) in text.lines().enumerate() {
                    if line.contains(concat!("Mini", "tab")) {
                        found.push(format!("{}:{}", path.display(), number + 1));
                    }
                }
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// Search engines don't load the interface (its file is larger than they fetch), so what they know of
/// the app is what index.html says itself.
#[test]
fn the_page_tells_search_engines_what_statlab_is() {
    let page = text("index.html");
    let blocks: Vec<Value> = page
        .split("<script type=\"application/ld+json\">")
        .skip(1)
        .map(|rest| serde_json::from_str(rest.split("</script>").next().unwrap()).expect("structured data in JSON"))
        .collect();
    let app = blocks.iter().find(|block| block["@type"] == "WebApplication").expect("the app");
    assert!(text("Cargo.toml").contains("license = \"AGPL-3.0-only\""));
    assert_eq!(app["license"], "https://www.gnu.org/licenses/agpl-3.0.html");
    assert!(blocks.iter().any(|block| block["@type"] == "WebSite" && block["name"] == "StatLab SPC"));

    let welcome = page.split("<dialog id=\"welcome\"").nth(1).and_then(|rest| rest.split("</dialog>").next()).expect("the first screen");
    assert_eq!(page.matches("<h1>").count(), 1);
    // OK closes it in the browser itself, before anything has loaded.
    assert!(welcome.contains("<form method=\"dialog\"") && welcome.contains(" autofocus>OK</button>"));
    for lang in ["en", "es"] {
        let root = if lang == "en" { "/learn/" } else { "/es/aprende/" };
        let articles = article_links(welcome, root);
        assert!(articles.len() >= 8, "{articles:?}");
        for slug in articles {
            let known = std::fs::read_dir(crate::root().join("content/learn").join(lang))
                .unwrap()
                .any(|file| std::fs::read_to_string(file.unwrap().path()).unwrap().contains(&format!("\nslug: {slug}\n")));
            assert!(known, "{root}{slug}/");
        }
    }
}

/// The articles a page links to under `root`, by the last part of their addresses.
fn article_links<'a>(page: &'a str, root: &str) -> Vec<&'a str> {
    let start = format!("href=\"{root}");
    let mut found = Vec::new();
    for rest in page.split(start.as_str()).skip(1) {
        let slug = rest.split('"').next().unwrap();
        if !slug.is_empty() {
            found.push(slug.strip_suffix('/').unwrap_or_else(|| panic!("{root}{slug} has no final slash")));
        }
    }
    found
}
