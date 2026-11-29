//! Multi-tenant authentication and API key lifecycle modules (`PLAT-API`, `FR-CLD-001`, `ADR-010`).

pub mod store;

pub use store::{ApiKeyRecord, ApiKeyStore, AuthenticatedTenant};
