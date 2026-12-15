use crate::data_options::PrehniteDataOptions;
use crate::database::document_digest_blob::DocumentDigestBlob;
use crate::database::index_schema::indexed_documents::DbIndexedDocument;
use crate::database::schema::deleted_documents::DbDeletedDocument;
use crate::database::schema::document::DbDocument;
use crate::database::schema::metadata::{DbMetadata, DbMetadataKey};
use crate::database::schema::rel_doc_and_tag::DbRelDocsAndTags;
use crate::database::zstd_compressed_blob::ZstdCompressedBlob;
use crate::models::DocumentFields;
use crate::{Document, DocumentId, DocumentSchema, TString, TantivyTokenizers};
use debug_ignore::DebugIgnore;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{FromRow, SqliteConnection, SqlitePool, query, query_as};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::{Mutex, MutexGuard};
use tantivy::directory::MmapDirectory;
use tantivy::query::{Query, QueryParser};
use tantivy::query_grammar::{UserInputAst, UserInputLeaf, parse_query};
use tantivy::{Index, IndexWriter, Term};
use tokio::fs::{create_dir_all, remove_dir_all};
use tracing_unwrap::ResultExt;

async fn connect_index_db(db_path: impl AsRef<Path>) -> crate::Result<SqlitePool> {
    let pool = SqlitePoolOptions::new()
        .connect_with(
            SqliteConnectOptions::new()
                .filename(db_path)
                .create_if_missing(true),
        )
        .await?;
    // マイグレーション
    const MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./index-migrations");
    MIGRATOR.run(&pool).await?;
    Ok(pool)
}

#[allow(unused)]
#[derive(Debug)]
pub struct DocumentIndex {
    pub(crate) database: SqlitePool,
    pub(crate) assigned_dir: PathBuf,
    pub(crate) index: Index,
    pub(crate) writer: DebugIgnore<Mutex<IndexWriter>>,
    pub(crate) parser: DebugIgnore<QueryParser>,
}

impl Deref for DocumentIndex {
    type Target = Index;

    fn deref(&self) -> &Self::Target {
        &self.index
    }
}

impl DocumentIndex {
    pub(crate) async fn open_or_create(
        data_options: PrehniteDataOptions,
        prehnite_id: &TString,
        conn: SqlitePool,
    ) -> crate::Result<Self> {
        let mut conn = conn.acquire().await?;
        let tokenizer = DbMetadata::fetch(DbMetadataKey::Tokenizer, &mut *conn)
            .await?
            .value
            .or_else(|| DbMetadataKey::Tokenizer.default_value())
            .and_then(|x| TantivyTokenizers::from_str(&x).ok_or_log())
            .unwrap_or_default();
        let assigned_dir = data_options.index_cache_base_dir.join(prehnite_id.as_str());
        create_dir_all(&assigned_dir).await?;

        let db_path = assigned_dir.with_extension("sqlite");
        let database = connect_index_db(&db_path).await?;

        let db_uri = format!("file:{}?mode=ro", db_path.to_string_lossy());

        // INDEXをATTACHする。
        query("ATTACH DATABASE ? AS doc_index")
            .bind(db_uri)
            .execute(&mut *conn)
            .await?;

        let schema = DocumentSchema::new(&tokenizer);
        let index =
            Index::open_or_create(MmapDirectory::open(&assigned_dir)?, schema.clone().into());
        let index = if let Err(tantivy::TantivyError::SchemaError(_)) = index {
            drop(index);
            remove_dir_all(&assigned_dir).await?;
            create_dir_all(&assigned_dir).await?;
            Index::open_or_create(MmapDirectory::open(&assigned_dir)?, schema.clone().into())?
        } else {
            index?
        };
        let index = index;
        index
            .tokenizers()
            .register(tokenizer.tokenizer_name(), tokenizer.text_analyzer());
        let writer = Mutex::new(index.writer(100_000_000)?).into();
        let parser = DebugIgnore(QueryParser::for_index(
            &index,
            vec![DocumentFields::TITLE, DocumentFields::CONTENT],
        ));
        let idx = Self {
            database,
            assigned_dir,
            index,
            writer: DebugIgnore(writer),
            parser,
        };
        idx.generate_index(&mut *conn).await?;
        Ok(idx)
    }

    fn writer(&self) -> MutexGuard<'_, IndexWriter> {
        self.writer.lock().unwrap()
    }

    pub(crate) async fn delete(&self, document_id: DocumentId) -> crate::Result<()> {
        let mut conn = self.database.acquire().await?;
        DbIndexedDocument::delete(&mut *conn, document_id).await?;
        let mut w = self.writer();
        w.delete_term(Term::from_field_i64(
            DocumentFields::DOCUMENT_ID,
            *document_id,
        ));
        w.commit()?;
        Ok(())
    }

    pub(crate) async fn upsert(&self, document: Document) -> crate::Result<()> {
        let mut conn = self.database.acquire().await?;
        DbIndexedDocument::upsert(&mut *conn, DbDocument::from(document.clone())).await?;
        let mut w = self.writer();
        w.delete_term(Term::from_field_i64(
            DocumentFields::DOCUMENT_ID,
            *document.document_id,
        ));
        w.add_document(document.try_into_tantivy()?)?;
        w.commit()?;
        Ok(())
    }

    pub(crate) async fn parse_query_with_tags(
        &self,
        query: impl AsRef<str>,
        tags: Vec<impl AsRef<str>>,
        conn: &mut SqliteConnection,
    ) -> crate::Result<Box<dyn Query>> {
        let parsed = parse_query(query.as_ref())
            .map_err(|e| crate::Error::TantivyQueryParseErrorQueryGrammar(format!("{:?}", e)))?;
        let parsed = if tags.is_empty() {
            parsed
        } else {
            let tag_filter_query = UserInputAst::Leaf(Box::new(UserInputLeaf::Set {
                field: Some("document_id".into()),
                elements: DbRelDocsAndTags::fetch_docs(tags, conn)
                    .await?
                    .into_iter()
                    .map(|x| x.to_string())
                    .collect(),
            }));
            UserInputAst::and(vec![tag_filter_query, parsed])
        };

        Ok(self.parser.build_query_from_user_input_ast(parsed)?)
    }
    
    // TODO: いい感じにする
    pub(crate) async fn generate_index(&self, conn: &mut SqliteConnection) -> crate::Result<()> {
        #[derive(FromRow)]
        struct ChangedDocument {
            id: DocumentId,
            title: Option<ZstdCompressedBlob>,
            content: Option<ZstdCompressedBlob>,
            deleted: Option<bool>,
            created_at: Option<jiff_sqlx::Timestamp>,
            updated_at: Option<jiff_sqlx::Timestamp>,
            digest: Option<DocumentDigestBlob>,
        }

        impl TryFrom<ChangedDocument> for DbDocument {
            type Error = DocumentId;

            fn try_from(
                ChangedDocument {
                    id,
                    title,
                    content,
                    deleted,
                    created_at,
                    updated_at,
                    digest,
                }: ChangedDocument,
            ) -> Result<Self, Self::Error> {
                Ok(Self {
                    id,
                    title,
                    content: content.ok_or(id)?,
                    deleted: deleted.ok_or(id)?,
                    created_at: created_at.ok_or(id)?,
                    updated_at: updated_at.ok_or(id)?,
                    digest: digest.ok_or(id)?,
                })
            }
        }

        let changed = query_as::<_, ChangedDocument>(
            "SELECT COALESCE(A.id, B.id) id, A.title, A.content, A.deleted, A.created_at, A.updated_at, A.digest FROM documents A FULL JOIN doc_index.indexed_documents B ON B.id = A.id WHERE A.digest <> B.digest OR A.digest IS NULL OR B.digest IS NULL"
        ).fetch_all(&mut *conn).await?;

        for doc in changed {
            match DbDocument::try_from(doc) {
                Ok(x) => self.upsert(x.into()).await?,
                Err(x) => self.delete(x).await?,
            }
        }

        Ok(())
    }
}
