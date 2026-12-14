//! Clock and identifier abstractions.
//!
//! Commands must not call `Utc::now()` or `Uuid::now_v7()` directly. Injecting
//! these through the domain layer keeps tests deterministic and makes audit
//! timestamps explicit.

pub mod auth;
pub mod backup;
pub mod billing;
pub mod clock;
pub mod encounters;
pub mod expenses;
pub mod followups;
pub mod ids;
pub mod investigations;
pub mod license;
pub mod patients;
pub mod prescriptions;
pub mod reports;
pub mod scheduling;
pub mod updates;
pub mod whatsapp;
