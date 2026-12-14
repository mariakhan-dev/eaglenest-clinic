//! Signed online updates: settings, status, check, download and install.
//!
//! Network failures never block clinical work; they only produce a non-fatal
//! status. Installation requires an idle application, a verified pre-update
//! backup, a downloaded artifact, and a valid signature. React never decides
//! any of that.

use crate::application::auth::SessionUser;
use crate::application::backup;
use crate::application::error::AppError;
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::ids::new_id;
use crate::domain::updates::{self, UpdateChannel, UpdateRuleError};
use crate::infrastructure::activity::ActivityTracker;
use crate::repositories::{audit, settings, updates as update_repo};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::sync::Mutex;
use std::time::Duration;
use tauri::Manager;
use tauri_plugin_updater::{Update, UpdaterExt};

const KEY_CHANNEL: &str = "updates.channel";
const KEY_AUTO_CHECK: &str = "updates.autoCheck";
const KEY_INTERVAL_HOURS: &str = "updates.intervalHours";
const KEY_CHECK_ON_STARTUP: &str = "updates.checkOnStartup";
const KEY_ENDPOINT_BASE: &str = "updates.endpointBase";
const KEY_LAST_CHECKED_AT: &str = "updates.lastCheckedAt";
const KEY_LAST_RESULT: &str = "updates.lastResult";
const KEY_LAST_ERROR: &str = "updates.lastError";
const KEY_AVAILABLE_VERSION: &str = "updates.availableVersion";
const KEY_AVAILABLE_NOTES: &str = "updates.availableNotes";
const KEY_AVAILABLE_PUBLISHED_AT: &str = "updates.availablePublishedAt";
const KEY_LAST_AUTO_CHECK_AT: &str = "updates.lastAutoCheckAt";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSettingsDto {
    pub channel: String,
    pub auto_check: bool,
    pub interval_hours: i64,
    pub check_on_startup: bool,
    pub endpoint_base: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateHistoryDto {
    pub id: String,
    pub checked_at: String,
    pub channel: String,
    pub result: String,
    pub from_version: String,
    pub to_version: Option<String>,
    pub release_notes: Option<String>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AvailableUpdateDto {
    pub version: String,
    pub notes: Option<String>,
    pub published_at: Option<String>,
    pub current_version: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStatusDto {
    pub current_version: String,
    pub channel: String,
    pub auto_check: bool,
    pub interval_hours: i64,
    pub check_on_startup: bool,
    pub endpoint_base: String,
    pub last_checked_at: Option<String>,
    pub last_result: Option<String>,
    pub last_error: Option<String>,
    pub available: Option<AvailableUpdateDto>,
    pub downloaded: bool,
    pub downloaded_bytes: u64,
    pub active_operations: Vec<String>,
    pub history: Vec<UpdateHistoryDto>,
}

/// In-memory handle to the release found by the last successful check.
pub struct PendingUpdate {
    pub update: Update,
    pub bytes: Option<Vec<u8>>,
}

fn rule_error(error: UpdateRuleError) -> AppError {
    AppError::new(error.code(), error.to_string(), false)
}

pub async fn get_settings(pool: &SqlitePool) -> Result<UpdateSettingsDto, AppError> {
    let channel = settings::get(pool, KEY_CHANNEL)
        .await?
        .unwrap_or_else(|| "stable".to_string());
    let auto_check = settings::get(pool, KEY_AUTO_CHECK)
        .await?
        .unwrap_or_else(|| "true".to_string())
        == "true";
    let interval_hours = settings::get_i64(pool, KEY_INTERVAL_HOURS, 24).await?;
    let check_on_startup = settings::get(pool, KEY_CHECK_ON_STARTUP)
        .await?
        .unwrap_or_else(|| "true".to_string())
        == "true";
    let endpoint_base = settings::get(pool, KEY_ENDPOINT_BASE)
        .await?
        .unwrap_or_else(|| updates::DEFAULT_ENDPOINT_BASE.to_string());

    Ok(UpdateSettingsDto {
        channel: if UpdateChannel::parse(&channel).is_some() {
            channel
        } else {
            UpdateChannel::Stable.as_str().to_string()
        },
        auto_check,
        interval_hours: interval_hours.clamp(0, 24 * 30),
        check_on_startup,
        endpoint_base,
    })
}

pub async fn update_settings(
    pool: &SqlitePool,
    actor: &SessionUser,
    request: UpdateSettingsDto,
    correlation_id: &str,
) -> Result<UpdateSettingsDto, AppError> {
    let channel = UpdateChannel::parse(&request.channel)
        .ok_or_else(|| rule_error(UpdateRuleError::InvalidChannel))?;
    let endpoint_base =
        updates::validate_endpoint_base(&request.endpoint_base).map_err(rule_error)?;
    let interval_hours = request.interval_hours.clamp(0, 24 * 30);
    let now = to_storage_timestamp(SystemClock.now_utc());

    let mut tx = pool.begin().await?;
    for (key, value) in [
        (KEY_CHANNEL, channel.as_str().to_string()),
        (
            KEY_AUTO_CHECK,
            if request.auto_check { "true" } else { "false" }.to_string(),
        ),
        (KEY_INTERVAL_HOURS, interval_hours.to_string()),
        (
            KEY_CHECK_ON_STARTUP,
            if request.check_on_startup {
                "true"
            } else {
                "false"
            }
            .to_string(),
        ),
        (KEY_ENDPOINT_BASE, endpoint_base.clone()),
    ] {
        settings::set(
            &mut tx,
            key,
            &value,
            &now,
            Some(&actor.id),
            Some(correlation_id),
        )
        .await?;
    }
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "update.settings.update",
            target_type: Some("settings"),
            target_id: Some("updates"),
            outcome: "success",
            summary: "Updated update channel and automatic check settings.",
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    Ok(UpdateSettingsDto {
        channel: channel.as_str().to_string(),
        auto_check: request.auto_check,
        interval_hours,
        check_on_startup: request.check_on_startup,
        endpoint_base,
    })
}

pub async fn history(pool: &SqlitePool, limit: i64) -> Result<Vec<UpdateHistoryDto>, AppError> {
    let rows = update_repo::list(pool, limit.clamp(1, 100)).await?;
    Ok(rows
        .into_iter()
        .map(|record| UpdateHistoryDto {
            id: record.id,
            checked_at: record.checked_at,
            channel: record.channel,
            result: record.result,
            from_version: record.from_version,
            to_version: record.to_version,
            release_notes: record.release_notes,
            error_code: record.error_code,
            error_message: record.error_message,
        })
        .collect())
}

pub async fn status(
    pool: &SqlitePool,
    current_version: &str,
    pending: &Mutex<Option<PendingUpdate>>,
    activity: &ActivityTracker,
) -> Result<UpdateStatusDto, AppError> {
    let settings = get_settings(pool).await?;
    let pending_snapshot = {
        let guard = pending
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.as_ref().map(|pending_update| {
            let bytes = pending_update
                .bytes
                .as_ref()
                .map_or(0, |bytes| bytes.len() as u64);
            (
                AvailableUpdateDto {
                    version: pending_update.update.version.clone(),
                    notes: pending_update.update.body.clone(),
                    published_at: published_at(pending_update.update.date),
                    current_version: pending_update.update.current_version.clone(),
                },
                pending_update.bytes.is_some(),
                bytes,
            )
        })
    };

    let (available, downloaded, downloaded_bytes) = match pending_snapshot {
        Some((available, downloaded, bytes)) => (Some(available), downloaded, bytes),
        None => (persisted_available(pool).await?, false, 0),
    };

    Ok(UpdateStatusDto {
        current_version: current_version.to_string(),
        channel: settings.channel,
        auto_check: settings.auto_check,
        interval_hours: settings.interval_hours,
        check_on_startup: settings.check_on_startup,
        endpoint_base: settings.endpoint_base,
        last_checked_at: settings::get(pool, KEY_LAST_CHECKED_AT).await?,
        last_result: settings::get(pool, KEY_LAST_RESULT).await?,
        last_error: settings::get(pool, KEY_LAST_ERROR).await?,
        available,
        downloaded,
        downloaded_bytes,
        active_operations: activity
            .active_kinds()
            .into_iter()
            .map(str::to_string)
            .collect(),
        history: history(pool, 10).await?,
    })
}

async fn persisted_available(pool: &SqlitePool) -> Result<Option<AvailableUpdateDto>, AppError> {
    let Some(version) = settings::get(pool, KEY_AVAILABLE_VERSION).await? else {
        return Ok(None);
    };
    if version.trim().is_empty() {
        return Ok(None);
    }
    Ok(Some(AvailableUpdateDto {
        version,
        notes: settings::get(pool, KEY_AVAILABLE_NOTES).await?,
        published_at: settings::get(pool, KEY_AVAILABLE_PUBLISHED_AT).await?,
        current_version: String::new(),
    }))
}

fn published_at(date: Option<time::OffsetDateTime>) -> Option<String> {
    date.and_then(|value| {
        chrono::DateTime::<chrono::Utc>::from_timestamp(value.unix_timestamp(), 0)
            .map(to_storage_timestamp)
    })
}

struct UpdateRecord<'a> {
    actor: Option<&'a SessionUser>,
    channel: &'a str,
    result: &'a str,
    from_version: &'a str,
    to_version: Option<&'a str>,
    notes: Option<&'a str>,
    published_at: Option<&'a str>,
    error_code: Option<&'a str>,
    error_message: Option<&'a str>,
    correlation_id: &'a str,
}

async fn record_result(pool: &SqlitePool, record: UpdateRecord<'_>) -> Result<(), AppError> {
    let now = to_storage_timestamp(SystemClock.now_utc());
    let actor_id = record
        .actor
        .map(|actor| actor.id.as_str())
        .filter(|id| *id != "system");
    update_repo::insert(
        pool,
        &update_repo::UpdateHistoryRecord {
            id: new_id(),
            checked_at: now.clone(),
            channel: record.channel.to_string(),
            result: record.result.to_string(),
            from_version: record.from_version.to_string(),
            to_version: record.to_version.map(str::to_string),
            release_notes: record.notes.map(str::to_string),
            error_code: record.error_code.map(str::to_string),
            error_message: record.error_message.map(str::to_string),
            created_by: actor_id.map(str::to_string),
            correlation_id: Some(record.correlation_id.to_string()),
        },
    )
    .await?;

    let mut tx = pool.begin().await?;
    for (key, value) in [
        (KEY_LAST_CHECKED_AT, now.clone()),
        (KEY_LAST_RESULT, record.result.to_string()),
        (
            KEY_LAST_ERROR,
            record.error_message.unwrap_or("").to_string(),
        ),
        (
            KEY_AVAILABLE_VERSION,
            record.to_version.unwrap_or("").to_string(),
        ),
        (KEY_AVAILABLE_NOTES, record.notes.unwrap_or("").to_string()),
        (
            KEY_AVAILABLE_PUBLISHED_AT,
            record.published_at.unwrap_or("").to_string(),
        ),
    ] {
        settings::set(
            &mut tx,
            key,
            &value,
            &now,
            actor_id,
            Some(record.correlation_id),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

fn classify_error(error: &tauri_plugin_updater::Error) -> (&'static str, &'static str) {
    match error {
        tauri_plugin_updater::Error::Reqwest(error)
            if error.is_connect() || error.is_timeout() || error.is_request() =>
        {
            ("offline", "UPDATE_OFFLINE")
        }
        tauri_plugin_updater::Error::ReleaseNotFound => ("failed", "UPDATE_MANIFEST_NOT_FOUND"),
        _ => ("failed", "UPDATE_CHECK_FAILED"),
    }
}

/// Check the configured endpoint. Network problems produce an `offline` result
/// rather than an error, so the clinic can keep working.
pub async fn check_for_updates(
    app: &tauri::AppHandle,
    pool: &SqlitePool,
    pending: &Mutex<Option<PendingUpdate>>,
    activity: &ActivityTracker,
    actor: Option<&SessionUser>,
    current_version: &str,
    correlation_id: &str,
) -> Result<UpdateStatusDto, AppError> {
    let settings = get_settings(pool).await?;
    let channel = UpdateChannel::parse(&settings.channel)
        .ok_or_else(|| rule_error(UpdateRuleError::InvalidChannel))?;
    let endpoint = updates::endpoint_for(&settings.endpoint_base, channel).map_err(rule_error)?;
    let url = url::Url::parse(&endpoint)
        .map_err(|error| rule_error(UpdateRuleError::InvalidEndpoint(error.to_string())))?;

    let updater = app
        .updater_builder()
        .endpoints(vec![url])
        .map_err(|error| AppError::internal(format!("update endpoint setup failed: {error}")))?
        .pubkey(updates::UPDATE_PUBLIC_KEY_B64)
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|error| AppError::internal(format!("update client setup failed: {error}")))?;

    match updater.check().await {
        Ok(Some(update)) => {
            let published = published_at(update.date);
            let version = update.version.clone();
            let notes = update.body.clone();
            {
                let mut slot = pending
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                *slot = Some(PendingUpdate {
                    update,
                    bytes: None,
                });
            }
            record_result(
                pool,
                UpdateRecord {
                    actor,
                    channel: channel.as_str(),
                    result: "available",
                    from_version: current_version,
                    to_version: Some(&version),
                    notes: notes.as_deref(),
                    published_at: published.as_deref(),
                    error_code: None,
                    error_message: None,
                    correlation_id,
                },
            )
            .await?;
        }
        Ok(None) => {
            *pending
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
            record_result(
                pool,
                UpdateRecord {
                    actor,
                    channel: channel.as_str(),
                    result: "no_update",
                    from_version: current_version,
                    to_version: None,
                    notes: None,
                    published_at: None,
                    error_code: None,
                    error_message: None,
                    correlation_id,
                },
            )
            .await?;
        }
        Err(error) => {
            *pending
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
            let (result, code) = classify_error(&error);
            record_result(
                pool,
                UpdateRecord {
                    actor,
                    channel: channel.as_str(),
                    result,
                    from_version: current_version,
                    to_version: None,
                    notes: None,
                    published_at: None,
                    error_code: Some(code),
                    error_message: Some(&error.to_string()),
                    correlation_id,
                },
            )
            .await?;
        }
    }

    status(pool, current_version, pending, activity).await
}

/// Download the pending release and verify its signature before exposing it
/// for installation.
pub async fn download_update<F>(
    pool: &SqlitePool,
    pending: &Mutex<Option<PendingUpdate>>,
    activity: &ActivityTracker,
    actor: Option<&SessionUser>,
    current_version: &str,
    mut on_progress: F,
    correlation_id: &str,
) -> Result<UpdateStatusDto, AppError>
where
    F: FnMut(usize, Option<u64>),
{
    let update = pending
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .as_ref()
        .map(|pending_update| pending_update.update.clone())
        .ok_or_else(|| {
            AppError::new(
                "UPDATE_NOT_READY",
                "Check for updates before downloading a release.",
                false,
            )
        })?;

    let mut downloaded = 0usize;
    let bytes = update
        .download(
            |chunk, total| {
                downloaded += chunk;
                on_progress(downloaded, total);
            },
            || {},
        )
        .await
        .map_err(|error| {
            AppError::new(
                "UPDATE_DOWNLOAD_FAILED",
                "The update could not be downloaded. Check the connection and try again.",
                true,
            )
            .with_detail(error.to_string())
        })?;

    updates::verify_artifact_signature(
        &bytes,
        &update.signature,
        updates::UPDATE_PUBLIC_KEY_B64,
        &update.version,
        true,
    )
    .map_err(rule_error)?;

    {
        let mut slot = pending
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(pending_update) = slot.as_mut() {
            pending_update.bytes = Some(bytes);
        }
    }
    let channel = get_settings(pool).await?.channel;
    record_result(
        pool,
        UpdateRecord {
            actor,
            channel: &channel,
            result: "downloaded",
            from_version: current_version,
            to_version: Some(&update.version),
            notes: update.body.as_deref(),
            published_at: None,
            error_code: None,
            error_message: None,
            correlation_id,
        },
    )
    .await?;

    status(pool, current_version, pending, activity).await
}

/// Verify, back up, and install the downloaded release. On Windows a
/// successful install launches the installer and exits the app.
pub async fn install_update(
    pool: &SqlitePool,
    pending: &Mutex<Option<PendingUpdate>>,
    activity: &ActivityTracker,
    actor: &SessionUser,
    current_version: &str,
    restart_after_install: bool,
    correlation_id: &str,
) -> Result<String, AppError> {
    if !activity.is_idle() {
        return Err(AppError::new(
            "UPDATE_BUSY",
            "Finish the current clinical, billing, backup, or restore operation before installing the update.",
            false,
        ));
    }

    let backup_settings = backup::get_settings(pool).await?;
    if backup_settings.destination_dir.trim().is_empty() {
        return Err(AppError::new(
            "UPDATE_BACKUP_REQUIRED",
            "Set a local backup folder in Settings before installing an update. A verified pre-update backup is required.",
            false,
        )
        .field("destinationDir", "Choose a local backup folder first."));
    }

    let mut pending_update = pending
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take()
        .ok_or_else(|| {
            AppError::new(
                "UPDATE_NOT_READY",
                "Download the update before installing it.",
                false,
            )
        })?;

    let Some(bytes) = pending_update.bytes.take() else {
        let update = pending_update.update.clone();
        *pending
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(PendingUpdate {
            update,
            bytes: None,
        });
        return Err(AppError::new(
            "UPDATE_NOT_READY",
            "Download the update before installing it.",
            false,
        ));
    };

    updates::verify_artifact_signature(
        &bytes,
        &pending_update.update.signature,
        updates::UPDATE_PUBLIC_KEY_B64,
        &pending_update.update.version,
        true,
    )
    .map_err(rule_error)?;

    if let Err(error) = backup::create_backup(
        pool,
        actor,
        "pre_update",
        &format!("{correlation_id}-pre-update"),
        current_version,
    )
    .await
    {
        pending_update.bytes = Some(bytes);
        *pending
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(pending_update);
        return Err(error);
    }

    let channel = get_settings(pool).await?.channel;
    record_result(
        pool,
        UpdateRecord {
            actor: Some(actor),
            channel: &channel,
            result: "installing",
            from_version: current_version,
            to_version: Some(&pending_update.update.version),
            notes: pending_update.update.body.as_deref(),
            published_at: None,
            error_code: None,
            error_message: None,
            correlation_id,
        },
    )
    .await?;

    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "update.install",
            target_type: Some("update"),
            target_id: Some(&pending_update.update.version),
            outcome: "success",
            summary: "Verified pre-update backup created; signed update install started.",
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    let version = pending_update.update.version.clone();
    let update = pending_update
        .update
        .restart_after_install(restart_after_install);
    if let Err(error) = update.install(&bytes) {
        let mut slot = pending
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *slot = Some(PendingUpdate {
            update: update.restart_after_install(true),
            bytes: Some(bytes),
        });
        return Err(AppError::new(
            "UPDATE_INSTALL_FAILED",
            "The update could not be installed. The app was not changed; try again or contact support.",
            true,
        )
        .with_detail(error.to_string()));
    }

    Ok(format!(
        "Update {version} is installing. The app will restart."
    ))
}

/// Automatic check entry point used by the local scheduler. Returns the status
/// only when a check actually ran.
pub async fn auto_check_if_due(
    app: &tauri::AppHandle,
    pool: &SqlitePool,
    startup: bool,
    correlation_id: &str,
) -> Result<Option<UpdateStatusDto>, AppError> {
    let settings = get_settings(pool).await?;
    if startup && !settings.check_on_startup {
        return Ok(None);
    }
    if startup && !settings.auto_check {
        return Ok(None);
    }
    if !startup {
        if !settings.auto_check || settings.interval_hours <= 0 {
            return Ok(None);
        }
        if let Some(last) = settings::get(pool, KEY_LAST_AUTO_CHECK_AT).await? {
            if let Ok(last) = chrono::DateTime::parse_from_rfc3339(&last) {
                let due = last.with_timezone(&chrono::Utc)
                    + chrono::Duration::hours(settings.interval_hours);
                if SystemClock.now_utc() < due {
                    return Ok(None);
                }
            }
        }
    }

    let state = app.state::<crate::AppState>();
    let status = check_for_updates(
        app,
        pool,
        state.pending_update_mutex(),
        state.activity(),
        None,
        state.app_version(),
        correlation_id,
    )
    .await?;
    let now = to_storage_timestamp(SystemClock.now_utc());
    let mut tx = pool.begin().await?;
    settings::set(
        &mut tx,
        KEY_LAST_AUTO_CHECK_AT,
        &now,
        &now,
        None,
        Some(correlation_id),
    )
    .await?;
    tx.commit().await?;
    Ok(Some(status))
}

/// Helper used by tests and callers that need the embedded public key.
#[cfg(test)]
pub fn embedded_public_key() -> &'static str {
    updates::UPDATE_PUBLIC_KEY_B64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::auth::{self, CompleteSetupRequest};

    async fn pool_with_owner() -> (tempfile::TempDir, SqlitePool, SessionUser) {
        let temp = tempfile::tempdir().unwrap();
        let pool = crate::infrastructure::db::initialize(&temp.path().join("clinic.db"))
            .await
            .unwrap();
        let owner = auth::complete_setup(
            &pool,
            CompleteSetupRequest {
                clinic_name: "EagleNest Clinic".into(),
                clinic_phone: "+92 300 1234567".into(),
                clinic_address: "12 Mall Road, Lahore".into(),
                registration_text: "PMDC-12345".into(),
                owner_name: "Dr Maria Khan".into(),
                username: "owner".into(),
                password: "Clinic2026!".into(),
                password_confirm: "Clinic2026!".into(),
            },
            "cor-setup",
        )
        .await
        .unwrap();
        (temp, pool, owner)
    }

    #[tokio::test]
    async fn settings_save_normalizes_endpoint_and_validates_https() {
        let (_temp, pool, owner) = pool_with_owner().await;
        let defaults = get_settings(&pool).await.unwrap();
        assert_eq!(defaults.channel, "stable");
        assert!(defaults.auto_check);
        assert_eq!(defaults.interval_hours, 24);

        let mut insecure = defaults.clone();
        insecure.endpoint_base = "http://updates.example.com".into();
        assert_eq!(
            update_settings(&pool, &owner, insecure, "cor-u1")
                .await
                .unwrap_err()
                .code,
            "UPDATE_INSECURE_ENDPOINT"
        );

        let mut request = defaults;
        request.channel = "beta".into();
        request.auto_check = false;
        request.interval_hours = 6;
        request.endpoint_base = "https://updates.example.com/".into();
        let saved = update_settings(&pool, &owner, request, "cor-u2")
            .await
            .unwrap();
        assert_eq!(saved.channel, "beta");
        assert!(!saved.auto_check);
        assert_eq!(saved.interval_hours, 6);
        assert_eq!(saved.endpoint_base, "https://updates.example.com");

        let audit_total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM audit_log WHERE action = 'update.settings.update'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(audit_total, 1);
    }

    #[tokio::test]
    async fn offline_result_is_non_fatal_and_appears_in_status_and_history() {
        let (_temp, pool) = {
            let (temp, pool, _owner) = pool_with_owner().await;
            (temp, pool)
        };
        let pending = Mutex::new(None);
        let activity = ActivityTracker::default();

        record_result(
            &pool,
            UpdateRecord {
                actor: None,
                channel: "stable",
                result: "offline",
                from_version: "0.1.0",
                to_version: None,
                notes: None,
                published_at: None,
                error_code: Some("UPDATE_OFFLINE"),
                error_message: Some("connection refused"),
                correlation_id: "cor-offline",
            },
        )
        .await
        .unwrap();

        let status = status(&pool, "0.1.0", &pending, &activity).await.unwrap();
        assert_eq!(status.last_result.as_deref(), Some("offline"));
        assert!(status
            .last_error
            .as_deref()
            .unwrap_or_default()
            .contains("connection refused"));
        assert!(!status.downloaded);
        assert!(status.available.is_none());

        let history = history(&pool, 10).await.unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].result, "offline");
        assert_eq!(history[0].error_code.as_deref(), Some("UPDATE_OFFLINE"));
    }

    #[tokio::test]
    async fn available_result_persists_release_notes() {
        let (temp, pool, _owner) = pool_with_owner().await;
        let pending = Mutex::new(None);
        let activity = ActivityTracker::default();

        record_result(
            &pool,
            UpdateRecord {
                actor: None,
                channel: "stable",
                result: "available",
                from_version: "0.1.0",
                to_version: Some("0.2.0"),
                notes: Some("Fixes billing totals."),
                published_at: Some("2026-12-01T00:00:00.000Z"),
                error_code: None,
                error_message: None,
                correlation_id: "cor-available",
            },
        )
        .await
        .unwrap();

        let status = status(&pool, "0.1.0", &pending, &activity).await.unwrap();
        let available = status.available.expect("release should be persisted");
        assert_eq!(available.version, "0.2.0");
        assert_eq!(available.notes.as_deref(), Some("Fixes billing totals."));
        assert_eq!(
            available.published_at.as_deref(),
            Some("2026-12-01T00:00:00.000Z")
        );
        drop(temp);
    }

    #[tokio::test]
    async fn install_refuses_busy_app_and_missing_backup_folder() {
        let (_temp, pool, owner) = pool_with_owner().await;
        let pending = Mutex::new(None);
        let activity = ActivityTracker::default();

        let busy = {
            let _token = activity.begin("backup");
            install_update(
                &pool, &pending, &activity, &owner, "0.1.0", true, "cor-busy",
            )
            .await
            .unwrap_err()
        };
        assert_eq!(busy.code, "UPDATE_BUSY");

        let missing_backup = install_update(
            &pool,
            &pending,
            &activity,
            &owner,
            "0.1.0",
            true,
            "cor-no-backup",
        )
        .await
        .unwrap_err();
        assert_eq!(missing_backup.code, "UPDATE_BACKUP_REQUIRED");
        assert!(missing_backup.fields.is_some());
    }

    #[test]
    fn embedded_key_matches_the_configured_plugin_key() {
        assert_eq!(embedded_public_key(), updates::UPDATE_PUBLIC_KEY_B64);
        assert!(!embedded_public_key().trim().is_empty());
    }

    #[tokio::test]
    async fn only_owner_and_administrator_roles_may_install_updates() {
        let (_temp, pool, _owner) = pool_with_owner().await;
        let install_roles: Vec<String> = sqlx::query_scalar(
            "SELECT role_id FROM role_permissions \
             WHERE permission_code = 'updates.install' ORDER BY role_id",
        )
        .fetch_all(&pool)
        .await
        .unwrap();
        assert_eq!(install_roles, vec!["role-administrator", "role-owner"]);

        let doctor_settings: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM role_permissions \
             WHERE permission_code = 'settings.manage' AND role_id = 'role-doctor'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(doctor_settings, 0);
    }
}
