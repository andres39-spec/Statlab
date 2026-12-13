//! The site against the limits of Cloudflare's free plan, a translation of v1's
//! `src/site/assetLimits.ts`. The free plan serves a Worker's static assets up to 20,000 files and
//! 25 MiB a file. The build checks the site against lower limits, so it fails, and says why, well
//! before a deploy would; the paid plan raises the file count, not the size of a file.

use statlab_data::js::{round, to_fixed};

pub struct Limits {
    pub files: usize,
    pub file_bytes: u64,
}

const MIB: u64 = 1024 * 1024;
pub const CLOUDFLARE_FREE: Limits = Limits { files: 20_000, file_bytes: 25 * MIB };
pub const ASSET_LIMITS: Limits = Limits { files: 15_000, file_bytes: 20 * MIB };
/// 80% of the limits: the build still passes, but warns, so there is time to act.
pub const ASSET_WARNING: Limits = Limits { files: 12_000, file_bytes: 16 * MIB };

/// A built file: its path from the site's root, such as assets/statlab_engine_bg-1a2b3c.wasm, and
/// its size.
pub struct AssetFile {
    pub path: String,
    pub bytes: u64,
}

fn mib(bytes: u64) -> String {
    format!("{} MiB", to_fixed(bytes as f64 / MIB as f64, 1))
}

/// A count as `toLocaleString('en-US')` writes it.
fn count(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn share(part: f64, whole: f64) -> String {
    format!("{}%", round(part / whole * 100.0))
}

/// What is over the limits, one sentence each; none when the site fits.
pub fn asset_problems(files: &[AssetFile], limits: &Limits) -> Vec<String> {
    let mut problems = Vec::new();
    if files.len() > limits.files {
        problems.push(format!(
            "The site has {} files, more than this check allows ({}); Cloudflare's free plan stops at {}.",
            count(files.len()),
            count(limits.files),
            count(CLOUDFLARE_FREE.files)
        ));
    }
    for file in files {
        if file.bytes > limits.file_bytes {
            problems.push(format!(
                "{} is {}, more than this check allows ({}); Cloudflare serves files up to {}.",
                file.path,
                mib(file.bytes),
                mib(limits.file_bytes),
                mib(CLOUDFLARE_FREE.file_bytes)
            ));
        }
    }
    problems
}

/// What is above 80% of the limits but within them, one sentence each.
pub fn asset_warnings(files: &[AssetFile], limits: &Limits, warning: &Limits) -> Vec<String> {
    let mut warnings = Vec::new();
    if files.len() > warning.files && files.len() <= limits.files {
        warnings.push(format!(
            "The site has {} files, {} of the {} this check allows; the build fails above that.",
            count(files.len()),
            share(files.len() as f64, limits.files as f64),
            count(limits.files)
        ));
    }
    for file in files {
        if file.bytes > warning.file_bytes && file.bytes <= limits.file_bytes {
            warnings.push(format!(
                "{} is {}, {} of the {} this check allows for a file; the build fails above that.",
                file.path,
                mib(file.bytes),
                share(file.bytes as f64, limits.file_bytes as f64),
                mib(limits.file_bytes)
            ));
        }
    }
    warnings
}

/// One line on how close the site is to the limits, for the build's log.
pub fn asset_summary(files: &[AssetFile], limits: &Limits) -> String {
    let mut largest: Option<&AssetFile> = None;
    for file in files {
        if largest.is_none_or(|top| file.bytes > top.bytes) {
            largest = Some(file);
        }
    }
    let size =
        largest.map_or(String::new(), |file| format!("; largest {} at {} of {}", file.path, mib(file.bytes), mib(limits.file_bytes)));
    format!("Site assets: {} files of {}{size}.", count(files.len()), count(limits.files))
}

/// The check's findings for GitHub Actions: annotations, which the run's page and the pull request's
/// checks show, and Markdown for the run's summary (GITHUB_STEP_SUMMARY).
pub fn github_report(summary: &str, warnings: &[String], problems: &[String]) -> (Vec<String>, String) {
    // A workflow command is one line: GitHub reads %0A as a line break and %25 as %.
    let escape = |text: &str| text.replace('%', "%25").replace('\r', "%0D").replace('\n', "%0A");
    let one_line = |text: &str| {
        let mut out = String::new();
        for (index, line) in text.split('\n').enumerate() {
            if index > 0 {
                out = out.trim_end().to_owned();
                out.push(' ');
                out.push_str(line.trim_start());
            } else {
                out.push_str(line);
            }
        }
        out
    };
    let mut annotations: Vec<String> = warnings.iter().map(|warning| format!("::warning title=Site size::{}", escape(warning))).collect();
    annotations.extend(problems.iter().map(|problem| format!("::error title=Site size::{}", escape(problem))));
    let mut lines = vec!["### Site size on Cloudflare's free plan".to_owned(), String::new(), summary.to_owned(), String::new()];
    lines.extend(problems.iter().map(|problem| format!("- **Too large:** {}", one_line(problem))));
    lines.extend(warnings.iter().map(|warning| format!("- **Warning:** {}", one_line(warning))));
    if !problems.is_empty() || !warnings.is_empty() {
        lines.push(String::new());
    }
    (annotations, lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(n: usize, bytes: u64) -> Vec<AssetFile> {
        (0..n).map(|i| AssetFile { path: format!("f{i}.js"), bytes }).collect()
    }

    fn file(path: &str, mib: f64) -> AssetFile {
        AssetFile { path: path.to_owned(), bytes: (mib * MIB as f64) as u64 }
    }

    #[test]
    fn stay_below_cloudflares_free_plan() {
        const { assert!(ASSET_LIMITS.files < CLOUDFLARE_FREE.files && ASSET_LIMITS.file_bytes < CLOUDFLARE_FREE.file_bytes) };
    }

    #[test]
    fn pass_a_site_within_them_up_to_the_limits_themselves() {
        assert!(asset_problems(&files(ASSET_LIMITS.files, 1000), &ASSET_LIMITS).is_empty());
        assert!(asset_problems(&[file("scipy.whl", 20.0)], &ASSET_LIMITS).is_empty());
    }

    #[test]
    fn name_too_many_files_and_each_file_that_is_too_large() {
        assert_eq!(
            asset_problems(&files(ASSET_LIMITS.files + 1, 1000), &ASSET_LIMITS),
            ["The site has 15,001 files, more than this check allows (15,000); Cloudflare's free plan stops at 20,000."]
        );
        assert_eq!(
            asset_problems(&[file("pyodide/big.whl", 21.5), AssetFile { path: "a.js".into(), bytes: 10 }], &ASSET_LIMITS),
            ["pyodide/big.whl is 21.5 MiB, more than this check allows (20.0 MiB); Cloudflare serves files up to 25.0 MiB."]
        );
    }

    #[test]
    fn sum_up_how_close_the_site_is() {
        let site = [AssetFile { path: "a.js".into(), bytes: 10 }, file("pyodide/scipy.whl", 13.4)];
        assert_eq!(
            asset_summary(&site, &ASSET_LIMITS),
            "Site assets: 2 files of 15,000; largest pyodide/scipy.whl at 13.4 MiB of 20.0 MiB."
        );
    }

    #[test]
    fn warn_at_80_percent_of_the_limits_before_the_build_fails() {
        assert_eq!((ASSET_WARNING.files, ASSET_WARNING.file_bytes), (12_000, 16 * MIB));
        assert!(asset_warnings(&files(ASSET_WARNING.files, 1000), &ASSET_LIMITS, &ASSET_WARNING).is_empty());
        assert!(asset_warnings(&[file("scipy.whl", 16.0)], &ASSET_LIMITS, &ASSET_WARNING).is_empty());
        assert_eq!(
            asset_warnings(&files(ASSET_WARNING.files + 1, 1000), &ASSET_LIMITS, &ASSET_WARNING),
            ["The site has 12,001 files, 80% of the 15,000 this check allows; the build fails above that."]
        );
        assert_eq!(
            asset_warnings(
                &[file("pyodide/scipy.whl", 17.25), AssetFile { path: "a.js".into(), bytes: 10 }],
                &ASSET_LIMITS,
                &ASSET_WARNING
            ),
            ["pyodide/scipy.whl is 17.3 MiB, 86% of the 20.0 MiB this check allows for a file; the build fails above that."]
        );
    }

    #[test]
    fn leave_what_is_over_the_limits_to_the_problems_so_nothing_is_said_twice() {
        assert!(asset_warnings(&files(ASSET_LIMITS.files + 1, 1000), &ASSET_LIMITS, &ASSET_WARNING).is_empty());
        assert!(asset_warnings(&[file("big.whl", 21.0)], &ASSET_LIMITS, &ASSET_WARNING).is_empty());
    }

    #[test]
    fn write_annotations_and_a_run_summary_for_github_actions() {
        let (annotations, summary) = github_report(
            "Site assets: 12,001 files of 15,000; largest a.whl at 1.0 MiB of 20.0 MiB.",
            &["The site has 12,001 files, 80% of the 15,000 this check allows; the build fails above that.".to_owned()],
            &["b.whl is 21.0 MiB, more than this check allows (20.0 MiB);\nCloudflare serves files up to 25.0 MiB.".to_owned()],
        );
        assert_eq!(
            annotations,
            [
                // GitHub reads one line per command, so line breaks and % are escaped.
                "::warning title=Site size::The site has 12,001 files, 80%25 of the 15,000 this check allows; the build fails above that.",
                "::error title=Site size::b.whl is 21.0 MiB, more than this check allows (20.0 MiB);%0ACloudflare serves files up to 25.0 MiB.",
            ]
        );
        assert_eq!(
            summary,
            [
                "### Site size on Cloudflare's free plan",
                "",
                "Site assets: 12,001 files of 15,000; largest a.whl at 1.0 MiB of 20.0 MiB.",
                "",
                "- **Too large:** b.whl is 21.0 MiB, more than this check allows (20.0 MiB); Cloudflare serves files up to 25.0 MiB.",
                "- **Warning:** The site has 12,001 files, 80% of the 15,000 this check allows; the build fails above that.",
                "",
            ]
            .join("\n")
        );
    }

    #[test]
    fn write_a_plain_summary_when_the_site_is_well_within_the_limits() {
        let (annotations, summary) = github_report("Site assets: 2 files of 15,000.", &[], &[]);
        assert!(annotations.is_empty());
        assert_eq!(summary, "### Site size on Cloudflare's free plan\n\nSite assets: 2 files of 15,000.\n");
    }
}
