use crate::main_window::actions;
use gpui_kit::base::GlobalState;
use gpui_kit::{App, Menu, MenuItem, NoAction, OsAction, OwnedMenu};
use prehnite_data::manager::DataManagerStore;
use prehnite_initializer::{Initializer, register_init};
use rust_i18n::t;

#[derive(Default)]
struct AppMenuInitializer;
register_init!(AppMenuInitializer);
impl Initializer for AppMenuInitializer {
    const INITIALIZER_ID: &'static str = "app_menu";
    const DEPENDENCIES: &'static [&'static str] = &["gpui_kit", "data_manager"];

    fn init(cx: &mut App) -> anyhow::Result<()> {
        GlobalState::global_mut(cx).set_app_menus(AppMenu::menu_bar(false));
        let is_opened = DataManagerStore::is_opened(cx);
        cx.observe(&is_opened, move |x, cx| {
            let menu = AppMenu::menu_bar(*x.read(cx));
            let g = GlobalState::global_mut(cx);
            g.set_app_menus(menu);
        })
        .detach();
        Ok(())
    }
}

#[derive(Debug)]
pub struct AppMenu;

impl AppMenu {
    fn menu_bar(is_data_manager_opened: bool) -> Vec<OwnedMenu> {
        vec![
            Menu::new(t!("app-menu.file"))
                .items(vec![
                    MenuItem::submenu(Menu::new(t!("app-menu.file.new")).items(vec![
                        MenuItem::action(t!("app-menu.file.new.project"), actions::NewProject),
                        MenuItem::action(t!("app-menu.file.new.document"), actions::NewDocument),
                        MenuItem::action(t!("app-menu.file.new.tag"), actions::NewTag),
                        MenuItem::action(t!("app-menu.file.new.binder"), actions::NewBinder),
                    ])),
                    MenuItem::action(t!("app-menu.file.open"), actions::Open),
                    MenuItem::action(t!("app-menu.file.close"), actions::Close)
                        .disabled(!is_data_manager_opened),
                    MenuItem::separator(),
                    MenuItem::action(t!("app-menu.file.settings"), actions::Settings),
                    MenuItem::separator(),
                    MenuItem::action(t!("app-menu.file.exit"), actions::Exit),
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
