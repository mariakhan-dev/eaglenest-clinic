//! Pure authentication and account rules.
//!
//! Everything here is deterministic and side-effect free so it can be tested
//! without a database. Hashing and lockout persistence live in the application
//! and repository layers.

pub const MIN_PASSWORD_LENGTH: usize = 10;
pub const MAX_PASSWORD_LENGTH: usize = 128;
pub const MAX_FAILED_ATTEMPTS: i64 = 5;
pub const LOCKOUT_MINUTES: i64 = 5;

const RESERVED_PASSWORDS: [&str; 6] = [
    "password",
    "password1",
    "password123",
    "1234567890",
    "qwertyuiop",
    "letmein123",
];

pub fn normalize_username(raw: &str) -> String {
    raw.trim().to_ascii_lowercase()
}

pub fn validate_username(username: &str) -> Result<(), &'static str> {
    if !(3..=32).contains(&username.len()) {
        return Err("Username must be 3-32 characters.");
    }
    if !username
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | '-'))
    {
        return Err("Username may only use lowercase letters, digits, dot, dash and underscore.");
    }
    if !username
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphanumeric())
    {
        return Err("Username must start with a letter or digit.");
    }
    Ok(())
}

pub fn validate_display_name(name: &str) -> Result<(), &'static str> {
    let trimmed = name.trim();
    if !(2..=80).contains(&trimmed.chars().count()) {
        return Err("Name must be 2-80 characters.");
    }
    Ok(())
}

pub fn validate_password(password: &str, username: &str) -> Result<(), &'static str> {
    let length = password.chars().count();
    if length < MIN_PASSWORD_LENGTH {
        return Err("Password must be at least 10 characters.");
    }
    if length > MAX_PASSWORD_LENGTH {
        return Err("Password must be at most 128 characters.");
    }
    if !password.chars().any(|c| c.is_ascii_alphabetic())
        || !password.chars().any(|c| c.is_ascii_digit())
    {
        return Err("Password must include letters and at least one digit.");
    }
    let lowered = password.to_ascii_lowercase();
    if lowered == username.to_ascii_lowercase() {
        return Err("Password must not equal the username.");
    }
    if RESERVED_PASSWORDS.contains(&lowered.as_str()) {
        return Err("That password is too common. Choose another.");
    }
    Ok(())
}

pub fn validate_clinic_name(name: &str) -> Result<(), &'static str> {
    let trimmed = name.trim();
    if !(2..=120).contains(&trimmed.chars().count()) {
        return Err("Clinic name must be 2-120 characters.");
    }
    Ok(())
}

pub fn validate_optional_phone(phone: &str) -> Result<(), &'static str> {
    let trimmed = phone.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    let digits = trimmed.chars().filter(|c| c.is_ascii_digit()).count();
    let valid_chars = trimmed
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | ' ' | '(' | ')'));
    if !valid_chars || !(7..=20).contains(&digits) {
        return Err("Enter a valid phone number (7-20 digits).");
    }
    Ok(())
}

pub fn validate_inactivity_minutes(minutes: i64) -> Result<(), &'static str> {
    if !(1..=120).contains(&minutes) {
        return Err("Inactivity lock must be between 1 and 120 minutes.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usernames_are_normalized_and_validated() {
        assert_eq!(normalize_username("  Dr.Ali "), "dr.ali");
        assert!(validate_username("dr.ali_1").is_ok());
        assert!(validate_username("ab").is_err());
        assert!(validate_username("Dr Ali").is_err());
        assert!(validate_username("-ali").is_err());
    }

    #[test]
    fn passwords_require_length_letters_and_digits() {
        assert!(validate_password("short1", "owner").is_err());
        assert!(validate_password("allletters", "owner").is_err());
        assert!(validate_password("1234567890", "owner").is_err());
        assert!(validate_password("Clinic2026!", "owner").is_ok());
        assert!(validate_password("owner", "owner").is_err());
        assert!(validate_password("password", "owner").is_err());
    }

    #[test]
    fn clinic_and_phone_validation() {
        assert!(validate_clinic_name("A").is_err());
        assert!(validate_clinic_name("EagleNest Clinic").is_ok());
        assert!(validate_optional_phone("").is_ok());
        assert!(validate_optional_phone("+92 300 1234567").is_ok());
        assert!(validate_optional_phone("abc").is_err());
    }

    #[test]
    fn lockout_bounds_are_enforced() {
        assert!(validate_inactivity_minutes(0).is_err());
        assert!(validate_inactivity_minutes(15).is_ok());
        assert!(validate_inactivity_minutes(121).is_err());
    }
}
