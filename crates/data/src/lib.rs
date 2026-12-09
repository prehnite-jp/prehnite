pub mod data_options;
mod database;
pub mod error;
pub mod manager;
pub mod models;
pub mod repos;
mod tantivy;
mod util;
pub use data_options::*;
pub use database::database_id::*;
pub use database::schema::metadata::set_default_tokenizer;
pub use error::*;
pub use models::*;
pub use repos::*;
pub use tantivy::tokenizer::*;

#[cfg(not(feature = "gpui"))]
pub type TString = String;
#[cfg(feature = "gpui")]
pub type TString = gpui_kit::SharedString;

#[cfg(feature = "gpui")]
pub mod actions {
    pub use crate::manager::_gpui_impl::{CloseProject, NewProject, OpenProject};
}
