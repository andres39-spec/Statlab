//! What v1's command line takes from JavaScript's `Intl`, for the native program, which has none:
//! whether a locale tag is valid (`Intl.getCanonicalLocales`), how a locale writes decimals and
//! dates (`regionalFor`, from `Intl.NumberFormat` and `Intl.DateTimeFormat`), and the text order
//! the analyses sort groups in (`Intl.Collator` with numeric order and base sensitivity, which
//! statlab-data's `collate` gives). The tables in `locale_data.rs` were made from Node 22's ICU
//! 78.3, and v1's differential tests held these functions to Node's `Intl`
//! (`src/node/cliLocale.differential.test.ts`, in git history until R11). The npx package runs in Node, so it asks `Intl`
//! itself (statlab-web's `cli` feature).
//!
//! Where they part from `Intl`: `regional_for` reads the language, script and region of a tag and
//! ignores its variants and extensions (`-u-nu-arab`); the text order's own differences are in
//! `statlab_data::collate`.

use statlab_data::regional::{DEFAULT_REGIONAL, DateOrder, Decimal, Regional};

pub use statlab_data::collate::natural_compare;

use crate::locale_data::{FALLBACK, LANGUAGES, REGIONS, SCRIPTS};

fn is_alpha(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_alphabetic())
}

fn is_alnum(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn is_digits(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_digit())
}

fn is_language(tag: &str) -> bool {
    matches!(tag.len(), 2 | 3 | 5..=8) && is_alpha(tag)
}

fn is_script(tag: &str) -> bool {
    tag.len() == 4 && is_alpha(tag)
}

fn is_region(tag: &str) -> bool {
    (tag.len() == 2 && is_alpha(tag)) || (tag.len() == 3 && is_digits(tag))
}

fn is_variant(tag: &str) -> bool {
    is_alnum(tag) && ((5..=8).contains(&tag.len()) || (tag.len() == 4 && tag.as_bytes()[0].is_ascii_digit()))
}

/// A language, then a script, a region and variants, each if there; the parts left after them.
fn language_id<'a>(parts: &'a [&'a str]) -> Option<&'a [&'a str]> {
    let (first, mut rest) = parts.split_first()?;
    if !is_language(first) {
        return None;
    }
    if rest.first().is_some_and(|tag| is_script(tag)) {
        rest = &rest[1..];
    }
    if rest.first().is_some_and(|tag| is_region(tag)) {
        rest = &rest[1..];
    }
    let mut variants: Vec<String> = Vec::new();
    while let Some(tag) = rest.first().filter(|tag| is_variant(tag)) {
        let tag = tag.to_ascii_lowercase();
        if variants.contains(&tag) {
            return None;
        }
        variants.push(tag);
        rest = &rest[1..];
    }
    Some(rest)
}

/// The subtags of a `-u-` extension: attributes, then keys each with their values.
fn unicode_extension(subtags: &[&str]) -> bool {
    !subtags.is_empty()
        && subtags.iter().all(|tag| {
            let bytes = tag.as_bytes();
            (tag.len() == 2 && bytes[0].is_ascii_alphanumeric() && bytes[1].is_ascii_alphabetic())
                || ((3..=8).contains(&tag.len()) && is_alnum(tag))
        })
}

/// The subtags of a `-t-` extension: a language, then fields (a key and its values).
fn transformed_extension(subtags: &[&str]) -> bool {
    let rest: &[&str] = if subtags.first().is_some_and(|tag| is_language(tag)) {
        match language_id(subtags) {
            Some(rest) => rest,
            None => return false,
        }
    } else {
        if subtags.is_empty() {
            return false;
        }
        subtags
    };
    let mut at = 0;
    while at < rest.len() {
        let key = rest[at].as_bytes();
        if !(key.len() == 2 && key[0].is_ascii_alphabetic() && key[1].is_ascii_digit()) {
            return false;
        }
        at += 1;
        let start = at;
        while at < rest.len() && (3..=8).contains(&rest[at].len()) && is_alnum(rest[at]) {
            at += 1;
        }
        if at == start {
            return false;
        }
    }
    true
}

/// Whether `Intl.getCanonicalLocales(tag)` takes a tag: a Unicode locale identifier in BCP 47's
/// syntax, with hyphens (not underscores), no subtag given twice, and no extension twice.
pub fn valid_locale(tag: &str) -> bool {
    if tag.is_empty() || !tag.is_ascii() {
        return false;
    }
    let parts: Vec<&str> = tag.split('-').collect();
    if parts.iter().any(|part| part.is_empty() || part.len() > 8 || !is_alnum(part)) {
        return false;
    }
    let Some(mut rest) = language_id(&parts) else { return false };
    let mut singletons: Vec<u8> = Vec::new();
    while let Some((singleton, after)) = rest.split_first() {
        if singleton.len() != 1 {
            return false;
        }
        let letter = singleton.as_bytes()[0].to_ascii_lowercase();
        if letter == b'x' {
            return !after.is_empty() && after.iter().all(|tag| (1..=8).contains(&tag.len()));
        }
        if singletons.contains(&letter) {
            return false;
        }
        singletons.push(letter);
        let end = after.iter().position(|tag| tag.len() == 1).unwrap_or(after.len());
        let subtags = &after[..end];
        let ok = match letter {
            b'u' => unicode_extension(subtags),
            b't' => transformed_extension(subtags),
            _ => !subtags.is_empty() && subtags.iter().all(|tag| tag.len() >= 2),
        };
        if !ok {
            return false;
        }
        rest = &after[end..];
    }
    true
}

/// A system's locale as a BCP 47 tag: POSIX names such as `es_MX.UTF-8` or `C` become `es-MX` and
/// `en-US`, the way Node's ICU reads them.
pub fn system_locale(name: &str) -> String {
    let name = name.split(['.', '@']).next().unwrap_or_default().replace('_', "-");
    if name.is_empty() || name == "C" || name == "POSIX" || !valid_locale(&name) { "en-US".to_owned() } else { name }
}

fn regional_of(code: &str) -> Regional {
    let bytes = code.as_bytes();
    Regional {
        decimal: if bytes[0] == b',' { Decimal::Comma } else { Decimal::Point },
        date_order: match &code[1..] {
            "dmy" => DateOrder::Dmy,
            "ymd" => DateOrder::Ymd,
            _ => DateOrder::Mdy,
        },
    }
}

/// `regionalFor(locale)`: how a locale writes numbers and dates, as `Intl` says.
pub fn regional_for(locale: &str) -> Regional {
    if !valid_locale(locale) {
        return DEFAULT_REGIONAL;
    }
    let parts: Vec<String> = locale.split('-').map(str::to_ascii_lowercase).collect();
    let language = parts[0].as_str();
    let mut at = 1;
    let script = parts.get(at).filter(|tag| is_script(tag)).map(|tag| {
        at += 1;
        let mut script = tag.clone();
        script[..1].make_ascii_uppercase();
        script
    });
    let region = parts.get(at).filter(|tag| is_region(tag)).map(|tag| tag.to_ascii_uppercase());
    let Ok(index) = LANGUAGES.binary_search_by(|(name, ..)| name.cmp(&language)) else { return regional_of(FALLBACK) };
    let (_, base, first, count) = LANGUAGES[index];
    let mut code = base;
    let mut regions = &REGIONS[first..first + count];
    if let Some(script) = &script {
        // A script ICU has no data for makes Intl fall back to the language alone, region and all.
        let Some((_, _, base, first, count)) = SCRIPTS.iter().find(|(lang, name, ..)| *lang == language && name == script) else {
            return regional_of(code);
        };
        code = base;
        regions = &REGIONS[*first..*first + *count];
    }
    if let Some(region) = &region
        && let Ok(index) = regions.binary_search_by(|(name, _)| name.cmp(&region.as_str()))
    {
        code = regions[index].1;
    }
    regional_of(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_tags_as_intl_does() {
        for tag in [
            "en",
            "EN-us",
            "es-419",
            "zh-Hans-CN",
            "de-1996",
            "abcde",
            "en-u-ca",
            "en-t-de",
            "en-x-foo",
            "en-US-u-nu-arab",
            "art-lojban",
            "en-u-1a",
        ] {
            assert!(valid_locale(tag), "{tag}");
        }
        for tag in [
            "",
            "en_US",
            "i-klingon",
            "x-foo",
            "root",
            "abcd",
            "en-u",
            "en--US",
            "en-US-US",
            "en-a-bb-a-cc",
            "en-1994-1994",
            "en-t-h0",
            "en-u-a1",
            "é",
        ] {
            assert!(!valid_locale(tag), "{tag}");
        }
    }

    #[test]
    fn reads_system_locales() {
        assert_eq!(system_locale("es_MX.UTF-8"), "es-MX");
        assert_eq!(system_locale("C"), "en-US");
        assert_eq!(system_locale("de-DE"), "de-DE");
        assert_eq!(system_locale("sr_RS@latin"), "sr-RS");
    }

    #[test]
    fn writes_numbers_and_dates_as_the_locale_does() {
        let of = |locale| {
            let regional = regional_for(locale);
            (regional.decimal, regional.date_order)
        };
        assert_eq!(of("en-US"), (Decimal::Point, DateOrder::Mdy));
        assert_eq!(of("en-GB"), (Decimal::Point, DateOrder::Dmy));
        assert_eq!(of("es-MX"), (Decimal::Point, DateOrder::Dmy));
        assert_eq!(of("es-ES"), (Decimal::Comma, DateOrder::Dmy));
        assert_eq!(of("de"), (Decimal::Comma, DateOrder::Dmy));
        assert_eq!(of("ja-JP"), (Decimal::Point, DateOrder::Ymd));
        assert_eq!(of("en_US"), (Decimal::Point, DateOrder::Mdy));
    }
}
