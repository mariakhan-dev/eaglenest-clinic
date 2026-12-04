//! P0-1 proof: a typed Tauri command behind a versioned request/response DTO.
//!
//! This is proof-workspace code only. It demonstrates:
//! - a typed request crossing the JS -> Rust boundary,
//! - a versioned success DTO with a correlation ID,
//! - a safe error DTO (stable code, safe message, field map, retryable flag),
//! - idempotent replay for a repeated request id,
//! - no SQL/paths/secrets/raw records in any payload.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::State;

/// Bumped whenever the wire contract changes in a breaking way.
pub const DTO_SCHEMA_VERSION: u32 = 1;

static CORRELATION_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SubmitProofRequest {
    pub request_id: String,
    pub patient_code: String,
    pub systolic: u16,
    pub diastolic: u16,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SubmitProofResponse {
    pub schema_version: u32,
    pub correlation_id: String,
    pub request_id: String,
    pub accepted: bool,
    pub replayed: bool,
    pub received_at_unix_ms: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    pub schema_version: u32,
    pub code: String,
    pub message: String,
    pub retryable: bool,
    pub correlation_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_errors: Option<BTreeMap<String, String>>,
}

#[derive(Default)]
pub struct ProofState {
    processed: Mutex<BTreeMap<String, SubmitProofResponse>>,
}

fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn next_correlation_id() -> String {
    let seq = CORRELATION_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("cor-{:x}-{:04x}", now_unix_ms(), seq & 0xffff)
}

fn is_valid_patient_code(code: &str) -> bool {
    let bytes = code.as_bytes();
    bytes.len() == 8 && bytes.starts_with(b"PAT-") && bytes[4..].iter().all(u8::is_ascii_digit)
}

/// Pure handler so it can be unit-tested without a Tauri runtime.
pub fn handle_submit(
    request: SubmitProofRequest,
    state: &ProofState,
) -> Result<SubmitProofResponse, CommandError> {
    let correlation_id = next_correlation_id();

    let mut field_errors: BTreeMap<String, String> = BTreeMap::new();

    if request.request_id.trim().is_empty() {
        field_errors.insert(
            "requestId".to_string(),
            "Request id is required.".to_string(),
        );
    }
    if !is_valid_patient_code(&request.patient_code) {
        field_errors.insert(
            "patientCode".to_string(),
            "Patient code must match PAT-0000 (four digits).".to_string(),
        );
    }
    if !(60..=260).contains(&request.systolic) {
        field_errors.insert(
            "systolic".to_string(),
            "Systolic must be between 60 and 260.".to_string(),
        );
    }
    if !(40..=160).contains(&request.diastolic) {
        field_errors.insert(
            "diastolic".to_string(),
            "Diastolic must be between 40 and 160.".to_string(),
        );
    }
    if request.systolic <= request.diastolic {
        field_errors.insert(
            "bloodPressure".to_string(),
            "Systolic must be greater than diastolic.".to_string(),
        );
    }

    if !field_errors.is_empty() {
        eprintln!(
            "[P0-1] submit_proof validation_error correlation_id={} fields={:?}",
            correlation_id,
            field_errors.keys().collect::<Vec<_>>()
        );
        return Err(CommandError {
            schema_version: DTO_SCHEMA_VERSION,
            code: "VALIDATION".to_string(),
            message: "The request could not be validated.".to_string(),
            retryable: false,
            correlation_id,
            field_errors: Some(field_errors),
        });
    }

    let mut processed = match state.processed.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    // Idempotent replay: the same request id returns the original decision.
    if let Some(existing) = processed.get(&request.request_id) {
        let mut replay = existing.clone();
        replay.replayed = true;
        eprintln!(
            "[P0-1] submit_proof replay schema_version={} correlation_id={} request_id={}",
            replay.schema_version, replay.correlation_id, replay.request_id
        );
        return Ok(replay);
    }

    let response = SubmitProofResponse {
        schema_version: DTO_SCHEMA_VERSION,
        correlation_id,
        request_id: request.request_id.clone(),
        accepted: true,
        replayed: false,
        received_at_unix_ms: now_unix_ms(),
    };
    processed.insert(request.request_id, response.clone());
    eprintln!(
        "[P0-1] submit_proof accepted schema_version={} correlation_id={} request_id={}",
        response.schema_version, response.correlation_id, response.request_id
    );
    Ok(response)
}

mod commands {
    use super::*;

    #[tauri::command]
    pub fn submit_proof(
        request: SubmitProofRequest,
        state: State<'_, ProofState>,
    ) -> Result<SubmitProofResponse, CommandError> {
        handle_submit(request, &state)
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(ProofState::default())
        .invoke_handler(tauri::generate_handler![commands::submit_proof])
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_request() -> SubmitProofRequest {
        SubmitProofRequest {
            request_id: "req-001".to_string(),
            patient_code: "PAT-0042".to_string(),
            systolic: 120,
            diastolic: 80,
        }
    }

    #[test]
    fn valid_request_returns_versioned_dto_with_correlation_id() {
        let response = handle_submit(valid_request(), &ProofState::default()).expect("valid");
        assert_eq!(response.schema_version, DTO_SCHEMA_VERSION);
        assert!(response.accepted);
        assert!(!response.replayed);
        assert!(response.correlation_id.starts_with("cor-"));
        assert!(response.received_at_unix_ms > 0);
    }

    #[test]
    fn invalid_request_returns_safe_validation_error_and_field_map() {
        let mut request = valid_request();
        request.patient_code = "bad code".to_string();
        request.systolic = 80;
        request.diastolic = 90;

        let error = handle_submit(request, &ProofState::default()).expect_err("invalid");
        assert_eq!(error.code, "VALIDATION");
        assert!(!error.retryable);
        let fields = error.field_errors.expect("field map");
        assert!(fields.contains_key("patientCode"));
        assert!(fields.contains_key("bloodPressure"));
        // Safe message only: no SQL, paths, or internal identifiers.
        assert!(!error.message.contains("SELECT"));
        assert!(!error.message.contains("C:\\"));
    }

    #[test]
    fn repeated_request_id_replays_original_decision() {
        let state = ProofState::default();
        let first = handle_submit(valid_request(), &state).expect("first");
        let second = handle_submit(valid_request(), &state).expect("second");
        assert!(!first.replayed);
        assert!(second.replayed);
        assert_eq!(first.correlation_id, second.correlation_id);
        assert_eq!(first.request_id, second.request_id);
    }
}
