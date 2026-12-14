//! High-volume performance harness for Phase 15 hardening.
//!
//! This test is ignored by default because seeding the reference volume takes
//! time and disk. Run it on a quiet machine and record the printed numbers:
//!
//! ```text
//! EAGLENEST_PERF_SCALE=1 cargo test --all-targets -- --ignored --nocapture performance
//! ```
//!
//! Scale 1 seeds the reference volume from `docs/34`: 50,000 patients,
//! 250,000 appointments, 200,000 invoices, 500,000 payments and 100,000
//! reminders over five years. Budgets come from the same document; p50/p95 are
//! printed so any exception can be recorded in `docs/phase-15-hardening.md`.

use crate::application::auth::{self, CompleteSetupRequest};
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::infrastructure::db;
use crate::repositories::{
    appointments, audit, billing, expenses as expense_repo, patients, reports, whatsapp,
};
use chrono::{Duration as ChronoDuration, NaiveDate, Utc};
use sqlx::SqlitePool;
use std::time::Instant;

fn scaled(full_volume: i64) -> i64 {
    let scale = std::env::var("EAGLENEST_PERF_SCALE")
        .ok()
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|value| *value > 0.0)
        .unwrap_or(1.0);
    ((full_volume as f64) * scale).round().max(1.0) as i64
}

fn date_text(date: NaiveDate) -> String {
    format!("{}T09:00:00.000Z", date.format("%Y-%m-%d"))
}

async fn seed_database(pool: &SqlitePool, owner_id: &str) -> (i64, String, String) {
    let now = to_storage_timestamp(SystemClock.now_utc());
    let today = Utc::now().date_naive();
    let first_day = today - ChronoDuration::days(5 * 365);
    let patient_count = scaled(50_000);
    let appointment_count = scaled(250_000);
    let invoice_count = scaled(200_000);
    let payment_count = scaled(500_000);
    let reminder_count = scaled(100_000);
    let follow_up_count = scaled(20_000);
    let audit_count = scaled(100_000);
    let comm_count = scaled(50_000);

    let mut tx = pool.begin().await.unwrap();
    for i in 0..patient_count {
        sqlx::query(
            "INSERT INTO patients
                (id, patient_number, full_name, phone, gender, date_of_birth, notes,
                 is_archived, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, '', 0, ?, ?)",
        )
        .bind(format!("perf-pat-{i:07}"))
        .bind(format!("P-{i:06}"))
        .bind(format!("Perf Patient {i}"))
        .bind(format!("0300{:07}", i % 10_000_000))
        .bind(if i % 2 == 0 { "female" } else { "male" })
        .bind("1990-01-01")
        .bind(&now)
        .bind(&now)
        .execute(&mut *tx)
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();

    let mut tx = pool.begin().await.unwrap();
    for i in 0..appointment_count {
        let patient = i % patient_count;
        let (service_date, status, token) = if i % 1_000 == 0 {
            (today, "waiting", Some((i / 1_000) % 200 + 1))
        } else if i % 3 == 0 {
            (today - ChronoDuration::days(i % 1_825), "completed", None)
        } else {
            (today - ChronoDuration::days(i % 1_825), "booked", None)
        };
        sqlx::query(
            "INSERT INTO appointments
                (id, patient_id, doctor_id, service_date, start_time, status,
                 token_number, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(format!("perf-appt-{i:08}"))
        .bind(format!("perf-pat-{patient:07}"))
        .bind(owner_id)
        .bind(service_date.format("%Y-%m-%d").to_string())
        .bind(format!("{:02}:{:02}", 9 + (i % 8), (i % 4) * 15))
        .bind(status)
        .bind(token)
        .bind(&now)
        .bind(&now)
        .execute(&mut *tx)
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();

    let mut tx = pool.begin().await.unwrap();
    for i in 0..invoice_count {
        let patient = i % patient_count;
        let posted = first_day + ChronoDuration::days(i % 1_825);
        sqlx::query(
            "INSERT INTO invoices
                (id, invoice_no, patient_id, status, subtotal_minor, total_minor,
                 paid_minor, due_minor, posted_at, created_at, updated_at)
             VALUES (?, ?, ?, 'posted', 50000, 50000, ?, ?, ?, ?, ?)",
        )
        .bind(format!("perf-inv-{i:08}"))
        .bind(format!("INV-PERF-{i:08}"))
        .bind(format!("perf-pat-{patient:07}"))
        .bind(if i % 2 == 0 { 0 } else { 25_000 })
        .bind(if i % 2 == 0 { 50_000 } else { 25_000 })
        .bind(date_text(posted))
        .bind(date_text(posted))
        .bind(date_text(posted))
        .execute(&mut *tx)
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();

    let mut tx = pool.begin().await.unwrap();
    for i in 0..payment_count {
        let patient = i % patient_count;
        let received = first_day + ChronoDuration::days(i % 1_825);
        sqlx::query(
            "INSERT INTO payments
                (id, receipt_no, patient_id, amount_minor, method, received_at, status)
             VALUES (?, ?, ?, 1000, 'cash', ?, 'posted')",
        )
        .bind(format!("perf-pay-{i:08}"))
        .bind(format!("RCPT-PERF-{i:08}"))
        .bind(format!("perf-pat-{patient:07}"))
        .bind(date_text(received))
        .execute(&mut *tx)
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();

    sqlx::query(
        "INSERT OR IGNORE INTO expense_categories (id, name, is_active, created_at, updated_at)
         VALUES ('perf-cat', 'Perf category', 1, ?, ?)",
    )
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
    let mut tx = pool.begin().await.unwrap();
    for i in 0..follow_up_count {
        let patient = i % patient_count;
        let due = today - ChronoDuration::days(i % 365);
        sqlx::query(
            "INSERT INTO follow_ups
                (id, patient_id, doctor_id, due_date, status, created_at, updated_at)
             VALUES (?, ?, ?, ?, 'due', ?, ?)",
        )
        .bind(format!("perf-fu-{i:08}"))
        .bind(format!("perf-pat-{patient:07}"))
        .bind(owner_id)
        .bind(due.format("%Y-%m-%d").to_string())
        .bind(&now)
        .bind(&now)
        .execute(&mut *tx)
        .await
        .unwrap();
    }
    for i in 0..reminder_count {
        let patient = i % patient_count;
        let due = today - ChronoDuration::days(i % 365);
        sqlx::query(
            "INSERT INTO reminder_jobs
                (id, source_type, source_id, patient_id, doctor_id, due_at, status,
                 created_at, updated_at)
             VALUES (?, 'appointment', ?, ?, ?, ?, 'pending', ?, ?)",
        )
        .bind(format!("perf-rem-{i:08}"))
        .bind(format!("perf-source-{i:08}"))
        .bind(format!("perf-pat-{patient:07}"))
        .bind(owner_id)
        .bind(date_text(due))
        .bind(&now)
        .bind(&now)
        .execute(&mut *tx)
        .await
        .unwrap();
    }
    for i in 0..comm_count {
        let patient = i % patient_count;
        let created = today - ChronoDuration::days(i % 365);
        sqlx::query(
            "INSERT INTO communication_log
                (id, patient_id, phone, status, created_at)
             VALUES (?, ?, '03000000000', 'prepared', ?)",
        )
        .bind(format!("perf-comm-{i:08}"))
        .bind(format!("perf-pat-{patient:07}"))
        .bind(date_text(created))
        .execute(&mut *tx)
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();

    let mut tx = pool.begin().await.unwrap();
    for i in 0..audit_count {
        let occurred = today - ChronoDuration::days(i % 1_825);
        sqlx::query(
            "INSERT INTO audit_log
                (id, occurred_at, actor_name, action, outcome, summary)
             VALUES (?, ?, 'Perf', 'perf.event', 'success', '')",
        )
        .bind(format!("perf-audit-{i:08}"))
        .bind(date_text(occurred))
        .execute(&mut *tx)
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();

    (
        patient_count,
        format!("perf-pat-{:07}", 42.min(patient_count - 1)),
        date_text(first_day),
    )
}

macro_rules! measure {
    ($name:expr, $budget:expr, $body:expr) => {{
        let _ = $body.await;
        let mut samples = Vec::with_capacity(5);
        for _ in 0..5 {
            let started = Instant::now();
            let _ = $body.await;
            samples.push(started.elapsed().as_secs_f64() * 1_000.0);
        }
        samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let p50 = samples[samples.len() / 2];
        let p95 = *samples.last().unwrap();
        println!(
            "PERF {:<32} p50={:>7.1}ms p95={:>7.1}ms budget={:>5}ms",
            $name, p50, p95, $budget
        );
        assert!(
            p95 <= $budget as f64,
            "{} p95 {:.1}ms exceeded the {}ms budget",
            $name,
            p95,
            $budget
        );
    }};
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "high-volume performance harness; run with --ignored --nocapture"]
async fn reference_volume_hot_paths_meet_budgets() {
    let temp = tempfile::tempdir().unwrap();
    let pool = db::initialize(&temp.path().join("perf.db")).await.unwrap();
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
        "cor-perf",
    )
    .await
    .unwrap();

    let seed_started = Instant::now();
    let (patient_count, patient_id, first_day) = seed_database(&pool, &owner.id).await;
    let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
    println!(
        "PERF scale={} patients={} seeded in {:.1}s ({} build)",
        std::env::var("EAGLENEST_PERF_SCALE").unwrap_or_else(|_| "1".into()),
        patient_count,
        seed_started.elapsed().as_secs_f64(),
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        },
    );

    let invoice_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM invoices")
        .fetch_one(&pool)
        .await
        .unwrap();
    let payment_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM payments")
        .fetch_one(&pool)
        .await
        .unwrap();
    let appointment_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM appointments")
        .fetch_one(&pool)
        .await
        .unwrap();

    measure!(
        "patient exact number",
        150,
        patients::list(&pool, Some("P-004200"), false, &today, 50)
    );
    measure!(
        "patient phone contains",
        150,
        patients::list(&pool, Some("0004200"), false, &today, 50)
    );
    measure!(
        "patient broad name sort",
        300,
        patients::list(&pool, Some("Perf Patient"), false, &today, 50)
    );
    measure!(
        "patient first page",
        300,
        patients::list(&pool, None, false, &today, 50)
    );
    measure!(
        "appointments by date",
        500,
        appointments::list_by_date(&pool, &today)
    );
    measure!(
        "queue by date",
        500,
        appointments::list_queue(&pool, &today)
    );
    measure!(
        "invoices first 200",
        500,
        billing::list_invoices(&pool, None)
    );
    measure!(
        "patient invoices",
        300,
        billing::list_invoices(&pool, Some(patient_id.clone()))
    );
    measure!(
        "patient payments",
        300,
        billing::list_payments(&pool, Some(patient_id.clone()))
    );
    measure!(
        "patient balance",
        300,
        billing::patient_balance(&pool, &patient_id)
    );
    measure!(
        "report invoices 30d",
        1_000,
        reports::invoice_money(&pool, &today, &today)
    );
    measure!(
        "report invoices 5y",
        1_000,
        reports::invoice_money(&pool, &first_day, &today)
    );
    measure!(
        "report payments 5y",
        1_000,
        reports::payments_collected(&pool, &first_day, &today)
    );
    measure!(
        "report expenses 5y",
        1_000,
        reports::expenses_posted(&pool, &first_day, &today)
    );
    measure!(
        "reminders pending 100",
        500,
        whatsapp::list_reminders(&pool, Some("pending"), 100)
    );
    measure!(
        "communication log 100",
        300,
        whatsapp::list_comm(&pool, 100)
    );
    measure!("audit log 100", 300, audit::list(&pool, None, None, 100));
    measure!("expense list", 500, expense_repo::list_expenses(&pool));

    println!(
        "PERF rows appointments={} invoices={} payments={}",
        appointment_count, invoice_count, payment_count
    );
}

#[tokio::test]
async fn hot_query_plans_use_expected_indexes() {
    let temp = tempfile::tempdir().unwrap();
    let pool = db::initialize(&temp.path().join("explain.db"))
        .await
        .unwrap();
    let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
    let cases: &[(&str, &str, &[&str])] = &[
        ("appointments by date", "EXPLAIN QUERY PLAN SELECT a.id FROM appointments a JOIN patients p ON p.id=a.patient_id JOIN users u ON u.id=a.doctor_id WHERE a.service_date = ? ORDER BY a.start_time, a.token_number, a.created_at", &["idx_appointments_date"]),
        ("queue by date", "EXPLAIN QUERY PLAN SELECT a.id FROM appointments a WHERE a.service_date = ? AND a.status IN ('waiting','called','in_consultation','booked') ORDER BY a.status='in_consultation' DESC, a.status='called' DESC, a.token_number IS NULL, a.token_number, a.start_time", &["idx_appointments_date"]),
        ("invoices recent", "EXPLAIN QUERY PLAN SELECT i.id FROM invoices i JOIN patients p ON p.id=i.patient_id ORDER BY i.created_at DESC LIMIT 200", &["idx_invoices_created_at"]),
        ("report invoices range", "EXPLAIN QUERY PLAN SELECT COUNT(*) FROM invoices WHERE status='posted' AND substr(COALESCE(posted_at, created_at),1,10) >= ? AND substr(COALESCE(posted_at, created_at),1,10) <= ?", &["idx_invoices_report_date"]),
        ("report payments range", "EXPLAIN QUERY PLAN SELECT COUNT(*) FROM payments WHERE status='posted' AND substr(received_at,1,10) >= ? AND substr(received_at,1,10) <= ?", &["idx_payments_report_date"]),
        ("reminders pending", "EXPLAIN QUERY PLAN SELECT r.id FROM reminder_jobs r JOIN patients p ON p.id=r.patient_id WHERE r.status='pending' ORDER BY r.due_at ASC LIMIT 100", &["idx_reminder_jobs_status"]),
        ("communication log recent", "EXPLAIN QUERY PLAN SELECT id FROM communication_log ORDER BY created_at DESC LIMIT 100", &["idx_communication_log_created_at"]),
        ("audit recent", "EXPLAIN QUERY PLAN SELECT id FROM audit_log ORDER BY occurred_at DESC, id DESC LIMIT 100", &["idx_audit_occurred"]),
    ];
    for (name, sql, expected) in cases {
        let binds = sql.matches('?').count();
        let rows = if binds == 0 {
            sqlx::query(sqlx::AssertSqlSafe(sql.to_string()))
                .fetch_all(&pool)
                .await
                .unwrap()
        } else if binds == 1 {
            sqlx::query(sqlx::AssertSqlSafe(sql.to_string()))
                .bind(&today)
                .fetch_all(&pool)
                .await
                .unwrap()
        } else {
            sqlx::query(sqlx::AssertSqlSafe(sql.to_string()))
                .bind(&today)
                .bind(&today)
                .fetch_all(&pool)
                .await
                .unwrap()
        };
        let details = rows
            .iter()
            .map(|row| sqlx::Row::try_get::<String, _>(row, "detail").unwrap_or_default())
            .collect::<Vec<_>>()
            .join(" | ");
        for needle in *expected {
            assert!(
                details.contains(needle),
                "plan for {name} missing {needle}: {details}"
            );
        }
    }
}
