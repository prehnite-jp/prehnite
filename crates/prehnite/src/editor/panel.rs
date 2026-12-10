use crate::editor::actions::SaveDocument;
use debug_ignore::DebugIgnore;
use gpui_kit::assets::IconName;
use gpui_kit::base::dock::{PanelEvent, PanelState};
use gpui_kit::base::{Textarea, h_flex, v_flex};
use gpui_kit::component::Icon;
use gpui_kit::component::dock::{BasePanel, Panel, PanelInfo, panel_handle, register_panel};
use gpui_kit::component::empty::{
    EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle,
};
use gpui_kit::component::input::{InputEvent, TextareaState};
use gpui_kit::component::separator::Separator;
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::private::serde_json;
use gpui_kit::*;
use prehnite_data::manager::{DataManagerExt, PrehniteManagedEntity};
use prehnite_data::{Document, DocumentId};
use prehnite_initializer::{Initializer, register_init};
use rust_i18n::t;
use serde::{Deserialize, Serialize};
use tracing_unwrap::ResultExt;

const PANEL_NAME: &'static str = "EditorPanel";

#[derive(Deserialize, Serialize)]
struct EditorPanelState {
    document: Option<DocumentId>,
}

#[derive(Debug)]
struct InnerEditorPanel {
    item: PrehniteManagedEntity<Document>,
    textarea: DebugIgnore<Entity<TextareaState>>,
    focus_handle: FocusHandle,
    changed: Entity<bool>,
    _subscription: Vec<Subscription>,
    _tasks: Vec<Task<Result<()>>>,
}

impl InnerEditorPanel {
    pub fn new(
        window: &mut Window,
        cx: &mut App,
        item: PrehniteManagedEntity<Document>,
    ) -> Entity<Self> {
        let focus_handle = cx.focus_handle();
        let changed = cx.new(|_| false);
        let textarea = DebugIgnore(cx.new(|cx| {
            TextareaState::new(window, cx)
                .searchable(true)
                .default_value(item.read(cx).content.clone())
        }));

        let _subscription = vec![
            {
                let item = item.clone();
                let changed = changed.clone();
                cx.subscribe(&textarea, move |textarea, event: &InputEvent, cx| {
                    if matches!(event, InputEvent::Change) {
                        changed.update(cx, |changed, cx| {
                            *changed = item.read(cx).content != textarea.read(cx).value();
                            cx.notify();
                        });
                    }
                })
            },
            {
                let textarea = textarea.clone();
                let changed = changed.clone();
                cx.observe(&item, move |item, cx| {
                    changed.update(cx, |changed, cx| {
                        *changed = item.read(cx).content != textarea.read(cx).value();
                        cx.notify();
                    });
                })
            },
        ];
        focus_handle.focus(window, cx);
        cx.new(|_| Self {
            item,
            textarea,
            focus_handle,
            changed,
            _subscription,
            _tasks: vec![],
        })
    }
}

impl InnerEditorPanel {
    fn dump(&self, cx: &App) -> PanelState {
        let mut state = PanelState::new(PANEL_NAME);
        state.info = PanelInfo::Panel(
            serde_json::to_value(&EditorPanelState {
                document: Some(self.item.read(cx).document_id),
            })
            .unwrap_or_log(),
        );
        state
    }
}

impl Render for InnerEditorPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(Textarea::new(&self.textarea))
            .child(self.item.read(cx).content.clone())
            .size_full()
            .on_action(cx.listener(move |panel, _: &SaveDocument, _window, cx| {
                let current = panel.textarea.read(cx).value();
                let task = panel.item.update_content(cx, &current);
                panel
                    ._tasks
                    .push(cx.spawn(async move |_, _| Ok(task.await?)));
            }))
    }
}

impl Focusable for InnerEditorPanel {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

#[derive(Debug)]
pub struct EditorPanel {
    inner: Option<Entity<InnerEditorPanel>>,
    focus_handle: FocusHandle,
    task: Option<Task<()>>,
    ready: Entity<bool>,
}

impl EditorPanel {
    pub fn new(
        window: &mut Window,
        cx: &mut App,
        item: PrehniteManagedEntity<Document>,
    ) -> Entity<Self> {
        let inner = Some(InnerEditorPanel::new(window, cx, item));
        let focus_handle = cx.focus_handle();
        let task = None;
        let ready = cx.new(|_| true);
        cx.new(|_| Self {
            inner,
            focus_handle,
            task,
            ready,
        })
    }

    pub fn from_document_id(
        window: &mut Window,
        cx: &mut App,
        document_id: Option<DocumentId>,
    ) -> Entity<Self> {
        let inner = None;
        let focus_handle = cx.focus_handle();
        let ready = cx.new(|_| false);
        cx.new(|cx| {
            let task = Some(cx.spawn_in(window, async move |panel, cx| {
                let func = async |panel: WeakEntity<EditorPanel>, cx: &mut AsyncWindowContext| {
                    let item = cx
                        .update(|_, cx| {
                            Some(cx.data_manager().ok()?.documents().fetch(cx, document_id?))
                        })
                        .ok_or_log()??
                        .await
                        .ok()?;
                    panel
                        .update_in(cx, move |panel: &mut EditorPanel, window, cx| {
                            panel.inner = Some(InnerEditorPanel::new(window, cx, item));
                        })
                        .ok_or_log()?;
                    Some(())
                };
                func(panel.clone(), cx).await;
                panel
                    .update(cx, |panel, cx| {
                        panel.ready.write(cx, true);
                        cx.notify();
                    })
                    .ok_or_log();
            }));
            Self {
                inner,
                focus_handle,
                task,
                ready,
            }
        })
    }

    pub fn is_changed(&self, cx: &App) -> bool {
        if let Some(inner) = self.inner.as_ref() {
            *inner.read(cx).changed.read(cx)
        } else {
            false
        }
    }
}

impl BasePanel for EditorPanel {
    fn panel_name(&self) -> &'static str {
        PANEL_NAME
    }

    fn dump(&self, cx: &App) -> PanelState {
        if let Some(state) = self.inner.as_ref() {
            state.read(cx).dump(cx)
        } else {
            PanelState::new(PANEL_NAME)
        }
    }
}

impl EventEmitter<PanelEvent> for EditorPanel {}

impl Render for EditorPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(if !self.ready.read(cx) {
                // loading...
                v_flex()
                    .child(Skeleton::new().w_full().h_4().rounded_md())
                    .child(Skeleton::new().w_full().h_4().rounded_md())
                    .child(Skeleton::new().w_full().h_4().rounded_md())
                    .into_any_element()
            } else if let Some(inner) = self.inner.as_ref() {
                inner.clone().into_any_element()
            } else {
                div()
                    .child(
                        component::empty::Empty::new()
                            .header(
                                EmptyHeader::new()
                                    .media(
                                        EmptyMedia::new()
                                            .with_variant(EmptyMediaVariant::Icon)
                                            .child(Icon::new(IconName::FileQuestionMark)),
                                    )
                                    .title(
                                        EmptyTitle::new().child(t!("editor.missing")),
                                    )
                                    .description(
                                        EmptyDescription::new().child(t!("editor.missing.description")),
                                    ),
                            )
                            .size_full(),
                    )
                    .into_any_element()
            })
            .size_full()
            .m_4()
    }
}

impl Focusable for EditorPanel {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Panel for EditorPanel {
    fn title(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .child(if !self.ready.read(cx) {
                // loading...
                div().into_any_element()
            } else if let Some(inner) = self.inner.as_ref() {
                let inner = inner.read(cx);
                div()
                    .flex()
                    .flex_col()
                    .child(inner.item.read(cx).get_title())
                    .child(Separator::horizontal())
                    .into_any_element()
            } else {
                div().into_any_element()
            })
            .child(if self.is_changed(cx) {
                IconName::Dot
            } else {
                IconName::X
            })
    }
}

struct EditorPanelInitializer;
register_init!(EditorPanelInitializer);
impl Initializer for EditorPanelInitializer {
    const INITIALIZER_ID: &'static str = "editor_panel";
    const DEPENDENCIES: &'static [&'static str] = &["gpui_kit"];

    fn init(cx: &mut App) -> Result<()> {
        register_panel(cx, PANEL_NAME, |builder, window, cx| {
            panel_handle(
                if let PanelInfo::Panel(info) = builder.state().info.clone()
                    && let Ok(state) = serde_json::from_value::<EditorPanelState>(info)
                {
                    EditorPanel::from_document_id(window, cx, state.document)
                } else {
                    EditorPanel::from_document_id(window, cx, None)
                },
            )
        });
        Ok(())
    }
}
