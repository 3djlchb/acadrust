//! An LWPOLYLINE's widths in DXF, as the DWG writer encodes them: group 43
//! for a nonzero constant width, groups 40/41 at every vertex only when some
//! vertex has a width of its own. The DXF reference says 43 is not used when
//! 40/41 are given, so writing zero vertex widths beside a constant width
//! made readers that follow it (ProgeCAD among them) lose the width.

use std::io::Cursor;

use acadrust::entities::lwpolyline::{LwPolyline, LwVertex};
use acadrust::types::Vector2;
use acadrust::{CadDocument, DxfReader, DxfWriter, EntityType};

fn square(constant_width: f64, widths: &[(f64, f64)]) -> CadDocument {
    let mut doc = CadDocument::new();
    let mut lw = LwPolyline::new();
    lw.is_closed = true;
    lw.constant_width = constant_width;
    let corners = [(10.0, 0.0), (12.0, 0.0), (12.0, 2.0), (10.0, 2.0)];
    lw.vertices = corners
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| {
            let mut v = LwVertex::new(Vector2::new(x, y));
            if let Some(&(start, end)) = widths.get(i) {
                v.start_width = start;
                v.end_width = end;
            }
            v
        })
        .collect();
    doc.add_entity(EntityType::LwPolyline(lw)).unwrap();
    doc
}

/// The group codes and values of the drawing's one LWPOLYLINE.
fn lwpolyline_groups(doc: &CadDocument) -> Vec<(i32, String)> {
    let text = String::from_utf8(DxfWriter::new(doc).write_to_vec().unwrap()).unwrap();
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let pairs: Vec<(i32, String)> = lines
        .chunks(2)
        .filter(|p| p.len() == 2)
        .map(|p| (p[0].parse().unwrap_or(-1), p[1].to_owned()))
        .collect();
    let start = pairs
        .iter()
        .position(|(c, v)| *c == 0 && v == "LWPOLYLINE")
        .expect("an LWPOLYLINE");
    let end = pairs[start + 1..]
        .iter()
        .position(|(c, _)| *c == 0)
        .map_or(pairs.len(), |i| start + 1 + i);
    pairs[start..end].to_vec()
}

fn values(groups: &[(i32, String)], code: i32) -> Vec<f64> {
    groups
        .iter()
        .filter(|(c, _)| *c == code)
        .map(|(_, v)| v.parse().unwrap())
        .collect()
}

fn read_back(doc: &CadDocument) -> LwPolyline {
    let bytes = DxfWriter::new(doc).write_to_vec().unwrap();
    let back = DxfReader::from_reader(Cursor::new(bytes))
        .unwrap()
        .read()
        .unwrap();
    let found = back.entities().find_map(|e| match e {
        EntityType::LwPolyline(lw) => Some(lw.clone()),
        _ => None,
    });
    found.expect("the LWPOLYLINE read back")
}

#[test]
fn a_constant_width_is_written_as_43_alone() {
    let doc = square(0.25, &[]);
    let groups = lwpolyline_groups(&doc);
    assert_eq!(values(&groups, 43), vec![0.25]);
    assert!(
        values(&groups, 40).is_empty() && values(&groups, 41).is_empty(),
        "no vertex widths beside a constant width: {groups:?}"
    );
    let lw = read_back(&doc);
    assert_eq!(lw.constant_width, 0.25);
    assert!(lw
        .vertices
        .iter()
        .all(|v| v.start_width == 0.0 && v.end_width == 0.0));
}

#[test]
fn vertex_widths_are_written_at_every_vertex() {
    let widths = [(0.1, 0.2), (0.3, 0.4), (0.0, 0.0), (0.5, 0.5)];
    let doc = square(0.0, &widths);
    let groups = lwpolyline_groups(&doc);
    assert!(values(&groups, 43).is_empty());
    assert_eq!(values(&groups, 40), vec![0.1, 0.3, 0.0, 0.5]);
    assert_eq!(values(&groups, 41), vec![0.2, 0.4, 0.0, 0.5]);
    let lw = read_back(&doc);
    let back: Vec<(f64, f64)> = lw
        .vertices
        .iter()
        .map(|v| (v.start_width, v.end_width))
        .collect();
    assert_eq!(back, widths);
}

#[test]
fn no_width_writes_no_width_groups() {
    let groups = lwpolyline_groups(&square(0.0, &[]));
    for code in [40, 41, 43] {
        assert!(values(&groups, code).is_empty(), "group {code}: {groups:?}");
    }
}
