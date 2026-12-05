use crate::editor::EditorView;
use crate::main_window::actions::{CloseProject, NewProject, OpenProject};
use gpui_kit::component::menu::AppMenuBar;
use gpui_kit::component::separator::Separator;
use gpui_kit::*;
use prehnite_data::manager::{DataManagerStore, DataManagerStoreState};

mod actions;
mod menubar;

pub struct MainWindowView {
    is_opened: DataManagerStoreState,
    app_menu_bar: Entity<AppMenuBar>,
    editor: Entity<EditorView>,
    _subscription: Vec<Subscription>,
}

impl MainWindowView {
    pub fn new(window: &mut Window, cx: &mut App) -> Entity<Self> {
        #[cfg(debug_assertions)]
        window.set_window_title(&format!("Prehnite v{}", env!("CARGO_PKG_VERSION")));
        #[cfg(not(debug_assertions))]
        window.set_window_title("Prehnite");

        let app_menu_bar = AppMenuBar::new(cx);
        let is_opened = DataManagerStore::is_opened(cx);
        let mut subscription = vec![];
        let app_menu_bar2 = app_menu_bar.clone();
        subscription.push(cx.observe(&is_opened, move |_, cx| {
            app_menu_bar2.update(cx, |v, cx| {
                v.reload(cx);
            })
        }));
        let editor = EditorView::new(cx);

        cx.new(|_| Self {
            is_opened,
            app_menu_bar,
            editor,
            _subscription: subscription,
        })
    }
}

impl Render for MainWindowView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .on_action(NewProject::handle)
            .on_action(OpenProject::handle)
            .on_action(CloseProject::handle)
            .child(self.app_menu_bar.clone())
            .child(Separator::horizontal())
            .child(self.editor.clone())
    }
}
