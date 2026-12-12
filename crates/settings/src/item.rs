use crate::SettingStore;
use crate::registry::SETTINGS;
use serde::{Deserialize, Serialize};
use serde_json::{Value, to_value};
use std::marker::PhantomData;
use tracing_unwrap::{OptionExt, ResultExt};

pub trait PrehniteSettingItem: Default + for<'de> Deserialize<'de> + Serialize {
    const PREFIX: &'static str = "prehnite";
    const ID: &'static str;
    const STORE: SettingStore;

    fn after_save() -> anyhow::Result<()> {
        Ok(())
    }

    fn get() -> Self {
        SETTINGS
            .get()
            .expect_or_log("prehnite-settings is not initialized.")
            .lock()
            .unwrap_or_log()
            .get(Self::STORE, Self::PREFIX, Self::ID)
            .unwrap_or_default()
    }

    fn save(&self) -> anyhow::Result<()> {
        let mut locked = SETTINGS
            .get()
            .expect_or_log("prehnite-settings is not initialized.")
            .lock()
            .unwrap_or_log();
        locked.set(Self::STORE, Self::PREFIX, Self::ID, self);
        locked.save()?;
        drop(locked);
        Self::after_save()?;
        Ok(())
    }
}

pub struct Item(pub(crate) fn() -> Box<dyn BoxableSettingItem>);
inventory::collect!(Item);
impl Item {
    pub const fn new<T: PrehniteSettingItem + 'static>() -> Item {
        Self(|| Box::new(Inner::<T>::new()))
    }
}

struct Inner<T>(PhantomData<T>);

impl<T> Inner<T> {
    fn new() -> Self {
        Self(PhantomData::<T>::default())
    }
}

pub(crate) trait BoxableSettingItem {
    fn prefix(&self) -> &'static str;
    fn id(&self) -> &'static str;
    fn store(&self) -> SettingStore;
    fn default(&self) -> Value;
    fn after_save(&self) -> anyhow::Result<()>;
}

impl<T: PrehniteSettingItem> BoxableSettingItem for Inner<T> {
    fn prefix(&self) -> &'static str {
        T::PREFIX
    }

    fn id(&self) -> &'static str {
        T::ID
    }

    fn store(&self) -> SettingStore {
        T::STORE
    }

    fn default(&self) -> Value {
        to_value(T::default()).expect_or_log("Failed to convert default value of setting item.")
    }

    fn after_save(&self) -> anyhow::Result<()> {
        T::after_save()
    }
}
