use crate::actions;
use crate::components::app_menu::AppMenu;
use gpui_kit::App;
use prehnite_data::init_prehnite_data;
use prehnite_shared::{init_paths, init_shared};
use tracing_unwrap::ResultExt;

mod font;
mod i18n;
mod logger;

pub(super) fn pre_init() {
    init_paths().expect_or_log("failed to create dirs.");
    logger::init().expect_or_log("failed to initialize logger.");
}

pub(super) fn init(cx: &mut App) {
    gpui_tokio_bridge::init(cx);
    init_shared(cx).expect_or_log("Failed to initialize shared.");
    init_prehnite_data(cx);
    i18n::init();
    gpui_kit::init(cx);
    font::init(cx).expect_or_log("Failed to initialize font.");
    actions::init(cx);
    AppMenu::init(cx);
}
