pub mod actions;
mod dock;
mod panel;
mod toolbar;

use crate::editor::actions::NewDocument;
use crate::editor::dock::Dock;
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
use prehnite_data::manager::{DataManagerExt, DataManagerStore, DataManagerStoreState};
use rust_i18n::t;

#[derive(Debug)]
pub struct EditorView {
    pub(crate) toolbar: Entity<PrehniteToolbar>,
    pub(crate) dock: Entity<Dock>,
    pub(crate) is_opened: DataManagerStoreState,
    _subscription: Vec<Subscription>,
}

impl EditorView {
    pub fn new(window: &mut Window, cx: &mut App) -> Entity<Self> {
        let toolbar = cx.new(|_| PrehniteToolbar);
        let dock = Dock::new(window, cx);
        let is_opened = DataManagerStore::is_opened(cx);
        let _subscription = vec![{
            let dock = dock.clone();
            window.observe(&is_opened, cx, move |is_opened, window, cx| {
                if *is_opened.read(cx) {
                    dock.update(cx, |dock, cx| {
                        dock.dock_area.focus_handle(cx).focus(window, cx);
                    });
                }
            })
        }];
        cx.new(|_| Self {
            toolbar,
            dock,
            is_opened,
            _subscription,
        })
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
                                EmptyDescription::new().child(t!("editor.not-opened.desc")),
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
                    )
                    .size_full(),
            )
            .size_full()
    }

    fn data_manager_opened(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id("opened")
            .child(self.dock.clone())
            .size_full()
            .on_action(cx.listener(|editor, _: &NewDocument, window, cx| {
                if let Ok(manager) = cx.data_manager() {
                    let task = manager.documents().create(cx, None, None);
                    editor.dock.update(cx, |dock, cx| {
                        dock._task.push(cx.spawn_in(
                            window,
                            async move |dock, cx: &mut AsyncWindowContext| {
                                let document = task.await?;
                                dock.update_in(cx, |dock, window, cx| {
                                    dock.open_panel(window, cx, document);
                                    cx.notify();
                                })?;
                                Ok(())
                            },
                        ))
                    });
                }
            }))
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
                    .flex_shrink_1(),
            )
            .child(self.main_pane(window, cx).flex_1())
            .size_full()
    }
}
