use gpui_kit::component::toolbar::Toolbar;
use gpui_kit::{Context, IntoElement, Render, Window};

pub struct PrehniteToolbar;

impl Render for PrehniteToolbar {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Toolbar::new("prehnite-toolbar")
    }
}
