//! `cargo xtask site-publish <commit>`: puts the site GitHub Actions built (dist/) where Cloudflare
//! Workers Builds takes it from (.github/workflows/site.yml and scripts/rust/cargo.sh): one
//! `site-<commit>.tar.gz` and its SHA-256 among the files of the GitHub release `site-builds`. The
//! archive goes up before its sum, so a sum that is there has its archive. Builds past the newest
//! `KEPT` leave the release, which GitHub limits to 1,000 files. GitHub's own `gh` does the
//! requests, signed in by the workflow.

use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::build::files_under;
use crate::tarball::{TarFile, tar_gz};
use crate::{Result, root, run, sha256};

const REPOSITORY: &str = "repos/andres39-spec/Statlab";
/// The release that holds the builds.
const RELEASE: &str = "site-builds";
/// How many builds stay, the newest first.
const KEPT: usize = 40;

/// A file of the release.
#[derive(Clone, Debug, PartialEq)]
struct Asset {
    id: String,
    name: String,
    /// When it went up, as GitHub writes it (ISO 8601, so in the order of its text).
    created: String,
}

/// The commit a file of the release belongs to: `site-<commit>.<what>`.
fn commit_of(name: &str) -> Option<&str> {
    let commit = name.strip_prefix("site-")?.split('.').next()?;
    is_commit(commit).then_some(commit)
}

fn is_commit(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// The files of every build past the newest `kept`, by the time each build's last file went up.
fn outdated(assets: &[Asset], kept: usize) -> Vec<Asset> {
    let mut builds: Vec<(&str, &str)> = Vec::new();
    for asset in assets {
        let Some(commit) = commit_of(&asset.name) else { continue };
        match builds.iter_mut().find(|build| build.0 == commit) {
            Some(build) => build.1 = build.1.max(&asset.created),
            None => builds.push((commit, &asset.created)),
        }
    }
    builds.sort_by(|a, b| b.1.cmp(a.1));
    let old: Vec<&str> = builds.iter().skip(kept).map(|build| build.0).collect();
    assets.iter().filter(|asset| commit_of(&asset.name).is_some_and(|commit| old.contains(&commit))).cloned().collect()
}

/// Every file of dist/ in one archive, under `dist/`.
fn archive() -> Result<Vec<u8>> {
    let dist = root().join("dist");
    let names = files_under(&dist)?;
    if !names.iter().any(|name| name == "index.html") {
        return Err("dist/ has no site: run cargo xtask build first.".to_owned());
    }
    let mut files = Vec::new();
    for name in names {
        let data = fs::read(dist.join(&name)).map_err(|error| format!("{name}: {error}"))?;
        files.push((format!("dist/{name}"), data));
    }
    let files: Vec<TarFile> = files.iter().map(|(name, data)| TarFile { name, data, executable: false }).collect();
    tar_gz(&files, SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs()))
}

pub fn site_publish(args: &[String]) -> Result<()> {
    let commit = args.first().filter(|commit| is_commit(commit)).ok_or("Name the commit the site was built from, in full.")?;
    let bytes = archive()?;
    let folder = root().join("target/site");
    fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    let name = format!("site-{commit}.tar.gz");
    let sum = sha256(&bytes).iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    fs::write(folder.join(&name), &bytes).map_err(|error| error.to_string())?;
    fs::write(folder.join(format!("{name}.sha256")), format!("{sum}  {name}\n")).map_err(|error| error.to_string())?;
    println!("{name}: {:.1} MB, SHA-256 {sum}", bytes.len() as f64 / 1e6);
    for file in [name.clone(), format!("{name}.sha256")] {
        run(Command::new("gh").current_dir(root()).args(["release", "upload", RELEASE, "--clobber"]).arg(folder.join(file)))?;
    }
    println!("The site is on the release {RELEASE}.");
    // The site is up by now: files that can't be tidied away are no reason to fail.
    match tidy() {
        Ok(0) => {}
        Ok(count) => println!("{count} files of builds past the newest {KEPT} removed."),
        Err(message) => println!("Old builds not removed: {message}"),
    }
    Ok(())
}

fn tidy() -> Result<usize> {
    let release = run(Command::new("gh").args(["api", &format!("{REPOSITORY}/releases/tags/{RELEASE}"), "--jq", ".id"]))?;
    let path = format!("{REPOSITORY}/releases/{}/assets?per_page=100", release.trim());
    let list = run(Command::new("gh").args(["api", "--paginate", &path, "--jq", ".[] | [.id, .name, .created_at] | @tsv"]))?;
    let old = outdated(&read_assets(&list), KEPT);
    for asset in &old {
        run(Command::new("gh").args(["api", "-X", "DELETE", &format!("{REPOSITORY}/releases/assets/{}", asset.id)]))?;
    }
    Ok(old.len())
}

/// `gh`'s list, one file a line: its number, its name and its time, apart by tabs.
fn read_assets(list: &str) -> Vec<Asset> {
    list.lines()
        .filter_map(|line| {
            let mut fields = line.split('\t').map(str::to_owned);
            Some(Asset { id: fields.next()?, name: fields.next()?, created: fields.next()? })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_whole_builds_past_the_newest() {
        let commit = |digit: char| digit.to_string().repeat(40);
        let (a, b, c) = (commit('a'), commit('b'), commit('c'));
        let list = format!(
            "1\tsite-{a}.started\t2026-12-27T10:00:00Z\n2\tsite-{b}.tar.gz\t2026-12-27T10:05:00Z\n3\tsite-{a}.tar.gz\t2026-12-27T10:20:00Z\n\
             4\tsite-{c}.failed\t2026-12-27T09:00:00Z\n5\tsite-{b}.tar.gz.sha256\t2026-12-27T10:05:01Z\n6\tnotes.txt\t2020-01-01T00:00:00Z\n"
        );
        let assets = read_assets(&list);
        let ids = |kept| outdated(&assets, kept).into_iter().map(|asset| asset.id).collect::<Vec<_>>();
        assert_eq!(assets.len(), 6);
        assert!(ids(3).is_empty());
        assert_eq!(ids(2), ["4"]);
        // The build whose last file is newest stays, though another began after it.
        assert_eq!(ids(1), ["2", "4", "5"]);
        assert_eq!(ids(0), ["1", "2", "3", "4", "5"]);
    }

    #[test]
    fn knows_a_full_commit() {
        assert!(is_commit(&"0123456789abcdef".repeat(3)[..40]));
        for other in ["", "main", "066be9a", &"g".repeat(40), &"a".repeat(41)] {
            assert!(!is_commit(other), "{other}");
        }
        assert_eq!(commit_of("site-builds.txt"), None);
    }

    /// The workflow, the build machines' script and this file must name the same release and files.
    #[test]
    fn the_workflow_and_the_script_name_the_same_files() {
        let workflow = fs::read_to_string(root().join(".github/workflows/site.yml")).unwrap();
        let script = fs::read_to_string(root().join("scripts/rust/cargo.sh")).unwrap();
        assert!(workflow.contains("cargo xtask site-publish"));
        assert!(workflow.contains(&format!("gh release upload {RELEASE} ")));
        assert!(script.contains(&format!("https://github.com/{}/releases/download/{RELEASE}/site-", &REPOSITORY["repos/".len()..])));
        for marker in [".started", ".failed"] {
            assert!(workflow.contains(marker) && script.contains(marker), "{marker}");
        }
    }
}
