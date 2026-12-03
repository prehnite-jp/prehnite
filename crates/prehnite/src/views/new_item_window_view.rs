use gpui_kit::component::sidebar::{Sidebar, SidebarMenu, SidebarMenuItem};
use gpui_kit::*;
use rust_i18n::t;
use std::borrow::Cow;
use strum::VariantArray;

#[derive(Default, Clone, Debug, Copy, strum::VariantArray, strum::FromRepr, Eq, PartialEq)]
#[repr(u8)]
pub enum NewItemWindowPages {
    #[default]
    Project = 0,
    Document = 1,
    Tag = 2,
    Binder = 3,
}

impl From<&NewItemWindowPages> for Cow<'static, str> {
    fn from(value: &NewItemWindowPages) -> Self {
        match value {
            NewItemWindowPages::Project => t!("window.new-item.tab.project"),
            NewItemWindowPages::Document => t!("window.new-item.tab.document"),
            NewItemWindowPages::Tag => t!("window.new-item.tab.tag"),
            NewItemWindowPages::Binder => t!("window.new-item.tab.binder"),
        }
    }
}

impl NewItemWindowPages {
    pub fn to_str(&self) -> Cow<'static, str> {
        self.into()
    }
}

pub struct NewItemWindowView {
    selected_tab: Entity<NewItemWindowPages>,
}

impl NewItemWindowView {
    pub fn new(window: &mut Window, cx: &mut App) -> Entity<Self> {
        Self::new_with_tab(window, cx, None)
    }

    pub fn new_with_tab(
        _window: &mut Window,
        cx: &mut App,
        tab: Option<NewItemWindowPages>,
    ) -> Entity<Self> {
        cx.new(|cx| Self {
            selected_tab: cx.new(|_| tab.unwrap_or_default()),
        })
    }

    fn window_options() -> WindowOptions {
        WindowOptions {
            kind: WindowKind::Dialog,
            ..WindowOptions::default()
        }
    }

    pub fn open_window(
        cx: &mut App,
        tab: Option<NewItemWindowPages>,
    ) -> Result<WindowHandle<Self>> {
        cx.open_window(Self::window_options(), move |w, cx| {
            Self::new_with_tab(w, cx, tab)
        })
    }

    fn new_project(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().child("project")
    }

    fn new_document(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().child("document")
    }

    fn new_tag(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().child("tag")
    }

    fn new_binder(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().child("binder")
    }
}

impl Render for NewItemWindowView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected_tab = self.selected_tab.read(cx);
        div()
            .w_full()
            .h_full()
            .grid()
            .grid_cols(3)
            .child(
                Sidebar::new("new-item-sidebar").child(SidebarMenu::new().children(
                    NewItemWindowPages::VARIANTS.iter().map(|x| {
                        SidebarMenuItem::new(x.to_str())
                            .active(selected_tab == x)
                            .on_click(cx.listener(|v, _, _, cx| {
                                v.selected_tab.write(cx, *x);
                            }))
                    }),
                )),
            )
            .child(
                div()
                    .child(match selected_tab {
                        NewItemWindowPages::Project => {
                            self.new_project(window, cx).into_any_element()
                        }
                        NewItemWindowPages::Document => {
                            self.new_document(window, cx).into_any_element()
                        }
                        NewItemWindowPages::Tag => self.new_tag(window, cx).into_any_element(),
                        NewItemWindowPages::Binder => {
                            self.new_binder(window, cx).into_any_element()
                        }
                    })
                    .col_span(2),
            )
    }
}
