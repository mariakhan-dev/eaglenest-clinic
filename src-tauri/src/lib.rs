//! EagleNest Clinic application entry point.
//!
//! Layering: `commands` (Tauri boundary) -> `application` (use cases / DTOs) ->
//! `domain` (pure rules) -> `repositories` (SQL adapters) -> `infrastructure`
//! (SQLite, logging). Commands never expose paths, SQL, or raw internal errors.

mod application;
mod commands;
mod domain;
mod infrastructure;
mod repositories;
mod security;

#[cfg(test)]
mod perf_tests;

use application::auth::SessionState;
use application::updates::PendingUpdate;
use domain::clock::{to_storage_timestamp, Clock, SystemClock};
use domain::ids::{new_correlation_id, new_id};
use infrastructure::activity::ActivityTracker;
use infrastructure::db::{self, DbError};
use infrastructure::logging::Logger;
use sqlx::SqlitePool;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use tauri::Manager;

pub struct AppState {
    pool: Option<SqlitePool>,
    db_error: Option<String>,
    session: Mutex<Option<SessionState>>,
    session_id: String,
    started_at: String,
    app_version: String,
    identifier: String,
    logger: Logger,
    log_dir: PathBuf,
    activity: ActivityTracker,
    pending_update: Mutex<Option<PendingUpdate>>,
}

impl AppState {
    #[allow(clippy::too_many_arguments)]
    fn new(
        pool: Option<SqlitePool>,
        db_error: Option<String>,
        session: Mutex<Option<SessionState>>,
        session_id: String,
        started_at: String,
        app_version: String,
        identifier: String,
        logger: Logger,
        log_dir: PathBuf,
    ) -> Self {
        Self {
            pool,
            db_error,
            session,
            session_id,
            started_at,
            app_version,
            identifier,
            logger,
            log_dir,
            activity: ActivityTracker::default(),
            pending_update: Mutex::new(None),
        }
    }

    #[cfg(test)]
    pub fn new_for_tests(session: Mutex<Option<SessionState>>, logger: Logger) -> Self {
        Self {
            pool: None,
            db_error: None,
            session,
            session_id: "session-test".to_string(),
            started_at: "2026-01-01T00:00:00.000Z".to_string(),
            app_version: "0.1.0".to_string(),
            identifier: "com.eaglenest.clinic".to_string(),
            logger,
            log_dir: std::env::temp_dir(),
            activity: ActivityTracker::default(),
            pending_update: Mutex::new(None),
        }
    }

    pub fn pool(&self) -> Option<&SqlitePool> {
        self.pool.as_ref()
    }

    pub fn session(&self) -> MutexGuard<'_, Option<SessionState>> {
        self.session
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Activity tokens for long-running integrity operations. The updater
    /// refuses to install while any are held.
    pub fn activity(&self) -> &ActivityTracker {
        &self.activity
    }

    pub fn pending_update_mutex(&self) -> &Mutex<Option<PendingUpdate>> {
        &self.pending_update
    }

    pub fn db_problem_detail(&self) -> &str {
        self.db_error
            .as_deref()
            .unwrap_or("database not initialized")
    }

    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    pub fn started_at(&self) -> &str {
        &self.started_at
    }

    pub fn app_version(&self) -> &str {
        &self.app_version
    }

    pub fn identifier(&self) -> &str {
        &self.identifier
    }

    pub fn logger(&self) -> &Logger {
        &self.logger
    }

    pub fn log_dir(&self) -> &Path {
        &self.log_dir
    }
}

fn open_database(path: &Path) -> Result<SqlitePool, DbError> {
    tauri::async_runtime::block_on(db::initialize(path))
}

/// Resolve the live database path.
///
/// Debug builds honour `EAGLENEST_DB_PATH` only so the evidence harness can
/// force a blocked location and verify the safe-error screen. Release builds
/// compile the override out and always use the per-user app data directory.
fn database_path(app: &tauri::App) -> Result<PathBuf, String> {
    #[cfg(debug_assertions)]
    if let Some(override_path) = std::env::var_os("EAGLENEST_DB_PATH") {
        return Ok(PathBuf::from(override_path));
    }

    app.path()
        .app_data_dir()
        .map(|dir| dir.join("clinic.db"))
        .map_err(|error| error.to_string())
}

fn log_directory(app: &tauri::App) -> PathBuf {
    match app.path().app_log_dir() {
        Ok(dir) => dir,
        Err(error) => {
            eprintln!("EagleNest log directory unavailable: {error}");
            std::env::temp_dir()
        }
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_updater::Builder::new()
                .pubkey(crate::domain::updates::UPDATE_PUBLIC_KEY_B64)
                .build(),
        )
        .setup(|app| {
            let log_dir = log_directory(app);
            let logger = match Logger::new(log_dir.clone()) {
                Ok(logger) => logger,
                Err(error) => {
                    eprintln!("EagleNest file logging unavailable: {error}");
                    Logger::disabled()
                }
            };

            let session_id = new_id();
            let started_at = to_storage_timestamp(SystemClock.now_utc());
            let app_version = app.package_info().version.to_string();
            let identifier = app.config().identifier.clone();

            let (pool, db_error) = match database_path(app) {
                Ok(path) => {
                    // Apply a previously staged, verified restore before opening DB.
                    crate::application::backup::apply_pending_restore_if_any(&path, &logger);
                    match open_database(&path) {
                        Ok(pool) => (Some(pool), None),
                        Err(error) => {
                            logger.error("database_init_failed", None, &format!("{error}"));
                            (None, Some(format!("{error}")))
                        }
                    }
                }
                Err(error) => {
                    logger.error("app_data_dir_failed", None, &error);
                    (None, Some(error))
                }
            };

            logger.info(
                "app_started",
                None,
                &format!(
                    "session={session_id} version={app_version} database_ready={}",
                    pool.is_some()
                ),
            );

            let scheduler_logger = logger.clone();
            let update_logger = logger.clone();
            let state = AppState::new(
                pool,
                db_error,
                Mutex::new(None),
                session_id,
                started_at,
                app_version,
                identifier,
                logger,
                log_dir,
            );
            let scheduler_pool = state.pool().cloned();
            let scheduler_version = state.app_version().to_string();
            app.manage(state);

            if let Some(pool) = scheduler_pool.clone() {
                std::thread::spawn(move || loop {
                    std::thread::sleep(std::time::Duration::from_secs(60));
                    let pool = pool.clone();
                    let version = scheduler_version.clone();
                    let logger = scheduler_logger.clone();
                    tauri::async_runtime::block_on(async move {
                        match crate::application::backup::maybe_run_scheduled_backup(
                            &pool, &version,
                        )
                        .await
                        {
                            Ok(Some(_)) => logger.info(
                                "backup_scheduled_created",
                                None,
                                "scheduled backup created",
                            ),
                            Ok(None) => {}
                            Err(e) => {
                                logger.warn("backup_scheduled_failed", None, &format!("{e:?}"))
                            }
                        }
                    });
                });
            }

            // Automatic update checks: never block startup and never surface a
            // fatal error. Offline or failed checks only update the local
            // status/history.
            let update_app = app.handle().clone();
            if let Some(pool) = scheduler_pool {
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(20));
                    let mut startup = true;
                    loop {
                        let correlation_id = new_correlation_id();
                        match tauri::async_runtime::block_on(
                            crate::application::updates::auto_check_if_due(
                                &update_app,
                                &pool,
                                startup,
                                &correlation_id,
                            ),
                        ) {
                            Ok(Some(status)) => update_logger.info(
                                "update_auto_check",
                                Some(&correlation_id),
                                &format!(
                                    "result={} available={}",
                                    status.last_result.as_deref().unwrap_or("none"),
                                    status.available.is_some()
                                ),
                            ),
                            Ok(None) => {}
                            Err(error) => update_logger.warn(
                                "update_auto_check_failed",
                                Some(&correlation_id),
                                &format!("{error:?}"),
                            ),
                        }
                        startup = false;
                        std::thread::sleep(std::time::Duration::from_secs(3600));
                    }
                });
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<AppState>();
                let Some(pool) = state.pool().cloned() else {
                    return;
                };
                let actor = {
                    let guard = state.session();
                    guard.as_ref().and_then(|s| {
                        if s.user.permissions.iter().any(|p| p == "settings.manage") {
                            Some(s.user.clone())
                        } else {
                            None
                        }
                    })
                };
                let Some(actor) = actor else {
                    return;
                };
                // Always decide asynchronously; prevent close only when we will actually back up.
                let app_handle = window.app_handle().clone();
                let app_version = state.app_version().to_string();
                // Peek setting synchronously via blocking task is avoided; use prevent_close then decide.
                // But to keep UX simple: prevent close, then either backup+exit or exit.
                api.prevent_close();
                tauri::async_runtime::spawn(async move {
                    let should_backup = match crate::application::backup::get_settings(&pool).await
                    {
                        Ok(s) => s.auto_on_close && !s.destination_dir.trim().is_empty(),
                        Err(_) => false,
                    };
                    if should_backup {
                        let _ = crate::application::backup::create_backup(
                            &pool,
                            &actor,
                            "on_close",
                            "close-backup",
                            &app_version,
                        )
                        .await;
                    }
                    app_handle.exit(0);
                });
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::system::app_health,
            commands::system::app_info,
            commands::system::diagnostics_info,
            commands::system::exit_app,
            commands::auth::setup_status,
            commands::auth::complete_setup,
            commands::auth::login,
            commands::auth::logout,
            commands::auth::lock_session,
            commands::auth::unlock_session,
            commands::auth::session_status,
            commands::auth::change_password,
            commands::users::list_users,
            commands::users::list_roles,
            commands::users::create_user,
            commands::users::set_user_active,
            commands::users::reset_user_password,
            commands::audit::list_audit,
            commands::settings::get_clinic_profile,
            commands::settings::update_clinic_profile,
            commands::settings::get_security_settings,
            commands::settings::update_security_settings,
            commands::settings::get_prescription_settings,
            commands::settings::update_prescription_settings,
            commands::settings::get_print_settings,
            commands::settings::update_print_settings,
            commands::backup::get_backup_settings,
            commands::backup::update_backup_settings,
            commands::backup::list_backups,
            commands::backup::create_backup,
            commands::backup::verify_backup,
            commands::backup::restore_backup,
            commands::backup::create_support_bundle,
            commands::license::get_license_status,
            commands::license::import_license,
            commands::updates::get_update_settings,
            commands::updates::update_update_settings,
            commands::updates::get_update_status,
            commands::updates::check_for_updates,
            commands::updates::download_update,
            commands::updates::install_update,
            commands::updates::list_update_history,
            commands::dashboard::dashboard_summary,
            commands::reports::get_reports_summary,
            commands::reports::list_report_rows,
            commands::reports::export_report_csv,
            commands::patients::list_patients,
            commands::patients::get_patient,
            commands::patients::create_patient,
            commands::patients::add_patient_alert,
            commands::patients::update_patient,
            commands::patients::set_patient_archived,
            commands::appointments::list_appointment_staff,
            commands::appointments::list_appointments,
            commands::appointments::list_appointments_range,
            commands::appointments::get_queue,
            commands::appointments::create_appointment,
            commands::appointments::create_walk_in,
            commands::appointments::check_in_appointment,
            commands::appointments::set_appointment_status,
            commands::appointments::reschedule_appointment,
            commands::followups::list_follow_ups,
            commands::followups::create_follow_up,
            commands::followups::set_follow_up_status,
            commands::followups::list_closures,
            commands::followups::add_closure,
            commands::followups::delete_closure,
            commands::followups::list_leave,
            commands::followups::add_leave,
            commands::followups::delete_leave,
            commands::followups::list_reminders,
            commands::followups::set_reminder_status,
            commands::encounters::list_encounters,
            commands::encounters::get_encounter,
            commands::encounters::list_encounter_snapshots,
            commands::encounters::save_encounter_draft,
            commands::encounters::finalize_encounter,
            commands::encounters::amend_encounter,
            commands::prescriptions::list_medicines,
            commands::prescriptions::upsert_medicine,
            commands::prescriptions::list_prescriptions,
            commands::prescriptions::get_prescription,
            commands::prescriptions::save_prescription_draft,
            commands::prescriptions::finalize_prescription,
            commands::prescriptions::amend_prescription,
            commands::prescriptions::list_prescription_snapshots,
            commands::prescriptions::get_prescription_print,
            commands::investigations::list_investigation_catalog,
            commands::investigations::upsert_investigation_catalog,
            commands::investigations::list_investigation_orders,
            commands::investigations::create_investigation_order,
            commands::investigations::add_investigation_result,
            commands::investigations::review_investigation_order,
            commands::investigations::list_document_templates,
            commands::investigations::upsert_document_template,
            commands::investigations::list_clinical_documents,
            commands::investigations::create_clinical_document,
            commands::investigations::finalize_clinical_document,
            commands::investigations::amend_clinical_document,
            commands::investigations::list_referrals,
            commands::investigations::create_referral,
            commands::investigations::update_referral_status,
            commands::billing::list_services,
            commands::billing::upsert_service,
            commands::billing::list_invoices,
            commands::billing::save_invoice_draft,
            commands::billing::post_invoice,
            commands::billing::void_invoice_draft,
            commands::billing::list_payments,
            commands::billing::receive_payment,
            commands::billing::get_patient_balance,
            commands::expenses::list_expense_categories,
            commands::expenses::upsert_expense_category,
            commands::expenses::list_expenses,
            commands::expenses::create_expense,
            commands::expenses::void_expense,
            commands::expenses::open_cash_session,
            commands::expenses::get_cash_summary,
            commands::expenses::close_cash_session,
            commands::whatsapp::list_whatsapp_templates,
            commands::whatsapp::upsert_whatsapp_template,
            commands::whatsapp::list_reminders_v2,
            commands::whatsapp::prepare_reminder_message,
            commands::whatsapp::mark_communication,
            commands::whatsapp::list_communication_log,
            commands::whatsapp_open::open_whatsapp_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running EagleNest Clinic");
}
