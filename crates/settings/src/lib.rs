mod init;
mod item;
mod registry;

pub use item::{Item, SettingItem};
pub use registry::{SettingRegistry, SettingStore};

#[macro_export]
macro_rules! register_setting_item {
    ($item:ty) => {
        ::inventory::submit! { $crate::Item::new::<$item>() }
    };
}
