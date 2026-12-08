use crate::editor::actions::{NewDocument, SaveDocument};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::toolbar::{Toolbar, ToolbarGroup};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Window};

pub struct PrehniteToolbar;

impl Render for PrehniteToolbar {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Toolbar::new("prehnite-toolbar")
            .child(
                ToolbarGroup::new("document")
                    .child(
                        Button::new("new-document")
                            .child(IconName::FilePlusCorner)
                            .on_click(|_, window, cx| {
                                window.dispatch_action(Box::new(NewDocument), cx);
                            }),
                    )
                    .child(
                        Button::new("save")
                            .child(IconName::Save)
                            .on_click(|_, window, cx| {
                                window.dispatch_action(Box::new(SaveDocument), cx);
                            }),
                    ),
            )
            .child(
                ToolbarGroup::new("redo-undo")
                    .child(Button::new("undo").child(IconName::Undo))
                    .child(Button::new("redo").child(IconName::Redo)),
            )
    }
}
