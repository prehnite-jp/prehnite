use crate::editor::panel::EditorPanel;
use crate::settings::{General, LastOpened};
use debug_ignore::DebugIgnore;
use gpui_kit::base::dock::DockPlacement;
use gpui_kit::component::dock::{DockArea, DockLayout, DockSkin, panel_handle};
use gpui_kit::*;
use prehnite_data::manager::{DataManager, DataManagerStore, PrehniteManagedEntity};
use prehnite_data::{Document, DocumentId};
use prehnite_settings::SettingItem;
use std::collections::HashMap;
use std::rc::Rc;
use tracing_unwrap::ResultExt;

#[derive(Debug)]
pub struct Dock {
    pub(crate) dock_area: Entity<DockArea>,
    pub(crate) _dock_skin: DebugIgnore<Rc<DockSkin>>,
    pub(crate) _panel: HashMap<DocumentId, Entity<EditorPanel>>,
    pub(crate) _task: Vec<Task<Result<()>>>,
    _subscriptions: Vec<Subscription>,
}

impl Dock {
    pub fn new(window: &mut Window, cx: &mut App) -> Entity<Dock> {
        let (dock_area, dock_skin) = DockSkin::dock_area("editor-dock", Some(1), window, cx);
        let layout = DockLayout::tabs();
        dock_area.update(cx, |area, cx| {
            area.set_center(layout, window, cx);
            cx.notify();
        });
        let _subscriptions = vec![
            {
                // ファイルが開かれた・閉じられたときにLastOpenedを更新する。
                let window = window.window_handle();
                let dock_area = dock_area.clone();
                DataManagerStore::observe_global(cx, move |cx| {
                    let mut last_opened = LastOpened::get();
                    if let Ok(dm) = DataManagerStore::get(cx) {
                        let path = dm.get_path().to_path_buf();
                        // 最後に開いたファイルと同じファイルが開かれた場合、ステートが存在するならそれを読み込む。
                        if last_opened.path.as_ref() == Some(&path)
                            && let Some(state) = last_opened.dock_state.clone()
                        {
                            if window
                                .update(cx, |_, window, cx| {
                                    dock_area
                                        .update(cx, |area, cx| {
                                            area.load(state, window, cx)?;
                                            cx.notify();
                                            Ok::<_, anyhow::Error>(())
                                        })
                                        .ok_or_log()?;
                                    Some(())
                                })
                                .ok_or_log()
                                .flatten()
                                .is_none()
                            {
                                return;
                            }
                        // 異なるファイルが開かれた場合、ステートをリセットし、最後に開かれたファイルを更新する。
                        } else {
                            last_opened.path.replace(path);
                            last_opened.dock_state = None;
                        }
                    } else {
                        // ファイルが閉じられた時、最後に開かれたファイルをリセットし、ステートを保存する。
                        last_opened.path = None;
                        last_opened.dock_state.replace(dock_area.read(cx).dump(cx));
                    }
                    last_opened.save().ok_or_log();
                })
            },
            {
                // ウィンドウが閉じられたときにLastOpenedを更新する。
                let dock_area = dock_area.clone();
                cx.on_window_closed(move |cx, _| {
                    // ウィンドウが閉じられた時、ステートを保存する。
                    let mut last_opened = LastOpened::get();
                    last_opened.dock_state.replace(dock_area.read(cx).dump(cx));
                    last_opened.save().ok_or_log();
                })
            },
        ];

        // 最後に開いたファイルを開く。
        if General::get().enable_auto_open_last_opened {
            if let Some(path) = LastOpened::get().path {
                cx.spawn(async move |cx| {
                    let dm = DataManager::open_or_create(cx, path, None)
                        .await
                        .ok_or_log()?;
                    cx.update(|cx| DataManagerStore::update(cx, dm))
                        .ok_or_log()?;
                    Some(())
                })
                .detach();
            }
        }

        cx.new(move |_| Self {
            dock_area,
            _dock_skin: dock_skin.into(),
            _panel: HashMap::new(),
            _task: vec![],
            _subscriptions,
        })
    }

    pub fn open_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        document: PrehniteManagedEntity<Document>,
    ) {
        let id = document.read(cx).document_id;
        let panel = EditorPanel::new(window, cx, document);
        self._panel.insert(id, panel.clone());
        self.dock_area.update(cx, |area, cx| {
            area.add_panel_view(panel_handle(panel), DockPlacement::Center, None, window, cx);
            cx.notify();
        });
    }
}

impl Render for Dock {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("editor-dock")
            .child(self.dock_area.clone())
            .size_full()
    }
}
