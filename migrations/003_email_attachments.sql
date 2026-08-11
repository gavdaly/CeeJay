-- 003_email_attachments.sql: Email attachment storage and linking

-- Links an extracted attachment file (row in `files`) to the parent email.
-- Deleting an email row cascades to its attachment links; the underlying
-- `files` rows (stored originals) are kept so originals are never lost.
CREATE TABLE IF NOT EXISTS email_attachments (
    id TEXT PRIMARY KEY,
    email_id TEXT NOT NULL REFERENCES emails(id) ON DELETE CASCADE,
    file_id TEXT NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    original_name TEXT NOT NULL,
    mime_type TEXT NOT NULL,
    size_bytes INTEGER NOT NULL,
    is_inline INTEGER NOT NULL DEFAULT 0,
    content_id TEXT,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_email_attachments_email_id ON email_attachments(email_id);
CREATE INDEX IF NOT EXISTS idx_email_attachments_file_id ON email_attachments(file_id);
