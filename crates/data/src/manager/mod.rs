use crate::manager::inner_data_manager::InnerDataManager;
use serde::{Deserialize, Serialize};
use sqlx::pool::PoolConnection;
use sqlx::{Acquire, Sqlite};
use std::ops::Deref;
use std::path::Path;
use std::sync::Arc;

pub mod document_index;
pub mod inner_data_manager;
pub mod managed;
pub mod weak_inner_data_manager;

use crate::manager::weak_inner_data_manager::WeakInnerDataManager;
use crate::{BinderRepository, DocumentRepository, PrehniteDataOptions, TString, TagRepository};
#[cfg(feature = "gpui")]
pub use _gpui_impl::{DataManagerExt, DataManagerStore, DataManagerStoreState};
pub use document_index::*;
pub use managed::*;

#[derive(Deserialize, Serialize, Clone, Copy, Ord, PartialOrd, Eq, PartialEq)]
pub enum SyncStep {
    Delete,
    Upsert,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DataManager(Arc<InnerDataManager>);

impl Deref for DataManager {
    type Target = InnerDataManager;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DataManager {
    pub(crate) fn get_manager(&self) -> Arc<InnerDataManager> {
        self.0.clone()
    }

    pub(crate) async fn acquire(&self) -> crate::Result<PoolConnection<Sqlite>> {
        self.get_manager().acquire().await
    }

    fn weak_manager(&self) -> WeakInnerDataManager {
        Arc::downgrade(&self.0).into()
    }

    fn drop_document_index(&self) -> crate::Result<()> {
        let mut w = self.document_index.writer.lock().unwrap();
        w.delete_all_documents()?;
        w.commit()?;
        Ok(())
    }

    #[tracing::instrument]
    pub fn binders(&self) -> BinderRepository {
        BinderRepository::new(self.weak_manager())
    }

    #[tracing::instrument]
    pub fn documents(&self) -> DocumentRepository {
        DocumentRepository::new(self.weak_manager())
    }

    #[tracing::instrument]
    pub fn tags(&self) -> TagRepository {
        TagRepository::new(self.weak_manager())
    }

    async fn impl_open_or_create(
        db_path: impl AsRef<Path>,
        data_options: Option<PrehniteDataOptions>,
    ) -> crate::Result<Self> {
        let inner = Arc::new(
            InnerDataManager::open_or_create(db_path.as_ref().to_path_buf(), data_options).await?,
        );
        Ok(Self(inner))
    }

    pub fn get_path(&self) -> &Path {
        self.database_path.as_path()
    }

    pub fn get_prehnite_id(&self) -> TString {
        self.prehnite_id.clone()
    }
}

#[cfg(not(feature = "gpui"))]
mod _impl {
    use crate::database::schema::document::DbDocument;
    use crate::manager::DataManager;
    use crate::manager::inner_data_manager::InnerDataManager;
    use crate::{BinderRepository, DocumentRepository, PrehniteDataOptions, TagRepository};
    use sqlx::{Acquire, query};
    use std::path::Path;
    use std::sync::Arc;

    impl DataManager {
        pub async fn open_or_create(
            db_path: impl AsRef<Path>,
            data_options: Option<PrehniteDataOptions>,
        ) -> crate::Result<Self> {
            DataManager::impl_open_or_create(db_path, data_options)
        }

        /// インデックスを再生成します。
        #[tracing::instrument]
        pub async fn regenerate_document_index(&self) -> crate::Result<()> {
            let mut w = self.document_index.writer.lock().unwrap();
                w.delete_all_documents()?;
                w.commit()?;
            query("DELETE FROM indexed_documents WHERE TRUE")
                .execute(&mut *self.acquire().await?)
                .await?;
            self.generate_index().await?;
        }
    }
}

#[cfg(feature = "gpui")]
pub(crate) mod _gpui_impl {
    use crate::manager::DataManager;
    use crate::manager::inner_data_manager::InnerDataManager;
    use crate::{PrehniteDataOptions, TagStore};
    use gpui_kit::*;
    use gpui_tokio_bridge::Tokio;
    use prehnite_initializer::{Initializer, register_init};
    use sqlx::query;
    use std::fs::remove_file;
    use std::ops::Deref;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use tracing_unwrap::ResultExt;

    struct DataManagerStoreInitializer;
    register_init!(DataManagerStoreInitializer);
    impl Initializer for DataManagerStoreInitializer {
        const INITIALIZER_ID: &'static str = "data_manager";
        const DEPENDENCIES: &'static [&'static str] = &["tag_store"];

        fn init(cx: &mut App) -> Result<()> {
            cx.on_action(NewProject::handle);
            cx.on_action(OpenProject::handle);
            cx.on_action(CloseProject::handle);
            let is_opened = DataManagerStoreState::new(cx);
            cx.set_global(is_opened.clone());
            cx.set_global(DataManagerStore::default());
            DataManagerStore::observe_global(cx, move |cx| {
                is_opened.update(cx, |x, cx| {
                    *x = DataManagerStore::get(cx).is_ok();
                    cx.notify()
                });
                TagStore::reload(cx).ok();
            })
            .detach();
            Ok(())
        }
    }

    #[derive(Debug, Default)]
    pub struct DataManagerStore {
        inner: Option<Arc<DataManager>>,
    }

    impl DataManagerStore {
        pub(crate) fn global(cx: &App) -> &DataManagerStore {
            cx.global()
        }

        pub fn observe_global(cx: &mut App, f: impl FnMut(&mut App) + 'static) -> Subscription {
            cx.observe_global::<Self>(f)
        }

        pub fn update(cx: &mut App, manager: DataManager) -> crate::Result<()> {
            cx.update_global::<Self, _>(|g, _cx| {
                g.inner = Some(Arc::new(manager));
            });
            Ok(())
        }

        pub fn close(cx: &mut App) {
            cx.update_global::<Self, _>(|g, _cx| {
                g.inner = None;
            });
            TagStore::clear(cx);
        }

        pub fn get(cx: &App) -> crate::Result<&DataManager> {
            Self::global(cx)
                .inner
                .as_ref()
                .map(Deref::deref)
                .ok_or(crate::Error::GlobalDataManagerNotOpened)
        }

        pub(crate) fn get_owned(cx: &App) -> crate::Result<Arc<DataManager>> {
            Self::global(cx)
                .inner
                .clone()
                .ok_or(crate::Error::GlobalDataManagerNotOpened)
        }

        pub fn is_opened(cx: &App) -> DataManagerStoreState {
            cx.global::<DataManagerStoreState>().clone()
        }
    }

    impl Global for DataManagerStore {}

    pub trait DataManagerExt {
        fn data_manager(&self) -> crate::Result<&DataManager>;
    }

    impl DataManagerExt for App {
        fn data_manager(&self) -> crate::Result<&DataManager> {
            DataManagerStore::get(self)
        }
    }

    #[derive(Clone, Debug)]
    pub struct DataManagerStoreState(Entity<bool>);

    impl Deref for DataManagerStoreState {
        type Target = Entity<bool>;

        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl DataManagerStoreState {
        fn new(cx: &mut App) -> Self {
            Self(cx.new(|_| false))
        }
    }

    impl Global for DataManagerStoreState {}

    impl DataManager {
        pub fn open_or_create<C: AppContext>(
            cx: &mut C,
            db_path: impl AsRef<Path>,
            data_options: Option<PrehniteDataOptions>,
        ) -> Task<crate::Result<Self>> {
            let db_path = db_path.as_ref().to_path_buf();
            Tokio::spawn(cx, async move {
                Ok(Self::impl_open_or_create(db_path, data_options).await?)
            })
        }

        /// インデックスを再生成します。
        pub fn regenerate_document_index<C: AppContext>(
            &self,
            cx: &mut C,
        ) -> Task<crate::Result<()>> {
            let inner = self.0.clone();

            fn func(inner: &Arc<InnerDataManager>) -> crate::Result<()> {
                let mut w = inner.document_index.writer.lock().unwrap();
                w.delete_all_documents()?;
                w.commit()?;
                Ok(())
            }

            Tokio::spawn(cx, async move {
                func(&inner)?;
                query("DELETE FROM indexed_documents WHERE TRUE")
                    .execute(&mut *inner.acquire().await?)
                    .await?;
                inner.generate_index().await?;
                Ok(())
            })
        }
    }

    fn open_data_manager(
        cx: &mut App,
        path: impl AsyncFnOnce(AnyWindowHandle, &mut AsyncApp) -> Option<PathBuf> + Send + 'static,
    ) {
        let window = cx.active_window();
        cx.spawn(async move |cx| {
            let window = window?;
            let path = path(window, cx).await?;
            let dm = DataManager::open_or_create(cx, path, None)
                .await
                .ok_or_log()?;
            cx.update(|cx| DataManagerStore::update(cx, dm))
                .ok_or_log()?;
            Some(())
        })
        .detach();
    }

    actions!(prehnite, [NewProject, OpenProject, CloseProject,]);

    impl NewProject {
        fn handle(&self, cx: &mut App) {
            open_data_manager(cx, async move |window, cx| {
                let path = window
                    .update(cx, |_, w, _| {
                        rfd::AsyncFileDialog::new()
                            .add_filter("Prehnite project", &["prehnite"])
                            .set_parent(w)
                            .save_file()
                    })
                    .ok()?
                    .await?
                    .path()
                    .to_path_buf();
                if path.is_file() {
                    cx.update(|cx| DataManagerStore::close(cx));
                    remove_file(&path).ok_or_log()?;
                }
                Some(path)
            })
        }
    }

    impl OpenProject {
        fn handle(&self, cx: &mut App) {
            open_data_manager(cx, async move |window, cx| {
                Some(
                    window
                        .update(cx, |_, w, _| {
                            rfd::AsyncFileDialog::new()
                                .add_filter("Prehnite project", &["prehnite"])
                                .set_parent(w)
                        })
                        .ok()?
                        .pick_file()
                        .await?
                        .path()
                        .to_path_buf(),
                )
            });
        }
    }

    impl CloseProject {
        fn handle(&self, cx: &mut App) {
            DataManagerStore::close(cx);
        }
    }
}
