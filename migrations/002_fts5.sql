-- 002_fts5.sql: FTS5 Virtual Table for Keyword Search

CREATE VIRTUAL TABLE IF NOT EXISTS search_index USING fts5(
    source_type UNINDEXED,
    source_id UNINDEXED,
    collection UNINDEXED,
    title,
    body,
    tokenize='unicode61'
);
