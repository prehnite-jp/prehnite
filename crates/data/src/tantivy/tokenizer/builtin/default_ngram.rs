use crate::TantivyTokenizer;
use tantivy::tokenizer::{NgramTokenizer, TextAnalyzer};

pub struct TokenizerDefaultNgram;

impl TantivyTokenizer for TokenizerDefaultNgram {
    const TOKENIZER_NAME: &'static str = "ngram";

    fn text_analyzer() -> TextAnalyzer {
        NgramTokenizer::new(2, 3, false).unwrap().into()
    }
}
