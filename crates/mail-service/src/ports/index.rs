//! SearchIndex: full-text search over what the cache holds (M5). The
//! store's own rows() uses it for queries with words.

pub trait SearchIndex: Send {
    /// Indexes (or re-indexes) a message's text.
    fn index(&mut self, id: i64, from: &str, to: &str, subject: &str, text: &str);
    /// Store ids whose text has every word.
    fn matching(&self, words: &[String]) -> Vec<i64>;
}
