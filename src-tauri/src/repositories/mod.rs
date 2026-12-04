//! Repository traits and SQL adapters.
//!
//! Commands and application use cases stay storage-agnostic; every SQL string
//! lives in this layer.

pub mod app_meta;
pub mod audit;
pub mod settings;
pub mod users;
