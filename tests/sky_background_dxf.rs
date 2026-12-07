//! A sky background (`SKYLIGHT_BACKGROUND`) is written in DXF as ProgeCAD
//! writes it: its sun (340) after the subclass, no class version (90). With
//! a 90 there, ProgeCAD 2026's AUDIT finds every background in the
//! `ACAD_BACKGROUND` dictionary invalid (Autodesk's aerial sample, saved by
//! ArqStudioCAD, 2026-12-06). The DWG form keeps its class version, and a
//! DXF without one reads as version 1, the one every sample holds.

use std::io::Cursor;

use acadrust::objects::{ClassObject, ClassObjectData, ObjectType, SkyLightBackground};
use acadrust::types::{DxfVersion, Handle};
use acadrust::{CadDocument, DwgReader, DwgWriter, DxfReader, DxfWriter};

fn document_with_background() -> (CadDocument, Handle, Handle) {
    let mut document = CadDocument::new();
    document.version = DxfVersion::AC1024;
    // Any object stands for the sun: only its handle is written.
    let sun = document.header.named_objects_dict_handle;
    let handle = document.allocate_handle();
    let mut object = ClassObject::new(ClassObjectData::SkyLightBackground(SkyLightBackground {
        class_version: 1,
        sun,
    }));
    object.handle = handle;
    object.owner = document.header.named_objects_dict_handle;
    document
        .objects
        .insert(handle, ObjectType::ClassObject(object));
    (document, handle, sun)
}

/// The group codes and values of the background's AcDbSkyBackground
/// subclass, as written.
fn subclass_groups(text: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let start = lines
        .windows(2)
        .position(|pair| pair == ["0", "SKYLIGHT_BACKGROUND"])
        .expect("the background is written");
    let lines = &lines[start + 2..];
    let pairs: Vec<(String, String)> = lines
        .chunks(2)
        .map(|pair| (pair[0].to_string(), pair[1].to_string()))
        .take_while(|(code, _)| code != "0")
        .collect();
    let subclass = pairs
        .iter()
        .position(|(code, value)| code == "100" && value == "AcDbSkyBackground")
        .expect("the subclass marker");
    pairs[subclass + 1..].to_vec()
}

fn background(document: &CadDocument, handle: Handle) -> SkyLightBackground {
    let Some(ObjectType::ClassObject(object)) = document.objects.get(&handle) else {
        panic!("the background");
    };
    let ClassObjectData::SkyLightBackground(background) = &object.data else {
        panic!("a sky background");
    };
    background.clone()
}

#[test]
fn a_sky_background_is_written_as_progecad_writes_it() {
    let (document, _, sun) = document_with_background();
    let dxf = DxfWriter::new(&document).write_to_vec().unwrap();
    let groups = subclass_groups(&String::from_utf8_lossy(&dxf));
    assert_eq!(
        groups,
        vec![("340".to_string(), format!("{:X}", sun.value()))]
    );
}

#[test]
fn progecad_s_form_reads_as_version_one_and_keeps_it_in_dwg() {
    let (document, handle, sun) = document_with_background();
    let dxf = String::from_utf8(DxfWriter::new(&document).write_to_vec().unwrap()).unwrap();
    // ProgeCAD's form: the subclass marker, then the sun, whatever we write.
    let mut lines: Vec<&str> = dxf.lines().collect();
    let marker = 1 + lines
        .windows(2)
        .position(|pair| pair[0].trim() == "100" && pair[1].trim() == "AcDbSkyBackground")
        .expect("the subclass marker");
    if lines[marker + 1].trim() == "90" {
        lines.drain(marker + 1..marker + 3);
    }
    let progecad = lines.join("\n");
    let read = DxfReader::from_reader(Cursor::new(progecad.into_bytes()))
        .unwrap()
        .read()
        .unwrap();
    let from_dxf = background(&read, handle);
    assert_eq!((from_dxf.class_version, from_dxf.sun), (1, sun));
    let dwg = DwgReader::from_stream(Cursor::new(DwgWriter::write_to_vec(&read).unwrap()))
        .read()
        .unwrap();
    let from_dwg = background(&dwg, handle);
    assert_eq!((from_dwg.class_version, from_dwg.sun), (1, sun));
}
