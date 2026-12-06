use serde::{Deserialize, Serialize};

#[allow(dead_code)]
pub const ENCOUNTER_STATUSES: [&str; 4] = ["draft", "finalized", "amended", "voided"];

pub fn can_finalize(status: &str) -> bool {
    status == "draft"
}
pub fn can_amend(status: &str) -> bool {
    matches!(status, "finalized" | "amended")
}
pub fn can_edit_draft(status: &str) -> bool {
    status == "draft"
}

pub fn validate_amendment_reason(reason: &str) -> Result<(), &'static str> {
    let trimmed = reason.trim();
    if trimmed.chars().count() < 3 {
        return Err("An amendment reason is required.");
    }
    if trimmed.chars().count() > 500 {
        return Err("The amendment reason is too long.");
    }
    Ok(())
}

pub fn validate_follow_up_date(value: &str) -> Result<(), &'static str> {
    chrono::NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
        .map(|_| ())
        .map_err(|_| "Enter the follow-up date as YYYY-MM-DD.")
}

pub fn normalize_text(value: &str, max: usize) -> String {
    value.trim().chars().take(max).collect()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Vitals {
    pub temperature: String,
    pub pulse: String,
    pub bp: String,
    pub spo2: String,
    pub weight: String,
    pub height: String,
    pub bmi: String,
}

pub fn normalize_vitals(mut v: Vitals) -> Vitals {
    v.temperature = normalize_text(&v.temperature, 20);
    v.pulse = normalize_text(&v.pulse, 20);
    v.bp = normalize_text(&v.bp, 20);
    v.spo2 = normalize_text(&v.spo2, 20);
    v.weight = normalize_text(&v.weight, 20);
    v.height = normalize_text(&v.height, 20);
    v.bmi = normalize_text(&v.bmi, 20);
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn status_rules() {
        assert!(can_finalize("draft"));
        assert!(!can_finalize("finalized"));
        assert!(can_amend("finalized"));
        assert!(can_amend("amended"));
        assert!(!can_amend("draft"));
    }
    #[test]
    fn amendment_reason_required() {
        assert!(validate_amendment_reason("").is_err());
        assert!(validate_amendment_reason("ok").is_err());
        assert!(validate_amendment_reason("Corrected diagnosis").is_ok());
    }
}
