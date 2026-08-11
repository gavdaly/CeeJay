-- 001_initial.sql: Initial Core Tables for Family Brain

-- 1. Files table
CREATE TABLE IF NOT EXISTS files (
    id TEXT PRIMARY KEY,
    sha256 TEXT NOT NULL UNIQUE,
    original_name TEXT NOT NULL,
    original_path TEXT NOT NULL,
    stored_path TEXT NOT NULL,
    mime_type TEXT NOT NULL,
    file_kind TEXT NOT NULL,
    collection TEXT NOT NULL,
    size_bytes INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_files_sha256 ON files(sha256);
CREATE INDEX IF NOT EXISTS idx_files_collection ON files(collection);
CREATE INDEX IF NOT EXISTS idx_files_file_kind ON files(file_kind);

-- 2. Documents table
CREATE TABLE IF NOT EXISTS documents (
    id TEXT PRIMARY KEY,
    file_id TEXT NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    format TEXT NOT NULL,
    collection TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'indexed',
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_documents_file_id ON documents(file_id);
CREATE INDEX IF NOT EXISTS idx_documents_collection ON documents(collection);

-- 3. Emails table
CREATE TABLE IF NOT EXISTS emails (
    id TEXT PRIMARY KEY,
    file_id TEXT NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    subject TEXT NOT NULL,
    sender TEXT NOT NULL,
    recipients TEXT NOT NULL,
    cc TEXT,
    date_sent TEXT NOT NULL,
    body_text TEXT NOT NULL,
    body_html TEXT,
    collection TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_emails_file_id ON emails(file_id);
CREATE INDEX IF NOT EXISTS idx_emails_collection ON emails(collection);

-- 4. Photos table
CREATE TABLE IF NOT EXISTS photos (
    id TEXT PRIMARY KEY,
    file_id TEXT NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    thumbnail_path TEXT,
    date_taken TEXT,
    camera_make TEXT,
    camera_model TEXT,
    gps_lat REAL,
    gps_lon REAL,
    exif_json TEXT,
    ocr_text TEXT,
    vision_caption TEXT,
    status TEXT NOT NULL DEFAULT 'pending',
    collection TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_photos_file_id ON photos(file_id);
CREATE INDEX IF NOT EXISTS idx_photos_collection ON photos(collection);

-- 5. Contacts table
CREATE TABLE IF NOT EXISTS contacts (
    id TEXT PRIMARY KEY,
    file_id TEXT REFERENCES files(id) ON DELETE SET NULL,
    name TEXT NOT NULL,
    phones_json TEXT,
    emails_json TEXT,
    organization TEXT,
    notes TEXT,
    collection TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'indexed',
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_contacts_file_id ON contacts(file_id);

-- 6. Receipts table
CREATE TABLE IF NOT EXISTS receipts (
    id TEXT PRIMARY KEY,
    file_id TEXT REFERENCES files(id) ON DELETE SET NULL,
    transaction_id TEXT,
    merchant TEXT,
    amount REAL,
    date TEXT,
    ocr_text TEXT,
    image_path TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_receipts_file_id ON receipts(file_id);

-- 7. Chunks table
CREATE TABLE IF NOT EXISTS chunks (
    id TEXT PRIMARY KEY,
    source_type TEXT NOT NULL,
    source_id TEXT NOT NULL,
    file_id TEXT REFERENCES files(id) ON DELETE CASCADE,
    chunk_index INTEGER NOT NULL,
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    collection TEXT NOT NULL,
    is_embedded INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_chunks_source ON chunks(source_type, source_id);
CREATE INDEX IF NOT EXISTS idx_chunks_collection ON chunks(collection);
CREATE INDEX IF NOT EXISTS idx_chunks_is_embedded ON chunks(is_embedded);

-- 8. Chat messages table
CREATE TABLE IF NOT EXISTS chat_messages (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL,
    role TEXT NOT NULL,
    content TEXT NOT NULL,
    citations_json TEXT,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_chat_messages_session ON chat_messages(session_id);
