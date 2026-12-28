//! Node's `path.basename` and `path.extname`, which v1 named its files with, for the native
//! programs: by `path.posix`'s rules, or `path.win32`'s on Windows (`\` separates too, and a drive
//! such as `C:` starts the path). The npx package asks Node's own `node:path` instead.

fn is_separator(c: char, windows: bool) -> bool {
    c == '/' || (windows && c == '\\')
}

/// The path without a Windows drive in front (`C:`), as `path.win32` skips it.
fn without_drive(path: &str, windows: bool) -> &str {
    let bytes = path.as_bytes();
    if windows && bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' { &path[2..] } else { path }
}

/// `path.basename(path)`: the last part, after any separators at the end are dropped.
pub fn basename(path: &str, windows: bool) -> &str {
    let trimmed = without_drive(path, windows).trim_end_matches(|c| is_separator(c, windows));
    trimmed.rfind(|c| is_separator(c, windows)).map_or(trimmed, |at| &trimmed[at + 1..])
}

/// `path.extname(path)`: the last part from its last dot, unless that dot starts it or the part is
/// `..`; dots alone before it still count, so `..pdf` gives `.pdf` and `...` gives `.`.
pub fn extname(path: &str, windows: bool) -> &str {
    let base = basename(path, windows);
    match base.rfind('.') {
        Some(at) if at > 0 && base != ".." => &base[at..],
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::{basename, extname};

    /// What Node 22's `path.posix` and `path.win32` give.
    #[test]
    fn names_files_as_node_does() {
        let posix = [
            ("lot.csv", "lot.csv", ".csv"),
            ("out/lot.statlab", "lot.statlab", ".statlab"),
            ("out/lot.statlab/", "lot.statlab", ".statlab"),
            ("..pdf", "..pdf", ".pdf"),
            ("...md", "...md", ".md"),
            ("...", "...", "."),
            ("..", "..", ""),
            (".", ".", ""),
            (".pdf", ".pdf", ""),
            ("a.", "a.", "."),
            ("a..", "a..", "."),
            (".a.pdf", ".a.pdf", ".pdf"),
            ("a\\b.csv", "a\\b.csv", ".csv"),
            ("C:lot.csv", "C:lot.csv", ".csv"),
            ("/", "", ""),
            ("", "", ""),
        ];
        for (path, base, ext) in posix {
            assert_eq!((basename(path, false), extname(path, false)), (base, ext), "posix {path}");
        }
        let win32 = [
            ("a\\b.csv", "b.csv", ".csv"),
            ("C:\\data\\lot.xlsx", "lot.xlsx", ".xlsx"),
            ("C:lot.csv", "lot.csv", ".csv"),
            ("C:.pdf", ".pdf", ""),
            ("dir/sub\\..pdf", "..pdf", ".pdf"),
            ("a\\", "a", ""),
        ];
        for (path, base, ext) in win32 {
            assert_eq!((basename(path, true), extname(path, true)), (base, ext), "win32 {path}");
        }
    }
}
