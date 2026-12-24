//! Excel workbooks: reading as read-excel-file reads, and writing what write-excel-file writes
//! for v1's sheet. v1's src/files/xlsx.differential.test.ts held both to v1 on generated workbooks.

use statlab_data::files::xlsx::{
    is_date_format_template, parse_excel_timestamp, parse_iso_date, read_workbook, worksheet_to_xlsx, xlsx_files,
};
use statlab_data::files::xml::{Event, decode_entities, parse, unescape_xlsx};
use statlab_data::files::zip::{unzip, zip};
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};

fn column(name: &str, kind: ColumnType, values: Vec<Option<Value>>) -> Column {
    Column { name: name.to_owned(), kind, values }
}

#[test]
fn a_written_worksheet_reads_back() {
    let worksheet = Worksheet {
        columns: vec![
            column("Weight", ColumnType::Numeric, vec![Some(Value::Number(1.25)), None, Some(Value::Number(-3e-7))]),
            column("Lot", ColumnType::Text, vec![Some(Value::Text("0012".into())), Some(Value::Text(" a & <b> ".into()))]),
            column(
                "When",
                ColumnType::Date,
                vec![
                    Some(Value::Number(1_704_153_600_000.0)),
                    Some(Value::Number(1_704_164_645_000.0)),
                    Some(Value::Number(-86_400_000.0)),
                ],
            ),
            column("", ColumnType::Numeric, vec![Some(Value::Number(5.0))]),
        ],
    };
    let sheets = read_workbook(&worksheet_to_xlsx(&worksheet)).unwrap();
    assert_eq!(sheets.len(), 1);
    assert_eq!(sheets[0].name, "Data");
    assert_eq!(
        sheets[0].rows,
        vec![
            vec!["Weight", "Lot", "When", "C4"],
            vec!["1.25", "0012", "2024-01-02", "5"],
            vec!["", " a & <b> ", "2024-01-02 03:04:05", ""],
            vec!["-3e-7", "", "1969-12-31", ""],
        ]
    );
    assert_eq!(sheets[0].text_columns, vec![1]);
}

#[test]
fn the_sheet_and_its_styles_are_write_excel_files() {
    let worksheet = Worksheet {
        columns: vec![
            column("A", ColumnType::Date, vec![Some(Value::Number(86_400_000.5)), Some(Value::Number(0.0))]),
            column("B", ColumnType::Text, vec![Some(Value::Text("x\u{1}".into())), Some(Value::Text("A".into()))]),
        ],
    };
    let files = xlsx_files(&worksheet);
    let file = |path: &str| files.iter().find(|(p, _)| *p == path).map(|(_, text)| text.as_str()).unwrap();
    assert!(file("xl/worksheets/sheet1.xml").ends_with(
        r#"<cols><col min="1" max="1" width="14" customWidth="1"/><col min="2" max="2" width="14" customWidth="1"/></cols><sheetData><row r="1"><c r="A1" s="1" t="s"><v>0</v></c><c r="B1" s="1" t="s"><v>1</v></c></row><row r="2"><c r="A2" s="2"><v>25570</v></c><c r="B2" t="s"><v>2</v></c></row><row r="3"><c r="A3" s="3"><v>25569</v></c><c r="B3" t="s"><v>0</v></c></row></sheetData></worksheet>"#
    ));
    assert!(file("xl/styles.xml").contains(r#"<numFmts count="2"><numFmt numFmtId="100" formatCode="yyyy-mm-dd hh:mm:ss"/><numFmt numFmtId="101" formatCode="yyyy-mm-dd"/></numFmts>"#));
    assert!(file("xl/styles.xml").contains(r#"<cellXfs count="4"><xf ></xf><xf fontId="1" applyFont="1"></xf><xf numFmtId="100" applyNumberFormat="1"></xf><xf numFmtId="101" applyNumberFormat="1"></xf></cellXfs>"#));
    // The control character is left out of the text, not of the string's identity.
    assert!(file("xl/sharedStrings.xml").ends_with("<si><t>A</t></si><si><t>B</t></si><si><t>x</t></si></sst>"));
}

#[test]
fn archives_round_trip_and_bad_ones_are_refused() {
    let big = "row ".repeat(10_000);
    let archive = zip(&[("a.xml", b"<a/>"), ("b/c.xml.rels", big.as_bytes()), ("d.bin", b"\0\x01")]);
    let files = unzip(&archive).unwrap();
    assert_eq!(
        files,
        vec![
            ("a.xml".to_owned(), b"<a/>".to_vec()),
            ("b/c.xml.rels".to_owned(), big.into_bytes()),
            ("d.bin".to_owned(), b"\0\x01".to_vec())
        ]
    );
    assert_eq!(read_workbook(b"").unwrap_err(), "No data");
    assert_eq!(read_workbook(b"PK\x03\x04").unwrap_err(), "Couldn't unzip `.xlsx` file contents");
    assert_eq!(
        read_workbook(&[0xD0, 0xCF, 0x11, 0xE0, 0]).unwrap_err(),
        "You passed a legacy `.xls` file. Only `.xlsx` files are supported"
    );
    assert_eq!(read_workbook(b"a,b\n1,2").unwrap_err(), "Doesn't look like an `.xlsx` file");
    assert_eq!(
        read_workbook(&zip(&[("x.xml", b"<x/>")])).unwrap_err(),
        "\"xl/_rels/workbook.xml.rels\" file not found inside the `.xlsx` file"
    );
}

#[test]
fn date_formats_are_found_as_read_excel_file_finds_them() {
    for template in
        ["yyyy-mm-dd", "d/m/yy", "[$-409]mmmm d, yyyy;@", "h:mm AM/PM", "[h]:mm:ss.000", "mm:ss.0", "dd\"th\" mmm", "yyyy\\-mm\\-dd"]
    {
        assert!(is_date_format_template(template), "{template}");
    }
    for template in ["0.00", "General", "#,##0;[Red]-#,##0", "0%", "\"Date\"", "@", "[Blue]0", ""] {
        assert!(!is_date_format_template(template), "{template}");
    }
}

#[test]
fn excel_and_iso_dates_are_times() {
    assert_eq!(parse_excel_timestamp(45293.0, false), 1_704_153_600_000.0);
    assert_eq!(parse_excel_timestamp(43831.0, true), parse_excel_timestamp(45293.0, false));
    assert_eq!(parse_iso_date("2024-01-02"), 1_704_153_600_000.0);
    assert_eq!(parse_iso_date("2024-02-30"), 1_709_251_200_000.0);
    assert_eq!(parse_iso_date("2024-01-01T10:00:00.123456Z"), 1_704_103_200_123.0);
    assert_eq!(parse_iso_date("2024-01-01T10:00+0530"), 1_704_083_400_000.0);
    assert_eq!(parse_iso_date("+002024-01-01"), 1_704_067_200_000.0);
    assert_eq!(parse_iso_date("2024-01-01T24:00Z"), 1_704_153_600_000.0);
    for bad in ["2024-13-01", "2024-01-01T24:00:01Z", "2024-01-01T10", "20240102", "2024-01-01T10:00:00.Z"] {
        assert!(parse_iso_date(bad).is_nan(), "{bad}");
    }
}

#[test]
fn xml_text_and_entities_are_saxens() {
    assert_eq!(decode_entities("a &amp; &LT; &Amp; &#65;&#x42;&#X43; &#128512; &nbsp;"), "a & < &Amp; ABC \u{F600} &nbsp;");
    assert_eq!(decode_entities("&#55357;&#56832;"), "😀");
    // `parseInt('20000000000001f8', 16)` rounds once, to 2^61 + 512, whose low 16 bits are 512.
    assert_eq!(decode_entities("&#x20000000000001f8;"), "\u{200}");
    assert_eq!(unescape_xlsx("a_x0042__x000D_c_xZZZZ_"), "aB\rc_xZZZZ_");
    let mut events = Vec::new();
    parse(r#"<?xml version="1.0"?><!DOCTYPE x><r a="1" b='2' c=3 d="x"y="z"><t>1<!-- c -->2<![CDATA[3]]>4</t><u/></r>"#, &mut |event| {
        events.push(match event {
            Event::Open(name, attributes) => format!("<{name} {attributes:?}>"),
            Event::Close(name) => format!("</{name}>"),
            Event::Text(text) => text,
        });
        Ok(())
    })
    .unwrap();
    assert_eq!(events, vec![r#"<r [("a", "1"), ("b", "2")]>"#, "<t []>", "1", "2", "4", "</t>", "<u []>", "</u>", "</r>"]);
    assert!(parse("<a><b></a>", &mut |_| Ok(())).is_err());
}

/// The gate review's 102 bytes: a ZIP64 end of directory claiming 0xFFFFFFFF entries. Every entry
/// past the data is the same empty file with no name, so the reader stops at the first of them and
/// refuses the workbook as v1 does, rather than running out of memory.
#[test]
fn a_zip64_directory_claiming_billions_of_entries_is_refused_at_once() {
    let mut bytes = vec![0u8; 102];
    bytes[..4].copy_from_slice(b"PK\x03\x04");
    bytes[4..8].copy_from_slice(&0x0606_4B50u32.to_le_bytes());
    bytes[36..40].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    bytes[60..64].copy_from_slice(&0x0706_4B50u32.to_le_bytes());
    bytes[68..72].copy_from_slice(&4u32.to_le_bytes());
    bytes[80..84].copy_from_slice(&0x0605_4B50u32.to_le_bytes());
    bytes[88..90].copy_from_slice(&1u16.to_le_bytes());
    let entries = unzip(&bytes).expect("the entries read");
    assert!(entries.len() < 10, "{} entries", entries.len());
    let error = read_workbook(&bytes).expect_err("no workbook");
    assert!(error.contains("xl/_rels/workbook.xml.rels"), "{error}");
}

/// v1's round trip: a worksheet written as a workbook and imported back is the same worksheet, with
/// text that looks like a number kept as text because its column holds text.
#[test]
fn a_worksheet_round_trips_through_a_workbook_and_the_import() {
    use statlab_data::files::import_data::{ImportMode, ImportOptions, import_rows};
    use statlab_data::files::xlsx::XLSX_FORMATS;
    use statlab_data::js::date_utc;
    use statlab_data::worksheet::empty_worksheet;
    let n = |x: f64| Some(Value::Number(x));
    let t = |x: &str| Some(Value::Text(x.into()));
    let day = |y: f64, m: f64, d: f64, seconds: f64| n(date_utc(y, m, d).unwrap() + seconds * 1000.0);
    let worksheet = Worksheet {
        columns: vec![
            column("Diameter", ColumnType::Numeric, vec![n(10.5), None, n(-0.000123), n(1234567.891)]),
            column("Line", ColumnType::Text, vec![t("A"), t("Línea B"), None, t("42")]),
            column(
                "When",
                ColumnType::Date,
                vec![
                    day(2026.0, 11.0, 2.0, 0.0),
                    day(2026.0, 11.0, 2.0, 8.0 * 3600.0 + 5.0 * 60.0 + 9.0),
                    None,
                    day(1999.0, 0.0, 31.0, 0.0),
                ],
            ),
            // Lot numbers stored as text keep their leading zeros.
            column("Lot", ColumnType::Text, vec![t("0012"), t("0013"), None, t("0100")]),
        ],
    };
    let sheets = read_workbook(&worksheet_to_xlsx(&worksheet)).unwrap();
    assert_eq!(sheets.iter().map(|sheet| sheet.name.as_str()).collect::<Vec<_>>(), ["Data"]);
    assert_eq!(sheets[0].rows[0], ["Diameter", "Line", "When", "Lot"]);
    assert_eq!(sheets[0].text_columns, [1, 3]);
    let options = ImportOptions {
        header: true,
        decimal: XLSX_FORMATS.decimal,
        date_order: XLSX_FORMATS.date_order,
        mode: ImportMode::Replace,
        text_columns: sheets[0].text_columns.clone(),
    };
    let imported = import_rows(&empty_worksheet(), &sheets[0].rows, &options);
    assert_eq!(imported.worksheet, worksheet);
}

/// A workbook as another program writes it: every sheet listed, numbers read as text, and true and
/// false cells as TRUE and FALSE.
#[test]
fn lists_every_sheet_and_reads_true_false_cells_as_text() {
    let rels = r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/>
</Relationships>"#;
    let book = r#"<?xml version="1.0"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
<sheets><sheet name="Line 1" sheetId="1" r:id="rId1"/><sheet name="Line 2" sheetId="2" r:id="rId2"/></sheets></workbook>"#;
    let sheet = |head: &str, cell: &str| {
        format!(
            r#"<?xml version="1.0"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>
<row r="1"><c r="A1" t="inlineStr"><is><t>{head}</t></is></c></row><row r="2">{cell}</row></sheetData></worksheet>"#
        )
    };
    let one = sheet("x", r#"<c r="A2"><v>1</v></c>"#);
    let two = sheet("Pass", r#"<c r="A2" t="b"><v>1</v></c>"#);
    let archive = zip(&[
        ("xl/_rels/workbook.xml.rels", rels.as_bytes()),
        ("xl/workbook.xml", book.as_bytes()),
        ("xl/worksheets/sheet1.xml", one.as_bytes()),
        ("xl/worksheets/sheet2.xml", two.as_bytes()),
    ]);
    let sheets = read_workbook(&archive).unwrap();
    assert_eq!(sheets.iter().map(|sheet| sheet.name.as_str()).collect::<Vec<_>>(), ["Line 1", "Line 2"]);
    assert_eq!(sheets[0].rows, [vec!["x"], vec!["1"]]);
    assert!(sheets[0].text_columns.is_empty());
    assert_eq!(sheets[1].rows, [vec!["Pass"], vec!["TRUE"]]);
}

/// A date with a time of day reads as Excel shows it: 14:30, not 14:29:59.999, though the serial
/// lands a fraction of a microsecond below the millisecond (M4 review).
#[test]
fn times_of_day_read_to_the_millisecond_excel_shows() {
    // 2 December 2026 14:30, as Excel stores it.
    assert_eq!(parse_excel_timestamp(46358.604166666664, false), 1_796_221_800_000.0);
    // Every whole minute of a week reads back whole.
    for minute in 0..7 * 1440 {
        let serial = 46358.0 + f64::from(minute) / 1440.0;
        let time = parse_excel_timestamp(serial, false);
        assert_eq!(time % 60_000.0, 0.0, "minute {minute}");
    }
}

/// A chart sheet (Move Chart › New sheet) is left out, and the worksheets still read (M4 review).
#[test]
fn a_chart_sheet_is_left_out() {
    let rels = r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/chartsheet" Target="chartsheets/sheet1.xml"/>
</Relationships>"#;
    let book = r#"<?xml version="1.0"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
<sheets><sheet name="Chart1" sheetId="2" r:id="rId2"/><sheet name="Data" sheetId="1" r:id="rId1"/></sheets></workbook>"#;
    let data = r#"<?xml version="1.0"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>
<row r="1"><c r="A1" t="inlineStr"><is><t>x</t></is></c></row><row r="2"><c r="A2"><v>2.5</v></c></row></sheetData></worksheet>"#;
    let chart = r#"<?xml version="1.0"?><chartsheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"/>"#;
    let archive = zip(&[
        ("xl/_rels/workbook.xml.rels", rels.as_bytes()),
        ("xl/workbook.xml", book.as_bytes()),
        ("xl/worksheets/sheet1.xml", data.as_bytes()),
        ("xl/chartsheets/sheet1.xml", chart.as_bytes()),
    ]);
    let sheets = read_workbook(&archive).unwrap();
    assert_eq!(sheets.iter().map(|sheet| sheet.name.as_str()).collect::<Vec<_>>(), ["Data"]);
    assert_eq!(sheets[0].rows, [vec!["x"], vec!["2.5"]]);
}

/// A literal `_xHHHH_` in text survives export and import (M4 review: part_x0041_rev came back
/// as partArev).
#[test]
fn a_literal_escape_sequence_survives_a_workbook() {
    let worksheet = Worksheet { columns: vec![column("Part", ColumnType::Text, vec![Some(Value::Text("part_x0041_rev".to_owned()))])] };
    let sheets = read_workbook(&worksheet_to_xlsx(&worksheet)).unwrap();
    assert_eq!(sheets[0].rows[1], vec!["part_x0041_rev"]);
}

/// A number stored as text among real numbers reads as a number, where a code such as 0012 keeps
/// its column text (M4 review).
#[test]
fn a_number_stored_as_text_among_numbers_reads_as_a_number() {
    let rels = r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
</Relationships>"#;
    let book = r#"<?xml version="1.0"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
<sheets><sheet name="Data" sheetId="1" r:id="rId1"/></sheets></workbook>"#;
    let text = |r: &str, v: &str| format!(r#"<c r="{r}" t="inlineStr"><is><t>{v}</t></is></c>"#);
    let sheet = format!(
        r#"<?xml version="1.0"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>
<row r="1">{}{}</row><row r="2"><c r="A2"><v>25.008</v></c>{}</row><row r="3">{}{}</row></sheetData></worksheet>"#,
        text("A1", "Diameter"),
        text("B1", "Lot"),
        text("B2", "0012"),
        text("A3", "25.012"),
        text("B3", "13"),
    );
    let archive = zip(&[
        ("xl/_rels/workbook.xml.rels", rels.as_bytes()),
        ("xl/workbook.xml", book.as_bytes()),
        ("xl/worksheets/sheet1.xml", sheet.as_bytes()),
    ]);
    let sheets = read_workbook(&archive).unwrap();
    assert_eq!(sheets[0].text_columns, [1]);
}
