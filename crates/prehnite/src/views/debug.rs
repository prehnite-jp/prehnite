use crate::views::main_window_view::MainWindowView;
use crate::views::new_item_window_view::NewItemWindowView;
use gpui_kit::component::button::Button;
use gpui_kit::*;
use rust_i18n::t;
use tracing_unwrap::ResultExt;

pub struct DebugView;

impl DebugView {
    pub fn new(_window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self)
    }
}

impl Render for DebugView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                Button::new("open-main")
                    .label(t!("window.main"))
                    .on_click(|_, _, cx| {
                        cx.open_window(WindowOptions::default(), MainWindowView::new)
                            .expect_or_log("failed to open main window");
                    }),
            )
            .child(
                Button::new("open-new-item")
                    .label(t!("window.new-item"))
                    .on_click(|_, _, cx| {
                        cx.open_window(WindowOptions::default(), NewItemWindowView::new)
                            .expect_or_log("failed to open new item window");
                    }),
            )
    }
}
