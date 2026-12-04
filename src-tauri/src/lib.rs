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

use domain::clock::{to_storage_timestamp, Clock, SystemClock};
use domain::ids::new_id;
use infrastructure::db::{self, DbError};
use infrastructure::logging::Logger;
use sqlx::SqlitePool;
use std::path::{Path, PathBuf};
use tauri::Manager;

pub struct AppState {
    pool: Option<SqlitePool>,
    db_error: Option<String>,
    session_id: String,
    started_at: String,
    app_version: String,
    identifier: String,
    logger: Logger,
}

impl AppState {
    fn new(
        pool: Option<SqlitePool>,
        db_error: Option<String>,
        session_id: String,
        started_at: String,
        app_version: String,
        identifier: String,
        logger: Logger,
    ) -> Self {
        Self {
            pool,
            db_error,
            session_id,
            started_at,
            app_version,
            identifier,
            logger,
        }
    }

    pub fn pool(&self) -> Option<&SqlitePool> {
        self.pool.as_ref()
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
        .setup(|app| {
            let logger = match Logger::new(log_directory(app)) {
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
                Ok(path) => match open_database(&path) {
                    Ok(pool) => (Some(pool), None),
                    Err(error) => {
                        logger.error("database_init_failed", None, &format!("{error}"));
                        (None, Some(format!("{error}")))
                    }
                },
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

            app.manage(AppState::new(
                pool,
                db_error,
                session_id,
                started_at,
                app_version,
                identifier,
                logger,
            ));

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::system::app_health,
            commands::system::app_info
        ])
        .run(tauri::generate_context!())
        .expect("error while running EagleNest Clinic");
}
