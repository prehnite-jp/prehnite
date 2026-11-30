use gpui_kit::base::GlobalState;
use gpui_kit::{App, Menu, MenuItem, OwnedMenu};
use prehnite_data::manager::DataManagerStore;
use prehnite_shared_actions::app_menu;
use rust_i18n::t;

#[derive(Debug)]
pub struct AppMenu;

impl AppMenu {
    pub fn init(cx: &mut App) {
        GlobalState::global_mut(cx).set_app_menus(Self::menu_bar(false));
        let is_opened = DataManagerStore::is_opened(cx);
        cx.observe(&is_opened, move |x, cx| {
            let menu = Self::menu_bar(*x.read(cx));
            let g = GlobalState::global_mut(cx);
            g.set_app_menus(menu);
        })
        .detach();
    }

    fn menu_bar(is_data_manager_opened: bool) -> Vec<OwnedMenu> {
        vec![
            Menu::new(t!("app-menu.file"))
                .items(vec![
                    MenuItem::action(t!("app-menu.file.new"), app_menu::file::New),
                    MenuItem::action(t!("app-menu.file.open"), app_menu::file::Open),
                    MenuItem::action(t!("app-menu.file.close"), app_menu::file::Close)
                        .disabled(!is_data_manager_opened),
                    MenuItem::action(t!("app-menu.file.settings"), app_menu::file::Settings),
                    MenuItem::Separator,
                    MenuItem::action(t!("app-menu.file.exit"), app_menu::file::Exit),
                ])
                .owned(),
        ]
    }
}
