use crate::editor::actions::SaveDocument;
use debug_ignore::DebugIgnore;
use gpui_kit::base::Textarea;
use gpui_kit::base::dock::PanelEvent;
use gpui_kit::component::dock::{BasePanel, Panel};
use gpui_kit::component::input::{InputEvent, TextareaState};
use gpui_kit::component::separator::Separator;
use gpui_kit::*;
use prehnite_data::Document;
use prehnite_data::manager::PrehniteManagedEntity;

#[derive(Debug)]
pub struct EditorPanel {
    item: PrehniteManagedEntity<Document>,
    textarea: DebugIgnore<Entity<TextareaState>>,
    focus_handle: FocusHandle,
    changed: Entity<bool>,
    _subscription: Vec<Subscription>,
    _tasks: Vec<Task<Result<()>>>,
}

impl EditorPanel {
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

impl BasePanel for EditorPanel {
    fn panel_name(&self) -> &'static str {
        "EditorPanel"
    }
}

impl EventEmitter<PanelEvent> for EditorPanel {}

impl Render for EditorPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(Textarea::new(&self.textarea))
            .child(self.item.read(cx).content.clone())
            .size_full()
            .m_4()
            .on_action(cx.listener(|panel, _: &SaveDocument, _window, cx| {
                let current = panel.textarea.read(cx).value();
                let task = panel.item.update_content(cx, &current);
                panel
                    ._tasks
                    .push(cx.spawn(async move |_, _| Ok(task.await?)));
            }))
    }
}

impl Focusable for EditorPanel {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Panel for EditorPanel {
    fn title(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(self.item.read(cx).get_title())
            .child(Separator::horizontal())
    }
}
