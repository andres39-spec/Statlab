//! The notices of code and data StatLab takes from other projects (`cargo xtask notices`). Parts of
//! StatLab's Rust translate other projects' code (SciPy's, NumPy's, CPython's, fflate's, the Excel
//! libraries', marked's, TanStack Virtual's) or carry their data (ICU's tables, Adobe's font
//! metrics), and their licenses ask that their notices go with every copy. Each notice's text is in
//! `xtask/notices/`; this writes each published crate's `NOTICE` with the notices of what it holds,
//! and the site's `public/licenses/translated.txt` with all of them. A test holds the written files to
//! these.

use std::fmt::Write as _;

use crate::{Result, root};

/// Each crate published on crates.io, and the notices of what its code holds.
pub const CRATES: [(&str, &[&str]); 5] = [
    ("statlab-core", &["scipy", "numpy", "cpython"]),
    ("statlab-engine", &["scipy", "numpy", "cpython"]),
    ("statlab-data", &["fflate", "read-excel-file", "write-excel-file", "unicode"]),
    ("statlab-report", &["unicode", "adobe-afm"]),
    ("statlab-cli", &["unicode"]),
];

/// The notices of everything the site serves (the interface, the engine, the Learn pages).
const SITE: [&str; 10] =
    ["scipy", "numpy", "cpython", "fflate", "read-excel-file", "write-excel-file", "unicode", "adobe-afm", "marked", "tanstack-virtual"];

/// Where the site's notices are written.
pub const SITE_NOTICES: &str = "public/licenses/translated.txt";

const RULE: &str = "==============================================================================";

fn notice(id: &str) -> Result<String> {
    let path = root().join("xtask/notices").join(format!("{id}.txt"));
    std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))
}

fn assemble(opening: &str, ids: &[&str]) -> Result<String> {
    let mut out = String::from(opening);
    for id in ids {
        let text = notice(id)?;
        let (title, rest) = text.split_once('\n').ok_or_else(|| format!("xtask/notices/{id}.txt has no title"))?;
        write!(out, "\n{RULE}\n{title}\n{RULE}\n\n{rest}").unwrap();
    }
    Ok(out)
}

/// A crate's `NOTICE`.
pub fn crate_notice(name: &str, ids: &[&str]) -> Result<String> {
    assemble(
        &format!(
            "{name} is StatLab's (https://statlab.cc), copyright (c) 2026 Andres Ledezma, under the GNU\n\
             AGPL, version 3 (LICENSE). Parts of it translate code from, or carry data of, the projects\n\
             below, under their own licenses, whose notices follow.\n"
        ),
        ids,
    )
}

/// The site's `translated.txt`.
pub fn site_notices() -> Result<String> {
    assemble(
        "StatLab's Rust code (rust.txt) translates code from, or carries data of, the projects below,\n\
         under their own licenses, whose notices follow.\n",
        &SITE,
    )
}

/// Every file `cargo xtask notices` writes, with its text.
pub fn written() -> Result<Vec<(String, String)>> {
    let mut files = Vec::new();
    for (name, ids) in CRATES {
        files.push((format!("crates/{name}/NOTICE"), crate_notice(name, ids)?));
    }
    files.push((SITE_NOTICES.to_owned(), site_notices()?));
    Ok(files)
}

/// `cargo xtask notices`: writes each crate's NOTICE and the site's notices.
pub fn notices() -> Result<()> {
    for (path, text) in written()? {
        std::fs::write(root().join(&path), text).map_err(|error| format!("{path}: {error}"))?;
    }
    Ok(())
}

/// The version the published crates share (`[workspace.package]` in Cargo.toml).
pub fn crates_version(manifest: &str) -> Option<String> {
    let package = &manifest[manifest.find("[workspace.package]")?..];
    let line = package.lines().find(|line| line.starts_with("version = \""))?;
    Some(line.split('"').nth(1)?.to_owned())
}

/// `cargo xtask crates-tag <tag>`: the crates.io workflow's check that its tag, `crates-v<version>`,
/// names the version the crates carry.
pub fn crates_tag(args: &[String]) -> Result<()> {
    let tag = args.first().ok_or("Name the tag, such as crates-v0.1.0.")?;
    let manifest = std::fs::read_to_string(root().join("Cargo.toml")).map_err(|error| error.to_string())?;
    let version = crates_version(&manifest).ok_or("Cargo.toml has no [workspace.package] version")?;
    if tag != &format!("crates-v{version}") {
        return Err(format!("The tag {tag} does not name the crates' version, {version}: tag crates-v{version}."));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{CRATES, SITE, crates_version, written};
    use crate::root;

    /// Each published crate's NOTICE and the site's translated.txt match xtask/notices/: run
    /// `cargo xtask notices`.
    #[test]
    fn writes_the_notices_of_the_code_statlab_translates() {
        for (path, text) in written().unwrap() {
            let found = std::fs::read_to_string(root().join(&path)).unwrap_or_default();
            assert!(found == text, "{path} is out of date: run cargo xtask notices");
        }
        // Every notice is served by the site, and every notice file is used.
        for (_, ids) in CRATES {
            for id in ids {
                assert!(SITE.contains(id), "{id}");
            }
        }
        let mut files: Vec<String> = std::fs::read_dir(root().join("xtask/notices"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap().trim_end_matches(".txt").to_owned())
            .collect();
        files.sort();
        let mut site: Vec<String> = SITE.iter().map(|id| (*id).to_owned()).collect();
        site.sort();
        assert_eq!(files, site);
    }

    #[test]
    fn reads_the_crates_version() {
        let manifest = std::fs::read_to_string(root().join("Cargo.toml")).unwrap();
        let version = crates_version(&manifest).unwrap();
        assert!(version.split('.').count() == 3 && version.split('.').all(|part| part.parse::<u32>().is_ok()), "{version}");
        assert!(super::crates_tag(&[format!("crates-v{version}")]).is_ok());
        assert!(super::crates_tag(&["crates-v99.0.0".to_owned()]).is_err());
    }

    /// Each published crate carries StatLab's license as the repository has it, and a license
    /// field that names every license its notices bring.
    #[test]
    fn publishes_each_crate_with_its_licenses() {
        let license = std::fs::read_to_string(root().join("LICENSE")).unwrap();
        for (name, ids) in CRATES {
            let copy = std::fs::read_to_string(root().join(format!("crates/{name}/LICENSE"))).unwrap_or_default();
            assert!(copy == license, "crates/{name}/LICENSE is not the repository's LICENSE");
            let manifest = std::fs::read_to_string(root().join(format!("crates/{name}/Cargo.toml"))).unwrap();
            let field = manifest.lines().find(|line| line.starts_with("license =")).unwrap_or_else(|| panic!("{name}: no license"));
            // Adobe's needs no more than the notice itself.
            for (spdx, from) in [
                ("BSD-3-Clause", ["scipy", "numpy"]),
                ("MIT", ["fflate", "read-excel-file"]),
                ("PSF-2.0", ["cpython"; 2]),
                ("Unicode-3.0", ["unicode"; 2]),
            ] {
                let needed = from.iter().any(|id| ids.contains(id));
                assert_eq!(needed, field.contains(spdx), "{name}: {field}");
            }
            assert!(field.contains("\"AGPL-3.0-only"), "{name}: {field}");
            assert!(manifest.contains("readme = \"README.md\""), "{name}: no readme");
            assert!(root().join(format!("crates/{name}/README.md")).exists(), "{name}: no README.md");
        }
    }
}
