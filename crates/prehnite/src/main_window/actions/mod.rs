use gpui_kit::{AnyWindowHandle, App, AsyncApp, actions};
use prehnite_data::manager::{DataManager, DataManagerStore};
use std::path::PathBuf;
use tracing_unwrap::ResultExt;

fn open_data_manager(
    cx: &App,
    path: impl AsyncFnOnce(Option<AnyWindowHandle>, &mut AsyncApp) -> Option<PathBuf> + Send + 'static,
) {
    let window = cx.active_window();
    cx.spawn(async move |cx| {
        let path = path(window, cx).await?;
        let dm = DataManager::open_or_create(cx, path, None)
            .await
            .ok_or_log()?;
        cx.update(|x| DataManagerStore::update(x, dm)).ok_or_log()?;
        Some(())
    })
    .detach();
}

actions!(
    file,
    [
        NewProject,
        NewDocument,
        NewTag,
        NewBinder,
        Open,
        Close,
        Settings,
        Exit
    ]
);

impl NewProject {
    fn handle(&self, cx: &mut App) {
        open_data_manager(cx, async move |window, cx| {
            Some(
                window?
                    .update(cx, |_, w, _| {
                        rfd::AsyncFileDialog::new()
                            .add_filter("Prehnite project", &["prehnite"])
                            .set_parent(w)
                            .save_file()
                    })
                    .ok()?
                    .await?
                    .path()
                    .to_path_buf(),
            )
        })
    }
}

impl Open {
    fn handle(&self, cx: &mut App) {
        open_data_manager(cx, async move |window, cx| {
            Some(
                window?
                    .update(cx, |_, w, _| {
                        rfd::AsyncFileDialog::new()
                            .add_filter("Prehnite project", &["prehnite"])
                            .set_parent(w)
                    })
                    .ok()?
                    .pick_file()
                    .await?
                    .path()
                    .to_path_buf(),
            )
        });
    }
}

impl Close {
    fn handle(&self, cx: &mut App) {
        DataManagerStore::close(cx);
    }
}

impl Exit {
    fn handle(&self, cx: &mut App) {
        cx.shutdown();
        cx.quit();
    }
}

pub(crate) fn init(cx: &mut App) {
    cx.on_action(NewProject::handle);
    cx.on_action(Open::handle);
    cx.on_action(Close::handle);
    cx.on_action(Exit::handle);
}
