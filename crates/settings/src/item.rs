use crate::registry::SETTINGS;
use crate::{SettingRegistry, SettingStore};
use serde::{Deserialize, Serialize};
use serde_json::{Value, to_value};
use std::marker::PhantomData;
use std::sync::MutexGuard;
use tracing_unwrap::{OptionExt, ResultExt};

pub trait SettingItem: Default + for<'de> Deserialize<'de> + Serialize {
    const PREFIX: &'static str = "prehnite";
    const ID: &'static str;
    const STORE: SettingStore;

    fn on_save(#[allow(unused)] registry: MutexGuard<SettingRegistry>) -> anyhow::Result<()> {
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
        Self::on_save(locked)?;
        Ok(())
    }
}

pub struct Item(pub(crate) fn() -> Box<dyn BoxableSettingItem>);
inventory::collect!(Item);
impl Item {
    pub const fn new<T: SettingItem + 'static>() -> Item {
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
}

impl<T: SettingItem> BoxableSettingItem for Inner<T> {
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
}
