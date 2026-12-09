use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportRange {
    pub from: String,
    pub to: String,
    pub timezone: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoneyKpis {
    pub posted_invoice_count: i64,
    pub invoiced_minor: i64,
    pub collected_minor: i64,
    pub outstanding_due_minor: i64,
    pub expense_count: i64,
    pub expenses_minor: i64,
    pub operational_net_minor: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpsKpis {
    pub appointments: i64,
    pub completed: i64,
    pub cancelled: i64,
    pub no_show: i64,
    pub new_patients: i64,
    pub followups_due: i64,
    pub reminders_pending: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportsSummaryDto {
    pub schema_version: u32,
    pub generated_at: String,
    pub clinic_name: String,
    pub range: ReportRange,
    pub ops: OpsKpis,
    pub finance: Option<MoneyKpis>,
    pub finance_basis: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportRow {
    pub id: String,
    pub date: String,
    pub kind: String,
    pub reference: String,
    pub patient: String,
    pub description: String,
    pub amount_minor: i64,
    pub status: String,
}

pub fn csv_escape(value: &str) -> String {
    let mut v = value.replace('"', "\"\"");
    if let Some(first) = v.chars().next() {
        if matches!(first, '=' | '+' | '-' | '@') {
            v = format!("'{}", v);
        }
    }
    if v.contains(',') || v.contains('"') || v.contains('\n') || v.contains('\r') {
        format!("\"{}\"", v)
    } else {
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn csv_escapes_formula_and_commas() {
        assert_eq!(csv_escape("=SUM(A1:A2)"), "'=SUM(A1:A2)");
        assert_eq!(csv_escape("hello, world"), "\"hello, world\"");
        assert_eq!(csv_escape("he\"llo"), "\"he\"\"llo\"");
    }
}
