//! The native program's surroundings (v1's `src/node/cliIo.ts`): the files on disk, the terminal,
//! the system's locale and time zone, and `crate::locale` where v1 asks `Intl`.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, Write};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use statlab_data::regional::Regional;

use crate::{Io, NaturalOrder, locale};

pub struct NativeIo {
    cwd: PathBuf,
    locale: String,
    ids: u64,
}

impl NativeIo {
    pub fn new() -> Self {
        let cwd = std::env::current_dir().unwrap_or_default();
        let locale = locale::system_locale(&system_locale_name());
        NativeIo { cwd, locale, ids: 0 }
    }
}

/// The system's locale as Node's ICU finds it. On Unix, macOS included: `LC_ALL`, else
/// `LC_MESSAGES`, else `LANG`, never `LANGUAGE` (ICU's `uprv_getPOSIXIDForDefaultLocale`). On
/// Windows, ICU asks for the Regional format (`GetUserDefaultLocaleName`), which takes `unsafe` to
/// call; this asks for the display language instead, which is the same unless they were set apart.
fn system_locale_name() -> String {
    #[cfg(unix)]
    {
        posix_locale(|name| std::env::var(name).ok())
    }
    #[cfg(not(unix))]
    {
        sys_locale::get_locale().unwrap_or_default()
    }
}

/// The first of `LC_ALL`, `LC_MESSAGES` and `LANG` that is set and not empty, or nothing.
#[cfg_attr(not(unix), allow(dead_code))]
fn posix_locale(get: impl Fn(&str) -> Option<String>) -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter().find_map(|name| get(name).filter(|value| !value.is_empty())).unwrap_or_default()
}

impl Default for NativeIo {
    fn default() -> Self {
        Self::new()
    }
}

/// `path.resolve`: the path made absolute and its `.` and `..` worked out, without asking the disk.
fn resolve(cwd: &Path, file: &str) -> PathBuf {
    let mut out = PathBuf::new();
    for component in cwd.join(file).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// What went wrong with a file, without Rust's "(os error 2)".
fn detail(error: &std::io::Error) -> String {
    let text = error.to_string();
    match text.rfind(" (os error ") {
        Some(at) => text[..at].to_owned(),
        None => text,
    }
}

impl Io for NativeIo {
    fn cwd(&self) -> String {
        self.cwd.to_string_lossy().into_owned()
    }
    fn locale(&self) -> String {
        self.locale.clone()
    }
    fn now(&self) -> f64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |time| time.as_millis() as f64)
    }
    fn time_zone_offset(&self, time: f64) -> f64 {
        let Ok(timestamp) = jiff::Timestamp::from_millisecond(time as i64) else { return 0.0 };
        f64::from(jiff::tz::TimeZone::system().to_offset(timestamp).seconds()) / 60.0
    }
    fn resolve(&self, file: &str) -> String {
        resolve(&self.cwd, file).to_string_lossy().into_owned()
    }
    fn read_file(&mut self, path: &str) -> Result<Vec<u8>, String> {
        std::fs::read(path).map_err(|error| detail(&error))
    }
    fn write_file(&mut self, path: &str, data: &[u8]) -> Result<(), String> {
        if let Some(folder) = Path::new(path).parent() {
            std::fs::create_dir_all(folder).map_err(|error| detail(&error))?;
        }
        std::fs::write(path, data).map_err(|error| detail(&error))
    }
    fn out(&mut self, line: &str) {
        let mut out = std::io::stdout().lock();
        // A closed pipe (`statlab --help | head`) is not the command's failure.
        let _ = writeln!(out, "{line}").and_then(|()| out.flush());
    }
    fn err(&mut self, line: &str) {
        let _ = writeln!(std::io::stderr().lock(), "{line}");
    }
    fn read_line(&mut self) -> Option<String> {
        let mut bytes = Vec::new();
        match std::io::stdin().lock().read_until(b'\n', &mut bytes) {
            Ok(0) | Err(_) => None,
            Ok(_) => {
                while bytes.last().is_some_and(|b| *b == b'\n' || *b == b'\r') {
                    bytes.pop();
                }
                Some(String::from_utf8_lossy(&bytes).into_owned())
            }
        }
    }
    fn regional_for(&self, locale: &str) -> Regional {
        locale::regional_for(locale)
    }
    fn valid_locale(&self, tag: &str) -> bool {
        locale::valid_locale(tag)
    }
    fn natural_order(&self) -> NaturalOrder {
        Box::new(locale::natural_compare)
    }
    /// v1's `newEntryId`: `e-` and a random UUID (version 4).
    fn new_entry_id(&mut self) -> String {
        self.ids += 1;
        let random = |salt: u64| {
            let mut hasher = RandomState::new().build_hasher();
            hasher.write_u64(self.ids);
            hasher.write_u64(salt);
            hasher.write_u128(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_nanos()));
            hasher.finish()
        };
        let bits = (u128::from(random(1)) << 64) | u128::from(random(2));
        let bits = (bits & !(0xF << 76) | (0x4 << 76)) & !(0x3 << 62) | (0x2 << 62);
        let hex = format!("{bits:032x}");
        format!("e-{}-{}-{}-{}-{}", &hex[..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_paths_as_node_does() {
        let cwd = Path::new("/home/me/work");
        assert_eq!(resolve(cwd, "data.csv"), PathBuf::from("/home/me/work/data.csv"));
        assert_eq!(resolve(cwd, "./out/../data.csv"), PathBuf::from("/home/me/work/data.csv"));
        assert_eq!(resolve(cwd, "/tmp/x.pdf"), PathBuf::from("/tmp/x.pdf"));
        assert_eq!(resolve(cwd, "../../../../x"), PathBuf::from("/x"));
    }

    #[test]
    fn makes_entry_ids_like_v1() {
        let mut io = NativeIo::new();
        let (a, b) = (io.new_entry_id(), io.new_entry_id());
        assert_ne!(a, b);
        assert_eq!(a.len(), 38);
        assert_eq!(&a[..2], "e-");
        assert_eq!(&a[16..17], "4");
        assert!(matches!(&a[21..22], "8" | "9" | "a" | "b"), "{a}");
    }
}

#[cfg(test)]
mod locale_tests {
    use super::posix_locale;
    use crate::locale::system_locale;

    #[test]
    fn finds_the_locale_as_nodes_icu_does_on_unix() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |name: &str| pairs.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value).to_owned())
        };
        // LANGUAGE is the messages' language list, which ICU never reads.
        assert_eq!(system_locale(&posix_locale(env(&[("LANGUAGE", "en_US:en"), ("LANG", "es_MX.UTF-8")]))), "es-MX");
        assert_eq!(system_locale(&posix_locale(env(&[("LC_ALL", "de_DE.UTF-8"), ("LC_MESSAGES", "fr_FR"), ("LANG", "es_MX")]))), "de-DE");
        assert_eq!(system_locale(&posix_locale(env(&[("LC_ALL", ""), ("LC_MESSAGES", "fr_FR"), ("LANG", "es_MX")]))), "fr-FR");
        assert_eq!(system_locale(&posix_locale(env(&[("LANG", "C.UTF-8")]))), "en-US");
        assert_eq!(system_locale(&posix_locale(env(&[]))), "en-US");
    }
}
