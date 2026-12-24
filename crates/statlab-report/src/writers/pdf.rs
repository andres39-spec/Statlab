//! The report as a PDF, written directly (v1's `src/report/pdf.ts`): text in the standard PDF fonts
//! (Helvetica and Courier, which every reader has, so nothing is embedded), tables that shrink or
//! split to fit the page, graphs as vector shapes, links, bookmarks and numbered pages. The text uses
//! WinAnsiEncoding (Windows-1252), which covers English, Spanish and the other Western European
//! languages; Greek letters and math signs (σ, χ², ≤, √) come from the standard Symbol font, and
//! subscripts, superscripts, bars and hats (H₀, x̄, p̂) are drawn smaller, raised or over the letter
//! (M4 review: they printed as "?" or as look-alikes such as s for σ).

use statlab_data::js;

use super::document::{Block, ReportDoc, code as lang_code};
use super::font_metrics::{HELVETICA, HELVETICA_BOLD};
use super::html::Paper;
use super::normalize::{nfc, nfd};
use super::zip::crc32;
use crate::charts::shapes::{Anchor, ColorRole, Drawing, Kind, PRINT_PALETTE};
use crate::i18n::strings as ui;
use crate::i18n::translate;
use crate::views::TableData;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Font {
    F1,
    F2,
    F3,
    /// Symbol, for the Greek letters and math signs; only inside text, never a run's own font.
    F4,
}

impl Font {
    fn name(self) -> &'static str {
        match self {
            Font::F1 => "F1",
            Font::F2 => "F2",
            Font::F3 => "F3",
            Font::F4 => "F4",
        }
    }
}

/// The codes `win_ansi` writes are WinAnsi bytes, with these escapes before a glyph that is not
/// plain text in the run's font (the input's own control characters are dropped, so none clash).
const SYMBOL: u8 = 0x01;
const SUBSCRIPT: u8 = 0x02;
const SUPERSCRIPT: u8 = 0x03;
/// Followed by the letter and the accent (a macron or circumflex) drawn over it.
const ACCENTED: u8 = 0x04;
/// The same with a Symbol letter (σ̂).
const SYMBOL_ACCENTED: u8 = 0x05;
const MACRON: u8 = 0xaf;
const CIRCUMFLEX: u8 = 0x88;

/// A glyph of `win_ansi`'s codes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Glyph {
    Plain(u8),
    Symbol(u8),
    Sub(u8),
    Sup(u8),
    Accented { symbol: bool, letter: u8, accent: u8 },
}

/// The glyphs of a run of codes, each with where it starts.
fn glyphs(codes: &[u8]) -> Vec<(usize, Glyph)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < codes.len() {
        let at = |k: usize| codes.get(i + k).copied().unwrap_or(0x3f);
        let (glyph, length) = match codes[i] {
            SYMBOL => (Glyph::Symbol(at(1)), 2),
            SUBSCRIPT => (Glyph::Sub(at(1)), 2),
            SUPERSCRIPT => (Glyph::Sup(at(1)), 2),
            ACCENTED => (Glyph::Accented { symbol: false, letter: at(1), accent: at(2) }, 3),
            SYMBOL_ACCENTED => (Glyph::Accented { symbol: true, letter: at(1), accent: at(2) }, 3),
            code => (Glyph::Plain(code), 1),
        };
        out.push((i, glyph));
        i += length;
    }
    out
}

/// The last glyph boundary at or before `cut`, so a cut never splits an escape.
fn boundary(codes: &[u8], cut: usize) -> usize {
    glyphs(codes).into_iter().map(|(start, _)| start).take_while(|&start| start <= cut).last().unwrap_or(0).min(cut)
}

/// Whether the codes hold anything but plain WinAnsi text.
fn has_escapes(codes: &[u8]) -> bool {
    codes.iter().any(|&code| code < 0x20)
}

/// The Symbol font's code for a character it has.
fn symbol_code(c: char) -> Option<u8> {
    Some(match c {
        'α' => 0x61,
        'β' => 0x62,
        'χ' => 0x63,
        'δ' => 0x64,
        'ε' => 0x65,
        'φ' => 0x66,
        'γ' => 0x67,
        'η' => 0x68,
        'ι' => 0x69,
        'κ' => 0x6b,
        'λ' => 0x6c,
        'ν' => 0x6e,
        'π' => 0x70,
        'θ' => 0x71,
        'ρ' => 0x72,
        'σ' => 0x73,
        'τ' => 0x74,
        'υ' => 0x75,
        'ω' => 0x77,
        'ξ' => 0x78,
        'ψ' => 0x79,
        'ζ' => 0x7a,
        'ς' => 0x56,
        'Δ' => 0x44,
        'Φ' => 0x46,
        'Γ' => 0x47,
        'Λ' => 0x4c,
        'Π' => 0x50,
        'Θ' => 0x51,
        'Σ' => 0x53,
        'Ω' => 0x57,
        'Ξ' => 0x58,
        'Ψ' => 0x59,
        '\u{2032}' => 0xa2,
        '\u{2264}' => 0xa3,
        '\u{221E}' => 0xa5,
        '\u{2190}' => 0xac,
        '\u{2192}' => 0xae,
        '\u{2033}' => 0xb2,
        '\u{2265}' => 0xb3,
        '\u{221D}' => 0xb5,
        '\u{2202}' => 0xb6,
        '\u{2260}' => 0xb9,
        '\u{2248}' => 0xbb,
        '\u{2229}' => 0xc7,
        '\u{222A}' => 0xc8,
        '\u{2208}' => 0xce,
        '\u{2207}' => 0xd1,
        '\u{220F}' => 0xd5,
        '\u{221A}' => 0xd6,
        '\u{22C5}' => 0xd7,
        '\u{2211}' => 0xe5,
        '\u{2308}' => 0xe9,
        '\u{230A}' => 0xeb,
        '\u{222B}' => 0xf2,
        '\u{2309}' => 0xf9,
        '\u{230B}' => 0xfb,
        _ => return None,
    })
}

/// The Symbol font's widths (Adobe's metrics, thousandths of the size) for the codes above.
fn symbol_width(code: u8) -> f64 {
    f64::from(match code {
        0x61 => 631,
        0x62 | 0x63 | 0x6b | 0x6c | 0x70 | 0x72 => 549,
        0x64 | 0x7a => 494,
        0x65 | 0x74 | 0x56 => 439,
        0x66 | 0x6e | 0x71 => 521,
        0x67 => 411,
        0x68 | 0x73 => 603,
        0x69 => 329,
        0x75 => 576,
        0x77 | 0x79 => 686,
        0x78 => 493,
        0x44 => 612,
        0x46 => 763,
        0x47 => 603,
        0x4c => 686,
        0x50 | 0x57 | 0xc7 | 0xc8 => 768,
        0x51 => 741,
        0x53 => 592,
        0x58 => 645,
        0x59 => 795,
        0xa2 => 247,
        0xa3 | 0xb3 | 0xb9 | 0xbb | 0xd6 => 549,
        0xa5 | 0xb5 | 0xce | 0xd1 | 0xe5 => 713,
        0xac | 0xae => 987,
        0xb2 => 411,
        0xb6 => 494,
        0xd5 => 823,
        0xd7 => 250,
        0xe9 | 0xeb | 0xf9 | 0xfb => 384,
        0xf2 => 274,
        _ => 600,
    })
}

/// The plain character a subscript stands for.
fn subscript_of(c: char) -> Option<char> {
    Some(match c {
        '\u{2080}'..='\u{2089}' => char::from(b'0' + (c as u32 - 0x2080) as u8),
        '\u{208A}' => '+',
        '\u{208B}' => '-',
        '\u{208C}' => '=',
        '\u{208D}' => '(',
        '\u{208E}' => ')',
        '\u{2090}' => 'a',
        '\u{2091}' => 'e',
        '\u{2092}' => 'o',
        '\u{2093}' => 'x',
        '\u{2095}' => 'h',
        '\u{2096}' => 'k',
        '\u{2097}' => 'l',
        '\u{2098}' => 'm',
        '\u{2099}' => 'n',
        '\u{209A}' => 'p',
        '\u{209B}' => 's',
        '\u{209C}' => 't',
        '\u{1D62}' => 'i',
        '\u{1D63}' => 'r',
        '\u{1D64}' => 'u',
        '\u{1D65}' => 'v',
        '\u{2C7C}' => 'j',
        _ => return None,
    })
}

/// The plain character a superscript stands for (¹, ² and ³ are WinAnsi's own).
fn superscript_of(c: char) -> Option<char> {
    Some(match c {
        '\u{2070}' => '0',
        '\u{2074}'..='\u{2079}' => char::from(b'4' + (c as u32 - 0x2074) as u8),
        '\u{207A}' => '+',
        '\u{207B}' => '-',
        '\u{207C}' => '=',
        '\u{207D}' => '(',
        '\u{207E}' => ')',
        '\u{2071}' => 'i',
        '\u{207F}' => 'n',
        '\u{1D40}' => 'T',
        '\u{1D34}' => 'H',
        '\u{1D38}' => 'L',
        '\u{1D2C}' => 'A',
        '\u{1D2E}' => 'B',
        '\u{1D30}' => 'D',
        '\u{1D31}' => 'E',
        '\u{1D3A}' => 'N',
        '\u{1D3E}' => 'P',
        '\u{1D3F}' => 'R',
        '\u{1D43}' => 'a',
        '\u{1D47}' => 'b',
        '\u{1D9C}' => 'c',
        '\u{1D48}' => 'd',
        '\u{1D49}' => 'e',
        '\u{1D4F}' => 'k',
        '\u{1D50}' => 'm',
        '\u{1D56}' => 'p',
        '\u{1D57}' => 't',
        '\u{2B3}' => 'r',
        '\u{2B2}' => 'j',
        '\u{2E3}' => 'x',
        '\u{2B8}' => 'y',
        _ => return None,
    })
}

/// The accent drawn for a combining mark: a bar or a hat.
fn accent_of(c: char) -> Option<u8> {
    match c {
        '\u{304}' | '\u{305}' | '\u{33F}' => Some(MACRON),
        '\u{302}' => Some(CIRCUMFLEX),
        _ => None,
    }
}

type Rgb = [f64; 3];

pub fn paper_size(paper: Paper) -> (f64, f64) {
    match paper {
        Paper::Letter => (612.0, 792.0),
        Paper::A4 => (595.28, 841.89),
    }
}

/// Windows-1252 codes 0x80–0x9F, by Unicode character.
fn cp1252(c: char) -> Option<u8> {
    Some(match c {
        '€' => 0x80,
        '‚' => 0x82,
        'ƒ' => 0x83,
        '„' => 0x84,
        '…' => 0x85,
        '†' => 0x86,
        '‡' => 0x87,
        'ˆ' => 0x88,
        '‰' => 0x89,
        'Š' => 0x8a,
        '‹' => 0x8b,
        'Œ' => 0x8c,
        'Ž' => 0x8e,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '–' => 0x96,
        '—' => 0x97,
        '˜' => 0x98,
        '™' => 0x99,
        'š' => 0x9a,
        '›' => 0x9b,
        'œ' => 0x9c,
        'ž' => 0x9e,
        'Ÿ' => 0x9f,
        _ => return None,
    })
}

/// Characters the fonts lack, written with ones they have.
fn substitute(c: char) -> Option<&'static str> {
    Some(match c {
        '\u{2212}' | '\u{2010}' | '\u{2011}' => "-",
        '\u{3BC}' => "\u{B5}",
        '\u{2113}' => "l",
        '\u{2016}' => "||",
        '\u{2713}' | '\u{2714}' => "v",
        '\u{2717}' => "x",
        '\u{2009}' | '\u{202F}' | '\u{2007}' | '\u{200A}' | '\u{2002}' | '\u{2003}' => " ",
        '\u{200B}' | '\u{FEFF}' | '\u{AD}' => "",
        '\t' => "    ",
        _ => return None,
    })
}

/// Text as WinAnsiEncoding codes; characters outside it become a near equivalent or "?".
pub fn win_ansi(text: &str) -> Vec<u8> {
    let mut codes = Vec::new();
    let text = nfc(text);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if let Some(substitute) = substitute(c) {
            for s in substitute.chars() {
                codes.extend(win_ansi(&s.to_string()));
            }
            continue;
        }
        // A letter with a bar or hat: x̄ written x + U+0304, or ȳ and ŷ, which Latin-1 lacks.
        let decomposed: Vec<char> = nfd(&c.to_string()).chars().collect();
        let (base, accent) = match (decomposed.as_slice(), chars.peek().copied().and_then(accent_of)) {
            (_, Some(accent)) if plain_code(c).is_some() || symbol_code(c).is_some() => {
                chars.next();
                (c, Some(accent))
            }
            ([base, mark], _) if plain_code(c).is_none() && accent_of(*mark).is_some() => (*base, accent_of(*mark)),
            _ => (c, None),
        };
        if let Some(accent) = accent {
            if let Some(letter) = plain_code(base) {
                codes.extend([ACCENTED, letter, accent]);
                continue;
            }
            if let Some(letter) = symbol_code(base) {
                codes.extend([SYMBOL_ACCENTED, letter, accent]);
                continue;
            }
        }
        if let Some(code) = plain_code(c) {
            codes.push(code);
        } else if let Some(code) = symbol_code(c) {
            codes.extend([SYMBOL, code]);
        } else if let Some(code) = subscript_of(c).and_then(plain_code) {
            codes.extend([SUBSCRIPT, code]);
        } else if let Some(code) = superscript_of(c).and_then(plain_code) {
            codes.extend([SUPERSCRIPT, code]);
        } else if accent_of(c).is_some() || (c as u32) < 0x20 || (0x7f..0xa0).contains(&(c as u32)) {
            continue;
        } else {
            // A letter with an accent Latin-1 lacks (ő, ł is not decomposable) keeps its base letter.
            // `char.normalize('NFD')[0]` is a UTF-16 unit: the high surrogate of a character past U+FFFF.
            let base = decomposed.first().copied().unwrap_or(c);
            codes.push(if base != c && (base as u32) < 0x7f { base as u8 } else { 0x3f });
        }
    }
    codes
}

/// The WinAnsi code of a character that has one.
fn plain_code(c: char) -> Option<u8> {
    let point = c as u32;
    if (0x20..0x7f).contains(&point) || (0xa0..=0xff).contains(&point) { Some(point as u8) } else { cp1252(c) }
}

/// A plain glyph's width in a text font, thousandths of the size.
fn plain_width(code: u8, font: Font) -> f64 {
    match font {
        Font::F3 => 600.0,
        Font::F4 => symbol_width(code),
        _ => {
            let widths = if font == Font::F2 { &HELVETICA_BOLD } else { &HELVETICA };
            (code as usize).checked_sub(32).and_then(|i| widths.get(i)).map_or(0.0, |&w| f64::from(w))
        }
    }
}

/// Smaller type for subscripts and superscripts, as a share of the size.
const SCRIPT_SCALE: f64 = 0.7;

/// The text operators that show codes at the current point in a font and size: the escapes switch
/// to Symbol, shrink and lower or raise, or draw an accent back over its letter (TJ's kerning, in
/// thousandths of the size, moves back by half the letter and accent and forward again after).
fn show(codes: &[u8], font: Font, size: f64) -> String {
    let mut ops: Vec<String> = Vec::new();
    let mut state: Option<(Font, f64, f64)> = None;
    let set = |ops: &mut Vec<String>, state: &mut Option<(Font, f64, f64)>, font: Font, size: f64, rise: f64| {
        let (old_font, old_size, old_rise) = state.unwrap_or((Font::F1, f64::NAN, 0.0));
        if state.is_none() || old_font != font || old_size != size {
            ops.push(format!("/{} {} Tf", font.name(), num(size)));
        }
        if old_rise != rise {
            ops.push(format!("{} Ts", num(rise)));
        }
        *state = Some((font, size, rise));
    };
    let mut pending: Vec<u8> = Vec::new();
    let flush = |ops: &mut Vec<String>, pending: &mut Vec<u8>| {
        if !pending.is_empty() {
            ops.push(format!("{} Tj", literal(pending)));
            pending.clear();
        }
    };
    let mut key: Option<(Font, f64, f64)> = None;
    for (_, glyph) in glyphs(codes) {
        let (face, glyph_size, rise, code) = match glyph {
            Glyph::Plain(code) => (font, size, 0.0, code),
            Glyph::Symbol(code) => (Font::F4, size, 0.0, code),
            Glyph::Sub(code) => (font, size * SCRIPT_SCALE, -size * 0.15, code),
            Glyph::Sup(code) => (font, size * SCRIPT_SCALE, size * 0.35, code),
            Glyph::Accented { symbol, letter, accent } => {
                flush(&mut ops, &mut pending);
                let face = if symbol { Font::F4 } else { font };
                set(&mut ops, &mut state, face, size, 0.0);
                ops.push(format!("{} Tj", literal(&[letter])));
                let accent_font = if font == Font::F4 { Font::F1 } else { font };
                // A bar over a capital clears its top.
                let lift = if !symbol && letter.is_ascii_uppercase() { size * 0.18 } else { 0.0 };
                set(&mut ops, &mut state, accent_font, size, lift);
                let (letter_width, accent_width) = (plain_width(letter, face), plain_width(accent, accent_font));
                ops.push(format!(
                    "[{} {} {}] TJ",
                    num((letter_width + accent_width) / 2.0),
                    literal(&[accent]),
                    num(-(letter_width - accent_width) / 2.0)
                ));
                key = None;
                continue;
            }
        };
        if key != Some((face, glyph_size, rise)) {
            flush(&mut ops, &mut pending);
            set(&mut ops, &mut state, face, glyph_size, rise);
            key = Some((face, glyph_size, rise));
        }
        pending.push(code);
    }
    flush(&mut ops, &mut pending);
    if state.is_some_and(|(_, _, rise)| rise != 0.0) {
        ops.push("0 Ts".to_owned());
    }
    ops.join(" ")
}

fn unit_width(codes: &[u8], font: Font) -> f64 {
    let mut sum = 0.0;
    for (_, glyph) in glyphs(codes) {
        sum += match glyph {
            Glyph::Plain(code) => plain_width(code, font),
            Glyph::Symbol(code) => symbol_width(code),
            Glyph::Sub(code) | Glyph::Sup(code) => plain_width(code, font) * SCRIPT_SCALE,
            Glyph::Accented { symbol: true, letter, .. } => symbol_width(letter),
            Glyph::Accented { letter, .. } => plain_width(letter, font),
        };
    }
    sum / 1000.0
}

/// The width of text in points.
pub fn text_width(text: &str, font: Font, size: f64) -> f64 {
    unit_width(&win_ansi(text), font) * size
}

/// A PDF literal string of WinAnsi codes, kept to ASCII with octal escapes.
fn literal(codes: &[u8]) -> String {
    let mut out = String::from("(");
    for &code in codes {
        if code == 0x28 || code == 0x29 || code == 0x5c {
            out.push('\\');
            out.push(char::from(code));
        } else if !(0x20..=0x7e).contains(&code) {
            out.push_str(&format!("\\{code:03o}"));
        } else {
            out.push(char::from(code));
        }
    }
    out.push(')');
    out
}

/// A PDF text string outside page content (bookmarks, document info): UTF-16BE in hex.
fn unicode_string(text: &str) -> String {
    let mut hex = String::from("<FEFF");
    for unit in text.encode_utf16() {
        hex.push_str(&format!("{unit:04X}"));
    }
    hex.push('>');
    hex
}

/// `value.toFixed(2)` without trailing zeros (`.replace(/\.?0+$/, '') || '0'`).
fn num(value: f64) -> String {
    let fixed = js::to_fixed(value, 2);
    if !fixed.contains('.') {
        return fixed;
    }
    let zeros = fixed.len() - fixed.trim_end_matches('0').len();
    if zeros == 0 {
        return fixed;
    }
    let mut cut = fixed.len() - zeros;
    if fixed[..cut].ends_with('.') {
        cut -= 1;
    }
    let out = &fixed[..cut];
    if out.is_empty() { "0".to_owned() } else { out.to_owned() }
}

fn hex_color(hex: &str) -> Rgb {
    let value = i64::from_str_radix(&hex[1..], 16).unwrap_or(0);
    [((value >> 16) & 255) as f64 / 255.0, ((value >> 8) & 255) as f64 / 255.0, (value & 255) as f64 / 255.0]
}

fn rgb(color: Rgb) -> String {
    color.iter().map(|&c| num(c)).collect::<Vec<_>>().join(" ")
}

const RULE: Rgb = [0.85, 0.87, 0.89];
const HEAD_RULE: Rgb = [0.72, 0.75, 0.78];
const SHADE: Rgb = [0.94, 0.95, 0.96];
const CODE_SHADE: Rgb = [0.96, 0.965, 0.97];

const MARGIN_X: f64 = 54.0;
const MARGIN_TOP: f64 = 54.0;
const MARGIN_BOTTOM: f64 = 64.0;
/// Graphs are drawn at the size the HTML report shows them: a drawing unit is a CSS pixel, 3/4 point.
const GRAPH_SCALE: f64 = 0.75;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Style {
    font: Font,
    size: f64,
    color: Rgb,
}

#[derive(Clone, Debug)]
struct Segment {
    style: Style,
    codes: Vec<u8>,
    url: Option<String>,
    x: f64,
    width: f64,
}

#[derive(Default)]
struct Page {
    ops: Vec<String>,
    links: Vec<([f64; 4], String)>,
}

struct Bookmark {
    title: String,
    page: usize,
    top: f64,
}

struct Run<'a> {
    text: &'a str,
    style: Style,
    url: Option<&'a str>,
}

struct Writer {
    page_height: f64,
    width: f64,
    bottom: f64,
    pages: Vec<Page>,
    bookmarks: Vec<Bookmark>,
    /// Distance from the top of the page to where the next block starts.
    y: f64,
    ink: Rgb,
    muted: Rgb,
}

impl Writer {
    fn page(&mut self) -> &mut Page {
        self.pages.last_mut().expect("a page")
    }
    fn new_page(&mut self) {
        self.pages.push(Page::default());
        self.y = MARGIN_TOP;
    }
    fn at_top(&self) -> bool {
        self.y <= MARGIN_TOP + 0.01
    }
    /// Start a new page unless `height` more points fit on this one.
    fn ensure(&mut self, height: f64) {
        if self.y + height > self.bottom && !self.at_top() {
            self.new_page();
        }
    }
    fn space(&mut self, points: f64) {
        if !self.at_top() {
            self.y += points;
        }
    }
    fn pdf_y(&self, top: f64) -> f64 {
        self.page_height - top
    }

    fn draw_text(&mut self, x: f64, baseline: f64, codes: &[u8], style: Style) {
        if codes.is_empty() {
            return;
        }
        if has_escapes(codes) {
            let op = format!(
                "BT {} rg {} {} Td {} ET",
                rgb(style.color),
                num(x),
                num(self.pdf_y(baseline)),
                show(codes, style.font, style.size)
            );
            self.page().ops.push(op);
            return;
        }
        let op = format!(
            "BT /{} {} Tf {} rg {} {} Td {} Tj ET",
            style.font.name(),
            num(style.size),
            rgb(style.color),
            num(x),
            num(self.pdf_y(baseline)),
            literal(codes)
        );
        self.page().ops.push(op);
    }
    fn fill_rect(&mut self, x: f64, top: f64, w: f64, h: f64, color: Rgb) {
        let op = format!("{} rg {} {} {} {} re f", rgb(color), num(x), num(self.pdf_y(top + h)), num(w), num(h));
        self.page().ops.push(op);
    }
    fn rule(&mut self, x1: f64, x2: f64, top: f64, color: Rgb, line_width: f64) {
        let y = num(self.pdf_y(top));
        let op = format!("{} w {} RG {} {y} m {} {y} l S", num(line_width), rgb(color), num(x1), num(x2));
        self.page().ops.push(op);
    }

    /// Cut text to fit a width, ending in "…".
    fn fit(codes: &[u8], style: Style, max_width: f64) -> Vec<u8> {
        if unit_width(codes, style.font) * style.size <= max_width + 0.01 {
            return codes.to_vec();
        }
        let ellipsis = 0x85;
        let mut cut = codes.len();
        let with = |cut: usize| {
            let mut text = codes[..cut].to_vec();
            text.push(ellipsis);
            text
        };
        while cut > 0 && unit_width(&with(cut), style.font) * style.size > max_width {
            cut = boundary(codes, cut - 1);
        }
        with(cut)
    }

    /// Words in lines no wider than `max_width`; a word too long for a line is broken.
    fn wrap(runs: &[Run], max_width: f64) -> Vec<Vec<Segment>> {
        let mut lines = Vec::new();
        let mut line: Vec<Segment> = Vec::new();
        let mut line_width = 0.0;
        for run in runs {
            let (font, size) = (run.style.font, run.style.size);
            for (index, hard) in run.text.split('\n').enumerate() {
                if index > 0 {
                    lines.push(std::mem::take(&mut line));
                    line_width = 0.0;
                }
                for word in hard.split(' ').filter(|word| !word.is_empty()) {
                    let mut codes = win_ansi(word);
                    let space_width = if line.is_empty() { 0.0 } else { unit_width(&[0x20], font) * size };
                    let mut word_width = unit_width(&codes, font) * size;
                    if !line.is_empty() && line_width + space_width + word_width > max_width {
                        lines.push(std::mem::take(&mut line));
                        line_width = 0.0;
                    }
                    while word_width > max_width {
                        let mut cut = boundary(&codes, codes.len().saturating_sub(1));
                        while cut > 1 && unit_width(&codes[..cut], font) * size > max_width {
                            cut = boundary(&codes, cut - 1);
                        }
                        if cut == 0 {
                            cut = glyphs(&codes).get(1).map_or(codes.len(), |&(start, _)| start);
                        }
                        let width = unit_width(&codes[..cut], font) * size;
                        line.push(Segment {
                            style: run.style,
                            codes: codes[..cut].to_vec(),
                            url: run.url.map(str::to_owned),
                            x: 0.0,
                            width,
                        });
                        lines.push(std::mem::take(&mut line));
                        line_width = 0.0;
                        codes = codes[cut..].to_vec();
                        word_width = unit_width(&codes, font) * size;
                    }
                    let gap = if line.is_empty() { 0.0 } else { unit_width(&[0x20], font) * size };
                    match line.last_mut() {
                        Some(previous) if previous.style == run.style && previous.url.as_deref() == run.url => {
                            previous.codes.push(0x20);
                            previous.codes.extend_from_slice(&codes);
                            previous.width += gap + word_width;
                        }
                        _ => line.push(Segment {
                            style: run.style,
                            codes,
                            url: run.url.map(str::to_owned),
                            x: line_width + gap,
                            width: word_width,
                        }),
                    }
                    line_width += gap + word_width;
                }
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }

    /// Lines of text, each moving to a new page when it does not fit.
    fn write_lines(&mut self, lines: &[Vec<Segment>], leading: f64, size: f64) {
        let x = MARGIN_X;
        for line in lines {
            self.ensure(leading);
            let baseline = self.y + (leading - size) / 2.0 + size * 0.78;
            for segment in line {
                self.draw_text(x + segment.x, baseline, &segment.codes, segment.style);
                if let Some(url) = &segment.url {
                    let rect = [
                        x + segment.x,
                        self.pdf_y(baseline + size * 0.22),
                        x + segment.x + segment.width,
                        self.pdf_y(baseline - size * 0.8),
                    ];
                    self.page().links.push((rect, url.clone()));
                }
            }
            self.y += leading;
        }
    }

    fn paragraph(&mut self, text: &str, style: Style, leading: f64, after: f64) {
        let lines = Writer::wrap(&[Run { text, style, url: None }], self.width);
        self.write_lines(&lines, leading, style.size);
        self.y += after;
    }

    fn heading(&mut self, text: &str, level: u8) {
        let style = Style {
            font: Font::F2,
            size: if level == 1 {
                20.0
            } else if level == 2 {
                14.0
            } else {
                11.5
            },
            color: self.ink,
        };
        let leading = if level == 1 {
            24.0
        } else if level == 2 {
            18.0
        } else {
            15.0
        };
        let lines = Writer::wrap(&[Run { text, style, url: None }], self.width);
        self.space(if level == 1 {
            0.0
        } else if level == 2 {
            14.0
        } else {
            8.0
        });
        // Keep a heading with the start of what follows it.
        self.ensure(lines.len() as f64 * leading + if level == 1 { 30.0 } else { 48.0 });
        if level < 3 {
            self.bookmarks.push(Bookmark { title: text.to_owned(), page: self.pages.len() - 1, top: self.y });
        }
        self.write_lines(&lines, leading, style.size);
        self.y += if level == 1 {
            10.0
        } else if level == 2 {
            5.0
        } else {
            3.0
        };
    }

    /// A table, its columns in groups when they are too wide for the page. A cell too wide for its
    /// column is cut with "…", unless the table `wrap`s (the storyboard's checklists and tools'
    /// tables, whose words matter): then each cell runs onto as many lines as it needs, up to what
    /// fits on a page, and the page's width left over goes to the widest columns.
    fn table(&mut self, data: &TableData, note: Option<&str>, wrap: bool) {
        let width = self.width;
        let columns = data.head.len();
        let codes: Vec<Vec<Vec<u8>>> =
            std::iter::once(&data.head).chain(&data.rows).map(|row| row.iter().map(|text| win_ansi(text)).collect()).collect();
        let natural: Vec<f64> = (0..columns)
            .map(|column| {
                let mut widest = unit_width(&codes[0][column], Font::F2);
                for row in &codes[1..] {
                    widest = js::max(widest, row.get(column).map_or(0.0, |cell| unit_width(cell, Font::F1)));
                }
                widest
            })
            .collect();
        let max_cell = width * 0.42;
        let column_width =
            |column: usize, size: f64| js::min(natural.get(column).copied().unwrap_or(f64::NAN) * size, max_cell) + size * 1.2;
        let total = |size: f64, list: &[usize]| list.iter().fold(0.0, |sum, &column| sum + column_width(column, size));
        let all: Vec<usize> = (0..columns).collect();
        let size = [9.0, 8.5, 8.0, 7.5, 7.0, 6.5].into_iter().find(|&candidate| total(candidate, &all) <= width).unwrap_or(6.5);
        // Too wide even in small type: split the columns into groups, each led by the first column.
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut group = vec![0];
        for column in 1..columns {
            let mut with = group.clone();
            with.push(column);
            if group.len() > 1 && total(size, &with) > width {
                groups.push(std::mem::replace(&mut group, vec![0]));
            }
            group.push(column);
        }
        groups.push(group);

        let row_height = size * 1.75;
        let pad = size * 0.6;
        let ink = self.ink;
        if wrap {
            self.wrapped_rows(data, &groups, &natural, size, max_cell);
            return self.table_note(note);
        }
        for (index, list) in groups.iter().enumerate() {
            if index > 0 {
                self.y += 8.0;
            }
            let widths: Vec<f64> = list.iter().map(|&column| column_width(column, size)).collect();
            let table_width = widths.iter().fold(0.0, |sum, w| sum + w);
            let draw_row = |writer: &mut Writer, row: Option<usize>| {
                let header = row.is_none();
                let style = Style { font: if header { Font::F2 } else { Font::F1 }, size, color: ink };
                if header {
                    writer.fill_rect(MARGIN_X, writer.y, table_width, row_height, SHADE);
                }
                let mut x = MARGIN_X;
                for (i, &column) in list.iter().enumerate() {
                    let cell = codes[row.map_or(0, |row| row + 1)].get(column).cloned().unwrap_or_default();
                    let text = Writer::fit(&cell, style, widths[i] - 2.0 * pad);
                    let w = unit_width(&text, style.font) * size;
                    let left = if data.is_numeric(column) { x + widths[i] - pad - w } else { x + pad };
                    writer.draw_text(left, writer.y + row_height / 2.0 + size * 0.35, &text, style);
                    x += widths[i];
                }
                writer.y += row_height;
                let top = writer.y;
                writer.rule(MARGIN_X, MARGIN_X + table_width, top, if header { HEAD_RULE } else { RULE }, if header { 0.75 } else { 0.5 });
            };
            self.ensure(row_height * 2.0);
            draw_row(self, None);
            for row in 0..data.rows.len() {
                if self.y + row_height > self.bottom {
                    self.new_page();
                    draw_row(self, None);
                }
                draw_row(self, Some(row));
            }
        }
        self.table_note(note);
    }

    /// The space after a table and its note.
    fn table_note(&mut self, note: Option<&str>) {
        self.y += 6.0;
        if let Some(note) = note.filter(|note| !note.is_empty()) {
            let meta = Style { font: Font::F1, size: 8.5, color: self.muted };
            self.paragraph(note, meta, 11.5, 4.0);
        }
        self.y += 6.0;
    }

    /// A wrapped table's rows, group by group ([`Writer::table`]).
    fn wrapped_rows(&mut self, data: &TableData, groups: &[Vec<usize>], natural: &[f64], size: f64, max_cell: f64) {
        let width = self.width;
        let pad = size * 0.6;
        let line_height = size * 1.25;
        let ink = self.ink;
        let header_rows = 2.0 * size * 1.75;
        let most_lines = (((self.bottom - MARGIN_TOP - header_rows) / line_height).floor() as usize).max(1);
        for (index, list) in groups.iter().enumerate() {
            if index > 0 {
                self.y += 8.0;
            }
            let mut widths: Vec<f64> =
                list.iter().map(|&column| js::min(natural.get(column).copied().unwrap_or(0.0) * size, max_cell) + size * 1.2).collect();
            let used = widths.iter().fold(0.0, |sum, w| sum + w);
            let capped: Vec<usize> = (0..list.len()).filter(|&i| natural.get(list[i]).copied().unwrap_or(0.0) * size > max_cell).collect();
            if !capped.is_empty() && used < width {
                let extra = (width - used) / capped.len() as f64;
                for i in capped {
                    let full = natural.get(list[i]).copied().unwrap_or(0.0) * size + size * 1.2;
                    widths[i] = js::min(widths[i] + extra, full);
                }
            }
            let table_width = widths.iter().fold(0.0, |sum, w| sum + w);
            // Each cell's lines, the head's in bold.
            let lines_of = |row: Option<usize>| -> Vec<Vec<Vec<Segment>>> {
                let style = Style { font: if row.is_none() { Font::F2 } else { Font::F1 }, size, color: ink };
                list.iter()
                    .enumerate()
                    .map(|(i, &column)| {
                        let text = match row {
                            None => data.head.get(column),
                            Some(row) => data.rows.get(row).and_then(|cells| cells.get(column)),
                        };
                        let mut lines =
                            Writer::wrap(&[Run { text: text.map_or("", String::as_str), style, url: None }], widths[i] - 2.0 * pad);
                        if lines.len() > most_lines {
                            lines.truncate(most_lines);
                            if let Some(last) = lines.last_mut().and_then(|line| line.last_mut()) {
                                last.codes.push(0x85);
                            }
                        }
                        lines
                    })
                    .collect()
            };
            let height_of =
                |cells: &[Vec<Vec<Segment>>]| cells.iter().map(Vec::len).max().unwrap_or(1).max(1) as f64 * line_height + size * 0.5;
            let draw_row = |writer: &mut Writer, row: Option<usize>, cells: &[Vec<Vec<Segment>>]| {
                let header = row.is_none();
                let height = height_of(cells);
                if header {
                    writer.fill_rect(MARGIN_X, writer.y, table_width, height, SHADE);
                }
                let mut x = MARGIN_X;
                for (i, &column) in list.iter().enumerate() {
                    for (k, line) in cells[i].iter().enumerate() {
                        let line_width = line.last().map_or(0.0, |segment| segment.x + segment.width);
                        let left = if data.is_numeric(column) { x + widths[i] - pad - line_width } else { x + pad };
                        let baseline = writer.y + size * 0.25 + line_height * k as f64 + line_height / 2.0 + size * 0.35;
                        for segment in line {
                            writer.draw_text(left + segment.x, baseline, &segment.codes, segment.style);
                        }
                    }
                    x += widths[i];
                }
                writer.y += height;
                let top = writer.y;
                writer.rule(MARGIN_X, MARGIN_X + table_width, top, if header { HEAD_RULE } else { RULE }, if header { 0.75 } else { 0.5 });
            };
            let head = lines_of(None);
            let first = data.rows.first().map(|_| lines_of(Some(0)));
            self.ensure(height_of(&head) + first.as_deref().map_or(0.0, height_of));
            draw_row(self, None, &head);
            for row in 0..data.rows.len() {
                let cells = if row == 0 { first.clone().unwrap_or_default() } else { lines_of(Some(row)) };
                if self.y + height_of(&cells) > self.bottom {
                    self.new_page();
                    draw_row(self, None, &head);
                }
                draw_row(self, Some(row), &cells);
            }
        }
    }

    fn drawing(&mut self, drawing: &Drawing, parts: &[Drawing]) {
        let parts = if parts.is_empty() { std::slice::from_ref(drawing) } else { parts };
        for part in parts {
            let scale = js::min(GRAPH_SCALE, self.width / part.width);
            self.ensure(part.height * scale);
            let top = self.y;
            self.draw_shapes(part, MARGIN_X, top, scale);
            self.y += part.height * scale;
        }
        self.y += 8.0;
    }

    fn draw_shapes(&mut self, picture: &Drawing, left: f64, top: f64, scale: f64) {
        let page_height = self.page_height;
        let color = |role: ColorRole| rgb(hex_color(PRINT_PALETTE.color(role)));
        let x_of = |x: f64| num(left + x * scale);
        let y_of = |value: f64| num(page_height - (top + value * scale));
        // Line width, colors and dash; then how to paint: stroke, fill or both.
        let pen = |width: f64, stroke_color: ColorRole, dash: bool, fill: Option<ColorRole>| {
            let stroke = width > 0.0;
            let setup = format!(
                "{} w {} RG{}{}",
                num(width * scale),
                color(stroke_color),
                fill.map_or(String::new(), |fill| format!(" {} rg", color(fill))),
                if dash { format!(" [{} {}] 0 d", num(5.0 * scale), num(4.0 * scale)) } else { " [] 0 d".to_owned() }
            );
            let paint = match fill {
                Some(_) if stroke => "B",
                Some(_) => "f",
                None if stroke => "S",
                None => "n",
            };
            (setup, paint)
        };
        let through = |points: &[[f64; 2]]| {
            points
                .iter()
                .enumerate()
                .map(|(i, [px, py])| format!("{} {} {}", x_of(*px), y_of(*py), if i > 0 { "l" } else { "m" }))
                .collect::<Vec<_>>()
                .join(" ")
        };
        let mut ops: Vec<String> = vec!["q".to_owned(), "0 J 1 j".to_owned()];
        for shape in &picture.shapes {
            match &shape.kind {
                Kind::Line { x1, y1, x2, y2, color: stroke, width, dash } => {
                    let (setup, _) = pen(*width, *stroke, *dash == Some(true), None);
                    ops.push(format!("{setup} {} {} m {} {} l S", x_of(*x1), y_of(*y1), x_of(*x2), y_of(*y2)));
                }
                Kind::Rect { x, y, w, h, fill, color: stroke, width } => {
                    let (setup, paint) = pen(*width, *stroke, false, *fill);
                    ops.push(format!("{setup} {} {} {} {} re {paint}", x_of(*x), y_of(*y + *h), num(*w * scale), num(*h * scale)));
                }
                Kind::Polygon { points, fill, color: stroke, width } => {
                    let (setup, paint) = pen(*width, *stroke, false, Some(*fill));
                    ops.push(format!("{setup} {} h {paint}", through(points)));
                }
                Kind::Path { points, color: stroke, width, dash } => {
                    if points.len() < 2 {
                        continue;
                    }
                    let (setup, _) = pen(*width, *stroke, *dash == Some(true), None);
                    ops.push(format!("{setup} {} S", through(points)));
                }
                Kind::Circle { cx, cy, r, fill, color: stroke, width } => {
                    // Four Bézier arcs; k is the usual control-point distance for a quarter circle.
                    let (setup, paint) = pen(*width, *stroke, false, *fill);
                    let (cx, cy, r) = (*cx, *cy, *r);
                    let k = 0.5523 * r;
                    let c = |x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64| {
                        format!("{} {} {} {} {} {} c", x_of(x1), y_of(y1), x_of(x2), y_of(y2), x_of(x3), y_of(y3))
                    };
                    ops.push(
                        [
                            setup,
                            format!("{} {} m", x_of(cx + r), y_of(cy)),
                            c(cx + r, cy + k, cx + k, cy + r, cx, cy + r),
                            c(cx - k, cy + r, cx - r, cy + k, cx - r, cy),
                            c(cx - r, cy - k, cx - k, cy - r, cx, cy - r),
                            c(cx + k, cy - r, cx + r, cy - k, cx + r, cy),
                            format!("h {paint}"),
                        ]
                        .join(" "),
                    );
                }
                Kind::Text { x, y, text, color: fill, anchor, bold, size, rotate } => {
                    let font = if *bold == Some(true) { Font::F2 } else { Font::F1 };
                    let size = size.unwrap_or(picture.font_size) * scale;
                    let codes = win_ansi(text);
                    let w = unit_width(&codes, font) * size;
                    let shift = match anchor {
                        Some(Anchor::Middle) => w / 2.0,
                        Some(Anchor::End) => w,
                        _ => 0.0,
                    };
                    let x = left + x * scale;
                    let y = page_height - (top + y * scale);
                    // Rotated text runs upward, so the anchor moves it down the page instead of left.
                    let matrix = match rotate {
                        Some(angle) if *angle != 0.0 && !angle.is_nan() => format!("0 1 -1 0 {} {} Tm", num(x), num(y - shift)),
                        _ => format!("1 0 0 1 {} {} Tm", num(x - shift), num(y)),
                    };
                    if has_escapes(&codes) {
                        ops.push(format!("BT {} rg {matrix} {} ET", color(*fill), show(&codes, font, size)));
                    } else {
                        ops.push(format!("BT /{} {} Tf {} rg {matrix} {} Tj ET", font.name(), num(size), color(*fill), literal(&codes)));
                    }
                }
            }
        }
        ops.push("Q".to_owned());
        self.page().ops.push(ops.join("\n"));
    }

    fn code(&mut self, text: &str) {
        let width = self.width;
        let size = 8.0;
        let leading = 10.0;
        let per_line = ((width - 12.0) / (0.6 * size)).floor();
        let text = text.replace('\t', "    ");
        let mut lines: Vec<String> = Vec::new();
        for line in text.trim_end_matches('\n').split('\n') {
            let length = js::length(line) as f64;
            if length <= per_line {
                lines.push(line.to_owned());
            } else {
                for i in 0..(length / per_line).ceil() as usize {
                    lines.push(js::slice(line, i as f64 * per_line, Some((i + 1) as f64 * per_line)));
                }
            }
        }
        self.y += 2.0;
        let ink = self.ink;
        for line in &lines {
            self.ensure(leading);
            let top = self.y;
            self.fill_rect(MARGIN_X, top, width, leading, CODE_SHADE);
            self.draw_text(MARGIN_X + 6.0, top + leading * 0.75, &win_ansi(line), Style { font: Font::F3, size, color: ink });
            self.y += leading;
        }
        self.y += 10.0;
    }
}

/// The report as PDF bytes, on Letter or A4 paper; `now` (milliseconds since 1970) dates it.
pub fn report_pdf(doc: &ReportDoc, paper: Paper, now: f64) -> Result<Vec<u8>, String> {
    let (page_width, page_height) = paper_size(paper);
    let width = page_width - 2.0 * MARGIN_X;
    let ink = hex_color(PRINT_PALETTE.color(ColorRole::Text));
    let muted = hex_color(PRINT_PALETTE.color(ColorRole::Muted));
    let link = hex_color(PRINT_PALETTE.color(ColorRole::Box));
    let text_style = Style { font: Font::F1, size: 10.0, color: ink };
    let meta_style = Style { font: Font::F1, size: 8.5, color: muted };
    let mut w =
        Writer { page_height, width, bottom: page_height - MARGIN_BOTTOM, pages: Vec::new(), bookmarks: Vec::new(), y: 0.0, ink, muted };

    w.new_page();
    for block in &doc.blocks {
        match block {
            Block::Title { text } => w.heading(text, 1),
            Block::Heading { text, level } => w.heading(text, *level),
            Block::Meta { text } => w.paragraph(text, meta_style, 11.5, 5.0),
            Block::Paragraph { text } => w.paragraph(text, text_style, 14.0, 7.0),
            Block::Link { lead, text, url } => {
                let lines = Writer::wrap(
                    &[
                        Run { text: lead, style: text_style, url: None },
                        Run { text, style: Style { color: link, ..text_style }, url: Some(url) },
                    ],
                    width,
                );
                w.write_lines(&lines, 14.0, text_style.size);
                w.y += 7.0;
            }
            Block::Table { table, note, wrap } => w.table(table, note.as_deref(), *wrap),
            Block::Drawing { drawing, parts, .. } => w.drawing(drawing, parts),
            Block::Code { text, .. } => w.code(text),
        }
    }

    // Page footers, now that the number of pages is known.
    let footer_style = Style { font: Font::F1, size: 8.0, color: muted };
    let count = w.pages.len();
    for index in 0..count {
        let baseline = page_height - 34.0;
        let number = win_ansi(&translate(&ui::reportPage, doc.lang, &[("page", &(index + 1).to_string()), ("pages", &count.to_string())]));
        let number_width = unit_width(&number, Font::F1) * footer_style.size;
        let footer = Writer::fit(&win_ansi(&doc.footer), footer_style, width - number_width - 24.0);
        // Draw on page `index`: the writer draws on its last page, so set it aside for a moment.
        let rest = w.pages.split_off(index + 1);
        w.draw_text(MARGIN_X, baseline, &footer, footer_style);
        w.draw_text(MARGIN_X + width - number_width, baseline, &number, footer_style);
        w.pages.extend(rest);
    }

    write_pdf(doc, &w.pages, &w.bookmarks, page_width, page_height, now)
}

/// PDF date: D:YYYYMMDDHHmmSSZ in UTC.
fn pdf_date(now: f64) -> Result<String, String> {
    let iso = js::to_iso_string(now).ok_or("Invalid time value")?;
    let digits: String = iso.chars().filter(|c| !matches!(c, '-' | ':' | 'T')).collect();
    Ok(format!("D:{}Z", js::slice(&digits, 0.0, Some(14.0))))
}

/// `encodeURIComponent` of a character: its UTF-8 bytes as %XX.
fn percent(c: char) -> String {
    let mut buffer = [0; 4];
    c.encode_utf8(&mut buffer).bytes().map(|b| format!("%{b:02X}")).collect()
}

fn write_pdf(
    doc: &ReportDoc,
    pages: &[Page],
    bookmarks: &[Bookmark],
    page_width: f64,
    page_height: f64,
    now: f64,
) -> Result<Vec<u8>, String> {
    let mut objects: Vec<String> = Vec::new();
    // Object number = index + 1.
    let reserve = |objects: &mut Vec<String>| {
        objects.push(String::new());
        objects.len()
    };
    let catalog = reserve(&mut objects);
    let pages_id = reserve(&mut objects);
    let fonts = [reserve(&mut objects), reserve(&mut objects), reserve(&mut objects), reserve(&mut objects)];
    let info = reserve(&mut objects);
    objects[fonts[0] - 1] = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_owned();
    objects[fonts[1] - 1] = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".to_owned();
    objects[fonts[2] - 1] = "<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>".to_owned();
    objects[fonts[3] - 1] = "<< /Type /Font /Subtype /Type1 /BaseFont /Symbol >>".to_owned();
    objects[info - 1] = format!(
        "<< /Title {} /Creator (StatLab \\(statlab.cc\\)) /Producer (StatLab) /CreationDate ({}) >>",
        unicode_string(&doc.title),
        pdf_date(now)?
    );

    let mut page_ids = Vec::new();
    for page in pages {
        let id = reserve(&mut objects);
        let content = reserve(&mut objects);
        page_ids.push(id);
        let stream = page.ops.join("\n");
        objects[content - 1] = format!("<< /Length {} >>\nstream\n{stream}\nendstream", js::length(&stream));
        let mut annots = Vec::new();
        for (rect, url) in &page.links {
            let annot = reserve(&mut objects);
            let mut uri = String::new();
            for c in url.chars() {
                match c {
                    '(' | ')' | '\\' => {
                        uri.push('\\');
                        uri.push(c);
                    }
                    '\x21'..='\x7e' => uri.push(c),
                    _ => uri.push_str(&percent(c)),
                }
            }
            objects[annot - 1] = format!(
                "<< /Type /Annot /Subtype /Link /Rect [{}] /Border [0 0 0] /A << /Type /Action /S /URI /URI ({uri}) >> >>",
                rect.iter().map(|&value| num(value)).collect::<Vec<_>>().join(" ")
            );
            annots.push(format!("{annot} 0 R"));
        }
        objects[id - 1] = format!(
            "<< /Type /Page /Parent {pages_id} 0 R /MediaBox [0 0 {} {}] /Resources << /Font << /F1 {} 0 R /F2 {} 0 R /F3 {} 0 R /F4 {} 0 R >> >> /Contents {content} 0 R{} >>",
            num(page_width),
            num(page_height),
            fonts[0],
            fonts[1],
            fonts[2],
            fonts[3],
            if annots.is_empty() { String::new() } else { format!(" /Annots [{}]", annots.join(" ")) }
        );
    }
    objects[pages_id - 1] = format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        page_ids.iter().map(|id| format!("{id} 0 R")).collect::<Vec<_>>().join(" "),
        page_ids.len()
    );

    let mut outlines = String::new();
    if !bookmarks.is_empty() {
        let root = reserve(&mut objects);
        let ids: Vec<usize> = bookmarks.iter().map(|_| reserve(&mut objects)).collect();
        for (i, bookmark) in bookmarks.iter().enumerate() {
            let links = [
                if i > 0 { format!("/Prev {} 0 R", ids[i - 1]) } else { String::new() },
                if i < ids.len() - 1 { format!("/Next {} 0 R", ids[i + 1]) } else { String::new() },
            ]
            .into_iter()
            .filter(|link| !link.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
            objects[ids[i] - 1] = format!(
                "<< /Title {} /Parent {root} 0 R {links} /Dest [{} 0 R /XYZ 0 {} 0] >>",
                unicode_string(&bookmark.title),
                page_ids[bookmark.page],
                num(page_height - bookmark.top + 6.0)
            );
        }
        objects[root - 1] = format!("<< /Type /Outlines /First {} 0 R /Last {} 0 R /Count {} >>", ids[0], ids[ids.len() - 1], ids.len());
        outlines = format!(" /Outlines {root} 0 R /PageMode /UseOutlines");
    }
    objects[catalog - 1] = format!(
        "<< /Type /Catalog /Pages {pages_id} 0 R /Lang ({}){outlines} /ViewerPreferences << /DisplayDocTitle true >> >>",
        lang_code(doc.lang)
    );

    // Everything after the header is ASCII, so string lengths are byte counts.
    let mut header = b"%PDF-1.7\n%".to_vec();
    header.extend_from_slice(&[0xe2, 0xe3, 0xcf, 0xd3, 0x0a]);
    let mut body = String::new();
    let mut offsets = Vec::new();
    for (i, object) in objects.iter().enumerate() {
        offsets.push(header.len() + body.len());
        body.push_str(&format!("{} 0 obj\n{object}\nendobj\n", i + 1));
    }
    let xref = header.len() + body.len();
    // `now.getTime() >>> 0`.
    let time = js::to_integer(now).rem_euclid(4_294_967_296.0) as u64;
    let id: String =
        [u64::from(crc32(body.as_bytes())), time, objects.len() as u64, pages.len() as u64].iter().map(|n| format!("{n:08x}")).collect();
    body.push_str(&format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1));
    for offset in offsets {
        body.push_str(&format!("{offset:010} 00000 n \n"));
    }
    body.push_str(&format!(
        "trailer\n<< /Size {} /Root {catalog} 0 R /Info {info} 0 R /ID [<{id}> <{id}>] >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    ));
    if body.chars().any(|c| c != '\n' && !(' '..='~').contains(&c)) {
        return Err("PDF body must be ASCII".to_owned());
    }
    let mut out = header;
    out.extend_from_slice(body.as_bytes());
    Ok(out)
}
