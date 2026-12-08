use crate::editor::panel::EditorPanel;
use debug_ignore::DebugIgnore;
use gpui_kit::base::dock::DockPlacement;
use gpui_kit::component::dock::{DockArea, DockLayout, DockSkin, panel_handle};
use gpui_kit::*;
use prehnite_data::manager::PrehniteManagedEntity;
use prehnite_data::{Document, DocumentId};
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Debug)]
pub struct Dock {
    pub(crate) dock_area: Entity<DockArea>,
    pub(crate) _dock_skin: DebugIgnore<Rc<DockSkin>>,
    pub(crate) _panel: HashMap<DocumentId, Entity<EditorPanel>>,
    pub(crate) _task: Vec<Task<Result<()>>>,
}

impl Dock {
    pub fn new(window: &mut Window, cx: &mut App) -> Entity<Dock> {
        let (dock_area, dock_skin) = DockSkin::dock_area("editor-dock", Some(1), window, cx);
        let layout = DockLayout::tabs();
        dock_area.update(cx, |area, cx| {
            area.set_center(layout, window, cx);
            cx.notify();
        });

        cx.new(move |_| Self {
            dock_area,
            _dock_skin: dock_skin.into(),
            _panel: HashMap::new(),
            _task: vec![],
        })
    }

    pub fn open_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        document: PrehniteManagedEntity<Document>,
    ) {
        let id = document.read(cx).document_id;
        let panel = EditorPanel::new(window, cx, document);
        self._panel.insert(id, panel.clone());
        self.dock_area.update(cx, |area, cx| {
            area.add_panel_view(panel_handle(panel), DockPlacement::Center, None, window, cx);
            cx.notify();
        });
    }
}

impl Render for Dock {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("editor-dock")
            .child(self.dock_area.clone())
            .size_full()
    }
}
