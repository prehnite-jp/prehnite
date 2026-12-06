use gpui_kit::component::dock::{DockArea, DockLayout, DockSkin};
use gpui_kit::*;
use std::rc::Rc;

pub struct EditorDock {
    dock_area: Entity<DockArea>,
    _dock_skin: Rc<DockSkin>,
}

impl EditorDock {
    pub fn new(window: &mut Window, cx: &mut App) -> Entity<EditorDock> {
        let (dock_area, dock_skin) = DockSkin::dock_area("editor-dock", Some(1), window, cx);
        let layout = DockLayout::tabs();
        dock_area.update(cx, |area, cx| {
            area.set_center(layout, window, cx);
        });

        cx.new(move |_| Self {
            dock_area,
            _dock_skin: dock_skin,
        })
    }
}

impl Render for EditorDock {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("editor-dock")
            .child(self.dock_area.clone())
            .size_full()
    }
}
