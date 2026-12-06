use gpui_kit::base::dock::PanelEvent;
use gpui_kit::component::dock::{BasePanel, Panel};
use gpui_kit::*;
use prehnite_data::Document;
use prehnite_data::manager::PrehniteManagedEntity;

pub struct EditorPanel {
    item: PrehniteManagedEntity<Document>,
    focus_handle: FocusHandle,
}

impl EditorPanel {
    pub fn new(cx: &mut App, item: PrehniteManagedEntity<Document>) -> Entity<Self> {
        let focus_handle = cx.focus_handle();
        cx.new(|_| Self { item, focus_handle })
    }
}

impl BasePanel for EditorPanel {
    fn panel_name(&self) -> &'static str {
        "EditorPanel"
    }
}

impl EventEmitter<PanelEvent> for EditorPanel {}

impl Render for EditorPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().child(self.item.read(cx).content.clone()).size_full()
    }
}

impl Focusable for EditorPanel {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Panel for EditorPanel {
    fn title(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.item.read(cx).get_title()
    }
}
