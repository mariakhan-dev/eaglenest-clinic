//! Signed-update rules.
//!
//! The desktop never trusts unsigned release metadata. Endpoints must be
//! HTTPS, the artifact signature must verify against the embedded public key,
//! and the signed version must match the version the endpoint announced.
//! These rules are enforced again right before install as defence in depth;
//! the official Tauri updater performs the same checks.

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use minisign_verify::{PublicKey, Signature};
use semver::Version;
use std::str::FromStr;

/// Default EagleNest update host. Real deployments may change the host in
/// Settings, but HTTPS and signature verification are never optional.
pub const DEFAULT_ENDPOINT_BASE: &str = "https://updates.eaglenest.example";

/// Development placeholder public key.
///
/// This is the public half of the throwaway P0-8 proof key; its private key was
/// destroyed after the proof. It exists only so the updater can be wired and
/// tested before the EagleNest production key is provisioned. Replace it with
/// the production public key at release time (see
/// `docs/28-online-updates-packaging-and-release.md`). A public key is not a secret.
pub const UPDATE_PUBLIC_KEY_B64: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDRFMTQzOEEwQTczQ0VGOEYKUldTUDd6eW5vRGdVVHRFK1E3b2k3SUErdkp5VmlsV0hpaU1rRDlHOUpLU2Z4L3JkRk5lQXQ1dzYK";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UpdateChannel {
    #[default]
    Stable,
    Beta,
}

impl UpdateChannel {
    pub fn as_str(self) -> &'static str {
        match self {
            UpdateChannel::Stable => "stable",
            UpdateChannel::Beta => "beta",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "stable" => Some(UpdateChannel::Stable),
            "beta" => Some(UpdateChannel::Beta),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UpdateRuleError {
    #[error("The update endpoint is invalid: {0}")]
    InvalidEndpoint(String),
    #[error("Update endpoints must use HTTPS. Signed checks are never optional.")]
    InsecureEndpoint,
    #[error("The update channel is not recognized.")]
    InvalidChannel,
    #[error("The update signature is not valid for this artifact.")]
    SignatureInvalid,
    #[error("The update signature is malformed.")]
    SignatureEncoding,
    #[error("The update signature does not include the signed version.")]
    MissingSignedVersion,
    #[error("The update was signed for {signed} but {announced} was announced.")]
    SignedVersionMismatch { signed: String, announced: String },
}

impl UpdateRuleError {
    pub fn code(&self) -> &'static str {
        match self {
            UpdateRuleError::InvalidEndpoint(_) => "UPDATE_INVALID_ENDPOINT",
            UpdateRuleError::InsecureEndpoint => "UPDATE_INSECURE_ENDPOINT",
            UpdateRuleError::InvalidChannel => "UPDATE_INVALID_CHANNEL",
            UpdateRuleError::SignatureInvalid => "UPDATE_SIGNATURE_INVALID",
            UpdateRuleError::SignatureEncoding => "UPDATE_SIGNATURE_INVALID",
            UpdateRuleError::MissingSignedVersion => "UPDATE_SIGNATURE_INVALID",
            UpdateRuleError::SignedVersionMismatch { .. } => "UPDATE_SIGNED_VERSION_MISMATCH",
        }
    }
}

/// Normalize and validate an endpoint base such as
/// `https://updates.example.com`. Credentials, query strings, and fragments are
/// rejected so releases cannot be fetched from a surprising location.
pub fn validate_endpoint_base(base: &str) -> Result<String, UpdateRuleError> {
    let trimmed = base.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(UpdateRuleError::InvalidEndpoint(
            "the address is empty".to_string(),
        ));
    }
    let url = url::Url::parse(trimmed)
        .map_err(|error| UpdateRuleError::InvalidEndpoint(error.to_string()))?;
    if url.scheme() != "https" {
        return Err(UpdateRuleError::InsecureEndpoint);
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(UpdateRuleError::InvalidEndpoint(
            "credentials are not allowed in the update address".to_string(),
        ));
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err(UpdateRuleError::InvalidEndpoint(
            "query strings and fragments are not allowed".to_string(),
        ));
    }
    if url.host_str().is_none() {
        return Err(UpdateRuleError::InvalidEndpoint(
            "the address has no host".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

/// Build the static `latest.json` URL for a channel.
pub fn endpoint_for(base: &str, channel: UpdateChannel) -> Result<String, UpdateRuleError> {
    let base = validate_endpoint_base(base)?;
    Ok(format!("{base}/{}/latest.json", channel.as_str()))
}

/// Check that a downloaded artifact is signed for the announced version.
///
/// The Tauri CLI writes the signed version into the minisign trusted comment
/// (`version:1.2.3`). The endpoint response itself is not signed, so comparing
/// the signed version with the announced version prevents a tampered endpoint
/// from pairing a new version number with an older signed installer.
pub fn verify_artifact_signature(
    data: &[u8],
    signature_b64: &str,
    public_key_b64: &str,
    announced_version: &str,
    require_signed_version: bool,
) -> Result<(), UpdateRuleError> {
    let public_key_text = base64_to_string(public_key_b64)?;
    let public_key =
        PublicKey::decode(&public_key_text).map_err(|_| UpdateRuleError::SignatureEncoding)?;
    let signature_text = base64_to_string(signature_b64)?;
    let signature =
        Signature::decode(&signature_text).map_err(|_| UpdateRuleError::SignatureEncoding)?;

    public_key
        .verify(data, &signature, true)
        .map_err(|_| UpdateRuleError::SignatureInvalid)?;

    let Some(signed_version) = signed_version(signature.trusted_comment()) else {
        return if require_signed_version {
            Err(UpdateRuleError::MissingSignedVersion)
        } else {
            Ok(())
        };
    };

    if versions_match(signed_version, announced_version) {
        Ok(())
    } else {
        Err(UpdateRuleError::SignedVersionMismatch {
            signed: signed_version.to_string(),
            announced: announced_version.to_string(),
        })
    }
}

fn base64_to_string(value: &str) -> Result<String, UpdateRuleError> {
    let decoded = BASE64
        .decode(value.trim())
        .map_err(|_| UpdateRuleError::SignatureEncoding)?;
    String::from_utf8(decoded).map_err(|_| UpdateRuleError::SignatureEncoding)
}

fn signed_version(trusted_comment: &str) -> Option<&str> {
    trusted_comment
        .split('\t')
        .find_map(|field| field.strip_prefix("version:"))
}

fn versions_match(signed: &str, announced: &str) -> bool {
    match (
        Version::from_str(signed.trim_start_matches('v')),
        Version::from_str(announced.trim_start_matches('v')),
    ) {
        (Ok(signed), Ok(announced)) => signed == announced,
        _ => signed == announced,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Signature of the P0-8 proof artifact for version 1.1.0. The artifact is
    // not needed to prove tamper rejection: verify the signature against
    // different bytes and it must fail.
    const P0_8_SIGNATURE_B64: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVTUDd6eW5vRGdVVGxIN1lHYmlTM2lEalIybmtYclJIOXE1Sk9qTDVQakRVYS9raFVuY3JaaHd2UVRLS0RSYTRIU3VnWTZKVzR2RFBDV05vRjJYMWpiSnZGb0JnNjQ4Q0FZPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk2MzU5MTUxCWZpbGU6RWFnbGVOZXN0IFAwLTggUHJvb2ZfMS4xLjBfeDY0LXNldHVwLmV4ZQl2ZXJzaW9uOjEuMS4wCkgxY3R0aHc2VTh5NitOV1k4bFZ1cDVBYzBoYkdaa1loNktVRjlnZTRVdCtlNVNBUVkvOGJoZ2tuZUpuUVJOeDZjTVlJTG05YVdwWFA2RFNqb1FTZ0RnPT0K";

    #[test]
    fn channels_map_to_static_endpoints() {
        assert_eq!(
            endpoint_for("https://updates.example.com/", UpdateChannel::Stable).unwrap(),
            "https://updates.example.com/stable/latest.json"
        );
        assert_eq!(
            endpoint_for("https://updates.example.com", UpdateChannel::Beta).unwrap(),
            "https://updates.example.com/beta/latest.json"
        );
        assert_eq!(UpdateChannel::parse("BETA"), Some(UpdateChannel::Beta));
        assert_eq!(UpdateChannel::parse("nightly"), None);
    }

    #[test]
    fn insecure_or_ambiguous_endpoints_are_rejected() {
        assert_eq!(
            validate_endpoint_base("http://updates.example.com"),
            Err(UpdateRuleError::InsecureEndpoint)
        );
        assert!(matches!(
            validate_endpoint_base("https://user:pass@updates.example.com"),
            Err(UpdateRuleError::InvalidEndpoint(_))
        ));
        assert!(matches!(
            validate_endpoint_base("https://updates.example.com?channel=beta"),
            Err(UpdateRuleError::InvalidEndpoint(_))
        ));
        assert!(matches!(
            validate_endpoint_base(""),
            Err(UpdateRuleError::InvalidEndpoint(_))
        ));
    }

    #[test]
    fn a_tampered_artifact_is_rejected() {
        let result = verify_artifact_signature(
            b"not the signed release artifact",
            P0_8_SIGNATURE_B64,
            UPDATE_PUBLIC_KEY_B64,
            "1.1.0",
            true,
        );
        assert_eq!(result, Err(UpdateRuleError::SignatureInvalid));
    }

    #[test]
    fn malformed_signatures_are_rejected() {
        assert_eq!(
            verify_artifact_signature(
                b"payload",
                "not-base64",
                UPDATE_PUBLIC_KEY_B64,
                "1.0.0",
                true
            ),
            Err(UpdateRuleError::SignatureEncoding)
        );
    }

    #[test]
    fn signed_version_must_match_the_announced_version() {
        assert!(versions_match("1.2.3", "1.2.3"));
        assert!(versions_match("v1.2.3", "1.2.3"));
        assert!(!versions_match("1.2.2", "1.2.3"));
        assert_eq!(
            signed_version("timestamp:1\tfile:app.exe\tversion:1.2.3"),
            Some("1.2.3")
        );
        assert_eq!(signed_version("timestamp:1\tfile:app.exe"), None);
    }
}
