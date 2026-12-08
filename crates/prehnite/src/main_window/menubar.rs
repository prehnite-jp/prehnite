use crate::editor::actions::NewDocument;
use crate::main_window::actions;
use crate::main_window::actions::OpenSearchPopup;
use gpui_kit::base::GlobalState;
use gpui_kit::{App, Menu, MenuItem, NoAction, OsAction, OwnedMenu};
use prehnite_data::actions::{CloseProject, NewProject, OpenProject};
use prehnite_initializer::{Initializer, register_init};
use prehnite_shared::actions::Exit;
use rust_i18n::t;

#[derive(Default)]
struct AppMenuInitializer;
register_init!(AppMenuInitializer);
impl Initializer for AppMenuInitializer {
    const INITIALIZER_ID: &'static str = "app_menu";
    const DEPENDENCIES: &'static [&'static str] = &["gpui_kit", "data_manager"];

    fn init(cx: &mut App) -> anyhow::Result<()> {
        GlobalState::global_mut(cx).set_app_menus(AppMenu::menu_bar());
        Ok(())
    }
}

#[derive(Debug)]
pub struct AppMenu;

impl AppMenu {
    fn menu_bar() -> Vec<OwnedMenu> {
        vec![
            Menu::new(t!("app-menu.file"))
                .items(vec![
                    MenuItem::submenu(Menu::new(t!("app-menu.file.new")).items(vec![
                        MenuItem::action(t!("app-menu.file.new.project"), NewProject),
                        MenuItem::action(t!("app-menu.file.new.document"), NewDocument),
                        MenuItem::action(t!("app-menu.file.new.tag"), actions::NewTag),
                        MenuItem::action(t!("app-menu.file.new.binder"), actions::NewBinder),
                    ])),
                    MenuItem::action(t!("app-menu.file.open"), OpenProject),
                    MenuItem::action(t!("app-menu.file.close"), CloseProject),
                    MenuItem::separator(),
                    MenuItem::action(t!("app-menu.file.settings"), actions::Settings),
                    MenuItem::separator(),
                    MenuItem::action(t!("app-menu.file.exit"), Exit),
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
                        MenuItem::action(t!("app-menu.edit.search"), OpenSearchPopup),
                    ]
                    .into_iter(),
                )
                .owned(),
        ]
    }
}
