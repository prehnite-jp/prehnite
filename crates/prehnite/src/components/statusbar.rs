use gpui_kit::component::status_bar::StatusBar;
use gpui_kit::{Context, IntoElement, Render, Window};

pub struct PrehniteStatusbar;

impl Render for PrehniteStatusbar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        StatusBar::new()
    }
}
