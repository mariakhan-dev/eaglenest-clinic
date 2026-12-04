//! P0-6 proof stub for the server-only license generator.
//!
//! TEST ONLY. The private key here is derived from a public literal so the proof
//! is reproducible. Production signing keys never enter the repository, the
//! desktop app, logs, or build artifacts (D-010).

use ed25519_dalek::{Signer, SigningKey};
use p0_6_signed_license::{
    canonical_payload_bytes, LicenseDocument, LicensePayload, LICENSE_SCHEMA_VERSION, PRODUCT_ID,
    PROOF_SIGNING_KEY_MARKER,
};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let evidence = PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phase-0-evidence/P0-6-signed-license/demo"
    ));
    fs::create_dir_all(&evidence)?;

    let seed: [u8; 32] = Sha256::digest(PROOF_SIGNING_KEY_MARKER.as_bytes()).into();
    let signing_key = SigningKey::from_bytes(&seed);

    let payload = LicensePayload {
        schema_version: LICENSE_SCHEMA_VERSION,
        license_id: "LIC-PROOF-2026-0001".to_string(),
        product_id: PRODUCT_ID.to_string(),
        customer_name: "EagleNest Proof Clinic".to_string(),
        installation_id: "install-proof-001".to_string(),
        device_fingerprint: "sha256:device-proof-001".to_string(),
        issued_at_unix: 1_764_547_200, // 2026-12-01T00:00:00Z
        valid_from_unix: 1_764_547_200,
        expires_at_unix: 1_796_083_200, // 2026-12-01 + 365 days
        issuer_id: "issuer-proof".to_string(),
        note: Some("Proof-only license. Not a commercial license.".to_string()),
    };

    let signature = signing_key.sign(&canonical_payload_bytes(&payload));
    let document = LicenseDocument {
        payload,
        signature: hex::encode(signature.to_bytes()),
    };

    let license_path = evidence.join("license.lic");
    fs::write(&license_path, serde_json::to_vec_pretty(&document)?)?;

    let public_key_hex = hex::encode(signing_key.verifying_key().to_bytes());
    fs::write(
        evidence.join("public-key.txt"),
        format!("{public_key_hex}\n"),
    )?;

    println!("license_path={}", license_path.display());
    println!("public_key_hex={public_key_hex}");
    println!("signing_key_marker_present_in_generator=true");
    println!("production_warning=TEST KEY ONLY; production private key is server/CI-only (D-010)");

    Ok(())
}
