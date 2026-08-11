pub mod config;
pub mod ollama;

pub use config::Config;
pub use ollama::OllamaClient;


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
