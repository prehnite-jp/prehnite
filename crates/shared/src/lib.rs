use gpui_kit::App;
use std::error::Error;
use std::sync::OnceLock;

pub mod constant;
pub mod env;
pub mod path;
pub mod time;
pub mod util;

pub use path::init_paths;

pub fn init_shared(_cx: &mut App) -> Result<(), Box<dyn Error + Send + Sync>> {
    Ok(())
}
