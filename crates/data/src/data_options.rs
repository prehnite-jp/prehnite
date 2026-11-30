use crate::TantivyTokenizers;
use derive_builder::Builder;
use prehnite_shared::path::index_cache_dir;
use std::path::PathBuf;

#[derive(Builder, Clone, Debug)]
#[builder(default)]
pub struct PrehniteDataOptions {
    #[builder(setter(into))]
    pub tokenizer: TantivyTokenizers,
    #[builder(setter(into))]
    pub index_cache_base_dir: PathBuf,
}

impl Default for PrehniteDataOptions {
    fn default() -> Self {
        PrehniteDataOptions {
            tokenizer: Default::default(),
            index_cache_base_dir: index_cache_dir(),
        }
    }
}
