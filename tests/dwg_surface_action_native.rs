use acadrust::objects::{AssociativeData, ObjectType};
use acadrust::types::Handle;
use acadrust::{DwgReader, DxfWriter};
fn sample() -> acadrust::CadDocument {
    DwgReader::from_file(
        std::env::var("ARQ_SURFACE_SAMPLE")
            .expect("set ARQ_SURFACE_SAMPLE to hash-verified 2004/Surface.dwg"),
    )
    .unwrap()
    .read()
    .unwrap()
}
#[test]
#[ignore = "requires native-verified LibreDWG 2004/Surface.dwg"]
fn plane_surface_keeps_its_native_dependency_and_marker() {
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(|| {
            let doc = sample();
            let ObjectType::Associative(object) = &doc.objects[&Handle::from(0x50C)] else {
                panic!("missing plane action")
            };
            let AssociativeData::SurfaceActionBody(body) = &object.data else {
                panic!("wrong plane action")
            };
            assert_eq!(body.surface_body.dependency, Handle::from(0x50D));
            assert_eq!(body.surface_body.marker, 7);
            assert!(body.parameter_body.dependency.is_null());
        })
        .unwrap()
        .join()
        .unwrap();
}
#[test]
#[ignore = "requires native-verified LibreDWG 2004/Surface.dwg"]
fn revolved_surface_dxf_keeps_its_native_final_flag() {
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(|| {
            let doc = sample();
            let bytes = DxfWriter::new(&doc).write_to_vec().unwrap();
            let text = String::from_utf8_lossy(&bytes);
            let lines: Vec<_> = text.lines().map(str::trim).collect();
            let pairs: Vec<_> = lines
                .as_chunks::<2>()
                .0
                .iter()
                .map(|p| (p[0], p[1]))
                .collect();
            let start = pairs
                .iter()
                .position(|p| *p == ("5", "368"))
                .expect("native revolved action");
            let end = pairs[start..]
                .iter()
                .position(|p| p.0 == "0")
                .map(|i| i + start)
                .unwrap_or(pairs.len());
            let record = &pairs[start..end];
            let marker = record
                .iter()
                .position(|p| *p == ("100", "AcDbAssocRevolvedSurfaceActionBody"))
                .unwrap();
            assert_eq!(
                &record[marker + 1..],
                &[("90", "0"), ("290", "0")],
                "native AC1018 control retains the final false flag"
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn explicit_plane_parameter_trailers_are_not_silently_discarded() {
    use acadrust::objects::{AssocSurfaceActionBody, AssocSurfaceActionKind, AssociativeObject};
    use acadrust::types::DxfVersion;
    use acadrust::{CadDocument, DwgWriter, DxfReader};
    use std::io::Cursor;
    for dxf in [false, true] {
        let mut doc = CadDocument::new();
        doc.version = DxfVersion::AC1018;
        let mut body = AssocSurfaceActionBody {
            kind: AssocSurfaceActionKind::Plane,
            ..Default::default()
        };
        body.parameter_body.version = 2;
        body.parameter_body.empty_value_marker = 7;
        body.surface_body.marker = 9;
        let handle = doc.allocate_handle();
        doc.objects.insert(
            handle,
            ObjectType::Associative(AssociativeObject {
                handle,
                owner: doc.header.named_objects_dict_handle,
                dxf_name: "ACDBASSOCPLANESURFACEACTIONBODY".into(),
                cpp_class_name: "AcDbAssocPlaneSurfaceActionBody".into(),
                data: AssociativeData::SurfaceActionBody(Box::new(body)),
                ..Default::default()
            }),
        );
        let back = if dxf {
            let bytes = DxfWriter::new(&doc).write_to_vec().unwrap();
            DxfReader::from_reader(Cursor::new(bytes))
                .unwrap()
                .read()
                .unwrap()
        } else {
            DwgReader::from_stream(Cursor::new(DwgWriter::write_to_vec(&doc).unwrap()))
                .read()
                .unwrap()
        };
        let ObjectType::Associative(object) = &back.objects[&handle] else {
            panic!("plane action missing")
        };
        let AssociativeData::SurfaceActionBody(body) = &object.data else {
            panic!("wrong plane action")
        };
        assert_eq!(
            body.parameter_body.empty_value_marker, 7,
            "dxf={dxf}: preserve an explicit trailer"
        );
        assert_eq!(
            body.surface_body.marker, 9,
            "dxf={dxf}: preserve the separate surface fields"
        );
    }
}

#[test]
#[ignore = "requires native-verified LibreDWG 2004/Surface.dwg"]
fn plane_surface_dxf_has_no_empty_value_tail() {
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(|| {
            let doc = sample();
            let bytes = DxfWriter::new(&doc).write_to_vec().unwrap();
            let text = String::from_utf8_lossy(&bytes);
            let lines: Vec<_> = text.lines().map(str::trim).collect();
            let pairs: Vec<_> = lines
                .as_chunks::<2>()
                .0
                .iter()
                .map(|p| (p[0], p[1]))
                .collect();
            let start = pairs
                .iter()
                .position(|p| *p == ("5", "50C"))
                .expect("native plane action");
            let end = pairs[start..]
                .iter()
                .position(|p| p.0 == "0")
                .map(|i| i + start)
                .unwrap_or(pairs.len());
            let record = &pairs[start..end];
            let at = |name: &str| record.iter().position(|p| *p == ("100", name));
            let surface = at("AcDbAssocSurfaceActionBody").expect("surface subclass");
            if let Some(parameter) = at("AcDbAssocParamBasedActionBody") {
                assert!(
                    !record[parameter..surface].iter().any(|p| p.0 == "330"),
                    "native AC1018 plane action has no empty-value marker and dependency: {:?}",
                    &record[parameter..surface]
                );
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn a_revolved_action_keeps_its_final_flag_in_dwg() {
    // The flag after the class version (DXF 290). Without it in the
    // record, ProgeCAD reads past the object's data and refuses the
    // drawing ("Object improperly read").
    use acadrust::objects::{AssocSurfaceActionBody, AssocSurfaceActionKind, AssociativeObject};
    use acadrust::types::DxfVersion;
    use acadrust::{CadDocument, DwgWriter};
    use std::io::Cursor;
    for version in [DxfVersion::AC1018, DxfVersion::AC1032] {
        let mut doc = CadDocument::new();
        doc.version = version;
        let mut body = AssocSurfaceActionBody {
            kind: AssocSurfaceActionKind::Revolved,
            ..Default::default()
        };
        body.flags[0] = true;
        body.surface_body.marker = 3;
        let handle = doc.allocate_handle();
        doc.objects.insert(
            handle,
            ObjectType::Associative(AssociativeObject {
                handle,
                owner: doc.header.named_objects_dict_handle,
                dxf_name: "ACDBASSOCREVOLVEDSURFACEACTIONBODY".into(),
                cpp_class_name: "AcDbAssocRevolvedSurfaceActionBody".into(),
                data: AssociativeData::SurfaceActionBody(Box::new(body)),
                ..Default::default()
            }),
        );
        let back = DwgReader::from_stream(Cursor::new(DwgWriter::write_to_vec(&doc).unwrap()))
            .read()
            .unwrap();
        let ObjectType::Associative(object) = &back.objects[&handle] else {
            panic!("{version:?}: revolved action missing")
        };
        let AssociativeData::SurfaceActionBody(body) = &object.data else {
            panic!("{version:?}: wrong revolved action")
        };
        assert!(body.flags[0], "{version:?}: the final flag is kept");
    }
}

#[test]
#[ignore = "requires native-verified LibreDWG 2004/Surface.dwg"]
fn surface_modeler_data_survives_dxf_and_back_to_dwg() {
    // The DXF holds the surfaces as SAT text; the DWG save turns it back
    // into the file's own SAB, byte for byte.
    use acadrust::entities::EntityType;
    use acadrust::{DwgWriter, DxfReader};
    use std::io::Cursor;
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(|| {
            let doc = sample();
            let dxf = DxfWriter::new(&doc).write_to_vec().unwrap();
            let read = DxfReader::from_reader(Cursor::new(dxf))
                .unwrap()
                .read()
                .unwrap();
            let back = DwgReader::from_stream(Cursor::new(DwgWriter::write_to_vec(&read).unwrap()))
                .read()
                .unwrap();
            let sab = |d: &acadrust::CadDocument| -> Vec<(u64, Vec<u8>)> {
                d.entities()
                    .filter_map(|e| match e {
                        EntityType::Surface(s) => {
                            Some((s.common.handle.value(), s.acis_data.sab_data.clone()))
                        }
                        _ => None,
                    })
                    .collect()
            };
            let (before, after) = (sab(&doc), sab(&back));
            assert_eq!(before.len(), 5);
            for ((handle, original), (_, written)) in before.iter().zip(after.iter()) {
                assert!(original == written, "surface {handle:X}: SAB changed");
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
