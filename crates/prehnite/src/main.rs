pub mod actions;
pub mod components;
mod initializers;
pub mod views;

use crate::initializers::pre_init;
use crate::views::main_window_view::MainWindowView;
use gpui_kit::*;
use tracing_unwrap::ResultExt;

rust_i18n::i18n!("locales", fallback = "en");

fn main() {
    pre_init();
    application().run(|cx| {
        initializers::init(cx);
        open_window(WindowOptions::default(), cx, MainWindowView::new)
            .expect_or_log("Failed to open window");
        #[cfg(debug_assertions)]
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    size: Size {
                        width: 250.0.into(),
                        height: 250.0.into(),
                    },
                    ..Bounds::default()
                })),
                ..WindowOptions::default()
            },
            cx,
            views::debug::DebugView::new,
        )
        .expect_or_log("Failed to open window");
    });
}
