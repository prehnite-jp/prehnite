use crate::editor::panel::EditorPanel;
use crate::settings::{General, LastOpened};
use debug_ignore::DebugIgnore;
use gpui_kit::base::dock::DockPlacement;
use gpui_kit::component::dock::{DockArea, DockLayout, DockSkin, panel_handle};
use gpui_kit::*;
use prehnite_data::manager::{DataManager, DataManagerStore, PrehniteManagedEntity};
use prehnite_data::{Document, DocumentId};
use prehnite_settings::PrehniteSettingItem;
use std::collections::HashMap;
use std::rc::Rc;
use tracing_unwrap::ResultExt;

#[derive(Debug)]
pub struct Dock {
    _prehnite_id: Entity<Option<SharedString>>,
    pub(crate) dock_area: Entity<DockArea>,
    pub(crate) _dock_skin: DebugIgnore<Rc<DockSkin>>,
    pub(crate) _panel: HashMap<DocumentId, Entity<EditorPanel>>,
    pub(crate) _task: Vec<Task<Result<()>>>,
    _subscriptions: Vec<Subscription>,
}

impl Dock {
    pub fn new(window: &mut Window, cx: &mut App) -> Entity<Dock> {
        let prehnite_id = cx.new(|_| None);
        let (dock_area, dock_skin) = DockSkin::dock_area("editor-dock", Some(1), window, cx);
        let _subscriptions = vec![
            {
                // ファイルが開かれた・閉じられたときにLastOpenedを更新する。
                let window = window.window_handle();
                let dock_area = dock_area.clone();
                let prehnite_id = prehnite_id.clone();
                DataManagerStore::observe_global(cx, move |cx| {
                    let mut last_opened = LastOpened::get();
                    if let Ok(dm) = DataManagerStore::get(cx) {
                        let new_prehnite_id = dm.get_prehnite_id();
                        let path = dm.get_path().to_path_buf();
                        if let Some(prehnite_id) = prehnite_id.read(cx).clone()
                            && prehnite_id != new_prehnite_id
                        {
                            last_opened
                                .dock_state
                                .insert(prehnite_id, dock_area.read(cx).dump(cx));
                        }
                        prehnite_id.write(cx, Some(new_prehnite_id.clone()));
                        // DockStateが存在するなら読み込む。
                        if window
                            .update(cx, |_, window, cx| {
                                dock_area
                                    .update(cx, |area, cx| {
                                        if let Some(state) =
                                            last_opened.dock_state.get(&new_prehnite_id).cloned()
                                        {
                                            // 読み込む
                                            area.load(state, window, cx)?;
                                        } else {
                                            // リセットする
                                            area.set_center(DockLayout::tabs(), window, cx);
                                        }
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

                        last_opened.path.replace(path);
                    } else {
                        // ファイルが閉じられた時、最後に開かれたファイルをリセットし、ステートを保存する。
                        if let Some(prehnite_id) = prehnite_id.read(cx).clone() {
                            last_opened
                                .dock_state
                                .insert(prehnite_id, dock_area.read(cx).dump(cx));
                        }

                        last_opened.path = None;
                        prehnite_id.write(cx, None);
                    }
                    last_opened.save().ok_or_log();
                })
            },
            {
                // ウィンドウが閉じられたときにLastOpenedを更新する。
                let dock_area = dock_area.clone();
                let prehnite_id = prehnite_id.clone();
                cx.on_window_closed(move |cx, _| {
                    if let Some(prehnite_id) = prehnite_id.read(cx) {
                        // ウィンドウが閉じられた時、ステートを保存する。
                        let mut last_opened = LastOpened::get();
                        last_opened
                            .dock_state
                            .insert(prehnite_id.clone(), dock_area.read(cx).dump(cx));
                        last_opened.save().ok_or_log();
                    }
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
            _prehnite_id: prehnite_id,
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
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("editor-dock")
            .child(self.dock_area.clone())
            .size_full()
    }
}
