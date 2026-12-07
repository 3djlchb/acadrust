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

const VERSIONS: [acadrust::types::DxfVersion; 5] = {
    use acadrust::types::DxfVersion::*;
    [AC1018, AC1021, AC1024, AC1027, AC1032]
};

/// Four circular arcs, each with `reals` scalars: three before AC1027,
/// four from it (the readers' layout by version).
fn four_arcs(reals: usize) -> Vec<AssocCurveValue> {
    use acadrust::types::Vector3;
    let mut curve = vec![AssocCurveValue::Int(4)];
    for index in 0..4 {
        curve.push(AssocCurveValue::Int(11));
        curve.extend([
            AssocCurveValue::Point(Vector3::new(1.0, 2.0, 0.0)),
            AssocCurveValue::Point(Vector3::new(0.0, 0.0, 1.0)),
            AssocCurveValue::Point(Vector3::new(1.0, 0.0, 0.0)),
        ]);
        let scalars = [8.0, 0.5, 1.5, index as f64 + 0.25];
        curve.extend(scalars[..reals].iter().map(|v| AssocCurveValue::Real(*v)));
    }
    curve
}

fn layout_of(version: acadrust::types::DxfVersion) -> usize {
    if version >= acadrust::types::DxfVersion::AC1027 {
        4
    } else {
        3
    }
}

fn composite_edge(
    version: acadrust::types::DxfVersion,
    curve: &[AssocCurveValue],
) -> (acadrust::CadDocument, Handle) {
    use acadrust::objects::{AssocEdgeActionParam, AssociativeObject};
    let mut doc = acadrust::CadDocument::new();
    doc.version = version;
    let handle = doc.allocate_handle();
    doc.objects.insert(
        handle,
        ObjectType::Associative(AssociativeObject {
            handle,
            owner: doc.header.named_objects_dict_handle,
            dxf_name: "ACDBASSOCEDGEACTIONPARAM".into(),
            cpp_class_name: "AcDbAssocEdgeActionParam".into(),
            source_version: Some(acadrust::types::DxfVersion::AC1018),
            data: AssociativeData::EdgeActionParam(AssocEdgeActionParam {
                has_action: true,
                action_type: 47,
                curve: curve.to_vec(),
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    (doc, handle)
}

#[test]
fn composite_arcs_in_their_versions_layout_read_back_exact() {
    use std::io::Cursor;
    for version in VERSIONS {
        let curve = four_arcs(layout_of(version));
        let (doc, handle) = composite_edge(version, &curve);
        let bytes = acadrust::DwgWriter::write_to_vec(&doc).unwrap();
        let back = DwgReader::from_stream(Cursor::new(bytes)).read().unwrap();
        let Some(ObjectType::Associative(object)) = back.objects.get(&handle) else {
            panic!("edge missing in {version:?}")
        };
        let AssociativeData::EdgeActionParam(edge) = &object.data else {
            panic!("edge type in {version:?}")
        };
        assert_eq!(
            edge.curve, curve,
            "{version:?}: the arcs' scalars must remain exact"
        );
    }
}

#[test]
fn composite_arcs_in_another_versions_layout_are_refused() {
    use acadrust::DxfWriter;
    for version in VERSIONS {
        let other = if layout_of(version) == 3 { 4 } else { 3 };
        let (doc, _) = composite_edge(version, &four_arcs(other));
        assert!(
            acadrust::DwgWriter::write_to_vec(&doc).is_err(),
            "{version:?}: DWG must refuse {other} scalars per arc"
        );
        assert!(
            DxfWriter::new(&doc)
                .with_version(version)
                .write_to_vec()
                .is_err(),
            "{version:?}: DXF must refuse {other} scalars per arc"
        );
    }
}

#[test]
fn curves_built_in_memory_are_written_as_given() {
    // Only a curve read from a drawing is held to the target's layout; one
    // built in memory is written as it is, as the writers always did.
    use acadrust::DxfWriter;
    for version in VERSIONS {
        let other = if layout_of(version) == 3 { 4 } else { 3 };
        let (mut doc, handle) = composite_edge(version, &four_arcs(other));
        if let Some(ObjectType::Associative(object)) = doc.objects.get_mut(&handle) {
            object.source_version = None;
        }
        assert!(
            acadrust::DwgWriter::write_to_vec(&doc).is_ok(),
            "{version:?}: DWG"
        );
        assert!(
            DxfWriter::new(&doc)
                .with_version(version)
                .write_to_vec()
                .is_ok(),
            "{version:?}: DXF"
        );
    }
}
