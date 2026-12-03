pub(super) fn init() {
    use gpui_kit::component as gpui_component;
    rust_i18n::extend!(gpui_component);
    rust_i18n::set_locale(
        sys_locale::get_locale()
            .as_ref()
            .map(String::as_str)
            .unwrap_or("en"),
    )
}
