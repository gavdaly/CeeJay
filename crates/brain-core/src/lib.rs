pub mod chunking;
pub mod collections;
pub mod config;
pub mod db;
pub mod docx_parser;
pub mod duplicates;
pub mod email_parser;
pub mod file_type;
pub mod hashing;
pub mod inbox_walker;
pub mod ollama;
pub mod pdf_parser;
pub mod registration;
pub mod report;
pub mod search_index;
pub mod storage;
pub mod structured_parser;
pub mod text_parser;
pub mod vcf_parser;
pub mod vector;

pub use chunking::{
    chunk_and_store_document, chunk_text, delete_chunks_for_file, delete_source_chunks,
    store_chunks, TextChunk, DEFAULT_CHUNK_OVERLAP, DEFAULT_CHUNK_SIZE,
};
pub use collections::{infer_collection, KNOWN_COLLECTIONS};
pub use config::Config;
pub use db::Database;
pub use docx_parser::{extract_docx_text, is_docx_extension, parse_docx_document};
pub use duplicates::{
    find_existing_by_sha256, import_file, register_file, FileRecord, ImportResult,
};
pub use email_parser::{
    chunk_and_store_email, compose_email_searchable_text, extract_email_attachments,
    is_email_extension, parse_email_document, EmailAttachment, EmailRecord,
};
pub use file_type::{classify_file, FileKind};
pub use hashing::sha256_hex;
pub use inbox_walker::walk_inbox;
pub use ollama::OllamaClient;
pub use pdf_parser::{extract_pdf_text, is_pdf_extension, parse_pdf_document};
pub use registration::{
    file_id_by_path, register_files, RegisteredFile, RegistrationReport, RegistrationResult,
};
pub use report::{IngestFailure, IngestionReport};
pub use search_index::{SearchIndex, SearchIndexRow, SearchResultRow};
pub use storage::{FileStorageService, StoredFileResult};
pub use structured_parser::{
    is_csv_extension, is_json_extension, parse_csv_to_text, parse_json_to_text,
    parse_structured_document,
};
pub use text_parser::{
    is_text_extension, parse_text_document, title_from_filename, DocumentRecord,
};
pub use vcf_parser::{
    chunk_and_store_contact, compose_contact_searchable_text, is_vcf_extension, parse_vcf_contacts,
    ContactRecord,
};
pub use vector::{InMemoryVectorStore, VectorMatch, VectorRecord, VectorStore};

#[must_use]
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
