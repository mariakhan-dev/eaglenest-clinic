//! Argon2id password hashing.
//!
//! Hashes never leave the backend and are never placed in audit summaries.
//! Verification is constant-time inside the `argon2` crate.

use argon2::password_hash::{PasswordHash, SaltString};
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use rand_core::OsRng;

/// Hash a plaintext password with a fresh 16-byte salt.
pub fn hash_password(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|error| error.to_string())
}

/// Verify a candidate password against a stored PHC string.
pub fn verify_password(password: &str, stored_hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(stored_hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_roundtrip_and_rejection() {
        let hash = hash_password("Clinic2026!").unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert!(verify_password("Clinic2026!", &hash));
        assert!(!verify_password("Clinic2027!", &hash));
        assert!(!verify_password("Clinic2026!", "not-a-hash"));
    }

    #[test]
    fn same_password_gets_different_salts() {
        let first = hash_password("Clinic2026!").unwrap();
        let second = hash_password("Clinic2026!").unwrap();
        assert_ne!(first, second);
        assert!(first.contains("m=") && first.contains("t="));
    }
}
