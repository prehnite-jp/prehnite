use crate::Item;
use prehnite_shared::path;
use serde::{Deserialize, Serialize};
use serde_json::{Value, from_value, to_value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use strum::VariantArray;
use tracing_unwrap::ResultExt;

pub(crate) static SETTINGS: OnceLock<Mutex<SettingRegistry>> = OnceLock::new();

#[derive(
    Debug, Ord, PartialOrd, Eq, PartialEq, Clone, Copy, Hash, VariantArray, strum::Display,
)]
pub enum SettingStore {
    Global,
    Cache,
}

impl SettingStore {
    fn file_path(&self) -> PathBuf {
        match self {
            SettingStore::Global => path::app_dir().join("settings.json"),
            SettingStore::Cache => path::cache_dir().join("settings.json"),
        }
    }
}

#[derive(Debug)]
pub struct SettingRegistry {
    stores: HashMap<SettingStore, BTreeMap<String, BTreeMap<String, Value>>>,
    changed: HashSet<SettingStore>,
}

impl SettingRegistry {
    fn open() -> anyhow::Result<Self> {
        let mut registry = SettingRegistry {
            stores: Default::default(),
            changed: Default::default(),
        };
        for store in SettingStore::VARIANTS {
            let path = store.file_path();
            if path.is_file() {
                registry
                    .stores
                    .insert(*store, serde_json::from_reader(File::open(path)?)?);
            }
        }
        Ok(registry)
    }

    pub(crate) fn open_or_create() -> anyhow::Result<Self> {
        let mut registry = SettingRegistry::open()?;
        let mut registered = HashSet::new();
        for item in inventory::iter::<Item> {
            let item = item.0();
            let store = item.store();
            let prefix = item.prefix();
            let id = item.id();
            if !registry.is_exists(store, prefix, id) {
                registry.set(store, prefix, id, &item.default());
            }
            if !registered.insert((store, prefix, id)) {
                return Err(anyhow::anyhow!(
                    "setting item conflicted: {}.{}.{}",
                    store,
                    prefix,
                    id
                ));
            }
        }
        registry.save()?;
        Ok(registry)
    }

    pub fn save(&mut self) -> anyhow::Result<()> {
        for store in self.changed.iter() {
            let mut file = File::create(store.file_path())?;
            file.write_all(serde_json::to_string(&self.stores.get(store))?.as_bytes())?;
            file.flush()?;
        }
        self.changed.clear();
        Ok(())
    }

    pub fn is_exists(&self, store: SettingStore, prefix: &str, id: &str) -> bool {
        let x = move || self.stores.get(&store)?.get(prefix)?.get(id);
        x().is_some()
    }

    pub fn get<T>(&self, store: SettingStore, prefix: &str, id: &str) -> Option<T>
    where
        T: for<'de> Deserialize<'de>,
    {
        from_value(self.stores.get(&store)?.get(prefix)?.get(id)?.clone()).ok_or_log()
    }

    pub fn set<T: Serialize>(
        &mut self,
        store: SettingStore,
        prefix: &str,
        id: &str,
        value: &T,
    ) -> Option<Value> {
        self.changed.insert(store);
        self.stores
            .entry(store)
            .or_insert_with(Default::default)
            .entry(prefix.into())
            .or_insert_with(Default::default)
            .insert(id.into(), to_value(value).unwrap_or_log())
    }
}
