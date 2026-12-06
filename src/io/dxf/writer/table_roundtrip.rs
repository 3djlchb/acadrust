//! Modern table instance formats projected into the legacy cells an
//! ACAD_TABLE record writes in DXF (ArqStudioCAD, verified by native
//! ProgeCAD reopening).
//!
//! Since the upstream merge of 2026-12-06 the original modern table is kept
//! by upstream's own round-trip content (`objects::table_entity_roundtrip`:
//! `ACAD_XREC_ROUNDTRIP` → `ACAD_ROUNDTRIP_2008_TABLE_ENTITY` → TABLECONTENT),
//! written from the table before it is projected. What stays ours is the
//! projection itself: asserted margins, row-type text heights and shared
//! borders written into the legacy cells, so readers that only see those
//! show the table as its modern format does. A table whose extension
//! dictionary already holds a round-trip record (a vendor's, or one read
//! from the file) is left as it is.
use crate::entities::EntityType;
use crate::objects::ObjectType;
use crate::types::{DxfVersion, Handle};
use crate::CadDocument;
use std::borrow::Cow;

/// The tables to project, decided before any round-trip content is added:
/// those with a modern base or row style and no round-trip record of their
/// own yet.
pub(super) fn tables_to_project(document: &CadDocument, version: DxfVersion) -> Vec<Handle> {
    if version < DxfVersion::AC1024 {
        return Vec::new();
    }
    document
        .entities()
        .filter_map(|entity| {
            let EntityType::Table(table) = entity else {
                return None;
            };
            if table.base_style.is_none() && table.rows.iter().all(|row| row.style.is_none()) {
                return None;
            }
            if let Some(dictionary) = document.extension_dictionary_handle(table.common.handle) {
                let Some(ObjectType::Dictionary(value)) = document.objects.get(&dictionary) else {
                    return None;
                };
                // Preserve foreign or pre-existing round-trip records verbatim.
                if value.owner != table.common.handle || value.get("ACAD_XREC_ROUNDTRIP").is_some()
                {
                    return None;
                }
            }
            Some(table.common.handle)
        })
        .collect()
}

/// Projects the modern formats of `tables` into their legacy cells, after
/// upstream has kept the original in its round-trip content.
pub(super) fn project(document: &mut Cow<'_, CadDocument>, tables: &[Handle]) {
    if tables.is_empty() {
        return;
    }
    let doc = document.to_mut();
    for &handle in tables {
        // The round-trip record upstream added answers to its dictionary,
        // as AutoCAD writes it (checked by ProgeCAD's reopening).
        if let Some(dictionary) = doc.extension_dictionary_handle(handle) {
            let record = match doc.objects.get(&dictionary) {
                Some(ObjectType::Dictionary(value)) => value.get("ACAD_XREC_ROUNDTRIP"),
                _ => None,
            };
            if let Some(Some(ObjectType::XRecord(record))) = record.map(|r| doc.objects.get_mut(&r)) {
                if record.reactors.is_empty() {
                    record.reactors = vec![dictionary];
                }
            }
        }
        if let Some(EntityType::Table(table)) = doc.get_entity_mut(handle) {
            super::section_writer::project_modern_table_cells(table);
        }
    }
}
