//! A few fixed cases of File › Report's writers; until R11 the differential tests in
//! `src/report/report.differential.test.ts` held every writer to v1 in Node, byte for byte.

use statlab_report::i18n::Lang;
use statlab_report::writers::document::file_slug;
use statlab_report::writers::intl::{DateStyle, format_date};
use statlab_report::writers::markdown::escape_markdown;
use statlab_report::writers::normalize::{nfc, nfd};
use statlab_report::writers::notebook::notebook_name;
use statlab_report::writers::pdf::win_ansi;
use statlab_report::writers::zip::{ZipFile, crc32, zip};
use statlab_report::writers::{base64, from_base64};

#[test]
fn base64_both_ways() {
    assert_eq!(base64(b"hello"), "aGVsbG8=");
    assert_eq!(base64(b""), "");
    assert_eq!(from_base64("aGVsbG8=").unwrap(), b"hello");
    let bytes: Vec<u8> = (0..=255).collect();
    assert_eq!(from_base64(&base64(&bytes)).unwrap(), bytes);
}

#[test]
fn normalizes_as_javascript() {
    assert_eq!(nfc("e\u{301}"), "é");
    assert_eq!(nfd("é"), "e\u{301}");
    // Marks sort by combining class: below (220) before above (230).
    assert_eq!(nfd("a\u{301}\u{316}"), "a\u{316}\u{301}");
    // Hangul syllables are worked out, not listed.
    assert_eq!(nfd("한"), "\u{1112}\u{1161}\u{11AB}");
    assert_eq!(nfc("\u{1112}\u{1161}\u{11AB}"), "한");
    // Singletons never compose back: the Ångström sign becomes Å.
    assert_eq!(nfc("\u{212B}"), "Å");
}

#[test]
fn pdf_text_in_win_ansi() {
    assert_eq!(win_ansi("€ café"), [0x80, b' ', b'c', b'a', b'f', 0xE9]);
    // Combining marks join their letter; letters outside the encoding keep their base or become ?.
    assert_eq!(win_ansi("e\u{301}"), [0xE9]);
    // A bar or hat is drawn over its letter (escape 4: letter, then accent).
    assert_eq!(win_ansi("ā"), [0x04, b'a', 0xAF]);
    assert_eq!(win_ansi("中"), b"?");
}

#[test]
fn file_slugs() {
    assert_eq!(file_slug("Análisis de Capacidad (línea 3) — Ñandú"), "analisis-de-capacidad-linea-3-nandu");
    assert_eq!(file_slug("***"), "report");
    assert_eq!(file_slug(&"a".repeat(80)).len(), 60);
}

#[test]
fn dates_as_intl_writes_them() {
    let time = 1_796_655_849_000.0; // 7 December 2026, 15:04:09 UTC
    assert_eq!(format_date(time, 0.0, Lang::En, DateStyle::MediumShort), "Dec 7, 2026, 3:04 PM");
    assert_eq!(format_date(time, 0.0, Lang::En, DateStyle::Long), "December 7, 2026");
    assert_eq!(format_date(time, 330.0, Lang::En, DateStyle::LongShort), "December 7, 2026 at 8:34 PM");
    assert_eq!(format_date(time, 0.0, Lang::Es, DateStyle::MediumShort), "7 dic 2026, 15:04");
    assert_eq!(format_date(time, 0.0, Lang::Es, DateStyle::Long), "7 de diciembre de 2026");
    assert_eq!(format_date(time, 330.0, Lang::Es, DateStyle::LongShort), "7 de diciembre de 2026 a las 20:34");
}

#[test]
fn markdown_escapes() {
    assert_eq!(escape_markdown("a*b_c"), "a\\*b\\_c");
    assert_eq!(escape_markdown("# not a heading"), "\\# not a heading");
}

#[test]
fn notebook_names() {
    assert_eq!(notebook_name("histogram.py"), "histogram.ipynb");
    assert_eq!(notebook_name("Histogram.PY"), "Histogram.ipynb");
    assert_eq!(notebook_name("año"), "año.ipynb");
}

#[test]
fn stored_zip() {
    assert_eq!(crc32(b"hello"), 0x3610_a686);
    let archive = zip(&[ZipFile { name: "a.txt".into(), data: b"hello".to_vec() }], 1_796_655_849_000.0, 0.0);
    assert_eq!(&archive[..4], b"PK\x03\x04");
    // A local header (30 + name + data), a central entry (46 + name) and the end record (22).
    assert_eq!(archive.len(), 30 + 5 + 5 + 46 + 5 + 22);
    assert_eq!(&archive[archive.len() - 22..archive.len() - 18], b"PK\x05\x06");
}

// ---- v1's `src/report/writers.test.ts`: the report as HTML, Markdown, ZIP and PDF ------------

use serde_json::{Value, json};
use statlab_report::writers::document::ReportDoc;
use statlab_report::writers::html::{Paper, page_counter, report_html};
use statlab_report::writers::markdown::{MarkdownImages, report_markdown};
use statlab_report::writers::pdf::{Font, paper_size, report_pdf, text_width};

fn drawing() -> Value {
    json!({
        "width": 400, "height": 92, "label": "Bore: from 20.00 to 20.05 <mean 20.02>", "fontSize": 13,
        "shapes": [
            { "kind": "line", "x1": 16, "y1": 66, "x2": 384, "y2": 66, "color": "axis", "width": 1 },
            { "kind": "rect", "x": 100, "y": 30, "w": 120, "h": 22, "fill": "boxFill", "color": "box", "width": 1.5 },
            { "kind": "polygon", "points": [[150, 35], [155, 41], [150, 47], [145, 41]], "fill": "mean", "color": "paper", "width": 1 },
            { "kind": "text", "x": 200, "y": 84, "text": "20.02", "color": "muted", "anchor": "middle" },
        ],
    })
}

fn table(columns: usize, rows: usize) -> Value {
    let head: Vec<String> = std::iter::once("Variable".to_owned()).chain((1..columns).map(|i| format!("Statistic {i}"))).collect();
    let rows: Vec<Vec<String>> = (0..rows)
        .map(|r| std::iter::once(format!("C{}", r + 1)).chain((0..columns - 1).map(|i| format!("{:.4}", (r * 1000 + i) as f64))).collect())
        .collect();
    let numeric: Vec<bool> = (0..columns).map(|i| i > 0).collect();
    json!({ "head": head, "rows": rows, "numeric": numeric, "sheet": { "columns": [] } })
}

fn doc(blocks: Value, lang: &str) -> ReportDoc {
    serde_json::from_value(json!({ "title": "Bore study", "lang": lang, "blocks": blocks, "footer": "Bore study · December 3, 2026" }))
        .unwrap()
}

fn sample() -> ReportDoc {
    doc(
        json!([
            { "kind": "title", "text": "Bore study" },
            { "kind": "paragraph", "text": "Line 4 <bores> & sleeves.\nSecond line." },
            { "kind": "meta", "text": "Prepared by Ana" },
            { "kind": "heading", "text": "Descriptive statistics", "level": 2 },
            { "kind": "table", "table": table(3, 2), "note": "Two rows | shown" },
            { "kind": "drawing", "drawing": drawing(), "parts": [drawing()], "name": "01-descriptive-statistics" },
            { "kind": "heading", "text": "The details", "level": 3 },
            { "kind": "link", "lead": "Learn more:", "text": "Descriptive statistics", "url": "https://statlab.cc/learn/descriptive-statistics/" },
            { "kind": "code", "text": "import numpy as np\n```\nprint(1)", "name": "01-descriptive-statistics" },
            { "kind": "meta", "text": "Made with StatLab" },
        ]),
        "en",
    )
}

const NOW: f64 = 1_796_299_200_000.0; // 3 December 2026, 12:00 UTC

/// The file as text, a byte to a character, so that offsets stay byte offsets (bytes past ASCII,
/// only in binary streams and the header's marker, become `?`).
fn pdf(doc: &ReportDoc, paper: Paper) -> String {
    report_pdf(doc, paper, NOW).unwrap().iter().map(|&b| char::from(if b.is_ascii() { b } else { b'?' })).collect()
}

#[test]
fn the_html_report_is_a_standalone_page_with_escaped_text_the_graph_and_the_paper_size() {
    let html = report_html(&sample(), Paper::A4, None);
    assert!(html.starts_with("<!doctype html>\n<html lang=\"en\">"));
    for part in [
        "<title>Bore study</title>",
        "<p>Line 4 &lt;bores&gt; &amp; sleeves.\nSecond line.</p>",
        "size: A4;",
        "<th class=\"num\">Statistic 1</th>",
        "<td>C1</td><td class=\"num\">0.0000</td>",
        "<svg xmlns=\"http://www.w3.org/2000/svg\"",
        "fill=\"#e3eafa\"",
        "<a href=\"https://statlab.cc/learn/descriptive-statistics/\" target=\"_blank\" rel=\"noopener\">",
    ] {
        assert!(html.contains(part), "{part}");
    }
    assert!(!html.contains("<script"));
    for (at, _) in html.match_indices("://") {
        let rest = &html[at + 3..];
        assert!(rest.starts_with("statlab.cc") || rest.starts_with("www.w3.org"), "{}", &rest[..rest.len().min(40)]);
    }
    assert!(report_html(&sample(), Paper::Letter, None).contains("size: letter;"));
}

#[test]
fn the_html_report_numbers_printed_pages_in_its_language_and_says_when_nothing_is_ticked() {
    assert_eq!(page_counter("Página {page} de {pages}"), r#""Página " counter(page) " de " counter(pages)"#);
    let spanish = doc(json!([{ "kind": "meta", "text": "x" }]), "es");
    assert!(report_html(&spanish, Paper::A4, None).contains(r#"@bottom-right { content: "Página " counter(page) " de " counter(pages)"#));
    let empty = doc(json!([{ "kind": "meta", "text": "Made with StatLab" }]), "en");
    assert!(report_html(&empty, Paper::A4, Some("Nothing is ticked.")).contains(r#"<p class="empty">Nothing is ticked.</p>"#));
}

#[test]
fn the_markdown_report_keeps_text_literal() {
    assert_eq!(escape_markdown("a*b_c [x](y) <i> | ~"), "a\\*b\\_c \\[x\\](y) \\<i\\> \\| \\~");
    assert_eq!(
        escape_markdown("# not a heading\n- not a list\n1. not a list\n---"),
        "\\# not a heading\n\\- not a list\n1\\. not a list\n\\---"
    );
}

#[test]
fn the_markdown_report_writes_headings_tables_graphs_fenced_code_and_links() {
    let md = report_markdown(&sample(), MarkdownImages::Files);
    for part in [
        "# Bore study\n\n",
        "Line 4 \\<bores\\> & sleeves.  \nSecond line.",
        "| Variable | Statistic 1 | Statistic 2 |\n| :--- | ---: | ---: |\n| C1 | 0.0000 | 1.0000 |",
        "*Two rows \\| shown*",
        "![Bore: from 20.00 to 20.05 \\<mean 20.02\\>](graphs/01-descriptive-statistics.svg)",
        "````python\nimport numpy as np\n```\nprint(1)\n````",
        "Learn more: [Descriptive statistics](<https://statlab.cc/learn/descriptive-statistics/>)",
    ] {
        assert!(md.contains(part), "{part}");
    }
    let inline = report_markdown(&sample(), MarkdownImages::Inline);
    let start = inline.find("](data:image/svg+xml;base64,").expect("an inline graph") + "](data:image/svg+xml;base64,".len();
    let end = start + inline[start..].find(')').unwrap();
    let svg = String::from_utf8(from_base64(&inline[start..end]).unwrap()).unwrap();
    assert!(svg.contains("<title>Bore: from 20.00 to 20.05 &lt;mean 20.02&gt;</title>"));
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

#[test]
fn the_zip_writer_stores_files_with_utf8_names_and_a_central_directory() {
    assert_eq!(crc32(b""), 0);
    let files = [
        ZipFile { name: "report.md".into(), data: b"# Hi\n".to_vec() },
        ZipFile { name: "gráficas/a.svg".into(), data: b"<svg/>".to_vec() },
    ];
    let time = statlab_data::js::date_utc(2026.0, 11.0, 3.0).unwrap() + ((14.0 * 60.0 + 30.0) * 60.0 + 10.0) * 1000.0;
    let bytes = zip(&files, time, 0.0);
    assert_eq!(u32_at(&bytes, 0), 0x0403_4b50);
    assert_eq!(u16_at(&bytes, 6), 0x0800);
    assert_eq!(u16_at(&bytes, 10), (14 << 11) | (30 << 5) | 5);
    assert_eq!(u16_at(&bytes, 12), ((2026 - 1980) << 9) | (12 << 5) | 3);
    let end = bytes.len() - 22;
    assert_eq!(u32_at(&bytes, end), 0x0605_4b50);
    assert_eq!(u16_at(&bytes, end + 10), 2);
    let central = u32_at(&bytes, end + 16) as usize;
    assert_eq!(u32_at(&bytes, central), 0x0201_4b50);
    assert_eq!(central + u32_at(&bytes, end + 12) as usize, end);
    assert_eq!(&bytes[30..39], b"report.md");
}

#[test]
fn the_pdf_report_writes_spanish_and_symbols_in_the_standard_fonts() {
    assert_eq!(win_ansi("Página ñ €"), [80, 0xe1, 103, 105, 110, 97, 32, 0xf1, 32, 0x80]);
    let text = |s: &str| win_ansi(s).iter().map(|&b| char::from(b)).collect::<String>();
    // Greek letters and math signs come from the Symbol font (escape 1), subscripts and
    // superscripts are drawn small (escapes 2 and 3), and bars and hats over their letter (4 and 5):
    // nothing a report prints becomes "?" or a look-alike (M4 review).
    assert_eq!(win_ansi("x − y ≥ 2 · σ"), [b'x', b' ', b'-', b' ', b'y', b' ', 1, 0xB3, b' ', b'2', b' ', 0xB7, b' ', 1, 0x73]);
    assert_eq!(win_ansi("H₀: μ ≠ 502"), [b'H', 2, b'0', b':', b' ', 0xB5, b' ', 1, 0xB9, b' ', b'5', b'0', b'2']);
    assert_eq!(win_ansi("x̄ ȳ p̂ σ̂ X̄"), [4, b'x', 0xAF, b' ', 4, b'y', 0xAF, b' ', 4, b'p', 0x88, b' ', 5, 0x73, 0x88, b' ', 4, b'X', 0xAF]);
    assert_eq!(win_ansi("χ² = Σ(O − E)²/E, P′, s⁻¹, xᵢⱼ"), {
        let mut v = vec![
            1, 0x63, 0xB2, b' ', b'=', b' ', 1, 0x53, b'(', b'O', b' ', b'-', b' ', b'E', b')', 0xB2, b'/', b'E', b',', b' ', b'P', 1, 0xA2,
        ];
        v.extend([b',', b' ', b's', 3, b'-', 0xB9, b',', b' ', b'x', 2, b'i', 2, b'j']);
        v
    });
    let report_symbols = "σ α ᵢ ₀ √ ₁ x̄ μ ₂ Σ λ ⱼ ≠ η ⁻ ′ χ p̂ ᵀ ȳ Φ ρ ≤ Δ ν ₋ δ β ŷ κ ≥ ₃ ₄ π ₅ ₉ ₖ ū ₊ ⌊ ⌋ γ ₑ ₚ ∏ ᴴ ₍ ᵣ ₎ ₈ ₆ ℓ ʳ ᵖ ‖ ᴸ ⁺ ∫ ∞ ₙ ẑ ḡ ₐ ⌈ ⌉ ẋ ᵏ Π ⁱ ≈";
    assert!(!win_ansi(report_symbols).contains(&b'?'), "{:?}", win_ansi(report_symbols));
    assert_eq!(text("ő 東"), "o ?");
    assert_eq!(win_ansi("a b\u{7}"), [97, 32, 98]);
    assert!((text_width("Hello", Font::F1, 10.0) - (722.0 + 556.0 + 222.0 + 222.0 + 556.0) / 1000.0 * 10.0).abs() < 1e-9);
    assert!((text_width("abc", Font::F3, 10.0) - 18.0).abs() < 1e-9);
}

#[test]
fn the_pdf_report_is_well_formed_header_objects_at_their_xref_offsets_trailer() {
    let text = pdf(&sample(), Paper::Letter);
    assert!(text.starts_with("%PDF-1.7\n%"));
    assert!(text.ends_with("%%EOF\n"));
    let after = &text[text.find("startxref\n").unwrap() + 10..];
    let start: usize = after[..after.find('\n').unwrap()].parse().unwrap();
    assert_eq!(&text[start..start + 4], "xref");
    let offsets: Vec<usize> = text[start..]
        .lines()
        .filter(|line| line.len() == 19 && line.ends_with(" 00000 n "))
        .map(|line| line[..10].parse().unwrap())
        .collect();
    assert!(!offsets.is_empty());
    for (i, offset) in offsets.iter().enumerate() {
        let object = format!("{} 0 obj", i + 1);
        assert_eq!(&text[*offset..offset + object.len()], object);
    }
    for part in [
        "/MediaBox [0 0 612 792]",
        "/Title <FEFF0042006F0072",
        "/Lang (en)",
        "/URI (https://statlab.cc/learn/descriptive-statistics/)",
        "/BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding",
        "/BaseFont /Symbol >>",
        "/F4 ",
        "(Page 1 of 1) Tj",
        "/Outlines",
    ] {
        assert!(text.contains(part), "{part}");
    }
    // Stream lengths match their contents.
    for (at, _) in text.match_indices("<< /Length ") {
        let rest = &text[at + 11..];
        let length: usize = rest[..rest.find(' ').unwrap()].parse().unwrap();
        let Some(from) = rest.find(">>\nstream\n").filter(|&i| i < 20) else { continue };
        let body = from + ">>\nstream\n".len();
        assert_eq!(&rest[body + length..body + length + 10], "\nendstream");
    }
}

fn count(text: &str, part: &str) -> usize {
    text.matches(part).count()
}

#[test]
fn the_pdf_report_breaks_long_reports_into_numbered_pages_repeating_table_headers() {
    let long = doc(json!([{ "kind": "heading", "text": "Data", "level": 2 }, { "kind": "table", "table": table(3, 120) }]), "en");
    let text = pdf(&long, Paper::A4);
    let rest = &text[text.find("/Count ").unwrap() + 7..];
    let pages: usize = rest[..rest.find(' ').unwrap()].parse().unwrap();
    assert!(pages > 1);
    assert!(text.contains(&format!("(Page {pages} of {pages}) Tj")));
    assert_eq!(count(&text, "(Statistic 1) Tj"), pages);
    assert!(text.contains("/MediaBox [0 0 595.28 841.89]"));
}

#[test]
fn the_pdf_report_splits_tables_too_wide_for_the_page_repeating_the_first_column() {
    let text = pdf(&doc(json!([{ "kind": "table", "table": table(40, 2) }]), "en"), Paper::Letter);
    assert!(count(&text, "(Variable) Tj") > 1);
    assert!(text.contains("(Statistic 39) Tj"));
    assert!(text.contains("/F2 6.5 Tf"));
}

#[test]
fn the_pdf_report_escapes_text_in_content_streams_and_keeps_them_ascii() {
    let text = pdf(&doc(json!([{ "kind": "paragraph", "text": "Página (1) \\ 東" }]), "es"), Paper::A4);
    assert!(text.contains("(P\\341gina \\(1\\) \\\\ ?) Tj"));
    assert!(text.contains("(P\\341gina 1 de 1) Tj"));
}

#[test]
fn the_pdf_report_draws_circles_open_paths_dashes_and_upright_axis_titles_as_vectors() {
    let chart = json!({
        "width": 200, "height": 100, "label": "Chart", "fontSize": 12,
        "shapes": [
            { "kind": "circle", "cx": 50, "cy": 50, "r": 4, "fill": "point", "color": "paper", "width": 1 },
            { "kind": "path", "points": [[0, 0], [100, 50], [200, 0]], "color": "curve", "width": 2, "dash": true },
            { "kind": "rect", "x": 10, "y": 10, "w": 20, "h": 20, "fill": null, "color": "axis", "width": 1 },
            { "kind": "text", "x": 10, "y": 50, "text": "Percent", "color": "text", "rotate": -90, "anchor": "middle", "size": 10 },
        ],
    });
    let text = pdf(&doc(json!([{ "kind": "drawing", "drawing": chart, "parts": [], "name": "chart" }]), "en"), Paper::Letter);
    // Four Bézier arcs make the circle, filled and outlined.
    assert!(count(&text, " c ") >= 4);
    assert!(text.contains("h B\n"));
    assert!(
        text.lines().any(
            |line| line.starts_with("[3.75 3] 0 d ") && line.ends_with(" S") || line.contains(" [3.75 3] 0 d ") && line.ends_with(" S")
        )
    );
    assert!(text.contains(" re S\n"));
    assert!(text.lines().any(|line| line.contains("/F1 7.5 Tf") && line.contains(" 0 1 -1 0 ") && line.contains("Tm (Percent) Tj")));
}

#[test]
fn the_pdf_report_fits_a4_and_letter() {
    assert_eq!(paper_size(Paper::Letter), (612.0, 792.0));
    assert_eq!(paper_size(Paper::A4), (595.28, 841.89));
}

#[test]
fn the_pdf_report_writes_a_table_of_130000_rows() {
    // About 130,000 rows overflowed v1's call stack (the R6 gate review); the page count is a fold here.
    let long = doc(json!([{ "kind": "table", "table": table(2, 130_000) }]), "en");
    let text = pdf(&long, Paper::Letter);
    assert!(text.contains("(C130000) Tj"));
    assert!(text.trim_end().ends_with("%%EOF"));
}

#[test]
fn a_wrapped_pdf_table_runs_long_cells_onto_more_lines_and_a_plain_one_cuts_them() {
    let long = "The scope says what is in and what is out, which lines, which products and which shifts, so that nobody argues about it at the review that closes the phase";
    let table = json!({ "head": ["Tollgate checklist", "Done"], "rows": [[long, "Yes"], ["Short", "No"]], "numeric": [false, false], "sheet": { "columns": [] } });
    let wrapped = pdf(&doc(json!([{ "kind": "table", "table": table, "wrap": true }]), "en"), Paper::Letter);
    assert!(!wrapped.contains("\\205"), "nothing is cut");
    assert!(wrapped.contains("closes the phase) Tj"), "the last words are written");
    assert!(wrapped.contains("(Yes) Tj") && wrapped.contains("(Short) Tj"));
    let cut = pdf(&doc(json!([{ "kind": "table", "table": table }]), "en"), Paper::Letter);
    assert!(cut.contains("\\205"), "a plain table still cuts with an ellipsis");
    assert!(!cut.contains("closes the phase) Tj"));
    // A cell longer than a page keeps to a page, cut there.
    let huge = "word ".repeat(20_000);
    let table = json!({ "head": ["Notes"], "rows": [[huge]], "numeric": [false], "sheet": { "columns": [] } });
    let text = pdf(&doc(json!([{ "kind": "table", "table": table, "wrap": true }]), "en"), Paper::Letter);
    assert!(text.contains("\\205"));
}
