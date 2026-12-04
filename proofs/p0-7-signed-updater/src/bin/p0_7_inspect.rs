//! P0-7 inspection harness: parses real `latest.json`, verifies a real Tauri
//! Minisign artifact signature, runs tamper/wrong-key/tampered-version cases,
//! proves offline handling is non-blocking, and exercises the install guard.
//!
//! Proof-workspace code only; artifacts and keys are throwaway.

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use p0_7_signed_updater::{
    check_update, decode_minisign_text, install_decision, network_probe, offline_outcome,
    verify_artifact, Channel, CheckOutcome, InstallDecision, PreUpdateBackup,
    UpdateMetadata, UpdatePolicy, WorkflowState, DEFAULT_ALLOWED_HOST, WINDOWS_NSIS_TARGET,
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

struct Args {
    artifact: PathBuf,
    signature: PathBuf,
    signature_no_version: Option<PathBuf>,
    public_key: PathBuf,
    demo: PathBuf,
}

fn parse_args() -> Args {
    let mut artifact = None;
    let mut signature = None;
    let mut signature_no_version = None;
    let mut public_key = None;
    let mut demo = None;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args.next().expect("flag requires a value");
        match flag.as_str() {
            "--artifact" => artifact = Some(PathBuf::from(value)),
            "--signature" => signature = Some(PathBuf::from(value)),
            "--signature-no-version" => signature_no_version = Some(PathBuf::from(value)),
            "--public-key" => public_key = Some(PathBuf::from(value)),
            "--demo" => demo = Some(PathBuf::from(value)),
            other => panic!("unknown flag {other}"),
        }
    }
    Args {
        artifact: artifact.expect("--artifact"),
        signature: signature.expect("--signature"),
        signature_no_version,
        public_key: public_key.expect("--public-key"),
        demo: demo.expect("--demo"),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = parse_args();
    fs::create_dir_all(&args.demo)?;

    let bytes = fs::read(&args.artifact)?;
    let signature = fs::read_to_string(&args.signature)?.trim().to_string();
    let public_key = fs::read_to_string(&args.public_key)?.trim().to_string();
    let artifact_hash = hex::encode(Sha256::digest(&bytes));
    let artifact_name = args
        .artifact
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    // A realistic static-format manifest.
    let mut platforms = BTreeMap::new();
    platforms.insert(
        WINDOWS_NSIS_TARGET.to_string(),
        serde_json::json!({
            "url": format!("https://{DEFAULT_ALLOWED_HOST}/stable/{artifact_name}"),
            "signature": signature,
        }),
    );
    let manifest = json!({
        "version": "1.1.0",
        "notes": "P0-7 proof release notes: signed update verification.",
        "pub_date": "2026-12-04T00:00:00Z",
        "platforms": platforms,
    });
    let manifest_path = args.demo.join("latest.json");
    fs::write(&manifest_path, serde_json::to_vec_pretty(&manifest)?)?;

    let parsed = UpdateMetadata::from_json(&fs::read_to_string(&manifest_path)?)?;
    let policy = UpdatePolicy::new("1.0.0")?;
    let endpoint = policy.channel.endpoint(&policy.allowed_host)?;

    let mut cases = Vec::new();

    let available = check_update(&parsed, &policy, &endpoint)?;
    cases.push(case(
        "valid_static_metadata_detects_update",
        matches!(&available, CheckOutcome::UpdateAvailable { version, target, .. } if version == "1.1.0" && target == WINDOWS_NSIS_TARGET),
        &available,
    ));

    let same = check_update(
        &parsed,
        &UpdatePolicy::new("1.1.0")?,
        &policy.channel.endpoint(&policy.allowed_host)?,
    )?;
    cases.push(case(
        "same_version_is_not_an_update",
        matches!(same, CheckOutcome::NoUpdate { .. }),
        &same,
    ));

    let older = check_update(
        &parsed,
        &UpdatePolicy::new("1.2.0")?,
        &policy.channel.endpoint(&policy.allowed_host)?,
    )?;
    cases.push(case(
        "no_automatic_downgrade",
        matches!(older, CheckOutcome::NoUpdate { .. }),
        &older,
    ));

    let verified = verify_artifact(&bytes, &signature, &public_key, "1.1.0", true);
    cases.push(case(
        "valid_artifact_signature_and_signed_version",
        matches!(&verified, Ok(value) if value.signed_version.as_deref() == Some("1.1.0")),
        &verified,
    ));

    let mut tampered_bytes = bytes.clone();
    let last = tampered_bytes.len() - 1;
    tampered_bytes[last] ^= 0xFF;
    let tampered = verify_artifact(&tampered_bytes, &signature, &public_key, "1.1.0", true);
    cases.push(case(
        "tampered_artifact_rejected",
        error_code(&tampered) == Some("UPDATE_SIGNATURE_INVALID"),
        &tampered,
    ));

    // Metadata says 1.2.0 but the artifact was signed for 1.1.0. This is the
    // signed-version binding that stops a tampered endpoint response from
    // pairing a newer version with an older installer.
    let mismatched = verify_artifact(&bytes, &signature, &public_key, "1.2.0", true);
    cases.push(case(
        "tampered_metadata_version_rejected",
        error_code(&mismatched) == Some("UPDATE_SIGNED_VERSION_MISMATCH"),
        &mismatched,
    ));

    let corrupted_key = corrupt_public_key(&public_key)?;
    let wrong_key = verify_artifact(&bytes, &signature, &corrupted_key, "1.1.0", true);
    cases.push(case(
        "wrong_public_key_rejected",
        matches!(
            error_code(&wrong_key),
            Some("UPDATE_SIGNATURE_INVALID") | Some("UPDATE_SIGNATURE_ENCODING_INVALID")
        ),
        &wrong_key,
    ));

    let malformed = verify_artifact(&bytes, "not base64!!!", &public_key, "1.1.0", true);
    cases.push(case(
        "malformed_signature_rejected",
        error_code(&malformed) == Some("UPDATE_SIGNATURE_ENCODING_INVALID"),
        &malformed,
    ));

    if let Some(path) = &args.signature_no_version {
        let raw = fs::read_to_string(path)?.trim().to_string();
        let missing = verify_artifact(&bytes, &raw, &public_key, "1.1.0", true);
        cases.push(case(
            "missing_signed_version_rejected_by_policy",
            error_code(&missing) == Some("UPDATE_MISSING_SIGNED_VERSION"),
            &missing,
        ));
        let optional = verify_artifact(&bytes, &raw, &public_key, "1.1.0", false);
        cases.push(case(
            "signed_version_optional_for_legacy_release",
            optional.is_ok(),
            &optional,
        ));
    }

    let insecure = check_update(
        &parsed,
        &policy,
        &"http://updates.eaglenest.example/stable/latest.json".parse()?,
    );
    cases.push(case(
        "http_endpoint_rejected",
        error_code(&insecure) == Some("UPDATE_INSECURE_ENDPOINT"),
        &insecure,
    ));

    let evil_host = check_update(
        &parsed,
        &policy,
        &"https://evil.example/stable/latest.json".parse()?,
    );
    cases.push(case(
        "untrusted_host_rejected",
        error_code(&evil_host) == Some("UPDATE_HOST_NOT_ALLOWED"),
        &evil_host,
    ));

    let lookalike = check_update(
        &parsed,
        &policy,
        &"https://updates.eaglenest.example.evil.example/stable/latest.json".parse()?,
    );
    cases.push(case(
        "lookalike_host_rejected",
        error_code(&lookalike) == Some("UPDATE_HOST_NOT_ALLOWED"),
        &lookalike,
    ));

    let probe = network_probe("127.0.0.1", 1, Duration::from_millis(400));
    let offline = match probe {
        Ok(()) => json!({"unexpected": "port 1 accepted a connection"}),
        Err(reason) => serde_json::to_value(offline_outcome(reason))?,
    };
    let non_blocking = matches!(
        serde_json::from_value::<CheckOutcome>(offline.clone()),
        Ok(CheckOutcome::Offline {
            non_blocking: true,
            ..
        })
    );
    cases.push(case(
        "offline_check_is_non_blocking",
        non_blocking,
        &offline,
    ));

    let good_backup = PreUpdateBackup {
        verified: true,
        path: args.demo.join("pre-update-backup"),
    };
    let allowed = install_decision(&WorkflowState::default(), Some(&good_backup));
    cases.push(case(
        "install_allowed_when_idle_and_backed_up",
        matches!(allowed, InstallDecision::Allowed),
        &allowed,
    ));

    let guards = [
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
    let mut blocked_codes = Vec::new();
    for (state, expected) in guards {
        match install_decision(&state, Some(&good_backup)) {
            InstallDecision::Blocked(blocked) if blocked.code == expected => {
                blocked_codes.push(expected)
            }
            other => panic!("expected {expected}, got {other:?}"),
        }
    }
    cases.push(case(
        "install_blocked_during_unsafe_workflow",
        blocked_codes.len() == 6,
        &blocked_codes,
    ));

    let no_backup = install_decision(&WorkflowState::default(), None);
    cases.push(case(
        "install_blocked_without_pre_update_backup",
        matches!(&no_backup, InstallDecision::Blocked(blocked) if blocked.code == "INSTALL_BLOCKED_NO_BACKUP"),
        &no_backup,
    ));

    let stable = UpdatePolicy::new("1.0.0")?;
    let beta = Channel::Beta.endpoint(&stable.allowed_host)?;
    let signing = json!({
        "defaultChannel": stable.channel,
        "stableEndpoint": stable.channel.endpoint(&stable.allowed_host)?.to_string(),
        "betaEndpoint": beta.to_string(),
        "signatureRequired": stable.signature_required(),
        "requireSignedVersion": stable.require_signed_version,
    });
    cases.push(case(
        "stable_default_beta_optional_https_and_signed",
        stable.channel == Channel::Stable
            && signing["signatureRequired"] == true
            && beta.scheme() == "https",
        &signing,
    ));

    let failed = cases.iter().filter(|case| case["pass"] != true).count();
    let summary = json!({
        "artifact": artifact_name,
        "artifactBytes": bytes.len(),
        "artifactSha256": artifact_hash,
        "manifest": manifest_path.to_string_lossy(),
        "cases": cases,
        "passed": cases.len() - failed,
        "failed": failed,
    });

    fs::write(
        args.demo.join("result.json"),
        serde_json::to_vec_pretty(&summary)?,
    )?;

    for case in summary["cases"].as_array().unwrap() {
        println!(
            "{:<4} {}",
            if case["pass"] == true { "PASS" } else { "FAIL" },
            case["case"].as_str().unwrap_or("?")
        );
        println!("     {}", serde_json::to_string(&case["detail"])?);
    }
    println!(
        "\nsummary: {} passed, {} failed; artifact sha256={}",
        summary["passed"], summary["failed"], artifact_hash
    );
    println!("manifest written: {}", manifest_path.display());

    if failed > 0 {
        std::process::exit(1);
    }
    Ok(())
}

fn case(name: &str, pass: bool, detail: &impl serde::Serialize) -> serde_json::Value {
    json!({
        "case": name,
        "pass": pass,
        "detail": detail,
    })
}

fn error_code<T>(result: &Result<T, p0_7_signed_updater::UpdateError>) -> Option<&'static str> {
    result.as_ref().err().map(|error| error.code())
}

/// Flip one byte of the decoded public-key payload, then re-wrap it in the outer
/// base64. The result is a syntactically valid but untrusted key.
fn corrupt_public_key(raw: &str) -> Result<String, Box<dyn std::error::Error>> {
    let text = decode_minisign_text(raw).map_err(|error| format!("{error:?}"))?;
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let key_line = lines
        .iter_mut()
        .find(|line| !line.starts_with("untrusted comment:"))
        .ok_or("missing key line")?;
    let mut chars: Vec<char> = key_line.chars().collect();
    let index = chars.len() / 2;
    chars[index] = if chars[index] == 'A' { 'B' } else { 'A' };
    *key_line = chars.into_iter().collect();
    Ok(BASE64.encode(lines.join("\n") + "\n"))
}

#[allow(dead_code)]
fn assert_artifact(path: &Path) -> usize {
    fs::metadata(path).map(|m| m.len() as usize).unwrap_or(0)
}

