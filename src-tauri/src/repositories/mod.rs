//! Repository traits and SQL adapters.
//!
//! Phase 1 intentionally ships no business repositories. Later phases add one
//! module per aggregate (patients, appointments, encounters, billing, ...) and
//! keep SQL inside this layer so commands and the domain stay storage-agnostic.
