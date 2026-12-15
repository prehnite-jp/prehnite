use crate::untitled_document_title;
use sha2::{Digest, Sha512};
use sqlx::encode::IsNull;
use sqlx::error::BoxDynError;
use sqlx::{Database, Decode, Encode, Sqlite, Type};

const COMPRESSION_LEVEL: i32 = 12;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DocumentDigestBlob(Vec<u8>);

impl Type<Sqlite> for DocumentDigestBlob {
    fn type_info() -> <Sqlite as Database>::TypeInfo {
        <Vec<u8> as Type<Sqlite>>::type_info()
    }
}

#[allow(unused)]
impl DocumentDigestBlob {
    pub fn new(
        title: Option<impl AsRef<str>>,
        created_at: jiff::Timestamp,
        content: impl AsRef<str>,
    ) -> Self {
        let untitled = untitled_document_title(created_at);
        Self(
            Sha512::new()
                .chain_update(
                    title
                        .as_ref()
                        .map(AsRef::as_ref)
                        .unwrap_or(untitled.as_str()),
                )
                .chain_update(content.as_ref())
                .finalize()
                .to_vec(),
        )
    }

    pub fn to_vec(&self) -> Vec<u8> {
        self.0.clone()
    }

    pub fn into_inner(self) -> Vec<u8> {
        self.0
    }

    pub const fn as_slice(&self) -> &[u8] {
        self.0.as_slice()
    }
}

impl<'r> Decode<'r, Sqlite> for DocumentDigestBlob {
    fn decode(value: <Sqlite as Database>::ValueRef<'r>) -> Result<Self, BoxDynError> {
        Ok(Self(<Vec<u8> as Decode<Sqlite>>::decode(value)?))
    }
}

impl<'r> Encode<'r, Sqlite> for DocumentDigestBlob {
    fn encode_by_ref(
        &self,
        buf: &mut <Sqlite as Database>::ArgumentBuffer,
    ) -> Result<IsNull, BoxDynError> {
        <Vec<u8> as sqlx::Encode<'_, Sqlite>>::encode(self.0.clone(), buf)
    }
    fn produces(&self) -> Option<<Sqlite as Database>::TypeInfo> {
        <Vec<u8> as ::sqlx::encode::Encode<'r, Sqlite>>::produces(&self.0)
    }
    fn size_hint(&self) -> usize {
        <Vec<u8> as ::sqlx::encode::Encode<'r, Sqlite>>::size_hint(&self.0)
    }
}

impl From<Vec<u8>> for DocumentDigestBlob {
    fn from(value: Vec<u8>) -> Self {
        Self(value)
    }
}
