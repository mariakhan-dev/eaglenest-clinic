use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BackupHistoryDto {
    pub id: String,
    pub kind: String,
    pub status: String,
    pub destination_path: String,
    pub package_name: String,
    pub checksum_sha256: String,
    pub bytes_total: i64,
    pub schema_version: i64,
    pub app_version: String,
    pub created_at: String,
    pub created_by: Option<String>,
    pub verified_at: Option<String>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BackupSettingsDto {
    pub destination_dir: String,
    pub auto_on_close: bool,
    pub retention_count: i64,
    pub interval_minutes: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBackupSettingsRequest {
    pub destination_dir: String,
    pub auto_on_close: bool,
    pub retention_count: i64,
    pub interval_minutes: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateBackupRequest {
    pub kind: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyBackupRequest {
    pub package_path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreBackupRequest {
    pub package_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupManifest {
    pub manifest_version: u32,
    pub app_version: String,
    pub schema_version: i64,
    pub created_at: String,
    pub kind: String,
    pub files: Vec<BackupManifestFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupManifestFile {
    pub name: String,
    pub sha256: String,
    pub bytes: u64,
}

/// Database file every restore package must contain.
pub const MANIFEST_DB_FILE: &str = "clinic.db";

/// Manifest file names must be plain names inside the package folder.
///
/// Verification and startup restore read files named by the manifest. Rejecting
/// path separators, drive prefixes, `..`, and leading dots stops a crafted
/// manifest from making the app read files outside the selected package.
pub fn is_plain_package_file_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name != "."
        && name != ".."
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// Validate a manifest before any file is read or restored.
pub fn validate_manifest(manifest: &BackupManifest) -> Result<(), &'static str> {
    if manifest.manifest_version != 1 {
        return Err("unsupported manifest version");
    }
    if manifest.kind.trim().is_empty() {
        return Err("missing backup kind");
    }
    if manifest.files.is_empty() {
        return Err("no files listed");
    }
    let mut seen = std::collections::BTreeSet::new();
    for file in &manifest.files {
        if !is_plain_package_file_name(&file.name) {
            return Err("unsafe file name");
        }
        if !seen.insert(file.name.as_str()) {
            return Err("duplicate file name");
        }
        if file.bytes == 0 {
            return Err("empty file entry");
        }
        if file.sha256.len() != 64 || !file.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err("invalid file checksum");
        }
    }
    if !seen.contains(MANIFEST_DB_FILE) {
        return Err("missing database file");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(files: Vec<BackupManifestFile>) -> BackupManifest {
        BackupManifest {
            manifest_version: 1,
            app_version: "0.1.0".into(),
            schema_version: 14,
            created_at: "2026-12-14T00:00:00.000Z".into(),
            kind: "manual".into(),
            files,
        }
    }

    fn db_file() -> BackupManifestFile {
        BackupManifestFile {
            name: MANIFEST_DB_FILE.into(),
            sha256: "a".repeat(64),
            bytes: 10,
        }
    }

    #[test]
    fn valid_manifest_with_database_passes() {
        validate_manifest(&manifest(vec![db_file()])).unwrap();
    }

    #[test]
    fn manifest_file_names_cannot_escape_the_package() {
        for name in [
            "../outside.db",
            "..\\outside.db",
            "C:\\Windows\\System32\\config\\SAM",
            "/etc/passwd",
            "sub/clinic.db",
            "sub\\clinic.db",
            ".hidden",
            "",
        ] {
            assert!(
                !is_plain_package_file_name(name),
                "{name} should be rejected"
            );
            let mut file = db_file();
            file.name = name.into();
            assert!(validate_manifest(&manifest(vec![file])).is_err());
        }
    }

    #[test]
    fn manifest_requires_one_database_entry() {
        let other = BackupManifestFile {
            name: "notes.txt".into(),
            sha256: "b".repeat(64),
            bytes: 4,
        };
        assert_eq!(
            validate_manifest(&manifest(vec![other])),
            Err("missing database file")
        );
    }

    #[test]
    fn manifest_rejects_duplicates_bad_hashes_and_empty_files() {
        let mut duplicate = db_file();
        duplicate.sha256 = "c".repeat(64);
        assert_eq!(
            validate_manifest(&manifest(vec![db_file(), duplicate])),
            Err("duplicate file name")
        );

        let mut bad_hash = db_file();
        bad_hash.sha256 = "xyz".into();
        assert_eq!(
            validate_manifest(&manifest(vec![bad_hash])),
            Err("invalid file checksum")
        );

        let mut empty = db_file();
        empty.bytes = 0;
        assert_eq!(
            validate_manifest(&manifest(vec![empty])),
            Err("empty file entry")
        );
    }

    #[test]
    fn manifest_version_and_kind_are_checked() {
        let mut old = manifest(vec![db_file()]);
        old.manifest_version = 2;
        assert_eq!(validate_manifest(&old), Err("unsupported manifest version"));

        let mut no_kind = manifest(vec![db_file()]);
        no_kind.kind = "  ".into();
        assert_eq!(validate_manifest(&no_kind), Err("missing backup kind"));
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupOperationResult {
    pub backup: BackupHistoryDto,
    pub verified: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SupportBundleResult {
    pub path: String,
    pub message: String,
}
