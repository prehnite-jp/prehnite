use crate::data_options::PrehniteDataOptions;
use crate::database::schema::metadata::{DbMetadata, DbMetadataKey};
use crate::database::schema::rel_doc_and_tag::DbRelDocsAndTags;
use crate::models::DocumentFields;
use crate::{BoxableTantivyTokenizer, Document, DocumentId, DocumentSchema, TantivyTokenizers};
use debug_ignore::DebugIgnore;
use sqlx::{SqliteConnection, SqlitePool};
use std::ops::Deref;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::{Mutex, MutexGuard};
use tantivy::directory::MmapDirectory;
use tantivy::query::{Query, QueryParser};
use tantivy::query_grammar::{UserInputAst, UserInputLeaf, parse_query};
use tantivy::{Index, IndexWriter, Term};
use tokio::fs::{create_dir_all, remove_dir_all};
use tracing_unwrap::ResultExt;

#[allow(unused)]
#[derive(Debug)]
pub struct DocumentIndex {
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
        conn: SqlitePool,
    ) -> crate::Result<Self> {
        let prehnite_id =
            DbMetadata::fetch(DbMetadataKey::PrehniteId, &mut *conn.acquire().await?).await?;
        let tokenizer = DbMetadata::fetch(DbMetadataKey::Tokenizer, &mut *conn.acquire().await?)
            .await?
            .value
            .or_else(|| DbMetadataKey::Tokenizer.default_value())
            .and_then(|x| TantivyTokenizers::from_str(&x).ok_or_log())
            .unwrap_or_default();
        let assigned_dir = data_options
            .index_cache_base_dir
            .join(prehnite_id.value.ok_or(crate::Error::PrehniteIdMissing)?);
        create_dir_all(&assigned_dir).await?;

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
        if let Some(analyzer) = tokenizer.text_analyzer() {
            index
                .tokenizers()
                .register(tokenizer.tokenizer_name(), analyzer);
        }
        let writer = Mutex::new(index.writer(100_000_000)?).into();
        let parser = DebugIgnore(QueryParser::for_index(
            &index,
            vec![DocumentFields::TITLE, DocumentFields::CONTENT],
        ));
        Ok(Self {
            assigned_dir,
            index,
            writer: DebugIgnore(writer),
            parser,
        })
    }

    fn writer(&self) -> MutexGuard<'_, IndexWriter> {
        self.writer.lock().unwrap()
    }

    pub(crate) fn delete(&self, document_id: DocumentId) -> crate::Result<()> {
        let mut w = self.writer();
        w.delete_term(Term::from_field_i64(
            DocumentFields::DOCUMENT_ID,
            *document_id,
        ));
        w.commit()?;
        Ok(())
    }

    pub(crate) fn upsert(&self, document: Document) -> crate::Result<()> {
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
}
