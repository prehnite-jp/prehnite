use gpui_kit::SharedString;
use gpui_kit::component::setting::{SettingGroup, SettingPage};

pub trait PrehniteSettingPage {
    fn title() -> impl Into<SharedString>;
    fn groups() -> impl IntoIterator<Item = SettingGroup>;

    fn description() -> impl Into<SharedString> {
        ""
    }

    fn page() -> SettingPage {
        SettingPage::new(Self::title())
            .description(Self::description())
            .groups(Self::groups())
    }
}
