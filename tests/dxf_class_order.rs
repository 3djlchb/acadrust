//! A DXF's classes are read in the file's order and with its fields.
//!
//! The reader starts from the default class table. Merging the file's
//! classes into it by name kept the defaults' order and fields and took
//! only each class's instance count from the file. Saved again as DWG,
//! whose classes are positional, the drawing then had its classes in
//! another order and with other proxy flags than the one it came from:
//! ProgeCAD 2026 refused LibreDWG's 2004 Surface.dwg so converted
//! ("Object improperly read").

use acadrust::classes::{DxfClass, ProxyFlags};
use acadrust::types::DxfVersion;
use acadrust::{CadDocument, DxfReader, DxfWriter};
use std::io::Cursor;

fn class(dxf: &str, cpp: &str, app: &str, flags: u16, entity: bool) -> DxfClass {
    let mut class = DxfClass::new(dxf, cpp);
    class.application_name = app.into();
    class.proxy_flags = ProxyFlags::from(flags);
    class.is_an_entity = entity;
    class.item_class_id = if entity { 498 } else { 499 };
    class.instance_count = 1;
    class
}

/// Classes the default table also holds, in another order and with
/// other flags and application names than its own.
fn file_classes() -> Vec<DxfClass> {
    vec![
        class(
            "ACDBASSOCACTION",
            "AcDbAssocAction",
            "ObjectDBX Classes",
            1025,
            false,
        ),
        class("SCALE", "AcDbScale", "ObjectDBX Classes", 1153, false),
        class("MESH", "AcDbSubDMesh", "ObjectDBX Classes", 0, true),
        class(
            "DICTIONARYVAR",
            "AcDbDictionaryVar",
            "ObjectDBX Classes",
            0,
            false,
        ),
    ]
}

fn round_trip(classes: &[DxfClass]) -> CadDocument {
    let mut document = CadDocument::new();
    document.version = DxfVersion::AC1018;
    document.classes.clear();
    for class in classes {
        document.classes.add_or_update(class.clone());
    }
    let bytes = DxfWriter::new(&document).write_to_vec().unwrap();
    DxfReader::from_reader(Cursor::new(bytes))
        .unwrap()
        .read()
        .unwrap()
}

#[test]
fn the_files_classes_come_first_in_its_order() {
    let expected = file_classes();
    let read = round_trip(&expected);
    let first: Vec<_> = read.classes.iter().take(expected.len()).collect();
    for (index, (read, written)) in first.iter().zip(&expected).enumerate() {
        assert_eq!(read.dxf_name, written.dxf_name, "class {index}");
        assert_eq!(read.class_number, 500 + index as i16, "{}", read.dxf_name);
    }
}

#[test]
fn the_files_class_fields_are_kept() {
    let expected = file_classes();
    let read = round_trip(&expected);
    for written in &expected {
        let read = read.classes.get_by_name(&written.dxf_name).unwrap();
        assert_eq!(read.cpp_class_name, written.cpp_class_name);
        assert_eq!(
            read.application_name, written.application_name,
            "{}",
            written.dxf_name
        );
        assert_eq!(
            read.proxy_flags, written.proxy_flags,
            "{}",
            written.dxf_name
        );
        assert_eq!(
            read.is_an_entity, written.is_an_entity,
            "{}",
            written.dxf_name
        );
        assert_eq!(
            read.instance_count, written.instance_count,
            "{}",
            written.dxf_name
        );
    }
}

#[test]
fn the_defaults_the_file_lacks_follow_numbered_by_place() {
    let read = round_trip(&file_classes());
    assert!(read.classes.len() > file_classes().len(), "defaults kept");
    for (index, class) in read.classes.iter().enumerate() {
        assert_eq!(class.class_number, 500 + index as i16, "{}", class.dxf_name);
    }
}

#[test]
#[ignore = "requires LibreDWG 2004/Surface.dwg (ARQ_SURFACE_SAMPLE)"]
fn surface_classes_survive_dxf_in_order() {
    let path = std::env::var("ARQ_SURFACE_SAMPLE").expect("set ARQ_SURFACE_SAMPLE");
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(move || {
            let source = acadrust::DwgReader::from_file(path)
                .unwrap()
                .read()
                .unwrap();
            let bytes = DxfWriter::new(&source).write_to_vec().unwrap();
            let read = DxfReader::from_reader(Cursor::new(bytes))
                .unwrap()
                .read()
                .unwrap();
            for (index, (read, source)) in
                read.classes.iter().zip(source.classes.iter()).enumerate()
            {
                assert_eq!(read.dxf_name, source.dxf_name, "class {index}");
                assert_eq!(
                    read.class_number, source.class_number,
                    "{}",
                    source.dxf_name
                );
                assert_eq!(read.proxy_flags, source.proxy_flags, "{}", source.dxf_name);
                assert_eq!(
                    read.application_name, source.application_name,
                    "{}",
                    source.dxf_name
                );
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
