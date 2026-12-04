use chrono::{DateTime, SecondsFormat, Utc};

/// Wall-clock source for audit and business timestamps.
pub trait Clock: Send + Sync {
    fn now_utc(&self) -> DateTime<Utc>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_utc(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

/// Store timestamps as UTC ISO-8601 with millisecond precision.
pub fn to_storage_timestamp(value: DateTime<Utc>) -> String {
    value.to_rfc3339_opts(SecondsFormat::Millis, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    struct FixedClock(DateTime<Utc>);

    impl Clock for FixedClock {
        fn now_utc(&self) -> DateTime<Utc> {
            self.0
        }
    }

    #[test]
    fn fixed_clock_is_deterministic() {
        let fixed = FixedClock(Utc.with_ymd_and_hms(2026, 12, 4, 19, 30, 0).unwrap());
        assert_eq!(
            to_storage_timestamp(fixed.now_utc()),
            "2026-12-04T19:30:00.000Z"
        );
    }
}
