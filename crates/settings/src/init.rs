use crate::registry::SETTINGS;
use crate::{Item, SettingRegistry};
use prehnite_initializer::{PreInitializer, register_pre_init};
use std::sync::Mutex;
use tracing::debug;

struct SettingsPreInitializer;
register_pre_init!(SettingsPreInitializer);
impl PreInitializer for SettingsPreInitializer {
    const INITIALIZER_ID: &'static str = "settings";
    const DEPENDENCIES: &'static [&'static str] = &["path"];

    fn init() -> anyhow::Result<()> {
        SETTINGS
            .set(Mutex::new(SettingRegistry::open_or_create()?))
            .ok();
        for item in inventory::iter::<Item> {
            let item = item.0();
            debug!(
                "pre-initialize setting: {}.{}.{}",
                item.store(),
                item.prefix(),
                item.id()
            );
            item.after_save()?;
        }
        Ok(())
    }
}
