use std::path::Path;

/// Inbox subfolders that map directly to a collection name.
pub const KNOWN_COLLECTIONS: [&str; 7] = [
    "legacy_emails",
    "legacy_documents",
    "legacy_photos",
    "legacy_contacts",
    "household_documents",
    "household_photos",
    "receipts",
];

/// Collection used when a file sits in the inbox root or an unknown folder.
pub const DEFAULT_COLLECTION: &str = "household_documents";

/// Infer the collection for a file from its top-level inbox subfolder.
/// Files in the inbox root or in unrecognized folders default to
/// `household_documents`. The match is case-insensitive.
#[must_use]
pub fn infer_collection(file_path: &Path, inbox_root: &Path) -> String {
    let folder = file_path
        .strip_prefix(inbox_root)
        .ok()
        .and_then(|relative| relative.parent())
        .and_then(|parent| parent.components().next())
        .and_then(|component| component.as_os_str().to_str())
        .map(str::to_lowercase);

    match folder {
        Some(name) if KNOWN_COLLECTIONS.contains(&name.as_str()) => name,
        _ => DEFAULT_COLLECTION.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_infer_collection_from_known_subfolders() {
        let root = PathBuf::from("/inbox");
        let cases = [
            ("legacy_emails", "legacy_emails"),
            ("legacy_documents", "legacy_documents"),
            ("legacy_photos", "legacy_photos"),
            ("legacy_contacts", "legacy_contacts"),
            ("household_documents", "household_documents"),
            ("household_photos", "household_photos"),
            ("receipts", "receipts"),
        ];
        for (folder, expected) in cases {
            let file = root.join(folder).join("item.txt");
            assert_eq!(infer_collection(&file, &root), expected);
        }
    }

    #[test]
    fn test_infer_collection_from_nested_subfolder() {
        let root = PathBuf::from("/inbox");
        let file = root.join("legacy_photos").join("2020").join("holiday.jpg");
        assert_eq!(infer_collection(&file, &root), "legacy_photos");
    }

    #[test]
    fn test_infer_collection_defaults_for_inbox_root() {
        let root = PathBuf::from("/inbox");
        let file = root.join("note.txt");
        assert_eq!(infer_collection(&file, &root), DEFAULT_COLLECTION);
    }

    #[test]
    fn test_infer_collection_defaults_for_unknown_folder() {
        let root = PathBuf::from("/inbox");
        let file = root.join("misc").join("note.txt");
        assert_eq!(infer_collection(&file, &root), DEFAULT_COLLECTION);
    }

    #[test]
    fn test_infer_collection_is_case_insensitive() {
        let root = PathBuf::from("/inbox");
        let file = root.join("Legacy_Emails").join("message.eml");
        assert_eq!(infer_collection(&file, &root), "legacy_emails");
    }

    #[test]
    fn test_infer_collection_ignores_paths_outside_inbox() {
        let root = PathBuf::from("/inbox");
        let file = PathBuf::from("/elsewhere/legacy_emails/item.txt");
        assert_eq!(infer_collection(&file, &root), DEFAULT_COLLECTION);
    }
}
