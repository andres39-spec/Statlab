//! Unicode's canonical normalization forms, `text.normalize('NFC')` and `text.normalize('NFD')` in
//! JavaScript, from the tables in `unicode.rs`: full canonical decomposition (Hangul syllables worked
//! out), the canonical order of combining marks, and canonical composition (UAX #15).

use super::unicode::{COMBINING, COMPOSITIONS, DECOMPOSITIONS};

const S_BASE: u32 = 0xAC00;
const L_BASE: u32 = 0x1100;
const V_BASE: u32 = 0x1161;
const T_BASE: u32 = 0x11A7;
const L_COUNT: u32 = 19;
const V_COUNT: u32 = 21;
const T_COUNT: u32 = 28;
const N_COUNT: u32 = V_COUNT * T_COUNT;
const S_COUNT: u32 = L_COUNT * N_COUNT;

/// A character's combining class (as a rank that keeps Unicode's order), 0 for a starter.
fn class(c: char) -> u8 {
    COMBINING.binary_search_by_key(&c, |entry| entry.0).map_or(0, |i| COMBINING[i].1)
}

fn from(cp: u32) -> char {
    char::from_u32(cp).unwrap_or('\u{FFFD}')
}

/// The full canonical decomposition, in canonical order.
fn decompose(text: &str) -> Vec<char> {
    let mut out = Vec::with_capacity(text.len());
    for c in text.chars() {
        let cp = c as u32;
        if (S_BASE..S_BASE + S_COUNT).contains(&cp) {
            let s = cp - S_BASE;
            out.push(from(L_BASE + s / N_COUNT));
            out.push(from(V_BASE + (s % N_COUNT) / T_COUNT));
            if !s.is_multiple_of(T_COUNT) {
                out.push(from(T_BASE + s % T_COUNT));
            }
        } else if let Ok(i) = DECOMPOSITIONS.binary_search_by_key(&c, |entry| entry.0) {
            out.extend(DECOMPOSITIONS[i].1.chars());
        } else {
            out.push(c);
        }
    }
    // Each run of combining marks in the order of their classes, keeping the order of equal ones.
    let mut i = 0;
    while i < out.len() {
        if class(out[i]) == 0 {
            i += 1;
            continue;
        }
        let start = i;
        while i < out.len() && class(out[i]) != 0 {
            i += 1;
        }
        out[start..i].sort_by_key(|c| class(*c));
    }
    out
}

/// The character a starter and the one after it make, if they compose.
fn compose_pair(a: char, b: char) -> Option<char> {
    let (x, y) = (a as u32, b as u32);
    if (L_BASE..L_BASE + L_COUNT).contains(&x) && (V_BASE..V_BASE + V_COUNT).contains(&y) {
        return char::from_u32(S_BASE + ((x - L_BASE) * V_COUNT + (y - V_BASE)) * T_COUNT);
    }
    if (S_BASE..S_BASE + S_COUNT).contains(&x) && (x - S_BASE).is_multiple_of(T_COUNT) && (T_BASE + 1..T_BASE + T_COUNT).contains(&y) {
        return char::from_u32(x + (y - T_BASE));
    }
    COMPOSITIONS.binary_search_by(|entry| (entry.0, entry.1).cmp(&(a, b))).ok().map(|i| COMPOSITIONS[i].2)
}

/// `text.normalize('NFD')`.
pub fn nfd(text: &str) -> String {
    decompose(text).into_iter().collect()
}

/// `text.normalize('NFC')`.
pub fn nfc(text: &str) -> String {
    let mut out: Vec<char> = Vec::with_capacity(text.len());
    // Where the last starter is in `out`.
    let mut starter: Option<usize> = None;
    for c in decompose(text) {
        let cc = class(c);
        if let Some(at) = starter {
            // Blocked when something between the starter and this character is a starter or has a
            // class as high (those between are in canonical order, so the last is the highest).
            let blocked = out.len() - 1 != at && out.last().is_some_and(|&last| class(last) == 0 || class(last) >= cc);
            if !blocked && let Some(composed) = compose_pair(out[at], c) {
                out[at] = composed;
                continue;
            }
        }
        if cc == 0 {
            starter = Some(out.len());
        }
        out.push(c);
    }
    out.into_iter().collect()
}
