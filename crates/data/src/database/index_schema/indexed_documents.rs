use crate::DocumentId;
use crate::database::document_digest_blob::DocumentDigestBlob;
use crate::database::schema::document::DbDocument;
use sqlx::{FromRow, SqliteConnection, query, query_as};

#[derive(FromRow, Debug, Clone, PartialEq, Eq)]
pub struct DbIndexedDocument {
    pub id: i64,
    pub digest: DocumentDigestBlob,
}

impl DbIndexedDocument {
    pub async fn upsert(conn: &mut SqliteConnection, document: DbDocument) -> crate::Result<Self> {
        Ok(query_as("INSERT INTO indexed_documents(id, digest) VALUES (?1, ?2) ON CONFLICT DO UPDATE SET digest = ?2 WHERE id = ?1 RETURNING *")
            .bind(document.id)
            .bind(document.digest)
            .fetch_one(conn).await?)
    }

    pub async fn delete(conn: &mut SqliteConnection, document_id: DocumentId) -> crate::Result<()> {
        query("DELETE FROM indexed_documents WHERE id = ?")
            .bind(document_id)
            .execute(conn)
            .await?;
        Ok(())
    }

    pub async fn fetch_all(conn: &mut SqliteConnection) -> crate::Result<Vec<Self>> {
        Ok(query_as("SELECT * FROM indexed_documents")
            .fetch_all(conn)
            .await?)
    }

    pub async fn fetch_optional(
        conn: &mut SqliteConnection,
        document_id: DocumentId,
    ) -> crate::Result<Option<Self>> {
        Ok(query_as("SELECT * FROM indexed_documents WHERE id = ?")
            .bind(document_id)
            .fetch_optional(conn)
            .await?)
    }
}
