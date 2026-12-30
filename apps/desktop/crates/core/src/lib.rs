//! The document logic of the Lanjut desktop app: the model, the files, the
//! interchange, the page layout, and the exports. It has no window code.

pub mod addresses;
pub mod application;
pub mod backup;
pub mod backup_plan;
pub mod backup_write;
pub mod colors;
pub mod dates;
pub mod docx;
pub mod edit;
pub mod export_text;
pub mod fonts;
pub mod icons;
pub mod import;
pub mod interchange;
pub mod interchange_check;
pub mod job_match;
pub mod labels;
pub mod layout;
pub mod links;
pub mod markdown;
pub mod model;
mod paragraph;
pub mod pdf;
pub mod photo;
pub mod presets;
pub mod profiles;
pub mod raster;
pub mod readiness;
pub mod registry;
pub mod rich;
pub mod rich_edit;
#[cfg(test)]
mod rich_fuzz;
mod rich_lists;
mod rich_paste;
mod rich_typing;
pub mod scene;
pub mod search;
pub mod sections;
pub mod session;
pub mod store;
pub mod styling;
pub mod templates;
pub mod text;
pub mod view;
pub mod yaml;
