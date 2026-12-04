//! P0-5 inspection harness: runs a real live backup, prints the manifest and
//! verification results, then performs a restore smoke test.
//!
//! Proof-workspace code only; all data is fictional.

use p0_2_sqlite_wal::{open_db, run_migrations, MIGRATIONS_DIR};
use p0_5_verified_backup::{
    create_verified_backup, restore_smoke, verify_package, AttachmentSource, BackupRequest,
    Manifest, CHECKSUM_FILE, DATABASE_FILE, MANIFEST_FILE,
};
use std::fs;
use std::path::{Path, PathBuf};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let demo = PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phase-0-evidence/P0-5-verified-backup/demo"
    ));
    let _ = fs::remove_dir_all(&demo);

    let live_dir = demo.join("live");
    let attachments_dir = demo.join("source-attachments");
    let destination = demo.join("destination");
    fs::create_dir_all(&live_dir)?;
    fs::create_dir_all(attachments_dir.join("reports"))?;
    fs::create_dir_all(&destination)?;

    let live_db = live_dir.join("clinic.db");
    let db = open_db(&live_db).await?;
    run_migrations(&db.pool, Path::new(MIGRATIONS_DIR)).await?;

    for (id, code, name) in [
        ("p1", "PAT-0001", "Ayesha Bibi"),
        ("p2", "PAT-0002", "Muhammad Ali"),
    ] {
        sqlx::query("INSERT INTO patients (id, code, full_name) VALUES (?1, ?2, ?3)")
            .bind(id)
            .bind(code)
            .bind(name)
            .execute(&db.pool)
            .await?;
    }
    for (id, patient, notes) in [
        ("v1", "p1", "Fever and sore throat"),
        ("v2", "p1", "Follow-up: improving"),
        ("v3", "p2", "Minor injury dressing"),
    ] {
        sqlx::query("INSERT INTO visits (id, patient_id, notes) VALUES (?1, ?2, ?3)")
            .bind(id)
            .bind(patient)
            .bind(notes)
            .execute(&db.pool)
            .await?;
    }

    fs::write(
        attachments_dir.join("reports").join("report-0001.pdf"),
        b"%PDF-1.4\nfictional lab report for P0-5\n",
    )?;
    fs::write(
        attachments_dir.join("clinic-logo.png"),
        b"fictional-png-bytes",
    )?;

    println!("live_db={}", live_db.display());
    println!("wal_before_backup={}", wal_size(&live_db, "-wal"));
    println!("shm_before_backup={}", wal_size(&live_db, "-shm"));

    let request = BackupRequest {
        live_db: live_db.clone(),
        destination_dir: destination.clone(),
        attachments: vec![
            AttachmentSource {
                source: attachments_dir.join("reports").join("report-0001.pdf"),
                package_path: "attachments/reports/report-0001.pdf".to_string(),
            },
            AttachmentSource {
                source: attachments_dir.join("clinic-logo.png"),
                package_path: "attachments/clinic-logo.png".to_string(),
            },
        ],
        app_version: "0.1.0-proof".to_string(),
        clinic_id: "clinic-proof".to_string(),
    };

    let report = create_verified_backup(&request).await?;

    println!("package_dir={}", report.package_dir.display());
    println!("--- manifest.json ---");
    let manifest_bytes = fs::read(report.package_dir.join(MANIFEST_FILE))?;
    let manifest: Manifest = serde_json::from_slice(&manifest_bytes)?;
    println!("{}", serde_json::to_string_pretty(&manifest)?);

    println!("--- checksums.sha256 ---");
    println!(
        "{}",
        fs::read_to_string(report.package_dir.join(CHECKSUM_FILE))?
    );

    println!("--- verify ---");
    println!("files_verified={}", report.verification.files_verified);
    println!("database_ok={}", report.verification.database_ok);
    println!(
        "counts=patients:{} visits:{}",
        report.verification.counts.patients, report.verification.counts.visits
    );
    println!(
        "package_has_wal={} package_has_shm={}",
        report
            .package_dir
            .join(format!("{DATABASE_FILE}-wal"))
            .exists(),
        report
            .package_dir
            .join(format!("{DATABASE_FILE}-shm"))
            .exists()
    );

    let recheck = verify_package(&report.package_dir).await?;
    println!("recheck_files_verified={}", recheck.files_verified);

    println!("--- restore smoke ---");
    let restore = restore_smoke(&report.package_dir, &demo.join("restored")).await?;
    println!("restored_db={}", restore.restored_db.display());
    println!("restored_integrity_ok={}", restore.integrity_ok);
    println!(
        "restored_counts=patients:{} visits:{}",
        restore.counts.patients, restore.counts.visits
    );
    println!(
        "restored_attachments_verified={}",
        restore.attachments_verified
    );

    // The live database must still accept writes after backup.
    sqlx::query("INSERT INTO patients (id, code, full_name) VALUES ('p3', 'PAT-0003', 'Post-Backup Patient')")
        .execute(&db.pool)
        .await?;
    let patients: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM patients")
        .fetch_one(&db.pool)
        .await?;
    println!("live_patients_after_backup={patients}");

    db.pool.close().await;
    println!("wal_after_close={}", wal_size(&live_db, "-wal"));

    Ok(())
}

fn wal_size(db: &Path, suffix: &str) -> u64 {
    let mut name = db.as_os_str().to_os_string();
    name.push(suffix);
    fs::metadata(PathBuf::from(name))
        .map(|m| m.len())
        .unwrap_or(0)
}
