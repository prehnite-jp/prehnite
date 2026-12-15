use crate::TString;
use crate::data_options::PrehniteDataOptions;
use crate::database::schema::metadata::{DbMetadata, DbMetadataKey};
use crate::manager::document_index::DocumentIndex;
use sqlx::pool::PoolConnection;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Sqlite, SqlitePool};
use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use tracing::debug;

async fn connect_database(path: impl AsRef<Path>) -> crate::Result<SqlitePool> {
    // DBへの接続を確立
    let pool = SqlitePoolOptions::new()
        .connect_with(
            SqliteConnectOptions::new()
                .filename(path)
                .create_if_missing(true),
        )
        .await?;
    let mut conn = pool.acquire().await?;
    // マイグレーション
    const MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!();
    MIGRATOR.run(&pool).await?;

    // メタデータを設定
    DbMetadata::init_metadata(&mut *conn).await?;
    Ok(pool)
}

#[derive(Debug)]
#[allow(unused)]
pub struct InnerDataManager {
    pub(crate) database_path: PathBuf,
    pub(crate) database_pool: SqlitePool,
    pub(crate) prehnite_id: TString,
    pub(crate) data_options: PrehniteDataOptions,
    pub(crate) document_index: DocumentIndex,
    pub(crate) data_manager_id: jiff::Timestamp,
}

impl PartialEq for InnerDataManager {
    fn eq(&self, other: &Self) -> bool {
        self.data_manager_id == other.data_manager_id
    }
}

impl Eq for InnerDataManager {}

impl PartialOrd for InnerDataManager {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.data_manager_id.partial_cmp(&other.data_manager_id)
    }
}

impl Ord for InnerDataManager {
    fn cmp(&self, other: &Self) -> Ordering {
        self.data_manager_id.cmp(&other.data_manager_id)
    }
}

impl InnerDataManager {
    pub(crate) async fn open_or_create(
        database_path: PathBuf,
        data_options: Option<PrehniteDataOptions>,
    ) -> crate::Result<Self> {
        let database_pool = connect_database(&database_path).await?;
        let prehnite_id = DbMetadata::fetch(
            DbMetadataKey::PrehniteId,
            &mut *database_pool.acquire().await?,
        )
        .await?
        .value
        .ok_or(crate::Error::PrehniteIdMissing)?
        .into();
        debug!("PrehniteId: {}", &prehnite_id);
        let data_options = data_options.unwrap_or_default();
        let document_index = DocumentIndex::open_or_create(
            data_options.clone(),
            &prehnite_id,
            database_pool.clone(),
        )
        .await?;
        let data_manager_id = jiff::Timestamp::now();
        Ok(InnerDataManager {
            database_path,
            database_pool,
            prehnite_id,
            data_options,
            document_index,
            data_manager_id,
        })
    }

    pub(crate) async fn acquire(&self) -> crate::Result<PoolConnection<Sqlite>> {
        Ok(self.database_pool.acquire().await?)
    }

    pub(crate) async fn generate_index(&self) -> crate::Result<()> {
        let mut conn = self.acquire().await?;
        self.document_index.generate_index(&mut *conn).await?;
        Ok(())
    }
}
