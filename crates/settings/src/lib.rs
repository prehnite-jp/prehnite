mod components;
mod init;
mod item;
mod registry;

pub use components::PrehniteSettingPage;
pub use item::{Item, PrehniteSettingItem};
pub use registry::{SettingRegistry, SettingStore};

#[macro_export]
macro_rules! register_setting_item {
    ($item:ty) => {
        ::inventory::submit! { $crate::Item::new::<$item>() }
    };
}
