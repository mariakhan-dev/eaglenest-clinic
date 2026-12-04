//! P0-6 proof: signed, time-based license verification.
//!
//! This crate is the app-side library. It contains verification logic only; the
//! test signing key lives in the separate generator package. Proof-workspace
//! code only.

use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};

pub const LICENSE_SCHEMA_VERSION: u32 = 1;
pub const PRODUCT_ID: &str = "eaglenest-clinic";
pub const PROOF_SIGNING_KEY_MARKER: &str = "eaglenest P0-6 proof-only signing key";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LicensePayload {
    pub schema_version: u32,
    pub license_id: String,
    pub product_id: String,
    pub customer_name: String,
    pub installation_id: String,
    pub device_fingerprint: String,
    pub issued_at_unix: i64,
    pub valid_from_unix: i64,
    pub expires_at_unix: i64,
    pub issuer_id: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LicenseDocument {
    pub payload: LicensePayload,
    /// Hex-encoded Ed25519 signature over the canonical payload bytes.
    pub signature: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum LicenseState {
    Active,
    Grace,
    Expired,
    Invalid,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    pub new_records: bool,
    pub view_data: bool,
    pub backup: bool,
    pub export: bool,
    pub renew_or_support: bool,
}

impl Capabilities {
    pub fn full() -> Self {
        Self {
            new_records: true,
            view_data: true,
            backup: true,
            export: true,
            renew_or_support: true,
        }
    }

    /// Expired/invalid licenses keep the owner's access to data. Only new
    /// operational records are blocked. Expiry never deletes or encrypts data.
    pub fn read_only_with_renewal() -> Self {
        Self {
            new_records: false,
            view_data: true,
            backup: true,
            export: true,
            renew_or_support: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LicenseError {
    Malformed(String),
    SignatureInvalid,
    WrongProduct,
    WrongInstallation,
    WrongDevice,
    WrongSchema(u32),
    NotYetValid,
    ClockRollback,
}

impl LicenseError {
    pub fn code(&self) -> &'static str {
        match self {
            LicenseError::Malformed(_) => "LICENSE_MALFORMED",
            LicenseError::SignatureInvalid => "LICENSE_SIGNATURE_INVALID",
            LicenseError::WrongProduct => "LICENSE_WRONG_PRODUCT",
            LicenseError::WrongInstallation => "LICENSE_WRONG_INSTALLATION",
            LicenseError::WrongDevice => "LICENSE_WRONG_DEVICE",
            LicenseError::WrongSchema(_) => "LICENSE_WRONG_SCHEMA",
            LicenseError::NotYetValid => "LICENSE_NOT_YET_VALID",
            LicenseError::ClockRollback => "LICENSE_CLOCK_ROLLBACK",
        }
    }

    pub fn message(&self) -> String {
        match self {
            LicenseError::Malformed(detail) => format!("The license file is malformed: {detail}"),
            LicenseError::SignatureInvalid => {
                "The license signature is invalid. Request a reissued license.".to_string()
            }
            LicenseError::WrongProduct => {
                "The license was issued for a different product.".to_string()
            }
            LicenseError::WrongInstallation => {
                "The license was issued for a different installation.".to_string()
            }
            LicenseError::WrongDevice => {
                "The license was issued for a different device.".to_string()
            }
            LicenseError::WrongSchema(version) => {
                format!("The license schema version {version} is not supported by this app.")
            }
            LicenseError::NotYetValid => {
                "The license is not valid yet. Check the system clock and license dates."
                    .to_string()
            }
            LicenseError::ClockRollback => {
                "The system clock appears to have moved backwards. Use a signed reissue if this is a false positive."
                    .to_string()
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LicenseEvaluation {
    pub state: LicenseState,
    pub code: String,
    pub message: String,
    pub capabilities: Capabilities,
    pub payload: Option<LicensePayload>,
}

#[derive(Debug, Clone)]
pub struct VerificationContext {
    pub expected_product: String,
    pub expected_installation_id: String,
    pub expected_device_fingerprint: String,
    pub now_unix: i64,
    pub grace_seconds: i64,
    pub last_seen_unix: Option<i64>,
    pub clock_skew_seconds: i64,
}

impl VerificationContext {
    pub fn new(
        installation_id: impl Into<String>,
        device_fingerprint: impl Into<String>,
        now_unix: i64,
    ) -> Self {
        Self {
            expected_product: PRODUCT_ID.to_string(),
            expected_installation_id: installation_id.into(),
            expected_device_fingerprint: device_fingerprint.into(),
            now_unix,
            grace_seconds: 7 * 24 * 60 * 60,
            last_seen_unix: None,
            clock_skew_seconds: 120,
        }
    }
}

/// Canonical bytes signed by the generator. The verifier parses the payload and
/// re-serializes it, so whitespace and field order in the file do not matter.
pub fn canonical_payload_bytes(payload: &LicensePayload) -> Vec<u8> {
    serde_json::to_vec(payload).expect("license payload serialization is infallible")
}

fn invalid(error: LicenseError) -> LicenseEvaluation {
    LicenseEvaluation {
        state: LicenseState::Invalid,
        code: error.code().to_string(),
        message: error.message(),
        capabilities: Capabilities::read_only_with_renewal(),
        payload: None,
    }
}

pub fn verify_and_evaluate(
    document: &LicenseDocument,
    public_key_hex: &str,
    context: &VerificationContext,
) -> LicenseEvaluation {
    let key_bytes = match hex::decode(public_key_hex) {
        Ok(bytes) if bytes.len() == 32 => bytes,
        _ => {
            return invalid(LicenseError::Malformed(
                "public key must be 32 hex-encoded bytes".to_string(),
            ))
        }
    };

    let verifying_key = match VerifyingKey::from_bytes(
        key_bytes
            .as_slice()
            .try_into()
            .expect("length checked above"),
    ) {
        Ok(key) => key,
        Err(_) => {
            return invalid(LicenseError::Malformed(
                "public key is not a valid Ed25519 key".to_string(),
            ))
        }
    };

    let signature_bytes = match hex::decode(&document.signature) {
        Ok(bytes) if bytes.len() == 64 => bytes,
        _ => return invalid(LicenseError::SignatureInvalid),
    };
    let signature = match Signature::from_slice(&signature_bytes) {
        Ok(signature) => signature,
        Err(_) => return invalid(LicenseError::SignatureInvalid),
    };

    let canonical = canonical_payload_bytes(&document.payload);
    if verifying_key.verify(&canonical, &signature).is_err() {
        return invalid(LicenseError::SignatureInvalid);
    }

    if document.payload.schema_version != LICENSE_SCHEMA_VERSION {
        return invalid(LicenseError::WrongSchema(document.payload.schema_version));
    }
    if document.payload.product_id != context.expected_product {
        return invalid(LicenseError::WrongProduct);
    }
    if document.payload.installation_id != context.expected_installation_id {
        return invalid(LicenseError::WrongInstallation);
    }
    if document.payload.device_fingerprint != context.expected_device_fingerprint {
        return invalid(LicenseError::WrongDevice);
    }

    evaluate(
        &document.payload,
        context.now_unix,
        context.grace_seconds,
        context.last_seen_unix,
        context.clock_skew_seconds,
    )
}

/// Evaluate dates and clock state after signature/identity checks. State is
/// time-only; there are no feature flags encoded in a license.
pub fn evaluate(
    payload: &LicensePayload,
    now_unix: i64,
    grace_seconds: i64,
    last_seen_unix: Option<i64>,
    clock_skew_seconds: i64,
) -> LicenseEvaluation {
    if let Some(last_seen) = last_seen_unix {
        if last_seen > now_unix + clock_skew_seconds {
            return invalid(LicenseError::ClockRollback);
        }
    }

    if now_unix < payload.valid_from_unix {
        return invalid(LicenseError::NotYetValid);
    }

    let in_grace =
        now_unix > payload.expires_at_unix && now_unix <= payload.expires_at_unix + grace_seconds;

    let (state, code, message) = if now_unix <= payload.expires_at_unix {
        (
            LicenseState::Active,
            "LICENSE_ACTIVE",
            format!("License active until {}.", payload.expires_at_unix),
        )
    } else if in_grace {
        (
            LicenseState::Grace,
            "LICENSE_GRACE",
            format!(
                "License expired at {}; grace period ends at {}.",
                payload.expires_at_unix,
                payload.expires_at_unix + grace_seconds
            ),
        )
    } else {
        (
            LicenseState::Expired,
            "LICENSE_EXPIRED",
            format!(
                "License expired at {}. Data remains viewable, backable up, exportable, and renewable.",
                payload.expires_at_unix
            ),
        )
    };

    let capabilities = if state == LicenseState::Expired {
        Capabilities::read_only_with_renewal()
    } else {
        Capabilities::full()
    };

    LicenseEvaluation {
        state,
        code: code.to_string(),
        message,
        capabilities,
        payload: Some(payload.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn signing_key() -> SigningKey {
        SigningKey::from_bytes(&[9u8; 32])
    }

    fn payload() -> LicensePayload {
        LicensePayload {
            schema_version: LICENSE_SCHEMA_VERSION,
            license_id: "LIC-PROOF-0001".to_string(),
            product_id: PRODUCT_ID.to_string(),
            customer_name: "EagleNest Proof Clinic".to_string(),
            installation_id: "install-proof-001".to_string(),
            device_fingerprint: "sha256:device-proof".to_string(),
            issued_at_unix: 1_764_547_200,
            valid_from_unix: 1_764_547_200,
            expires_at_unix: 1_796_083_200,
            issuer_id: "issuer-proof".to_string(),
            note: Some("proof license".to_string()),
        }
    }

    fn document(payload: &LicensePayload) -> LicenseDocument {
        let signature = signing_key().sign(&canonical_payload_bytes(payload));
        LicenseDocument {
            payload: payload.clone(),
            signature: hex::encode(signature.to_bytes()),
        }
    }

    fn public_key_hex() -> String {
        hex::encode(signing_key().verifying_key().to_bytes())
    }

    fn context(now_unix: i64) -> VerificationContext {
        VerificationContext::new("install-proof-001", "sha256:device-proof", now_unix)
    }

    #[test]
    fn valid_license_is_active() {
        let doc = document(&payload());
        let evaluation = verify_and_evaluate(&doc, &public_key_hex(), &context(1_780_000_000));
        assert_eq!(evaluation.state, LicenseState::Active);
        assert_eq!(evaluation.code, "LICENSE_ACTIVE");
        assert!(evaluation.capabilities.new_records);
        assert!(evaluation.capabilities.view_data);
    }

    #[test]
    fn altered_payload_is_rejected() {
        let doc = document(&payload());
        let mut altered = doc.clone();
        altered.payload.customer_name = "Attacker Clinic".to_string();
        let evaluation = verify_and_evaluate(&altered, &public_key_hex(), &context(1_780_000_000));
        assert_eq!(evaluation.state, LicenseState::Invalid);
        assert_eq!(evaluation.code, "LICENSE_SIGNATURE_INVALID");
        assert!(!evaluation.capabilities.new_records);
        assert!(evaluation.capabilities.view_data);
        assert!(evaluation.capabilities.backup);
        assert!(evaluation.capabilities.export);
    }

    #[test]
    fn altered_signature_is_rejected() {
        let doc = document(&payload());
        let mut altered = doc.clone();
        let mut bytes = hex::decode(&altered.signature).unwrap();
        bytes[0] ^= 0xFF;
        altered.signature = hex::encode(bytes);
        let evaluation = verify_and_evaluate(&altered, &public_key_hex(), &context(1_780_000_000));
        assert_eq!(evaluation.code, "LICENSE_SIGNATURE_INVALID");
    }

    #[test]
    fn wrong_public_key_is_rejected() {
        let doc = document(&payload());
        let other_key = SigningKey::from_bytes(&[11u8; 32]);
        let other_hex = hex::encode(other_key.verifying_key().to_bytes());
        let evaluation = verify_and_evaluate(&doc, &other_hex, &context(1_780_000_000));
        assert_eq!(evaluation.code, "LICENSE_SIGNATURE_INVALID");
    }

    #[test]
    fn wrong_product_is_rejected() {
        let doc = document(&payload());
        let mut ctx = context(1_780_000_000);
        ctx.expected_product = "other-product".to_string();
        let evaluation = verify_and_evaluate(&doc, &public_key_hex(), &ctx);
        assert_eq!(evaluation.code, "LICENSE_WRONG_PRODUCT");
    }

    #[test]
    fn wrong_installation_and_device_are_rejected() {
        let doc = document(&payload());

        let mut ctx = context(1_780_000_000);
        ctx.expected_installation_id = "install-other".to_string();
        assert_eq!(
            verify_and_evaluate(&doc, &public_key_hex(), &ctx).code,
            "LICENSE_WRONG_INSTALLATION"
        );

        let mut ctx = context(1_780_000_000);
        ctx.expected_device_fingerprint = "sha256:other".to_string();
        assert_eq!(
            verify_and_evaluate(&doc, &public_key_hex(), &ctx).code,
            "LICENSE_WRONG_DEVICE"
        );
    }

    #[test]
    fn wrong_schema_is_rejected() {
        let mut p = payload();
        p.schema_version = 99;
        let doc = document(&p);
        let evaluation = verify_and_evaluate(&doc, &public_key_hex(), &context(1_780_000_000));
        assert_eq!(evaluation.code, "LICENSE_WRONG_SCHEMA");
    }

    #[test]
    fn not_yet_valid_is_read_only() {
        let doc = document(&payload());
        let evaluation = verify_and_evaluate(&doc, &public_key_hex(), &context(1_700_000_000));
        assert_eq!(evaluation.state, LicenseState::Invalid);
        assert_eq!(evaluation.code, "LICENSE_NOT_YET_VALID");
        assert!(!evaluation.capabilities.new_records);
        assert!(evaluation.capabilities.view_data);
        assert!(evaluation.capabilities.backup);
        assert!(evaluation.capabilities.export);
        assert!(evaluation.capabilities.renew_or_support);
    }

    #[test]
    fn grace_allows_work_then_expiry_blocks_new_records() {
        let doc = document(&payload());
        let expires = payload().expires_at_unix;

        let grace = verify_and_evaluate(&doc, &public_key_hex(), &context(expires + 60));
        assert_eq!(grace.state, LicenseState::Grace);
        assert!(grace.capabilities.new_records);

        let expired = verify_and_evaluate(
            &doc,
            &public_key_hex(),
            &context(expires + 7 * 24 * 60 * 60 + 1),
        );
        assert_eq!(expired.state, LicenseState::Expired);
        assert!(!expired.capabilities.new_records);
        assert!(expired.capabilities.view_data);
        assert!(expired.capabilities.backup);
        assert!(expired.capabilities.export);
        assert!(expired.capabilities.renew_or_support);
    }

    #[test]
    fn clock_rollback_is_invalid_but_data_stays_accessible() {
        let doc = document(&payload());
        let mut ctx = context(1_780_000_000);
        ctx.last_seen_unix = Some(1_780_000_000 + 3600);
        let evaluation = verify_and_evaluate(&doc, &public_key_hex(), &ctx);
        assert_eq!(evaluation.state, LicenseState::Invalid);
        assert_eq!(evaluation.code, "LICENSE_CLOCK_ROLLBACK");
        assert!(!evaluation.capabilities.new_records);
        assert!(evaluation.capabilities.view_data);
        assert!(evaluation.capabilities.backup);
        assert!(evaluation.capabilities.export);
        assert!(evaluation.capabilities.renew_or_support);
    }

    #[test]
    fn small_clock_skew_is_tolerated() {
        let doc = document(&payload());
        let mut ctx = context(1_780_000_000);
        ctx.last_seen_unix = Some(1_780_000_000 + 60);
        let evaluation = verify_and_evaluate(&doc, &public_key_hex(), &ctx);
        assert_eq!(evaluation.state, LicenseState::Active);
    }
}
