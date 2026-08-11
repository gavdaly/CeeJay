pub mod config;
pub mod db;
pub mod ollama;
pub mod search_index;

pub use config::Config;
pub use db::Database;
pub use ollama::OllamaClient;
pub use search_index::{SearchIndex, SearchIndexRow, SearchResultRow};




pub fn init_core() -> &'static str {
    "brain-core initialized"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init_core() {
        assert_eq!(init_core(), "brain-core initialized");
    }
}
