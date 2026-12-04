use components::statusbar::PrehniteStatusbar;
use components::toolbar::PrehniteToolbar;
use gpui_kit::component::menu::AppMenuBar;
use gpui_kit::component::separator::Separator;
use gpui_kit::*;
use prehnite_data::manager::{DataManagerStore, DataManagerStoreState};

mod actions;
pub(crate) mod components;

pub struct MainWindowView {
    app_menu_bar: Entity<AppMenuBar>,
    toolbar: Entity<PrehniteToolbar>,
    statusbar: Entity<PrehniteStatusbar>,
    is_opened: DataManagerStoreState,
    _subscription: Vec<Subscription>,
}

impl MainWindowView {
    pub fn new(_window: &mut Window, cx: &mut App) -> Entity<Self> {
        let app_menu_bar = AppMenuBar::new(cx);
        let is_opened = DataManagerStore::is_opened(cx);
        let mut subscription = vec![];
        let app_menu_bar2 = app_menu_bar.clone();
        subscription.push(cx.observe(&is_opened, move |_, cx| {
            app_menu_bar2.update(cx, |v, cx| {
                v.reload(cx);
            })
        }));
        let toolbar = cx.new(|_| PrehniteToolbar);
        let statusbar = cx.new(|_| PrehniteStatusbar);
        cx.new(|_| Self {
            app_menu_bar,
            toolbar,
            statusbar,
            is_opened,
            _subscription: subscription,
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

impl Render for MainWindowView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(self.app_menu_bar.clone())
            .child(Separator::horizontal())
            .child(self.toolbar.clone())
            .child(self.main_pane(window, cx))
            .child(Separator::horizontal())
            .child(self.statusbar.clone())
    }
}
