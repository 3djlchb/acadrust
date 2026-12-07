use std::io::Cursor;

use acadrust::objects::{
    AssocCurveValue, AssocEdgeActionParam, AssocSubcurveKind, AssociativeData, AssociativeObject,
    ObjectType,
};
use acadrust::types::{DxfVersion, Vector3};
use acadrust::{CadDocument, DwgReader, DwgWriter};

fn ellipse() -> AssocEdgeActionParam {
    AssocEdgeActionParam {
        has_action: true,
        action_type: 17,
        subcurve_kind: AssocSubcurveKind::Ellipse,
        curve: vec![
            AssocCurveValue::Point(Vector3::new(10.0, 20.0, 0.0)),
            AssocCurveValue::Point(Vector3::new(1.0, 0.0, 0.0)),
            AssocCurveValue::Point(Vector3::new(0.0, 1.0, 0.0)),
            AssocCurveValue::Real(8.0),
            AssocCurveValue::Real(3.0),
            AssocCurveValue::Real(0.0),
            AssocCurveValue::Real(std::f64::consts::TAU),
        ],
        ..Default::default()
    }
}

fn read_edge(version: DxfVersion, value: &AssocEdgeActionParam) -> Option<AssocEdgeActionParam> {
    let mut document = CadDocument::new();
    document.version = version;
    let handle = document.allocate_handle();
    document.objects.insert(
        handle,
        ObjectType::Associative(AssociativeObject {
            handle,
            owner: document.header.named_objects_dict_handle,
            dxf_name: "ACDBASSOCEDGEACTIONPARAM".into(),
            cpp_class_name: "AcDbAssocEdgeActionParam".into(),
            data: AssociativeData::EdgeActionParam(value.clone()),
            ..Default::default()
        }),
    );
    let bytes = DwgWriter::write_to_vec(&document).expect("write edge fixture");
    let outcome = DwgReader::from_stream(Cursor::new(bytes))
        .read_with_stats()
        .ok()?;
    match outcome.document.objects.get(&handle) {
        Some(ObjectType::Associative(object)) => {
            if let AssociativeData::EdgeActionParam(edge) = &object.data {
                assert_eq!(outcome.stats.recovered_errors, 0);
                assert_eq!(outcome.stats.skipped_source_records, 0);
                Some(edge.clone())
            } else {
                None
            }
        }
        _ => None,
    }
}

#[test]
fn terminal_r2004_ellipse_keeps_the_four_stored_scalars() {
    let edge = ellipse();
    assert_eq!(read_edge(DxfVersion::AC1018, &edge), Some(edge));
}

#[test]
fn explicit_fifth_scalar_is_never_discarded() {
    for version in [
        DxfVersion::AC1018,
        DxfVersion::AC1021,
        DxfVersion::AC1024,
        DxfVersion::AC1027,
        DxfVersion::AC1032,
    ] {
        let mut edge = ellipse();
        edge.curve.push(AssocCurveValue::Real(7.25));
        assert_eq!(read_edge(version, &edge), Some(edge));
    }
}

#[test]
fn missing_fields_partial_scalars_and_unverified_versions_remain_rejected() {
    let mut too_short = ellipse();
    too_short.curve.pop();
    assert!(read_edge(DxfVersion::AC1018, &too_short).is_none());
    for bit in [false, true] {
        let mut partial = ellipse();
        partial.curve.push(AssocCurveValue::Bool(bit));
        assert!(read_edge(DxfVersion::AC1018, &partial).is_none());
    }
    for version in [
        DxfVersion::AC1015,
        DxfVersion::AC1021,
        DxfVersion::AC1024,
        DxfVersion::AC1027,
        DxfVersion::AC1032,
    ] {
        assert!(read_edge(version, &ellipse()).is_none(), "{version:?}");
    }
    let mut nested = ellipse();
    nested.action_type = 47;
    nested.subcurve_kind = AssocSubcurveKind::None;
    nested
        .curve
        .splice(0..0, [AssocCurveValue::Int(1), AssocCurveValue::Int(17)]);
    assert!(read_edge(DxfVersion::AC1018, &nested).is_none());
}

#[test]
fn a_legacy_implicit_ellipse_is_not_promoted_as_an_unverified_layout() {
    for version in [
        DxfVersion::AC1021,
        DxfVersion::AC1024,
        DxfVersion::AC1027,
        DxfVersion::AC1032,
    ] {
        let mut document = CadDocument::new();
        document.version = version;
        let handle = document.allocate_handle();
        document.objects.insert(
            handle,
            ObjectType::Associative(AssociativeObject {
                handle,
                owner: document.header.named_objects_dict_handle,
                dxf_name: "ACDBASSOCEDGEACTIONPARAM".into(),
                cpp_class_name: "AcDbAssocEdgeActionParam".into(),
                data: AssociativeData::EdgeActionParam(ellipse()),
                source_version: Some(DxfVersion::AC1018),
                ..Default::default()
            }),
        );
        assert!(
            DwgWriter::write_to_vec(&document).is_err(),
            "{version:?}: keep refusing unverified promotion"
        );
    }
}

#[test]
fn an_implicit_legacy_ellipse_is_not_promoted_to_modern_dxf() {
    use acadrust::DxfWriter;
    for version in [
        DxfVersion::AC1021,
        DxfVersion::AC1024,
        DxfVersion::AC1027,
        DxfVersion::AC1032,
    ] {
        let mut doc = CadDocument::new();
        doc.version = DxfVersion::AC1018;
        let handle = doc.allocate_handle();
        doc.objects.insert(
            handle,
            ObjectType::Associative(AssociativeObject {
                handle,
                owner: doc.header.named_objects_dict_handle,
                dxf_name: "ACDBASSOCEDGEACTIONPARAM".into(),
                cpp_class_name: "AcDbAssocEdgeActionParam".into(),
                source_version: Some(DxfVersion::AC1018),
                data: AssociativeData::EdgeActionParam(ellipse()),
                ..Default::default()
            }),
        );
        assert!(
            DxfWriter::new(&doc)
                .with_version(version)
                .write_to_vec()
                .is_err(),
            "{version:?}: modern DXF layout is not validated"
        );
    }
}

#[test]
fn a_read_four_scalar_ellipse_with_more_after_it_is_refused() {
    // Four scalars are the native form only as the whole curve.
    let mut edge = ellipse();
    edge.curve.push(AssocCurveValue::Bool(true));
    let mut document = CadDocument::new();
    document.version = DxfVersion::AC1018;
    let handle = document.allocate_handle();
    document.objects.insert(
        handle,
        ObjectType::Associative(AssociativeObject {
            handle,
            owner: document.header.named_objects_dict_handle,
            dxf_name: "ACDBASSOCEDGEACTIONPARAM".into(),
            cpp_class_name: "AcDbAssocEdgeActionParam".into(),
            data: AssociativeData::EdgeActionParam(edge),
            source_version: Some(DxfVersion::AC1018),
            ..Default::default()
        }),
    );
    assert!(DwgWriter::write_to_vec(&document).is_err());
}
