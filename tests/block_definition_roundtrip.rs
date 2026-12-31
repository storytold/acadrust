use std::io::Cursor;

use acadrust::entities::{EntityType, Line};
use acadrust::tables::BlockRecord;
use acadrust::types::{DxfVersion, Vector3};
use acadrust::{CadDocument, DwgReader, DwgWriter, DxfReader, DxfWriter};

fn dxf_roundtrip(doc: &CadDocument) -> CadDocument {
    let bytes = DxfWriter::new(doc)
        .write_to_vec()
        .expect("DXF write failed");
    DxfReader::from_reader(Cursor::new(bytes))
        .expect("DXF reader init failed")
        .read()
        .expect("DXF read failed")
}

fn door(description: &str) -> CadDocument {
    let mut doc = CadDocument::with_version(DxfVersion::AC1032);
    let mut record = BlockRecord::new("Door");
    record.handle = doc.allocate_handle();
    record.block_entity_handle = doc.allocate_handle();
    record.block_end_handle = doc.allocate_handle();
    record.base_point = Vector3::new(2.0, 3.0, 4.0);
    record.description = description.to_string();
    let line = Line::from_points(Vector3::new(0.0, 0.0, 0.0), Vector3::new(1.0, 0.0, 0.0));
    let handle = doc.add_entity(EntityType::Line(line)).unwrap();
    record.entity_handles.push(handle);
    doc.block_records.add(record).unwrap();
    doc
}

#[test]
fn block_units_from_designcenter_xdata_survive_pre2007_dxf_and_dwg() {
    // Before R2007 a block record's insertion units travel in the ACAD
    // `DesignCenter Data` xdata list {1070 1, 1070 <units>}. The DXF reader
    // must decode them into the units field (as the DWG reader does): left
    // unread, both writers regenerate the list from a zero units field and
    // the second 1070 silently becomes 0 (corpus toh_CIV-05095 block
    // records: {1, 1} -> {1, 0}).
    let mut doc = CadDocument::with_version(DxfVersion::AC1018);
    let mut record = BlockRecord::new("Millimetres");
    record.handle = doc.allocate_handle();
    record.block_entity_handle = doc.allocate_handle();
    record.block_end_handle = doc.allocate_handle();
    record.units = 4;
    doc.block_records.add(record).unwrap();

    let from_dxf = dxf_roundtrip(&doc);
    assert_eq!(
        from_dxf.block_records.get("Millimetres").expect("record").units,
        4,
        "units decoded from DesignCenter xdata on DXF read"
    );
    let dwg_bytes = DwgWriter::write_to_vec(&from_dxf).expect("DWG write");
    let from_dwg = DwgReader::from_stream(Cursor::new(dwg_bytes))
        .read()
        .expect("DWG read");
    assert_eq!(
        from_dwg.block_records.get("Millimetres").expect("record").units,
        4,
        "units survive the DWG leg too"
    );

    // A writer that emits a zero group 70 alongside the xdata (as CADCraft's
    // DXF writer did) must not suppress the decode either.
    let text = String::from_utf8(DxfWriter::new(&doc).write_to_vec().unwrap()).unwrap();
    let mut lines: Vec<&str> = text.split('\n').collect();
    let name_at = lines.iter().position(|l| l.trim() == "Millimetres").expect("record name");
    let xdata_at = lines[name_at..]
        .iter()
        .position(|l| l.trim() == "1001")
        .map(|i| name_at + i)
        .expect("DesignCenter xdata");
    lines.insert(xdata_at, "0");
    lines.insert(xdata_at, "70");
    let doctored = lines.join("\n");
    let from_doctored = DxfReader::from_reader(Cursor::new(doctored.into_bytes()))
        .expect("DXF reader init")
        .read()
        .expect("DXF read");
    assert_eq!(
        from_doctored.block_records.get("Millimetres").expect("record").units,
        4,
        "a zero group 70 does not suppress the DesignCenter units"
    );

    // An unrelated application's xdata after the DesignCenter list must not
    // discard the completed list: every 1001 starts a new application, and
    // clearing the in-progress list on the next 1001 lost the units (the
    // record then read back unitless with group 70 = 0).
    let label_at = lines
        .iter()
        .position(|l| l.trim() == "DesignCenter Data")
        .expect("DesignCenter label");
    // Insert after the list's `1002 }` closer, not between its values.
    let closer = (label_at + 1..lines.len())
        .find(|&i| lines[i].trim() == "1002" && lines.get(i + 1).is_some_and(|v| v.trim() == "}"))
        .expect("DesignCenter list closer");
    lines.splice(closer + 2..closer + 2, ["1001", "OTHERAPP", "1000", "note"]);
    let from_followed = DxfReader::from_reader(Cursor::new(lines.join("\n").into_bytes()))
        .expect("DXF reader init")
        .read()
        .expect("DXF read");
    assert_eq!(
        from_followed.block_records.get("Millimetres").expect("record").units,
        4,
        "units survive unrelated xdata following the DesignCenter list"
    );
}

#[test]
fn block_description_survives_a_dxf_roundtrip() {
    let doc = door("Entrance door");
    let text = String::from_utf8(DxfWriter::new(&doc).write_to_vec().unwrap()).unwrap();
    assert!(
        text.lines().any(|line| line.trim() == "Entrance door"),
        "the description is written as BLOCK group 4"
    );
    let record = dxf_roundtrip(&doc).block_records.get("Door").cloned();
    assert_eq!(record.expect("Door missing").description, "Entrance door");
}

#[test]
fn a_unicode_description_survives_and_an_empty_one_stays_empty() {
    let record = dxf_roundtrip(&door("Kapı — dış cephe"))
        .block_records
        .get("Door")
        .cloned()
        .expect("Door missing");
    assert_eq!(record.description, "Kapı — dış cephe");

    let record = dxf_roundtrip(&door(""))
        .block_records
        .get("Door")
        .cloned()
        .expect("Door missing");
    assert!(
        record.description.is_empty(),
        "no description, none invented"
    );
}

#[test]
fn the_dwg_block_marker_agrees_with_its_record_on_the_base_point() {
    let bytes = DwgWriter::write_to_vec(&door("Entrance door")).expect("DWG write failed");
    let read = DwgReader::from_stream(Cursor::new(bytes))
        .read()
        .expect("DWG read failed");
    let record = read
        .block_records
        .get("Door")
        .expect("Door missing")
        .clone();
    assert_eq!(record.base_point, Vector3::new(2.0, 3.0, 4.0));
    let Some(EntityType::Block(marker)) = read.get_entity(record.block_entity_handle) else {
        panic!("the BLOCK marker is missing from the document");
    };
    assert_eq!(marker.name, record.name);
    assert_eq!(
        marker.base_point, record.base_point,
        "the marker and its record are two views of one definition"
    );
}

#[test]
fn an_explicit_attribute_flag_survives_without_attribute_definitions() {
    let mut doc = door("Synthetic block");
    doc.block_records
        .get_mut("Door")
        .unwrap()
        .flags
        .has_attributes = true;
    let saved = DwgReader::from_stream(Cursor::new(DwgWriter::write_to_vec(&doc).unwrap()))
        .read()
        .unwrap();
    assert!(
        saved
            .block_records
            .get("Door")
            .unwrap()
            .flags
            .has_attributes
    );
    assert_eq!(doc.entities().count(), saved.entities().count());
}

#[test]
fn a_layout_block_record_never_gets_the_attribute_flag() {
    use acadrust::entities::AttributeDefinition;
    for version in [DxfVersion::AC1018, DxfVersion::AC1032] {
        let mut doc = CadDocument::with_version(version);
        let attdef = AttributeDefinition::new("TAG".into(), "Prompt".into(), String::new());
        doc.add_entity(EntityType::AttributeDefinition(attdef))
            .unwrap();
        let saved = DwgReader::from_stream(Cursor::new(DwgWriter::write_to_vec(&doc).unwrap()))
            .read()
            .unwrap();
        let model = saved.block_records.get("*Model_Space").unwrap();
        assert!(!model.flags.has_attributes, "{version:?}");
        assert_eq!(saved.entities().count(), 1, "{version:?}");
    }
}
