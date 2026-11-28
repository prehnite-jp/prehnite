use gpui_kit::App;
use std::error::Error;
use std::sync::OnceLock;

pub mod constant;
pub mod env;
pub mod path;
pub mod time;
pub mod util;

pub static TOKIO_RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

pub use path::init_paths;

pub fn init_tokio() {
    TOKIO_RUNTIME
        .set(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .unwrap(),
        )
        .ok();
}

pub fn init_shared(_cx: &mut App) -> Result<(), Box<dyn Error + Send + Sync>> {
    Ok(())
}
