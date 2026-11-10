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
