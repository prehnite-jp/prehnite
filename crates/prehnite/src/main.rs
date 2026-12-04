mod initializers;
pub mod main_window;

use crate::initializers::pre_init;
use crate::main_window::MainWindowView;
use gpui_kit::*;
use tracing_unwrap::ResultExt;

rust_i18n::i18n!("locales", fallback = "en");

fn main() {
    pre_init();
    application().with_assets(assets::AllAssets).run(|cx| {
        initializers::init(cx);
        open_window(WindowOptions::default(), cx, MainWindowView::new)
            .expect_or_log("Failed to open window");
    });
}
