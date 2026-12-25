//! v1's `src/node/cliData.test.ts`.

use statlab_cli::data::{DataError, DataFile, DataOptions, read_data_file};
use statlab_cli::locale::regional_for;
use statlab_data::files::project::{ProjectContent, ProjectError, project_to_json};
use statlab_data::files::xlsx::worksheet_to_xlsx;
use statlab_data::json::{self, Js};
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};

fn options<'a>(locale: Option<&str>, sheet: Option<&'a str>, header: Option<bool>) -> DataOptions<'a> {
    DataOptions { regional: locale.map_or(DEFAULT_REGIONAL, regional_for), sheet, header }
}

fn read(name: &str, bytes: &[u8], options: &DataOptions) -> DataFile {
    match read_data_file(name, bytes, options) {
        Ok(data) => data,
        Err(error) => panic!("Expected data, got {error:?}"),
    }
}

fn numbers(column: &Column) -> Vec<f64> {
    column.values.iter().map(|value| if let Some(Value::Number(x)) = value { *x } else { f64::NAN }).collect()
}

fn texts(column: &Column) -> Vec<String> {
    column.values.iter().map(|value| if let Some(Value::Text(text)) = value { text.clone() } else { String::new() }).collect()
}

#[test]
fn reads_a_csv_file_with_column_names() {
    let data = read("lot.csv", b"Diameter,Shift,Date\n25.012,A,2026-11-30\n24.998,B,2026-12-01\n", &options(None, None, None));
    assert!(data.project.is_none());
    let kinds: Vec<(&str, ColumnType)> = data.worksheet.columns.iter().map(|column| (column.name.as_str(), column.kind)).collect();
    assert_eq!(kinds, [("Diameter", ColumnType::Numeric), ("Shift", ColumnType::Text), ("Date", ColumnType::Date)]);
    assert_eq!(numbers(&data.worksheet.columns[0]), [25.012, 24.998]);
}

#[test]
fn detects_semicolons_and_decimal_commas_whatever_the_locale() {
    let data = read("lote.csv", "Diámetro;Turno\n25,01;A\n24,9985;B\n".as_bytes(), &options(Some("en-US"), None, None));
    let column = &data.worksheet.columns[0];
    assert_eq!((column.name.as_str(), column.kind), ("Diámetro", ColumnType::Numeric));
    assert_eq!(numbers(column), [25.01, 24.9985]);
}

#[test]
fn reads_excels_unicode_text_utf16_with_tabs() {
    let bytes: Vec<u8> = "\u{feff}Part\tLength\nA-1\t10.5\nA-2\t10.25\n".encode_utf16().flat_map(u16::to_le_bytes).collect();
    let data = read("parts.txt", &bytes, &options(None, None, None));
    let names: Vec<&str> = data.worksheet.columns.iter().map(|column| column.name.as_str()).collect();
    assert_eq!(names, ["Part", "Length"]);
    assert_eq!(numbers(&data.worksheet.columns[1]), [10.5, 10.25]);
}

#[test]
fn takes_the_first_row_as_data_when_it_holds_numbers_or_when_told_to() {
    let detected = read("values.csv", b"1.5\n2.5\n3.5\n", &options(None, None, None));
    assert_eq!(detected.worksheet.columns[0].name, "");
    assert_eq!(numbers(&detected.worksheet.columns[0]), [1.5, 2.5, 3.5]);
    let told = read("values.csv", b"a,b\nc,d\n", &options(None, None, Some(false)));
    assert_eq!(texts(&told.worksheet.columns[0]), ["a", "c"]);
}

#[test]
fn reads_an_excel_workbooks_first_sheet_or_the_one_named() {
    let worksheet = Worksheet {
        columns: vec![Column {
            name: "Weight".into(),
            kind: ColumnType::Numeric,
            values: vec![Some(Value::Number(1.25)), Some(Value::Number(2.5))],
        }],
    };
    let bytes = worksheet_to_xlsx(&worksheet);
    let first = read("w.xlsx", &bytes, &options(None, None, None));
    assert_eq!(first.worksheet.columns[0].name, "Weight");
    assert_eq!(numbers(&first.worksheet.columns[0]), [1.25, 2.5]);
    assert_eq!(read("w.xlsx", &bytes, &options(None, Some("Data"), None)).worksheet.columns[0].name, "Weight");
    assert_eq!(
        read_data_file("w.xlsx", &bytes, &options(None, Some("Lot 2"), None)).err(),
        Some(DataError::NoSheet { sheet: "Lot 2".into(), sheets: vec!["Data".into()] })
    );
}

#[test]
fn opens_a_project_keeping_its_results() {
    let content = ProjectContent {
        worksheet: Worksheet {
            columns: vec![Column {
                name: "X".into(),
                kind: ColumnType::Numeric,
                values: vec![Some(Value::Number(1.0)), Some(Value::Number(2.0))],
            }],
        },
        info: json::parse(r#"{"title":"Line 3","description":""}"#).unwrap(),
        output: json::parse(r#"[{"id":"e-1","createdAt":"2026-12-03T12:00:00.000Z","kind":"note","text":"Started."}]"#).unwrap(),
        report: json::parse(r#"{"toggled":[],"paper":"auto"}"#).unwrap(),
        workspace: Js::Null,
        plant_floor: Js::Null,
    };
    let text = project_to_json(&content, 0.0, "", "test").unwrap();
    let data = read("line3.statlab", text.as_bytes(), &options(None, None, None));
    assert_eq!(numbers(&data.worksheet.columns[0]), [1.0, 2.0]);
    let project = data.project.expect("a project");
    assert_eq!(project.content.info.get("title"), Some(&Js::String("Line 3".into())));
    assert!(matches!(&project.content.output, Js::Array(entries) if entries.len() == 1));
    assert_eq!(
        read_data_file("line3.statlab", br#"{"format":"other"}"#, &options(None, None, None)).err(),
        Some(DataError::Project(ProjectError::NotAProject))
    );
}

#[test]
fn names_what_it_cant_read() {
    assert_eq!(read_data_file("report.pdf", b"%PDF", &options(None, None, None)).err(), Some(DataError::DataKind));
    assert_eq!(read_data_file("lot.csv", b"a\n1\n", &options(None, Some("Data"), None)).err(), Some(DataError::SheetOption));
    assert!(matches!(read_data_file("w.xlsx", b"not a zip", &options(None, None, None)).err(), Some(DataError::Unreadable(_))));
}

/// Diameters to 0.001 mm in a comma-separated file read as such in a Spanish or German locale,
/// where they came in a thousand times too large; a tab-separated file says its decimal separator
/// was a guess (M4 review).
#[test]
fn the_delimiter_settles_three_decimals_and_a_guess_is_noted() {
    let data = read("us.csv", b"Diameter,Operator\n25.012,Ana\n25.008,Luis\n", &options(Some("de-DE"), None, None));
    assert_eq!(numbers(&data.worksheet.columns[0]), [25.012, 25.008]);
    assert_eq!(data.decimal_guess, None);
    let data = read("es.csv", b"Peso;Largo\n1,234;10,500\n", &options(Some("en-US"), None, None));
    assert_eq!(numbers(&data.worksheet.columns[0]), [1.234]);
    let data = read("tabs.txt", b"Diameter\tLot\n25.012\t7\n25.008\t8\n", &options(Some("es-ES"), None, None));
    assert_eq!(data.decimal_guess, Some(statlab_data::regional::Decimal::Comma));
}
