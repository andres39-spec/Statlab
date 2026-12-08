//! What v1's command line takes from JavaScript's `Intl`, for the native program, which has none:
//! whether a locale tag is valid (`Intl.getCanonicalLocales`), how a locale writes decimals and
//! dates (`regionalFor`, from `Intl.NumberFormat` and `Intl.DateTimeFormat`), and the text order
//! the analyses sort groups in (`Intl.Collator` with numeric order and base sensitivity). The tables
//! in `locale_data.rs` were made from Node 22's ICU 78.3, and differential tests in TypeScript hold
//! these functions to Node's `Intl` (`src/node/cliLocale.differential.test.ts`). The npx package
//! runs in Node, so it asks `Intl` itself (statlab-web's `cli` feature).
//!
//! Where they part from `Intl`: the text order knows the primary weights of Latin, Greek and
//! Cyrillic letters, digits, punctuation and common symbols, and orders other scripts' letters by
//! their code points after them and other symbols before the digits; `regional_for` reads the
//! language, script and region of a tag and ignores its variants and extensions (`-u-nu-arab`).

use std::cmp::Ordering;

use statlab_data::regional::{DEFAULT_REGIONAL, DateOrder, Decimal, Regional};

use crate::locale_data::{EXPANSIONS, FALLBACK, IGNORABLE, LANGUAGES, RANK_COUNT, RANKS, REGIONS, SCRIPTS};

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

/// One step of a text's primary weights: a run of digits, by its value, or a character's weight.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Weight {
    Rank(u64),
    Number(u64),
}

const SHIFT: u32 = 21;

fn rank_of(c: char) -> Option<u64> {
    let code = c as u32;
    RANKS.binary_search_by(|(at, _)| at.cmp(&code)).ok().map(|index| u64::from(RANKS[index].1) << SHIFT)
}

/// A character's weight outside the table: other scripts' letters after every letter in it, by code
/// point, and other symbols just before the digits.
fn other_rank(c: char) -> u64 {
    if c.is_alphabetic() {
        (u64::from(RANK_COUNT) << SHIFT) + u64::from(c as u32)
    } else {
        (digit_rank() - (1 << SHIFT)) + u64::from(c as u32)
    }
}

fn digit_rank() -> u64 {
    rank_of('0').unwrap_or(0)
}

/// The primary weights of a text, with each run of ASCII digits as one number.
fn weights(text: &str) -> Vec<(Weight, String)> {
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_digit() {
            let mut digits = String::from(c);
            while let Some(&next) = chars.peek().filter(|next| next.is_ascii_digit()) {
                digits.push(next);
                chars.next();
            }
            let value = digits.trim_start_matches('0').to_owned();
            out.push((Weight::Number(digit_rank()), value));
            continue;
        }
        let code = c as u32;
        if IGNORABLE.binary_search(&code).is_ok() || (rank_of(c).is_none() && is_mark(c)) {
            continue;
        }
        if let Ok(index) = EXPANSIONS.binary_search_by(|(at, _)| at.cmp(&code)) {
            for letter in EXPANSIONS[index].1.chars() {
                out.push((Weight::Rank(rank_of(letter).unwrap_or(0)), String::new()));
            }
            continue;
        }
        out.push((Weight::Rank(rank_of(c).unwrap_or_else(|| other_rank(c))), String::new()));
    }
    out
}

/// Combining marks outside the table, which `Intl` ignores at base sensitivity.
fn is_mark(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036F | 0x0483..=0x0489 | 0x0591..=0x05BD | 0x0610..=0x061A | 0x064B..=0x065F | 0x0900..=0x0903 | 0x093A..=0x094F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F)
}

/// Two numbers written as digits without their leading zeros.
fn compare_numbers(a: &str, b: &str) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

/// `new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' }).compare(a, b)`: case and
/// accents aside, digits by their value.
pub fn natural_compare(a: &str, b: &str) -> Ordering {
    let (a, b) = (weights(a), weights(b));
    for ((x, xs), (y, ys)) in a.iter().zip(&b) {
        let order = match (x, y) {
            (Weight::Number(_), Weight::Number(_)) => compare_numbers(xs, ys),
            (Weight::Number(rank), Weight::Rank(other)) => rank.cmp(other).then(Ordering::Less),
            (Weight::Rank(other), Weight::Number(rank)) => other.cmp(rank).then(Ordering::Greater),
            (Weight::Rank(x), Weight::Rank(y)) => x.cmp(y),
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    a.len().cmp(&b.len())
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

    #[test]
    fn orders_text_naturally() {
        let mut words = vec!["Line 10", "line 2", "Line 1", "árbol", "Zeta", "arbol", "beta", "a-1", "a1"];
        words.sort_by(|a, b| natural_compare(a, b));
        assert_eq!(words, ["a-1", "a1", "árbol", "arbol", "beta", "Line 1", "line 2", "Line 10", "Zeta"]);
        assert_eq!(natural_compare("A", "a"), Ordering::Equal);
        assert_eq!(natural_compare("007", "7"), Ordering::Equal);
        assert_eq!(natural_compare("Straße", "STRASSE"), Ordering::Equal);
    }
}
