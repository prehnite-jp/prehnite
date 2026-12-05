use gpui_kit::{App, AsyncWindowContext, Window, actions};
use prehnite_data::manager::{DataManager, DataManagerStore};
use std::fs::remove_file;
use std::path::PathBuf;
use tracing_unwrap::ResultExt;

fn open_data_manager(
    window: &mut Window,
    cx: &mut App,
    path: impl AsyncFnOnce(&mut AsyncWindowContext) -> Option<PathBuf> + Send + 'static,
) {
    window
        .spawn(cx, async move |cx| {
            let path = path(cx).await?;
            let dm = DataManager::open_or_create(cx, path, None)
                .await
                .ok_or_log()?;
            cx.update(|_, x| DataManagerStore::update(x, dm))
                .ok_or_log()?
                .ok_or_log()?;
            Some(())
        })
        .detach();
}

actions!(
    prehnite,
    [
        NewProject,
        NewDocument,
        NewTag,
        NewBinder,
        OpenProject,
        CloseProject,
        Settings
    ]
);

impl NewProject {
    pub(crate) fn handle(&self, window: &mut Window, cx: &mut App) {
        open_data_manager(window, cx, async move |cx| {
            let path = cx
                .window_handle()
                .update(cx, |_, w, _| {
                    rfd::AsyncFileDialog::new()
                        .add_filter("Prehnite project", &["prehnite"])
                        .set_parent(w)
                        .save_file()
                })
                .ok()?
                .await?
                .path()
                .to_path_buf();
            if path.is_file() {
                cx.update(|_, cx| DataManagerStore::close(cx)).ok_or_log()?;
                remove_file(&path).ok_or_log()?;
            }
            Some(path)
        })
    }
}

impl OpenProject {
    pub(crate) fn handle(&self, window: &mut Window, cx: &mut App) {
        open_data_manager(window, cx, async move |cx| {
            Some(
                cx.window_handle()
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

impl CloseProject {
    pub(crate) fn handle(&self, _window: &mut Window, cx: &mut App) {
        DataManagerStore::close(cx);
    }
}
