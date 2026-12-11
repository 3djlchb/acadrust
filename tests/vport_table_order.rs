//! A tiled configuration's `*Active` VPORT records keep the file's order
//! through DWG, as through DXF: the current viewport is the first, and
//! its handle need not be the lowest.

use std::io::Cursor;

use acadrust::tables::VPort;
use acadrust::types::{DxfVersion, Vector2};
use acadrust::{CadDocument, DwgReader, DwgWriter, DxfReader, DxfWriter};

/// A drawing tiled in two, the current (first) viewport the newer one.
fn two_viewports(version: DxfVersion) -> (CadDocument, Vec<u64>) {
    let mut doc = CadDocument::with_version(version);
    let first = doc.vports.iter().next().unwrap().clone();
    let mut right = first.clone();
    right.handle = doc.allocate_handle();
    right.lower_left = Vector2::new(0.5, 0.0);
    right.upper_right = Vector2::new(1.0, 1.0);
    let mut left = first;
    left.lower_left = Vector2::new(0.0, 0.0);
    left.upper_right = Vector2::new(0.5, 1.0);
    doc.vports.clear();
    doc.vports.add_allow_duplicate(right.clone());
    doc.vports.add_allow_duplicate(left.clone());
    (doc, vec![right.handle.value(), left.handle.value()])
}

fn active(doc: &CadDocument) -> Vec<u64> {
    doc.vports
        .iter()
        .filter(|v: &&VPort| v.name.eq_ignore_ascii_case("*Active"))
        .map(|v| v.handle.value())
        .collect()
}

#[test]
fn dwg_keeps_the_vport_table_order() {
    for version in [DxfVersion::AC1015, DxfVersion::AC1018, DxfVersion::AC1032] {
        let (doc, order) = two_viewports(version);
        assert!(order[0] > order[1], "the current one has the higher handle");
        let bytes = DwgWriter::write_to_vec(&doc).expect("DWG write failed");
        let read = DwgReader::from_stream(Cursor::new(bytes))
            .read()
            .expect("DWG read failed");
        assert_eq!(active(&read), order, "{version:?}");
        let current = read.vports.iter().next().unwrap();
        assert_eq!(current.lower_left, Vector2::new(0.5, 0.0), "{version:?}");
    }
}

#[test]
fn dxf_keeps_the_vport_table_order() {
    let (doc, order) = two_viewports(DxfVersion::AC1032);
    let mut bytes = Vec::new();
    DxfWriter::new(&doc).write_to_writer(&mut bytes).unwrap();
    let read = DxfReader::from_reader(Cursor::new(bytes))
        .unwrap()
        .read()
        .unwrap();
    assert_eq!(active(&read), order);
}
