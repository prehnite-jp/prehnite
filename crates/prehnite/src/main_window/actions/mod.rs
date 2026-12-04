use gpui_kit::{AnyWindowHandle, App, AsyncApp};
use prehnite_data::manager::{DataManager, DataManagerStore};
use std::path::PathBuf;
use tracing_unwrap::ResultExt;

pub fn init(cx: &mut App) {
    app_menu::file::init(cx);
}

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

pub mod app_menu {
    pub mod file {
        use crate::main_window::actions::open_data_manager;
        use gpui_kit::{App, actions};
        use prehnite_data::manager::DataManagerStore;
        use tracing_unwrap::ResultExt;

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

        fn new_project(_: &NewProject, cx: &mut App) {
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

        fn new_document(_: &NewDocument, cx: &mut App) {
            // TODO: ドキュメント作成時、そのドキュメントを開く。
            // TODO: どきゅめんとがさくせいされない
            if let Some(manager) = DataManagerStore::get(cx).ok_or_log() {
                manager.documents().create(cx, None, "".into()).detach()
            }
        }

        fn new_tag(_: &NewTag, cx: &mut App) {
            if let Some(manager) = DataManagerStore::get(cx).ok_or_log() {
                // TODO: 入力ダイアログを表示する。
                manager
                    .tags()
                    .fetch_or_create(cx, "test1".into(), None, None)
                    .detach()
            }
        }

        fn new_binder(_: &NewBinder, cx: &mut App) {
            if let Some(manager) = DataManagerStore::get(cx).ok_or_log() {
                // TODO: 入力ダイアログを表示する。
                manager.binders().create(cx, "test1".into(), None).detach()
            }
        }

        fn open(_: &Open, cx: &mut App) {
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

        fn close(_: &Close, cx: &mut App) {
            DataManagerStore::close(cx);
        }

        fn settings(_: &Settings, cx: &mut App) {}

        fn exit(_: &Exit, cx: &mut App) {
            cx.shutdown();
            cx.quit();
        }

        pub(crate) fn init(cx: &mut App) {
            cx.on_action(new_project);
            cx.on_action(new_document);
            cx.on_action(new_tag);
            cx.on_action(new_binder);
            cx.on_action(open);
            cx.on_action(close);
            cx.on_action(settings);
            cx.on_action(exit);
        }
    }
}
