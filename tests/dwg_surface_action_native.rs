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
            let pairs: Vec<_> = lines.chunks_exact(2).map(|p| (p[0], p[1])).collect();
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
