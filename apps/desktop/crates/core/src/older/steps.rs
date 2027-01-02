//! Brings a document of the older Lanjut to the schema of this app. It mirrors
//! `packages/resume/src/migrations-v11-v26.ts`, `migrations-v26-v27.ts`, and
//! `migrations-v27-v28.ts`. The first desktop version wrote schema 23, so the
//! steps before that are not here.
//!
//! As on the web, a step leaves a part that has another shape as it is.

use serde_json::{Map, Value, json};

use crate::links::{LEGACY_KEYS, move_legacy_links};
use crate::model::{Header, SCHEMA_VERSION};
use crate::store::Problem;

/// The schema of the first desktop version.
pub const OLDEST: u64 = 23;

/// The document at the schema of this app.
pub fn climb(mut doc: Value) -> Result<Value, Problem> {
    let Some(version) = doc.get("schemaVersion").and_then(Value::as_u64) else {
        return Err(Problem::Unreadable("no schemaVersion".into()));
    };
    if version > SCHEMA_VERSION {
        return Err(Problem::Newer(version));
    }
    if version < OLDEST {
        return Err(Problem::Older(version));
    }
    if version < 24 {
        add_company_context(&mut doc);
    }
    // The steps to 25, 26, and 27 only add parts that a document can leave out.
    if version < 28 {
        move_links(&mut doc);
    }
    doc["schemaVersion"] = SCHEMA_VERSION.into();
    Ok(doc)
}

/// 23 to 24: a job has a text about its company.
fn add_company_context(doc: &mut Value) {
    let sections = doc.get_mut("sections").and_then(Value::as_array_mut);
    for section in sections.into_iter().flatten() {
        let kind = section.get("type").and_then(Value::as_str);
        if !matches!(kind, Some("experience" | "internship")) {
            continue;
        }
        let entries = section.get_mut("entries").and_then(Value::as_array_mut);
        for entry in entries.into_iter().flatten() {
            if let Some(fields) = entry.get_mut("fields").and_then(Value::as_object_mut) {
                fields
                    .entry("companyContext")
                    .or_insert_with(|| json!({ "kind": "plain", "value": "" }));
            }
        }
    }
}

/// 27 to 28: the three address fields become the list of links, and their
/// labels follow them.
fn move_links(doc: &mut Value) {
    let Some(header) = doc
        .get("header")
        .filter(|header| header["fields"].is_object())
    else {
        return;
    };
    let Ok(mut header) = serde_json::from_value::<Header>(header.clone()) else {
        return;
    };
    let is_old = LEGACY_KEYS
        .iter()
        .any(|key| header.fields.0.contains_key(*key));
    if !is_old {
        return;
    }
    let ids = move_legacy_links(&mut header);
    if let Ok(header) = serde_json::to_value(header) {
        doc["header"] = header;
    }
    if let Some(labels) = doc.get_mut("contactLabels").and_then(Value::as_object_mut) {
        move_labels(labels, &ids);
    }
}

fn move_labels(labels: &mut Map<String, Value>, ids: &[(&str, String)]) {
    for key in LEGACY_KEYS {
        let Some(label) = labels.shift_remove(key) else {
            continue;
        };
        if let Some((_, id)) = ids.iter().find(|(old, _)| *old == key) {
            labels.insert(id.clone(), label);
        }
    }
}
