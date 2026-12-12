use icu_locale::Locale;
use icu_locale::subtags::Language;
use prehnite_data::TantivyTokenizers;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use strum::{Display, EnumString, VariantArray};
use tracing_unwrap::ResultExt;

#[derive(
    Debug, Default, Display, Clone, Copy, VariantArray, EnumString, Deserialize, Serialize,
)]
#[strum(serialize_all = "snake_case")]
pub enum SupportedLanguage {
    #[default]
    En,
    Ja,
}

impl SupportedLanguage {
    pub fn sys_locale() -> Self {
        fn f() -> Option<SupportedLanguage> {
            Some(
                Locale::try_from_str(sys_locale::get_locale()?.as_str())
                    .ok_or_log()?
                    .into(),
            )
        }
        f().unwrap_or_default()
    }

    pub fn default_tokenizer(&self) -> TantivyTokenizers {
        match self {
            SupportedLanguage::Ja => TantivyTokenizers::LangJa,
            _ => TantivyTokenizers::default(),
        }
    }
}

impl From<Locale> for SupportedLanguage {
    fn from(value: Locale) -> Self {
        value.id.language.into()
    }
}

impl From<Language> for SupportedLanguage {
    fn from(value: Language) -> Self {
        SupportedLanguage::from_str(value.as_str()).unwrap_or_default()
    }
}
