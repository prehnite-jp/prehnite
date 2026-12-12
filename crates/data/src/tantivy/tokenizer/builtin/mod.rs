mod default_ngram;
mod lang_ja;

use crate::tantivy::tokenizer::TantivyTokenizer;
use serde::{Deserialize, Serialize};
use std::fmt::Debug;
use strum::{Display, EnumString, VariantArray};
use tantivy::tokenizer::TextAnalyzer;

use crate::tantivy::tokenizer::builtin::default_ngram::TokenizerDefaultNgram;
pub use lang_ja::*;

#[derive(
    Default, Clone, Debug, Deserialize, Serialize, EnumString, VariantArray, Display, Copy,
)]
pub enum TantivyTokenizers {
    #[default]
    Ngram,
    LangJa,
}
impl TantivyTokenizers {
    pub(crate) fn tokenizer_name(&self) -> &'static str {
        match self {
            TantivyTokenizers::Ngram => TokenizerDefaultNgram::TOKENIZER_NAME,
            TantivyTokenizers::LangJa => TokenizerLangJa::TOKENIZER_NAME,
        }
    }

    pub(crate) fn text_analyzer(&self) -> TextAnalyzer {
        match self {
            TantivyTokenizers::Ngram => TokenizerDefaultNgram::text_analyzer(),
            TantivyTokenizers::LangJa => TokenizerLangJa::text_analyzer(),
        }
    }
}
