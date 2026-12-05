mod statusbar;
mod toolbar;

use crate::editor::statusbar::PrehniteStatusbar;
use crate::editor::toolbar::PrehniteToolbar;
use gpui_kit::component::separator::Separator;
use gpui_kit::*;
use prehnite_data::manager::{DataManagerStore, DataManagerStoreState};

#[derive(Debug)]
pub struct EditorView {
    toolbar: Entity<PrehniteToolbar>,
    statusbar: Entity<PrehniteStatusbar>,
    is_opened: DataManagerStoreState,
}

impl EditorView {
    pub fn new(cx: &mut App) -> Entity<Self> {
        let toolbar = cx.new(|_| PrehniteToolbar);
        let statusbar = cx.new(|_| PrehniteStatusbar);
        let is_opened = DataManagerStore::is_opened(cx);
        cx.new(|_| Self {
            toolbar,
            statusbar,
            is_opened,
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
        div().id("not-opened")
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
            .child(self.toolbar.clone())
            .child(self.main_pane(window, cx))
            .child(Separator::horizontal())
            .child(self.statusbar.clone())
    }
}
