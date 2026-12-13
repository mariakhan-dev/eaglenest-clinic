use crate::application::auth::SessionUser;
use crate::application::error::AppError;
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::ids::new_id;
use crate::domain::license::{LicensePayload, LicenseStatusDto, SignedLicense};
use crate::repositories::{audit, settings};
use base64::Engine;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;

const PRODUCT_ID: &str = "eaglenest-clinic";
const KEY_INSTALLATION_ID: &str = "license.installationId";
const KEY_DEVICE_HASH: &str = "license.deviceHash";
const KEY_SIGNED_LICENSE: &str = "license.signedJson";
const KEY_LAST_SEEN_AT: &str = "license.lastSeenAt";
const KEY_TRIAL_STARTED_AT: &str = "license.trialStartedAt";

// Embedded public key (Ed25519). Private key is NEVER in app/repo.
// This is a development placeholder keypair public component; production must be replaced
// via secure release process before commercial use.
const PUBLIC_KEY_B64: &str = "vG8kY4z8p7v7g3oQqj9x0mQmG8f8xq4m2m1m7v0b7kE=";

fn now() -> chrono::DateTime<chrono::Utc> {
    SystemClock.now_utc()
}
fn now_text() -> String {
    to_storage_timestamp(now())
}

fn b64() -> base64::engine::GeneralPurpose {
    base64::engine::general_purpose::STANDARD
}

fn canonical_payload_bytes(payload: &LicensePayload) -> Result<Vec<u8>, AppError> {
    // Canonical JSON: stable field order by struct definition; serde_json preserves order.
    serde_json::to_vec(payload)
        .map_err(|e| AppError::internal(format!("license payload encode: {e}")))
}

fn parse_time(s: &str) -> Result<chrono::DateTime<chrono::Utc>, AppError> {
    chrono::DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&chrono::Utc))
        .or_else(|_| {
            chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S")
                .map(|n| chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(n, chrono::Utc))
        })
        .map_err(|_| {
            AppError::validation("License date is invalid.")
                .field("license", "Use a valid signed license.")
        })
}

fn device_hash() -> String {
    // Privacy-minimized stable-ish fingerprint: hostname + os + arch. No raw serial numbers.
    let host = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "unknown-host".into());
    let raw = format!(
        "{}|{}|{}",
        host,
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    let mut hasher = Sha256::new();
    hasher.update(raw.as_bytes());
    hex::encode(hasher.finalize())
}

async fn ensure_identity(pool: &SqlitePool) -> Result<(String, String), AppError> {
    let existing_id = settings::get(pool, KEY_INSTALLATION_ID).await?;
    let existing_hash = settings::get(pool, KEY_DEVICE_HASH).await?;
    if let (Some(id), Some(hash)) = (existing_id, existing_hash) {
        return Ok((id, hash));
    }
    let id = new_id();
    let hash = device_hash();
    let now = now_text();
    let mut tx = pool.begin().await?;
    settings::set(&mut tx, KEY_INSTALLATION_ID, &id, &now, None, None).await?;
    settings::set(&mut tx, KEY_DEVICE_HASH, &hash, &now, None, None).await?;
    tx.commit().await?;
    Ok((id, hash))
}

fn request_code(installation_id: &str, device_hash: &str, app_version: &str) -> String {
    // Compact, no raw hardware serials. Contains only IDs/hashes/version/nonce/checksum.
    let nonce = &new_id()[..8];
    let body = format!("v1|{PRODUCT_ID}|{installation_id}|{device_hash}|{app_version}|{nonce}");
    let mut hasher = Sha256::new();
    hasher.update(body.as_bytes());
    let checksum = &hex::encode(hasher.finalize())[..10];
    let payload = format!("{body}|{checksum}");
    b64().encode(payload.as_bytes())
}

fn verify_signature(signed: &SignedLicense) -> Result<(), AppError> {
    if signed.algorithm.to_lowercase() != "ed25519" {
        return Err(AppError::validation(
            "License signature algorithm is not supported.",
        ));
    }
    let pk_bytes = b64()
        .decode(PUBLIC_KEY_B64)
        .map_err(|_| AppError::internal("License public key is invalid."))?;
    let pk_arr: [u8; 32] = pk_bytes
        .try_into()
        .map_err(|_| AppError::internal("License public key is invalid."))?;
    let vk = VerifyingKey::from_bytes(&pk_arr)
        .map_err(|_| AppError::internal("License public key is invalid."))?;
    let sig_bytes = b64()
        .decode(&signed.signature)
        .map_err(|_| AppError::validation("License signature is invalid."))?;
    let sig_arr: [u8; 64] = sig_bytes
        .try_into()
        .map_err(|_| AppError::validation("License signature is invalid."))?;
    let sig = Signature::from_bytes(&sig_arr);
    let data = canonical_payload_bytes(&signed.payload)?;
    vk.verify(&data, &sig).map_err(|_| {
        AppError::validation("License signature is invalid or the license was modified.")
    })
}

const GRACE_DAYS: i64 = 7;

fn validate_payload(
    payload: &LicensePayload,
    installation_id: &str,
    device_hash: &str,
    now: chrono::DateTime<chrono::Utc>,
) -> Result<String, AppError> {
    if payload.schema_version != 1 {
        return Err(AppError::validation("License version is not supported."));
    }
    if payload.product_id != PRODUCT_ID {
        return Err(AppError::validation(
            "This license is for a different product.",
        ));
    }
    if payload.installation_id != installation_id {
        return Err(AppError::validation(
            "This license is for a different installation.",
        ));
    }
    if payload.device_hash != device_hash {
        return Err(AppError::validation(
            "This license is for a different device.",
        ));
    }
    let from = parse_time(&payload.valid_from)?;
    let exp = parse_time(&payload.expires_at)?;
    if exp <= from {
        return Err(AppError::validation("License dates are invalid."));
    }
    if now < from {
        return Err(AppError::validation("This license is not active yet."));
    }
    if now >= exp {
        let grace_end = exp + chrono::Duration::days(GRACE_DAYS);
        if now < grace_end {
            return Ok("grace".into());
        }
        return Err(AppError::validation("This license has expired."));
    }
    Ok("active".into())
}

async fn check_clock_rollback(
    pool: &SqlitePool,
    now: chrono::DateTime<chrono::Utc>,
) -> Result<Option<String>, AppError> {
    let last = settings::get(pool, KEY_LAST_SEEN_AT).await?;
    let now_s = to_storage_timestamp(now);
    if let Some(last) = last {
        if let Ok(last_dt) = parse_time(&last) {
            // allow small skew (5 minutes)
            if now + chrono::Duration::minutes(5) < last_dt {
                return Ok(Some("System time moved backward. License status is locked until time is corrected or a reissued license is imported.".into()));
            }
        }
    }
    // best-effort update; ignore errors
    if let Ok(mut tx) = pool.begin().await {
        let _ = settings::set(&mut tx, KEY_LAST_SEEN_AT, &now_s, &now_s, None, None).await;
        let _ = tx.commit().await;
    }
    Ok(None)
}

pub async fn get_status(
    pool: &SqlitePool,
    app_version: &str,
) -> Result<LicenseStatusDto, AppError> {
    let (installation_id, device_hash) = ensure_identity(pool).await?;
    let request_code = request_code(&installation_id, &device_hash, app_version);
    let now = now();
    let rollback = check_clock_rollback(pool, now).await.unwrap_or(None);

    let signed_json = settings::get(pool, KEY_SIGNED_LICENSE).await?;
    if let Some(json) = signed_json {
        match serde_json::from_str::<SignedLicense>(&json) {
            Ok(signed) => {
                if let Some(msg) = rollback {
                    return Ok(LicenseStatusDto {
                        state: "invalid".into(),
                        product_id: PRODUCT_ID.into(),
                        installation_id,
                        device_hash,
                        request_code,
                        customer_name: Some(signed.payload.customer_name.clone()),
                        license_id: Some(signed.payload.license_id.clone()),
                        issued_at: Some(signed.payload.issued_at.clone()),
                        valid_from: Some(signed.payload.valid_from.clone()),
                        expires_at: Some(signed.payload.expires_at.clone()),
                        issuer_id: Some(signed.payload.issuer_id.clone()),
                        note: signed.payload.note.clone(),
                        last_error: Some(msg.clone()),
                        can_write: false,
                        message: msg,
                    });
                }
                match verify_signature(&signed).and_then(|_| {
                    validate_payload(&signed.payload, &installation_id, &device_hash, now)
                }) {
                    Ok(state) => {
                        let (msg, can_write) = if state == "grace" {
                            (
                                format!(
                                    "License expired on {}. Grace period is active ({} days). Import a renewed/reissued license now; new records will be blocked after grace ends.",
                                    signed.payload.expires_at, GRACE_DAYS
                                ),
                                true,
                            )
                        } else {
                            (
                                format!("License active until {}.", signed.payload.expires_at),
                                true,
                            )
                        };
                        return Ok(LicenseStatusDto {
                            state,
                            product_id: PRODUCT_ID.into(),
                            installation_id,
                            device_hash,
                            request_code,
                            customer_name: Some(signed.payload.customer_name),
                            license_id: Some(signed.payload.license_id),
                            issued_at: Some(signed.payload.issued_at),
                            valid_from: Some(signed.payload.valid_from),
                            expires_at: Some(signed.payload.expires_at.clone()),
                            issuer_id: Some(signed.payload.issuer_id),
                            note: signed.payload.note,
                            last_error: None,
                            can_write,
                            message: msg,
                        });
                    }
                    Err(e) => {
                        let msg = e.message.clone();
                        let state = if msg.to_lowercase().contains("expired") {
                            "expired"
                        } else {
                            "invalid"
                        };
                        return Ok(LicenseStatusDto {
                            state: state.into(),
                            product_id: PRODUCT_ID.into(),
                            installation_id,
                            device_hash,
                            request_code,
                            customer_name: Some(signed.payload.customer_name),
                            license_id: Some(signed.payload.license_id),
                            issued_at: Some(signed.payload.issued_at),
                            valid_from: Some(signed.payload.valid_from),
                            expires_at: Some(signed.payload.expires_at),
                            issuer_id: Some(signed.payload.issuer_id),
                            note: signed.payload.note,
                            last_error: Some(msg.clone()),
                            can_write: false,
                            message: msg,
                        });
                    }
                }
            }
            Err(_) => {
                return Ok(LicenseStatusDto {
                    state: "invalid".into(),
                    product_id: PRODUCT_ID.into(),
                    installation_id,
                    device_hash,
                    request_code,
                    customer_name: None,
                    license_id: None,
                    issued_at: None,
                    valid_from: None,
                    expires_at: None,
                    issuer_id: None,
                    note: None,
                    last_error: Some("Stored license is unreadable.".into()),
                    can_write: false,
                    message: "Stored license is unreadable. Import a valid license.".into(),
                });
            }
        }
    }

    // Trial (local, tamper-aware minimal): 14 days from first seen.
    let trial_started = settings::get(pool, KEY_TRIAL_STARTED_AT).await?;
    let started = if let Some(v) = trial_started {
        v
    } else {
        let v = now_text();
        let mut tx = pool.begin().await?;
        settings::set(&mut tx, KEY_TRIAL_STARTED_AT, &v, &v, None, None).await?;
        tx.commit().await?;
        v
    };
    let started_dt = parse_time(&started).unwrap_or(now);
    let trial_days: i64 = 14;
    let expires = started_dt + chrono::Duration::days(trial_days);
    if let Some(msg) = rollback {
        return Ok(LicenseStatusDto {
            state: "invalid".into(),
            product_id: PRODUCT_ID.into(),
            installation_id,
            device_hash,
            request_code,
            customer_name: None,
            license_id: None,
            issued_at: Some(started),
            valid_from: Some(started_dt.to_rfc3339()),
            expires_at: Some(expires.to_rfc3339()),
            issuer_id: None,
            note: None,
            last_error: Some(msg.clone()),
            can_write: false,
            message: msg,
        });
    }
    if now < expires {
        let msg = format!(
            "Trial active until {}. Import a license before expiry.",
            expires.to_rfc3339()
        );
        Ok(LicenseStatusDto {
            state: "trial".into(),
            product_id: PRODUCT_ID.into(),
            installation_id,
            device_hash,
            request_code,
            customer_name: None,
            license_id: None,
            issued_at: Some(started),
            valid_from: Some(started_dt.to_rfc3339()),
            expires_at: Some(expires.to_rfc3339()),
            issuer_id: None,
            note: None,
            last_error: None,
            can_write: true,
            message: msg,
        })
    } else {
        let msg = "Trial expired. Import a valid license to continue creating records. You can still view data, backup, and export.".to_string();
        Ok(LicenseStatusDto {
            state: "expired".into(),
            product_id: PRODUCT_ID.into(),
            installation_id,
            device_hash,
            request_code,
            customer_name: None,
            license_id: None,
            issued_at: Some(started),
            valid_from: Some(started_dt.to_rfc3339()),
            expires_at: Some(expires.to_rfc3339()),
            issuer_id: None,
            note: None,
            last_error: Some(msg.clone()),
            can_write: false,
            message: msg,
        })
    }
}

pub async fn import_license(
    pool: &SqlitePool,
    actor: &SessionUser,
    license_text: &str,
    correlation_id: &str,
) -> Result<LicenseStatusDto, AppError> {
    let (installation_id, device_hash) = ensure_identity(pool).await?;
    let text = license_text.trim();
    // accept raw JSON or base64-encoded JSON
    let json = if text.starts_with('{') {
        text.to_string()
    } else {
        let bytes = b64().decode(text).map_err(|_| {
            AppError::validation("License file/text is not valid.").field(
                "license",
                "Paste the signed license JSON or activation code.",
            )
        })?;
        String::from_utf8(bytes)
            .map_err(|_| AppError::validation("License file/text is not valid."))?
    };
    let signed: SignedLicense = serde_json::from_str(&json).map_err(|_| {
        AppError::validation("License format is invalid.")
            .field("license", "Use a signed EagleNest license.")
    })?;
    let now = now();
    verify_signature(&signed)?;
    validate_payload(&signed.payload, &installation_id, &device_hash, now)?;

    let now_s = now_text();
    let mut tx = pool.begin().await?;
    settings::set(
        &mut tx,
        KEY_SIGNED_LICENSE,
        &json,
        &now_s,
        Some(&actor.id),
        Some(correlation_id),
    )
    .await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now_s,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "license.import",
            target_type: Some("license"),
            target_id: Some(&signed.payload.license_id),
            outcome: "success",
            summary: "Imported and verified signed license.",
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;
    get_status(pool, env!("CARGO_PKG_VERSION")).await
}

/// Guard for write commands. Allows active/trial; blocks expired/invalid/unlicensed.
/// Expired/invalid states must still allow license renewal, viewing, backup/restore/export.
#[allow(dead_code)]
pub async fn require_writable(pool: &SqlitePool, app_version: &str) -> Result<(), AppError> {
    let status = get_status(pool, app_version).await?;
    if status.can_write {
        return Ok(());
    }
    Err(AppError::new(
        "LICENSE_BLOCKED",
        format!("{} ({})", status.message, status.state),
        false,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn test_key() -> SigningKey {
        SigningKey::from_bytes(&[7u8; 32])
    }

    fn sample_payload(valid_from: &str, expires_at: &str) -> LicensePayload {
        LicensePayload {
            schema_version: 1,
            license_id: "lic1".into(),
            product_id: PRODUCT_ID.into(),
            customer_name: "Clinic".into(),
            installation_id: "inst".into(),
            device_hash: "dev".into(),
            issued_at: valid_from.into(),
            valid_from: valid_from.into(),
            expires_at: expires_at.into(),
            issuer_id: "issuer".into(),
            note: None,
        }
    }

    fn at(value: &str) -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::parse_from_rfc3339(value)
            .unwrap()
            .with_timezone(&chrono::Utc)
    }

    #[test]
    fn active_license_is_active() {
        let p = sample_payload("2026-01-01T00:00:00Z", "2026-12-31T00:00:00Z");
        assert_eq!(
            validate_payload(&p, "inst", "dev", at("2026-06-01T00:00:00Z")).unwrap(),
            "active"
        );
    }

    #[test]
    fn expired_license_has_grace_then_blocks() {
        let p = sample_payload("2026-01-01T00:00:00Z", "2026-06-01T00:00:00Z");
        // within the grace window: writable
        assert_eq!(
            validate_payload(&p, "inst", "dev", at("2026-06-03T00:00:00Z")).unwrap(),
            "grace"
        );
        // exactly at the end of grace: blocked
        let err = validate_payload(&p, "inst", "dev", at("2026-06-08T00:00:00Z")).unwrap_err();
        assert!(err.message.contains("expired"), "{}", err.message);
    }

    #[test]
    fn future_or_mismatched_license_is_rejected() {
        let p = sample_payload("2026-06-01T00:00:00Z", "2026-12-31T00:00:00Z");
        assert!(validate_payload(&p, "inst", "dev", at("2026-01-01T00:00:00Z")).is_err());
        assert!(validate_payload(&p, "other", "dev", at("2026-07-01T00:00:00Z")).is_err());
        assert!(validate_payload(&p, "inst", "other", at("2026-07-01T00:00:00Z")).is_err());
    }

    #[test]
    fn sign_and_verify_roundtrip() {
        let sk = test_key();
        let vk = sk.verifying_key();
        let payload = LicensePayload {
            schema_version: 1,
            license_id: "lic1".into(),
            product_id: PRODUCT_ID.into(),
            customer_name: "Clinic".into(),
            installation_id: "inst".into(),
            device_hash: "dev".into(),
            issued_at: "2026-01-01T00:00:00Z".into(),
            valid_from: "2026-01-01T00:00:00Z".into(),
            expires_at: "2027-01-01T00:00:00Z".into(),
            issuer_id: "issuer".into(),
            note: None,
        };
        let bytes = canonical_payload_bytes(&payload).unwrap();
        let sig = sk.sign(&bytes);
        vk.verify(&bytes, &sig).unwrap();
    }
}
