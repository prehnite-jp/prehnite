use crate::manager::inner_data_manager::InnerDataManager;
use crate::manager::{PrehniteManaged, PrehniteManagedItem};
use std::sync::{Arc, Weak};
use tracing::warn;

#[derive(Clone, Debug, Default)]
pub(crate) struct WeakInnerDataManager(Weak<InnerDataManager>);

impl WeakInnerDataManager {
    pub(crate) fn get(&self) -> crate::Result<Arc<InnerDataManager>> {
        if let Some(x) = Weak::upgrade(&self.0) {
            Ok(x)
        } else {
            // データマネージャは既に閉じられています。
            warn!("The data manager has already been closed.");
            Err(crate::Error::DataManagerClosed)
        }
    }

    pub(crate) fn manager_id(&self) -> crate::Result<jiff::Timestamp> {
        Ok(self.get()?.data_manager_id)
    }

    pub(crate) fn manage<T: PrehniteManagedItem>(&self, item: T) -> PrehniteManaged<T> {
        PrehniteManaged::new(self.clone(), item)
    }
}

impl TryFrom<&WeakInnerDataManager> for Arc<InnerDataManager> {
    type Error = crate::Error;

    fn try_from(value: &WeakInnerDataManager) -> Result<Self, Self::Error> {
        value.get()
    }
}

impl From<Weak<InnerDataManager>> for WeakInnerDataManager {
    fn from(value: Weak<InnerDataManager>) -> Self {
        Self(value)
    }
}
