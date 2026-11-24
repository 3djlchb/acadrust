//! The DWG AppInfo section (R2004+): read into `CadDocument::app_info`,
//! written back from it, AcadRust's own when it holds none.

use std::io::Cursor;

use acadrust::{AppInfo, CadDocument, DwgReader, DwgWriter, DxfVersion};

fn round_trip(doc: &CadDocument) -> CadDocument {
    let bytes = DwgWriter::write_to_vec(doc).unwrap();
    DwgReader::from_stream(Cursor::new(bytes)).read().unwrap()
}

#[test]
fn a_document_s_app_info_is_written_and_read_back_in_every_version_that_has_it() {
    let info = AppInfo {
        name: "AppInfoDataList".to_owned(),
        version: "1.2.3".to_owned(),
        comment: "Saved by a test".to_owned(),
        product: "<ProductInformation name=\"Tester\" build_version=\"1.2.3\"/>".to_owned(),
    };
    for version in [DxfVersion::AC1018, DxfVersion::AC1021, DxfVersion::AC1032] {
        let mut doc = CadDocument::with_version(version);
        doc.app_info = Some(info.clone());
        let back = round_trip(&doc);
        assert_eq!(back.app_info.as_ref(), Some(&info), "{version:?}");
        assert_eq!(
            back.app_info.unwrap().product_attribute("name").as_deref(),
            Some("Tester")
        );
    }
}

#[test]
fn without_one_acadrust_names_itself_and_before_r2004_there_is_none() {
    let back = round_trip(&CadDocument::with_version(DxfVersion::AC1032));
    let info = back.app_info.expect("AcadRust's own");
    assert_eq!(info.product_attribute("name").as_deref(), Some("acadrust"));
    let old = round_trip(&CadDocument::with_version(DxfVersion::AC1015));
    assert_eq!(old.app_info, None, "R2000 has no AppInfo section");
}

#[test]
fn product_attributes_are_read_as_autocad_and_the_oda_write_them() {
    let info = |product: &str| AppInfo {
        product: product.to_owned(),
        ..AppInfo::default()
    };
    // AutoCAD: a space before `=`, the quotes escaped, the whole quoted.
    let autocad =
        info("\"<ProductInformation name =\\\"AutoCAD\\\" build_version=\\\"R.47.0.0\\\"/>\"");
    assert_eq!(
        autocad.product_attribute("name").as_deref(),
        Some("AutoCAD")
    );
    assert_eq!(
        autocad.product_attribute("build_version").as_deref(),
        Some("R.47.0.0")
    );
    // The ODA: plain quotes, a space on either side.
    let oda =
        info("<ProductInformation name =\"Teigha®\" CompanyName = \"Open Design Alliance\"/>");
    assert_eq!(oda.product_attribute("name").as_deref(), Some("Teigha®"));
    assert_eq!(
        oda.product_attribute("CompanyName").as_deref(),
        Some("Open Design Alliance")
    );
    // A longer attribute ending in the key is not it; a missing one is none.
    let longer = info("<ProductInformation install_id_name=\"x\" name=\"y\"/>");
    assert_eq!(longer.product_attribute("name").as_deref(), Some("y"));
    assert_eq!(longer.product_attribute("registry_version"), None);
}
