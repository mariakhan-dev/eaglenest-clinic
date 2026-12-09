use crate::application::auth::SessionUser;
use crate::application::error::AppError;
use crate::domain::clock::{to_storage_timestamp, Clock, SystemClock};
use crate::domain::ids::new_id;
use crate::domain::reports::{
    csv_escape, MoneyKpis, OpsKpis, ReportRange, ReportRow, ReportsSummaryDto,
};
use crate::repositories::{audit, reports, settings};
use sqlx::SqlitePool;

fn validate_date(s: &str, field: &str) -> Result<String, AppError> {
    let t = s.trim();
    if t.len() != 10 || t.chars().nth(4) != Some('-') || t.chars().nth(7) != Some('-') {
        return Err(AppError::validation("Use date format YYYY-MM-DD.")
            .field(field, "Use date format YYYY-MM-DD."));
    }
    // basic numeric check
    if !t
        .chars()
        .enumerate()
        .all(|(i, c)| (i == 4 || i == 7) || c.is_ascii_digit())
    {
        return Err(AppError::validation("Use date format YYYY-MM-DD.")
            .field(field, "Use date format YYYY-MM-DD."));
    }
    Ok(t.to_string())
}

fn has(user: &SessionUser, perm: &str) -> bool {
    user.is_owner || user.permissions.iter().any(|p| p == perm)
}

pub async fn summary(
    pool: &SqlitePool,
    actor: &SessionUser,
    from: String,
    to: String,
) -> Result<ReportsSummaryDto, AppError> {
    if !has(actor, "reports.view") && !has(actor, "reports.finance") {
        return Err(AppError::denied(
            "You do not have permission to do that. Ask the owner or an administrator.",
        ));
    }
    let from = validate_date(&from, "from")?;
    let to = validate_date(&to, "to")?;
    if from > to {
        return Err(
            AppError::validation("From date must be before or equal to To date.")
                .field("from", "From date must be before or equal to To date."),
        );
    }
    let clinic_name = settings::get(pool, "clinic.name")
        .await?
        .unwrap_or_default();
    let timezone = settings::get(pool, "clinic.timezone")
        .await?
        .unwrap_or_else(|| "Asia/Karachi".into());

    let appt_counts = reports::appointment_counts(pool, &from, &to).await?;
    let mut ops = OpsKpis {
        appointments: 0,
        completed: 0,
        cancelled: 0,
        no_show: 0,
        new_patients: 0,
        followups_due: 0,
        reminders_pending: 0,
    };
    for c in appt_counts {
        ops.appointments += c.count;
        match c.key.as_str() {
            "completed" => ops.completed = c.count,
            "cancelled" => ops.cancelled = c.count,
            "no_show" => ops.no_show = c.count,
            _ => {}
        }
    }
    ops.new_patients = reports::new_patients_count(pool, &from, &to).await?;
    ops.followups_due = reports::followups_due_count(pool, &to).await?;
    ops.reminders_pending = reports::reminders_pending_count(pool).await?;

    let finance = if has(actor, "reports.finance") {
        let inv = reports::invoice_money(pool, &from, &to).await?;
        let (_pay_count, collected_minor) = reports::payments_collected(pool, &from, &to).await?;
        let (expense_count, expenses_minor) = reports::expenses_posted(pool, &from, &to).await?;
        let outstanding_due_minor = reports::outstanding_due_total(pool).await?;
        Some(MoneyKpis {
            posted_invoice_count: inv.count,
            invoiced_minor: inv.total_minor,
            collected_minor,
            outstanding_due_minor,
            expense_count,
            expenses_minor,
            operational_net_minor: collected_minor - expenses_minor,
        })
    } else {
        None
    };

    Ok(ReportsSummaryDto {
        schema_version: 1,
        generated_at: to_storage_timestamp(SystemClock.now_utc()),
        clinic_name,
        range: ReportRange { from, to, timezone },
        ops,
        finance,
        finance_basis: "Operational net = posted collections minus posted expenses in selected range. Outstanding dues are all posted unpaid invoices (not range-limited). Not accounting profit.".into(),
    })
}

pub async fn rows(
    pool: &SqlitePool,
    actor: &SessionUser,
    kind: String,
    from: String,
    to: String,
) -> Result<Vec<ReportRow>, AppError> {
    if !has(actor, "reports.view") && !has(actor, "reports.finance") {
        return Err(AppError::denied(
            "You do not have permission to do that. Ask the owner or an administrator.",
        ));
    }
    let from = validate_date(&from, "from")?;
    let to = validate_date(&to, "to")?;
    if from > to {
        return Err(
            AppError::validation("From date must be before or equal to To date.")
                .field("from", "Invalid range."),
        );
    }
    let kind = kind.trim().to_lowercase();
    let finance_kind = matches!(kind.as_str(), "invoices" | "payments" | "expenses");
    if finance_kind && !has(actor, "reports.finance") {
        return Err(AppError::denied(
            "You do not have permission to do that. Ask the owner or an administrator.",
        ));
    }
    let rows = match kind.as_str() {
        "appointments" => reports::appointment_rows(pool, &from, &to).await?,
        "invoices" => reports::invoice_rows(pool, &from, &to).await?,
        "payments" => reports::payment_rows(pool, &from, &to).await?,
        "expenses" => reports::expense_rows(pool, &from, &to).await?,
        _ => {
            return Err(AppError::validation("Unknown report kind.").field(
                "kind",
                "Choose appointments, invoices, payments, or expenses.",
            ))
        }
    };
    Ok(rows
        .into_iter()
        .map(|r| ReportRow {
            id: r.id,
            date: r.date,
            kind: r.kind,
            reference: r.reference,
            patient: r.patient,
            description: r.description,
            amount_minor: r.amount_minor,
            status: r.status,
        })
        .collect())
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub filename: String,
    pub csv: String,
}

pub async fn export_csv(
    pool: &SqlitePool,
    actor: &SessionUser,
    kind: String,
    from: String,
    to: String,
    correlation_id: &str,
) -> Result<ExportResult, AppError> {
    if !has(actor, "reports.export") {
        return Err(AppError::denied(
            "You do not have permission to do that. Ask the owner or an administrator.",
        ));
    }
    let rows = rows(pool, actor, kind.clone(), from.clone(), to.clone()).await?;
    let clinic_name = settings::get(pool, "clinic.name")
        .await?
        .unwrap_or_default();
    let timezone = settings::get(pool, "clinic.timezone")
        .await?
        .unwrap_or_else(|| "Asia/Karachi".into());
    let generated_at = to_storage_timestamp(SystemClock.now_utc());
    // metadata header rows (safe as data)
    let mut data_rows: Vec<Vec<String>> = vec![
        vec!["Clinic".into(), clinic_name.clone()],
        vec!["Report".into(), kind.clone()],
        vec!["From".into(), from.clone()],
        vec!["To".into(), to.clone()],
        vec!["Timezone".into(), timezone],
        vec!["Generated at".into(), generated_at.clone()],
        vec!["Generated by".into(), actor.display_name.clone()],
        vec![],
        vec![
            "Date".into(),
            "Kind".into(),
            "Reference".into(),
            "Patient/Payee".into(),
            "Description".into(),
            "Amount (minor PKR)".into(),
            "Status".into(),
        ],
    ];
    for r in &rows {
        data_rows.push(vec![
            r.date.clone(),
            r.kind.clone(),
            r.reference.clone(),
            r.patient.clone(),
            String::new(), // notes omitted from export by default
            r.amount_minor.to_string(),
            r.status.clone(),
        ]);
    }
    // build csv manually including metadata lines
    let mut out = String::new();
    for row in &data_rows {
        if row.is_empty() {
            out.push('\n');
            continue;
        }
        out.push_str(
            &row.iter()
                .map(|c| csv_escape(c))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push('\n');
    }
    let safe_kind = kind
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect::<String>();
    let filename = format!("eaglenest-{}-{}-to-{}.csv", safe_kind, from, to);

    let now = generated_at.clone();
    let mut tx = pool.begin().await?;
    audit::insert(
        &mut tx,
        &new_id(),
        &now,
        audit::NewAudit {
            actor_user_id: Some(&actor.id),
            actor_name: &actor.display_name,
            action: "reports.export",
            target_type: Some("report"),
            target_id: Some(&kind),
            outcome: "success",
            summary: &format!(
                "Exported {} report ({} to {}, {} rows).",
                kind,
                from,
                to,
                rows.len()
            ),
            correlation_id: Some(correlation_id),
        },
    )
    .await?;
    tx.commit().await?;

    Ok(ExportResult { filename, csv: out })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_date() {
        assert!(validate_date("2026-12-09", "from").is_ok());
        assert!(validate_date("2026-2-09", "from").is_err());
    }
}
