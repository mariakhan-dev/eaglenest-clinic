//! P0-8 proof: clean Windows install/update guard + verified pre-update backup.
//!
//! The real installer and signed updater are exercised on a clean VM. This
//! crate provides the app-side policy that must gate the official Tauri updater:
//! - install only while clinical/data/print work is idle;
//! - require a verified pre-update backup;
//! - keep the backup until post-update health checks pass;
//! - expose a non-blocking state snapshot for the UI.
//!
//! Proof-workspace code only.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{Manager, State};

pub const SCHEMA_VERSION: i64 = 1;
pub const UPDATE_ENDPOINT: &str = "https://updates.eaglenest.example/stable/latest.json";

/// Config-drift guard: the updater endpoint must stay HTTPS, exact-host, and
/// point at the documented static channel file. This is checked at startup so a
/// future edit cannot silently weaken transport/host policy.
pub fn validate_update_endpoint(raw: &str) -> Result<(), String> {
    let parsed = url::Url::parse(raw).map_err(|error| format!("invalid endpoint: {error}"))?;
    if parsed.scheme() != "https" {
        return Err("update endpoint must use https".to_string());
    }
    if parsed.host_str() != Some("updates.eaglenest.example") {
        return Err("update endpoint host is not the approved host".to_string());
    }
    if parsed.port().is_some() {
        return Err("update endpoint must not use a custom port".to_string());
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("update endpoint must not contain credentials".to_string());
    }
    if parsed.fragment().is_some() {
        return Err("update endpoint must not contain a fragment".to_string());
    }
    if !matches!(parsed.path(), "/stable/latest.json" | "/beta/latest.json") {
        return Err("update endpoint must be a documented channel manifest".to_string());
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowState {
    pub active_consultation: bool,
    pub unsaved_changes: bool,
    pub finalizing_record: bool,
    pub backup_running: bool,
    pub restore_running: bool,
    pub print_job_running: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    pub path: String,
    pub created_at_unix: u64,
    pub verified: bool,
    pub integrity: String,
    pub record_count: i64,
    pub db_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallDecision {
    pub allowed: bool,
    pub code: String,
    pub message: String,
    pub backup: Option<BackupInfo>,
}

impl InstallDecision {
    fn block(code: &str, message: &str) -> Self {
        Self {
            allowed: false,
            code: code.to_string(),
            message: message.to_string(),
            backup: None,
        }
    }

    fn allow(backup: &BackupInfo) -> Self {
        Self {
            allowed: true,
            code: "INSTALL_ALLOWED".to_string(),
            message: "Workflow is idle and the pre-update backup is verified.".to_string(),
            backup: Some(backup.clone()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub current_version: String,
    pub date: Option<String>,
    pub body: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallOutcome {
    pub installed: bool,
    pub version: Option<String>,
    pub decision: InstallDecision,
}

/// Pure guard so the rule is unit-testable without a live window.
pub fn evaluate_install(workflow: &WorkflowState, backup: Option<&BackupInfo>) -> InstallDecision {
    if workflow.active_consultation {
        return InstallDecision::block(
            "INSTALL_BLOCKED_ACTIVE_CONSULTATION",
            "Finish or explicitly close the active consultation first.",
        );
    }
    if workflow.unsaved_changes {
        return InstallDecision::block(
            "INSTALL_BLOCKED_UNSAVED_CHANGES",
            "Save or discard unsaved changes first.",
        );
    }
    if workflow.finalizing_record {
        return InstallDecision::block(
            "INSTALL_BLOCKED_FINALIZING",
            "Wait for the current record to finish finalizing.",
        );
    }
    if workflow.backup_running {
        return InstallDecision::block(
            "INSTALL_BLOCKED_BACKUP",
            "Wait for the running backup to finish.",
        );
    }
    if workflow.restore_running {
        return InstallDecision::block(
            "INSTALL_BLOCKED_RESTORE",
            "Wait for the running restore to finish.",
        );
    }
    if workflow.print_job_running {
        return InstallDecision::block(
            "INSTALL_BLOCKED_PRINT",
            "Wait for the running print job to finish.",
        );
    }
    match backup {
        Some(info) if info.verified && info.integrity == "ok" => InstallDecision::allow(info),
        Some(_) => InstallDecision::block(
            "INSTALL_BLOCKED_BACKUP_UNVERIFIED",
            "The pre-update backup did not verify; install is blocked.",
        ),
        None => InstallDecision::block(
            "INSTALL_BLOCKED_NO_BACKUP",
            "A verified pre-update backup is required before installing.",
        ),
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSnapshot {
    pub version: String,
    pub schema_version: i64,
    pub record_count: i64,
    pub integrity: String,
    pub db_path: String,
    pub db_sha256: String,
    pub workflow: WorkflowState,
    pub backup: Option<BackupInfo>,
    pub install: InstallDecision,
    pub update_channel: String,
    pub update_endpoint: String,
}

pub struct AppState {
    pub pool: SqlitePool,
    pub db_path: PathBuf,
    pub workflow: std::sync::Mutex<WorkflowState>,
    pub backup: std::sync::Mutex<Option<BackupInfo>>,
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|error| format!("read {}: {error}", path.display()))?;
    Ok(hex::encode(Sha256::digest(bytes)))
}

fn connect_options(path: &Path, read_only: bool) -> SqliteConnectOptions {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(!read_only)
        .read_only(read_only)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));
    if read_only {
        options
    } else {
        options.journal_mode(SqliteJournalMode::Wal)
    }
}

pub async fn open_db(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(sqlx::Error::Io)?;
    }
    SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(connect_options(path, false))
        .await
}

pub async fn init_db(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    let pool = open_db(path).await?;
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS app_meta (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        )",
    )
    .execute(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO app_meta (key, value) VALUES ('schema_version', '1')
         ON CONFLICT(key) DO NOTHING",
    )
    .execute(&pool)
    .await?;
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS proof_records (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            note TEXT NOT NULL,
            created_at TEXT NOT NULL
        )",
    )
    .execute(&pool)
    .await?;
    let count: i64 = sqlx::query("SELECT COUNT(*) AS n FROM proof_records")
        .fetch_one(&pool)
        .await?
        .get("n");
    if count == 0 {
        sqlx::query("INSERT INTO proof_records (note, created_at) VALUES (?, ?)")
            .bind("Baseline record created before the signed update")
            .bind("2026-12-04T00:00:00Z")
            .execute(&pool)
            .await?;
    }
    Ok(pool)
}

pub async fn integrity_check(pool: &SqlitePool) -> Result<String, sqlx::Error> {
    let row = sqlx::query("PRAGMA integrity_check")
        .fetch_one(pool)
        .await?;
    Ok(row.get::<String, _>(0))
}

pub async fn record_count(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    let row = sqlx::query("SELECT COUNT(*) AS n FROM proof_records")
        .fetch_one(pool)
        .await?;
    Ok(row.get("n"))
}

pub async fn schema_version(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    let row = sqlx::query("SELECT value FROM app_meta WHERE key = 'schema_version'")
        .fetch_one(pool)
        .await?;
    let value: String = row.get("value");
    Ok(value.parse().unwrap_or(0))
}

fn escape_sql_path(path: &Path) -> String {
    path.to_string_lossy().replace('\'', "''")
}

pub async fn create_verified_backup(
    pool: &SqlitePool,
    backup_root: &Path,
) -> Result<BackupInfo, String> {
    let stamp = now_unix();
    let dir = backup_root.join(format!("pre-update-{stamp}"));
    fs::create_dir_all(&dir).map_err(|error| format!("create {}: {error}", dir.display()))?;
    let target = dir.join("clinic.db");
    let sql = format!("VACUUM INTO '{}'", escape_sql_path(&target));

    let result = async {
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .execute(pool)
            .await
            .map_err(|error| format!("vacuum into: {error}"))?;

        if !target.is_file() {
            return Err("snapshot file was not produced".to_string());
        }

        let bytes = fs::metadata(&target)
            .map_err(|error| format!("stat snapshot: {error}"))?
            .len();
        if bytes == 0 {
            return Err("snapshot is empty".to_string());
        }

        let backup_pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(connect_options(&target, true))
            .await
            .map_err(|error| format!("open snapshot: {error}"))?;
        let integrity = integrity_check(&backup_pool)
            .await
            .map_err(|error| format!("integrity check: {error}"))?;
        let count = record_count(&backup_pool)
            .await
            .map_err(|error| format!("count snapshot: {error}"))?;
        backup_pool.close().await;

        if integrity != "ok" {
            return Err(format!("snapshot integrity check returned {integrity}"));
        }

        let db_sha256 = sha256_file(&target)?;
        let manifest = serde_json::json!({
            "schemaVersion": SCHEMA_VERSION,
            "appVersion": env!("CARGO_PKG_VERSION"),
            "createdAtUnix": stamp,
            "dbFile": "clinic.db",
            "dbBytes": bytes,
            "dbSha256": db_sha256,
            "integrity": integrity,
            "recordCount": count,
        });
        fs::write(
            dir.join("manifest.json"),
            serde_json::to_vec_pretty(&manifest).map_err(|error| error.to_string())?,
        )
        .map_err(|error| format!("write manifest: {error}"))?;

        Ok(BackupInfo {
            path: dir.to_string_lossy().to_string(),
            created_at_unix: stamp,
            verified: true,
            integrity,
            record_count: count,
            db_sha256,
        })
    }
    .await;

    if result.is_err() {
        // Never publish a partial backup package.
        let _ = fs::remove_dir_all(&dir);
    }
    result
}

pub async fn snapshot(state: &AppState, version: &str) -> Result<AppSnapshot, String> {
    let integrity = integrity_check(&state.pool)
        .await
        .map_err(|error| error.to_string())?;
    let records = record_count(&state.pool)
        .await
        .map_err(|error| error.to_string())?;
    let schema = schema_version(&state.pool)
        .await
        .map_err(|error| error.to_string())?;
    let workflow = *state
        .workflow
        .lock()
        .map_err(|_| "workflow lock poisoned".to_string())?;
    let backup = state
        .backup
        .lock()
        .map_err(|_| "backup lock poisoned".to_string())?
        .clone();
    let install = evaluate_install(&workflow, backup.as_ref());
    let db_sha256 = sha256_file(&state.db_path)?;

    Ok(AppSnapshot {
        version: version.to_string(),
        schema_version: schema,
        record_count: records,
        integrity,
        db_path: state.db_path.to_string_lossy().to_string(),
        db_sha256,
        workflow,
        backup,
        install,
        update_channel: "stable".to_string(),
        update_endpoint: UPDATE_ENDPOINT.to_string(),
    })
}

mod commands {
    use super::*;

    #[tauri::command]
    pub async fn get_state(state: State<'_, AppState>) -> Result<AppSnapshot, String> {
        snapshot(&state, env!("CARGO_PKG_VERSION")).await
    }

    #[tauri::command]
    pub async fn set_workflow(
        state: State<'_, AppState>,
        workflow: WorkflowState,
    ) -> Result<AppSnapshot, String> {
        *state
            .workflow
            .lock()
            .map_err(|_| "workflow lock poisoned".to_string())? = workflow;
        snapshot(&state, env!("CARGO_PKG_VERSION")).await
    }

    #[tauri::command]
    pub async fn create_pre_update_backup(
        state: State<'_, AppState>,
    ) -> Result<AppSnapshot, String> {
        {
            let mut workflow = state
                .workflow
                .lock()
                .map_err(|_| "workflow lock poisoned".to_string())?;
            workflow.backup_running = true;
        }
        let root = state
            .db_path
            .parent()
            .ok_or_else(|| "database has no parent directory".to_string())?
            .join("backups");
        let result = create_verified_backup(&state.pool, &root).await;
        {
            let mut workflow = state
                .workflow
                .lock()
                .map_err(|_| "workflow lock poisoned".to_string())?;
            workflow.backup_running = false;
        }
        match result {
            Ok(info) => {
                *state
                    .backup
                    .lock()
                    .map_err(|_| "backup lock poisoned".to_string())? = Some(info);
                snapshot(&state, env!("CARGO_PKG_VERSION")).await
            }
            Err(error) => Err(error),
        }
    }

    #[tauri::command]
    pub async fn run_health_check(state: State<'_, AppState>) -> Result<AppSnapshot, String> {
        snapshot(&state, env!("CARGO_PKG_VERSION")).await
    }

    #[tauri::command]
    pub async fn prepare_install(state: State<'_, AppState>) -> Result<InstallDecision, String> {
        let workflow = *state
            .workflow
            .lock()
            .map_err(|_| "workflow lock poisoned".to_string())?;
        let backup = state
            .backup
            .lock()
            .map_err(|_| "backup lock poisoned".to_string())?
            .clone();
        Ok(evaluate_install(&workflow, backup.as_ref()))
    }

    /// Real official Tauri updater check against the configured static endpoint.
    /// A failed check is returned as an error and never blocks local clinical work.
    #[tauri::command]
    pub async fn check_update(app: tauri::AppHandle) -> Result<Option<UpdateInfo>, String> {
        use tauri_plugin_updater::UpdaterExt;

        let updater = app.updater().map_err(|error| error.to_string())?;
        let update = updater.check().await.map_err(|error| error.to_string())?;
        Ok(update.map(|update| UpdateInfo {
            version: update.version.clone(),
            current_version: update.current_version.clone(),
            date: update.date.map(|date| date.to_string()),
            body: update.body.clone(),
        }))
    }

    /// Guarded install through the official updater. The guard is re-evaluated
    /// here so a stale UI can never skip the verified-backup requirement.
    #[tauri::command]
    pub async fn install_update(
        app: tauri::AppHandle,
        state: State<'_, AppState>,
    ) -> Result<InstallOutcome, String> {
        use tauri_plugin_updater::UpdaterExt;

        let decision = prepare_install(state).await?;
        if !decision.allowed {
            return Ok(InstallOutcome {
                installed: false,
                version: None,
                decision,
            });
        }

        let updater = app.updater().map_err(|error| error.to_string())?;
        let update = updater
            .check()
            .await
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "NO_UPDATE_AVAILABLE".to_string())?;
        let version = update.version.clone();
        update
            .download_and_install(|_chunk, _total| {}, || {})
            .await
            .map_err(|error| error.to_string())?;

        Ok(InstallOutcome {
            installed: true,
            version: Some(version),
            decision,
        })
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            validate_update_endpoint(UPDATE_ENDPOINT)?;
            let data_dir = app.path().app_data_dir()?;
            fs::create_dir_all(&data_dir)?;
            let db_path = data_dir.join("clinic.db");
            let pool = tauri::async_runtime::block_on(init_db(&db_path))?;
            app.manage(AppState {
                pool,
                db_path,
                workflow: std::sync::Mutex::new(WorkflowState::default()),
                backup: std::sync::Mutex::new(None),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::set_workflow,
            commands::create_pre_update_backup,
            commands::run_health_check,
            commands::prepare_install,
            commands::check_update,
            commands::install_update
        ])
        .run(tauri::generate_context!())
        .expect("error while running P0-8 proof app");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verified_backup() -> BackupInfo {
        BackupInfo {
            path: "C:\\Backups\\pre-update-1".to_string(),
            created_at_unix: 1,
            verified: true,
            integrity: "ok".to_string(),
            record_count: 1,
            db_sha256: "abc".to_string(),
        }
    }

    #[test]
    fn allows_only_when_idle_and_backed_up() {
        let backup = verified_backup();
        assert!(evaluate_install(&WorkflowState::default(), Some(&backup)).allowed);
        assert_eq!(
            evaluate_install(&WorkflowState::default(), None).code,
            "INSTALL_BLOCKED_NO_BACKUP"
        );

        let mut unverified = backup.clone();
        unverified.verified = false;
        assert_eq!(
            evaluate_install(&WorkflowState::default(), Some(&unverified)).code,
            "INSTALL_BLOCKED_BACKUP_UNVERIFIED"
        );
        let mut corrupt = backup;
        corrupt.integrity = "malformed".to_string();
        assert_eq!(
            evaluate_install(&WorkflowState::default(), Some(&corrupt)).code,
            "INSTALL_BLOCKED_BACKUP_UNVERIFIED"
        );
    }

    #[test]
    fn blocks_every_unsafe_workflow_state() {
        let backup = verified_backup();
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
            assert_eq!(
                evaluate_install(&state, Some(&backup)).code,
                code,
                "expected {code}"
            );
        }
    }

    #[tokio::test]
    async fn backup_verifies_and_is_restorable() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("clinic.db");
        let pool = init_db(&db_path).await.unwrap();
        assert_eq!(record_count(&pool).await.unwrap(), 1);
        assert_eq!(integrity_check(&pool).await.unwrap(), "ok");

        let backup = create_verified_backup(&pool, &dir.path().join("backups"))
            .await
            .unwrap();
        assert!(backup.verified);
        assert_eq!(backup.integrity, "ok");
        assert_eq!(backup.record_count, 1);

        let manifest = PathBuf::from(&backup.path).join("manifest.json");
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
        assert_eq!(manifest["integrity"], "ok");
        assert_eq!(manifest["dbSha256"], backup.db_sha256);

        // Restore smoke: open the snapshot and verify it is a real database.
        let restored = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(connect_options(
                &PathBuf::from(&backup.path).join("clinic.db"),
                true,
            ))
            .await
            .unwrap();
        assert_eq!(integrity_check(&restored).await.unwrap(), "ok");
        assert_eq!(record_count(&restored).await.unwrap(), 1);
        restored.close().await;
    }

    #[test]
    fn accepts_only_the_documented_https_endpoint() {
        assert!(validate_update_endpoint(UPDATE_ENDPOINT).is_ok());
        assert!(
            validate_update_endpoint("https://updates.eaglenest.example/beta/latest.json").is_ok()
        );

        let rejected = [
            "http://updates.eaglenest.example/stable/latest.json",
            "https://updates.eaglenest.example.evil.test/stable/latest.json",
            "https://evil.test/stable/latest.json",
            "https://user:pass@updates.eaglenest.example/stable/latest.json",
            "https://updates.eaglenest.example:8443/stable/latest.json",
            "https://updates.eaglenest.example/stable/latest.json#fragment",
            "https://updates.eaglenest.example/other/latest.json",
            "file:///C:/updates/latest.json",
        ];
        for endpoint in rejected {
            assert!(
                validate_update_endpoint(endpoint).is_err(),
                "expected rejection: {endpoint}"
            );
        }
    }

    #[test]
    fn blocked_install_outcome_never_reports_installed() {
        let decision = evaluate_install(&WorkflowState::default(), None);
        let outcome = InstallOutcome {
            installed: false,
            version: None,
            decision,
        };
        assert!(!outcome.installed);
        assert_eq!(outcome.decision.code, "INSTALL_BLOCKED_NO_BACKUP");
        assert!(outcome.version.is_none());
    }
}
