use crate::assets::PrehniteAppIcon;
use crate::i18n::SupportedLanguage;
use crate::initializers::logger::{DEFAULT_LOG_LEVEL, log_filter_handle};
use gpui_kit::base::dock::DockAreaState;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::dialog::DialogContent;
use gpui_kit::component::setting::{SettingField, SettingGroup, SettingItem, Settings};
use gpui_kit::component::{ActiveTheme, WindowExt};
use gpui_kit::*;
use prehnite_data::{TantivyTokenizers, set_default_tokenizer};
use prehnite_initializer::{Initializer, register_init};
use prehnite_settings::{
    PrehniteSettingItem, PrehniteSettingPage, SettingStore, register_setting_item,
};
use rust_i18n::t;
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};
use std::collections::BTreeMap;
use std::path::PathBuf;
use strum::VariantArray;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::Directive;
use tracing_unwrap::ResultExt;

pub struct SettingDialog;

impl SettingDialog {
    fn content(content: DialogContent, _window: &mut Window, _cx: &mut App) -> DialogContent {
        content
            .child(Settings::new("settings").pages(vec![General::page(), AboutPage::page()]))
            .size_full()
    }

    pub fn show(window: &mut Window, cx: &mut App) {
        window.open_dialog(cx, |dialog, window, _cx| {
            let size = window.bounds().size;
            dialog
                .w(size.width - px(64.))
                .h(size.height - px(64.))
                .title(t!("settings"))
                .content(Self::content)
                .keyboard(false)
        });
    }
}

#[derive(Default)]
pub struct SettingState {
    pub log_filter: SharedString,
}
impl SettingState {
    pub fn get(cx: &App) -> &Self {
        cx.global()
    }
    pub fn get_mut(cx: &mut App) -> &mut Self {
        cx.global_mut()
    }
}

struct SettingStateInitializer;
register_init!(SettingStateInitializer);
impl Initializer for SettingStateInitializer {
    const INITIALIZER_ID: &'static str = "setting_state";
    const DEPENDENCIES: &'static [&'static str] = &["settings"];

    fn init(cx: &mut App) -> Result<()> {
        let mut state = SettingState::default();
        state.log_filter = General::get().log_filter.to_string().into();
        cx.set_global(state);
        Ok(())
    }
}

impl Global for SettingState {}

struct AboutPage;

impl PrehniteSettingPage for AboutPage {
    fn title() -> impl Into<SharedString> {
        t!("settings.about")
    }

    fn groups() -> impl IntoIterator<Item = SettingGroup> {
        vec![
            SettingGroup::new()
                .content_center()
                .justify_center()
                .item(SettingItem::render(|_render_option, _window, cx| {
                    v_flex()
                        .gap_2()
                        .items_center()
                        .child(PrehniteAppIcon::new().size_40())
                        .child(
                            h_flex()
                                .gap_2()
                                .items_baseline()
                                .child(div().child(env!("CARGO_PKG_NAME")).text_xl())
                                .child(
                                    div()
                                        .child(concat!("v", env!("CARGO_PKG_VERSION")))
                                        .text_sm()
                                        .text_color(cx.theme().muted_foreground),
                                ),
                        )
                })),
        ]
    }
}

#[derive(Deserialize, Serialize, Default)]
pub struct LastOpened {
    pub path: Option<PathBuf>,
    pub dock_state: BTreeMap<SharedString, DockAreaState>,
}
register_setting_item!(LastOpened);
impl PrehniteSettingItem for LastOpened {
    const ID: &'static str = "last_opened";
    const STORE: SettingStore = SettingStore::Cache;
}

#[serde_as]
#[derive(Deserialize, Serialize)]
pub struct General {
    pub language: SupportedLanguage,
    pub default_tokenizer: TantivyTokenizers,
    pub enable_auto_open_last_opened: bool,
    #[serde_as(as = "DisplayFromStr")]
    pub log_filter: EnvFilter,
}
register_setting_item!(General);
impl Default for General {
    fn default() -> Self {
        #[cfg(debug_assertions)]
        const DEFAULT_LOG_FILTER: &[&str] = &["sqlx::query=trace", "gpui::window=info"];
        #[cfg(not(debug_assertions))]
        const DEFAULT_LOG_FILTER: &[&str] = &[];
        fn add_directive(env_filter: EnvFilter, directive: Directive) -> EnvFilter {
            env_filter.add_directive(directive)
        }
        let log_filter: EnvFilter = DEFAULT_LOG_FILTER
            .iter()
            .map(|v| v.parse().unwrap())
            .fold(EnvFilter::new(DEFAULT_LOG_LEVEL), add_directive);

        let language: SupportedLanguage = SupportedLanguage::sys_locale();
        let default_tokenizer = language.default_tokenizer();
        Self {
            language,
            default_tokenizer,
            enable_auto_open_last_opened: true,
            log_filter,
        }
    }
}

impl PrehniteSettingItem for General {
    const ID: &'static str = "general";
    const STORE: SettingStore = SettingStore::Global;

    fn after_save() -> Result<()> {
        let general = General::get();
        set_default_tokenizer(general.default_tokenizer);
        rust_i18n::set_locale(&general.language.to_string());
        log_filter_handle().reload(general.log_filter)?;
        Ok(())
    }
}

impl PrehniteSettingPage for General {
    fn title() -> impl Into<SharedString> {
        t!("settings.general")
    }

    fn groups() -> impl IntoIterator<Item = SettingGroup> {
        vec![
            SettingGroup::new()
                .title(t!("settings.general"))
                .items(vec![
                    SettingItem::new(
                        t!("settings.general.language"),
                        SettingField::dropdown(
                            SupportedLanguage::VARIANTS
                                .iter()
                                .map(|x| {
                                    let value = x.to_string().into();
                                    let label =
                                        t!(format!("settings.general.language.lang_{}", &value))
                                            .into();
                                    (value, label)
                                })
                                .collect(),
                            |_| General::get().language.to_string().into(),
                            |x, _| {
                                let mut general = General::get();
                                general.language = x.as_str().try_into().unwrap_or_default();
                                general.save().ok_or_log();
                            },
                        ),
                    ),
                    SettingItem::new(
                        t!("settings.general.tokenizer"),
                        SettingField::dropdown(
                            TantivyTokenizers::VARIANTS
                                .iter()
                                .map(|x| {
                                    let value = x.to_string().into();
                                    let label =
                                        t!(format!("settings.general.tokenizer.{}", value)).into();
                                    (value, label)
                                })
                                .collect(),
                            |_| General::get().default_tokenizer.to_string().into(),
                            |x, _| {
                                let mut general = General::get();
                                general.default_tokenizer =
                                    x.as_str().try_into().unwrap_or_default();
                                general.save().ok_or_log();
                            },
                        ),
                    )
                    .description(t!("settings.general.tokenizer.desc").as_ref()),
                    SettingItem::new(
                        t!("settings.general.auto_open_last_opened_project"),
                        SettingField::switch(
                            |_| General::get().enable_auto_open_last_opened,
                            |x, _| {
                                let mut general = General::get();
                                general.enable_auto_open_last_opened = x;
                                general.save().ok_or_log();
                            },
                        ),
                    ),
                    SettingItem::new(
                        t!("settings.general.log_filter"),
                        SettingField::input(
                            |cx| SettingState::get(cx).log_filter.clone(),
                            |filter, cx| {
                                let state = SettingState::get_mut(cx);
                                state.log_filter = filter;
                                if let Ok(x) = state.log_filter.parse() {
                                    let mut general = General::get();
                                    general.log_filter = x;
                                    general.save().ok_or_log();
                                }
                            },
                        ),
                    ),
                ]),
        ]
    }
}
