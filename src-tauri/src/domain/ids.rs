use uuid::Uuid;

/// New business identifier. UUID v7 keeps identifiers time-sortable, which
/// helps local indexes and future export/sync ordering without exposing counts.
pub fn new_id() -> String {
    Uuid::now_v7().to_string()
}

/// Correlation id attached to every command result and error. It is safe to
/// show to the user and safe to log.
pub fn new_correlation_id() -> String {
    format!("cor-{}", Uuid::now_v7())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_parseable() {
        let first = new_id();
        let second = new_id();
        assert_ne!(first, second);
        assert!(Uuid::parse_str(&first).is_ok());
    }

    #[test]
    fn correlation_ids_are_prefixed_and_unique() {
        let first = new_correlation_id();
        let second = new_correlation_id();
        assert!(first.starts_with("cor-"));
        assert_ne!(first, second);
    }
}
