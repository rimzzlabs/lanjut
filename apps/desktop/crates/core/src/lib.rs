//! The document logic of the Lanjut desktop app: the model, the files, the
//! interchange, the page layout, and the exports. It has no window code.

pub mod backup;
pub mod colors;
mod dates;
pub mod edit;
pub mod export_text;
pub mod interchange;
pub mod interchange_check;
pub mod labels;
pub mod links;
pub mod markdown;
pub mod model;
pub mod registry;
pub mod rich;
pub mod session;
pub mod store;
mod text;
pub mod view;
