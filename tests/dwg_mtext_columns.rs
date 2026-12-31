//! MTEXT columns survive a DWG save in every version that has them.
//!
//! R2018 stores the columns in the MTEXT record. R2007 to R2013 have no such
//! fields: AutoCAD keeps the column layout in ACAD extended data
//! (`ACAD_MTEXT_COLUMN_INFO_BEGIN` ... `ACAD_MTEXT_COLUMN_INFO_END`), as the
//! DXF of those versions does. The DWG writer used to drop the columns there.

use acadrust::entities::{EntityType, MText, MTextColumnData};
use acadrust::types::{DxfVersion, Vector3};
use acadrust::{CadDocument, DwgReader, DwgWriter};
use std::io::Cursor;

const VERSIONS: [DxfVersion; 4] = [
    DxfVersion::AC1021,
    DxfVersion::AC1024,
    DxfVersion::AC1027,
    DxfVersion::AC1032,
];

/// Caret codes in MTEXT text (`^I` tab) survive DXF and DWG saves: the DXF string writer
/// escapes literal carets as `^ `, and must not mangle a caret that opens a control code.
#[test]
fn mtext_caret_codes_survive_dxf_and_dwg() {
    use acadrust::{DxfReader, DxfWriter};
    let mut doc = CadDocument::with_version(DxfVersion::AC1032);
    let mut mtext = MText::new();
    mtext.value = "a^Ib\\P2^3".into();
    mtext.insertion_point = Vector3::new(0.0, 100.0, 0.0);
    mtext.height = 2.5;
    let handle = doc.add_entity(EntityType::MText(Box::new(mtext))).unwrap();

    let dxf = DxfWriter::new(&doc).write_to_vec().unwrap();
    let text = String::from_utf8_lossy(&dxf);
    assert!(text.contains("a^Ib"), "DXF keeps the tab code unescaped: {}", text.lines().find(|l| l.contains("a^")).unwrap_or("<none>"));
    assert!(text.contains("2^ 3"), "DXF escapes a literal caret: {}", text.lines().find(|l| l.contains("2^")).unwrap_or("<none>"));
    let back = DxfReader::from_reader(Cursor::new(dxf)).expect("open dxf").read().expect("parse dxf");
    let value = match back.get_entity(handle) {
        Some(EntityType::MText(m)) => m.value.clone(),
        other => panic!("DXF: MTEXT lost, read {other:?}"),
    };
    // The DXF reader decodes ^I to a real tab and ^  back to a literal caret.
    assert_eq!(value, "a\tb\\P2^3", "DXF round trip keeps tab and literal caret");

    let dwg = DwgWriter::write_to_vec(&doc).unwrap();
    let back = DwgReader::from_stream(Cursor::new(dwg)).read().unwrap();
    let value = match back.get_entity(handle) {
        Some(EntityType::MText(m)) => m.value.clone(),
        other => panic!("DWG: MTEXT lost, read {other:?}"),
    };
    assert_eq!(value, "a^Ib\\P2^3", "DWG round trip keeps caret codes verbatim");
}

fn columns_after_dwg_save(version: DxfVersion, columns: &MTextColumnData) -> MTextColumnData {
    let mut doc = CadDocument::with_version(version);
    let mut mtext = MText::new();
    mtext.value = "first\\Psecond\\Pthird".into();
    mtext.insertion_point = Vector3::new(0.0, 100.0, 0.0);
    mtext.height = 2.5;
    mtext.rectangle_width = 50.0;
    mtext.column_data = columns.clone();
    let handle = doc.add_entity(EntityType::MText(Box::new(mtext))).unwrap();
    let bytes = DwgWriter::write_to_vec(&doc).expect("write dwg");
    let back = DwgReader::from_stream(Cursor::new(bytes))
        .read()
        .expect("read dwg");
    match back.get_entity(handle) {
        Some(EntityType::MText(m)) => m.column_data.clone(),
        other => panic!("{version:?}: MTEXT lost, read {other:?}"),
    }
}

#[test]
fn static_columns_survive_dwg_save() {
    let columns = MTextColumnData {
        column_type: 1,
        column_count: 3,
        flow_reversed: false,
        auto_height: false,
        width: 50.0,
        gutter: 5.0,
        heights: Vec::new(),
    };
    for version in VERSIONS {
        assert_eq!(
            columns_after_dwg_save(version, &columns),
            columns,
            "{version:?}"
        );
    }
}

#[test]
fn dynamic_columns_with_heights_survive_dwg_save() {
    let columns = MTextColumnData {
        column_type: 2,
        column_count: 2,
        flow_reversed: false,
        auto_height: false,
        width: 40.0,
        gutter: 4.0,
        heights: vec![20.0, 30.0],
    };
    for version in VERSIONS {
        assert_eq!(
            columns_after_dwg_save(version, &columns),
            columns,
            "{version:?}"
        );
    }
}
