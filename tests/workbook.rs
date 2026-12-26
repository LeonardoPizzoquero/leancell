//! Small workbooks made here: what may go must go, and everything else must stay.
use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};

use leancell::{Error, Options, shrink};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

const TYPES: &str = r#"<Types><Override PartName="/xl/workbook.xml" ContentType="w"/><Override PartName="/xl/calcChain.xml" ContentType="c"/></Types>"#;
const LINKS: &str = r#"<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Target="calcChain.xml"/></Relationships>"#;

fn sheet(data: &str) -> String {
    format!(
        r#"<?xml version="1.0"?><worksheet><dimension ref="A1:Z9"/><sheetData>{data}</sheetData><pageMargins left="0.70000000000000001"/></worksheet>"#
    )
}

/// A workbook with this sheet, padded so that packing alone is never the reason for a copy.
fn workbook(sheet: &str, more: &[(&str, &str)]) -> Vec<u8> {
    let mut file = ZipWriter::new(Cursor::new(Vec::new()));
    let parts =
        [("[Content_Types].xml", TYPES), ("xl/_rels/workbook.xml.rels", LINKS), ("xl/workbook.xml", "<workbook/>")];
    let padding = "never packed ".repeat(300);
    let rest =
        [("xl/calcChain.xml", "<calcChain/>"), ("xl/worksheets/sheet1.xml", sheet), ("xl/padding.xml", &padding)];
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, text) in parts.iter().chain(&rest).chain(more) {
        file.start_file(*name, stored).unwrap();
        file.write_all(text.as_bytes()).unwrap();
    }
    file.finish().unwrap().into_inner()
}

fn parts(file: &[u8]) -> BTreeMap<String, String> {
    let mut archive = ZipArchive::new(Cursor::new(file)).unwrap();
    let names: Vec<String> = archive.file_names().map(String::from).collect();
    names
        .into_iter()
        .map(|name| {
            let mut text = String::new();
            archive.by_name(&name).unwrap().read_to_string(&mut text).unwrap();
            (name, text)
        })
        .collect()
}

/// The data of the sheet after a run.
fn slim(data: &str, options: &Options) -> String {
    let (new, report) = shrink(&workbook(&sheet(data), &[]), options).unwrap();
    assert!(!report.unchanged);
    let text = parts(&new)["xl/worksheets/sheet1.xml"].clone();
    let expected = sheet("");
    let (before, after) = expected.split_once("<sheetData></sheetData>").unwrap();
    let data = text.strip_prefix(before).unwrap().strip_suffix(after).unwrap();
    data.strip_prefix("<sheetData>").unwrap().strip_suffix("</sheetData>").unwrap().to_string()
}

#[test]
fn names_that_can_be_worked_out_go() {
    let data = r#"<row r="1" spans="1:2" x14ac:dyDescent="0.25"><c r="A1" s="3"><v>1</v></c><c r="B1" t="s"><v>0</v></c></row><row r="2"><c r="A2"/></row>"#;
    let slim = slim(data, &Options::default());
    assert_eq!(slim, r#"<row><c s="3"><v>1</v></c><c t="s"><v>0</v></c></row><row><c/></row>"#);
}

#[test]
fn names_after_a_gap_stay() {
    let data = r#"<row r="3"><c r="B3"><v>1</v></c><c r="C3"><v>2</v></c><c r="AB3"><v>3</v></c><c r="AC3"><v>4</v></c></row><row r="4" ht="20"/><row r="9"><c r="A9"/></row>"#;
    let slim = slim(data, &Options::default());
    assert_eq!(
        slim,
        r#"<row r="3"><c r="B3"><v>1</v></c><c><v>2</v></c><c r="AB3"><v>3</v></c><c><v>4</v></c></row><row ht="20"/><row r="9"><c/></row>"#
    );
}

#[test]
fn cells_with_formulas_keep_their_names_unless_asked() {
    let data =
        r#"<row r="1"><c r="A1"><f t="shared" ref="A1:A2" si="0">B1</f><v>1</v></c><c r="B1"><v>2</v></c></row>"#;
    let kept = r#"<row><c r="A1"><f t="shared" ref="A1:A2" si="0">B1</f><v>1</v></c><c><v>2</v></c></row>"#;
    assert_eq!(slim(data, &Options::default()), kept);
    assert_eq!(slim(data, &Options { all_names: true, fast: true }), kept.replace(r#" r="A1""#, ""));
}

#[test]
fn only_needless_digits_go() {
    let cell = |kind: &str, value: &str| format!("<row><c{kind}><v>{value}</v></c></row>");
    let values = [
        ("0.28999999999999998", "0.29"),
        ("0.10000000000000001", "0.1"),
        ("52.0", "52.0"),
        ("1234567890.1234567", "1234567890.1234567"),
        ("12345678901234567890", "12345678901234567890"),
        ("4.9406564584124654E-324", "4.9406564584124654E-324"),
    ];
    for (old, new) in values {
        assert_eq!(slim(&cell("", old), &Options::default()), cell("", new));
    }
    let text = cell(r#" t="str""#, "0.10000000000000001");
    assert_eq!(slim(&text, &Options::default()), text);
}

#[test]
fn a_sheet_with_something_unexpected_is_left_alone() {
    let strange = [
        r#"<row r="1"><!-- a note --><c r="A1"/></row>"#,
        r#"<row r="1"><c r="A2"/></row>"#,
        r#"<row r="1"><c r="$A$1"/></row>"#,
        r#"<row r="1"><c r=A1/></row>"#,
        r#"<row r="1"><c r="A1"><is><t><![CDATA[<c r="B1"/>]]></t></is></c></row>"#,
    ];
    for data in strange {
        assert_eq!(slim(data, &Options::default()), data);
    }
}

#[test]
fn prefixes_quotes_and_texts_are_understood() {
    let data =
        r#"<x:row r='1'><x:c r='A1' t="inlineStr"><x:is><x:t xml:space="preserve"> r="B1" </x:t></x:is></x:c></x:row>"#;
    assert_eq!(slim(data, &Options::default()), data.replace(" r='1'", "").replace(" r='A1'", ""));
}

#[test]
fn the_calculation_chain_goes_with_its_mentions() {
    let (new, _) =
        shrink(&workbook(&sheet("<row/>"), &[("xl/vbaProject.bin", "macros")]), &Options::default()).unwrap();
    let parts = parts(&new);
    assert!(!parts.contains_key("xl/calcChain.xml"));
    assert_eq!(
        parts["[Content_Types].xml"],
        r#"<Types><Override PartName="/xl/workbook.xml" ContentType="w"/></Types>"#
    );
    assert!(!parts["xl/_rels/workbook.xml.rels"].contains("calcChain"));
    assert!(parts["xl/_rels/workbook.xml.rels"].contains("sheet1"));
    assert_eq!(parts["xl/vbaProject.bin"], "macros");
}

#[test]
fn a_signed_file_is_not_touched() {
    let old = workbook(&sheet(r#"<row r="1"/>"#), &[("_xmlsignatures/sig1.xml", "<Signature/>")]);
    let (new, report) = shrink(&old, &Options::default()).unwrap();
    assert!(report.signed && report.unchanged);
    assert_eq!(new, old);
}

#[test]
fn a_second_run_changes_nothing() {
    let old = workbook(&sheet(r#"<row r="1"><c r="A1"><v>1</v></c></row>"#), &[]);
    let (once, _) = shrink(&old, &Options::default()).unwrap();
    let (twice, report) = shrink(&once, &Options::default()).unwrap();
    assert!(report.unchanged);
    assert_eq!(once, twice);
}

#[test]
fn other_files_are_refused_with_a_reason() {
    let old_excel = [0xD0, 0xCF, 0x11, 0xE0, 0, 0, 0, 0];
    let message = shrink(&old_excel, &Options::default()).unwrap_err().to_string();
    assert!(message.contains("password"), "{message}");
    assert!(matches!(shrink(b"a text", &Options::default()), Err(Error::Zip(_))));
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file("letter.txt", SimpleFileOptions::default()).unwrap();
    let zip = zip.finish().unwrap().into_inner();
    assert!(matches!(shrink(&zip, &Options::default()), Err(Error::Unsupported(_))));
}
