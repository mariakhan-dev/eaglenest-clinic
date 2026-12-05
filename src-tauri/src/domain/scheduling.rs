//! Pure scheduling rules and clinic-time helpers.
//!
//! Asia/Karachi has observed UTC+05:00 without daylight saving since 2009, so a
//! fixed offset is exact for this product. Using the clinic offset (not the OS
//! timezone) keeps the business date correct on a misconfigured machine.

use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime, Utc};

pub const APPOINTMENT_STATUSES: [&str; 8] = [
    "booked",
    "waiting",
    "called",
    "in_consultation",
    "completed",
    "no_show",
    "cancelled",
    "skipped",
];

pub fn clinic_offset() -> FixedOffset {
    // SAFETY: 5 * 60 * 60 is always a valid offset.
    FixedOffset::east_opt(5 * 60 * 60).expect("valid clinic offset")
}

pub fn clinic_today(now: DateTime<Utc>) -> String {
    now.with_timezone(&clinic_offset())
        .date_naive()
        .format("%Y-%m-%d")
        .to_string()
}

pub fn clinic_time(now: DateTime<Utc>) -> String {
    now.with_timezone(&clinic_offset())
        .time()
        .format("%H:%M")
        .to_string()
}

pub fn validate_service_date(value: &str) -> Result<(), &'static str> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
        .map(|_| ())
        .map_err(|_| "Enter the appointment date as YYYY-MM-DD.")
}

pub fn validate_start_time(value: &str) -> Result<(), &'static str> {
    let trimmed = value.trim();
    if trimmed.len() != 5 {
        return Err("Enter the start time as HH:MM (24-hour).");
    }
    NaiveTime::parse_from_str(trimmed, "%H:%M")
        .map(|_| ())
        .map_err(|_| "Enter the start time as HH:MM (24-hour).")
}

pub fn validate_duration(value: i64) -> Result<(), &'static str> {
    if (5..=240).contains(&value) {
        Ok(())
    } else {
        Err("Duration must be between 5 and 240 minutes.")
    }
}

pub fn validate_status(value: &str) -> Result<(), &'static str> {
    if APPOINTMENT_STATUSES.contains(&value) {
        Ok(())
    } else {
        Err("Choose a valid appointment status.")
    }
}

pub fn can_transition(from: &str, to: &str) -> bool {
    matches!(
        (from, to),
        ("booked", "waiting")
            | ("booked", "cancelled")
            | ("booked", "no_show")
            | ("waiting", "called")
            | ("waiting", "in_consultation")
            | ("waiting", "skipped")
            | ("waiting", "cancelled")
            | ("called", "in_consultation")
            | ("called", "waiting")
            | ("called", "skipped")
            | ("in_consultation", "completed")
            | ("in_consultation", "waiting")
            | ("skipped", "waiting")
            | ("skipped", "cancelled")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clinic_date_uses_pakistan_time() {
        let late_utc = DateTime::parse_from_rfc3339("2026-12-04T20:30:00Z")
            .unwrap()
            .with_timezone(&Utc);
        assert_eq!(clinic_today(late_utc), "2026-12-05");
        assert_eq!(clinic_time(late_utc), "01:30");
    }

    #[test]
    fn transitions_follow_the_queue_lifecycle() {
        assert!(can_transition("booked", "waiting"));
        assert!(can_transition("waiting", "called"));
        assert!(can_transition("called", "in_consultation"));
        assert!(can_transition("in_consultation", "completed"));
        assert!(!can_transition("completed", "waiting"));
        assert!(!can_transition("cancelled", "waiting"));
    }

    #[test]
    fn validation_rejects_bad_time() {
        assert!(validate_start_time("9:00").is_err());
        assert!(validate_start_time("09:00").is_ok());
        assert!(validate_duration(2).is_err());
        assert!(validate_duration(15).is_ok());
    }
}
