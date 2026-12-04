//! P0-7 proof: signed Tauri updater metadata and artifact verification.
//!
//! This crate mirrors the official `tauri-plugin-updater` verification path with
//! the same primitives:
//! - static `latest.json` metadata with per-target URL + signature;
//! - Tauri's base64-wrapped Minisign signature/public-key format;
//! - signature verification before any install;
//! - signed-version binding so metadata cannot pair a newer version with an
//!   older signed installer;
//! - HTTPS-only endpoints on an expected host;
//! - non-blocking offline/timeout handling;
//! - a workflow guard that refuses to install while clinical work or another
//!   data operation is active, and requires a verified pre-update backup.
//!
//! Proof-workspace code only.

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io;
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::str::FromStr;
use std::time::Duration;
use url::Url;

pub const DEFAULT_ALLOWED_HOST: &str = "updates.eaglenest.example";
pub const WINDOWS_NSIS_TARGET: &str = "windows-x86_64-nsis";
pub const WINDOWS_TARGET: &str = "windows-x86_64";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum UpdateError {
    InvalidEndpoint(String),
    InsecureEndpoint,
    HostNotAllowed { actual: String, allowed: String },
    TargetNotFound(Vec<String>),
    InvalidMetadata(String),
    SignatureInvalid,
    SignatureEncodingInvalid,
    MissingSignedVersion,
    SignedVersionMismatch { signed: String, announced: String },
    UnsupportedVersion(String),
}

impl UpdateError {
    pub fn code(&self) -> &'static str {
        match self {
            UpdateError::InvalidEndpoint(_) => "UPDATE_INVALID_ENDPOINT",
            UpdateError::InsecureEndpoint => "UPDATE_INSECURE_ENDPOINT",
            UpdateError::HostNotAllowed { .. } => "UPDATE_HOST_NOT_ALLOWED",
            UpdateError::TargetNotFound(_) => "UPDATE_TARGET_NOT_FOUND",
            UpdateError::InvalidMetadata(_) => "UPDATE_INVALID_METADATA",
            UpdateError::SignatureInvalid => "UPDATE_SIGNATURE_INVALID",
            UpdateError::SignatureEncodingInvalid => "UPDATE_SIGNATURE_ENCODING_INVALID",
            UpdateError::MissingSignedVersion => "UPDATE_MISSING_SIGNED_VERSION",
            UpdateError::SignedVersionMismatch { .. } => "UPDATE_SIGNED_VERSION_MISMATCH",
            UpdateError::UnsupportedVersion(_) => "UPDATE_UNSUPPORTED_VERSION",
        }
    }

    pub fn message(&self) -> String {
        match self {
            UpdateError::InvalidEndpoint(detail) => {
                format!("The update endpoint is invalid: {detail}")
            }
            UpdateError::InsecureEndpoint => {
                "Update endpoints must use HTTPS. Signing is never optional.".to_string()
            }
            UpdateError::HostNotAllowed { actual, allowed } => format!(
                "The update endpoint host {actual} is not the approved host {allowed}."
            ),
            UpdateError::TargetNotFound(targets) => {
                format!("No update artifact was published for targets: {targets:?}")
            }
            UpdateError::InvalidMetadata(detail) => {
                format!("The update metadata is invalid: {detail}")
            }
            UpdateError::SignatureInvalid => {
                "The update artifact signature is invalid. The download was not installed."
                    .to_string()
            }
            UpdateError::SignatureEncodingInvalid => {
                "The update signature is not valid base64. The download was not installed."
                    .to_string()
            }
            UpdateError::MissingSignedVersion => {
                "The update signature does not bind a version; this app requires signed versions."
                    .to_string()
            }
            UpdateError::SignedVersionMismatch { signed, announced } => format!(
                "The artifact was signed for version {signed} but the metadata announced {announced}."
            ),
            UpdateError::UnsupportedVersion(version) => {
                format!("The update version {version} is not valid SemVer.")
            }
        }
    }
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.code(), self.message())
    }
}

impl std::error::Error for UpdateError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Channel {
    Stable,
    Beta,
}

impl Default for Channel {
    fn default() -> Self {
        Self::Stable
    }
}

impl Channel {
    pub fn path(self) -> &'static str {
        match self {
            Channel::Stable => "stable",
            Channel::Beta => "beta",
        }
    }

    pub fn endpoint(self, allowed_host: &str) -> Result<Url, UpdateError> {
        let url = Url::parse(&format!("https://{allowed_host}/{}/latest.json", self.path()))
            .map_err(|error| UpdateError::InvalidEndpoint(error.to_string()))?;
        validate_endpoint(&url, allowed_host)?;
        Ok(url)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlatformRelease {
    pub url: Url,
    pub signature: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateMetadata {
    pub version: Version,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub pub_date: Option<String>,
    pub platforms: BTreeMap<String, PlatformRelease>,
}

impl UpdateMetadata {
    pub fn from_json(raw: &str) -> Result<Self, UpdateError> {
        let metadata: Self = serde_json::from_str(raw)
            .map_err(|error| UpdateError::InvalidMetadata(error.to_string()))?;
        if metadata.platforms.is_empty() {
            return Err(UpdateError::InvalidMetadata(
                "platforms must not be empty".to_string(),
            ));
        }
        for (target, release) in &metadata.platforms {
            if target.trim().is_empty() {
                return Err(UpdateError::InvalidMetadata(
                    "platform target must not be empty".to_string(),
                ));
            }
            if release.signature.trim().is_empty() {
                return Err(UpdateError::InvalidMetadata(format!(
                    "signature is missing for target {target}"
                )));
            }
        }
        Ok(metadata)
    }

    pub fn platform(&self) -> Option<&PlatformRelease> {
        self.platforms
            .get(WINDOWS_NSIS_TARGET)
            .or_else(|| self.platforms.get(WINDOWS_TARGET))
    }
}

#[derive(Debug, Clone)]
pub struct UpdatePolicy {
    pub current_version: Version,
    pub channel: Channel,
    pub allowed_host: String,
    pub require_signed_version: bool,
}

impl Default for UpdatePolicy {
    fn default() -> Self {
        Self {
            current_version: Version::new(0, 0, 0),
            channel: Channel::Stable,
            allowed_host: DEFAULT_ALLOWED_HOST.to_string(),
            require_signed_version: true,
        }
    }
}

impl UpdatePolicy {
    pub fn new(current_version: &str) -> Result<Self, UpdateError> {
        Ok(Self {
            current_version: parse_version(current_version)?,
            ..Self::default()
        })
    }

    /// Signing is mandatory by construction; there is deliberately no flag to
    /// disable verification.
    pub fn signature_required(&self) -> bool {
        true
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum CheckOutcome {
    UpdateAvailable {
        version: String,
        notes: Option<String>,
        pub_date: Option<String>,
        target: String,
        download_url: String,
        signature: String,
    },
    NoUpdate {
        current_version: String,
    },
    Offline {
        code: String,
        message: String,
        non_blocking: bool,
    },
}

pub fn validate_endpoint(endpoint: &Url, allowed_host: &str) -> Result<(), UpdateError> {
    if endpoint.scheme() != "https" {
        return Err(UpdateError::InsecureEndpoint);
    }
    if !endpoint.username().is_empty() || endpoint.password().is_some() {
        return Err(UpdateError::InvalidEndpoint(
            "credentials are not allowed in update URLs".to_string(),
        ));
    }
    if endpoint.fragment().is_some() {
        return Err(UpdateError::InvalidEndpoint(
            "fragments are not allowed in update URLs".to_string(),
        ));
    }
    let host = endpoint.host_str().unwrap_or_default();
    if host != allowed_host {
        return Err(UpdateError::HostNotAllowed {
            actual: host.to_string(),
            allowed: allowed_host.to_string(),
        });
    }
    Ok(())
}

pub fn check_update(
    metadata: &UpdateMetadata,
    policy: &UpdatePolicy,
    endpoint: &Url,
) -> Result<CheckOutcome, UpdateError> {
    validate_endpoint(endpoint, &policy.allowed_host)?;

    if metadata.version <= policy.current_version {
        return Ok(CheckOutcome::NoUpdate {
            current_version: policy.current_version.to_string(),
        });
    }

    let (target, platform) = match metadata.platforms.get(WINDOWS_NSIS_TARGET) {
        Some(platform) => (WINDOWS_NSIS_TARGET, platform),
        None => match metadata.platforms.get(WINDOWS_TARGET) {
            Some(platform) => (WINDOWS_TARGET, platform),
            None => {
                return Err(UpdateError::TargetNotFound(vec![
                    WINDOWS_NSIS_TARGET.to_string(),
                    WINDOWS_TARGET.to_string(),
                ]))
            }
        },
    };

    Ok(CheckOutcome::UpdateAvailable {
        version: metadata.version.to_string(),
        notes: metadata.notes.clone(),
        pub_date: metadata.pub_date.clone(),
        target: target.to_string(),
        download_url: platform.url.to_string(),
        signature: platform.signature.clone(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactVerification {
    pub signed_version: Option<String>,
    pub announced_version: String,
    pub trusted_comment: String,
}

/// Decode Tauri's base64-wrapped Minisign text.
pub fn decode_minisign_text(raw: &str) -> Result<String, UpdateError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(UpdateError::SignatureEncodingInvalid);
    }
    let bytes = BASE64
        .decode(trimmed)
        .map_err(|_| UpdateError::SignatureEncodingInvalid)?;
    String::from_utf8(bytes).map_err(|_| UpdateError::SignatureEncodingInvalid)
}

fn signed_version_from_comment(comment: &str) -> Option<String> {
    comment
        .split('\t')
        .find_map(|field| field.strip_prefix("version:").map(str::trim))
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn version_matches(signed: &str, announced: &str) -> bool {
    match (Version::from_str(signed), Version::from_str(announced)) {
        (Ok(signed), Ok(announced)) => signed == announced,
        _ => signed == announced,
    }
}

/// Mirrors the official Tauri updater check: verify the artifact bytes against
/// the Minisign signature, then require the signed version to match the version
/// announced by the (unauthenticated) metadata.
pub fn verify_artifact(
    data: &[u8],
    signature_base64: &str,
    public_key_base64: &str,
    announced_version: &str,
    require_signed_version: bool,
) -> Result<ArtifactVerification, UpdateError> {
    let public_key_text = decode_minisign_text(public_key_base64)?;
    let public_key = PublicKey::decode(&public_key_text).map_err(|_| UpdateError::SignatureInvalid)?;

    let signature_text = decode_minisign_text(signature_base64)?;
    let signature =
        Signature::decode(&signature_text).map_err(|_| UpdateError::SignatureInvalid)?;

    public_key
        .verify(data, &signature, true)
        .map_err(|_| UpdateError::SignatureInvalid)?;

    // The trusted comment is only trustworthy after the signature check above.
    let trusted_comment = signature.trusted_comment().to_string();
    let signed_version = signed_version_from_comment(&trusted_comment);

    match &signed_version {
        Some(signed) => {
            if !version_matches(signed, announced_version) {
                return Err(UpdateError::SignedVersionMismatch {
                    signed: signed.clone(),
                    announced: announced_version.to_string(),
                });
            }
        }
        None if require_signed_version => return Err(UpdateError::MissingSignedVersion),
        None => {}
    }

    Ok(ArtifactVerification {
        signed_version,
        announced_version: announced_version.to_string(),
        trusted_comment,
    })
}

pub fn parse_version(raw: &str) -> Result<Version, UpdateError> {
    Version::from_str(raw.trim().trim_start_matches('v'))
        .map_err(|_| UpdateError::UnsupportedVersion(raw.to_string()))
}

/// Real network probe used to prove offline/timeout handling. A failed probe
/// maps to a non-blocking status; local clinical work is never locked.
pub fn network_probe(host: &str, port: u16, timeout: Duration) -> Result<(), String> {
    let address: SocketAddr = format!("{host}:{port}")
        .parse()
        .map_err(|error: std::net::AddrParseError| error.to_string())?;
    TcpStream::connect_timeout(&address, timeout)
        .map(|_| ())
        .map_err(|error: io::Error| error.to_string())
}

pub fn offline_outcome(reason: impl Into<String>) -> CheckOutcome {
    CheckOutcome::Offline {
        code: "UPDATE_OFFLINE".to_string(),
        message: format!(
            "The update check could not reach the server ({}). Local work continues.",
            reason.into()
        ),
        non_blocking: true,
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowState {
    pub active_consultation: bool,
    pub unsaved_changes: bool,
    pub finalizing_record: bool,
    pub backup_running: bool,
    pub restore_running: bool,
    pub print_job_running: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreUpdateBackup {
    pub verified: bool,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallBlocked {
    pub code: &'static str,
    pub message: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum InstallDecision {
    Allowed,
    Blocked(InstallBlocked),
}

fn blocked(code: &'static str, message: &'static str) -> InstallDecision {
    InstallDecision::Blocked(InstallBlocked { code, message })
}

/// Installation is never started while clinical/data/print work is active, and
/// it requires a verified pre-update backup. The user still confirms install
/// and restart separately in the UI.
pub fn install_decision(
    state: &WorkflowState,
    backup: Option<&PreUpdateBackup>,
) -> InstallDecision {
    if state.active_consultation {
        return blocked(
            "INSTALL_BLOCKED_ACTIVE_CONSULTATION",
            "Finish or explicitly close the active consultation first.",
        );
    }
    if state.unsaved_changes {
        return blocked(
            "INSTALL_BLOCKED_UNSAVED_CHANGES",
            "Save or discard unsaved changes first.",
        );
    }
    if state.finalizing_record {
        return blocked(
            "INSTALL_BLOCKED_FINALIZING",
            "Wait for the current record to finish finalizing.",
        );
    }
    if state.backup_running {
        return blocked(
            "INSTALL_BLOCKED_BACKUP",
            "Wait for the running backup to finish.",
        );
    }
    if state.restore_running {
        return blocked(
            "INSTALL_BLOCKED_RESTORE",
            "Wait for the running restore to finish.",
        );
    }
    if state.print_job_running {
        return blocked(
            "INSTALL_BLOCKED_PRINT",
            "Wait for the running print job to finish.",
        );
    }
    match backup {
        Some(backup) if backup.verified => InstallDecision::Allowed,
        Some(_) => blocked(
            "INSTALL_BLOCKED_BACKUP_UNVERIFIED",
            "The pre-update backup did not verify; install is blocked.",
        ),
        None => blocked(
            "INSTALL_BLOCKED_NO_BACKUP",
            "A verified pre-update backup is required before installing.",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(raw: &str) -> Url {
        Url::parse(raw).unwrap()
    }

    fn metadata(version: &str) -> UpdateMetadata {
        let mut platforms = BTreeMap::new();
        platforms.insert(
            WINDOWS_NSIS_TARGET.to_string(),
            PlatformRelease {
                url: url(&format!(
                    "https://updates.eaglenest.example/stable/EagleNest_{version}_x64-setup.exe"
                )),
                signature: "c2lnbmF0dXJl".to_string(),
            },
        );
        UpdateMetadata {
            version: parse_version(version).unwrap(),
            notes: Some("Proof release".to_string()),
            pub_date: Some("2026-12-04T00:00:00Z".to_string()),
            platforms,
        }
    }

    #[test]
    fn detects_newer_update_and_ignores_same_or_older() {
        let policy = UpdatePolicy::new("1.0.0").unwrap();
        let endpoint = policy.channel.endpoint(&policy.allowed_host).unwrap();

        let outcome = check_update(&metadata("1.1.0"), &policy, &endpoint).unwrap();
        match outcome {
            CheckOutcome::UpdateAvailable {
                version, target, ..
            } => {
                assert_eq!(version, "1.1.0");
                assert_eq!(target, WINDOWS_NSIS_TARGET);
            }
            other => panic!("expected update, got {other:?}"),
        }

        assert!(matches!(
            check_update(&metadata("1.0.0"), &policy, &endpoint).unwrap(),
            CheckOutcome::NoUpdate { .. }
        ));
        assert!(matches!(
            check_update(&metadata("0.9.0"), &policy, &endpoint).unwrap(),
            CheckOutcome::NoUpdate { .. }
        ));
    }

    #[test]
    fn rejects_insecure_and_untrusted_endpoints() {
        let policy = UpdatePolicy::default();
        assert_eq!(
            check_update(
                &metadata("1.1.0"),
                &policy,
                &url("http://updates.eaglenest.example/stable/latest.json")
            )
            .unwrap_err()
            .code(),
            "UPDATE_INSECURE_ENDPOINT"
        );
        assert_eq!(
            check_update(
                &metadata("1.1.0"),
                &policy,
                &url("https://evil.example/stable/latest.json")
            )
            .unwrap_err()
            .code(),
            "UPDATE_HOST_NOT_ALLOWED"
        );
        assert_eq!(
            check_update(
                &metadata("1.1.0"),
                &policy,
                &url("https://updates.eaglenest.example.evil.example/stable/latest.json")
            )
            .unwrap_err()
            .code(),
            "UPDATE_HOST_NOT_ALLOWED"
        );
        assert_eq!(
            check_update(
                &metadata("1.1.0"),
                &policy,
                &url("https://user:pass@updates.eaglenest.example/stable/latest.json")
            )
            .unwrap_err()
            .code(),
            "UPDATE_INVALID_ENDPOINT"
        );
    }

    #[test]
    fn defaults_are_stable_and_signatures_are_mandatory() {
        let policy = UpdatePolicy::new("1.0.0").unwrap();
        assert_eq!(policy.channel, Channel::Stable);
        assert!(policy.signature_required());
        assert!(Channel::Beta
            .endpoint(&policy.allowed_host)
            .unwrap()
            .as_str()
            .contains("/beta/"));
    }

    #[test]
    fn metadata_rejects_missing_or_empty_signatures() {
        let mut raw: serde_json::Value = serde_json::from_str(
            r#"{
                "version": "1.1.0",
                "platforms": {
                    "windows-x86_64-nsis": {
                        "url": "https://updates.eaglenest.example/stable/setup.exe",
                        "signature": " "
                    }
                }
            }"#,
        )
        .unwrap();
        assert!(UpdateMetadata::from_json(&raw.to_string()).is_err());

        raw["platforms"]["windows-x86_64-nsis"]["signature"] =
            serde_json::Value::String("abc".to_string());
        assert!(UpdateMetadata::from_json(&raw.to_string()).is_ok());
    }

    #[test]
    fn valid_minisign_signature_matches_signed_version() {
        // A tiny test vector generated with the throwaway proof key. The signature
        // is over the exact bytes below and carries `version:1.1.0`.
        let data = b"P0-7 proof artifact bytes";
        let (signature, public_key) = test_vector();
        let verified =
            verify_artifact(data, &signature, &public_key, "1.1.0", true).unwrap();
        assert_eq!(verified.signed_version.as_deref(), Some("1.1.0"));

        assert_eq!(
            verify_artifact(b"tampered", &signature, &public_key, "1.1.0", true)
                .unwrap_err()
                .code(),
            "UPDATE_SIGNATURE_INVALID"
        );
        assert_eq!(
            verify_artifact(data, &signature, &public_key, "1.2.0", true)
                .unwrap_err()
                .code(),
            "UPDATE_SIGNED_VERSION_MISMATCH"
        );
    }

    #[test]
    fn install_guard_blocks_unsafe_workflows_and_requires_verified_backup() {
        let backup = PreUpdateBackup {
            verified: true,
            path: PathBuf::from(r"C:\Backups\pre-update"),
        };
        assert_eq!(
            install_decision(&WorkflowState::default(), Some(&backup)),
            InstallDecision::Allowed
        );
        assert_eq!(
            install_decision(&WorkflowState::default(), None),
            InstallDecision::Blocked(InstallBlocked {
                code: "INSTALL_BLOCKED_NO_BACKUP",
                message: "A verified pre-update backup is required before installing.",
            })
        );
        assert_eq!(
            install_decision(
                &WorkflowState::default(),
                Some(&PreUpdateBackup {
                    verified: false,
                    path: PathBuf::from("x"),
                })
            ),
            InstallDecision::Blocked(InstallBlocked {
                code: "INSTALL_BLOCKED_BACKUP_UNVERIFIED",
                message: "The pre-update backup did not verify; install is blocked.",
            })
        );

        let cases = [
            (
                WorkflowState {
                    active_consultation: true,
                    ..WorkflowState::default()
                },
                "INSTALL_BLOCKED_ACTIVE_CONSULTATION",
            ),
            (
                WorkflowState {
                    unsaved_changes: true,
                    ..WorkflowState::default()
                },
                "INSTALL_BLOCKED_UNSAVED_CHANGES",
            ),
            (
                WorkflowState {
                    finalizing_record: true,
                    ..WorkflowState::default()
                },
                "INSTALL_BLOCKED_FINALIZING",
            ),
            (
                WorkflowState {
                    backup_running: true,
                    ..WorkflowState::default()
                },
                "INSTALL_BLOCKED_BACKUP",
            ),
            (
                WorkflowState {
                    restore_running: true,
                    ..WorkflowState::default()
                },
                "INSTALL_BLOCKED_RESTORE",
            ),
            (
                WorkflowState {
                    print_job_running: true,
                    ..WorkflowState::default()
                },
                "INSTALL_BLOCKED_PRINT",
            ),
        ];
        for (state, code) in cases {
            match install_decision(&state, Some(&backup)) {
                InstallDecision::Blocked(blocked) => assert_eq!(blocked.code, code),
                other => panic!("expected block for {code}, got {other:?}"),
            }
        }
    }

    /// Regenerated by `scripts/run-p0-7-proof.ps1` before tests run, which
    /// replaces this file with a real signature over `TEST_VECTOR_DATA`.
    fn test_vector() -> (String, String) {
        let path = PathBuf::from(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/testdata/signature.txt"
        ));
        let raw = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("missing {}: {error}", path.display()));
        let mut lines = raw.lines();
        let signature = lines.next().expect("signature line").to_string();
        let public_key = lines.next().expect("public key line").to_string();
        let data = lines.next().expect("data line");
        assert_eq!(data.as_bytes(), TEST_VECTOR_DATA);
        (signature, public_key)
    }

    const TEST_VECTOR_DATA: &[u8] = b"P0-7 proof artifact bytes";
}

