//! UNITMODE, DIMUNIT, DIMFIT and `$ACADMAINTVER` are read from the header and kept.
//! The DWG header reader read UNITMODE and DIMUNIT and dropped them (the writer put
//! back 0), the DXF reader merged `$DIMFIT` into `$DIMATFIT` and skipped
//! `$ACADMAINTVER`.

use acadrust::types::DxfVersion;
use acadrust::{CadDocument, DwgReader, DwgWriter, DxfReader};
use std::io::Cursor;

fn dwg_roundtrip(version: DxfVersion, set: impl FnOnce(&mut CadDocument)) -> CadDocument {
    let mut doc = CadDocument::with_version(version);
    set(&mut doc);
    let bytes = DwgWriter::write_to_vec(&doc).expect("write dwg");
    DwgReader::from_stream(Cursor::new(bytes))
        .read()
        .expect("read dwg")
}

fn dxf_header(vars: &str) -> acadrust::document::HeaderVariables {
    let text = format!("  0\nSECTION\n  2\nHEADER\n  9\n$ACADVER\n  1\nAC1032\n{vars}  0\nENDSEC\n  0\nEOF\n");
    DxfReader::from_reader(Cursor::new(text.into_bytes()))
        .expect("open")
        .read()
        .expect("read")
        .header
}

#[test]
fn dwg_keeps_unitmode_in_every_version() {
    for v in [DxfVersion::AC1014, DxfVersion::AC1015, DxfVersion::AC1032] {
        let doc = dwg_roundtrip(v, |d| d.header.unit_mode = 1);
        assert_eq!(doc.header.unit_mode, 1, "{v:?} UNITMODE");
    }
}

#[test]
fn dwg_r14_keeps_dimunit() {
    let doc = dwg_roundtrip(DxfVersion::AC1014, |d| d.header.dim_unit = 4);
    assert_eq!(doc.header.dim_unit, 4);
}

#[test]
fn dwg_r14_reads_dimfit_as_the_r13_variable_too() {
    let doc = dwg_roundtrip(DxfVersion::AC1014, |d| d.header.dim_fit = 1);
    assert_eq!(doc.header.dim_fit_r13, 1);
}

#[test]
fn dxf_reads_unitmode_and_dimunit() {
    let h = dxf_header("  9\n$UNITMODE\n 70\n     1\n  9\n$DIMUNIT\n 70\n     3\n");
    assert_eq!(h.unit_mode, 1);
    assert_eq!(h.dim_unit, 3);
}

#[test]
fn dxf_keeps_dimfit_apart_from_dimatfit() {
    let h = dxf_header("  9\n$DIMATFIT\n 70\n     2\n  9\n$DIMFIT\n 70\n     1\n");
    assert_eq!(h.dim_fit, 2, "$DIMATFIT wins over the R13 variable");
    assert_eq!(h.dim_fit_r13, 1);
}

#[test]
fn dxf_dimfit_alone_still_feeds_dimfit() {
    let h = dxf_header("  9\n$DIMFIT\n 70\n     1\n");
    assert_eq!(h.dim_fit, 1);
    assert_eq!(h.dim_fit_r13, 1);
}

#[test]
fn dxf_annoallvisible_private_variable_reads_its_290_value() {
    // No standard DXF variable carries this; the writer emits the private
    // $ANNOALLVISIBLE (290) so the DWG header bit survives a DXF cycle.
    let h = dxf_header("  9\n$ANNOALLVISIBLE\n290\n     1\n");
    assert!(h.anno_all_visible, "290 1 sets anno_all_visible");
    let h = dxf_header("  9\n$ANNOALLVISIBLE\n290\n     0\n");
    assert!(!h.anno_all_visible, "290 0 clears anno_all_visible");
}

/// The private `$ANNOALLVISIBLE` variable is written only when set: a default
/// false DXF stays free of a nonstandard variable, and a set flag survives a
/// DXF cycle through group 290.
#[test]
fn dxf_annoallvisible_is_written_only_when_set() {
    let plain = String::from_utf8_lossy(&acadrust::DxfWriter::new(&acadrust::CadDocument::new()).write_to_vec().unwrap()).into_owned();
    assert!(!plain.contains("$ANNOALLVISIBLE"), "default DXF omits the private variable");
    let mut doc = acadrust::CadDocument::new();
    doc.header.anno_all_visible = true;
    let written = String::from_utf8_lossy(&acadrust::DxfWriter::new(&doc).write_to_vec().unwrap()).into_owned();
    let lines: Vec<&str> = written.lines().map(str::trim).collect();
    let at = lines.iter().position(|l| *l == "$ANNOALLVISIBLE").expect("set flag is written");
    assert_eq!((lines[at + 1], lines[at + 2]), ("290", "1"), "the DWG bit is carried by group 290");
    let back = acadrust::DxfReader::from_reader(std::io::Cursor::new(written.into_bytes())).unwrap().read().unwrap();
    assert!(back.header.anno_all_visible, "set flag survives a DXF cycle");
}

#[test]
fn dxf_annoallvisible_without_value_keeps_next_variable() {
    // A value-less $ANNOALLVISIBLE must not consume the next variable's
    // marker (code 9); only a 290 pair is its value.
    let h = dxf_header("  9\n$ANNOALLVISIBLE\n  9\n$DIMSCALE\n 40\n    2.5\n");
    assert!(!h.anno_all_visible, "no 290 value leaves anno_all_visible clear");
    assert!(
        (h.dim_scale - 2.5).abs() < 1e-9,
        "$DIMSCALE after a value-less $ANNOALLVISIBLE is read, got {}",
        h.dim_scale
    );
}

#[test]
fn dxf_annoallvisible_without_value_keeps_endsec() {
    // Likewise a value-less $ANNOALLVISIBLE at the end of HEADER must not
    // consume ENDSEC (code 0), which would lose the following sections.
    let text = "  0\nSECTION\n  2\nHEADER\n  9\n$ACADVER\n  1\nAC1032\n  9\n$ANNOALLVISIBLE\n  0\nENDSEC\n\
                  0\nSECTION\n  2\nENTITIES\n  0\nLINE\n\
                  8\n0\n 10\n0.0\n 20\n0.0\n 30\n0.0\n 11\n1.0\n 21\n1.0\n 31\n0.0\n  0\nENDSEC\n  0\nEOF\n";
    let doc = DxfReader::from_reader(Cursor::new(text.as_bytes()))
        .expect("open")
        .read()
        .expect("read");
    assert!(!doc.header.anno_all_visible);
    assert_eq!(doc.entities().count(), 1, "entity section after ENDSEC is read");
}

#[test]
fn dxf_reads_acadmaintver() {
    let h = dxf_header("  9\n$ACADMAINTVER\n 90\n   329\n");
    assert_eq!(h.acad_maintenance_version, 329);
}
