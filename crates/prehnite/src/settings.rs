use gpui_kit::SharedString;
use gpui_kit::base::dock::DockAreaState;
use icu_locale::Locale;
use icu_locale::subtags::Language;
use prehnite_data::{TantivyTokenizers, set_default_tokenizer};
use prehnite_settings::{SettingItem, SettingStore, register_setting_item};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use tracing_unwrap::ResultExt;

#[derive(Deserialize, Serialize, Default)]
pub struct LastOpened {
    pub path: Option<PathBuf>,
    pub dock_state: BTreeMap<SharedString, DockAreaState>,
}
register_setting_item!(LastOpened);
impl SettingItem for LastOpened {
    const ID: &'static str = "last_opened";
    const STORE: SettingStore = SettingStore::Cache;
}

#[derive(Deserialize, Serialize)]
pub struct General {
    pub locale: Locale,
    pub language: Language,
    pub default_tokenizer: TantivyTokenizers,
    pub enable_auto_open_last_opened: bool,
}
register_setting_item!(General);
impl Default for General {
    fn default() -> Self {
        let locale = Locale::try_from_str(
            sys_locale::get_locale()
                .as_ref()
                .map(String::as_str)
                .unwrap_or("en-US"),
        )
        .ok_or_log()
        .unwrap_or(Locale::UNKNOWN);
        let language = locale.id.language;
        let default_tokenizer = match language.as_str() {
            "ja" => TantivyTokenizers::LangJa,
            _ => Default::default(),
        };
        Self {
            locale,
            language,
            default_tokenizer,
            enable_auto_open_last_opened: true,
        }
    }
}

impl SettingItem for General {
    const ID: &'static str = "general";
    const STORE: SettingStore = SettingStore::Global;

    fn after_save() -> anyhow::Result<()> {
        set_default_tokenizer(General::get().default_tokenizer);
        Ok(())
    }
}
