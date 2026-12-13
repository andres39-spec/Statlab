//! Text order as JavaScript's `Intl.Collator` gives it, for code that has no `Intl`: the native
//! command line (which sorts groups as `new Intl.Collator(undefined, { numeric: true, sensitivity:
//! 'base' })` does) and the Learn site, built ahead of time (its hubs by `localeCompare` and its
//! glossary by a base-sensitivity collator, in English and Spanish). The tables in
//! `collate_data.rs` were made from Node 22's ICU 78.3 by v1's `src/node/cliLocale.differential.test.ts`, which
//! held `natural_compare` to Node's `Intl`, as `src/site/site.differential.test.ts` held the Learn
//! site's order to v1's (both in git history until R11 removed the TypeScript).
//!
//! Where it parts from `Intl`: it knows the primary weights of Latin, Greek and Cyrillic letters,
//! digits, punctuation and common symbols, and orders other scripts' letters by their code points
//! after them and other symbols before the digits. Spanish's own rule is ñ as a letter after n.
//! Beyond the primary weights, `locale_compare` tells accents apart before case, letter by letter,
//! where ICU weighs every accent of the text before any case.

use std::cmp::Ordering;

use crate::collate_data::{EXPANSIONS, IGNORABLE, RANK_COUNT, RANKS};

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

/// Which order a text is weighed in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// Each run of ASCII digits as one number (`numeric: true`).
    pub numeric: bool,
    /// Spanish: ñ is a letter of its own, after n.
    pub spanish: bool,
}

/// Whether a letter is ñ or Ñ, written as one character or as n with a combining tilde (U+0303).
fn enye(c: char, next: Option<char>) -> bool {
    matches!(c, 'ñ' | 'Ñ') || (matches!(c, 'n' | 'N') && next == Some('\u{303}'))
}

/// The primary weights of a text, with each run of ASCII digits as one number when `numeric`.
fn weights(text: &str, options: Options) -> Vec<(Weight, String)> {
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if options.numeric && c.is_ascii_digit() {
            let mut digits = String::from(c);
            while let Some(&next) = chars.peek().filter(|next| next.is_ascii_digit()) {
                digits.push(next);
                chars.next();
            }
            let value = digits.trim_start_matches('0').to_owned();
            out.push((Weight::Number(digit_rank()), value));
            continue;
        }
        if options.spanish && enye(c, chars.peek().copied()) {
            if matches!(c, 'n' | 'N') {
                chars.next();
            }
            // Between n and the next letter: every rank is a multiple of 2^SHIFT.
            out.push((Weight::Rank(rank_of('n').unwrap_or(0) + 1), String::new()));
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

/// The order of two texts by their primary weights alone: case and accents aside.
pub fn compare_base(a: &str, b: &str, options: Options) -> Ordering {
    let (a, b) = (weights(a, options), weights(b, options));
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

/// `new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' }).compare(a, b)`: case and
/// accents aside, digits by their value.
pub fn natural_compare(a: &str, b: &str) -> Ordering {
    compare_base(a, b, Options { numeric: true, spanish: false })
}

/// The letters of a text that weigh, each with whether it carries an accent and whether it is a
/// capital: what tells apart texts whose primary weights are equal.
fn accents_and_case(text: &str, options: Options) -> (Vec<bool>, Vec<bool>) {
    let mut accents = Vec::new();
    let mut capitals = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if options.spanish && enye(c, chars.peek().copied()) {
            if matches!(c, 'n' | 'N') {
                chars.next();
            }
            accents.push(false);
            capitals.push(c.is_uppercase());
            continue;
        }
        if is_mark(c) {
            if let Some(last) = accents.last_mut() {
                *last = true;
            }
            continue;
        }
        if IGNORABLE.binary_search(&(c as u32)).is_ok() {
            continue;
        }
        accents.push(base_letter(c) != c.to_lowercase().next().unwrap_or(c));
        capitals.push(c.is_uppercase());
    }
    (accents, capitals)
}

/// A Latin letter without its accent, in lowercase: á → a, Ü → u; any other character as it is.
fn base_letter(c: char) -> char {
    let lower = c.to_lowercase().next().unwrap_or(c);
    match lower {
        'à'..='å' => 'a',
        'ç' => 'c',
        'è'..='ë' => 'e',
        'ì'..='ï' => 'i',
        'ñ' => 'n',
        'ò'..='ö' => 'o',
        'ù'..='ü' => 'u',
        'ý' | 'ÿ' => 'y',
        other => other,
    }
}

/// `a.localeCompare(b, lang)`: the primary weights, then accents (a letter without one first),
/// then case (lowercase first).
pub fn locale_compare(a: &str, b: &str, options: Options) -> Ordering {
    compare_base(a, b, options).then_with(|| {
        let (accents_a, capitals_a) = accents_and_case(a, options);
        let (accents_b, capitals_b) = accents_and_case(b, options);
        accents_a.cmp(&accents_b).then_with(|| capitals_a.cmp(&capitals_b))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_text_naturally() {
        let mut words = vec!["Line 10", "line 2", "Line 1", "árbol", "Zeta", "arbol", "beta", "a-1", "a1"];
        words.sort_by(|a, b| natural_compare(a, b));
        assert_eq!(words, ["a-1", "a1", "árbol", "arbol", "beta", "Line 1", "line 2", "Line 10", "Zeta"]);
        assert_eq!(natural_compare("A", "a"), Ordering::Equal);
        assert_eq!(natural_compare("007", "7"), Ordering::Equal);
        assert_eq!(natural_compare("Straße", "STRASSE"), Ordering::Equal);
    }

    #[test]
    fn puts_spanish_enye_after_n() {
        let spanish = Options { numeric: false, spanish: true };
        let mut words = vec!["oso", "ñandú", "nube", "Ñu", "n\u{303}o"];
        words.sort_by(|a, b| compare_base(a, b, spanish));
        assert_eq!(words, ["nube", "ñandú", "n\u{303}o", "Ñu", "oso"]);
        // Elsewhere ñ weighs as n.
        assert_eq!(compare_base("ña", "na", Options::default()), Ordering::Equal);
    }

    #[test]
    fn breaks_ties_by_accent_then_case() {
        let options = Options::default();
        assert_eq!(locale_compare("resume", "résumé", options), Ordering::Less);
        assert_eq!(locale_compare("a", "A", options), Ordering::Less);
        assert_eq!(locale_compare("Cp", "cp", options), Ordering::Greater);
        assert_eq!(locale_compare("Run chart", "Run chart", options), Ordering::Equal);
        assert_eq!(locale_compare("1 and 2", "10", options), Ordering::Less);
    }
}
