mod builtin;

use tantivy::tokenizer::TextAnalyzer;

pub use builtin::*;

pub(crate) trait TantivyTokenizer: Send + Sync {
    const TOKENIZER_NAME: &'static str;
    fn text_analyzer() -> TextAnalyzer;
}
