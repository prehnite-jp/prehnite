use crate::settings::General;
use prehnite_initializer::{PreInitializer, register_pre_init};
use prehnite_settings::SettingItem;

struct I18NInitializer;
register_pre_init!(I18NInitializer);
impl PreInitializer for I18NInitializer {
    const INITIALIZER_ID: &'static str = "i18n";
    const DEPENDENCIES: &'static [&'static str] = &["settings"];

    fn init() -> anyhow::Result<()> {
        use gpui_kit::component as gpui_component;
        rust_i18n::extend!(gpui_component);
        rust_i18n::set_locale(General::get().language.as_str());
        Ok(())
    }
}
