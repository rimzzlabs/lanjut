//! The documents of the older Lanjut (up to 1.8), which kept them in the storage
//! of a web view. The first start brings them into the store, and the person
//! does nothing for it.
//!
//! - `webkit` reads one value of WebKit, for Linux and macOS.
//! - `steps` brings a document to the schema of this app.
//! - `bring` merges the records into the store.
//! - `files` finds and copies the files on Linux and macOS. Another system needs
//!   only its own source of `Record`s.

mod bring;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod files;
pub mod steps;
pub mod webkit;

use std::collections::HashMap;

use serde_json::Value;

pub use bring::{Brought, is_done, is_first};

/// One record of the storage of the web view.
#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    /// The object store, such as `resumes`.
    pub store: String,
    pub key: String,
    /// The value, or its bytes when nobody can read them.
    pub value: Result<Value, Vec<u8>>,
}

/// What the source of a system found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub records: Vec<Record>,
    /// A part of the files cannot be read, so records can be missing.
    pub damaged: bool,
    /// The older app still has its files open, and can change them.
    pub open: bool,
}

/// The preferences of the older app, as its `localStorage` holds them.
pub type Preferences = HashMap<String, String>;
