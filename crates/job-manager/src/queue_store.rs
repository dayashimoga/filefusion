//! Crash-safe persistent job queue with append-only Write-Ahead Log (WAL) semantics (`14.2.1`).
//!
//! Uses a portable, zero-new-dependency `*.wal.jsonl` write-ahead journal paired with
//! atomic snapshot compaction so `job-manager` stays 100% `--locked`, `#![forbid(unsafe_code)]`,
//! and WASM-friendly while exposing a pluggable [`PersistentJobQueue`] surface ready for
//! a future `rusqlite` (`PRAGMA journal_mode=WAL;`) backend drop-in.

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use file_core::{ErrorCode, FileFusionError, FileFusionResult};
use serde::{Deserialize, Serialize};

use crate::telemetry::EfficiencySample;

/// Lifecycle state for a persisted batch job (`Active / Paused / Completed / Failed / Cancelled`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PersistedJobStatus {
    /// Waiting in priority order for a worker slot.
    Queued,
    /// Actively executing on a worker thread.
    Running,
    /// Paused by user request; eligible for resume.
    Paused,
    /// Terminated successfully with verified output.
    Completed,
    /// Terminated with an error; eligible for retry.
    Failed,
    /// Cooperatively cancelled (`<= 500 ms`).
    Cancelled,
}

impl PersistedJobStatus {
    /// Returns `true` when the job is still in flight or queued.
    #[must_use]
    pub const fn is_active(self) -> bool {
        matches!(self, Self::Queued | Self::Running)
    }

    /// Returns `true` when the job has reached a terminal state.
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }
}

/// Persisted record representing a single queued or historical job.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PersistedJobRecord {
    /// Unique job identifier.
    pub job_id: String,
    /// Action verb (e.g. `"compress"`, `"convert"`, `"pdf_downsample"`).
    pub action: String,
    /// Input file path or display name.
    pub input_path: String,
    /// Input size in bytes.
    pub input_bytes: u64,
    /// Optional output artifact path once produced.
    #[serde(default)]
    pub output_path: Option<String>,
    /// Output size in bytes once completed.
    #[serde(default)]
    pub output_bytes: Option<u64>,
    /// Scheduling priority (`0` = lowest, higher runs earlier).
    pub priority: i32,
    /// Current lifecycle state.
    pub status: PersistedJobStatus,
    /// Progress percentage (`0.0..=100.0`).
    pub progress_pct: f64,
    /// Current stage description.
    pub stage: String,
    /// Retry attempt counter.
    #[serde(default)]
    pub attempts: u32,
    /// Last error diagnostic if failed or cancelled.
    #[serde(default)]
    pub error_message: Option<String>,
    /// Optional efficiency telemetry recorded on completion.
    #[serde(default)]
    pub telemetry: Option<EfficiencySample>,
    /// Creation timestamp (epoch milliseconds).
    pub created_at_ms: u64,
    /// Last state mutation timestamp (epoch milliseconds).
    pub updated_at_ms: u64,
}

impl PersistedJobRecord {
    /// Constructs a new queued record with default priority and timestamps.
    #[must_use]
    pub fn new_queued(
        job_id: impl Into<String>,
        action: impl Into<String>,
        input_path: impl Into<String>,
        input_bytes: u64,
        priority: i32,
    ) -> Self {
        let now = now_epoch_ms();
        Self {
            job_id: job_id.into(),
            action: action.into(),
            input_path: input_path.into(),
            input_bytes,
            output_path: None,
            output_bytes: None,
            priority,
            status: PersistedJobStatus::Queued,
            progress_pct: 0.0,
            stage: "Queued".to_string(),
            attempts: 0,
            error_message: None,
            telemetry: None,
            created_at_ms: now,
            updated_at_ms: now,
        }
    }
}

/// Filter options for querying the persistent job queue.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobQueueFilter {
    /// Optional status filter.
    #[serde(default)]
    pub status: Option<PersistedJobStatus>,
    /// Optional free-text search matching `job_id`, `action`, or `input_path`.
    #[serde(default)]
    pub search: Option<String>,
    /// Maximum records to return (`None` = all).
    #[serde(default)]
    pub limit: Option<usize>,
}

/// Individual write-ahead log mutation entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum WalEvent {
    Upsert { record: Box<PersistedJobRecord> },
    Remove { job_id: String },
}

/// Thread-safe WAL-backed persistent job queue.
///
/// If opened with a `wal_path`, every mutation is appended and flushed immediately to the
/// journal file (`*.wal.jsonl`). Calling [`Self::compact`] atomically replaces the journal
/// with the minimal live snapshot. When created with [`Self::in_memory`], it operates purely
/// in memory (suitable for tests and WASM).
#[derive(Debug, Clone)]
pub struct PersistentJobQueue {
    inner: Arc<Mutex<QueueInner>>,
}

#[derive(Debug)]
struct QueueInner {
    records: HashMap<String, PersistedJobRecord>,
    wal_path: Option<PathBuf>,
    wal_events_since_compact: usize,
}

const COMPACT_THRESHOLD: usize = 256;

impl PersistentJobQueue {
    /// Creates an in-memory queue with no disk backing (useful for tests & WASM).
    #[must_use]
    pub fn in_memory() -> Self {
        Self {
            inner: Arc::new(Mutex::new(QueueInner {
                records: HashMap::new(),
                wal_path: None,
                wal_events_since_compact: 0,
            })),
        }
    }

    /// Opens or creates a WAL-backed queue at `wal_path` and replays prior events.
    ///
    /// Corrupted trailing lines (e.g., from an abrupt power loss) are safely ignored.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if parent directories cannot be created or the file
    /// cannot be opened for reading.
    pub fn open(wal_path: impl AsRef<Path>) -> FileFusionResult<Self> {
        let path = wal_path.as_ref().to_path_buf();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }

        let mut records = HashMap::new();
        if path.exists() {
            let file = File::open(&path)?;
            let reader = BufReader::new(file);
            for line_res in reader.lines() {
                let Ok(line) = line_res else {
                    break;
                };
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if let Ok(event) = serde_json::from_str::<WalEvent>(trimmed) {
                    apply_wal_event(&mut records, event);
                }
            }
        }

        Ok(Self {
            inner: Arc::new(Mutex::new(QueueInner {
                records,
                wal_path: Some(path),
                wal_events_since_compact: 0,
            })),
        })
    }

    /// Inserts or replaces a job record and appends it to the WAL.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if the lock is poisoned or WAL flush fails.
    pub fn enqueue(&self, record: PersistedJobRecord) -> FileFusionResult<()> {
        self.append_and_apply(WalEvent::Upsert {
            record: Box::new(record),
        })
    }

    /// Looks up a single job by ID.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if the internal lock is poisoned.
    pub fn get(&self, job_id: &str) -> FileFusionResult<Option<PersistedJobRecord>> {
        let guard = self.inner.lock().map_err(|e| {
            FileFusionError::new(ErrorCode::IntInvariant, format!("Queue lock: {e}"))
        })?;
        Ok(guard.records.get(job_id).cloned())
    }

    /// Lists jobs ordered by highest priority first, then oldest created first.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if the internal lock is poisoned.
    pub fn list(&self, filter: &JobQueueFilter) -> FileFusionResult<Vec<PersistedJobRecord>> {
        let guard = self.inner.lock().map_err(|e| {
            FileFusionError::new(ErrorCode::IntInvariant, format!("Queue lock: {e}"))
        })?;
        let needle = filter
            .search
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_lowercase);

        let mut rows: Vec<PersistedJobRecord> = guard
            .records
            .values()
            .filter(|rec| {
                if let Some(st) = filter.status
                    && rec.status != st
                {
                    return false;
                }
                if let Some(ref q) = needle {
                    let hit = rec.job_id.to_lowercase().contains(q)
                        || rec.action.to_lowercase().contains(q)
                        || rec.input_path.to_lowercase().contains(q);
                    if !hit {
                        return false;
                    }
                }
                true
            })
            .cloned()
            .collect();

        rows.sort_by(|a, b| {
            b.priority
                .cmp(&a.priority)
                .then_with(|| a.created_at_ms.cmp(&b.created_at_ms))
        });

        if let Some(limit) = filter.limit {
            rows.truncate(limit);
        }
        Ok(rows)
    }

    /// Pauses a `Queued` or `Running` job.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] on lock poisoning or I/O failure.
    pub fn pause(&self, job_id: &str) -> FileFusionResult<bool> {
        self.transition(job_id, |rec| {
            if rec.status.is_active() {
                rec.status = PersistedJobStatus::Paused;
                rec.stage = "Paused".to_string();
                true
            } else {
                false
            }
        })
    }

    /// Resumes a `Paused` job back into `Queued`.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] on lock poisoning or I/O failure.
    pub fn resume(&self, job_id: &str) -> FileFusionResult<bool> {
        self.transition(job_id, |rec| {
            if rec.status == PersistedJobStatus::Paused {
                rec.status = PersistedJobStatus::Queued;
                rec.stage = "Queued (resumed)".to_string();
                true
            } else {
                false
            }
        })
    }

    /// Cancels a `Queued`, `Running`, or `Paused` job.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] on lock poisoning or I/O failure.
    pub fn cancel(&self, job_id: &str) -> FileFusionResult<bool> {
        self.transition(job_id, |rec| {
            if rec.status.is_terminal() {
                false
            } else {
                rec.status = PersistedJobStatus::Cancelled;
                rec.stage = "Cancelled".to_string();
                true
            }
        })
    }

    /// Moves a `Failed` or `Cancelled` job back to `Queued` and increments its retry counter.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] on lock poisoning or I/O failure.
    pub fn retry_failed(&self, job_id: &str) -> FileFusionResult<bool> {
        self.transition(job_id, |rec| {
            if matches!(
                rec.status,
                PersistedJobStatus::Failed | PersistedJobStatus::Cancelled
            ) {
                rec.status = PersistedJobStatus::Queued;
                rec.progress_pct = 0.0;
                rec.stage = "Queued (retry)".to_string();
                rec.error_message = None;
                rec.attempts = rec.attempts.saturating_add(1);
                true
            } else {
                false
            }
        })
    }

    /// Updates the scheduling priority of a job (for drag-to-prioritize queues).
    ///
    /// # Errors
    /// Returns [`FileFusionError`] on lock poisoning or I/O failure.
    pub fn set_priority(&self, job_id: &str, priority: i32) -> FileFusionResult<bool> {
        self.transition(job_id, |rec| {
            if rec.priority == priority {
                false
            } else {
                rec.priority = priority;
                true
            }
        })
    }

    /// Assigns descending priorities matching the supplied visual `ordered_ids` slice.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] on lock poisoning or I/O failure.
    pub fn reorder_priorities(&self, ordered_ids: &[String]) -> FileFusionResult<usize> {
        let mut updated = 0usize;
        let max_prio = i32::try_from(ordered_ids.len()).unwrap_or(i32::MAX);
        for (idx, id) in ordered_ids.iter().enumerate() {
            let prio = max_prio.saturating_sub(i32::try_from(idx).unwrap_or(i32::MAX));
            if self.set_priority(id, prio)? {
                updated += 1;
            }
        }
        Ok(updated)
    }

    /// Marks a job completed with output size/path and efficiency telemetry snapshot.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] on lock poisoning or I/O failure.
    pub fn mark_completed(
        &self,
        job_id: &str,
        output_path: Option<String>,
        output_bytes: Option<u64>,
        telemetry: Option<EfficiencySample>,
    ) -> FileFusionResult<bool> {
        self.transition(job_id, |rec| {
            rec.status = PersistedJobStatus::Completed;
            rec.progress_pct = 100.0;
            rec.stage = "Completed".to_string();
            rec.output_path = output_path;
            rec.output_bytes = output_bytes;
            rec.telemetry = telemetry;
            rec.error_message = None;
            true
        })
    }

    /// Marks a job failed with an actionable error message.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] on lock poisoning or I/O failure.
    pub fn mark_failed(&self, job_id: &str, error_message: String) -> FileFusionResult<bool> {
        self.transition(job_id, |rec| {
            rec.status = PersistedJobStatus::Failed;
            rec.stage = "Failed".to_string();
            rec.error_message = Some(error_message);
            true
        })
    }

    /// Removes a job record completely from the queue and WAL.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] on lock poisoning or I/O failure.
    pub fn remove(&self, job_id: &str) -> FileFusionResult<bool> {
        let existed = self.get(job_id)?.is_some();
        if existed {
            self.append_and_apply(WalEvent::Remove {
                job_id: job_id.to_string(),
            })?;
        }
        Ok(existed)
    }

    /// Atomically compacts the WAL file down to the current live snapshot.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if lock poisoning, serialization, or atomic rename fails.
    pub fn compact(&self) -> FileFusionResult<()> {
        let mut guard = self.inner.lock().map_err(|e| {
            FileFusionError::new(ErrorCode::IntInvariant, format!("Queue lock: {e}"))
        })?;
        compact_inner(&mut guard)
    }

    fn transition<F>(&self, job_id: &str, mutate: F) -> FileFusionResult<bool>
    where
        F: FnOnce(&mut PersistedJobRecord) -> bool,
    {
        let mut updated = None;
        {
            let guard = self.inner.lock().map_err(|e| {
                FileFusionError::new(ErrorCode::IntInvariant, format!("Queue lock: {e}"))
            })?;
            if let Some(existing) = guard.records.get(job_id) {
                let mut candidate = existing.clone();
                if mutate(&mut candidate) {
                    candidate.updated_at_ms = now_epoch_ms();
                    updated = Some(candidate);
                }
            }
        }
        if let Some(record) = updated {
            self.append_and_apply(WalEvent::Upsert {
                record: Box::new(record),
            })?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn append_and_apply(&self, event: WalEvent) -> FileFusionResult<()> {
        let mut guard = self.inner.lock().map_err(|e| {
            FileFusionError::new(ErrorCode::IntInvariant, format!("Queue lock: {e}"))
        })?;

        if let Some(ref path) = guard.wal_path {
            let mut file = OpenOptions::new().create(true).append(true).open(path)?;
            let line = serde_json::to_string(&event).map_err(|e| {
                FileFusionError::new(ErrorCode::IntInvariant, format!("WAL serialize: {e}"))
            })?;
            writeln!(file, "{line}")?;
            file.flush()?;
            guard.wal_events_since_compact += 1;
        }

        apply_wal_event(&mut guard.records, event);
        if guard.wal_path.is_some() && guard.wal_events_since_compact >= COMPACT_THRESHOLD {
            compact_inner(&mut guard)?;
        }
        Ok(())
    }
}

fn compact_inner(guard: &mut QueueInner) -> FileFusionResult<()> {
    let Some(ref path) = guard.wal_path else {
        return Ok(());
    };
    let tmp_path = path.with_extension("wal.tmp");
    {
        let mut file = File::create(&tmp_path)?;
        for rec in guard.records.values() {
            let line = serde_json::to_string(&WalEvent::Upsert {
                record: Box::new(rec.clone()),
            })
            .map_err(|e| {
                FileFusionError::new(ErrorCode::IntInvariant, format!("WAL compact: {e}"))
            })?;
            writeln!(file, "{line}")?;
        }
        file.flush()?;
    }
    fs::rename(&tmp_path, path)?;
    guard.wal_events_since_compact = 0;
    Ok(())
}

fn apply_wal_event(records: &mut HashMap<String, PersistedJobRecord>, event: WalEvent) {
    match event {
        WalEvent::Upsert { record } => {
            records.insert(record.job_id.clone(), *record);
        }
        WalEvent::Remove { job_id } => {
            records.remove(&job_id);
        }
    }
}

fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn wal_queue_persists_pauses_resumes_retries_and_reorders() -> FileFusionResult<()> {
        let dir = std::env::temp_dir().join(format!("ff_wal_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let wal = dir.join("jobs.wal.jsonl");

        let queue = PersistentJobQueue::open(&wal)?;
        queue.enqueue(PersistedJobRecord::new_queued(
            "j1", "compress", "a.pdf", 1024, 1,
        ))?;
        queue.enqueue(PersistedJobRecord::new_queued(
            "j2", "convert", "b.epub", 2048, 2,
        ))?;

        assert!(queue.pause("j1")?);
        assert_eq!(
            queue.get("j1")?.expect("j1").status,
            PersistedJobStatus::Paused
        );
        assert!(queue.resume("j1")?);
        assert!(queue.mark_failed("j2", "boom".to_string())?);
        assert!(queue.retry_failed("j2")?);
        assert_eq!(queue.get("j2")?.expect("j2").attempts, 1);

        queue.reorder_priorities(&["j1".to_string(), "j2".to_string()])?;
        queue.compact()?;

        // Simulate abrupt restart by reopening from WAL
        let reopened = PersistentJobQueue::open(&wal)?;
        let all = reopened.list(&JobQueueFilter::default())?;
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].job_id, "j1");
        assert_eq!(all[1].job_id, "j2");

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
