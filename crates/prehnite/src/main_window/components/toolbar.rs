use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::toolbar::Toolbar;
use gpui_kit::{Context, IntoElement, ParentElement, Render, Window};

pub struct PrehniteToolbar;

impl Render for PrehniteToolbar {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Toolbar::new("prehnite-toolbar")
            .child(Button::new("new-document").child(IconName::FilePlusCorner))
            .child(Button::new("undo").child(IconName::Undo))
            .child(Button::new("redo").child(IconName::Redo))
    }
}
