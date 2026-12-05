//! Follow-up and reminder rules.

pub const FOLLOW_UP_STATUSES: [&str; 5] = ["due", "scheduled", "completed", "missed", "cancelled"];
pub const FOLLOW_UP_PRIORITIES: [&str; 3] = ["normal", "high", "urgent"];

pub fn validate_status(value: &str) -> Result<(), &'static str> {
    if FOLLOW_UP_STATUSES.contains(&value) {
        Ok(())
    } else {
        Err("Choose a valid follow-up status.")
    }
}

pub fn validate_priority(value: &str) -> Result<(), &'static str> {
    if FOLLOW_UP_PRIORITIES.contains(&value) {
        Ok(())
    } else {
        Err("Choose a valid priority.")
    }
}

pub fn validate_due_date(value: &str) -> Result<(), &'static str> {
    chrono::NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
        .map(|_| ())
        .map_err(|_| "Enter the follow-up date as YYYY-MM-DD.")
}

pub fn can_transition(from: &str, to: &str) -> bool {
    matches!(
        (from, to),
        ("due", "scheduled")
            | ("due", "completed")
            | ("due", "missed")
            | ("due", "cancelled")
            | ("scheduled", "completed")
            | ("scheduled", "missed")
            | ("scheduled", "cancelled")
            | ("missed", "scheduled")
            | ("missed", "cancelled")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transitions_are_restricted() {
        assert!(can_transition("due", "scheduled"));
        assert!(can_transition("scheduled", "completed"));
        assert!(!can_transition("completed", "due"));
        assert!(!can_transition("cancelled", "scheduled"));
    }
}
