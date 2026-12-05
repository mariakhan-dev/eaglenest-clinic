//! Pure patient-registration rules.
//!
//! These helpers are deterministic and database-free so the command layer can
//! reject bad input before opening a transaction.

use chrono::{Datelike, NaiveDate};

pub const MAX_NAME_LENGTH: usize = 120;
pub const MAX_TEXT_LENGTH: usize = 500;
pub const MAX_NOTES_LENGTH: usize = 2000;
pub const ALERT_KINDS: [&str; 3] = ["allergy", "condition", "warning"];

pub fn normalize_optional(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

pub fn validate_patient_name(value: &str) -> Result<(), &'static str> {
    let trimmed = value.trim();
    if trimmed.chars().count() < 2 {
        return Err("Enter the patient's full name.");
    }
    if trimmed.chars().count() > MAX_NAME_LENGTH {
        return Err("The patient name is too long.");
    }
    if trimmed.chars().any(char::is_control) {
        return Err("The patient name contains invalid characters.");
    }
    Ok(())
}

pub fn validate_gender(value: &str) -> Result<(), &'static str> {
    match value {
        "female" | "male" | "other" | "unknown" => Ok(()),
        _ => Err("Choose a valid sex."),
    }
}

pub fn validate_phone(value: &str) -> Result<(), &'static str> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    if trimmed.chars().count() > 30 {
        return Err("The phone number is too long.");
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, ' ' | '+' | '-' | '(' | ')'))
    {
        return Err("Use digits, spaces, +, -, and parentheses for the phone number.");
    }
    let digits = trimmed.chars().filter(char::is_ascii_digit).count();
    if digits < 7 {
        return Err("Enter a valid phone number.");
    }
    Ok(())
}

pub fn validate_optional_text(value: &str, field: &'static str) -> Result<(), &'static str> {
    if value.chars().count() > MAX_TEXT_LENGTH {
        return Err(match field {
            "guardianName" => "The guardian name is too long.",
            "address" => "The address is too long.",
            _ => "The text is too long.",
        });
    }
    if value
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err("The text contains invalid characters.");
    }
    Ok(())
}

pub fn validate_notes(value: &str) -> Result<(), &'static str> {
    if value.chars().count() > MAX_NOTES_LENGTH {
        return Err("The notes are too long.");
    }
    Ok(())
}

pub fn validate_date_of_birth(value: &str, today: NaiveDate) -> Result<(), &'static str> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    let parsed = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d")
        .map_err(|_| "Enter the date of birth as YYYY-MM-DD.")?;
    if parsed > today {
        return Err("The date of birth cannot be in the future.");
    }
    if parsed.year() < 1900 {
        return Err("Enter a realistic date of birth.");
    }
    Ok(())
}

pub fn validate_alert_kind(value: &str) -> Result<(), &'static str> {
    if ALERT_KINDS.contains(&value) {
        Ok(())
    } else {
        Err("Choose allergy, condition, or warning.")
    }
}

pub fn validate_alert_text(value: &str) -> Result<(), &'static str> {
    let trimmed = value.trim();
    if trimmed.chars().count() < 3 {
        return Err("Describe the alert in at least 3 characters.");
    }
    if trimmed.chars().count() > MAX_TEXT_LENGTH {
        return Err("The alert is too long.");
    }
    Ok(())
}

/// Age in whole years for display. Returns `None` when the date is absent or
/// invalid; age is derived and is never stored as a second source of truth.
pub fn age_from_dob(value: &str, today: NaiveDate) -> Option<i64> {
    let dob = NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").ok()?;
    let mut age: i64 = i64::from(today.year() - dob.year());
    if (today.month(), today.day()) < (dob.month(), dob.day()) {
        age -= 1;
    }
    (age >= 0).then_some(age)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patient_validation_rejects_bad_input() {
        assert!(validate_patient_name(" ").is_err());
        assert!(validate_patient_name("A").is_err());
        assert!(validate_patient_name("Ayesha Khan").is_ok());
        assert!(validate_phone("12").is_err());
        assert!(validate_phone("+92 300 1234567").is_ok());
        assert!(validate_gender("robot").is_err());
    }

    #[test]
    fn date_of_birth_cannot_be_future() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 5).unwrap();
        assert!(validate_date_of_birth("2027-01-01", today).is_err());
        assert!(validate_date_of_birth("1990-04-12", today).is_ok());
        assert_eq!(age_from_dob("1990-04-12", today), Some(36));
        assert_eq!(age_from_dob("1990-12-31", today), Some(35));
    }
}
