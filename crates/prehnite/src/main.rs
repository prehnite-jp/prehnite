#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
pub mod assets;
pub mod editor;
pub mod i18n;
pub mod initializers;
pub mod main_window;
pub mod settings;

use crate::main_window::MainWindowView;
use gpui_kit::assets::AllAssets;
use gpui_kit::*;
use prehnite_initializer::{Init, PreInit};
use tracing_unwrap::ResultExt;

rust_i18n::i18n!("locales", fallback = "en");

fn main() {
    PreInit::execute();
    application().with_assets(AllAssets).run(|cx| {
        Init::execute(cx);
        open_window(WindowOptions::default(), cx, MainWindowView::new)
            .expect_or_log("Failed to open window");
    });
}
