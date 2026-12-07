//! An XRECORD the document adds under an extension dictionary answers to
//! that dictionary as its reactor, as AutoCAD and ProgeCAD write one.
//! Without it ProgeCAD's AUDIT finds each such dictionary entry invalid: a
//! table's `ACAD_XREC_ROUNDTRIP` record, which ProgeCAD's own DXF writes with
//! `{ACAD_REACTORS` (ArqStudioCAD, Autodesk's blocks and tables samples,
//! 2026-12-06).

use std::io::Cursor;

use acadrust::entities::{EntityType, Line};
use acadrust::objects::ObjectType;
use acadrust::types::{DxfVersion, Vector3};
use acadrust::{CadDocument, DwgReader, DwgWriter, DxfReader, DxfWriter};

fn document_with_record() -> (
    CadDocument,
    acadrust::types::Handle,
    acadrust::types::Handle,
) {
    let mut document = CadDocument::new();
    let line = Line::from_points(Vector3::new(0.0, 0.0, 0.0), Vector3::new(1.0, 0.0, 0.0));
    let owner = document.add_entity(EntityType::Line(line)).unwrap();
    let record = document.ensure_xrecord(owner, "REACTOR_PROBE");
    let dictionary = document.extension_dictionary_handle(owner).unwrap();
    (document, record, dictionary)
}

#[test]
fn an_added_record_answers_to_its_dictionary() {
    let (document, record, dictionary) = document_with_record();
    let Some(ObjectType::XRecord(xrecord)) = document.objects.get(&record) else {
        panic!("the record");
    };
    assert_eq!(xrecord.owner, dictionary);
    assert_eq!(xrecord.reactors, vec![dictionary]);
}

#[test]
fn the_reactor_is_written_and_read_back_in_dxf_and_dwg() {
    let (document, record, dictionary) = document_with_record();
    for version in [DxfVersion::AC1021, DxfVersion::AC1032] {
        let mut copy = document.clone();
        copy.version = version;
        let dxf = DxfWriter::new(&copy)
            .with_version(version)
            .write_to_vec()
            .unwrap();
        let text = String::from_utf8_lossy(&dxf);
        let at = text.find("REACTOR_PROBE").expect("the dictionary entry");
        assert!(text[at..].contains("{ACAD_REACTORS"), "{version:?} DXF");
        let read = DxfReader::from_reader(Cursor::new(dxf))
            .unwrap()
            .read()
            .unwrap();
        let dwg = DwgReader::from_stream(Cursor::new(DwgWriter::write_to_vec(&copy).unwrap()))
            .read()
            .unwrap();
        for back in [read, dwg] {
            let Some(ObjectType::XRecord(xrecord)) = back.objects.get(&record) else {
                panic!("{version:?}: the record");
            };
            assert_eq!(xrecord.reactors, vec![dictionary], "{version:?}");
        }
    }
}
