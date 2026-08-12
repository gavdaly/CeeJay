use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Document,
    Photo,
    Email,
    Contact,
    Unknown,
}

impl FileKind {
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            FileKind::Document => "document",
            FileKind::Photo => "photo",
            FileKind::Email => "email",
            FileKind::Contact => "contact",
            FileKind::Unknown => "unknown",
        }
    }
}

fn kind_from_extension(extension: &str) -> FileKind {
    match extension {
        "txt" | "md" | "markdown" | "pdf" | "docx" | "doc" | "odt" | "rtf" | "csv" | "json"
        | "html" | "htm" | "xls" | "xlsx" | "ppt" | "pptx" => FileKind::Document,
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "heic" | "heif" | "tif" | "tiff" | "bmp"
        | "raw" | "cr2" | "nef" | "arw" => FileKind::Photo,
        "eml" | "msg" | "mbox" => FileKind::Email,
        "vcf" | "vcard" => FileKind::Contact,
        _ => FileKind::Unknown,
    }
}

fn mime_from_extension(extension: &str) -> Option<&'static str> {
    match extension {
        "txt" => Some("text/plain"),
        "md" | "markdown" => Some("text/markdown"),
        "pdf" => Some("application/pdf"),
        "docx" => Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
        "doc" => Some("application/msword"),
        "odt" => Some("application/vnd.oasis.opendocument.text"),
        "rtf" => Some("application/rtf"),
        "csv" => Some("text/csv"),
        "json" => Some("application/json"),
        "html" | "htm" => Some("text/html"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "png" => Some("image/png"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        "heic" | "heif" => Some("image/heic"),
        "tif" | "tiff" => Some("image/tiff"),
        "bmp" => Some("image/bmp"),
        "eml" => Some("message/rfc822"),
        "msg" => Some("application/vnd.ms-outlook"),
        "vcf" | "vcard" => Some("text/vcard"),
        "xlsx" => Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        "xls" => Some("application/vnd.ms-excel"),
        _ => None,
    }
}

/// Classify a file by extension, returning the MIME type and file kind.
/// Falls back to `application/octet-stream` and `unknown` when the extension
/// is not recognized.
#[must_use]
pub fn classify_file(path: &Path) -> (String, FileKind) {
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_lowercase)
        .unwrap_or_default();

    let mime = mime_from_extension(&extension).unwrap_or("application/octet-stream");
    let kind = kind_from_extension(&extension);
    (mime.to_string(), kind)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn path(name: &str) -> PathBuf {
        PathBuf::from(name)
    }

    #[test]
    fn test_classify_document() {
        let (mime, kind) = classify_file(&path("letter.txt"));
        assert_eq!(mime, "text/plain");
        assert_eq!(kind, FileKind::Document);
    }

    #[test]
    fn test_classify_photo() {
        let (mime, kind) = classify_file(&path("holiday.jpg"));
        assert_eq!(mime, "image/jpeg");
        assert_eq!(kind, FileKind::Photo);
    }

    #[test]
    fn test_classify_email() {
        let (mime, kind) = classify_file(&path("message.eml"));
        assert_eq!(mime, "message/rfc822");
        assert_eq!(kind, FileKind::Email);
    }

    #[test]
    fn test_classify_contact() {
        let (mime, kind) = classify_file(&path("contacts.vcf"));
        assert_eq!(mime, "text/vcard");
        assert_eq!(kind, FileKind::Contact);
    }

    #[test]
    fn test_classify_unknown() {
        let (mime, kind) = classify_file(&path("mystery.xyz"));
        assert_eq!(mime, "application/octet-stream");
        assert_eq!(kind, FileKind::Unknown);
    }

    #[test]
    fn test_classify_extension_is_case_insensitive() {
        let (_, kind) = classify_file(&path("PHOTO.JPG"));
        assert_eq!(kind, FileKind::Photo);
    }

    #[test]
    fn test_classify_no_extension() {
        let (mime, kind) = classify_file(&path("README"));
        assert_eq!(mime, "application/octet-stream");
        assert_eq!(kind, FileKind::Unknown);
    }
}
