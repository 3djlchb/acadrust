use acadrust::objects::{AssocCurveValue, AssociativeData, ObjectType};
use acadrust::types::Handle;
use acadrust::DwgReader;
#[test]
#[ignore = "requires the hash-verified LibreDWG 2004/Surface.dwg corpus sample"]
fn native_surface_composite_arcs_keep_all_four_parts() {
    let path = std::env::var("ARQ_SURFACE_SAMPLE")
        .expect("set ARQ_SURFACE_SAMPLE to LibreDWG 2004/Surface.dwg");
    let worker=std::thread::Builder::new().stack_size(32*1024*1024).spawn(move || {
        let doc=DwgReader::from_file(path).unwrap().read().unwrap();
        for id in [0x36B,0x416] {
            let Some(ObjectType::Associative(object))=doc.objects.get(&Handle::from(id)) else {panic!("missing native edge {id:X}")};
            let AssociativeData::EdgeActionParam(edge)=&object.data else {panic!("wrong edge {id:X}")};
            assert_eq!(edge.action_type,47);
            assert_eq!(edge.curve.first(),Some(&AssocCurveValue::Int(4)));
            let parts:Vec<_>=edge.curve.iter().filter_map(|v|if let AssocCurveValue::Int(i)=v {Some(*i)}else{None}).collect();
            assert_eq!(parts,vec![4,11,11,11,11],"{id:X}: all four native circular arcs must decode without a fabricated curve id");
            assert_eq!(edge.curve.iter().filter(|v|matches!(v,AssocCurveValue::Point(_))).count(),12);
        }
    }).unwrap();
    worker.join().unwrap();
}

#[test]
fn unverified_legacy_compound_arcs_are_not_promoted() {
    use acadrust::objects::{AssocEdgeActionParam, AssociativeObject};
    use acadrust::types::{DxfVersion, Vector3};
    use acadrust::{CadDocument, DwgWriter};
    let mut curve = vec![AssocCurveValue::Int(4)];
    for _ in 0..4 {
        curve.push(AssocCurveValue::Int(11));
        curve.extend([
            AssocCurveValue::Point(Vector3::new(1.0, 2.0, 0.0)),
            AssocCurveValue::Point(Vector3::new(0.0, 0.0, 1.0)),
            AssocCurveValue::Point(Vector3::new(1.0, 0.0, 0.0)),
            AssocCurveValue::Real(8.0),
            AssocCurveValue::Real(0.5),
            AssocCurveValue::Real(1.5),
        ]);
    }
    for version in [
        DxfVersion::AC1021,
        DxfVersion::AC1024,
        DxfVersion::AC1027,
        DxfVersion::AC1032,
    ] {
        let mut doc = CadDocument::new();
        doc.version = version;
        let handle = doc.allocate_handle();
        doc.objects.insert(
            handle,
            ObjectType::Associative(AssociativeObject {
                handle,
                owner: doc.header.named_objects_dict_handle,
                dxf_name: "ACDBASSOCEDGEACTIONPARAM".into(),
                cpp_class_name: "AcDbAssocEdgeActionParam".into(),
                source_version: Some(DxfVersion::AC1018),
                data: AssociativeData::EdgeActionParam(AssocEdgeActionParam {
                    has_action: true,
                    action_type: 47,
                    curve: curve.clone(),
                    ..Default::default()
                }),
                ..Default::default()
            }),
        );
        assert!(
            DwgWriter::write_to_vec(&doc).is_err(),
            "{version:?}: unverified legacy composite promotion"
        );
    }
}

#[test]
fn explicit_composite_arc_scalars_are_not_reinterpreted_as_legacy() {
    use acadrust::objects::{AssocEdgeActionParam, AssociativeObject};
    use acadrust::types::{DxfVersion, Vector3};
    use acadrust::{CadDocument, DwgWriter};
    use std::io::Cursor;
    let mut curve = vec![AssocCurveValue::Int(4)];
    for index in 0..4 {
        curve.push(AssocCurveValue::Int(11));
        curve.extend([
            AssocCurveValue::Point(Vector3::new(1.0, 2.0, 0.0)),
            AssocCurveValue::Point(Vector3::new(0.0, 0.0, 1.0)),
            AssocCurveValue::Point(Vector3::new(1.0, 0.0, 0.0)),
            AssocCurveValue::Real(8.0),
            AssocCurveValue::Real(0.5),
            AssocCurveValue::Real(1.5),
            AssocCurveValue::Real(index as f64 + 0.25),
        ]);
    }
    for version in [
        DxfVersion::AC1018,
        DxfVersion::AC1021,
        DxfVersion::AC1024,
        DxfVersion::AC1027,
        DxfVersion::AC1032,
    ] {
        let mut doc = CadDocument::new();
        doc.version = version;
        let handle = doc.allocate_handle();
        doc.objects.insert(
            handle,
            ObjectType::Associative(AssociativeObject {
                handle,
                owner: doc.header.named_objects_dict_handle,
                dxf_name: "ACDBASSOCEDGEACTIONPARAM".into(),
                cpp_class_name: "AcDbAssocEdgeActionParam".into(),
                data: AssociativeData::EdgeActionParam(AssocEdgeActionParam {
                    has_action: true,
                    action_type: 47,
                    curve: curve.clone(),
                    ..Default::default()
                }),
                ..Default::default()
            }),
        );
        let bytes = DwgWriter::write_to_vec(&doc).unwrap();
        let back = DwgReader::from_stream(Cursor::new(bytes)).read().unwrap();
        let Some(ObjectType::Associative(object)) = back.objects.get(&handle) else {
            panic!("edge missing in {version:?}")
        };
        let AssociativeData::EdgeActionParam(edge) = &object.data else {
            panic!("edge type in {version:?}")
        };
        assert_eq!(
            edge.curve, curve,
            "{version:?}: explicit fourth values must remain exact"
        );
    }
}
