//! A block's lights and surfaces read back from DXF as what they are, as
//! the ENTITIES section reads them, not as unknown custom entities.

use acadrust::entities::{Light, Surface, SurfaceKind};
use acadrust::tables::BlockRecord;
use acadrust::types::Vector3;
use acadrust::{CadDocument, DxfReader, DxfVersion, DxfWriter, EntityType};

#[test]
fn a_block_s_light_and_surface_are_read_back_from_dxf() {
    let mut doc = CadDocument::with_version(DxfVersion::AC1024);
    let mut block = BlockRecord::new("Lamp");
    block.handle = doc.allocate_handle();
    block.block_entity_handle = doc.allocate_handle();
    block.block_end_handle = doc.allocate_handle();
    let owner = block.handle;
    doc.block_records.add(block).unwrap();
    // An entity goes into the block its owner names.
    let mut light = Light::new();
    light.name = "Bulb".to_owned();
    light.position = Vector3::new(3.0, 4.0, 5.0);
    light.common.owner_handle = owner;
    doc.add_entity(EntityType::Light(Box::new(light))).unwrap();
    let mut surface = Surface::new(SurfaceKind::Plane);
    surface.common.owner_handle = owner;
    doc.add_entity(EntityType::Surface(Box::new(surface)))
        .unwrap();
    let kinds_in = |d: &CadDocument| -> usize { d.entities_in_block("Lamp").count() };
    assert_eq!(kinds_in(&doc), 2, "both in the block before");
    let bytes = DxfWriter::new(&doc).write_to_vec().unwrap();
    let back = DxfReader::from_reader(std::io::Cursor::new(bytes))
        .unwrap()
        .read()
        .unwrap();
    let kinds: Vec<&str> = back
        .entities_in_block("Lamp")
        .map(|e| match e {
            EntityType::Light(l) => {
                assert_eq!(l.name, "Bulb");
                assert_eq!(l.position, Vector3::new(3.0, 4.0, 5.0));
                "light"
            }
            EntityType::Surface(s) => {
                assert_eq!(s.kind, SurfaceKind::Plane);
                "surface"
            }
            _ => "other",
        })
        .collect();
    assert_eq!(kinds, ["light", "surface"]);
}
