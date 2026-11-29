//! Asynchronous job processing, registry, and execution modules (`PLAT-API`).

pub mod executor;
pub mod registry;

pub use executor::{JobExecutionPayload, execute_background_job};
pub use registry::{JobRecord, JobRegistry, current_iso_timestamp, format_unix_to_iso};
