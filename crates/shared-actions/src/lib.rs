use gpui_kit::App;
use prehnite_data::manager::{DataManager, DataManagerStore};
use std::path::PathBuf;
use tracing_unwrap::ResultExt;

pub fn init(cx: &mut App) {
    app_menu::init(cx);
}

fn open_data_manager(cx: &App, path: impl AsyncFnOnce() -> Option<PathBuf> + Send + 'static) {
    cx.spawn(async move |cx| {
        let path = path().await?;
        let dm = DataManager::open_or_create(cx, path, None)
            .await
            .ok_or_log()?;
        cx.update(|x| DataManagerStore::update(x, dm)).ok_or_log()?;
        Some(())
    })
    .detach();
}

pub mod app_menu {
    use crate::open_data_manager;
    use gpui_kit::{App, PathPromptOptions};
    use prehnite_data::manager::DataManagerStore;
    use prehnite_shared::path::prehnite_docs_dir;

    pub mod file {
        use gpui_kit::actions;

        actions!(file, [New, Open, Close, Settings, Exit]);
    }

    pub(super) fn init(cx: &mut App) {
        cx.on_action(ActionHandler::new);
        cx.on_action(ActionHandler::open);
        cx.on_action(ActionHandler::close);
        cx.on_action(ActionHandler::settings);
        cx.on_action(ActionHandler::exit);
    }

    struct ActionHandler;

    impl ActionHandler {
        fn new(_: &file::New, cx: &mut App) {
            let task =
                cx.prompt_for_new_path(prehnite_docs_dir().as_path(), Some("untitled.prehnite"));
            open_data_manager(cx, async move || Some(task.await.ok()?.ok()??))
        }

        fn open(_: &file::Open, cx: &mut App) {
            let task = cx.prompt_for_paths(PathPromptOptions {
                files: false,
                directories: false,
                multiple: false,
                prompt: None,
            });
            open_data_manager(cx, async move || Some(task.await.ok()?.ok()??.pop()?));
        }

        fn close(_: &file::Close, cx: &mut App) {
            DataManagerStore::close(cx);
        }

        fn settings(_: &file::Settings, cx: &mut App) {}

        fn exit(_: &file::Exit, cx: &mut App) {
            cx.shutdown();
            cx.quit();
        }
    }
}
