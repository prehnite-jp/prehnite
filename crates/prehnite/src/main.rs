pub mod initializers;
pub mod main_window;
pub mod editor;
pub mod settings;

use crate::main_window::MainWindowView;
use gpui_kit::*;
use prehnite_initializer::{Init, PreInit};
use tracing_unwrap::ResultExt;

rust_i18n::i18n!("locales", fallback = "en");

fn main() {
    PreInit::execute();
    application().with_assets(assets::AllAssets).run(|cx| {
        Init::execute(cx);
        open_window(WindowOptions::default(), cx, MainWindowView::new)
            .expect_or_log("Failed to open window");
    });
}
