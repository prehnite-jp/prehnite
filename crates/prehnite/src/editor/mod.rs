mod toolbar;

use crate::editor::toolbar::PrehniteToolbar;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::button::Button;
use gpui_kit::component::empty::{
    EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle,
};
use gpui_kit::component::separator::Separator;
use gpui_kit::*;
use prehnite_data::actions::{NewProject, OpenProject};
use prehnite_data::manager::{DataManagerStore, DataManagerStoreState};
use rust_i18n::t;

#[derive(Debug)]
pub struct EditorView {
    toolbar: Entity<PrehniteToolbar>,
    is_opened: DataManagerStoreState,
}

impl EditorView {
    pub fn new(cx: &mut App) -> Entity<Self> {
        let toolbar = cx.new(|_| PrehniteToolbar);
        let is_opened = DataManagerStore::is_opened(cx);
        cx.new(|_| Self { toolbar, is_opened })
    }

    fn main_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        if *self.is_opened.read(cx) {
            self.data_manager_opened(window, cx)
        } else {
            self.data_manager_not_opened(window, cx)
        }
    }

    fn data_manager_not_opened(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id("not-opened")
            .child(
                component::empty::Empty::new()
                    .header(
                        EmptyHeader::new()
                            .media(
                                EmptyMedia::new()
                                    .with_variant(EmptyMediaVariant::Icon)
                                    .child(Icon::new(IconName::Folder)),
                            )
                            .title(EmptyTitle::new().child(t!("editor.not-opened")))
                            .description(
                                EmptyDescription::new().child(t!("editor.not-opened.description")),
                            ),
                    )
                    .content(
                        EmptyContent::new()
                            .flex_row()
                            .flex_wrap()
                            .justify_center()
                            .gap_2()
                            .child(
                                Button::new("new")
                                    .label(t!("editor.not-opened.new"))
                                    .on_click(|_, window, cx| {
                                        window.dispatch_action(Box::new(NewProject), cx)
                                    }),
                            )
                            .child(
                                Button::new("open")
                                    .label(t!("editor.not-opened.open"))
                                    .on_click(|_, window, cx| {
                                        window.dispatch_action(Box::new(OpenProject), cx)
                                    }),
                            ),
                    ),
            )
            .h_full()
    }

    fn data_manager_opened(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div().id("opened")
    }
}

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .child(self.toolbar.clone())
                    .child(Separator::horizontal())
                    .flex_auto(),
            )
            .child(self.main_pane(window, cx).flex_1())
            .h_full()
            .debug()
    }
}
