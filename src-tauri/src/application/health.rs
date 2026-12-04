use crate::infrastructure::db::HealthFacts;
use serde::Serialize;

pub const DTO_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseHealth {
    pub ready: bool,
    pub schema: i64,
    pub migrations_applied: i64,
    pub integrity: String,
    pub journal_mode: String,
    pub foreign_keys: bool,
    pub busy_timeout_ms: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HealthSnapshot {
    pub schema_version: u32,
    pub correlation_id: String,
    pub session_id: String,
    pub status: String,
    pub app_version: String,
    pub started_at: String,
    pub target_os: String,
    pub database: DatabaseHealth,
}

pub fn snapshot(
    facts: HealthFacts,
    app_version: &str,
    started_at: &str,
    session_id: &str,
    correlation_id: String,
) -> HealthSnapshot {
    let healthy = facts.integrity.eq_ignore_ascii_case("ok");

    HealthSnapshot {
        schema_version: DTO_SCHEMA_VERSION,
        correlation_id,
        session_id: session_id.to_string(),
        status: if healthy { "ok" } else { "degraded" }.to_string(),
        app_version: app_version.to_string(),
        started_at: started_at.to_string(),
        target_os: std::env::consts::OS.to_string(),
        database: DatabaseHealth {
            ready: true,
            schema: facts.schema,
            migrations_applied: facts.migrations_applied,
            integrity: facts.integrity,
            journal_mode: facts.journal_mode,
            foreign_keys: facts.foreign_keys,
            busy_timeout_ms: facts.busy_timeout_ms,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(integrity: &str) -> HealthFacts {
        HealthFacts {
            schema: 1,
            migrations_applied: 1,
            integrity: integrity.to_string(),
            journal_mode: "wal".to_string(),
            foreign_keys: true,
            busy_timeout_ms: 5000,
        }
    }

    #[test]
    fn healthy_integrity_reports_ok() {
        let value = snapshot(
            facts("ok"),
            "0.1.0",
            "2026-12-04T00:00:00.000Z",
            "session-1",
            "cor-1".into(),
        );
        assert_eq!(value.status, "ok");
        assert_eq!(value.session_id, "session-1");
        assert_eq!(value.schema_version, DTO_SCHEMA_VERSION);
        assert_eq!(value.database.schema, 1);
    }

    #[test]
    fn non_ok_integrity_degrades_safely() {
        let value = snapshot(
            facts("database disk image is malformed"),
            "0.1.0",
            "2026-12-04T00:00:00.000Z",
            "session-2",
            "cor-2".into(),
        );
        assert_eq!(value.status, "degraded");
    }
}
