use crate::SettingRegistry;
use crate::registry::SETTINGS;
use prehnite_initializer::{PreInitializer, register_pre_init};
use std::sync::Mutex;

struct SettingsPreInitializer;
register_pre_init!(SettingsPreInitializer);
impl PreInitializer for SettingsPreInitializer {
    const INITIALIZER_ID: &'static str = "settings";
    const DEPENDENCIES: &'static [&'static str] = &["path"];

    fn init() -> anyhow::Result<()> {
        SETTINGS
            .set(Mutex::new(SettingRegistry::open_or_create()?))
            .ok();
        Ok(())
    }
}
