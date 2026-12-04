use prehnite_initializer::{PreInitializer, register_pre_init};

#[derive(Default)]
struct I18NInitializer;
register_pre_init!(I18NInitializer);
impl PreInitializer for I18NInitializer {
    const INITIALIZER_ID: &'static str = "i18n";
    const DEPENDENCIES: &'static [&'static str] = &[];

    fn init() -> anyhow::Result<()> {
        use gpui_kit::component as gpui_component;
        rust_i18n::extend!(gpui_component);
        rust_i18n::set_locale(
            sys_locale::get_locale()
                .as_ref()
                .map(String::as_str)
                .unwrap_or("en"),
        );
        Ok(())
    }
}
