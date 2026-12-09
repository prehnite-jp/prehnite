mod lang_ja;

use crate::tantivy::tokenizer::TantivyTokenizer;
use crate::tantivy::tokenizer::boxable::BoxableTantivyTokenizer;
use serde::{Deserialize, Serialize};
use std::fmt::Debug;
use strum::{Display, EnumString};
use tantivy::tokenizer::TextAnalyzer;

pub use lang_ja::*;

#[derive(Default, Clone, Debug, Deserialize, Serialize, EnumString, Display, Copy)]
pub enum TantivyTokenizers {
    #[default]
    Default,
    Raw,
    EnStem,
    LangJa,
}
impl BoxableTantivyTokenizer for TantivyTokenizers {
    fn tokenizer_name(&self) -> &'static str {
        match self {
            TantivyTokenizers::Default => "default",
            TantivyTokenizers::Raw => "raw",
            TantivyTokenizers::EnStem => "en_stem",
            TantivyTokenizers::LangJa => TokenizerLangJa::new().tokenizer_name(),
        }
    }

    fn text_analyzer(&self) -> Option<TextAnalyzer> {
        match self {
            TantivyTokenizers::LangJa => {
                BoxableTantivyTokenizer::text_analyzer(&TokenizerLangJa::new())
            }
            _ => None,
        }
    }
}
