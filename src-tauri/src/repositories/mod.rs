//! Repository traits and SQL adapters.
//!
//! Commands and application use cases stay storage-agnostic; every SQL string
//! lives in this layer.

pub mod app_meta;
pub mod appointments;
pub mod audit;
pub mod backups;
pub mod billing;
pub mod encounters;
pub mod expenses;
pub mod followups;
pub mod investigations;
pub mod patients;
pub mod prescriptions;
pub mod reports;
pub mod settings;
pub mod updates;
pub mod users;
pub mod whatsapp;
