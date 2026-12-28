use acadrust::entities::{AttributeDefinition, AttributeEntity, Insert, Text};
use acadrust::io::dxf::code_page::{dwg_code_page_index, dwg_code_page_name};
use acadrust::tables::TextStyle;
use acadrust::types::Vector3;
use acadrust::{CadDocument, DwgReader, DwgWriter, DxfVersion, DxfWriter, EntityType};
use std::io::Cursor;

fn read_dwg(bytes: Vec<u8>) -> CadDocument {
    DwgReader::from_stream(Cursor::new(bytes))
        .read()
        .expect("DWG read failed")
}

fn header_code_page_u16(dwg_bytes: &[u8]) -> u16 {
    u16::from_le_bytes([dwg_bytes[0x13], dwg_bytes[0x14]])
}

fn dwg_crc16(seed: u16, data: &[u8]) -> u16 {
    let mut crc = seed;
    for &byte in data {
        crc ^= byte as u16;
        for _ in 0..8 {
            crc = if (crc & 1) != 0 {
                (crc >> 1) ^ 0xA001
            } else {
                crc >> 1
            };
        }
    }
    crc
}

/// Patch the compact code page index at offset `0x13` in an AC1015 (R2000) DWG
/// header and recompute the header CRC-16, simulating an external reader that
/// decodes legacy bytes under a different code page (for example, Shift-JIS
/// when reading text under a Japanese SHX bigfont such as `bigfont.shx`).
fn patch_ac1015_header_code_page(dwg_bytes: &[u8], new_code_page: u16) -> Vec<u8> {
    let mut patched = dwg_bytes.to_vec();
    let num_records = u32::from_le_bytes(patched[0x15..0x19].try_into().unwrap()) as usize;
    let crc_offset = 0x19 + num_records * 9;
    patched[0x13..0x15].copy_from_slice(&new_code_page.to_le_bytes());
    let crc = dwg_crc16(0xC0C1, &patched[..crc_offset]);
    patched[crc_offset..crc_offset + 2].copy_from_slice(&crc.to_le_bytes());
    patched
}

/// Search an uncompressed AC1015 DWG byte buffer for `needle` at any of the 8
/// possible bit alignments inside the DWG bit stream.
fn contains_bit_shifted(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || haystack.len() < needle.len() {
        return false;
    }
    if haystack.windows(needle.len()).any(|window| window == needle) {
        return true;
    }
    for shift in 1..8u8 {
        let mut shifted = Vec::with_capacity(haystack.len());
        for pair in haystack.windows(2) {
            shifted.push((pair[0] << shift) | (pair[1] >> (8 - shift)));
        }
        if shifted.windows(needle.len()).any(|window| window == needle) {
            return true;
        }
    }
    false
}

fn add_style(doc: &mut CadDocument, name: &str, font_file: &str, big_font_file: &str) {
    let mut style = TextStyle::new(name);
    style.handle = doc.allocate_handle();
    style.font_file = font_file.to_string();
    style.big_font_file = big_font_file.to_string();
    doc.text_styles.add(style).unwrap();
}

#[test]
fn dwg_code_page_distinguishes_ansi_936_from_gb2312() {
    assert_eq!(dwg_code_page_index("ANSI_936"), 39);
    assert_eq!(dwg_code_page_index("ansi_936"), 39);
    assert_eq!(dwg_code_page_name(39), "ANSI_936");

    assert_eq!(dwg_code_page_index("GB2312"), 31);
    assert_eq!(dwg_code_page_index("gb2312"), 31);
    assert_eq!(dwg_code_page_name(31), "GB2312");
}

#[test]
fn ansi_936_dwg_header_writes_39_and_preserves_name_across_dwg_and_dxf() {
    for version in [DxfVersion::AC1015, DxfVersion::AC1018] {
        let mut doc = CadDocument::with_version(version);
        doc.header.code_page = "ANSI_936".to_string();
        doc.add_entity(EntityType::Text(Text::with_value(
            "简体中文标题",
            Vector3::new(0.0, 0.0, 0.0),
        )))
        .unwrap();

        let dwg_bytes = DwgWriter::write_to_vec(&doc).unwrap();
        assert_eq!(
            header_code_page_u16(&dwg_bytes),
            39,
            "expected CP_ANSI_936 (39) in {version:?} DWG header"
        );

        let rt = read_dwg(dwg_bytes);
        assert_eq!(
            rt.header.code_page, "ANSI_936",
            "expected ANSI_936 to round-trip in {version:?} DWG"
        );

        let dxf_bytes = DxfWriter::new(&rt).write_to_vec().unwrap();
        let dxf_text = String::from_utf8_lossy(&dxf_bytes);
        assert!(
            dxf_text.contains("$DWGCODEPAGE\r\n  3\r\nANSI_936\r\n"),
            "expected DXF $DWGCODEPAGE to stay ANSI_936 for {version:?}"
        );
    }
}

#[test]
fn bigfont_style_text_writes_mif_and_survives_code_page_mismatch() {
    let mut doc = CadDocument::with_version(DxfVersion::AC1015);
    doc.header.code_page = "ANSI_936".to_string();
    add_style(&mut doc, "NORMAL_SHX", "isocp.shx", "");
    add_style(&mut doc, "BIG_SHX", "isocp.shx", "bigfont.shx");

    let normal_value = "普通文本ABC123";
    let bigfont_value = "简体测试，2处标记“a”±0.5°Ø10";

    let mut normal_text = Text::with_value(normal_value, Vector3::new(0.0, 0.0, 0.0));
    normal_text.style = "NORMAL_SHX".to_string();
    doc.add_entity(EntityType::Text(normal_text)).unwrap();

    let mut big_text = Text::with_value(bigfont_value, Vector3::new(0.0, 10.0, 0.0));
    big_text.style = "BIG_SHX".to_string();
    doc.add_entity(EntityType::Text(big_text)).unwrap();

    let dwg_bytes = DwgWriter::write_to_vec(&doc).unwrap();

    // Bigfont text emits ASCII MIF \M+5XXYY for GBK characters (简=BCF2, 体=CCE5)
    // and CIF \U+XXXX for characters absent from GBK (Ø=U+00D8).
    assert!(
        contains_bit_shifted(&dwg_bytes, b"\\M+5BCF2\\M+5CCE5"),
        "expected GBK MIF escapes for bigfont style TEXT"
    );
    assert!(
        contains_bit_shifted(&dwg_bytes, b"\\U+00D8"),
        "expected CIF escape for non-GBK symbol under bigfont style"
    );
    // Plain non-bigfont style stays compact raw GBK (普=C6D5 must not be MIF-escaped).
    assert!(
        !contains_bit_shifted(&dwg_bytes, b"\\M+5C6D5"),
        "non-bigfont style TEXT should remain raw GBK bytes"
    );

    assert_eq!(header_code_page_u16(&dwg_bytes), 39);

    // Normal DWG round-trip recovers both texts identically.
    let rt = read_dwg(dwg_bytes.clone());
    let texts: Vec<(String, String)> = rt
        .entities()
        .filter_map(|entity| match entity {
            EntityType::Text(text) => Some((text.style.clone(), text.value.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(
        texts,
        vec![
            ("NORMAL_SHX".to_string(), normal_value.to_string()),
            ("BIG_SHX".to_string(), bigfont_value.to_string()),
        ]
    );

    // Simulate an external reader interpreting raw bytes under Shift-JIS (38,
    // matching bigfont.shx): the bigfont entity must still decode identically
    // because its serialized bytes are pure ASCII MIF/CIF escapes.
    let sjis_view = read_dwg(patch_ac1015_header_code_page(&dwg_bytes, 38));
    let big_value_under_sjis = sjis_view
        .entities()
        .find_map(|entity| match entity {
            EntityType::Text(text) if text.style == "BIG_SHX" => Some(text.value.clone()),
            _ => None,
        })
        .expect("BIG_SHX TEXT missing");
    assert_eq!(big_value_under_sjis, bigfont_value);
}

#[test]
fn bigfont_style_attrib_and_attdef_write_mif_escapes() {
    let mut doc = CadDocument::with_version(DxfVersion::AC1015);
    doc.header.code_page = "ANSI_936".to_string();
    add_style(&mut doc, "BIG_ATTR", "isocp.shx", "bigfont.shx");

    let attdef_value = "零件名称A1";
    let attrib_value = "装配说明B2";

    let mut attdef = AttributeDefinition::default();
    attdef.tag = "PART_NAME".to_string();
    attdef.prompt = "Name".to_string();
    attdef.default_value = attdef_value.to_string();
    attdef.text_style = "BIG_ATTR".to_string();
    doc.add_entity(EntityType::AttributeDefinition(attdef))
        .unwrap();

    let mut insert = Insert::new("BLOCK_WITH_ATTR", Vector3::new(0.0, 0.0, 0.0));
    let mut attrib = AttributeEntity::default();
    attrib.tag = "NOTE".to_string();
    attrib.value = attrib_value.to_string();
    attrib.text_style = "BIG_ATTR".to_string();
    insert.attributes.push(attrib);
    doc.add_entity(EntityType::Insert(insert)).unwrap();

    let dwg_bytes = DwgWriter::write_to_vec(&doc).unwrap();
    // 零=C1E3, 件=BCFE; 装=D7B0, 配=C5E4
    assert!(
        contains_bit_shifted(&dwg_bytes, b"\\M+5C1E3\\M+5BCFE"),
        "expected GBK MIF escapes for bigfont ATTDEF"
    );
    assert!(
        contains_bit_shifted(&dwg_bytes, b"\\M+5D7B0\\M+5C5E4"),
        "expected GBK MIF escapes for bigfont ATTRIB"
    );

    let sjis_view = read_dwg(patch_ac1015_header_code_page(&dwg_bytes, 38));
    let found_attdef = sjis_view.entities().find_map(|entity| match entity {
        EntityType::AttributeDefinition(def) => Some(def.default_value.clone()),
        _ => None,
    });
    let found_attrib = sjis_view.entities().find_map(|entity| match entity {
        EntityType::Insert(ins) => ins.attributes.first().map(|att| att.value.clone()),
        _ => None,
    });
    assert_eq!(found_attdef.as_deref(), Some(attdef_value));
    assert_eq!(found_attrib.as_deref(), Some(attrib_value));
}

#[test]
fn bigfont_style_supports_other_mif_and_non_mif_code_pages() {
    let cases = [
        ("ANSI_932", "日本語A", "\\M+193FA\\M+1967B\\M+18CEA", 30u16),
        ("BIG5", "繁體B", "\\M+2C163\\M+2C5E9", 30u16),
        ("KOREAN", "한글C", "\\M+3C7D1\\M+3B1DB", 30u16),
        ("ANSI_1252", "caféD", "\\U+00E9", 38u16),
    ];

    for (code_page, sample, expected_escape, mismatched_cp) in cases {
        let mut doc = CadDocument::with_version(DxfVersion::AC1015);
        doc.header.code_page = code_page.to_string();
        add_style(&mut doc, "BIG_MULTI", "isocp.shx", "bigfont.shx");

        let mut text = Text::with_value(sample, Vector3::new(0.0, 0.0, 0.0));
        text.style = "BIG_MULTI".to_string();
        doc.add_entity(EntityType::Text(text)).unwrap();

        let dwg_bytes = DwgWriter::write_to_vec(&doc).unwrap();
        assert!(
            contains_bit_shifted(&dwg_bytes, expected_escape.as_bytes()),
            "expected escape {expected_escape} for {code_page}"
        );

        let mismatched = read_dwg(patch_ac1015_header_code_page(&dwg_bytes, mismatched_cp));
        let decoded = mismatched
            .entities()
            .find_map(|entity| match entity {
                EntityType::Text(t) => Some(t.value.clone()),
                _ => None,
            })
            .expect("TEXT missing");
        assert_eq!(decoded, sample, "mismatch for {code_page}");
    }
}

#[test]
fn r14_bigfont_style_text_writes_mif_escapes() {
    let mut doc = CadDocument::with_version(DxfVersion::AC1014);
    doc.header.code_page = "ANSI_936".to_string();
    add_style(&mut doc, "BIG_R14", "isocp.shx", "bigfont.shx");

    let sample = "简体中文R14";
    let mut text = Text::with_value(sample, Vector3::new(0.0, 0.0, 0.0));
    text.style = "BIG_R14".to_string();
    doc.add_entity(EntityType::Text(text)).unwrap();

    let dwg_bytes = DwgWriter::write_to_vec(&doc).unwrap();
    assert!(
        contains_bit_shifted(&dwg_bytes, b"\\M+5BCF2\\M+5CCE5"),
        "expected GBK MIF escapes for bigfont style TEXT in R14 DWG"
    );
    assert_eq!(header_code_page_u16(&dwg_bytes), 39);

    let rt = read_dwg(dwg_bytes);
    let values: Vec<String> = rt
        .entities()
        .filter_map(|entity| match entity {
            EntityType::Text(t) => Some(t.value.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(values, vec![sample.to_string()]);
}
