use super::super::actions::app_menu;
use gpui_kit::base::GlobalState;
use gpui_kit::{App, Menu, MenuItem, NoAction, OsAction, OwnedMenu};
use prehnite_data::manager::DataManagerStore;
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
                    MenuItem::submenu(Menu::new(t!("app-menu.file.new")).items(vec![
                        MenuItem::action(
                            t!("app-menu.file.new.project"),
                            app_menu::file::NewProject,
                        ),
                        MenuItem::action(
                            t!("app-menu.file.new.document"),
                            app_menu::file::NewDocument,
                        ),
                        MenuItem::action(t!("app-menu.file.new.tag"), app_menu::file::NewTag),
                        MenuItem::action(t!("app-menu.file.new.binder"), app_menu::file::NewBinder),
                    ])),
                    MenuItem::action(t!("app-menu.file.open"), app_menu::file::Open),
                    MenuItem::action(t!("app-menu.file.close"), app_menu::file::Close)
                        .disabled(!is_data_manager_opened),
                    MenuItem::separator(),
                    MenuItem::action(t!("app-menu.file.settings"), app_menu::file::Settings),
                    MenuItem::separator(),
                    MenuItem::action(t!("app-menu.file.exit"), app_menu::file::Exit),
                ])
                .owned(),
            Menu::new(t!("app-menu.edit"))
                .items(
                    vec![
                        MenuItem::os_action(t!("app-menu.edit.undo"), NoAction, OsAction::Undo),
                        MenuItem::os_action(t!("app-menu.edit.redo"), NoAction, OsAction::Redo),
                        MenuItem::separator(),
                        MenuItem::os_action(t!("app-menu.edit.cut"), NoAction, OsAction::Cut),
                        MenuItem::os_action(t!("app-menu.edit.copy"), NoAction, OsAction::Copy),
                        MenuItem::os_action(t!("app-menu.edit.paste"), NoAction, OsAction::Paste),
                        MenuItem::action(t!("app-menu.edit.delete"), NoAction),
                    ]
                    .into_iter()
                    .map(|x| x.disabled(!is_data_manager_opened)),
                )
                .disabled(!is_data_manager_opened)
                .owned(),
        ]
    }
}
