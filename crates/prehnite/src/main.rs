mod font;
mod logger;

use crate::font::init_font;
use crate::logger::init_logger;
use gpui_kit::*;
use prehnite_data::init_prehnite_data;
use prehnite_shared::{init_paths, init_shared, init_tokio};
use tracing_unwrap::ResultExt;

rust_i18n::i18n!("locales", fallback = "en");
fn init_i18n() {
    use gpui_kit::component as gpui_component;
    rust_i18n::extend!(gpui_component);
}

fn main() {
    init_tokio();
    init_paths().expect_or_log("failed to create dirs.");
    init_logger().expect_or_log("failed to initialize logger.");
    application().run(|cx| {
        init_i18n();
        init(cx);
        init_shared(cx).expect_or_log("Failed to initialize shared.");
        init_font(cx).expect_or_log("Failed to initialize font.");
        init_prehnite_data(cx);
        // ここにウインドウを記述する。
    });
}
