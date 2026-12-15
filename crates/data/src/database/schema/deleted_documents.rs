use crate::DocumentId;
use sqlx::FromRow;

#[allow(unused)]
#[derive(FromRow, Debug, Clone)]
pub(crate) struct DbDeletedDocument {
    pub document_id: DocumentId,
    pub deleted_at: jiff_sqlx::Timestamp,
}
