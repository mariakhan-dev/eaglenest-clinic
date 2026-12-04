//! P0-6 app-side verification harness.
//!
//! Reads the proof `.lic` and public key, then evaluates valid, grace, expired,
//! rollback, and tampered cases. Contains verification code only; no signing
//! key or signing routine. Proof-workspace code only.

use p0_6_signed_license::{
    verify_and_evaluate, LicenseDocument, LicenseEvaluation, VerificationContext,
};
use serde_json::json;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let demo = PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phase-0-evidence/P0-6-signed-license/demo"
    ));
    let document: LicenseDocument = serde_json::from_slice(&fs::read(demo.join("license.lic"))?)?;
    let public_key = fs::read_to_string(demo.join("public-key.txt"))?
        .trim()
        .to_string();

    let expires = document.payload.expires_at_unix;
    let valid_from = document.payload.valid_from_unix;
    let active_now = valid_from + 60 * 24 * 60 * 60; // two months after start

    let mut report = Vec::new();
    report.push(case(
        "valid_active",
        &document,
        &public_key,
        context(active_now),
    ));
    report.push(case(
        "grace",
        &document,
        &public_key,
        context(expires + 2 * 24 * 60 * 60),
    ));
    report.push(case(
        "expired",
        &document,
        &public_key,
        context(expires + 8 * 24 * 60 * 60),
    ));
    report.push(case(
        "not_yet_valid",
        &document,
        &public_key,
        context(valid_from - 24 * 60 * 60),
    ));

    let mut rollback = context(active_now);
    rollback.last_seen_unix = Some(active_now + 60 * 60);
    report.push(case("clock_rollback", &document, &public_key, rollback));

    let mut altered_payload = document.clone();
    altered_payload.payload.customer_name = "Altered Clinic".to_string();
    report.push(case(
        "tampered_payload",
        &altered_payload,
        &public_key,
        context(active_now),
    ));

    let mut altered_signature = document.clone();
    let mut signature_bytes = hex::decode(&altered_signature.signature)?;
    signature_bytes[0] ^= 0xFF;
    altered_signature.signature = hex::encode(signature_bytes);
    report.push(case(
        "tampered_signature",
        &altered_signature,
        &public_key,
        context(active_now),
    ));

    let output = json!({
        "licenseId": document.payload.license_id,
        "productId": document.payload.product_id,
        "installationId": document.payload.installation_id,
        "validFromUnix": document.payload.valid_from_unix,
        "expiresAtUnix": document.payload.expires_at_unix,
        "cases": report,
    });

    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}

fn context(now_unix: i64) -> VerificationContext {
    VerificationContext::new("install-proof-001", "sha256:device-proof-001", now_unix)
}

fn case(
    name: &str,
    document: &LicenseDocument,
    public_key: &str,
    context: VerificationContext,
) -> serde_json::Value {
    let evaluation: LicenseEvaluation = verify_and_evaluate(document, public_key, &context);
    json!({
        "case": name,
        "nowUnix": context.now_unix,
        "state": evaluation.state,
        "code": evaluation.code,
        "message": evaluation.message,
        "capabilities": evaluation.capabilities,
    })
}
