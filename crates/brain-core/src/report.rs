use anyhow::{Context, Result};
use serde::Serialize;
use std::path::Path;

/// A single file that failed to register during ingestion.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct IngestFailure {
    pub path: String,
    pub reason: String,
}

/// Summarizes a full ingestion run: what was discovered, what was imported,
/// what already existed, and what failed (with reasons).
#[derive(Debug, Clone, Serialize)]
pub struct IngestionReport {
    pub started_at: String,
    pub finished_at: String,
    pub discovered: usize,
    pub imported: usize,
    pub duplicates: usize,
    pub documents_parsed: usize,
    pub documents_needing_ocr: usize,
    pub documents_needing_parser_upgrade: usize,
    pub emails_parsed: usize,
    pub attachments_extracted: usize,
    pub contacts_parsed: usize,
    pub contacts_needing_parser_upgrade: usize,
    pub chunks_created: usize,
    pub failed: usize,
    pub failures: Vec<IngestFailure>,
}

impl IngestionReport {
    #[must_use]
    pub fn new(discovered: usize) -> Self {
        Self {
            started_at: chrono::Utc::now().to_rfc3339(),
            finished_at: String::new(),
            discovered,
            imported: 0,
            duplicates: 0,
            documents_parsed: 0,
            documents_needing_ocr: 0,
            documents_needing_parser_upgrade: 0,
            emails_parsed: 0,
            attachments_extracted: 0,
            contacts_parsed: 0,
            contacts_needing_parser_upgrade: 0,
            chunks_created: 0,
            failed: 0,
            failures: Vec::new(),
        }
    }

    pub fn record_imported(&mut self, count: usize) {
        self.imported += count;
    }

    pub fn record_duplicates(&mut self, count: usize) {
        self.duplicates += count;
    }

    pub fn record_documents_parsed(&mut self, count: usize) {
        self.documents_parsed += count;
    }

    pub fn record_documents_needing_ocr(&mut self, count: usize) {
        self.documents_needing_ocr += count;
    }

    pub fn record_documents_needing_parser_upgrade(&mut self, count: usize) {
        self.documents_needing_parser_upgrade += count;
    }

    pub fn record_emails_parsed(&mut self, count: usize) {
        self.emails_parsed += count;
    }

    pub fn record_attachments_extracted(&mut self, count: usize) {
        self.attachments_extracted += count;
    }

    pub fn record_contacts_parsed(&mut self, count: usize) {
        self.contacts_parsed += count;
    }

    pub fn record_contacts_needing_parser_upgrade(&mut self, count: usize) {
        self.contacts_needing_parser_upgrade += count;
    }

    pub fn record_chunks_created(&mut self, count: usize) {
        self.chunks_created += count;
    }

    pub fn record_failure(&mut self, path: String, reason: String) {
        self.failures.push(IngestFailure { path, reason });
        self.failed += 1;
    }

    pub fn finish(&mut self) {
        self.finished_at = chrono::Utc::now().to_rfc3339();
    }

    /// Write the report as pretty JSON to `path`, creating parent directories.
    ///
    /// # Errors
    ///
    /// Returns an error if the parent directory cannot be created, the report
    /// cannot be serialized, or the file cannot be written.
    pub fn write_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).with_context(|| {
                format!("Failed to create report directory: {}", parent.display())
            })?;
        }
        let json =
            serde_json::to_string_pretty(self).context("Failed to serialize ingestion report")?;
        std::fs::write(path, json)
            .with_context(|| format!("Failed to write ingestion report: {}", path.display()))?;
        Ok(())
    }

    /// Render a human-readable summary table.
    #[must_use]
    pub fn summary_table(&self) -> String {
        format!(
            "Ingestion summary\n\
             ----------------\n\
             {:<12} {}\n\
             {:<12} {}\n\
             {:<12} {}\n\
             {:<12} {}\n\
             {:<12} {}\n\
             {:<12} {}\n\
             {:<12} {}\n\
             {:<12} {}\n\
             {:<12} {}\n\
             {:<12} {}\n\
             {:<12} {}\n\
             {:<12} {}\n\
             {:<12} {}",
            "Discovered:",
            self.discovered,
            "Imported:",
            self.imported,
            "Duplicates:",
            self.duplicates,
            "Documents parsed:",
            self.documents_parsed,
            "Documents needing OCR:",
            self.documents_needing_ocr,
            "Docs needing parser upgrade:",
            self.documents_needing_parser_upgrade,
            "Emails parsed:",
            self.emails_parsed,
            "Attachments extracted:",
            self.attachments_extracted,
            "Contacts parsed:",
            self.contacts_parsed,
            "Contacts needing parser upgrade:",
            self.contacts_needing_parser_upgrade,
            "Chunks created:",
            self.chunks_created,
            "Failed:",
            self.failed,
            "Total:",
            self.imported + self.duplicates + self.failed,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_report_counts_and_serialization() {
        let mut report = IngestionReport::new(4);
        report.record_imported(2);
        report.record_duplicates(1);
        report.record_failure("a.txt".to_string(), "boom".to_string());
        report.finish();

        assert_eq!(report.discovered, 4);
        assert_eq!(report.imported, 2);
        assert_eq!(report.duplicates, 1);
        assert_eq!(report.failed, 1);
        assert!(!report.finished_at.is_empty());

        let json = serde_json::to_string(&report).unwrap();
        assert!(json.contains("\"imported\":2"));
        assert!(json.contains("\"reason\":\"boom\""));
    }

    #[test]
    fn test_report_write_to_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("db").join("last-ingest-report.json");
        let mut report = IngestionReport::new(1);
        report.record_imported(1);
        report.finish();

        report.write_to(&path).unwrap();
        assert!(path.exists());
        let parsed: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(parsed["imported"], 1);
    }
}
