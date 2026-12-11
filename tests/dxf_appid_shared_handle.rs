//! An application id whose handle another record of the file also has
//! takes a fresh handle on reading; the other record keeps its own, and
//! of two application ids with one handle the first keeps it.

use std::collections::HashSet;
use std::io::Cursor;

use acadrust::DxfReader;

fn drawing() -> String {
    let appid = |handle: &str, name: &str| {
        format!(
            "0\nAPPID\n5\n{handle}\n100\nAcDbSymbolTableRecord\n100\nAcDbRegAppTableRecord\n2\n{name}\n70\n0\n"
        )
    };
    let mut text = String::new();
    text += "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$HANDSEED\n5\nFFFF\n0\nENDSEC\n";
    text += "0\nSECTION\n2\nTABLES\n";
    text += "0\nTABLE\n2\nLAYER\n5\n2\n70\n1\n";
    text += "0\nLAYER\n5\n30\n100\nAcDbSymbolTableRecord\n100\nAcDbLayerTableRecord\n2\nWalls\n70\n0\n62\n7\n6\nCONTINUOUS\n";
    text += "0\nENDTAB\n";
    text += "0\nTABLE\n2\nAPPID\n5\n9\n70\n4\n";
    text += &appid("40", "FIRST");
    text += &appid("50", "ON_THE_LINE");
    text += &appid("40", "ON_FIRST");
    text += &appid("41", "ALONE");
    text += "0\nENDTAB\n0\nENDSEC\n";
    text += "0\nSECTION\n2\nENTITIES\n";
    for handle in ["50", "51", "52"] {
        text += &format!(
            "0\nLINE\n5\n{handle}\n100\nAcDbEntity\n8\nWalls\n100\nAcDbLine\n10\n0\n20\n0\n30\n0\n11\n1\n21\n1\n31\n0\n"
        );
    }
    text += "0\nENDSEC\n0\nEOF\n";
    text
}

#[test]
fn an_application_id_sharing_a_handle_takes_a_fresh_one() {
    let document = DxfReader::from_reader(Cursor::new(drawing().into_bytes()))
        .unwrap()
        .read()
        .unwrap();
    let handle = |name: &str| document.app_ids.get(name).unwrap().handle.value();

    let entities: HashSet<u64> = document
        .entities()
        .map(|e| e.common().handle.value())
        .collect();
    assert!(
        [0x50, 0x51, 0x52].iter().all(|h| entities.contains(h)),
        "the lines keep their handles: {entities:?}"
    );
    assert_eq!(handle("FIRST"), 0x40, "the first of two keeps its handle");
    assert_eq!(
        handle("ALONE"),
        0x41,
        "an id no other record shares keeps it"
    );
    assert_ne!(
        handle("ON_THE_LINE"),
        0x50,
        "an entity's handle is the entity's"
    );
    assert_ne!(handle("ON_FIRST"), 0x40, "the second of two takes another");

    let ids: Vec<u64> = document.app_ids.iter().map(|a| a.handle.value()).collect();
    let unique: HashSet<u64> = ids.iter().copied().collect();
    assert_eq!(
        unique.len(),
        ids.len(),
        "application id handles unique: {ids:?}"
    );
    assert!(
        ids.iter().all(|h| !entities.contains(h)),
        "no application id on an entity's handle: {ids:?}"
    );
    let layer = document.layers.get("Walls").unwrap().handle.value();
    assert!(
        !ids.contains(&layer),
        "none on the layer's handle {layer:#x}"
    );
}
